// Converted from the JS world "snowglobe" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("snowglobe.bin");
static BLOBS: [&[u8]; 49] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/898da5fe1c.bin"), include_bytes!("blobs/3834d6f90f.bin"), include_bytes!("blobs/335605add1.bin"), include_bytes!("blobs/622bf9c170.bin"), include_bytes!("blobs/c960ba0b88.bin"), include_bytes!("blobs/6a00c67fba.bin"), include_bytes!("blobs/95f2fbfd34.bin"), include_bytes!("blobs/e3e1978de9.bin"), include_bytes!("blobs/246e83032e.bin"), include_bytes!("blobs/dae7163366.bin"), include_bytes!("blobs/089f0dc2e8.bin"), include_bytes!("blobs/71f80e549e.bin"), include_bytes!("blobs/5d90bc18a3.bin"), include_bytes!("blobs/ee79546052.bin"), include_bytes!("blobs/5ff08771c2.bin"), include_bytes!("blobs/52c44f8bec.bin"), include_bytes!("blobs/de1ffed5aa.bin"), include_bytes!("blobs/5819999625.bin"), include_bytes!("blobs/2408b0727a.bin"), include_bytes!("blobs/1261285cfd.bin"), include_bytes!("blobs/45ecbd60e3.bin"), include_bytes!("blobs/b93f1a4a8a.bin"), include_bytes!("blobs/a691db9f5b.bin"), include_bytes!("blobs/6cfdc1e104.bin"), include_bytes!("blobs/98b745706b.bin"), include_bytes!("blobs/24421ef8f3.bin"), include_bytes!("blobs/76feb737f6.bin"), include_bytes!("blobs/8e967767b9.bin"), include_bytes!("blobs/fa2cdff6c3.bin"), include_bytes!("blobs/dab305f0e4.bin"), include_bytes!("blobs/610918e9bf.bin"), include_bytes!("blobs/e90765a1ad.bin"), include_bytes!("blobs/1be9d74f51.bin"), include_bytes!("blobs/efc4f3b283.bin"), include_bytes!("blobs/4589fce43d.bin"), include_bytes!("blobs/53b34b3971.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
static EVENTS: [EvDef; 1] = [
    EvDef::new("star", 420.0, 3.0).night().ok(|q| ((q.night && !q.rain) && !q.snow)),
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
    sglobe_: JC<R<S8>>,
}
impl Ld for S5 { fn ld(r: &mut Rd) -> Self { let _ = &r; S5 { ev_: Ld::ld(r), wk_: Ld::ld(r), sglobe_: Ld::ld(r) } } }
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
    w0_: JC<Ta<f64>>,
    w_: JC<Ta<f64>>,
    ev_: Cell<f64>,
    nw_: Cell<f64>,
    ch_: Cell<f64>,
    L_: JC<R<S13>>,
    g_: Cell<f64>,
    wet_: Cell<f64>,
    rb_: Cell<f64>,
    sd_: Cell<f64>,
    fz_: Cell<f64>,
    key_: Cell<f64>,
    kt_: Cell<f64>,
    sw_: Cell<f64>,
    cov_: Cell<f64>,
    tx_: Cell<f64>,
    gd_: Cell<f64>,
    gv_: Cell<f64>,
    gw_: Cell<f64>,
    bell_: Cell<f64>,
    bt_: Cell<f64>,
    fk_: JC<Arr<R<S19>>>,
    lp_: Cell<f64>,
    pan_: Cell<f64>,
    rn_: Cell<f64>,
    bz_: Cell<f64>,
    th_: Cell<f64>,
    sfr_: JC<R<S14>>,
    sfh_: Cell<bool>,
}
impl Ld for S8 { fn ld(r: &mut Rd) -> Self { let _ = &r; S8 { w0_: Ld::ld(r), w_: Ld::ld(r), ev_: Ld::ld(r), nw_: Ld::ld(r), ch_: Ld::ld(r), L_: Ld::ld(r), g_: Ld::ld(r), wet_: Ld::ld(r), rb_: Ld::ld(r), sd_: Ld::ld(r), fz_: Ld::ld(r), key_: Ld::ld(r), kt_: Ld::ld(r), sw_: Ld::ld(r), cov_: Ld::ld(r), tx_: Ld::ld(r), gd_: Ld::ld(r), gv_: Ld::ld(r), gw_: Ld::ld(r), bell_: Ld::ld(r), bt_: Ld::ld(r), fk_: Ld::ld(r), lp_: Ld::ld(r), pan_: Ld::ld(r), rn_: Ld::ld(r), bz_: Ld::ld(r), th_: Ld::ld(r), sfr_: Ld::ld(r), sfh_: Ld::ld(r) } } }
pub struct S9 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S5>>,
    s_: JC<R<S27>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S13 {
    /// wn cu ai ov ci ms sn fg wv hi dr sl sf ha le sh fr op pu bz cd
    d: [Cell<f64>; 21],
    x: Extra<f64>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 21] = [Sym(187), Sym(175), Sym(192), Sym(174), Sym(176), Sym(178), Sym(185), Sym(179), Sym(186), Sym(193), Sym(180), Sym(183), Sym(184), Sym(182), Sym(195), Sym(181), Sym(190), Sym(196), Sym(191), Sym(194), Sym(189)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 187 => Some(0), 175 => Some(1), 192 => Some(2), 174 => Some(3), 176 => Some(4), 178 => Some(5), 185 => Some(6), 179 => Some(7), 186 => Some(8), 193 => Some(9), 180 => Some(10), 183 => Some(11), 184 => Some(12), 182 => Some(13), 195 => Some(14), 181 => Some(15), 190 => Some(16), 196 => Some(17), 191 => Some(18), 194 => Some(19), 189 => Some(20), _ => None } }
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
    c_: JC<Arr<Arr<f64>>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S18 {
    /// ov cu ci th ms fg dr sh ha sl sf sn wv wn lp cd fr pu ai hi bz le op
    d: [JC<Arr<f64>>; 23],
    x: Extra<Arr<f64>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S18: [Sym; 23] = [Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196)];
#[inline] fn K_S18_(k: Sym) -> Option<usize> { match k.0 { 174 => Some(0), 175 => Some(1), 176 => Some(2), 177 => Some(3), 178 => Some(4), 179 => Some(5), 180 => Some(6), 181 => Some(7), 182 => Some(8), 183 => Some(9), 184 => Some(10), 185 => Some(11), 186 => Some(12), 187 => Some(13), 188 => Some(14), 189 => Some(15), 190 => Some(16), 191 => Some(17), 192 => Some(18), 193 => Some(19), 194 => Some(20), 195 => Some(21), 196 => Some(22), _ => None } }
impl S18 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S18_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S18_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S19 {
    a_: Cell<f64>,
    r_: Cell<f64>,
    y_: Cell<f64>,
    v_: Cell<f64>,
    on_: Cell<f64>,
    b_: Cell<f64>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { a_: Ld::ld(r), r_: Ld::ld(r), y_: Ld::ld(r), v_: Ld::ld(r), on_: Ld::ld(r), b_: Ld::ld(r) } } }
pub struct S20 {
    /// ov cu ci th ms fg dr sh ha sl sf sn wv wn lp cd fr pu ai hi bz le op
    d: [Cell<[f64; 3]>; 23],
    x: Extra<[f64; 3]>,
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S20: [Sym; 23] = [Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193), Sym(194), Sym(195), Sym(196)];
#[inline] fn K_S20_(k: Sym) -> Option<usize> { match k.0 { 174 => Some(0), 175 => Some(1), 176 => Some(2), 177 => Some(3), 178 => Some(4), 179 => Some(5), 180 => Some(6), 181 => Some(7), 182 => Some(8), 183 => Some(9), 184 => Some(10), 185 => Some(11), 186 => Some(12), 187 => Some(13), 188 => Some(14), 189 => Some(15), 190 => Some(16), 191 => Some(17), 192 => Some(18), 193 => Some(19), 194 => Some(20), 195 => Some(21), 196 => Some(22), _ => None } }
impl S20 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S20_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S20_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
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
    w_: Cell<f64>,
    h_: Cell<f64>,
    A_: JC<Ta<u8>>,
    B_: JC<Ta<u8>>,
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 { w_: Ld::ld(r), h_: Ld::ld(r), A_: Ld::ld(r), B_: Ld::ld(r) } } }
pub struct S25 {
    on_: JC<Ta<u8>>,
    r_: JC<Ta<f32>>,
    g_: JC<Ta<f32>>,
    b_: JC<Ta<f32>>,
    a_: JC<Ta<f32>>,
    d_: JC<Ta<f32>>,
    l_: JC<Ta<f32>>,
    w_: JC<Ta<f32>>,
    s_: JC<Ta<f32>>,
    h_: JC<Ta<f32>>,
    list_: JC<Ta<i32>>,
}
impl Ld for S25 { fn ld(r: &mut Rd) -> Self { let _ = &r; S25 { on_: Ld::ld(r), r_: Ld::ld(r), g_: Ld::ld(r), b_: Ld::ld(r), a_: Ld::ld(r), d_: Ld::ld(r), l_: Ld::ld(r), w_: Ld::ld(r), s_: Ld::ld(r), h_: Ld::ld(r), list_: Ld::ld(r) } } }
pub struct S26 {
    /// g r w k t y c
    d: [JC<Arr<f64>>; 7],
    x: Extra<Arr<f64>>,
}
impl Ld for S26 { fn ld(r: &mut Rd) -> Self { let _ = &r; S26 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S26: [Sym; 7] = [Sym(105), Sym(116), Sym(121), Sym(109), Sym(118), Sym(123), Sym(101)];
#[inline] fn K_S26_(k: Sym) -> Option<usize> { match k.0 { 105 => Some(0), 116 => Some(1), 121 => Some(2), 109 => Some(3), 118 => Some(4), 123 => Some(5), 101 => Some(6), _ => None } }
impl S26 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S26_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S26_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S27 {
}
impl Ld for S27 { fn ld(r: &mut Rd) -> Self { let _ = &r; S27 {  } } }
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
    g___L1_306: u16,
    g___c_311: R<S9>,
    g___skip_313: Cell<bool>,
    g___dur_314: Cell<f64>,
    g___evd_315: Arr<R<S10>>,
    g_DATA_3701: Arr<R<S4>>,
    g_MAPS_3706: Arr<R<S3>>,
    g_NZ_3707: Ta<f32>,
    g_C64_3708: Sym,
    g_RAMP_3710: Arr<Arr<[f64; 3]>>,
    g_GAP_3711: Arr<f64>,
    g_BLT_3712: Arr<f64>,
    g_PUL_3713: Arr<Arr<[f64; 2]>>,
    g_PG_5948: Arr<Sym>,
    g_TB_5950: Arr<Arr<Arr<[f64; 3]>>>,
    g_ORB_5952: Arr<[f64; 3]>,
    g_KST_5953: Arr<[f64; 3]>,
    g_LV_5954: R<S18>,
    g_LT_5955: R<S20>,
    g_LK_5956: Arr<Sym>,
    g_NZ_5964: Ta<f32>,
    g_GA_5967: Ta<f32>,
    g_RR_5968: Ta<f32>,
    g_AN_5969: Ta<f32>,
    g_LENS_5970: Ta<i32>,
    g_GP_5971: Ta<i32>,
    g_OUT_5972: R<S25>,
    g_VIL_5975: Arr<[f64; 3]>,
    g_FIR_5976: Arr<[f64; 2]>,
    g_TN_5977: R<S25>,
    g_EM_5978: Arr<[f64; 3]>,
    g_CHIM_5979: Arr<[f64; 2]>,
    g_LAMP_5980: Arr<[f64; 2]>,
    g_UPL_5989: Ta<f32>,
    g_FRO_5990: Ta<f32>,
    g_BRE_5991: Ta<f32>,
    g_BS_5992: R<S25>,
    g_CUM3_5995: R<S24>,
    g_CUM_5996: R<S24>,
    g_CUM2_5997: R<S24>,
    g_SNAP_5999: Ta<u8>,
    g_LOCO_6011: Arr<Sym>,
    g_WAG_6012: Arr<Sym>,
    g_CLR_6013: Ta<f32>,
    g_LFC_6024: Arr<Arr<f64>>,
    g_HWY_6037: Ta<f32>,
}
impl Core for W {
    const ID: &'static str = "snowglobe";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___c_311: Ld::ld(r), g___skip_313: Ld::ld(r), g___dur_314: Ld::ld(r), g___evd_315: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_PG_5948: Ld::ld(r), g_TB_5950: Ld::ld(r), g_ORB_5952: Ld::ld(r), g_KST_5953: Ld::ld(r), g_LV_5954: Ld::ld(r), g_LT_5955: Ld::ld(r), g_LK_5956: Ld::ld(r), g_NZ_5964: Ld::ld(r), g_GA_5967: Ld::ld(r), g_RR_5968: Ld::ld(r), g_AN_5969: Ld::ld(r), g_LENS_5970: Ld::ld(r), g_GP_5971: Ld::ld(r), g_OUT_5972: Ld::ld(r), g_VIL_5975: Ld::ld(r), g_FIR_5976: Ld::ld(r), g_TN_5977: Ld::ld(r), g_EM_5978: Ld::ld(r), g_CHIM_5979: Ld::ld(r), g_LAMP_5980: Ld::ld(r), g_UPL_5989: Ld::ld(r), g_FRO_5990: Ld::ld(r), g_BRE_5991: Ld::ld(r), g_BS_5992: Ld::ld(r), g_CUM3_5995: Ld::ld(r), g_CUM_5996: Ld::ld(r), g_CUM2_5997: Ld::ld(r), g_SNAP_5999: Ld::ld(r), g_LOCO_6011: Ld::ld(r), g_WAG_6012: Ld::ld(r), g_CLR_6013: Ld::ld(r), g_LFC_6024: Ld::ld(r), g_HWY_6037: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (self.g___skip_313.get(), self.g___dur_314.get() as f64) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_961(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_960(&self) {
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

    fn f_open_592(&self, n_3751: f64) -> R<S3> {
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
        let mut k_2_7956: i64 = 0;
        let mut k_3_7957: i64 = 0;
        let mut k_4_7958: i64 = 0;
        let mut i_2_7959: i64 = 0;
        let mut i_3_7960: i64 = 0;
        let mut i_4_7961: i64 = 0;
        let mut p_2_7966: i64 = 0;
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
        i_2_7959 = 0;;
        'l2: while (i_2_7959 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_7959 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_7959 = i_2_7959 + 1;
        }
        i_3_7960 = 0;;
        'l3: while (i_3_7960 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_7960 = i_3_7960 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_7961 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_7961 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_7961 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_7961; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_7961, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_7961, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_7956 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_7961; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_7956) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_7957 = (H_3765.geti(i_4_7961) - p_3769);;
                    k_4_7958 = (if (k_3_7957 < (-1)) { 0 } else { (if (k_3_7957 < 0) { 1 } else { (if (k_3_7957 == 0) { 2 } else { (if (k_3_7957 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_7966 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_7961; let t6 = self.f_sym_594((4096 + (((p_2_7966 * 5) + k_4_7958) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
                }
                x_3755 = x_3755 + 1;
            }
            y_3756 = y_3756 + 1;
        }
        return { let t7 = n_3751; let t8 = R::new(S3 { A_: JC::new(A_3764.clone()), H_: JC::new(H_3765.clone()), U_: JC::new(U_3766.clone()) }); self.g_MAPS_3706.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4015: i64 = 0;
        i_4015 = 0;
        'l1: while (i_4015 < 11) {
            let _ = self.f_open_592((i_4015 as f64));
            i_4015 = i_4015 + 1;
        }
    }

    fn f_evCtx_154(&self, o_1425: &R<S0>, c_1426: &R<S9>) -> R<S2> {
        return R::new(S2 { o_: JC::new(o_1425.clone()), tod_: Cell::new(o_1425.tod_.get()), day_: Cell::new((o_1425.tod_.get() == Sym(130))), dusk_: Cell::new((o_1425.tod_.get() == Sym(131))), night_: Cell::new((o_1425.tod_.get() == Sym(132))), wx_: Cell::new(o_1425.wx_.get()), wind_: Cell::new(o_1425.wind_.get()), haze_: Cell::new(o_1425.haze_.get()), lights_: Cell::new(o_1425.lights_.get()), rain_: Cell::new(((o_1425.wx_.get() == Sym(133)) || (o_1425.wx_.get() == Sym(134)))), snow_: Cell::new((o_1425.wx_.get() == Sym(135))), storm_: Cell::new((o_1425.wx_.get() == Sym(134))), clear_: Cell::new((o_1425.wx_.get() == Sym(136))), t_: Cell::new(c_1426.t_.get()), dt_: Cell::new({ let t0 = c_1426.dt_.get(); if tr(t0) { t0 } else { 0.05 } }), wf_: Cell::new((o_1425.wind_.get() / 40.0)) });
    }

    fn f_setClip_18(&self, x_367: i64, y_368: i64, w_369: i64, h_370: i64) {
        self.g_clip_6.x0_.set((0.max(x_367) as f64));;
        self.g_clip_6.y0_.set((0.max(y_368) as f64));;
        self.g_clip_6.x1_.set((128.min((x_367 + w_369)) as f64));;
        self.g_clip_6.y1_.set((64.min((y_368 + h_370)) as f64));;
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2(&self, v_322: f64, a_323: f64, b_324: f64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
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
        let mut c_2_6810: Arr<f64> = <Arr<f64>>::u();
        c_2_6810 = self.f_C_1(&c_343);;
        r_344 = self.f_lin_9(c_2_6810.get(0));
        g_345 = self.f_lin_9(c_2_6810.get(1));
        b_346 = self.f_lin_9(c_2_6810.get(2));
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
        let mut l_2_6811: f64 = f64::NAN;
        let mut m_2_6812: f64 = f64::NAN;
        let mut s_2_6813: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_6811 = ((l_351 * l_351) * l_351);;
        m_2_6812 = ((m_352 * m_352) * m_352);;
        s_2_6813 = ((s_353 * s_353) * s_353);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6811) - (3.3077115913 * m_2_6812)) + (0.2309699292 * s_2_6813))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6811) + (2.6097574011 * m_2_6812)) - (0.3413193965 * s_2_6813))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6811) - (0.7034186147 * m_2_6812)) + (1.707614701 * s_2_6813))) as f64)]);
    }

    fn f_mixLab_14(&self, a_355: &Arr<f64>, b_356: &Arr<f64>, t_357: f64) -> Arr<f64> {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(&a_355);
        B_359 = self.f_labOf_13(&b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<Arr<f64>> {
        let mut k_720: Arr<R<S17>> = <Arr<R<S17>>>::u();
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

    fn f_wk_88(&self, c_817: &R<S9>, o_818: &R<S0>) -> R<S12> {
        let mut s_819: R<S7> = <R<S7>>::u();
        let mut T_820: R<S15> = <R<S15>>::u();
        let mut dt_821: f64 = f64::NAN;
        let mut t_822: f64 = f64::NAN;
        let mut storm_823: bool = false;
        let mut kk_824: f64 = f64::NAN;
        let mut wf_825: f64 = f64::NAN;
        let mut el_826: f64 = f64::NAN;
        s_819 = c_817.st_.r().wk_.get();
        if !s_819.clone().some() {
            s_819 = { let t0 = c_817.st_.get(); let t1 = R::new(S7 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_818.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_818.wx_.get() == Sym(134)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_818.wx_.get() == Sym(135)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_820 = { let t2 = self.g_TOD_84.dg(o_818.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_821 = m::min(0.1, { let t3 = c_817.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_822 = c_817.t_.get();
        storm_823 = (o_818.wx_.get() == Sym(134));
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
        {  let t16 = self.f_clamp_2((s_819.sa_.get() + (dt_821 * (if (o_818.wx_.get() == Sym(135)) { 0.04 } else { (if ((o_818.wx_.get() == Sym(133)) || storm_823) { (-0.08) } else { (-0.015) }) }))), 0.0, 1.0); s_819.sa_.set(t16); };
        el_826 = s_819.el_.get();
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S7> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2(((el_826 + 0.12) / 0.15), 0.0, 1.0); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2((el_826 / 0.5), 0.0, 1.0); let t26: f64 = self.f_clamp_2(((-el_826) / 0.25), 0.0, 1.0); let t27: f64 = self.f_clamp_2((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0.0, 1.0); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(133)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(135)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(136)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S12 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_hsh_622_0(&self, n_4188: f64) -> f64 {
        let mut n_2_8148: f64 = f64::NAN;
        n_2_8148 = (m::sin(((n_4188 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8148 - (i64f(m::floor(n_2_8148)) as f64));
    }

    fn f_smooth01_150_0(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0.0, 1.0);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_Q1_922(&self, tb_6442: &Arr<[f64; 3]>, act_6392: &Arr<f64>, w_6400: &Ta<f64>, sum_6393: f64, T0_6396: f64, T1_6397: f64, T2_6398: f64) -> f64 {
        let mut r_6443: f64 = f64::NAN;
        let mut m_6444: i64 = 0;
        let mut f_6445: [f64; 3] = <[f64; 3]>::u();
        r_6443 = 1e-9;
        m_6444 = 0;;
        'l1: while (m_6444 < act_6392.len()) {
            f_6445 = tb_6442.getf(act_6392.get(m_6444));
            r_6443 = (r_6443 + ((w_6400.getf(act_6392.get(m_6444)) / sum_6393) * (((f_6445[0] * T0_6396) + (f_6445[1] * T1_6397)) + (f_6445[2] * T2_6398))));;
            m_6444 = m_6444 + 1;
        }
        return r_6443;
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2(((p_1389 - a_1390) / (b_1391 - a_1390)), 0.0, 1.0);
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

    fn f_make_595(&self, c_3781: &R<S21>) -> R<S14> {
        let mut f_3782: R<S14> = <R<S14>>::u();
        f_3782 = R::new(S14 { m_: JC::new(<R<S22>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(140)) { 1.0 } else { (if (c_3781.size_.get() == Sym(141)) { 0.66 } else { (if (c_3781.size_.get() == Sym(139)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_7969: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_7969 = (K_3787 - 1);;
        'l2: while (i_2_7969 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_7969) * ((i_2_7969 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_7969);;
            o_3799.set(i_2_7969, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_7969 = i_2_7969 - 1;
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
        let mut j_2_7953: i64 = 0;
        let mut f_2_7954: f64 = f64::NAN;
        let mut g_2_7955: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_7954 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_7955 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_7953 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_7954)) + (l_g_NZ_3707.get((a_3749 + j_2_7953)) * f_2_7954)) * (1.0 - g_2_7955)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_7954)) + (l_g_NZ_3707.get((b_3750 + j_2_7953)) * f_2_7954)) * g_2_7955));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S14>) {
        let mut k_3801: R<S4> = <R<S4>>::u();
        let mut M_3802: R<S3> = <R<S3>>::u();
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
        let mut m_3828: R<S22> = <R<S22>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_7972: i64 = 0;
        let mut y_3_7973: i64 = 0;
        let mut y_4_7974: i64 = 0;
        let mut y_5_7975: i64 = 0;
        let mut y_6_7976: i64 = 0;
        let mut x_3_7978: i64 = 0;
        let mut x_4_7979: i64 = 0;
        let mut x_5_7980: i64 = 0;
        let mut d_3_7982: f64 = f64::NAN;
        let mut c_3_7984: i64 = 0;
        let mut c_4_7985: i64 = 0;
        let mut c_5_7986: i64 = 0;
        let mut b_3_7988: f64 = f64::NAN;
        let mut a_3_7990: f64 = f64::NAN;
        let mut a_4_7991: f64 = f64::NAN;
        let mut i_3_7993: i64 = 0;
        let mut i_4_7994: i64 = 0;
        let mut i_5_7995: i64 = 0;
        let mut p_3_7997: i64 = 0;
        let mut p_4_7998: f64 = f64::NAN;
        let mut j_3_8000: i64 = 0;
        let mut j_4_8001: i64 = 0;
        let mut q_3_8003: i64 = 0;
        let mut q_4_8004: f64 = f64::NAN;
        let mut g_3_8006: i64 = 0;
        let mut g_4_8007: f64 = f64::NAN;
        let mut g_5_8008: f64 = f64::NAN;
        let mut g_6_8009: f64 = f64::NAN;
        let mut g_7_8010: f64 = f64::NAN;
        let mut g_8_8011: f64 = f64::NAN;
        let mut e_3_8013: f64 = f64::NAN;
        let mut e_4_8014: R<S23> = <R<S23>>::u();
        let mut hi_3_8017: f64 = f64::NAN;
        let mut lo_3_8019: f64 = f64::NAN;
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
                g_3_8006 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_8006, (a_3817 / d_3820));;
                    H_3826.set(g_3_8006, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_8006, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_8013 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_8013 > 1.01) {
            i_3_7993 = 0;;
            'l5: while (i_3_7993 < A_3825.len()) {
                { let t0 = i_3_7993; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_7993) - 0.45) * e_3_8013)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_7993; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_7993) - 0.4) * e_3_8013)), 0, 1); U_3827.set(t2, t3); };
                i_3_7993 = i_3_7993 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S22 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S23>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_7978 = 0;;
        'l6: while (x_3_7978 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_7978; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_7978; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_7972 = 0;;
            'l7: while (y_2_7972 < h_3810) {
                if (A_3825.get(((((y_2_7972 + 1) * s_3811) + x_3_7978) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_7978) < 0) {
                        m_3828.ty_.r().seti(x_3_7978, y_2_7972);;
                    }
                    m_3828.by_.r().seti(x_3_7978, y_2_7972);;
                }
                y_2_7972 = y_2_7972 + 1;
            }
            x_3_7978 = x_3_7978 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S23>>::of(vec![]));;
        i_4_7994 = 0;;
        'l8: while (i_4_7994 < 2) {
            c_3_7984 = 0;; y_3_7973 = 1;;
            'l9: while (y_3_7973 <= h_3810) {
                if (A_3825.get(((y_3_7973 * s_3811) + (if (i_4_7994 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_7984 = c_3_7984 + 1;
                }
                y_3_7973 = y_3_7973 + 1;
            }
            q_3_8003 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_7994; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_7984 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_7984 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8014 = R::new(S23 { p_: JC::new(Ta::<i32>::new(((q_3_8003 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8003 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8003 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8003 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_8014.clone());
            d_3_7982 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_7994 * 40) as f64));;
            x_4_7979 = 0;;
            'l10: while (x_4_7979 < q_3_8003) {
                u_3806 = (((x_4_7979 as f64) + 0.5) / (q_3_8003 as f64));;
                j_3_8000 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_7979 as f64) * 1.35)))));;
                if (i_4_7994 != 0) {
                    j_3_8000 = ((w_3809 - 1) - j_3_8000);;
                }
                g_4_8007 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_7990 = self.f_cl_590_1((m::pow(g_4_8007, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_7979 as f64) * 0.17) / sx_3807) + d_3_7982), 3.0) * 2.0) + self.f_nz_591(((((x_4_7979 as f64) * 0.45) / sx_3807) + d_3_7982), 9.0))))), 0.05, 1);;
                a_4_7991 = (1.0 - ((1.0 - a_3_7990) * m::min(1.0, ((x_4_7979 as f64) / 3.0))));;
                b_3_7988 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_7979 as f64) * 0.09) / sx_3807) + d_3_7982), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_7974 = (h_3810 - 1);;
                'l11: while (y_4_7974 >= 0) {
                    if (A_3825.get(((((y_4_7974 + 1) * s_3811) + j_3_8000) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_7974 as f64);;
                        }
                        lo_3830 = (y_4_7974 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_7974 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_7974 = y_4_7974 - 1;
                }
                if ((x_4_7979 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_7979 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_8014.m_.r().set(x_4_7979, (0.85 * m::min(1.0, (((x_4_7979 + 1) as f64) / 4.0))));;
                y_5_7975 = 0;;
                'l12: while (y_5_7975 < h_3810) {
                    'c12: {
                        g_5_8008 = (b_3_7988 + ((((y_5_7975 as f64) + 0.5) - b_3_7988) / (if ((y_5_7975 as f64) < b_3_7988) { a_4_7991 } else { (0.2 + (0.8 * a_4_7991)) })));;
                        p_3_7997 = i64f(m::floor(g_5_8008));;
                        if (((p_3_7997 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_7997 > (-5))) {
                            p_3_7997 = 0;;
                        }
                        c_4_7985 = ((y_5_7975 * q_3_8003) + x_4_7979);;
                        if ((p_3_7997 < 0) || (p_3_7997 >= h_3810)) {
                            e_4_8014.k_.r().seti(c_4_7985, 0);;
                            break 'c12;
                        }
                        e_4_8014.p_.r().seti(c_4_7985, ((p_3_7997 * w_3809) + j_3_8000));;
                        g_6_8009 = ((0.5 + (self.f_nz_591((((((x_4_7979 as f64) * 0.1) / sx_3807) + ((y_5_7975 as f64) * 0.05)) + d_3_7982), ((((y_5_7975 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_7979 as f64) * 0.31) / sx_3807) + d_3_7982), ((((y_5_7975 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_8014.k_.get(); let t15 = c_4_7985; let t16 = self.f_cl_590_0((((g_6_8009 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_7997 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_8014.k_.get(); let t18 = c_4_7985; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_7979 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8010 = self.f_cl_590_0((((p_3_7997 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_8014.v_.get(); let t22 = c_4_7985; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8010)) + (0.4 * self.f_nz_591(((((x_4_7979 as f64) * 0.13) / sx_3807) + d_3_7982), ((((y_5_7975 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_7994 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_7975 = y_5_7975 + 1;
                }
                x_4_7979 = x_4_7979 + 1;
            }
            i_4_7994 = i_4_7994 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_7995 = 0;;
        'l13: while (i_5_7995 < 2) {
            if !tr(m_3828.L_.r().get(i_5_7995)) {
                y_6_7976 = 0;;
                'l14: while (y_6_7976 < h_3810) {
                    'c14: {
                        x_5_7980 = 0;;
                        'l15: while ((x_5_7980 < w_3809) && (A_3825.get((((y_6_7976 + 1) * s_3811) + (if (i_5_7995 != 0) { (w_3809 - x_5_7980) } else { (x_5_7980 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_7976 * w_3809) + (if (i_5_7995 != 0) { ((w_3809 - 1) - x_5_7980) } else { x_5_7980 })), 1);;
                            x_5_7980 = x_5_7980 + 1;
                        }
                        if (x_5_7980 >= w_3809) {
                            break 'c14;
                        }
                        j_4_8001 = 0;;
                        'l16: while ((j_4_8001 < 26) && ((x_5_7980 + j_4_8001) < w_3809)) {
                            c_5_7986 = (if (i_5_7995 != 0) { (((w_3809 - 1) - x_5_7980) - j_4_8001) } else { (x_5_7980 + j_4_8001) });;
                            g_8_8011 = ((0.45 + (self.f_nz_591(((((c_5_7986 as f64) * 0.09) / sx_3807) + ((i_5_7995 * 40) as f64)), ((((y_6_7976 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_7986 as f64) * 0.3) / sx_3807), ((((y_6_7976 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_7976 * w_3809) + c_5_7986); let t26 = m::max(m_3828.F_.r().get(((y_6_7976 * w_3809) + c_5_7986)), (1.0 - self.f_cl_590_0((((j_4_8001 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_8011, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_7976 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_7986 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_7976 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8001 = j_4_8001 + 1;
                        }
                    }
                    y_6_7976 = y_6_7976 + 1;
                }
            }
            i_5_7995 = i_5_7995 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_7998 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_8004 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_7998) + (((v3_3805 - 0.5) * q_4_8004) * 0.4)));;
        lo_3_8019 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_8017 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_8019 = { let a_ = f_3800.rest_.get(); hi_3_8017 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_8019, hi_3_8017))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S14>, w_3835: f64, t_3836: f64) -> R<S14> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S22> = <R<S22>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_8020: f64 = f64::NAN;
        let mut p_2_8021: i64 = 0;
        let mut p_3_8022: f64 = f64::NAN;
        let mut p_4_8023: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8024: i64 = 0;
        let mut a_3_8025: f64 = f64::NAN;
        let mut u_2_8026: f64 = f64::NAN;
        let mut u_3_8027: f64 = f64::NAN;
        let mut u_4_8028: f64 = f64::NAN;
        let mut i_3_8030: i64 = 0;
        let mut k_3_8032: f64 = f64::NAN;
        let mut k_4_8033: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8020 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_8020 < 0.004) {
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
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8020) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_8020);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_8020);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_8020 < 0.004)) {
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
        if ((w_2_8020 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_8020 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_8024 = 0;;
            'l1: while (a_2_8024 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_8024 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_8021 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_8021 > 0) && ((p_2_8021 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_8021) - m_3842.ty_.r().geti(p_2_8021)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8024 = a_2_8024 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_8022 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_8022) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_8022) as f64)) + (((m_3842.by_.r().getif(p_3_8022) - m_3842.ty_.r().getif(p_3_8022)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_8025 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_8023 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_8023 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8030 = 0;;
            'l2: while (i_3_8030 < p_4_8023.len()) {
                'c2: {
                    u_2_8026 = (f_3834.ub_.get() - p_4_8023.at(i_3_8030)[0]);;
                    if (u_2_8026 < 0.0) {
                        break 'c2;
                    }
                    u_3_8027 = ((if (u_2_8026 < 0.07) { (u_2_8026 / 0.07) } else { m::exp(((-(u_2_8026 - 0.07)) * 4.2)) }) * p_4_8023.at(i_3_8030)[1]);;
                    if (u_3_8027 >= a_3_8025) {
                        a_3_8025 = u_3_8027;;
                        {  let t16 = ((if (((i_3_8030 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_8030) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_8030 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_8030 = i_3_8030 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_8028 = ((f_3834.ub_.get() - p_4_8023.at(1)[0]) - 0.03);;
                k_3_8032 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_8028 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_8028 < k_3_8032) { 1.0 } else { m::exp(((-(u_4_8028 - k_3_8032)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8033 = (self.f_cl_590_0(((w_2_8020 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_8025 < 0.02) { 1e-9 } else { (a_3_8025 * k_4_8033) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8033)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0.0, 1.0);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_mix_615(&self, a_4148: &Arr<f64>, b_4149: &Arr<f64>, t_4150: f64) -> Arr<f64> {
        let mut a_4148 = a_4148.clone();
        let mut b_4149 = b_4149.clone();
        return Arr::<f64>::of(vec![((i32f(((a_4148.get(0) + ((b_4149.get(0) - a_4148.get(0)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(1) + ((b_4149.get(1) - a_4148.get(1)) * t_4150)) + 0.5)) | i32i(0)) as f64), ((i32f(((a_4148.get(2) + ((b_4149.get(2) - a_4148.get(2)) * t_4150)) + 0.5)) | i32i(0)) as f64)]);
    }

    fn f_span_616_0(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: i64) {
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

    fn f_hsh_622_1(&self, n_4188: i64) -> f64 {
        let mut n_2_8148: f64 = f64::NAN;
        n_2_8148 = (m::sin((((n_4188 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8148 - (i64f(m::floor(n_2_8148)) as f64));
    }

    fn f_span_616_1(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: [f64; 3], a_4155: f64) {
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

    fn f_px_617_0(&self, x_4161: f64, y_4162: f64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_nz_877_0(&self, x_6057: f64, y_6058: f64) -> f64 {
        let l_g_NZ_5964 = self.g_NZ_5964.sl();
        return l_g_NZ_5964.get((((i32i((i32f((y_6058 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6057 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_deck_911(&self, L9_6266: f64, t_6267: f64, c0_6268: &Arr<f64>, c1_6269: &Arr<f64>, th_6270: f64, wk9_6271: f64) {
        let mut F_6272: Ta<u8> = <Ta<u8>>::u();
        let mut x_6273: i64 = 0;
        let mut y_6274: i64 = 0;
        let mut v_6275: f64 = f64::NAN;
        let mut i_6276: i64 = 0;
        let mut q_6277: f64 = f64::NAN;
        let mut c_6278: Arr<f64> = <Arr<f64>>::u();
        let mut a_6279: f64 = f64::NAN;
        let mut v_2_8986: f64 = f64::NAN;
        F_6272 = self.g_fb_5.clone();
        if (L9_6266 < 0.01) {
            return;
        }
        y_6274 = 0;;
        'l1: while (y_6274 < 41) {
            q_6277 = ((th_6270 + (0.24 * ((y_6274 as f64) / 41.0))) + ((1.0 - L9_6266) * 0.32));;
            x_6273 = 0;;
            'l2: while (x_6273 < 128) {
                'c2: {
                    v_6275 = self.f_nz_877_0(((((x_6273 as f64) * 0.8) + (t_6267 * wk9_6271)) + ((y_6274 as f64) * 0.5)), (((y_6274 as f64) * 1.25) + 3.0));;
                    if (v_6275 < q_6277) {
                        break 'c2;
                    }
                    i_6276 = (((y_6274 * 128) + x_6273) * 3);;
                    v_2_8986 = (v_6275 - q_6277);;
                    c_6278 = (if (v_2_8986 > 0.14) { c1_6269.clone() } else { c0_6268.clone() });
                    a_6279 = (if (v_2_8986 > 0.14) { 0.85 } else { 0.55 });
                    { let t0 = i_6276; let t1 = F_6272.geti(t0); let t2 = ((t1 as f64) + ((c_6278.get(0) - (F_6272.geti(i_6276) as f64)) * a_6279)); F_6272.set(t0, t2);  };
                    { let t3 = (i_6276 + 1); let t4 = F_6272.geti(t3); let t5 = ((t4 as f64) + ((c_6278.get(1) - (F_6272.geti((i_6276 + 1)) as f64)) * a_6279)); F_6272.set(t3, t5);  };
                    { let t6 = (i_6276 + 2); let t7 = F_6272.geti(t6); let t8 = ((t7 as f64) + ((c_6278.get(2) - (F_6272.geti((i_6276 + 2)) as f64)) * a_6279)); F_6272.set(t6, t8);  };
                }
                x_6273 = x_6273 + 1;
            }
            y_6274 = y_6274 + 1;
        }
    }

    fn f_lerp_3_0(&self, a_325: i64, b_326: f64, t_327: f64) -> f64 {
        return ((a_325 as f64) + ((b_326 - (a_325 as f64)) * t_327));
    }

    fn f_addpx_621(&self, x_4182: i64, y_4183: i64, c_4184: &Arr<f64>, a_4185: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut c_4184 = c_4184.clone();
        let mut i_4186: i64 = 0;
        let mut v_4187: f64 = f64::NAN;
        let mut x_2_8144: i64 = 0;
        let mut y_2_8145: i64 = 0;
        let mut v_2_8146: f64 = f64::NAN;
        let mut v_3_8147: f64 = f64::NAN;
        x_2_8144 = ((i32i((x_4182 + 512)) | i32i(0)) - 512);;
        y_2_8145 = ((i32i((y_4183 + 512)) | i32i(0)) - 512);;
        if (((((x_2_8144 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8144 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_8145 as f64) < self.g_clip_6.y0_.get())) || ((y_2_8145 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        i_4186 = (((y_2_8145 * 128) + x_2_8144) * 3);
        v_4187 = ((l_g_fb_5.geti(i_4186) as f64) + (c_4184.get(0) * a_4185));;
        l_g_fb_5.set(i_4186, (if (v_4187 > 255.0) { 255.0 } else { v_4187 }));;
        v_2_8146 = ((l_g_fb_5.geti((i_4186 + 1)) as f64) + (c_4184.get(1) * a_4185));;
        l_g_fb_5.set((i_4186 + 1), (if (v_2_8146 > 255.0) { 255.0 } else { v_2_8146 }));;
        v_3_8147 = ((l_g_fb_5.geti((i_4186 + 2)) as f64) + (c_4184.get(2) * a_4185));;
        l_g_fb_5.set((i_4186 + 2), (if (v_3_8147 > 255.0) { 255.0 } else { v_3_8147 }));;
    }

    fn f_pool_642_0(&self, cx_4347: i64, cy_4348: i64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_8192: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_8192 = self.f_C_1(&col_4350);;
        y_4353 = (cy_4348 - r_4349);;
        'l1: while (y_4353 <= (cy_4348 + r_4349)) {
            x_4352 = (cx_4347 - r_4349);;
            'l2: while (x_4352 <= (cx_4347 + r_4349)) {
                d_4354 = (1.0 - (((((x_4352 - cx_4347) * (x_4352 - cx_4347)) + ((y_4353 - cy_4348) * (y_4353 - cy_4348))) as f64) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_8192, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_span_616_2(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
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
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_ell_638(&self, cx_4295: f64, cy_4296: f64, rx_4297: f64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: f64) {
        let mut m_4301: f64 = f64::NAN;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_8170: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8171: f64 = f64::NAN;
        a_2_8171 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_8170 = self.f_C_1(&col_4299);;
        m_4301 = m::min(rx_4297, ry_4298);
        x0_4304 = i64f(m::floor(((cx_4295 - rx_4297) - 1.0)));
        x1_4305 = i64f(m::ceil(((cx_4295 + rx_4297) + 1.0)));
        y0_4306 = i64f(m::floor(((cy_4296 - ry_4298) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + ry_4298) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - cx_4295) / rx_4297);
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / ry_4298);
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * m_4301) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617_1(x_4302, y_4303, &col_2_8170, (if (d_4310 >= 1.0) { a_2_8171 } else { (d_4310 * a_2_8171) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_pool_642_1(&self, cx_4347: i64, cy_4348: f64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_8192: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_8192 = self.f_C_1(&col_4350);;
        y_4353 = i64f(m::floor((cy_4348 - (r_4349 as f64))));;
        'l1: while ((y_4353 as f64) <= (cy_4348 + (r_4349 as f64))) {
            x_4352 = (cx_4347 - r_4349);;
            'l2: while (x_4352 <= (cx_4347 + r_4349)) {
                d_4354 = (1.0 - (((((x_4352 - cx_4347) * (x_4352 - cx_4347)) as f64) + (((y_4353 as f64) - cy_4348) * ((y_4353 as f64) - cy_4348))) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_8192, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_evOf_161(&self, c_1468: &R<S9>, ident_1469: Sym) -> R<S1> {
        let mut S_1470: R<S6> = <R<S6>>::u();
        let mut a_1471: R<S1> = <R<S1>>::u();
        S_1470 = c_1468.st_.r().ev_.get();
        a_1471 = (if S_1470.clone().some() { S_1470.act_.get() } else { <R<S1>>::u() });
        return (if (a_1471.clone().some() && (a_1471.d_.r().id_.get() == ident_1469)) { a_1471.clone() } else { <R<S1>>::u() });
    }

    fn f_smooth01_150_3(&self, p_1389: f64, a_1390: f64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2(((p_1389 - a_1390) / ((b_1391 as f64) - a_1390)), 0.0, 1.0);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_env_151(&self, p_1393: f64, a_1394: f64, b_1395: f64) -> f64 {
        return (self.f_smooth01_150_2(p_1393, 0, a_1394) * (1.0 - self.f_smooth01_150_3(p_1393, b_1395, 1)));
    }

    fn f_px_20(&self, x_371: i64, y_372: i64, c_373: &Arr<f64>, a_374: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_375: i64 = 0;
        let mut x_2_6815: i64 = 0;
        let mut y_2_6816: i64 = 0;
        let mut c_2_6817: Arr<f64> = <Arr<f64>>::u();
        x_2_6815 = x_371;;
        y_2_6816 = y_372;;
        if (((((x_2_6815 as f64) < self.g_clip_6.x0_.get()) || ((x_2_6815 as f64) >= self.g_clip_6.x1_.get())) || ((y_2_6816 as f64) < self.g_clip_6.y0_.get())) || ((y_2_6816 as f64) >= self.g_clip_6.y1_.get())) {
            return;
        }
        c_2_6817 = self.f_C_1(&c_373);;
        i_375 = (((y_2_6816 * 128) + x_2_6815) * 3);
        if (a_374.is_nan() || (a_374 >= 1.0)) {
            l_g_fb_5.set(i_375, c_2_6817.get(0));;
            l_g_fb_5.set((i_375 + 1), c_2_6817.get(1));;
            l_g_fb_5.set((i_375 + 2), c_2_6817.get(2));;
        } else {
            if (a_374 > 0.0) {
                l_g_fb_5.seti(i_375, (i32f((((l_g_fb_5.geti(i_375) as f64) + ((c_2_6817.get(0) - (l_g_fb_5.geti(i_375) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 1), (i32f((((l_g_fb_5.geti((i_375 + 1)) as f64) + ((c_2_6817.get(1) - (l_g_fb_5.geti((i_375 + 1)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
                l_g_fb_5.seti((i_375 + 2), (i32f((((l_g_fb_5.geti((i_375 + 2)) as f64) + ((c_2_6817.get(2) - (l_g_fb_5.geti((i_375 + 2)) as f64)) * a_374)) + 0.5)) | i32i(0)));;
            }
        }
    }

    fn f_arc_29(&self, cx_437: i64, cy_438: i64, r_439: i64, a0_440: f64, a1_441: i64, c_442: &Arr<f64>, a_443: f64, th_444: i64) {
        let mut R_445: f64 = f64::NAN;
        let mut lo_446: f64 = f64::NAN;
        let mut k_447: i64 = 0;
        let mut span_448: f64 = f64::NAN;
        let mut j_449: i64 = 0;
        let mut i_450: i64 = 0;
        let mut d_451: f64 = f64::NAN;
        let mut ang_452: f64 = f64::NAN;
        let mut rel_453: f64 = f64::NAN;
        let mut th_2_6834: i64 = 0;
        th_2_6834 = { let t0 = th_444; if (t0 != 0) { t0 } else { 1 } };;
        R_445 = ((r_439 as f64) + 0.5);
        lo_446 = (R_445 - (th_2_6834 as f64));
        k_447 = (r_439 + 1);
        span_448 = ((a1_441 as f64) - a0_440);
        j_449 = (-k_447);
        'l1: while (j_449 <= k_447) {
            i_450 = (-k_447);
            'l2: while (i_450 <= k_447) {
                d_451 = m::sqrt((((i_450 * i_450) + (j_449 * j_449)) as f64));
                if ((d_451 <= R_445) && (d_451 > lo_446)) {
                    ang_452 = m::atan2((j_449 as f64), (i_450 as f64));
                    rel_453 = ((((ang_452 - a0_440) % 6.283185307179586) + 6.283185307179586) % 6.283185307179586);
                    if (rel_453 <= span_448) {
                        self.f_px_20((cx_437 + i_450), (cy_438 + j_449), &c_442, a_443);
                    }
                }
                i_450 = i_450 + 1;
            }
            j_449 = j_449 + 1;
        }
    }

    fn f_cpal_927(&self, f_6456: i64, cd_6431: &Arr<f64>, ct_6430: &Arr<f64>) -> Arr<f64> {
        let mut a0_6457: Arr<f64> = <Arr<f64>>::u();
        let mut a1_6458: Arr<f64> = <Arr<f64>>::u();
        let mut a2_6459: Arr<f64> = <Arr<f64>>::u();
        let mut a3_6460: Arr<f64> = <Arr<f64>>::u();
        a0_6457 = self.f_mix_615(&cd_6431, &ct_6430, 0.0);
        a1_6458 = self.f_mix_615(&cd_6431, &ct_6430, 0.36);
        a2_6459 = self.f_mix_615(&cd_6431, &ct_6430, 0.7);
        a3_6460 = ct_6430.clone();
        if (f_6456 > 0) {
            a0_6457 = self.f_mix_615(&a0_6457, &Arr::of(vec![216.0, 192.0, 255.0]), ((f_6456 as f64) * 0.4));;
            a1_6458 = self.f_mix_615(&a1_6458, &Arr::of(vec![240.0, 220.0, 255.0]), ((f_6456 as f64) * 0.7));;
            a2_6459 = self.f_mix_615(&a2_6459, &Arr::of(vec![255.0, 240.0, 255.0]), ((f_6456 as f64) * 0.8));;
        }
        return ((Arr::<f64>::of(vec![])).concat(&a0_6457).concat(&a1_6458).concat(&a2_6459).concat(&a3_6460)).map(|b0_: f64, b1_: i64| -> f64 { let mut v__6461: f64 = b0_;         return v__6461;
 });
    }

    fn f_drawCloud_908(&self, M_6205: &R<S24>, x0_6206: f64, y0_6207: f64, k_6208: f64, pal_6209: &Arr<f64>, y1_6210: i64) {
        let mut A_6211: Ta<u8> = <Ta<u8>>::u();
        let mut B_6212: Ta<u8> = <Ta<u8>>::u();
        let mut w_6213: f64 = f64::NAN;
        let mut x_6214: i64 = 0;
        let mut y_6215: i64 = 0;
        let mut a_6216: i64 = 0;
        let mut b_6217: i64 = 0;
        let mut i_6218: i64 = 0;
        let mut F_6219: Ta<u8> = <Ta<u8>>::u();
        let mut x0_2_8957: i64 = 0;
        let mut y0_2_8958: i64 = 0;
        let mut a_2_8960: i64 = 0;
        let mut b_2_8962: i64 = 0;
        x0_2_8957 = i64f(m::round(x0_6206));;
        y0_2_8958 = i64f(m::round(y0_6207));;
        A_6211 = M_6205.A_.get();
        B_6212 = M_6205.B_.get();
        w_6213 = M_6205.w_.get();
        F_6219 = self.g_fb_5.clone();
        y_6215 = 0;;
        'l1: while ((y_6215 as f64) < M_6205.h_.get()) {
            'c1: {
                if (((y_6215 + y0_2_8958) < 0) || ((y_6215 + y0_2_8958) >= y1_6210)) {
                    break 'c1;
                }
                x_6214 = 0;;
                'l2: while ((x_6214 as f64) < w_6213) {
                    'c2: {
                        a_6216 = A_6211.getif((((y_6215 as f64) * w_6213) + (x_6214 as f64)));;
                        if ((!(a_6216 != 0) || ((x_6214 + x0_2_8957) < 0)) || ((x_6214 + x0_2_8957) >= 128)) {
                            break 'c2;
                        }
                        b_6217 = B_6212.getif((((y_6215 as f64) * w_6213) + (x_6214 as f64)));;
                        i_6218 = (((((y_6215 + y0_2_8958) * 128) + x_6214) + x0_2_8957) * 3);;
                        a_2_8960 = ((a_6216 * 3) - 3);;
                        b_2_8962 = ((b_6217 * 3) - 3);;
                        F_6219.set(i_6218, (pal_6209.get(a_2_8960) + ((pal_6209.get(b_2_8962) - pal_6209.get(a_2_8960)) * k_6208)));;
                        F_6219.set((i_6218 + 1), (pal_6209.get((a_2_8960 + 1)) + ((pal_6209.get((b_2_8962 + 1)) - pal_6209.get((a_2_8960 + 1))) * k_6208)));;
                        F_6219.set((i_6218 + 2), (pal_6209.get((a_2_8960 + 2)) + ((pal_6209.get((b_2_8962 + 2)) - pal_6209.get((a_2_8960 + 2))) * k_6208)));;
                    }
                    x_6214 = x_6214 + 1;
                }
            }
            y_6215 = y_6215 + 1;
        }
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S14>, hw_3881: [f64; 3], sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_8050: f64 = f64::NAN;
        let mut u_4_8052: f64 = f64::NAN;
        let mut n_2_8054: i64 = 0;
        let mut n_3_8055: i64 = 0;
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
                n_2_8054 = 0;;
                'l3: while (n_2_8054 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_8054), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_8054) * hw_3881[0]) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_8054) * hw_3881[1])) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_8054) * hw_3881[2])));;
                    n_2_8054 = n_2_8054 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_8050 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_8050)) + (self.f_lum_601(&b_3890) * u_2_8050)));;
                    n_3_8055 = 0;;
                    'l4: while (n_3_8055 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_8055) * (1.0 - u_2_8050)) + (b_3890.get(n_3_8055) * u_2_8050)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_8055); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_8055))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_8055 = n_3_8055 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_8052 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_8052)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_8052)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881[2])) - c_3884.get(23)) * u_4_8052)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S14>, hw_3847: [f64; 3]) {
        let mut m_3848: R<S22> = <R<S22>>::u();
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
        let mut q_2_8037: f64 = f64::NAN;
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
                    q_2_8037 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_8037) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_8037 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_8037 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_8037 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_8037) * a_3866) + (H_3853.getf((q_2_8037 + 1.0)) * b_3867)) + (H_3853.getf((q_2_8037 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_8037 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_8037) * a_3866) + (U_3854.getf((q_2_8037 + 1.0)) * b_3867)) + (U_3854.getf((q_2_8037 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_8037 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3893: &R<S14>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S14>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S22> = <R<S22>>::u();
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
                    n_3915 = m::min((r_3906[2] * m_3901.sy_.get()), ((self.f_gnd_603(&f_3895, (x_3904 + X_3899)) - y_3905) + 1.0));;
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

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S14>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S14>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S22> = <R<S22>>::u();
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
        let mut lean_2_8073: f64 = f64::NAN;
        let mut run_2_8074: i64 = 0;
        let mut x_3_8076: i64 = 0;
        let mut k_3_8078: i64 = 0;
        let mut k_4_8079: f64 = f64::NAN;
        let mut k_5_8080: i64 = 0;
        let mut k_6_8081: i64 = 0;
        let mut k_7_8082: i64 = 0;
        let mut y0_3_8084: f64 = f64::NAN;
        let mut g_3_8086: f64 = f64::NAN;
        let mut n_3_8088: f64 = f64::NAN;
        let mut y_3_8091: f64 = f64::NAN;
        let mut y_4_8092: i64 = 0;
        let mut v_3_8094: f64 = f64::NAN;
        let mut v_4_8095: f64 = f64::NAN;
        let mut xx_2_8096: f64 = f64::NAN;
        let mut d_2_8097: i64 = 0;
        let mut i_3_8099: i64 = 0;
        let mut bn_3_8101: i64 = 0;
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
                g_3930 = self.f_gnd_603(&f_3918, x_3927);;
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
        x_3_8076 = best_3943;;
        k_3_8078 = (x_3_8076 - X_3919);;
        y0_3_8084 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_8078) as f64));;
        g_3_8086 = self.f_gnd_603(&f_3918, x_3_8076);;
        f_3918.bx_.set((x_3_8076 as f64));;
        f_3918.by_.set(y0_3_8084);;
        n_3_8088 = (g_3_8086 - y0_3_8084);;
        lean_2_8073 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_8094 = 0.0;;
        run_2_8074 = 0;;
        xx_3945 = (x_3_8076 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_8091 = (y0_3_8084 - 3.0);;
        'l3: while (y_3_8091 < g_3_8086) {
            if ({ let o_ = run_2_8074; run_2_8074 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_8076 as f64))) > (3.0 + (n_3_8088 * 0.2))) { (if (xx_3945 > (x_3_8076 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_8079 = self.f_R_607(sd_3924, &r_3935);;
                v_3_8094 = (((d_3932 as f64) * (if (k_4_8079 < 0.3) { 0.2 } else { (if (k_4_8079 < 0.65) { 0.5 } else { (if (k_4_8079 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8073);;
                run_2_8074 = (if ((v_3_8094 * v_3_8094) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_8094), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_8080 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_8091, (if (y_3_8091 < y0_3_8084) { (0.35 + (0.2 * ((y_3_8091 - y0_3_8084) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_8080 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_8080 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_8080) {
                    self.f_put_606(bn_3936, y_3_8091, (if (y_3_8091 < y0_3_8084) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_8080 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_8091, v_3_8094]);
            y_3_8091 = y_3_8091 + 1.0;
        }
        bn_3_8101 = (if (n_3_8088 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_8099 = 0;;
        'l5: while (i_3_8099 < bn_3_8101) {
            'c5: {
                k_6_8081 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8099 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_8101 as f64))) * n_3_8088))));;
                if (k_6_8081 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_8081)[0];;
                by_3938 = S_3941.at(k_6_8081)[1];;
                d_2_8097 = (if ((i_3_8099 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_8097 = (-d_2_8097);;
                }
                len_3939 = m::min(((g_3_8086 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_8088)))) as f64));;
                v_4_8095 = ((d_2_8097 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_8096 = (bx_3937 + (d_2_8097 as f64));;
                y_4_8092 = 1;;
                'l6: while ((y_4_8092 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_8096)), (by_3938 + (y_4_8092 as f64)), (0.72 - ((0.5 * (y_4_8092 as f64)) / len_3939)), &f_3918);
                    k_7_8082 = i64f(m::round(xx_2_8096));;
                    xx_2_8096 = (xx_2_8096 + (v_4_8095 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_8096)) - k_7_8082)).abs() > 1) && ((y_4_8092 as f64) < len_3939)) {
                        self.f_put_606((k_7_8082 + d_2_8097), (by_3938 + (y_4_8092 as f64)), (0.66 - ((0.5 * (y_4_8092 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_8092 = y_4_8092 + 1;
                }
            }
            i_3_8099 = i_3_8099 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S14>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_6803: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_6803 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_6803; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_6803) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_6803 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_6803 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_6803 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_6803 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S14>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: [f64; 3], mask_3958: &Arr<f64>) {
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
        let mut q_2_8109: f64 = f64::NAN;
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
                    q_2_8109 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_8109)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_8109)), (hb_3969 + ((246.0 - hb_3969) * q_2_8109)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S14>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: [f64; 3], sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S22> = <R<S22>>::u();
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
        let mut E_4009: R<S23> = <R<S23>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8111: f64 = f64::NAN;
        let mut R_2_8112: f64 = f64::NAN;
        let mut x_3_8115: f64 = f64::NAN;
        let mut x_4_8116: f64 = f64::NAN;
        let mut v_3_8118: f64 = f64::NAN;
        let mut v_4_8119: f64 = f64::NAN;
        let mut v_5_8120: f64 = f64::NAN;
        let mut v_6_8121: f64 = f64::NAN;
        let mut v_7_8122: f64 = f64::NAN;
        let mut v_8_8123: f64 = f64::NAN;
        let mut y_3_8125: f64 = f64::NAN;
        let mut y_4_8126: f64 = f64::NAN;
        let mut E_2_8128: R<S23> = <R<S23>>::u();
        let mut q_2_8129: f64 = f64::NAN;
        let mut p_3_8131: f64 = f64::NAN;
        let mut j_3_8134: f64 = f64::NAN;
        let mut i_3_8138: f64 = f64::NAN;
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
            R_2_8112 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_8118 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_8112);;
                if (v_3_8118 > 0.0) {
                    v_3_8118 = (v_3_8118 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_8118) * v_3_8118)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_8125 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_8125 < h_3989) && ((y_3_8125 + Y_3991) < f_3978.y1_.get())) && ((y_3_8125 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_8125 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8115 = xa_4004;;
            'l4: while (x_3_8115 < xb_4005) {
                'c4: {
                    e_2_8111 = 0.0;;
                    if ((x_3_8115 < 0.0) || (x_3_8115 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_8115 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_8115 < 0.0) { (((y_3_8125 * L_4010) - 1.0) - x_3_8115) } else { (((y_3_8125 * M_4011) + x_3_8115) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_8111 = E_4009.m_.r().getf((if (x_3_8115 < 0.0) { (-1.0 - x_3_8115) } else { (x_3_8115 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_8125 * w_3988) + x_3_8115);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_8115 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_8115));;
                            } else {
                                if (x_3_8115 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_8115 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_8125 + Y_3991) * bw_3980) + x_3_8115) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_8119 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_8111 != 0.0) {
                        v_4_8119 = (v_4_8119 + ((E_4009.v_.r().getf(q_4001) - v_4_8119) * e_2_8111));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_8115 + 50.0)) * m_3986.gy_.r().getf(y_3_8125));;
                        v_4_8119 = (v_4_8119 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_8119))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_8120 = ((((i64f(m::floor(((v_4_8119 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_8120 > 7.99) && (F_4006 == 0.0)) {
                            v_5_8120 = 7.99;;
                        }
                        k_4000 = (v_5_8120 - ((i32f(v_5_8120) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_8120) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_8119) | i32i(0));;
                        v_4_8119 = (v_4_8119 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_8119 } else { (if (v_4_8119 > 0.68) { ((v_4_8119 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8121 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_8121 = (v_6_8121 + ((hz_4014.get(0) - v_6_8121) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_8121 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_8122 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_8122 = (v_7_8122 + ((hz_4014.get(1) - v_7_8122) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_8122 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_8123 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_8123 = (v_8_8123 + ((hz_4014.get(2) - v_8_8123) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_8123 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_8115 = x_3_8115 + 1.0;
            }
            y_3_8125 = y_3_8125 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_8126 = f_3978.y0_.get();;
            'l5: while (y_4_8126 < Y_3991) {
                x_4_8116 = f_3978.x0_.get();;
                'l6: while (x_4_8116 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_8131 = (x_4_8116 - (X_3990 as f64));;
                        if ((p_3_8131 < (-L_4010)) || (p_3_8131 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_8131 < 0.0) || (p_3_8131 >= w_3988)) {
                            E_2_8128 = m_3986.en_.r().get((if (p_3_8131 < 0.0) { 0 } else { 1 }));;
                            q_2_8129 = (if (p_3_8131 < 0.0) { (-1.0 - p_3_8131) } else { (p_3_8131 - w_3988) });;
                            if ((E_2_8128.k_.r().getf(q_2_8129) * m_3986.a_.r().get(E_2_8128.p_.r().getif(q_2_8129))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_8131) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8134 = (((y_4_8126 * bw_3980) + x_4_8116) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_8134 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8138 = (((Y_3991 * bw_3980) + x_4_8116) * 3.0);;
                        buf_3979.setif(j_3_8134, buf_3979.getif(i_3_8138));;
                        buf_3979.setif((j_3_8134 + 1.0), buf_3979.getif((i_3_8138 + 1.0)));;
                        buf_3979.setif((j_3_8134 + 2.0), buf_3979.getif((i_3_8138 + 2.0)));;
                    }
                    x_4_8116 = x_4_8116 + 1.0;
                }
                y_4_8126 = y_4_8126 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, hw_3982, &mask_3985);
        }
    }

    fn f_smooth01_150_4(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0.0, 1.0);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_nz_877_1(&self, x_6057: f64, y_6058: i64) -> f64 {
        let l_g_NZ_5964 = self.g_NZ_5964.sl();
        return l_g_NZ_5964.get((((i32i((i32i((y_6058 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6057 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_deck2_912(&self, L9_6280: f64, t_6281: f64, c0_6282: &Arr<f64>, c1_6283: &Arr<f64>, c2_6284: &Arr<f64>) {
        let mut F_6285: Ta<u8> = <Ta<u8>>::u();
        let mut x_6286: i64 = 0;
        let mut y_6287: i64 = 0;
        let mut v_6288: f64 = f64::NAN;
        let mut i_6289: i64 = 0;
        let mut e_6290: f64 = f64::NAN;
        let mut c_6291: Arr<f64> = <Arr<f64>>::u();
        F_6285 = self.g_fb_5.clone();
        if (L9_6280 < 0.01) {
            return;
        }
        x_6286 = 0;;
        'l1: while (x_6286 < 128) {
            e_6290 = ((((((32.0 - (6.0 * self.f_smooth01_150_4(x_6286, 6, 30))) + (4.0 * self.f_smooth01_150_4(x_6286, 90, 128))) + (4.0 * (self.f_nz_877_1((((x_6286 as f64) * 2.4) + (t_6281 * 1.5)), 11) - 0.5))) + (5.0 * (self.f_nz_877_1((((x_6286 * 7) as f64) + (t_6281 * 2.0)), 30) - 0.5))) * L9_6280) - (6.0 * (1.0 - L9_6280)));;
            y_6287 = 0;;
            'l2: while (((y_6287 as f64) < e_6290) && (y_6287 < 41)) {
                v_6288 = (((self.f_nz_877_0(((((x_6286 as f64) * 0.6) + (t_6281 * 1.5)) - ((y_6287 as f64) * 1.1)), (((y_6287 as f64) * 0.8) + 20.0)) * 0.7) + (0.3 * ((y_6287 as f64) / e_6290))) + 0.02);;
                c_6291 = (if (v_6288 > 0.62) { c2_6284.clone() } else { (if (v_6288 > 0.47) { c1_6283.clone() } else { c0_6282.clone() }) });;
                i_6289 = (((y_6287 * 128) + x_6286) * 3);;
                F_6285.set(i_6289, c_6291.get(0));;
                F_6285.set((i_6289 + 1), c_6291.get(1));;
                F_6285.set((i_6289 + 2), c_6291.get(2));;
                y_6287 = y_6287 + 1;
            }
            x_6286 = x_6286 + 1;
        }
    }

    fn f_lay_909(&self, L_6220: &R<S25>, am_6221: &Arr<f64>, ke_6222: &Arr<f64>, kd_6223: f64, kl_6224: f64, wa_6225: f64, up_6226: f64, sc_6227: f64, hc9_6228: &Arr<f64>, hk_6229: f64) {
        let l_g_UPL_5989 = self.g_UPL_5989.sl();
        let mut F_6230: Ta<u8> = <Ta<u8>>::u();
        let mut G_6231: Ta<i32> = <Ta<i32>>::u();
        let mut n_6232: i64 = 0;
        let mut p_6233: i64 = 0;
        let mut i_6234: i64 = 0;
        let mut a_6235: f64 = f64::NAN;
        let mut k_6236: f64 = f64::NAN;
        let mut s_6237: f64 = f64::NAN;
        let mut r_6238: f64 = f64::NAN;
        let mut g_6239: f64 = f64::NAN;
        let mut b_6240: f64 = f64::NAN;
        let mut w_6241: f64 = f64::NAN;
        let mut A0_6242: f64 = f64::NAN;
        let mut A1_6243: f64 = f64::NAN;
        let mut A2_6244: f64 = f64::NAN;
        let mut K0_6245: f64 = f64::NAN;
        let mut K1_6246: f64 = f64::NAN;
        let mut K2_6247: f64 = f64::NAN;
        let mut H0_6248: f64 = f64::NAN;
        let mut H1_6249: f64 = f64::NAN;
        let mut H2_6250: f64 = f64::NAN;
        let mut s_2_8972: f64 = f64::NAN;
        F_6230 = self.g_fb_5.clone();
        G_6231 = L_6220.list_.get();
        A0_6242 = (am_6221.get(0) / 255.0);
        A1_6243 = (am_6221.get(1) / 255.0);
        A2_6244 = (am_6221.get(2) / 255.0);
        K0_6245 = (ke_6222.get(0) / 255.0);
        K1_6246 = (ke_6222.get(1) / 255.0);
        K2_6247 = (ke_6222.get(2) / 255.0);
        H0_6248 = hc9_6228.get(0);
        H1_6249 = hc9_6228.get(1);
        H2_6250 = hc9_6228.get(2);
        n_6232 = 0;;
        'l1: while (n_6232 < G_6231.len()) {
            p_6233 = G_6231.geti(n_6232);;
            i_6234 = (p_6233 * 3);;
            a_6235 = (L_6220.a_.r().get(p_6233) * 1.08);;
            k_6236 = ((L_6220.d_.r().get(p_6233) * kd_6223) + (L_6220.l_.r().get(p_6233) * kl_6224));;
            r_6238 = L_6220.r_.r().get(p_6233);;
            g_6239 = L_6220.g_.r().get(p_6233);;
            b_6240 = L_6220.b_.r().get(p_6233);;
            s_6237 = ((sc_6227 - L_6220.s_.r().get(p_6233)) * 5.0);;
            if (s_6237 > 0.0) {
                if (s_6237 > 1.0) {
                    s_6237 = 1.0;;
                }
                r_6238 = (r_6238 + ((250.0 - r_6238) * s_6237));;
                g_6239 = (g_6239 + ((252.0 - g_6239) * s_6237));;
                b_6240 = (b_6240 + ((255.0 - b_6240) * s_6237));;
                a_6235 = (a_6235 + (0.08 * s_6237));;
            }
            w_6241 = ((L_6220.w_.r().get(p_6233) * wa_6225) + (l_g_UPL_5989.get(p_6233) * up_6226));;
            r_6238 = (r_6238 * (((A0_6242 * a_6235) + (K0_6245 * k_6236)) + w_6241));;
            g_6239 = (g_6239 * (((A1_6243 * a_6235) + (K1_6246 * k_6236)) + (w_6241 * 0.72)));;
            b_6240 = (b_6240 * (((A2_6244 * a_6235) + (K2_6247 * k_6236)) + (w_6241 * 0.4)));;
            s_2_8972 = (L_6220.h_.r().get(p_6233) * hk_6229);;
            if (s_2_8972 > 0.0) {
                if (s_2_8972 > 1.0) {
                    s_2_8972 = 1.0;;
                }
                r_6238 = (r_6238 + ((H0_6248 - r_6238) * s_2_8972));;
                g_6239 = (g_6239 + ((H1_6249 - g_6239) * s_2_8972));;
                b_6240 = (b_6240 + ((H2_6250 - b_6240) * s_2_8972));;
            }
            F_6230.set(i_6234, (if (r_6238 > 255.0) { 255.0 } else { r_6238 }));;
            F_6230.set((i_6234 + 1), (if (g_6239 > 255.0) { 255.0 } else { g_6239 }));;
            F_6230.set((i_6234 + 2), (if (b_6240 > 255.0) { 255.0 } else { b_6240 }));;
            n_6232 = n_6232 + 1;
        }
    }

    fn f_lake_915(&self, L9_6314: &Arr<f64>, t_6315: f64, c0_6316: &Arr<f64>, c1_6317: &Arr<f64>, gl_6318: f64, hk_6319: i64, wv_6320: f64, hi_6321: f64) {
        let mut F_6322: Ta<u8> = <Ta<u8>>::u();
        let mut x_6323: i64 = 0;
        let mut y_6324: i64 = 0;
        let mut i_6325: i64 = 0;
        let mut u_6326: f64 = f64::NAN;
        let mut v_6327: f64 = f64::NAN;
        let mut a_6328: f64 = f64::NAN;
        let mut m_6329: f64 = f64::NAN;
        let mut r_6330: f64 = f64::NAN;
        let mut g_6331: f64 = f64::NAN;
        let mut b_6332: f64 = f64::NAN;
        let mut a_2_9011: f64 = f64::NAN;
        F_6322 = self.g_fb_5.clone();
        y_6324 = 41;;
        'l1: while (y_6324 < 52) {
            u_6326 = (((y_6324 - 41) as f64) / 11.0);;
            x_6323 = 0;;
            'l2: while (x_6323 < 128) {
                i_6325 = (((y_6324 * 128) + x_6323) * 3);;
                v_6327 = self.f_nz_877_0((((x_6323 as f64) * (3.4 - (1.8 * u_6326))) + (t_6315 * (3.0 + (5.0 * wv_6320)))), (((y_6324 * 11) as f64) + (t_6315 * 0.5)));;
                a_6328 = (if (v_6327 > 0.68) { 0.5 } else { (if (v_6327 < 0.33) { (-0.3) } else { 0.0 }) });;
                m_6329 = (if ((x_6323 < 26) && (y_6324 < 46)) { (0.2 * (1.0 - (((y_6324 - 41) as f64) / 5.0))) } else { 0.0 });;
                r_6330 = (c0_6316.get(0) + ((c1_6317.get(0) - c0_6316.get(0)) * u_6326));
                g_6331 = (c0_6316.get(1) + ((c1_6317.get(1) - c0_6316.get(1)) * u_6326));
                b_6332 = (c0_6316.get(2) + ((c1_6317.get(2) - c0_6316.get(2)) * u_6326));
                if (a_6328 > 0.0) {
                    a_6328 = (a_6328 * gl_6318);;
                    r_6330 = (r_6330 + ((L9_6314.get(0) - r_6330) * a_6328));;
                    g_6331 = (g_6331 + ((L9_6314.get(1) - g_6331) * a_6328));;
                    b_6332 = (b_6332 + ((L9_6314.get(2) - b_6332) * a_6328));;
                } else {
                    a_2_9011 = ((1.0 + (a_6328 * 0.3)) - m_6329);;
                    r_6330 = (r_6330 * a_2_9011);;
                    g_6331 = (g_6331 * a_2_9011);;
                    b_6332 = (b_6332 * a_2_9011);;
                }
                F_6322.set(i_6325, r_6330);;
                F_6322.set((i_6325 + 1), g_6331);;
                F_6322.set((i_6325 + 2), b_6332);;
                x_6323 = x_6323 + 1;
            }
            y_6324 = y_6324 + 1;
        }
    }

    fn f_nz_877_2(&self, x_6057: i64, y_6058: f64) -> f64 {
        let l_g_NZ_5964 = self.g_NZ_5964.sl();
        return l_g_NZ_5964.get((((i32i((i32f((y_6058 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6057 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_rect_618_0(&self, x_4165: i64, y_4166: i64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_0(&self, x_4172: i64, y_4173: i64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_0(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_rect_618_1(&self, x_4165: f64, y_4166: i64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_1(&self, x_4172: f64, y_4173: i64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_1(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_px_617_2(&self, x_4161: f64, y_4162: i64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_waves9_934(&self, t_6486: f64, a_6487: f64, c_6488: &Arr<f64>, d_6489: &Arr<f64>) {
        let mut i_6490: i64 = 0;
        let mut y_6491: i64 = 0;
        let mut sp_6492: f64 = f64::NAN;
        let mut w_6493: f64 = f64::NAN;
        let mut x_6494: f64 = f64::NAN;
        let mut x2_6495: f64 = f64::NAN;
        i_6490 = 0;
        'l1: while (i_6490 < 9) {
            y_6491 = (42 + i_6490);
            sp_6492 = (5.0 + ((i_6490 as f64) * 0.7));
            w_6493 = (4.0 + ((i_6490 as f64) * 0.8));
            x_6494 = (((((i_6490 * 37) as f64) + (t_6486 * sp_6492)) % 62.0) - 12.0);
            x2_6495 = ((((((i_6490 * 53) + 90) as f64) + (t_6486 * sp_6492)) % 40.0) + 100.0);
            self.f_hl_619_1(x_6494, y_6491, w_6493, &c_6488, (0.85 * a_6487));
            self.f_hl_619_1((x_6494 + 1.0), (y_6491 + 1), (w_6493 + 2.0), &d_6489, (0.4 * a_6487));
            self.f_px_617_2((x_6494 + w_6493), y_6491, &c_6488, (0.5 * a_6487));
            if (i_6490 > 3) {
                self.f_hl_619_1((x_6494 + 2.0), (y_6491 - 1), (w_6493 * 0.4), &c_6488, (0.7 * a_6487));
            }
            self.f_hl_619_1(x2_6495, y_6491, (w_6493 * 0.8), &c_6488, (0.7 * a_6487));
            i_6490 = i_6490 + 1;
        }
    }

    fn f_rect_618_2(&self, x_4165: f64, y_4166: f64, w_4167: f64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8143 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_2(&self, x_4172: f64, y_4173: f64, w_4174: f64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_2(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_px_617_3(&self, x_4161: f64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_lit_924(&self, col_6449: &Arr<f64>, a_6450: f64, kk_6451: f64, pal_6403: &Arr<Arr<f64>>) -> Arr<f64> {
        let mut col_2_9120: Arr<f64> = <Arr<f64>>::u();
        col_2_9120 = self.f_C_1(&col_6449);;
        return Arr::<f64>::of(vec![m::min(255.0, ((col_2_9120.get(0) * ((pal_6403.at(7).get(0) * a_6450) + (pal_6403.at(8).get(0) * kk_6451))) / 255.0)), m::min(255.0, ((col_2_9120.get(1) * ((pal_6403.at(7).get(1) * a_6450) + (pal_6403.at(8).get(1) * kk_6451))) / 255.0)), m::min(255.0, ((col_2_9120.get(2) * ((pal_6403.at(7).get(2) * a_6450) + (pal_6403.at(8).get(2) * kk_6451))) / 255.0))]);
    }

    fn f_rect_618_3(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_3(&self, x_4172: i64, y_4173: i64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_3(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_vl_620(&self, x_4177: i64, y_4178: i64, h_4179: i64, c_4180: &Arr<f64>, a_4181: f64) {
        self.f_rect_618_3(x_4177, y_4178, 1, h_4179, &c_4180, a_4181);
    }

    fn f_gst_925(&self, o9_6452: f64, S_6380: &R<S8>) -> f64 {
        let mut v_6453: f64 = f64::NAN;
        v_6453 = ((m::sin(((S_6380.g_.get() * 0.9) - o9_6452)) * 0.6) + (m::sin((((S_6380.g_.get() * 0.57) - (o9_6452 * 0.7)) + 1.0)) * 0.4));
        return (0.45 + (0.55 * v_6453));
    }

    fn f_rect_618_4(&self, x_4165: i64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32i((x_4165 + 512)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_fir9_935(&self, sw_6496: f64, c1_6497: &Arr<f64>, c2_6498: &Arr<f64>, sn_6499: f64, sc_6500: &Arr<f64>, low_6501: i64, lc_6502: &Arr<f64>) {
        let mut y_6503: i64 = 0;
        let mut q_6504: [f64; 2] = <[f64; 2]>::u();
        let mut f_6505: f64 = f64::NAN;
        let mut cx_6506: f64 = f64::NAN;
        let mut x0_6507: i64 = 0;
        let mut x1_6508: i64 = 0;
        let mut yy_6509: i64 = 0;
        let mut x_6510: i64 = 0;
        let mut g_6511: f64 = f64::NAN;
        let mut x_3_9139: i64 = 0;
        y_6503 = 0;
        'l1: while (y_6503 < 40) {
            'c1: {
                q_6504 = self.g_FIR_5976.get(y_6503);
                f_6505 = (1.0 - ((y_6503 as f64) / 40.0));
                cx_6506 = (121.0 + ((sw_6496 * f_6505) * f_6505));
                x0_6507 = i64f(m::round((cx_6506 - q_6504[0])));
                x1_6508 = i64f(m::round((cx_6506 + q_6504[0])));
                yy_6509 = (y_6503 + 12);
                if (x0_6507 > 124) {
                    break 'c1;
                }
                self.f_rect_618_3(x0_6507, yy_6509, (125.min((x1_6508 + 1)) - x0_6507), 1, &c1_6497, f64::NAN);
                if (q_6504[1] > 2.0) {
                    x_6510 = i64f(m::round((q_6504[0] * (0.25 + (0.07 * q_6504[1])))));;
                    self.f_rect_618_3((x1_6508 - x_6510), yy_6509, 0.max(((125.min((x1_6508 + 1)) - x1_6508) + x_6510)), 1, &c2_6498, f64::NAN);
                }
                if ((q_6504[1] < 2.0) && (y_6503 > 2)) {
                    self.f_rect_618_4(x0_6507, yy_6509, (125.min((x1_6508 + 1)) - x0_6507), 1, [16.0, 40.0, 72.0], 0.2);
                }
                if (low_6501 != 0) {
                    self.f_rect_618_3(x0_6507, yy_6509, (1 + (if (q_6504[1] > 3.0) { 1 } else { 0 })), 1, &lc_6502, f64::NAN);
                }
                if ((sn_6499 > 0.05) && (q_6504[1] > (6.0 - (sn_6499 * 3.2)))) {
                    g_6511 = (q_6504[1] - (6.0 - (sn_6499 * 3.2)));
                    x_3_9139 = i64f(m::round(((q_6504[0] * (0.5 + (sn_6499 * 0.75))) * (0.8 + (0.3 * self.f_hsh_622_1(y_6503))))));;
                    self.f_rect_618_3((x0_6507 + (if (q_6504[1] == 6.0) { 1 } else { 0 })), (yy_6509 - 1), 1.max(x_3_9139.min((124 - x0_6507))), 1, &sc_6500, m::min(1.0, ((g_6511 * sn_6499) * 1.4)));
                }
            }
            y_6503 = y_6503 + 1;
        }
    }

    fn f_fogBand_913(&self, k_6293: f64, t_6294: f64, c_6295: &Arr<f64>) {
        let mut F_6296: Ta<u8> = <Ta<u8>>::u();
        let mut x_6297: i64 = 0;
        let mut y_6298: i64 = 0;
        let mut i_6299: i64 = 0;
        let mut a_6300: f64 = f64::NAN;
        let mut q_6301: f64 = f64::NAN;
        F_6296 = self.g_fb_5.clone();
        y_6298 = 0;;
        'l1: while (y_6298 < 52) {
            a_6300 = (k_6293 * (if (y_6298 < 41) { (0.35 + (0.6 * self.f_smooth01_150_4(y_6298, 4, 38))) } else { (0.95 - (0.45 * self.f_smooth01_150_4(y_6298, 41, 52))) }));;
            x_6297 = 0;;
            'l2: while (x_6297 < 128) {
                i_6299 = (((y_6298 * 128) + x_6297) * 3);;
                q_6301 = (a_6300 * (0.82 + (0.36 * self.f_nz_877_0((((x_6297 as f64) * 1.3) - (t_6294 * 1.6)), ((y_6298 as f64) * 2.4)))));
                if (q_6301 > 1.0) {
                    q_6301 = 1.0;;
                }
                { let t0 = i_6299; let t1 = F_6296.geti(t0); let t2 = ((t1 as f64) + ((c_6295.get(0) - (F_6296.geti(i_6299) as f64)) * q_6301)); F_6296.set(t0, t2);  };
                { let t3 = (i_6299 + 1); let t4 = F_6296.geti(t3); let t5 = ((t4 as f64) + ((c_6295.get(1) - (F_6296.geti((i_6299 + 1)) as f64)) * q_6301)); F_6296.set(t3, t5);  };
                { let t6 = (i_6299 + 2); let t7 = F_6296.geti(t6); let t8 = ((t7 as f64) + ((c_6295.get(2) - (F_6296.geti((i_6299 + 2)) as f64)) * q_6301)); F_6296.set(t6, t8);  };
                x_6297 = x_6297 + 1;
            }
            y_6298 = y_6298 + 1;
        }
    }

    fn f_rect_618_5(&self, x_4165: f64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_rect_618_6(&self, x_4165: f64, y_4166: i64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_pool_642_2(&self, cx_4347: f64, cy_4348: i64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_8192: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_8192 = self.f_C_1(&col_4350);;
        y_4353 = (cy_4348 - r_4349);;
        'l1: while (y_4353 <= (cy_4348 + r_4349)) {
            x_4352 = i64f(m::floor((cx_4347 - (r_4349 as f64))));;
            'l2: while ((x_4352 as f64) <= (cx_4347 + (r_4349 as f64))) {
                d_4354 = (1.0 - (((((x_4352 as f64) - cx_4347) * ((x_4352 as f64) - cx_4347)) + (((y_4353 - cy_4348) * (y_4353 - cy_4348)) as f64)) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_8192, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_px_617_4(&self, x_4161: f64, y_4162: f64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32f((x_4161 + 512.0)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_2((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32f((y_4162 + 512.0)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_line_623(&self, x0_4189: f64, y0_4190: f64, x1_4191: f64, y1_4192: f64, c_4193: &Arr<f64>, a_4194: f64) {
        let mut c_4193 = c_4193.clone();
        let mut n_4195: i64 = 0;
        let mut i_4196: i64 = 0;
        let mut x0_2_8149: i64 = 0;
        let mut y0_2_8150: i64 = 0;
        let mut x1_2_8151: i64 = 0;
        let mut y1_2_8152: i64 = 0;
        x0_2_8149 = i64f(m::round(x0_4189));;
        y0_2_8150 = i64f(m::round(y0_4190));;
        x1_2_8151 = i64f(m::round(x1_4191));;
        y1_2_8152 = i64f(m::round(y1_4192));;
        n_4195 = (((x1_2_8151 - x0_2_8149).abs()).max((y1_2_8152 - y0_2_8150).abs())).max(1);
        i_4196 = 0;;
        'l1: while (i_4196 <= n_4195) {
            self.f_px_617_4((((x0_2_8149 as f64) + ((((x1_2_8151 - x0_2_8149) * i_4196) as f64) / (n_4195 as f64))) + 0.5), (((y0_2_8150 as f64) + ((((y1_2_8152 - y0_2_8150) * i_4196) as f64) / (n_4195 as f64))) + 0.5), &c_4193, a_4194);
            i_4196 = i_4196 + 1;
        }
    }

    fn f_rainOut_936(&self, t_6512: f64, a_6513: f64, wn_6514: f64, c_6515: &Arr<f64>, dn_6516: f64) {
        let mut i_6517: i64 = 0;
        let mut sp_6518: f64 = f64::NAN;
        let mut y_6519: f64 = f64::NAN;
        let mut x_6520: f64 = f64::NAN;
        let mut l_6521: f64 = f64::NAN;
        i_6517 = 0;
        'l1: while (i_6517 < 46) {
            if ((i_6517 as f64) > (a_6513 * 60.0)) {
                break 'l1;
            }
            sp_6518 = (58.0 + (14.0 * self.f_hsh_622_0(((i_6517 as f64) * 3.1))));
            y_6519 = ((((self.f_hsh_622_0(((i_6517 as f64) * 5.7)) * 64.0) + (t_6512 * sp_6518)) % 64.0) - 8.0);
            x_6520 = (((((self.f_hsh_622_0(((i_6517 as f64) * 9.1)) * 150.0) - ((y_6519 * wn_6514) * 0.7)) + 60.0) % 150.0) - 12.0);
            l_6521 = ((4.0 + (3.0 * self.f_hsh_622_1(i_6517))) + (dn_6516 * 3.0));
            self.f_line_623(x_6520, y_6519, (x_6520 - ((l_6521 * wn_6514) * 0.7)), (y_6519 + l_6521), &c_6515, 0.42);
            i_6517 = i_6517 + 1;
        }
    }

    fn f_rect_618_7(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_flakes_937(&self, t_6522: f64, a_6523: f64, wn_6524: f64, c_6525: &Arr<f64>) {
        let mut i_6526: i64 = 0;
        let mut b_6527: bool = false;
        let mut y_6528: f64 = f64::NAN;
        let mut x_6529: f64 = f64::NAN;
        i_6526 = 0;
        'l1: while ((i_6526 as f64) < (70.0 * a_6523)) {
            b_6527 = ((i_6526 % 3) == 0);
            y_6528 = ((((self.f_hsh_622_0(((i_6526 as f64) * 2.7)) * 58.0) + (t_6522 * (if b_6527 { 7.0 } else { 4.5 }))) % 58.0) - 4.0);
            x_6529 = (((((self.f_hsh_622_0(((i_6526 as f64) * 5.1)) * 132.0) + (2.4 * m::sin(((t_6522 * 0.7) + (i_6526 as f64))))) + ((t_6522 * wn_6524) * 20.0)) % 132.0) - 2.0);
            if b_6527 {
                self.f_rect_618_7(x_6529, y_6528, 2, 2, &c_6525, 0.95);
            } else {
                self.f_px_617_4(x_6529, y_6528, &c_6525, 0.8);
            }
            i_6526 = i_6526 + 1;
        }
    }

    fn f_rect_618_8(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hailOut_938(&self, t_6530: f64, a_6531: f64) {
        let mut i_6532: i64 = 0;
        let mut y_6533: f64 = f64::NAN;
        let mut x_6534: f64 = f64::NAN;
        i_6532 = 0;
        'l1: while ((i_6532 as f64) < (26.0 * a_6531)) {
            y_6533 = ((((self.f_hsh_622_0(((i_6532 as f64) * 2.7)) * 62.0) + (t_6530 * 46.0)) % 62.0) - 6.0);
            x_6534 = ((self.f_hsh_622_0(((i_6532 as f64) * 5.1)) * 124.0) - (y_6533 * 0.12));
            self.f_rect_618_8(x_6534, y_6533, 2, 2, [255.0, 255.0, 255.0], 0.85);
            self.f_px_617_0((x_6534 + 0.3), (y_6533 - 2.0), [255.0, 255.0, 255.0], 0.3);
            i_6532 = i_6532 + 1;
        }
    }

    fn f_leaves_939(&self, t_6535: f64, a_6536: f64, g_6537: f64, lit_6538: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>) {
        let mut i_6539: i64 = 0;
        let mut x_6540: f64 = f64::NAN;
        let mut y_6541: f64 = f64::NAN;
        let mut c_6542: Arr<f64> = <Arr<f64>>::u();
        let mut f_6543: bool = false;
        i_6539 = 0;
        'l1: while (i_6539 < 7) {
            if ((i_6539 as f64) > (a_6536 * 7.0)) {
                break 'l1;
            }
            x_6540 = ((((self.f_hsh_622_1((i_6539 * 3)) * 160.0) + (g_6537 * (17.0 + (7.0 * self.f_hsh_622_1((i_6539 * 5)))))) % 160.0) - 16.0);
            y_6541 = ((20.0 + (self.f_hsh_622_1((i_6539 * 7)) * 24.0)) + (4.0 * m::sin(((g_6537 * 1.3) + ((i_6539 * 2) as f64)))));
            c_6542 = (lit_6538.f())(self, &(self.g_LFC_6024.get((i_6539 % 4))), 0.95, 0.35);
            f_6543 = (m::sin(((g_6537 * 3.0) + (i_6539 as f64))) > 0.0);
            self.f_rect_618_7(x_6540, y_6541, (if f_6543 { 3 } else { 2 }), (if f_6543 { 1 } else { 2 }), &c_6542, f64::NAN);
            self.f_px_617_4((x_6540 + ((if f_6543 { 1 } else { 2 }) as f64)), (y_6541 + ((if f_6543 { 1 } else { 0 }) as f64)), &c_6542, f64::NAN);
            i_6539 = i_6539 + 1;
        }
    }

    fn f_sheets_914(&self, k_6302: f64, t_6303: f64, c_6304: &Arr<f64>) {
        let mut F_6305: Ta<u8> = <Ta<u8>>::u();
        let mut S_6306: Ta<u8> = <Ta<u8>>::u();
        let mut x_6307: i64 = 0;
        let mut y_6308: i64 = 0;
        let mut i_6309: i64 = 0;
        let mut j_6310: i64 = 0;
        let mut v_6311: f64 = f64::NAN;
        let mut o_6312: i64 = 0;
        let mut xx_6313: i64 = 0;
        let mut v_2_9001: f64 = f64::NAN;
        F_6305 = self.g_fb_5.clone();
        S_6306 = self.g_SNAP_5999.clone();
        S_6306.put(&F_6305, f64::NAN);
        y_6308 = 0;;
        'l1: while (y_6308 < 52) {
            x_6307 = 0;;
            'l2: while (x_6307 < 128) {
                v_6311 = self.f_nz_877_0(((x_6307 as f64) * 5.2), (((y_6308 as f64) * 0.5) - (t_6303 * 13.0)));;
                o_6312 = i64f(m::round((((v_6311 - 0.5) * 11.0) * k_6302)));
                xx_6313 = (x_6307 + o_6312);
                if (xx_6313 < 0) {
                    xx_6313 = 0;;
                }
                if (xx_6313 > 127) {
                    xx_6313 = 127;;
                }
                i_6309 = (((y_6308 * 128) + x_6307) * 3);;
                j_6310 = (((y_6308 * 128) + xx_6313) * 3);;
                v_2_9001 = (if (v_6311 > 0.63) { (0.55 * k_6302) } else { (if (v_6311 > 0.55) { (0.24 * k_6302) } else { (if (v_6311 < 0.34) { ((-0.12) * k_6302) } else { 0.0 }) }) });;
                F_6305.set(i_6309, ((S_6306.geti(j_6310) as f64) + ((c_6304.get(0) - (S_6306.geti(j_6310) as f64)) * v_2_9001)));;
                F_6305.set((i_6309 + 1), ((S_6306.geti((j_6310 + 1)) as f64) + ((c_6304.get(1) - (S_6306.geti((j_6310 + 1)) as f64)) * v_2_9001)));;
                F_6305.set((i_6309 + 2), ((S_6306.geti((j_6310 + 2)) as f64) + ((c_6304.get(2) - (S_6306.geti((j_6310 + 2)) as f64)) * v_2_9001)));;
                x_6307 = x_6307 + 1;
            }
            y_6308 = y_6308 + 1;
        }
    }

    fn f_rect_618_9(&self, x_4165: f64, y_4166: f64, w_4167: i64, h_4168: f64, c_4169: &Arr<f64>, a_4170: f64) {
        let mut c_4169 = c_4169.clone();
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32f((y_4166 + 512.0)) | i32i(0)) - 512);;
        w_2_8143 = w_4167;;
        j_4171 = 0;
        'l1: while ((j_4171 as f64) < h_4168) {
            self.f_span_616_2((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), &c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_nz_877_3(&self, x_6057: i64, y_6058: i64) -> f64 {
        let l_g_NZ_5964 = self.g_NZ_5964.sl();
        return l_g_NZ_5964.get((((i32i((i32i((y_6058 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6057 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_paneFrost_941(&self, k_6559: f64, c_6560: &Arr<f64>) {
        let mut y_6561: i64 = 0;
        let mut x_6562: i64 = 0;
        let mut d_6563: f64 = f64::NAN;
        let mut e_6564: f64 = f64::NAN;
        y_6561 = 20;
        'l1: while (y_6561 < 51) {
            x_6562 = 0;
            'l2: while (x_6562 < 44) {
                d_6563 = (((x_6562 + 2).min((45 - x_6562)) as f64) * 0.9);
                e_6564 = ((m::sqrt((m::sq(((51 - y_6561) as f64)) + ((d_6563 * d_6563) * 1.5))) / 11.0) + (0.7 * (self.f_nz_877_3(((x_6562 * 9) + (y_6561 * 5)), (y_6561 * 9)) - 0.5)));
                if (e_6564 < k_6559) {
                    self.f_px_617_1(x_6562, y_6561, &c_6560, m::min(0.75, ((k_6559 - e_6564) * 2.4)));
                }
                x_6562 = x_6562 + 1;
            }
            y_6561 = y_6561 + 1;
        }
    }

    fn f_paneWater_940(&self, S_6544: &R<S8>, t_6545: f64, dt_6546: f64, L_6547: &R<S13>, pal_6548: &Arr<Arr<f64>>, now_6549: i64, ks_6550: f64) {
        let mut i_6551: i64 = 0;
        let mut u_6552: f64 = f64::NAN;
        let mut x_6553: f64 = f64::NAN;
        let mut y_6554: f64 = f64::NAN;
        let mut l_6555: f64 = f64::NAN;
        let mut a_6556: f64 = f64::NAN;
        let mut lt_6557: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6558: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9154: i64 = 0;
        let mut i_4_9156: i64 = 0;
        let mut x_3_9158: f64 = f64::NAN;
        let mut x_4_9159: f64 = f64::NAN;
        let mut y_3_9161: f64 = f64::NAN;
        let mut y_4_9162: f64 = f64::NAN;
        let mut u_3_9164: f64 = f64::NAN;
        a_6556 = L_6547.d[10].get();
        lt_6557 = self.f_mix_615(&pal_6548.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5);
        dk_6558 = pal_6548.get(4);
        if (a_6556 > 0.02) {
            i_6551 = 0;;
            'l1: while ((i_6551 as f64) < (34.0 * m::min(1.0, (a_6556 * 1.1)))) {
                x_6553 = (if ((i_6551 % 4) != 0) { (self.f_hsh_622_0(((i_6551 as f64) * 4.1)) * 43.0) } else { (114.0 + (self.f_hsh_622_0(((i_6551 as f64) * 4.1)) * 10.0)) });;
                y_6554 = (self.f_hsh_622_0(((i_6551 as f64) * 6.7)) * 50.0);;
                self.f_px_617_4(x_6553, y_6554, &lt_6557, 0.6);
                self.f_px_617_4(x_6553, (y_6554 + 1.0), &dk_6558, 0.35);
                i_6551 = i_6551 + 1;
            }
            i_2_9154 = 0;;
            'l2: while ((i_2_9154 as f64) < (11.0 * a_6556)) {
                u_6552 = (((t_6545 * (0.1 + (0.09 * self.f_hsh_622_0(((i_2_9154 as f64) * 2.3))))) + self.f_hsh_622_0(((i_2_9154 as f64) * 7.7))) % 1.25);;
                x_3_9158 = ((if ((i_2_9154 % 5) != 0) { (self.f_hsh_622_0((((i_2_9154 as f64) * 4.7) + 2.0)) * 42.0) } else { (115.0 + (self.f_hsh_622_1((i_2_9154 * 3)) * 8.0)) }) + (i64f(m::round((m::sin(((u_6552 * 9.0) + (i_2_9154 as f64))) * 0.8))) as f64));;
                y_3_9161 = ((u_6552 * 56.0) - 4.0);;
                l_6555 = (7.0 + (8.0 * self.f_hsh_622_1(i_2_9154)));;
                if (L_6547.d[0].get() > 0.3) {
                    self.f_line_623((x_3_9158 - ((l_6555 * L_6547.d[0].get()) * 0.7)), (y_3_9161 - (l_6555 * 0.8)), x_3_9158, (y_3_9161 - 1.0), &lt_6557, 0.24);
                } else {
                    self.f_rect_618_9(x_3_9158, (y_3_9161 - l_6555), 1, m::max(0.0, m::min(l_6555, (i64f(m::ceil(((46.0 - y_3_9161) + l_6555))) as f64))), &lt_6557, 0.24);
                }
                self.f_rect_618_7(x_3_9158, y_3_9161, 2, 2, &lt_6557, 0.85);
                self.f_px_617_4(x_3_9158, (y_3_9161 + 1.0), &dk_6558, 0.4);
                i_2_9154 = i_2_9154 + 1;
            }
        }
        if (L_6547.d[11].get() > 0.02) {
            i_4_9156 = 0;;
            'l3: while ((i_4_9156 as f64) < (9.0 * L_6547.d[11].get())) {
                u_3_9164 = (((t_6545 * (0.035 + (0.03 * self.f_hsh_622_0(((i_4_9156 as f64) * 2.3))))) + self.f_hsh_622_0(((i_4_9156 as f64) * 7.7))) % 1.2);;
                x_4_9159 = (if ((i_4_9156 % 4) != 0) { (self.f_hsh_622_0((((i_4_9156 as f64) * 4.7) + 2.0)) * 39.0) } else { (115.0 + (self.f_hsh_622_1((i_4_9156 * 3)) * 6.0)) });;
                y_4_9162 = ((u_3_9164 * 56.0) - 5.0);;
                self.f_rect_618_7(x_4_9159, (y_4_9162 - 1.0), 3, 1, &lt_6557, 0.75);
                self.f_rect_618_8(x_4_9159, y_4_9162, 4, 2, [255.0, 255.0, 255.0], ((0.82 * (0.55 + (0.45 * ks_6550))) + 0.1));
                self.f_rect_618_7((x_4_9159 + 1.0), (y_4_9162 + 2.0), 2, 1, &lt_6557, 0.8);
                self.f_rect_618_7((x_4_9159 + 1.0), (y_4_9162 - 6.0), 1, 5, &lt_6557, 0.22);
                i_4_9156 = i_4_9156 + 1;
            }
        }
        if (L_6547.d[16].get() > 0.3) {
            self.f_paneFrost_941(((L_6547.d[16].get() - 0.3) / 0.7), &self.f_mix_615(&pal_6548.get(3), &Arr::of(vec![255.0, 255.0, 255.0]), 0.4));
        }
    }

    fn f_px_617_5(&self, x_4161: i64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8140: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8140 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8140 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8140 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_1((x_2_8140 as f64), ((x_2_8140 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_ledge_942(&self, sn_6565: f64, sl_6566: f64, c_6567: &Arr<f64>, d_6568: &Arr<f64>, t_6569: f64) {
        let mut x_6570: i64 = 0;
        let mut h_6571: f64 = f64::NAN;
        let mut h_2_9169: i64 = 0;
        x_6570 = 0;
        'l1: while (x_6570 < 125) {
            h_6571 = ((((sn_6565 * 5.0) * (0.75 + (0.5 * self.f_nz_877_3((x_6570 * 3), 40)))) + (if (x_6570 < 6) { ((((6 - x_6570) as f64) * 0.6) * sn_6565) } else { 0.0 })) + (if ((x_6570 > 34) && (x_6570 < 46)) { ((1.6 * sn_6565) * self.f_smooth01_150_4(x_6570, 34, 42)) } else { 0.0 }));
            h_2_9169 = i64f(m::round(h_6571));;
            if (h_2_9169 > 0) {
                self.f_vl_620(x_6570, (51 - h_2_9169), h_2_9169, &c_6567, f64::NAN);
                self.f_px_617_1(x_6570, 50, &d_6568, f64::NAN);
            }
            x_6570 = x_6570 + 1;
        }
    }

    fn f_scl9_929(&self, c_6462: &Arr<f64>, k_6463: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(c_6462.get(0) * k_6463), (c_6462.get(1) * k_6463), (c_6462.get(2) * k_6463)]);
    }

    fn f_shade_918(&self, cx_6364: i64, cy_6365: f64, rx_6366: i64, ry_6367: f64, a_6368: f64) {
        let mut F_6369: Ta<u8> = <Ta<u8>>::u();
        let mut x_6370: i64 = 0;
        let mut y_6371: i64 = 0;
        let mut d_6372: f64 = f64::NAN;
        let mut i_6373: i64 = 0;
        let mut d_2_9037: f64 = f64::NAN;
        if (a_6368 < 0.01) {
            return;
        }
        F_6369 = self.g_fb_5.clone();
        y_6371 = 53.max(i64f(m::floor((cy_6365 - ry_6367))));;
        'l1: while ((y_6371 < 63) && ((y_6371 as f64) <= (cy_6365 + ry_6367))) {
            x_6370 = 0.max((cx_6364 - rx_6366));;
            'l2: while ((x_6370 < 128) && (x_6370 <= (cx_6364 + rx_6366))) {
                'c2: {
                    d_6372 = ((1.0 - m::sq((((x_6370 - cx_6364) as f64) / (rx_6366 as f64)))) - m::sq((((y_6371 as f64) - cy_6365) / ry_6367)));;
                    if (d_6372 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9037 = (1.0 - (m::min(1.0, (d_6372 * 2.2)) * a_6368));;
                    i_6373 = (((y_6371 * 128) + x_6370) * 3);;
                    { let t0 = i_6373; let t1 = F_6369.geti(t0); let t2 = ((t1 as f64) * d_2_9037); F_6369.set(t0, t2);  };
                    { let t3 = (i_6373 + 1); let t4 = F_6369.geti(t3); let t5 = ((t4 as f64) * d_2_9037); F_6369.set(t3, t5);  };
                    { let t6 = (i_6373 + 2); let t7 = F_6369.geti(t6); let t8 = ((t7 as f64) * ((d_2_9037 * 0.98) + 0.02)); F_6369.set(t6, t8);  };
                }
                x_6370 = x_6370 + 1;
            }
            y_6371 = y_6371 + 1;
        }
    }

    fn f_spill_917(&self, cx_6351: i64, cy_6352: i64, rx_6353: i64, ry_6354: i64, c_6355: &Arr<f64>, a_6356: f64, y0_6357: i64) {
        let mut F_6358: Ta<u8> = <Ta<u8>>::u();
        let mut x_6359: i64 = 0;
        let mut y_6360: i64 = 0;
        let mut d_6361: f64 = f64::NAN;
        let mut i_6362: i64 = 0;
        let mut v_6363: f64 = f64::NAN;
        let mut c_2_9028: Arr<f64> = <Arr<f64>>::u();
        let mut d_2_9030: f64 = f64::NAN;
        let mut v_2_9033: f64 = f64::NAN;
        let mut v_3_9034: f64 = f64::NAN;
        if (a_6356 < 0.01) {
            return;
        }
        c_2_9028 = self.f_C_1(&c_6355);;
        F_6358 = self.g_fb_5.clone();
        y_6360 = y0_6357.max((cy_6352 - ry_6354));;
        'l1: while ((y_6360 < 63) && (y_6360 <= (cy_6352 + ry_6354))) {
            x_6359 = 0.max((cx_6351 - rx_6353));;
            'l2: while ((x_6359 < 128) && (x_6359 <= (cx_6351 + rx_6353))) {
                'c2: {
                    d_6361 = ((1.0 - m::sq((((x_6359 - cx_6351) as f64) / (rx_6353 as f64)))) - m::sq((((y_6360 - cy_6352) as f64) / (ry_6354 as f64))));;
                    if (d_6361 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9030 = (m::min(1.0, (d_6361 * 1.6)) * a_6356);;
                    i_6362 = (((y_6360 * 128) + x_6359) * 3);;
                    v_6363 = ((F_6358.geti(i_6362) as f64) + (c_2_9028.get(0) * d_2_9030));;
                    F_6358.set(i_6362, (if (v_6363 > 255.0) { 255.0 } else { v_6363 }));;
                    v_2_9033 = ((F_6358.geti((i_6362 + 1)) as f64) + (c_2_9028.get(1) * d_2_9030));;
                    F_6358.set((i_6362 + 1), (if (v_2_9033 > 255.0) { 255.0 } else { v_2_9033 }));;
                    v_3_9034 = ((F_6358.geti((i_6362 + 2)) as f64) + (c_2_9028.get(2) * d_2_9030));;
                    F_6358.set((i_6362 + 2), (if (v_3_9034 > 255.0) { 255.0 } else { v_3_9034 }));;
                }
                x_6359 = x_6359 + 1;
            }
            y_6360 = y_6360 + 1;
        }
    }

    fn f_add9_931(&self, p_6471: i64, r_6472: f64, g_6473: f64, b_6474: f64) {
        let mut i_6475: i64 = 0;
        let mut F_6476: Ta<u8> = <Ta<u8>>::u();
        let mut v_6477: f64 = f64::NAN;
        let mut v_2_9121: f64 = f64::NAN;
        let mut v_3_9122: f64 = f64::NAN;
        i_6475 = (p_6471 * 3);
        F_6476 = self.g_fb_5.clone();
        v_6477 = ((F_6476.geti(i_6475) as f64) + r_6472);
        F_6476.set(i_6475, (if (v_6477 > 255.0) { 255.0 } else { v_6477 }));;
        v_2_9121 = ((F_6476.geti((i_6475 + 1)) as f64) + g_6473);;
        F_6476.set((i_6475 + 1), (if (v_2_9121 > 255.0) { 255.0 } else { v_2_9121 }));;
        v_3_9122 = ((F_6476.geti((i_6475 + 2)) as f64) + b_6474);;
        F_6476.set((i_6475 + 2), (if (v_3_9122 > 255.0) { 255.0 } else { v_3_9122 }));;
    }

    fn f_caustic_943(&self, t_6572: f64, a_6573: f64, sun_6574: i64) {
        let mut cx_6575: f64 = f64::NAN;
        let mut cy_6576: f64 = f64::NAN;
        let mut x_6577: i64 = 0;
        let mut y_6578: i64 = 0;
        let mut u_6579: f64 = f64::NAN;
        let mut v_6580: f64 = f64::NAN;
        let mut r_6581: f64 = f64::NAN;
        let mut q_6582: f64 = f64::NAN;
        let mut rx_6583: i64 = 0;
        let mut i_6584: f64 = f64::NAN;
        let mut q_2_9176: f64 = f64::NAN;
        if (a_6573 < 0.02) {
            return;
        }
        cx_6575 = (if (sun_6574 != 0) { (26.0 + (8.0 * m::sin((t_6572 * 0.16)))) } else { (110.0 + (5.0 * m::sin((t_6572 * 0.13)))) });
        cy_6576 = 58.8;
        rx_6583 = (if (sun_6574 != 0) { 16 } else { 12 });
        y_6578 = (53 + 1);;
        'l1: while (y_6578 < 63) {
            x_6577 = 0.max(i64f(m::round((cx_6575 - (rx_6583 as f64)))));;
            'l2: while ((x_6577 as f64) < m::min(128.0, (cx_6575 + (rx_6583 as f64)))) {
                'c2: {
                    u_6579 = ((((x_6577 as f64) + 0.5) - cx_6575) / (rx_6583 as f64));;
                    v_6580 = ((((y_6578 as f64) + 0.5) - cy_6576) / 3.9);;
                    r_6581 = ((u_6579 * u_6579) + (v_6580 * v_6580));;
                    if (r_6581 >= 1.0) {
                        break 'c2;
                    }
                    i_6584 = (0.62 * m::pow(self.f_clamp_2(((0.78 - u_6579) / 1.5), 0.0, 1.0), (1.25 + (0.3 * m::sin((t_6572 * 0.37))))));;
                    q_6582 = (m::abs(v_6580) - i_6584);;
                    q_2_9176 = (((0.42 * self.f_smooth01_150_2((1.0 - r_6581), 0, 0.7)) + (if (u_6579 < 0.86) { (((1.0 * m::exp((((-q_6582) * q_6582) * 22.0))) * self.f_smooth01_150_2((1.0 - r_6581), 0, 0.45)) * (0.55 + (0.45 * u_6579))) } else { 0.0 })) + (0.7 * m::exp(((-(m::sq(((u_6579 - 0.6) / 0.2)))) - ((v_6580 * v_6580) * 6.0)))));;
                    q_2_9176 = (q_2_9176 * a_6573);;
                    if (sun_6574 != 0) {
                        self.f_add9_931(((y_6578 * 128) + x_6577), (100.0 * q_2_9176), (92.0 * q_2_9176), (58.0 * q_2_9176));
                    } else {
                        self.f_add9_931(((y_6578 * 128) + x_6577), (74.0 * q_2_9176), (50.0 * q_2_9176), (26.0 * q_2_9176));
                    }
                }
                x_6577 = x_6577 + 1;
            }
            y_6578 = y_6578 + 1;
        }
    }

    fn f_hl_619_4(&self, x_4172: f64, y_4173: f64, w_4174: i64, c_4175: &Arr<f64>, a_4176: f64) {
        self.f_rect_618_7(x_4172, y_4173, w_4174, 1, &c_4175, a_4176);
    }

    fn f_sillThings_957(&self, S_6733: &R<S8>, t_6734: f64, L_6735: &R<S13>, lit_6736: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + 'static>, pal_6737: &Arr<Arr<f64>>, now_6738: i64, gst_6739: &FnV<dyn Fn(&W, f64) -> f64 + 'static>, ks_6740: f64, orb_6741: f64, low_6742: f64) {
        let mut i_6743: i64 = 0;
        let mut u_6744: f64 = f64::NAN;
        let mut x_6745: f64 = f64::NAN;
        let mut y_6746: f64 = f64::NAN;
        let mut q_6747: Arr<f64> = <Arr<f64>>::u();
        let mut a_6748: f64 = f64::NAN;
        let mut g_6749: f64 = f64::NAN;
        let mut F_6750: Ta<u8> = <Ta<u8>>::u();
        let mut c1_6751: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6752: Arr<f64> = <Arr<f64>>::u();
        let mut v_6753: f64 = f64::NAN;
        let mut e_6754: f64 = f64::NAN;
        let mut yy_6755: i64 = 0;
        let mut c_6756: Arr<f64> = <Arr<f64>>::u();
        let mut i2_6757: i64 = 0;
        let mut i_3_9245: i64 = 0;
        let mut i_4_9246: i64 = 0;
        let mut i_5_9247: i64 = 0;
        let mut a_3_9249: i64 = 0;
        let mut a_4_9250: f64 = f64::NAN;
        let mut a_5_9251: f64 = f64::NAN;
        let mut x_3_9253: f64 = f64::NAN;
        let mut x_4_9254: f64 = f64::NAN;
        let mut x_5_9255: f64 = f64::NAN;
        let mut x_6_9256: i64 = 0;
        let mut y_3_9258: f64 = f64::NAN;
        let mut y_4_9259: f64 = f64::NAN;
        let mut y_5_9260: i64 = 0;
        let mut u_3_9263: f64 = f64::NAN;
        if ((L_6735.d[14].get() > 0.05) && (L_6735.d[0].get() > 0.3)) {
            i_6743 = 0;;
            'l1: while (i_6743 < 4) {
                'c1: {
                    a_6748 = self.f_clamp_2(((L_6735.d[14].get() * 4.0) - (i_6743 as f64)), 0.0, 1.0);;
                    if (a_6748 <= 0.0) {
                        break 'c1;
                    }
                    x_6745 = (((((i_6743 * 29) as f64) + (S_6733.g_.get() * ((4 + i_6743) as f64))) % 150.0) - 10.0);;
                    y_6746 = ((55.0 + (((i_6743 as f64) * 2.3) % 7.0)) - (m::max(0.0, m::sin(((S_6733.g_.get() * 1.1) + ((i_6743 * 2) as f64)))) * 2.0));;
                    q_6747 = (lit_6736.f())(self, &(self.g_LFC_6024.get(((i_6743 + 1) % 4))), 0.95, 0.3);;
                    self.f_rect_618_7(x_6745, y_6746, 3, 1, &q_6747, f64::NAN);
                    self.f_rect_618_7((x_6745 + 1.0), (y_6746 - 1.0), 2, 1, &q_6747, f64::NAN);
                }
                i_6743 = i_6743 + 1;
            }
        }
        if (L_6735.d[13].get() > 0.02) {
            i_3_9245 = 0;;
            'l2: while ((i_3_9245 as f64) < (16.0 * L_6735.d[13].get())) {
                x_3_9253 = (self.f_hsh_622_0(((i_3_9245 as f64) * 3.7)) * 52.0);;
                y_3_9258 = (55.0 + (self.f_hsh_622_0(((i_3_9245 as f64) * 5.9)) * 7.0));;
                if ((i_3_9245 % 4) == 0) {
                    x_3_9253 = (113.0 + (self.f_hsh_622_1(i_3_9245) * 13.0));;
                }
                self.f_rect_618_8(x_3_9253, y_3_9258, 2, 1, [255.0, 255.0, 255.0], 0.95);
                self.f_hl_619_4(x_3_9253, (y_3_9258 + 1.0), 2, &self.f_mix_615(&pal_6737.get(9), &Arr::of(vec![80.0, 64.0, 108.0]), 0.4), 0.7);
                i_3_9245 = i_3_9245 + 1;
            }
            i_4_9246 = 0;;
            'l3: while ((i_4_9246 as f64) < (5.0 * L_6735.d[13].get())) {
                u_6744 = (((t_6734 * 0.62) + ((i_4_9246 as f64) * 0.21)) % 1.0);;
                a_3_9249 = i64f(m::floor(((t_6734 * 0.62) + ((i_4_9246 as f64) * 0.21))));;
                x_4_9254 = (42.0 - (u_6744 * (14.0 + (20.0 * self.f_hsh_622_1(((a_3_9249 * 3) + i_4_9246))))));;
                y_4_9259 = ((58.0 + (3.0 * self.f_hsh_622_1((a_3_9249 + (i_4_9246 * 3))))) - ((m::abs(m::sin(((u_6744 * 3.141592653589793) * 2.5))) * 13.0) * (1.0 - u_6744)));;
                self.f_rect_618_8(x_4_9254, y_4_9259, 2, 2, [255.0, 255.0, 255.0], f64::NAN);
                i_4_9246 = i_4_9246 + 1;
            }
        }
        if (L_6735.d[11].get() > 0.1) {
            i_5_9247 = 0;;
            'l4: while (i_5_9247 < 6) {
                a_4_9250 = L_6735.d[11].get();;
                x_5_9255 = vg(&([3.0, 16.0, 30.0, 38.0, 116.0, 121.0]), i_5_9247);;
                self.f_ell_638((x_5_9255 + 2.0), 54.5, (3.4 * a_4_9250), 1.4, &(lit_6736.f())(self, &(Arr::of(vec![232.0, 240.0, 252.0])), 0.95, 0.2), 0.9);
                i_5_9247 = i_5_9247 + 1;
            }
        }
        g_6749 = (L_6735.d[0].get() * (0.55 + (0.6 * (gst_6739.f())(self, 0.0))));
        F_6750 = self.g_fb_5.clone();
        c1_6751 = (lit_6736.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.94, (0.24 * ks_6740));
        c2_6752 = (lit_6736.f())(self, &(Arr::of(vec![216.0, 220.0, 244.0])), 0.8, (0.08 * ks_6740));
        y_5_9260 = 0;;
        'l5: while (y_5_9260 < 58) {
            v_6753 = ((y_5_9260 as f64) / 58.0);
            e_6754 = (((5.0 + (1.2 * m::sin(((t_6734 * 0.5) + ((y_5_9260 as f64) * 0.05))))) + (((g_6749 * 25.0) * m::pow(v_6753, 1.25)) * (1.0 - (0.35 * v_6753)))) + ((g_6749 * 2.4) * m::sin((((y_5_9260 as f64) * 0.16) - (S_6733.g_.get() * 2.6)))));
            yy_6755 = y_5_9260;
            x_6_9256 = 0;;
            'l6: while ((x_6_9256 as f64) < e_6754) {
                u_3_9263 = m::sin((((((x_6_9256 as f64) / e_6754) * 13.0) + (v_6753 * 1.5)) + (m::sin((t_6734 * 0.4)) * 0.4)));;
                c_6756 = (if (u_3_9263 > 0.1) { c1_6751.clone() } else { c2_6752.clone() });
                i2_6757 = (((yy_6755 * 128) + x_6_9256) * 3);
                a_5_9251 = (if (y_5_9260 > 48) { 0.95 } else { (if ((x_6_9256 as f64) > (e_6754 - 1.6)) { 0.9 } else { 0.66 }) });;
                { let t0 = i2_6757; let t1 = F_6750.geti(t0); let t2 = ((t1 as f64) + ((c_6756.get(0) - (F_6750.geti(i2_6757) as f64)) * a_5_9251)); F_6750.set(t0, t2);  };
                { let t3 = (i2_6757 + 1); let t4 = F_6750.geti(t3); let t5 = ((t4 as f64) + ((c_6756.get(1) - (F_6750.geti((i2_6757 + 1)) as f64)) * a_5_9251)); F_6750.set(t3, t5);  };
                { let t6 = (i2_6757 + 2); let t7 = F_6750.geti(t6); let t8 = ((t7 as f64) + ((c_6756.get(2) - (F_6750.geti((i2_6757 + 2)) as f64)) * a_5_9251)); F_6750.set(t6, t8);  };
                x_6_9256 = x_6_9256 + 1;
            }
            y_5_9260 = y_5_9260 + 1;
        }
    }

    fn f_lens_910(&self, tr_6251: f64, tg_6252: f64, tb_6253: f64, k_6254: f64) {
        let l_g_GP_5971 = self.g_GP_5971.sl();
        let l_g_LENS_5970 = self.g_LENS_5970.sl();
        let l_g_GA_5967 = self.g_GA_5967.sl();
        let l_g_RR_5968 = self.g_RR_5968.sl();
        let mut F_6255: Ta<u8> = <Ta<u8>>::u();
        let mut S_6256: Ta<u8> = <Ta<u8>>::u();
        let mut n_6257: i64 = 0;
        let mut p_6258: i64 = 0;
        let mut i_6259: i64 = 0;
        let mut j_6260: i64 = 0;
        let mut a_6261: f64 = f64::NAN;
        let mut r_6262: f64 = f64::NAN;
        let mut g_6263: f64 = f64::NAN;
        let mut b_6264: f64 = f64::NAN;
        let mut m_6265: f64 = f64::NAN;
        let mut r_2_8979: f64 = f64::NAN;
        F_6255 = self.g_fb_5.clone();
        S_6256 = self.g_SNAP_5999.clone();
        n_6257 = 0;;
        'l1: while (n_6257 < self.g_GP_5971.len()) {
            p_6258 = l_g_GP_5971.geti(n_6257);;
            i_6259 = (p_6258 * 3);;
            j_6260 = (l_g_LENS_5970.geti(p_6258) * 3);;
            a_6261 = l_g_GA_5967.get(p_6258);;
            r_6262 = l_g_RR_5968.get(p_6258);;
            m_6265 = (if (r_6262 > 0.7) { (k_6254 + ((r_6262 - 0.7) * 1.1)) } else { k_6254 });;
            if (j_6260 > 14592) {
                m_6265 = (m_6265 + 0.12);;
            }
            r_2_8979 = (((((S_6256.geti(j_6260) * 2) + S_6256.geti((j_6260 + 3))) + S_6256.geti((j_6260 - 384))) as f64) / 4.0);;
            g_6263 = (((((S_6256.geti((j_6260 + 1)) * 2) + S_6256.geti((j_6260 + 4))) + S_6256.geti((j_6260 - 383))) as f64) / 4.0);;
            b_6264 = (((((S_6256.geti((j_6260 + 2)) * 2) + S_6256.geti((j_6260 + 5))) + S_6256.geti((j_6260 - 382))) as f64) / 4.0);;
            { let t0 = i_6259; let t1 = F_6255.geti(t0); let t2 = ((t1 as f64) + (((r_2_8979 + ((tr_6251 - r_2_8979) * m_6265)) - (F_6255.geti(i_6259) as f64)) * a_6261)); F_6255.set(t0, t2);  };
            { let t3 = (i_6259 + 1); let t4 = F_6255.geti(t3); let t5 = ((t4 as f64) + (((g_6263 + ((tg_6252 - g_6263) * m_6265)) - (F_6255.geti((i_6259 + 1)) as f64)) * a_6261)); F_6255.set(t3, t5);  };
            { let t6 = (i_6259 + 2); let t7 = F_6255.geti(t6); let t8 = ((t7 as f64) + (((b_6264 + ((tb_6253 - b_6264) * m_6265)) - (F_6255.geti((i_6259 + 2)) as f64)) * a_6261)); F_6255.set(t6, t8);  };
            n_6257 = n_6257 + 1;
        }
    }

    fn f_upGlow_932(&self, a_6478: f64) {
        let l_g_GP_5971 = self.g_GP_5971.sl();
        let l_g_UPL_5989 = self.g_UPL_5989.sl();
        let mut n_6479: i64 = 0;
        let mut p_6480: i64 = 0;
        let mut q_6481: f64 = f64::NAN;
        n_6479 = 0;
        'l1: while (n_6479 < self.g_GP_5971.len()) {
            p_6480 = l_g_GP_5971.geti(n_6479);
            q_6481 = ((l_g_UPL_5989.get(p_6480) * a_6478) * 255.0);
            if (q_6481 > 1.0) {
                self.f_add9_931(p_6480, q_6481, (q_6481 * 0.66), (q_6481 * 0.36));
            }
            n_6479 = n_6479 + 1;
        }
    }

    fn f_snowStep_949(&self, S_6658: &R<S8>, dt_6659: f64, ai_6660: f64) {
        let mut sw_6661: f64 = f64::NAN;
        let mut i_6662: i64 = 0;
        let mut f_6663: R<S19> = <R<S19>>::u();
        let mut n_6664: f64 = f64::NAN;
        sw_6661 = S_6658.sw_.get();
        n_6664 = (ai_6660 * 130.0);
        i_6662 = 0;;
        'l1: while (i_6662 < S_6658.fk_.r().len()) {
            'c1: {
                f_6663 = S_6658.fk_.r().get(i_6662);;
                if !tr(f_6663.on_.get()) {
                    if ((i_6662 as f64) < n_6664) {
                        f_6663.on_.set(1.0);;
                        f_6663.y_.set((46.0 + 1e-9));;
                        {  let t0 = f_6663.a_.get(); let t1 = (t0 + 1.3); f_6663.a_.set(t1);  };
                    }
                    break 'c1;
                }
                {  let t2 = f_6663.a_.get(); let t3 = (t2 + ((dt_6659 * (0.12 + (1.7 * sw_6661))) * (0.7 + (0.6 * f_6663.r_.get())))); f_6663.a_.set(t3);  };
                {  let t4 = f_6663.y_.get(); let t5 = (t4 + (dt_6659 * (f_6663.v_.get() - (sw_6661 * (4.4 + (11.0 * m::sin(((f_6663.a_.get() * 1.7) + (i_6662 as f64))))))))); f_6663.y_.set(t5);  };
                if (f_6663.y_.get() < -9.0) {
                    f_6663.y_.set(-9.0);;
                }
                if (f_6663.y_.get() > 47.0) {
                    if ((i_6662 as f64) < n_6664) {
                        {  let t6 = (-4.0 - (4.0 * self.f_hsh_622_0(((i_6662 as f64) * 1.3)))); f_6663.y_.set(t6); };
                    } else {
                        f_6663.on_.set(0.0);;
                    }
                }
            }
            i_6662 = i_6662 + 1;
        }
    }

    fn f_T3_923(&self, d_6446: &Arr<f64>, u_6447: &Arr<f64>, n_6448: &Arr<f64>, T0_6396: f64, T1_6397: f64, T2_6398: f64) -> Arr<f64> {
        let mut d_2_9117: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9118: Arr<f64> = <Arr<f64>>::u();
        let mut n_2_9119: Arr<f64> = <Arr<f64>>::u();
        d_2_9117 = self.f_C_1(&d_6446);;
        u_2_9118 = self.f_C_1(&u_6447);;
        n_2_9119 = self.f_C_1(&n_6448);;
        return Arr::<f64>::of(vec![(((d_2_9117.get(0) * T0_6396) + (u_2_9118.get(0) * T1_6397)) + (n_2_9119.get(0) * T2_6398)), (((d_2_9117.get(1) * T0_6396) + (u_2_9118.get(1) * T1_6397)) + (n_2_9119.get(1) * T2_6398)), (((d_2_9117.get(2) * T0_6396) + (u_2_9118.get(2) * T1_6397)) + (n_2_9119.get(2) * T2_6398))]);
    }

    fn f_snowDraw_950(&self, S_6665: &R<S8>, fr_6666: i64, c_6667: &Arr<f64>, a_6668: f64) {
        let mut i_6669: i64 = 0;
        let mut f_6670: R<S19> = <R<S19>>::u();
        let mut z_6671: f64 = f64::NAN;
        let mut hw_6672: f64 = f64::NAN;
        let mut x_6673: f64 = f64::NAN;
        let mut y_6674: f64 = f64::NAN;
        i_6669 = 0;
        'l1: while (i_6669 < S_6665.fk_.r().len()) {
            'c1: {
                f_6670 = S_6665.fk_.r().get(i_6669);
                z_6671 = m::sin(f_6670.a_.get());
                if ((!tr(f_6670.on_.get()) || ((z_6671 > 0.0) != (fr_6666 == 1))) || (f_6670.y_.get() < 0.0)) {
                    break 'c1;
                }
                hw_6672 = (m::sqrt(m::max(0.0, (1050.0 - ((f_6670.y_.get() - 22.0) * (f_6670.y_.get() - 22.0))))) * f_6670.r_.get());
                x_6673 = (82.0 + (m::cos(f_6670.a_.get()) * hw_6672));
                y_6674 = f_6670.y_.get();
                if (((fr_6666 != 0) && tr(f_6670.b_.get())) && (z_6671 > 0.25)) {
                    self.f_rect_618_7(x_6673, y_6674, 2, 2, &c_6667, (0.92 * a_6668));
                } else {
                    self.f_px_617_4(x_6673, y_6674, &c_6667, ((if (fr_6666 != 0) { 0.95 } else { 0.7 }) * a_6668));
                }
            }
            i_6669 = i_6669 + 1;
        }
    }

    fn f_blizzard_952(&self, ph_6676: f64, k_6677: f64, fr_6678: i64, c_6679: &Arr<f64>) {
        let l_g_HWY_6037 = self.g_HWY_6037.sl();
        let mut i_6680: i64 = 0;
        let mut a_6681: f64 = f64::NAN;
        let mut z_6682: f64 = f64::NAN;
        let mut y_6683: f64 = f64::NAN;
        let mut r_6684: f64 = f64::NAN;
        let mut x_6685: f64 = f64::NAN;
        let mut w_6686: i64 = 0;
        i_6680 = 0;
        'l1: while (i_6680 < 240) {
            'c1: {
                if ((i_6680 as f64) > (k_6677 * 240.0)) {
                    break 'l1;
                }
                a_6681 = ((ph_6676 * (0.85 + (0.3 * self.f_hsh_622_0(((i_6680 as f64) * 1.9))))) + (self.f_hsh_622_0(((i_6680 as f64) * 3.3)) * 6.283));
                z_6682 = m::sin(a_6681);
                if ((z_6682 > 0.0) != (fr_6678 == 1)) {
                    break 'c1;
                }
                y_6683 = ((((((self.f_hsh_622_0(((i_6680 as f64) * 7.1)) * 58.0) + (ph_6676 * (3.0 + (3.0 * self.f_hsh_622_0(((i_6680 as f64) * 4.7)))))) + (3.5 * m::cos(a_6681))) + 58.0) % 58.0) - 5.0);
                if ((y_6683 < 0.0) || (y_6683 >= 51.0)) {
                    break 'c1;
                }
                r_6684 = (0.4 + (0.58 * self.f_hsh_622_0(((i_6680 as f64) * 5.9))));
                x_6685 = (82.0 + ((m::cos(a_6681) * l_g_HWY_6037.get((i32f(y_6683) | i32i(0)))) * r_6684));
                if (fr_6678 != 0) {
                    w_6686 = (if (z_6682 > 0.75) { 3 } else { (if (z_6682 > 0.35) { 2 } else { 1 }) });
                    self.f_rect_618_7((x_6685 - ((w_6686 as f64) / 2.0)), y_6683, w_6686, (if (((i_6680 % 4) == 0) && (w_6686 > 1)) { 2 } else { 1 }), &c_6679, 0.92);
                } else {
                    self.f_px_617_4(x_6685, y_6683, &c_6679, 0.7);
                }
            }
            i_6680 = i_6680 + 1;
        }
    }

    fn f_TOWER_945_0(&self, x_6611: i64, y_6612: i64) -> bool {
        return ((((x_6611 > 77) && (x_6611 < 87)) && (y_6612 > 19)) || ((y_6612 <= 19) && (((x_6611 - 82).abs() as f64) <= ((0.4 + ((((y_6612 - 6) * (y_6612 - 6)) as f64) * 0.013)) + (((y_6612 - 6) as f64) * 0.13)))));
    }

    fn f_cable9_944(&self, S_6585: &R<S8>, dt_6586: f64, t_6587: f64, L_6588: &R<S13>, lit_6589: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>, ks_6590: f64, T0_6591: f64, T1_6592: f64, T2_6593: f64, front_6594: i64, lamp_6595: f64, now_6596: i64) {
        let mut x0_6597: i64 = 0;
        let mut y0_6598: i64 = 0;
        let mut x1_6599: i64 = 0;
        let mut y1_6600: i64 = 0;
        let mut stop_6601: bool = false;
        let mut i_6602: i64 = 0;
        let mut x_6603: i64 = 0;
        let mut y_6604: i64 = 0;
        let mut u_6605: f64 = f64::NAN;
        let mut c_6606: Arr<f64> = <Arr<f64>>::u();
        let mut sw_6608: i64 = 0;
        let mut xx_6609: i64 = 0;
        let mut yy_6610: i64 = 0;
        let mut x_2_9178: i64 = 0;
        let mut u_3_9180: f64 = f64::NAN;
        let mut y_3_9182: i64 = 0;
        x0_6597 = 58;
        y0_6598 = 33;
        x1_6599 = 96;
        y1_6600 = 15;
        if !(front_6594 != 0) {
            return;
        }
        stop_6601 = ((now_6596 == 11) || ((now_6596 == 2) && (m::sin((S_6585.g_.get() * 0.5)) > 0.6)));
        c_6606 = (lit_6589.f())(self, &(Arr::of(vec![96.0, 108.0, 156.0])), 0.8, 0.1);
        if (S_6585.gw_.get() > 0.0) {
            {  let t0 = S_6585.gw_.get(); let t1 = (t0 - dt_6586); S_6585.gw_.set(t1);  };
        } else {
            if !(stop_6601 && ((S_6585.gd_.get() < 0.03) || (S_6585.gd_.get() > 0.97))) {
                {  let t2 = S_6585.gd_.get(); let t3 = (t2 + ((S_6585.gv_.get() * dt_6586) * 0.085)); S_6585.gd_.set(t3);  };
                if (S_6585.gd_.get() > 1.0) {
                    S_6585.gd_.set(1.0);;
                    S_6585.gv_.set(-1.0);;
                    S_6585.gw_.set(3.0);;
                }
                if (S_6585.gd_.get() < 0.0) {
                    S_6585.gd_.set(0.0);;
                    S_6585.gv_.set(1.0);;
                    S_6585.gw_.set(3.0);;
                }
            }
        }
        x_6603 = x0_6597;;
        'l1: while (x_6603 <= x1_6599) {
            'c1: {
                u_6605 = (((x_6603 - x0_6597) as f64) / ((x1_6599 - x0_6597) as f64));;
                y_6604 = i64f(m::round((((y0_6598 as f64) + (((y1_6600 - y0_6598) as f64) * u_6605)) + (((3.0 * u_6605) * (1.0 - u_6605)) * 1.6))));;
                if (((x_6603 > 76) && (x_6603 < 88)) && self.f_TOWER_945_0(x_6603, y_6604)) {
                    break 'c1;
                }
                self.f_px_617_1(x_6603, y_6604, &c_6606, 0.75);
            }
            x_6603 = x_6603 + 1;
        }
        u_3_9180 = ((S_6585.gd_.get() * 0.94) + 0.03);;
        x_2_9178 = i64f(m::round(((x0_6597 as f64) + (((x1_6599 - x0_6597) as f64) * u_3_9180))));;
        y_3_9182 = i64f(m::round((((y0_6598 as f64) + (((y1_6600 - y0_6598) as f64) * u_3_9180)) + ((4.8 * u_3_9180) * (1.0 - u_3_9180)))));;
        sw_6608 = i64f(m::round(((L_6588.d[0].get() * 1.2) * m::sin((t_6587 * 1.8)))));
        i_6602 = 0;;
        'l2: while (i_6602 < 20) {
            'c2: {
                xx_6609 = (((x_2_9178 - 2) + (i_6602 % 5)) + (if (i_6602 > 4) { sw_6608 } else { 0 }));
                yy_6610 = ((y_3_9182 + 1) + (i32f(((i_6602 as f64) / 5.0)) | i32i(0)));
                if self.f_TOWER_945_0(xx_6609, yy_6610) {
                    break 'c2;
                }
                if (i_6602 < 5) {
                    if (i_6602 == 2) {
                        self.f_px_617_1(xx_6609, yy_6610, &c_6606, f64::NAN);
                    }
                } else {
                    self.f_px_617_1(xx_6609, yy_6610, &(if (i_6602 < 10) { (lit_6589.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.95, 0.2) } else { (if (i_6602 < 15) { (if (((i_6602 % 5) == 0) || ((i_6602 % 5) == 4)) { (lit_6589.f())(self, &(Arr::of(vec![240.0, 72.0, 72.0])), 0.95, 0.3) } else { self.f_mix_615(&(lit_6589.f())(self, &(Arr::of(vec![168.0, 216.0, 248.0])), 0.9, 0.2), &Arr::of(vec![255.0, 224.0, 140.0]), lamp_6595) }) } else { (lit_6589.f())(self, &(Arr::of(vec![216.0, 56.0, 72.0])), 0.9, 0.3) }) }), f64::NAN);
                }
            }
            i_6602 = i_6602 + 1;
        }
        if ((lamp_6595 > 0.5) && !self.f_TOWER_945_0(x_2_9178, (y_3_9182 + 3))) {
            self.f_pool_642_1((x_2_9178 + sw_6608), ((y_3_9182 as f64) + 3.5), 4, &Arr::of(vec![255.0, 176.0, 80.0]), (0.25 * (T1_6592 + T2_6593)));
        }
    }

    fn f_globeFlash_933(&self, f_6482: f64) {
        let mut n_6483: i64 = 0;
        let mut p_6484: i64 = 0;
        let mut q_6485: f64 = f64::NAN;
        n_6483 = 0;
        'l1: while (n_6483 < self.g_TN_5977.list_.r().len()) {
            p_6484 = self.g_TN_5977.list_.r().geti(n_6483);
            q_6485 = (((self.g_TN_5977.l_.r().get(p_6484) * 0.7) + 0.1) * f_6482);
            self.f_add9_931(p_6484, (150.0 * q_6485), (130.0 * q_6485), (190.0 * q_6485));
            n_6483 = n_6483 + 1;
        }
    }

    fn f_emit_930(&self, p_6464: f64, r_6465: i64, g_6466: i64, b_6467: i64, a_6468: f64) {
        let mut i_6469: f64 = f64::NAN;
        let mut F_6470: Ta<u8> = <Ta<u8>>::u();
        i_6469 = (p_6464 * 3.0);
        F_6470 = self.g_fb_5.clone();
        { let t0 = i_6469; let t1 = F_6470.getif(t0); let t2 = ((t1 as f64) + (((r_6465 - F_6470.getif(i_6469)) as f64) * a_6468)); F_6470.setf(t0, t2);  };
        { let t3 = (i_6469 + 1.0); let t4 = F_6470.getif(t3); let t5 = ((t4 as f64) + (((g_6466 - F_6470.getif((i_6469 + 1.0))) as f64) * a_6468)); F_6470.setf(t3, t5);  };
        { let t6 = (i_6469 + 2.0); let t7 = F_6470.getif(t6); let t8 = ((t7 as f64) + (((b_6467 - F_6470.getif((i_6469 + 2.0))) as f64) * a_6468)); F_6470.setf(t6, t8);  };
    }

    fn f_pool_642_3(&self, cx_4347: f64, cy_4348: f64, r_4349: f64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_8192: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_8192 = self.f_C_1(&col_4350);;
        y_4353 = i64f(m::floor((cy_4348 - r_4349)));;
        'l1: while ((y_4353 as f64) <= (cy_4348 + r_4349)) {
            x_4352 = i64f(m::floor((cx_4347 - r_4349)));;
            'l2: while ((x_4352 as f64) <= (cx_4347 + r_4349)) {
                d_4354 = (1.0 - (((((x_4352 as f64) - cx_4347) * ((x_4352 as f64) - cx_4347)) + (((y_4353 as f64) - cy_4348) * ((y_4353 as f64) - cy_4348))) / (r_4349 * r_4349)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_8192, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_pool_642_4(&self, cx_4347: f64, cy_4348: f64, r_4349: i64, col_4350: &Arr<f64>, a_4351: f64) {
        let mut x_4352: i64 = 0;
        let mut y_4353: i64 = 0;
        let mut d_4354: f64 = f64::NAN;
        let mut col_2_8192: Arr<f64> = <Arr<f64>>::u();
        if (a_4351 < 0.02) {
            return;
        }
        col_2_8192 = self.f_C_1(&col_4350);;
        y_4353 = i64f(m::floor((cy_4348 - (r_4349 as f64))));;
        'l1: while ((y_4353 as f64) <= (cy_4348 + (r_4349 as f64))) {
            x_4352 = i64f(m::floor((cx_4347 - (r_4349 as f64))));;
            'l2: while ((x_4352 as f64) <= (cx_4347 + (r_4349 as f64))) {
                d_4354 = (1.0 - (((((x_4352 as f64) - cx_4347) * ((x_4352 as f64) - cx_4347)) + (((y_4353 as f64) - cy_4348) * ((y_4353 as f64) - cy_4348))) / ((r_4349 * r_4349) as f64)));;
                if (d_4354 > 0.0) {
                    self.f_addpx_621(x_4352, y_4353, &col_2_8192, ((a_4351 * d_4354) * d_4354));
                }
                x_4352 = x_4352 + 1;
            }
            y_4353 = y_4353 + 1;
        }
    }

    fn f_train9_946(&self, S_6613: &R<S8>, dt_6614: f64, t_6615: f64, now_6616: i64, lit_6617: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>, ks_6618: f64, T0_6619: f64, T1_6620: f64, T2_6621: f64, lamp_6622: f64) {
        let mut hid_6623: bool = false;
        let mut X_6624: i64 = 0;
        let mut n_6625: i64 = 0;
        let mut i_6626: i64 = 0;
        let mut j_6627: i64 = 0;
        let mut row_6628: Arr<Sym> = <Arr<Sym>>::u();
        let mut x_6629: i64 = 0;
        let mut y_6630: i64 = 0;
        let mut ch_6631: Sym = Sym(0);
        let mut P9_6633: R<S26> = <R<S26>>::u();
        let mut B9_6634: Arr<f64> = <Arr<f64>>::u();
        let mut u_6635: f64 = f64::NAN;
        let mut sx_6636: f64 = f64::NAN;
        let mut sy_6637: f64 = f64::NAN;
        let mut i_3_9188: i64 = 0;
        let mut x_3_9191: i64 = 0;
        hid_6623 = ((S_6613.tx_.get() > 134.0) || (S_6613.tx_.get() < 56.0));
        if !(((now_6616 == 11) && hid_6623) && (S_6613.tx_.get() > 134.0)) {
            {  let t0 = S_6613.tx_.get(); let t1 = (t0 + (dt_6614 * (if (now_6616 == 9) { 6.0 } else { 7.5 }))); S_6613.tx_.set(t1);  };
        }
        if (S_6613.tx_.get() > 142.0) {
            S_6613.tx_.set(50.0);;
        }
        if (hid_6623 && (S_6613.tx_.get() > 134.0)) {
            return;
        }
        X_6624 = i64f(m::round(S_6613.tx_.get()));
        P9_6633 = { let t2: Arr<f64> = (lit_6617.f())(self, &((if (S_6613.cov_.get() > 0.6) { Arr::of(vec![252.0, 252.0, 255.0]) } else { Arr::of(vec![255.0, 232.0, 192.0]) })), 0.95, 0.3); let t3: Arr<f64> = (lit_6617.f())(self, &(Arr::of(vec![240.0, 60.0, 64.0])), 0.95, 0.35); let t4: Arr<f64> = self.f_mix_615(&(lit_6617.f())(self, &(Arr::of(vec![108.0, 136.0, 192.0])), 0.9, 0.2), &Arr::of(vec![255.0, 228.0, 140.0]), lamp_6622); let t5: Arr<f64> = (lit_6617.f())(self, &(Arr::of(vec![72.0, 72.0, 120.0])), 0.85, 0.2); let t6: Arr<f64> = (lit_6617.f())(self, &(Arr::of(vec![32.0, 160.0, 136.0])), 0.95, 0.4); let t7: Arr<f64> = self.f_mix_615(&Arr::of(vec![255.0, 232.0, 160.0]), &Arr::of(vec![255.0, 248.0, 208.0]), lamp_6622); let t8: Arr<f64> = (lit_6617.f())(self, &(Arr::of(vec![248.0, 192.0, 64.0])), 0.95, 0.35); R::new(S26 { d: [JC::new(t2), JC::new(t3), JC::new(t4), JC::new(t5), JC::new(t6), JC::new(t7), JC::new(t8)], x: Default::default() }) };
        B9_6634 = (lit_6617.f())(self, &(Arr::of(vec![72.0, 160.0, 232.0])), 0.95, 0.35);
        n_6625 = 0;;
        'l1: while (n_6625 < 3) {
            row_6628 = (if (n_6625 != 0) { self.g_WAG_6012.clone() } else { self.g_LOCO_6011.clone() });;
            j_6627 = 0;;
            'l2: while (j_6627 < row_6628.len()) {
                i_6626 = 0;;
                'l3: while (i_6626 < 7) {
                    'c3: {
                        ch_6631 = self.st.char_at(row_6628.get(j_6627), (i_6626 as f64));;
                        if (ch_6631 == Sym(48)) {
                            break 'c3;
                        }
                        x_6629 = (((X_6624 - 7) - (n_6625 * 8)) + i_6626);;
                        y_6630 = ((46 - row_6628.len()) + j_6627);;
                        if ((x_6629 < 58) || (x_6629 > 105)) {
                            break 'c3;
                        }
                        self.f_px_617_1(x_6629, y_6630, &(if ((n_6625 == 2) && (ch_6631 == Sym(101))) { B9_6634.clone() } else { P9_6633.dg(ch_6631) }), f64::NAN);
                    }
                    i_6626 = i_6626 + 1;
                }
                j_6627 = j_6627 + 1;
            }
            if (n_6625 != 0) {
                x_3_9191 = (X_6624 - (8 * n_6625));;
                if ((x_3_9191 >= 58) && (x_3_9191 <= 105)) {
                    self.f_px_617_1(x_3_9191, 44, &P9_6633.d[3].get(), f64::NAN);
                }
            }
            n_6625 = n_6625 + 1;
        }
        if ((lamp_6622 > 0.2) && (X_6624 < 106)) {
            self.f_pool_642_0((X_6624 + 2), 44, 7, &Arr::of(vec![255.0, 208.0, 128.0]), ((0.4 * lamp_6622) * (((0.4 * T0_6619) + T1_6620) + T2_6621)));
        }
        i_3_9188 = 0;;
        'l4: while (i_3_9188 < 7) {
            'c4: {
                u_6635 = (((t_6615 * 0.9) + ((i_3_9188 as f64) / 7.0)) % 1.0);
                sx_6636 = (((X_6624 - 2) as f64) - (u_6635 * 13.0));
                sy_6637 = ((40.0 - (u_6635 * 7.0)) - ((i_3_9188 % 2) as f64));
                if (((sx_6636 < 58.0) || (sx_6636 > 105.0)) || ((X_6624 - 2) > 107)) {
                    break 'c4;
                }
                self.f_rect_618_7(sx_6636, sy_6637, (if (u_6635 > 0.5) { 3 } else { 2 }), (if (u_6635 > 0.25) { 2 } else { 1 }), &(lit_6617.f())(self, &(Arr::of(vec![255.0, 255.0, 255.0])), 0.98, 0.3), (0.75 * (1.0 - u_6635)));
            }
            i_3_9188 = i_3_9188 + 1;
        }
    }

    fn f_TOWER_945_1(&self, x_6611: f64, y_6612: f64) -> bool {
        return ((((x_6611 > 77.0) && (x_6611 < 87.0)) && (y_6612 > 19.0)) || ((y_6612 <= 19.0) && (m::abs((x_6611 - 82.0)) <= ((0.4 + (((y_6612 - 6.0) * (y_6612 - 6.0)) * 0.013)) + ((y_6612 - 6.0) * 0.13)))));
    }

    fn f_smoke9_947(&self, t_6638: f64, L_6639: &R<S13>, lit_6640: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>, S_6641: &R<S8>, ks_6642: f64, T2_6643: f64, lamp_6644: f64) {
        let mut c_6645: Arr<f64> = <Arr<f64>>::u();
        let mut n_6646: i64 = 0;
        let mut i_6647: i64 = 0;
        let mut u_6648: f64 = f64::NAN;
        let mut x_6649: f64 = f64::NAN;
        let mut y_6650: f64 = f64::NAN;
        c_6645 = (lit_6640.f())(self, &(Arr::of(vec![244.0, 240.0, 252.0])), 0.96, 0.3);
        n_6646 = 0;;
        'l1: while (n_6646 < self.g_CHIM_5979.len()) {
            i_6647 = 0;;
            'l2: while (i_6647 < 9) {
                'c2: {
                    u_6648 = ((((t_6638 * 0.13) + ((i_6647 as f64) / 9.0)) + ((n_6646 as f64) * 0.31)) % 1.0);
                    x_6649 = ((self.g_CHIM_5979.at(n_6646)[0] - ((u_6648 * u_6648) * (3.0 + (5.0 * S_6641.sw_.get())))) - (m::sin((((u_6648 * 7.0) - (t_6638 * 0.7)) + (n_6646 as f64))) * (0.5 + u_6648)));
                    y_6650 = (self.g_CHIM_5979.at(n_6646)[1] - (u_6648 * 14.0));
                    if ((y_6650 < 2.0) || self.f_TOWER_945_1((x_6649 + 1.0), y_6650)) {
                        break 'c2;
                    }
                    self.f_rect_618_7(x_6649, y_6650, (if (u_6648 > 0.35) { (2 + (i_6647 % 2)) } else { (1 + (i_6647 % 2)) }), (if (u_6648 > 0.5) { 2 } else { 1 }), &c_6645, ((0.62 * (1.0 - u_6648)) * (if (((n_6646 % 2) != 0) && (S_6641.sw_.get() > 0.6)) { 0.6 } else { 1.0 })));
                }
                i_6647 = i_6647 + 1;
            }
            n_6646 = n_6646 + 1;
        }
    }

    fn f_pond9_948(&self, a_6651: f64) {
        let mut F_6652: Ta<u8> = <Ta<u8>>::u();
        let mut x_6653: i64 = 0;
        let mut y_6654: i64 = 0;
        let mut p_6655: i64 = 0;
        let mut i_6656: i64 = 0;
        let mut j_6657: i64 = 0;
        F_6652 = self.g_fb_5.clone();
        y_6654 = 47;;
        'l1: while (y_6654 < 51) {
            x_6653 = 62;;
            'l2: while (x_6653 < 102) {
                'c2: {
                    p_6655 = ((y_6654 * 128) + x_6653);
                    if (self.g_TN_5977.on_.r().geti(p_6655) != 2) {
                        break 'c2;
                    }
                    i_6656 = (p_6655 * 3);
                    j_6657 = (((((93 - y_6654) - (y_6654 - 47)) * 128) + x_6653) * 3);
                    { let t0 = i_6656; let t1 = F_6652.geti(t0); let t2 = ((t1 as f64) + (((F_6652.geti(j_6657) - F_6652.geti(i_6656)) as f64) * a_6651)); F_6652.set(t0, t2);  };
                    { let t3 = (i_6656 + 1); let t4 = F_6652.geti(t3); let t5 = ((t4 as f64) + (((F_6652.geti((j_6657 + 1)) - F_6652.geti((i_6656 + 1))) as f64) * a_6651)); F_6652.set(t3, t5);  };
                    { let t6 = (i_6656 + 2); let t7 = F_6652.geti(t6); let t8 = ((t7 as f64) + (((F_6652.geti((j_6657 + 2)) - F_6652.geti((i_6656 + 2))) as f64) * a_6651)); F_6652.set(t6, t8);  };
                }
                x_6653 = x_6653 + 1;
            }
            y_6654 = y_6654 + 1;
        }
    }

    fn f_veil_953(&self, ph_6687: f64, k_6688: f64, c_6689: &Arr<f64>) {
        let l_g_GP_5971 = self.g_GP_5971.sl();
        let l_g_RR_5968 = self.g_RR_5968.sl();
        let l_g_HWY_6037 = self.g_HWY_6037.sl();
        let mut F_6690: Ta<u8> = <Ta<u8>>::u();
        let mut n_6691: i64 = 0;
        let mut p_6692: i64 = 0;
        let mut x_6693: f64 = f64::NAN;
        let mut y_6694: i64 = 0;
        let mut u_6695: f64 = f64::NAN;
        let mut v_6696: f64 = f64::NAN;
        let mut a_6697: f64 = f64::NAN;
        let mut i_6698: i64 = 0;
        let mut u_2_9219: f64 = f64::NAN;
        let mut a_3_9223: f64 = f64::NAN;
        F_6690 = self.g_fb_5.clone();
        n_6691 = 0;;
        'l1: while (n_6691 < self.g_GP_5971.len()) {
            'c1: {
                p_6692 = l_g_GP_5971.geti(n_6691);;
                if (l_g_RR_5968.get(p_6692) > 0.94) {
                    break 'c1;
                }
                y_6694 = (i32f(((p_6692 as f64) / 128.0)) | i32i(0));;
                if (y_6694 < 10) {
                    break 'c1;
                }
                x_6693 = ((p_6692 % 128) as f64);;
                u_6695 = ((x_6693 - 82.0) / (l_g_HWY_6037.get(y_6694) + 1.0));;
                u_2_9219 = (u_6695 + (((u_6695 * u_6695) * u_6695) * 0.4));;
                v_6696 = self.f_nz_877_0((((u_2_9219 * 34.0) + (ph_6687 * 21.0)) + ((y_6694 as f64) * 1.3)), (((y_6694 as f64) * 1.6) + 5.0));;
                a_6697 = ((v_6696 - 0.34) * 2.0);;
                if (a_6697 <= 0.0) {
                    break 'c1;
                }
                if (a_6697 > 1.0) {
                    a_6697 = 1.0;;
                }
                a_3_9223 = ((((i64f(m::floor(((a_6697 * 4.0) + 0.5))) as f64) / 4.0) * k_6688) * (0.18 + (0.56 * self.f_smooth01_150_4(y_6694, 18, 40))));;
                i_6698 = (p_6692 * 3);;
                { let t0 = i_6698; let t1 = F_6690.geti(t0); let t2 = ((t1 as f64) + ((c_6689.get(0) - (F_6690.geti(i_6698) as f64)) * a_3_9223)); F_6690.set(t0, t2);  };
                { let t3 = (i_6698 + 1); let t4 = F_6690.geti(t3); let t5 = ((t4 as f64) + ((c_6689.get(1) - (F_6690.geti((i_6698 + 1)) as f64)) * a_3_9223)); F_6690.set(t3, t5);  };
                { let t6 = (i_6698 + 2); let t7 = F_6690.geti(t6); let t8 = ((t7 as f64) + ((c_6689.get(2) - (F_6690.geti((i_6698 + 2)) as f64)) * a_3_9223)); F_6690.set(t6, t8);  };
            }
            n_6691 = n_6691 + 1;
        }
    }

    fn f_rainShade_954(&self, t_6699: f64, a_6700: f64) {
        let l_g_RR_5968 = self.g_RR_5968.sl();
        let mut F_6701: Ta<u8> = <Ta<u8>>::u();
        let mut i_6702: i64 = 0;
        let mut j_6703: i64 = 0;
        let mut x_6704: f64 = f64::NAN;
        let mut y_6705: f64 = f64::NAN;
        let mut p_6706: i64 = 0;
        let mut yy_6707: i64 = 0;
        let mut xx_6708: i64 = 0;
        let mut k_6709: i64 = 0;
        let mut m_6710: f64 = f64::NAN;
        F_6701 = self.g_fb_5.clone();
        i_6702 = 0;;
        'l1: while (i_6702 < 7) {
            y_6705 = ((((t_6699 * (5.0 + (3.0 * self.f_hsh_622_1((i_6702 * 3))))) + (self.f_hsh_622_1((i_6702 * 7)) * 70.0)) % 70.0) - 10.0);;
            x_6704 = ((58.0 + ((i_6702 as f64) * 7.6)) + (2.0 * m::sin(((y_6705 * 0.14) + (i_6702 as f64)))));;
            j_6703 = 0;;
            'l2: while (j_6703 < 9) {
                'c2: {
                    yy_6707 = i64f(m::round((y_6705 - (j_6703 as f64))));
                    xx_6708 = i64f(m::round(((x_6704 + (2.0 * m::sin((((y_6705 - (j_6703 as f64)) * 0.14) + (i_6702 as f64))))) - (2.0 * m::sin(((y_6705 * 0.14) + (i_6702 as f64)))))));
                    if ((yy_6707 < 0) || (yy_6707 >= 51)) {
                        break 'c2;
                    }
                    k_6709 = 0;
                    'l3: while (k_6709 < 2) {
                        'c3: {
                            p_6706 = (((yy_6707 * 128) + xx_6708) + k_6709);;
                            if (l_g_RR_5968.get(p_6706) > 0.92) {
                                break 'c3;
                            }
                            m_6710 = (1.0 - ((a_6700 * 0.4) * (1.0 - ((j_6703 as f64) / 9.0))));
                            { let t0 = (p_6706 * 3); let t1 = F_6701.geti(t0); let t2 = ((t1 as f64) * m_6710); F_6701.set(t0, t2);  };
                            { let t3 = ((p_6706 * 3) + 1); let t4 = F_6701.geti(t3); let t5 = ((t4 as f64) * m_6710); F_6701.set(t3, t5);  };
                            { let t6 = ((p_6706 * 3) + 2); let t7 = F_6701.geti(t6); let t8 = ((t7 as f64) * ((m_6710 * 0.98) + 0.02)); F_6701.set(t6, t8);  };
                        }
                        k_6709 = k_6709 + 1;
                    }
                }
                j_6703 = j_6703 + 1;
            }
            i_6702 = i_6702 + 1;
        }
    }

    fn f_breath9_955(&self, t_6711: f64, k_6712: f64) {
        let l_g_CLR_6013 = self.g_CLR_6013.sl();
        let mut i_6713: i64 = 0;
        let mut T_6714: f64 = f64::NAN;
        let mut u_6715: f64 = f64::NAN;
        let mut x0_6716: f64 = f64::NAN;
        let mut y1_6717: f64 = f64::NAN;
        let mut f_6718: f64 = f64::NAN;
        let mut y_6719: i64 = 0;
        let mut x_6720: i64 = 0;
        let mut j_6721: i64 = 0;
        let _ = self.g_CLR_6013.fill(0.0, f64::NAN, f64::NAN);
        i_6713 = 0;
        'l1: while (i_6713 < 7) {
            T_6714 = (15.0 + (5.0 * self.f_hsh_622_1((i_6713 * 3))));
            u_6715 = (((t_6711 + (self.f_hsh_622_1((i_6713 * 7)) * T_6714)) % T_6714) / T_6714);
            x0_6716 = ((56.0 + ((i_6713 as f64) * 8.2)) + (2.0 * self.f_hsh_622_1(i_6713)));
            y1_6717 = (4.0 + (60.0 * self.f_smooth01_150_2(u_6715, 0, 0.55)));
            f_6718 = (1.0 - self.f_smooth01_150_3(u_6715, 0.6, 1));
            y_6719 = 3;;
            'l2: while (((y_6719 as f64) < y1_6717) && (y_6719 < 51)) {
                x_6720 = i64f(m::round((x0_6716 + (1.4 * m::sin((((y_6719 as f64) * 0.2) + (i_6713 as f64)))))));;
                j_6721 = 0;;
                'l3: while (j_6721 < 3) {
                    l_g_CLR_6013.set((((x_6720 + j_6721) * 64) + y_6719), m::max(l_g_CLR_6013.get((((x_6720 + j_6721) * 64) + y_6719)), (f_6718 * (if (j_6721 == 1) { 0.9 } else { 0.6 }))));;
                    j_6721 = j_6721 + 1;
                }
                y_6719 = y_6719 + 1;
            }
            i_6713 = i_6713 + 1;
        }
    }

    fn f_lerp_3_1(&self, a_325: f64, b_326: f64, t_327: f64) -> f64 {
        return (a_325 + ((b_326 - a_325) * t_327));
    }

    fn f_glassOn_916(&self, cd_6333: f64, cc_6334: &Arr<f64>, fr_6335: f64, fc_6336: &Arr<f64>, rc_6337: &Arr<f64>, rk_6338: f64, ra_6339: f64, hl_6340: f64, t_6341: f64, clr_6342: &Ta<f32>) {
        let l_g_GP_5971 = self.g_GP_5971.sl();
        let l_g_RR_5968 = self.g_RR_5968.sl();
        let l_g_BRE_5991 = self.g_BRE_5991.sl();
        let l_g_FRO_5990 = self.g_FRO_5990.sl();
        let l_g_AN_5969 = self.g_AN_5969.sl();
        let l_g_GA_5967 = self.g_GA_5967.sl();
        let mut F_6343: Ta<u8> = <Ta<u8>>::u();
        let mut n_6344: i64 = 0;
        let mut p_6345: i64 = 0;
        let mut i_6346: i64 = 0;
        let mut a_6347: i64 = 0;
        let mut r_6348: f64 = f64::NAN;
        let mut d_6350: f64 = f64::NAN;
        let mut a_2_9020: f64 = f64::NAN;
        let mut a_3_9021: f64 = f64::NAN;
        let mut a_4_9022: f64 = f64::NAN;
        let mut a_5_9023: i64 = 0;
        let mut a_6_9024: f64 = f64::NAN;
        let mut d_3_9027: f64 = f64::NAN;
        F_6343 = self.g_fb_5.clone();
        n_6344 = 0;;
        'l1: while (n_6344 < self.g_GP_5971.len()) {
            p_6345 = l_g_GP_5971.geti(n_6344);;
            i_6346 = (p_6345 * 3);;
            r_6348 = l_g_RR_5968.get(p_6345);;
            a_6347 = 0;;
            if (cd_6333 > 0.01) {
                a_2_9020 = ((((l_g_BRE_5991.get(p_6345) * cd_6333) * 1.05) + ((cd_6333 - 1.0) * 0.35)) - clr_6342.get((((p_6345 % 128) * 64) + (i32f(((p_6345 as f64) / 128.0)) | i32i(0)))));;
                if (a_2_9020 > 0.86) {
                    a_2_9020 = 0.86;;
                }
                if (a_2_9020 > 0.0) {
                    { let t0 = i_6346; let t1 = F_6343.geti(t0); let t2 = ((t1 as f64) + ((cc_6334.get(0) - (F_6343.geti(i_6346) as f64)) * a_2_9020)); F_6343.set(t0, t2);  };
                    { let t3 = (i_6346 + 1); let t4 = F_6343.geti(t3); let t5 = ((t4 as f64) + ((cc_6334.get(1) - (F_6343.geti((i_6346 + 1)) as f64)) * a_2_9020)); F_6343.set(t3, t5);  };
                    { let t6 = (i_6346 + 2); let t7 = F_6343.geti(t6); let t8 = ((t7 as f64) + ((cc_6334.get(2) - (F_6343.geti((i_6346 + 2)) as f64)) * a_2_9020)); F_6343.set(t6, t8);  };
                }
            }
            if (fr_6335 > 0.01) {
                a_3_9021 = (((fr_6335 * 1.02) - l_g_FRO_5990.get(p_6345)) * 6.0);;
                if (a_3_9021 > 0.0) {
                    if (a_3_9021 > 0.86) {
                        a_3_9021 = 0.86;;
                    }
                    { let t9 = i_6346; let t10 = F_6343.geti(t9); let t11 = ((t10 as f64) + ((fc_6336.get(0) - (F_6343.geti(i_6346) as f64)) * a_3_9021)); F_6343.set(t9, t11);  };
                    { let t12 = (i_6346 + 1); let t13 = F_6343.geti(t12); let t14 = ((t13 as f64) + ((fc_6336.get(1) - (F_6343.geti((i_6346 + 1)) as f64)) * a_3_9021)); F_6343.set(t12, t14);  };
                    { let t15 = (i_6346 + 2); let t16 = F_6343.geti(t15); let t17 = ((t16 as f64) + ((fc_6336.get(2) - (F_6343.geti((i_6346 + 2)) as f64)) * a_3_9021)); F_6343.set(t15, t17);  };
                }
            }
            if (r_6348 > 0.84) {
                d_6350 = m::cos((l_g_AN_5969.get(p_6345) - ra_6339));;
                a_4_9022 = (if (r_6348 > 0.95) { (0.34 + ((0.5 * (if (d_6350 > 0.0) { d_6350 } else { 0.0 })) * rk_6338)) } else { (if (r_6348 > 0.91) { (-0.16) } else { (((r_6348 - 0.84) * 1.6) * (0.4 + ((if (d_6350 > 0.0) { d_6350 } else { 0.0 }) * rk_6338))) }) });;
                if (a_4_9022 > 0.0) {
                    a_4_9022 = (a_4_9022 * l_g_GA_5967.get(p_6345));;
                    { let t18 = i_6346; let t19 = F_6343.geti(t18); let t20 = ((t19 as f64) + ((rc_6337.get(0) - (F_6343.geti(i_6346) as f64)) * a_4_9022)); F_6343.set(t18, t20);  };
                    { let t21 = (i_6346 + 1); let t22 = F_6343.geti(t21); let t23 = ((t22 as f64) + ((rc_6337.get(1) - (F_6343.geti((i_6346 + 1)) as f64)) * a_4_9022)); F_6343.set(t21, t23);  };
                    { let t24 = (i_6346 + 2); let t25 = F_6343.geti(t24); let t26 = ((t25 as f64) + ((rc_6337.get(2) - (F_6343.geti((i_6346 + 2)) as f64)) * a_4_9022)); F_6343.set(t24, t26);  };
                } else {
                    { let t27 = i_6346; let t28 = F_6343.geti(t27); let t29 = ((t28 as f64) * (1.0 + a_4_9022)); F_6343.set(t27, t29);  };
                    { let t30 = (i_6346 + 1); let t31 = F_6343.geti(t30); let t32 = ((t31 as f64) * (1.0 + a_4_9022)); F_6343.set(t30, t32);  };
                    { let t33 = (i_6346 + 2); let t34 = F_6343.geti(t33); let t35 = ((t34 as f64) * (1.0 + a_4_9022)); F_6343.set(t33, t35);  };
                }
            }
            if ((r_6348 > 0.7) && (r_6348 < 0.88)) {
                d_3_9027 = (l_g_AN_5969.get(p_6345) - hl_6340);;
                a_5_9023 = (if ((m::abs(d_3_9027) < 0.34) && (m::abs(d_3_9027) > 0.045)) { 1 } else { 0 });;
                if ((a_5_9023 != 0) && (m::abs((r_6348 - 0.79)) > 0.012)) {
                    a_6_9024 = 0.3;;
                    { let t36 = i_6346; let t37 = F_6343.geti(t36); let t38 = ((t37 as f64) + (((255 - F_6343.geti(i_6346)) as f64) * a_6_9024)); F_6343.set(t36, t38);  };
                    { let t39 = (i_6346 + 1); let t40 = F_6343.geti(t39); let t41 = ((t40 as f64) + (((255 - F_6343.geti((i_6346 + 1))) as f64) * a_6_9024)); F_6343.set(t39, t41);  };
                    { let t42 = (i_6346 + 2); let t43 = F_6343.geti(t42); let t44 = ((t43 as f64) + (((255 - F_6343.geti((i_6346 + 2))) as f64) * a_6_9024)); F_6343.set(t42, t44);  };
                }
            }
            n_6344 = n_6344 + 1;
        }
    }

    fn f_key9_956(&self, a_6722: f64, lit_6723: &FnV<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64> + '_>, ks_6724: f64) {
        let mut f_6725: f64 = f64::NAN;
        let mut h_6726: f64 = f64::NAN;
        let mut g_6727: Arr<f64> = <Arr<f64>>::u();
        let mut d_6728: Arr<f64> = <Arr<f64>>::u();
        let mut s_6730: i64 = 0;
        let mut c_6731: f64 = f64::NAN;
        let mut r_6732: f64 = f64::NAN;
        f_6725 = m::cos(a_6722);
        h_6726 = (4.6 * m::abs(f_6725));
        g_6727 = self.f_mix_615(&(lit_6723.f())(self, &(Arr::of(vec![255.0, 208.0, 96.0])), 0.95, 0.4), &Arr::of(vec![224.0, 168.0, 80.0]), 0.35);
        d_6728 = self.f_mix_615(&(lit_6723.f())(self, &(Arr::of(vec![200.0, 136.0, 64.0])), 0.85, 0.2), &Arr::of(vec![140.0, 96.0, 72.0]), 0.3);
        self.f_rect_618_3(50, 57, 6, 2, &d_6728, f64::NAN);
        self.f_hl_619_3(50, 57, 6, &g_6727, f64::NAN);
        self.f_rect_618_3(48, 57, 3, 2, &g_6727, f64::NAN);
        if (h_6726 < 1.7) {
            self.f_rect_618_3(46, 57, 5, 2, &d_6728, f64::NAN);
            self.f_hl_619_3(46, 57, 5, &g_6727, f64::NAN);
        } else {
            s_6730 = (-1);;
            'l1: while (s_6730 < 2) {
                c_6731 = (58.0 + (((s_6730 as f64) * h_6726) * 0.62));
                r_6732 = m::max(1.0, (h_6726 * 0.52));
                self.f_ell_638(48.5, c_6731, 2.6, r_6732, &(if ((f_6725 * (s_6730 as f64)) > 0.0) { g_6727.clone() } else { d_6728.clone() }), f64::NAN);
                if (r_6732 > 1.7) {
                    self.f_ell_638(48.5, c_6731, 1.1, (r_6732 - 1.1), &Arr::of(vec![88.0, 52.0, 88.0]), 0.85);
                }
                s_6730 = (s_6730 + 2);;
            }
        }
    }

    fn f_rect_618_10(&self, x_4165: f64, y_4166: i64, w_4167: f64, h_4168: i64, c_4169: [f64; 3], a_4170: f64) {
        let mut c_4169 = c_4169;
        let mut a_4170 = a_4170;
        let mut j_4171: i64 = 0;
        let mut x_2_8141: i64 = 0;
        let mut y_2_8142: i64 = 0;
        let mut w_2_8143: i64 = 0;
        if a_4170.is_nan() {
            a_4170 = 1.0;;
        }
        if !(a_4170 > 0.0) {
            return;
        }
        x_2_8141 = ((i32f((x_4165 + 512.0)) | i32i(0)) - 512);;
        y_2_8142 = ((i32i((y_4166 + 512)) | i32i(0)) - 512);;
        w_2_8143 = i64f(m::ceil(w_4167));;
        j_4171 = 0;
        'l1: while (j_4171 < h_4168) {
            self.f_span_616_1((x_2_8141 as f64), ((x_2_8141 + w_2_8143) as f64), (y_2_8142 + j_4171), c_4169, a_4170);
            j_4171 = j_4171 + 1;
        }
    }

    fn f_hl_619_5(&self, x_4172: f64, y_4173: i64, w_4174: f64, c_4175: [f64; 3], a_4176: f64) {
        self.f_rect_618_10(x_4172, y_4173, w_4174, 1, c_4175, a_4176);
    }

    fn f_puddle_958(&self, t_6758: f64, k_6759: f64, c_6760: &Arr<f64>, pal_6761: &Arr<Arr<f64>>, S_6762: &R<S8>) {
        let mut F_6763: Ta<u8> = <Ta<u8>>::u();
        let mut x_6764: i64 = 0;
        let mut y_6765: i64 = 0;
        let mut i_6766: i64 = 0;
        let mut j_6767: i64 = 0;
        let mut v_6768: f64 = f64::NAN;
        let mut a_6769: f64 = f64::NAN;
        let mut x_3_9270: f64 = f64::NAN;
        let mut i_3_9273: i64 = 0;
        let mut a_3_9275: f64 = f64::NAN;
        if (k_6759 < 0.02) {
            return;
        }
        F_6763 = self.g_fb_5.clone();
        y_6765 = 59;;
        'l1: while (y_6765 < 63) {
            x_6764 = 0;;
            'l2: while (x_6764 < 128) {
                'c2: {
                    v_6768 = (((k_6759 * 1.5) - (m::abs(((y_6765 as f64) - 60.6)) * 0.3)) - (self.f_nz_877_1(((x_6764 as f64) * 2.2), ((y_6765 * 3) + 9)) * 0.9));;
                    if (v_6768 < 0.0) {
                        break 'c2;
                    }
                    if (((x_6764 > 52) && (x_6764 < 112)) && (y_6765 < 62)) {
                        break 'c2;
                    }
                    i_6766 = (((y_6765 * 128) + x_6764) * 3);;
                    a_6769 = (m::min(0.62, (0.4 + v_6768)) * (0.45 + ((0.55 * k_6759) * k_6759)));;
                    { let t0 = i_6766; let t1 = F_6763.geti(t0); let t2 = ((t1 as f64) + ((c_6760.get(0) - (F_6763.geti(i_6766) as f64)) * a_6769)); F_6763.set(t0, t2);  };
                    { let t3 = (i_6766 + 1); let t4 = F_6763.geti(t3); let t5 = ((t4 as f64) + ((c_6760.get(1) - (F_6763.geti((i_6766 + 1)) as f64)) * a_6769)); F_6763.set(t3, t5);  };
                    { let t6 = (i_6766 + 2); let t7 = F_6763.geti(t6); let t8 = ((t7 as f64) + ((c_6760.get(2) - (F_6763.geti((i_6766 + 2)) as f64)) * a_6769)); F_6763.set(t6, t8);  };
                }
                x_6764 = x_6764 + 1;
            }
            y_6765 = y_6765 + 1;
        }
        i_3_9273 = 0;;
        'l3: while ((i_3_9273 as f64) < (5.0 * k_6759)) {
            a_3_9275 = (((t_6758 * 0.8) + ((i_3_9273 as f64) * 0.37)) % 1.0);;
            j_6767 = i64f(m::floor(((t_6758 * 0.8) + ((i_3_9273 as f64) * 0.37))));;
            x_3_9270 = (self.f_hsh_622_1(((j_6767 * 3) + (i_3_9273 * 7))) * 44.0);;
            self.f_hl_619_5((x_3_9270 - (a_3_9275 * 2.0)), 60, (1.0 + (a_3_9275 * 4.0)), [255.0, 255.0, 255.0], ((0.5 * (1.0 - a_3_9275)) * k_6759));
            i_3_9273 = i_3_9273 + 1;
        }
    }

    fn f_anon_920(&self, c_6375: &R<S9>, o_6376: &R<S0>) {
        let mut k_6377: R<S12> = <R<S12>>::u();
        let mut t_6378: f64 = f64::NAN;
        let mut dt_6379: f64 = f64::NAN;
        let mut S_6380: R<S8> = <R<S8>>::u();
        let mut i_6381: i64 = 0;
        let mut j_6382: i64 = 0;
        let mut x_6383: f64 = f64::NAN;
        let mut y_6384: i64 = 0;
        let mut q_6385: f64 = f64::NAN;
        let mut a_6387: f64 = f64::NAN;
        let mut e_6388: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        let mut n_6389: i64 = 0;
        let mut now_6390: i64 = 0;
        let mut ph_6391: i64 = 0;
        let mut act_6392: Arr<f64> = <Arr<f64>>::u();
        let mut sum_6393: f64 = f64::NAN;
        let mut nd_6394: f64 = f64::NAN;
        let mut nF_6395: f64 = f64::NAN;
        let mut T0_6396: f64 = f64::NAN;
        let mut T1_6397: f64 = f64::NAN;
        let mut T2_6398: f64 = f64::NAN;
        let mut L_6399: R<S13> = <R<S13>>::u();
        let mut w_6400: Ta<f64> = <Ta<f64>>::u();
        let mut tg_6401: f64 = f64::NAN;
        let mut ti_6402: [f64; 3] = <[f64; 3]>::u();
        let mut pal_6403: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut r9_6404: f64 = f64::NAN;
        let mut g9_6405: f64 = f64::NAN;
        let mut b9_6406: f64 = f64::NAN;
        let mut amb_6410: Arr<f64> = <Arr<f64>>::u();
        let mut key_6411: Arr<f64> = <Arr<f64>>::u();
        let mut ks_6412: f64 = f64::NAN;
        let mut orb_6413: f64 = f64::NAN;
        let mut rbA_6414: f64 = f64::NAN;
        let mut csh_6415: f64 = f64::NAN;
        let mut fl_6417: i64 = 0;
        let mut sf_6418: R<S14> = <R<S14>>::u();
        let mut thu_6419: f64 = f64::NAN;
        let mut KL_6420: f64 = f64::NAN;
        let mut ku_6421: f64 = f64::NAN;
        let mut kp_6422: f64 = f64::NAN;
        let mut pulse_6423: f64 = f64::NAN;
        let mut ai_6424: f64 = f64::NAN;
        let mut lpT_6425: f64 = f64::NAN;
        let mut lamp_6426: f64 = f64::NAN;
        let mut dkl_6427: f64 = f64::NAN;
        let mut suy_6428: f64 = f64::NAN;
        let mut mny_6429: f64 = f64::NAN;
        let mut ct_6430: Arr<f64> = <Arr<f64>>::u();
        let mut cd_6431: Arr<f64> = <Arr<f64>>::u();
        let mut CP_6432: Arr<f64> = <Arr<f64>>::u();
        let mut fc_6434: Arr<f64> = <Arr<f64>>::u();
        let mut fr1_6435: Arr<f64> = <Arr<f64>>::u();
        let mut fr2_6436: Arr<f64> = <Arr<f64>>::u();
        let mut frE_6437: Arr<f64> = <Arr<f64>>::u();
        let mut si_6438: Arr<f64> = <Arr<f64>>::u();
        let mut fkc_6439: Arr<f64> = <Arr<f64>>::u();
        let mut ta_6440: Arr<f64> = <Arr<f64>>::u();
        let mut i_3_9041: i64 = 0;
        let mut i_4_9042: i64 = 0;
        let mut i_5_9043: i64 = 0;
        let mut i_6_9044: i64 = 0;
        let mut i_7_9045: i64 = 0;
        let mut i_8_9046: i64 = 0;
        let mut i_9_9047: i64 = 0;
        let mut i_10_9048: i64 = 0;
        let mut i_11_9049: i64 = 0;
        let mut i_12_9050: i64 = 0;
        let mut i_13_9051: i64 = 0;
        let mut i_14_9052: i64 = 0;
        let mut q_2_9053: Sym = Sym(0);
        let mut q_3_9054: f64 = f64::NAN;
        let mut q_4_9055: f64 = f64::NAN;
        let mut q_5_9056: f64 = f64::NAN;
        let mut q_6_9057: Arr<f64> = <Arr<f64>>::u();
        let mut q_7_9058: f64 = f64::NAN;
        let mut q_8_9059: i64 = 0;
        let mut q_9_9060: [f64; 3] = <[f64; 3]>::u();
        let mut q_10_9061: Arr<f64> = <Arr<f64>>::u();
        let mut q_11_9062: Arr<f64> = <Arr<f64>>::u();
        let mut q_12_9063: f64 = f64::NAN;
        let mut q_13_9064: Arr<f64> = <Arr<f64>>::u();
        let mut q_14_9065: [f64; 3] = <[f64; 3]>::u();
        let mut q_15_9066: [f64; 2] = <[f64; 2]>::u();
        let mut q_16_9067: Arr<f64> = <Arr<f64>>::u();
        let mut q_17_9068: f64 = f64::NAN;
        let mut q_18_9069: Arr<f64> = <Arr<f64>>::u();
        let mut a_3_9077: f64 = f64::NAN;
        let mut a_4_9078: f64 = f64::NAN;
        let mut a_5_9079: f64 = f64::NAN;
        let mut a_6_9080: f64 = f64::NAN;
        let mut a_7_9081: f64 = f64::NAN;
        let mut a_8_9082: f64 = f64::NAN;
        let mut a_9_9083: f64 = f64::NAN;
        let mut a_10_9084: f64 = f64::NAN;
        let mut a_11_9085: f64 = f64::NAN;
        let mut a_12_9086: f64 = f64::NAN;
        let mut a_13_9087: f64 = f64::NAN;
        let mut a_14_9088: f64 = f64::NAN;
        let mut a_15_9089: f64 = f64::NAN;
        let mut a_16_9090: f64 = f64::NAN;
        let mut a_17_9091: f64 = f64::NAN;
        let mut a_18_9092: f64 = f64::NAN;
        let mut a_19_9093: f64 = f64::NAN;
        let mut e_3_9095: R<S1> = <R<S1>>::u();
        let mut e_4_9096: f64 = f64::NAN;
        let mut e_5_9097: f64 = f64::NAN;
        let mut e_6_9098: f64 = f64::NAN;
        let mut e_7_9099: f64 = f64::NAN;
        let mut fl_2_9100: f64 = f64::NAN;
        let mut fl_3_9101: f64 = f64::NAN;
        let mut y_2_9102: i64 = 0;
        let mut y_3_9103: f64 = f64::NAN;
        let mut y_4_9104: i64 = 0;
        let mut y_5_9105: i64 = 0;
        let mut x_3_9108: f64 = f64::NAN;
        let mut x_4_9109: f64 = f64::NAN;
        let mut x_5_9110: i64 = 0;
        let mut x_6_9111: i64 = 0;
        let mut x_7_9112: i64 = 0;
        let mut x_8_9113: i64 = 0;
        let mut fkc_2_9115: Arr<f64> = <Arr<f64>>::u();
        k_6377 = self.f_wk_88(&c_6375, &o_6376);
        t_6378 = k_6377.t_.get();
        dt_6379 = k_6377.dt_.get();
        S_6380 = c_6375.st_.r().sglobe_.get();
        now_6390 = { let x_ = o_6376.page_.get(); self.g_PG_5948.index_by(|y| *y == x_) };
        if (now_6390 < 0) {
            now_6390 = (if (o_6376.wx_.get() == Sym(134)) { 11 } else { (if (o_6376.wx_.get() == Sym(135)) { 9 } else { (if (o_6376.wx_.get() == Sym(133)) { 5 } else { (if (o_6376.wind_.get() >= 20.0) { 2 } else { (if (o_6376.wx_.get() == Sym(137)) { 3 } else { 0 }) }) }) }) });;
        }
        ph_6391 = (if (o_6376.tod_.get() == Sym(131)) { 1 } else { (if (o_6376.tod_.get() == Sym(132)) { 2 } else { 0 }) });
        if !S_6380.clone().some() {
            S_6380 = { let t0 = c_6375.st_.get(); let t1 = R::new(S8 { w0_: JC::new(Ta::<f64>::new(12.0)), w_: JC::new(Ta::<f64>::new(12.0)), ev_: Cell::new((ph_6391 as f64)), nw_: Cell::new((now_6390 as f64)), ch_: Cell::new(99.0), L_: JC::new(R::new(S13 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() })), g_: Cell::new(1e-9), wet_: Cell::new(1e-9), rb_: Cell::new(-1.0), sd_: Cell::new(1.0), fz_: Cell::new((3.0 + 1e-9)), key_: Cell::new(1e-9), kt_: Cell::new((9.0 + 1e-9)), sw_: Cell::new((self.g_LV_5954.d[18].r().get(now_6390) + 1e-9)), cov_: Cell::new((1.0 - (self.g_LV_5954.d[18].r().get(now_6390) * 0.7))), tx_: Cell::new((60.0 + 1e-9)), gd_: Cell::new((0.3 + 1e-9)), gv_: Cell::new(1.0), gw_: Cell::new(1e-9), bell_: Cell::new(1e-9), bt_: Cell::new((5.0 + 1e-9)), fk_: JC::new(Arr::<R<S19>>::of(vec![])), lp_: Cell::new(((if (ph_6391 != 0) { 1.0 } else { self.g_LV_5954.d[14].r().get(now_6390) }) + 1e-9)), pan_: Cell::new(1e-9), rn_: Cell::new(1e-9), bz_: Cell::new(1e-9), th_: Cell::new(99.0), sfr_: JC::new(<R<S14>>::u()), sfh_: Cell::new(false) }); t0.sglobe_.set(t1.clone()); t1 };;
            { let t5 = S_6380.w0_.get(); let t6 = now_6390; let t7 = { let t2 = S_6380.w_.get(); let t3 = now_6390; let t4 = 1; t2.seti(t3, t4); t4 }; t5.seti(t6, t7); };
            self.g_LK_5956.clone().for_each(|b0_: Sym, b1_: i64| { let mut q_6441: Sym = b0_;         S_6380.L_.r().ds(q_6441, (self.g_LV_5954.dg(q_6441).get(now_6390) + 1e-9));;
 });
            i_6381 = 0;;
            'l1: while (i_6381 < 130) {
                let _ = S_6380.fk_.get().push({ let t8: f64 = (self.f_hsh_622_0(((i_6381 as f64) * 3.7)) * 6.283); let t9: f64 = (0.15 + (0.8 * m::sqrt(self.f_hsh_622_0((((i_6381 as f64) * 5.3) + 1.0))))); let t10: f64 = (self.f_hsh_622_0(((i_6381 as f64) * 7.9)) * 44.0); let t11: f64 = (3.0 + (2.6 * self.f_hsh_622_0(((i_6381 as f64) * 2.1)))); let t12: f64 = ((if ((i_6381 as f64) < (self.g_LV_5954.d[18].r().get(now_6390) * 130.0)) { 1 } else { 0 }) as f64); let t13: f64 = ((if ((i_6381 % 3) == 0) { 1 } else { 0 }) as f64); R::new(S19 { a_: Cell::new(t8), r_: Cell::new(t9), y_: Cell::new(t10), v_: Cell::new(t11), on_: Cell::new(t12), b_: Cell::new(t13) }) });
                i_6381 = i_6381 + 1;
            }
        }
        if ((now_6390 as f64) != S_6380.nw_.get()) {
            if ((S_6380.wet_.get() > 6.0) && (now_6390 < 2)) {
                S_6380.rb_.set(0.0);;
            }
            S_6380.nw_.set((now_6390 as f64));;
            S_6380.ch_.set(0.0);;
        }
        {  let t14 = S_6380.ch_.get(); let t15 = (t14 + dt_6379); S_6380.ch_.set(t15);  };
        S_6380.wet_.set((if ((now_6390 > 4) && (now_6390 < 9)) { m::min(20.0, (S_6380.wet_.get() + dt_6379)) } else { (if (S_6380.ch_.get() < 1.0) { S_6380.wet_.get() } else { 0.0 }) }));;
        q_6385 = (1.0 - m::exp(((-dt_6379) * 0.45)));;
        act_6392 = Arr::<f64>::of(vec![]);
        sum_6393 = 0.0;
        i_3_9041 = 0;;
        'l2: while (i_3_9041 < 12) {
            { let t16 = S_6380.w0_.get(); let t17 = i_3_9041; let t18 = t16.get(t17); let t19 = (t18 + ((((if (i_3_9041 == now_6390) { 1 } else { 0 }) as f64) - S_6380.w0_.r().get(i_3_9041)) * q_6385)); t16.set(t17, t19);  };
            { let t20 = S_6380.w_.get(); let t21 = i_3_9041; let t22 = t20.get(t21); let t23 = (t22 + ((S_6380.w0_.r().get(i_3_9041) - S_6380.w_.r().get(i_3_9041)) * q_6385)); t20.set(t21, t23);  };
            if (S_6380.w_.r().get(i_3_9041) > 0.004) {
                let _ = act_6392.push((i_3_9041 as f64));
                sum_6393 = (sum_6393 + S_6380.w_.r().get(i_3_9041));;
            }
            i_3_9041 = i_3_9041 + 1;
        }
        S_6380.ev_.set((if (S_6380.ev_.get() < (ph_6391 as f64)) { m::min((ph_6391 as f64), (S_6380.ev_.get() + (dt_6379 / 10.0))) } else { m::max((ph_6391 as f64), (S_6380.ev_.get() - (dt_6379 / ((if (S_6380.ev_.get() > 1.0) { 7 } else { 8 }) as f64)))) }));;
        nd_6394 = self.f_smooth01_150_0(S_6380.ev_.get(), 0, 1);
        nF_6395 = self.f_smooth01_150_0(S_6380.ev_.get(), 1, 2);
        T0_6396 = (1.0 - nd_6394);
        T1_6397 = (nd_6394 * (1.0 - nF_6395));
        T2_6398 = nF_6395;
        L_6399 = S_6380.L_.get();
        w_6400 = S_6380.w_.get();
        i_4_9042 = 0;;
        'l3: while (i_4_9042 < self.g_LK_5956.len()) {
            q_2_9053 = self.g_LK_5956.get(i_4_9042);;
            tg_6401 = self.g_LV_5954.dg(q_2_9053).get(now_6390);
            ti_6402 = self.g_LT_5955.dg(q_2_9053);
            if (S_6380.ch_.get() > (if (tg_6401 > L_6399.dg(q_2_9053)) { ti_6402[0] } else { 0.4 })) {
                L_6399.ds(q_2_9053, (if (tg_6401 > L_6399.dg(q_2_9053)) { m::min(tg_6401, (L_6399.dg(q_2_9053) + (dt_6379 / ti_6402[1]))) } else { m::max(tg_6401, (L_6399.dg(q_2_9053) - (dt_6379 / ti_6402[2]))) }));;
            }
            i_4_9042 = i_4_9042 + 1;
        }
        pal_6403 = Arr::<Arr<f64>>::of(vec![]);
        n_6389 = 0;;
        'l4: while (n_6389 < 10) {
            r9_6404 = 1e-7;
            g9_6405 = 1e-7;
            b9_6406 = 1e-7;
            j_6382 = 0;;
            'l5: while (j_6382 < act_6392.len()) {
                a_6387 = (w_6400.getf(act_6392.get(j_6382)) / sum_6393);;
                e_6388 = self.g_TB_5950.at(n_6389).getf(act_6392.get(j_6382));;
                r9_6404 = (r9_6404 + (a_6387 * (((e_6388.at(0)[0] * T0_6396) + (e_6388.at(1)[0] * T1_6397)) + (e_6388.at(2)[0] * T2_6398))));;
                g9_6405 = (g9_6405 + (a_6387 * (((e_6388.at(0)[1] * T0_6396) + (e_6388.at(1)[1] * T1_6397)) + (e_6388.at(2)[1] * T2_6398))));;
                b9_6406 = (b9_6406 + (a_6387 * (((e_6388.at(0)[2] * T0_6396) + (e_6388.at(1)[2] * T1_6397)) + (e_6388.at(2)[2] * T2_6398))));;
                j_6382 = j_6382 + 1;
            }
            let _ = pal_6403.push(Arr::<f64>::of(vec![r9_6404, g9_6405, b9_6406]));
            n_6389 = n_6389 + 1;
        }
        amb_6410 = pal_6403.get(7);
        key_6411 = pal_6403.get(8);
        ks_6412 = self.f_Q1_922(&self.g_KST_5953, &act_6392, &w_6400, sum_6393, T0_6396, T1_6397, T2_6398);
        orb_6413 = self.f_Q1_922(&self.g_ORB_5952, &act_6392, &w_6400, sum_6393, T0_6396, T1_6397, T2_6398);
        rbA_6414 = 0.0;
        if (S_6380.rb_.get() >= 0.0) {
            {  let t24 = S_6380.rb_.get(); let t25 = (t24 + dt_6379); S_6380.rb_.set(t25);  };
            if ((now_6390 > 1) || (ph_6391 != 0)) {
                {  let t26 = m::max(S_6380.rb_.get(), (if (S_6380.rb_.get() < 14.0) { (92.0 + (10.0 * (1.0 - self.f_smooth01_150_0(S_6380.rb_.get(), 8, 14)))) } else { 92.0 })); S_6380.rb_.set(t26); };
            }
            rbA_6414 = (self.f_smooth01_150_0(S_6380.rb_.get(), 8, 14) * (1.0 - self.f_smooth01_150_0(S_6380.rb_.get(), 92, 102)));;
            if (S_6380.rb_.get() > 102.0) {
                S_6380.rb_.set(-1.0);;
            }
        }
        {  let t27 = self.f_clamp_2((S_6380.sd_.get() + (if (S_6380.rb_.get() >= 0.0) { ((-dt_6379) / 4.0) } else { (dt_6379 / 8.0) })), 0.0, 1.0); S_6380.sd_.set(t27); };
        {  let t28 = S_6380.g_.get(); let t29 = (t28 + (dt_6379 * (0.7 + (1.6 * L_6399.d[0].get())))); S_6380.g_.set(t29);  };
        csh_6415 = (L_6399.d[1].get() * self.f_smooth01_150_1(m::sin(((t_6378 * 0.33) + 0.6)), (-0.1), 0.55));
        ks_6412 = (ks_6412 * (1.0 - ((0.72 * csh_6415) * (1.0 - (0.5 * nd_6394)))));;
        if (csh_6415 > 0.01) {
            a_3_9077 = (1.0 - (0.2 * csh_6415));;
            amb_6410 = {  let t30 = Arr::<f64>::of(vec![(amb_6410.get(0) * a_3_9077), (amb_6410.get(1) * a_3_9077), (amb_6410.get(2) * (a_3_9077 + (0.05 * csh_6415)))]); pal_6403.set(7, t30.clone()); t30 };;
        }
        fl_6417 = 0;
        {  let t31 = S_6380.fz_.get(); let t32 = (t31 + dt_6379); S_6380.fz_.set(t32);  };
        if (((now_6390 > 10) && (S_6380.ch_.get() > 6.0)) && (S_6380.fz_.get() > 13.0)) {
            S_6380.fz_.set(0.0);;
        }
        sf_6418 = { let t33 = S_6380.sfr_.get(); if t33.some() { t33 } else { {  let t34 = self.f_make_595(&R::new(S21 { id_: Cell::new(Sym(138)), x0_: Cell::new(0.0), x1_: Cell::new(64.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(39.0), top_: Cell::new(2.0), base_: Cell::new(22.0), ground_: Cell::new(34.0), light_: Cell::new(-1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([2.0, 44.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(139)) })); S_6380.sfr_.set(t34.clone()); t34 } } };
        let _ = self.f_step_599(&sf_6418, w_6400.get(10), t_6378);
        if (((sf_6418.flash_.get() > 0.3) && !S_6380.sfh_.get()) && (S_6380.fz_.get() > 5.0)) {
            S_6380.fz_.set(0.0);;
        }
        S_6380.sfh_.set((sf_6418.flash_.get() > 0.3));;
        fl_2_9100 = (if (S_6380.fz_.get() < 0.35) { self.f_smooth01_150_2(S_6380.fz_.get(), 0, 0.35) } else { m::exp(((-(S_6380.fz_.get() - 0.35)) * 1.3)) });;
        if (fl_2_9100 < 0.01) {
            fl_2_9100 = 0.0;;
        }
        fl_2_9100 = (fl_2_9100 * self.f_clamp_2((w_6400.get(11) * 0.7), 0.0, 1.0));;
        fl_3_9101 = m::max(fl_2_9100, sf_6418.flash_.get());;
        thu_6419 = ((self.f_clamp_2((w_6400.get(10) * 1.2), 0.0, 1.0) * self.f_smooth01_150_1(S_6380.fz_.get(), 2.2, 2.9)) * (1.0 - self.f_smooth01_150_0(S_6380.fz_.get(), 4, 6)));
        {  let t35 = S_6380.kt_.get(); let t36 = (t35 - dt_6379); S_6380.kt_.set(t36);  };
        if (S_6380.kt_.get() < 0.0) {
            S_6380.kt_.set((Arr::<f64>::of(vec![30.0, 28.0, 26.0, 24.0, 30.0, 28.0, 26.0, 26.0, 28.0, 17.0, 30.0, 20.0])).get(now_6390));;
        }
        KL_6420 = (Arr::<f64>::of(vec![30.0, 28.0, 26.0, 24.0, 30.0, 28.0, 26.0, 26.0, 28.0, 17.0, 30.0, 20.0])).get(now_6390);
        ku_6421 = (KL_6420 - S_6380.kt_.get());
        kp_6422 = (self.f_smooth01_150_2(ku_6421, 0, 1.2) * (1.0 - self.f_smooth01_150_0(ku_6421, 5, 7)));
        {  let t37 = S_6380.key_.get(); let t38 = (t37 + (dt_6379 * ((0.25 * L_6399.d[2].get()) + (1.7 * kp_6422)))); S_6380.key_.set(t38);  };
        pulse_6423 = ((self.f_smooth01_150_0(ku_6421, 1, 3) * (1.0 - self.f_smooth01_150_0(ku_6421, 7, 13))) * (Arr::<f64>::of(vec![0.75, 0.7, 0.6, 0.45, 0.5, 0.5, 0.4, 0.5, 0.5, 1.0, 0.3, 1.0])).get(now_6390));
        ai_6424 = m::max(m::max(L_6399.d[2].get(), pulse_6423), (thu_6419 * 0.75));
        {  let t39 = S_6380.sw_.get(); let t40 = (t39 + ((m::max(m::max((L_6399.d[2].get() * 0.7), pulse_6423), (thu_6419 * 0.6)) - S_6380.sw_.get()) * (1.0 - m::exp(((-dt_6379) * 0.8))))); S_6380.sw_.set(t40);  };
        {  let t41 = S_6380.cov_.get(); let t42 = (t41 + (((1.04 - ((0.72 - (0.6 * w_6400.get(9))) * ai_6424)) - S_6380.cov_.get()) * (1.0 - m::exp(((-dt_6379) * 0.22))))); S_6380.cov_.set(t42);  };
        lpT_6425 = (if (ph_6391 != 0) { 1.0 } else { m::max(self.g_LV_5954.d[14].r().get(now_6390), (if (csh_6415 > 0.5) { 0.85 } else { 0.0 })) });
        if ((ph_6391 != 0) || (S_6380.ch_.get() > 2.0)) {
            {  let t43 = S_6380.lp_.get(); let t44 = (t43 + self.f_clamp_2((lpT_6425 - S_6380.lp_.get()), ((-dt_6379) / 4.0), (dt_6379 / 3.0))); S_6380.lp_.set(t44);  };
        }
        lamp_6426 = S_6380.lp_.get();
        dkl_6427 = (((0.42 * T0_6396) + (0.8 * T1_6397)) + T2_6398);
        y_6384 = 0;;
        'l6: while (y_6384 < 41) {
            a_4_9078 = ((((i64f(m::floor(((y_6384 as f64) / 2.0))) * 2) + 1) as f64) / 41.0);;
            self.f_span_616_0(0.0, 128.0, y_6384, &(if (a_4_9078 < 0.5) { self.f_mix_615(&pal_6403.get(0), &pal_6403.get(1), (a_4_9078 * 2.0)) } else { self.f_mix_615(&pal_6403.get(1), &pal_6403.get(2), ((a_4_9078 * 2.0) - 1.0)) }), 1);
            y_6384 = y_6384 + 1;
        }
        a_5_9079 = (nF_6395 * self.f_clamp_2((((w_6400.get(0) + (w_6400.get(1) * 0.6)) + w_6400.get(2)) + (w_6400.get(7) * 0.4)), 0.0, 1.0));;
        if (a_5_9079 > 0.02) {
            i_5_9043 = 0;;
            'l7: while (i_5_9043 < 26) {
                self.f_px_617_0((self.f_hsh_622_0(((i_5_9043 as f64) * 7.3)) * 126.0), (self.f_hsh_622_0((((i_5_9043 as f64) * 3.1) + 1.0)) * 28.0), [224.0, 232.0, 255.0], (a_5_9079 * ((0.45 + (0.4 * self.f_hsh_622_1(i_5_9043))) + (0.12 * m::sin(((t_6378 * 0.8) + ((i_5_9043 * 2) as f64)))))));
                i_5_9043 = i_5_9043 + 1;
            }
        }
        self.f_deck_911(L_6399.d[3].get(), t_6378, &self.f_mix_615(&pal_6403.get(1), &pal_6403.get(3), 0.55), &self.f_mix_615(&pal_6403.get(1), &pal_6403.get(4), 0.7), 0.5, 1.2);
        if (L_6399.d[4].get() > 0.02) {
            self.f_deck_911((L_6399.d[4].get() * 0.9), t_6378, &self.f_mix_615(&pal_6403.get(2), &pal_6403.get(3), 0.6), &pal_6403.get(3), 0.62, 5.0);
        }
        suy_6428 = (self.f_lerp_3_0((-14), 36.5, nd_6394) + (12.0 * nF_6395));
        mny_6429 = (25.0 + (26.0 * (1.0 - nF_6395)));
        if ((nd_6394 > 0.02) && (nF_6395 < 0.98)) {
            self.f_pool_642_0(33, 36, 26, &pal_6403.get(8), ((0.4 * ks_6412) * T1_6397));
            if (orb_6413 > 0.02) {
                self.f_ell_638(33.0, suy_6428, 4.6, 4.6, &Arr::of(vec![255.0, 244.0, 192.0]), orb_6413);
            }
        }
        if ((nF_6395 > 0.02) && (orb_6413 > 0.02)) {
            self.f_pool_642_1(34, mny_6429, 15, &Arr::of(vec![112.0, 152.0, 240.0]), ((0.4 * orb_6413) * nF_6395));
            self.f_ell_638(34.0, mny_6429, 4.4, 4.4, &Arr::of(vec![255.0, 250.0, 232.0]), orb_6413);
            self.f_ell_638(32.8, (mny_6429 - 1.0), 1.3, 1.0, &Arr::of(vec![220.0, 220.0, 224.0]), orb_6413);
            self.f_ell_638(35.6, (mny_6429 + 1.4), 1.0, 0.8, &Arr::of(vec![220.0, 220.0, 224.0]), orb_6413);
        }
        e_3_9095 = self.f_evOf_161(&c_6375, Sym(143));;
        if e_3_9095.clone().some() {
            i_6_9044 = 0;;
            'l8: while (i_6_9044 < 12) {
                q_3_9054 = ((e_3_9095.p_.get() * 1.3) - ((i_6_9044 as f64) * 0.025));;
                if ((q_3_9054 > 0.0) && (q_3_9054 < 1.0)) {
                    self.f_px_617_0((8.0 + (q_3_9054 * 34.0)), (19.0 + (q_3_9054 * 9.0)), [255.0, 255.0, 255.0], ((1.0 - ((i_6_9044 as f64) / 12.0)) * self.f_env_151(q_3_9054, 0.1, 0.8)));
                }
                i_6_9044 = i_6_9044 + 1;
            }
        }
        if (rbA_6414 > 0.01) {
            (Arr::<Arr<f64>>::of(vec![Arr::of(vec![255.0, 112.0, 128.0]), Arr::of(vec![255.0, 184.0, 88.0]), Arr::of(vec![255.0, 240.0, 136.0]), Arr::of(vec![112.0, 220.0, 144.0]), Arr::of(vec![96.0, 180.0, 255.0]), Arr::of(vec![168.0, 136.0, 240.0])])).for_each(|b0_: Arr<f64>, b1_: i64| { let mut q_6454: Arr<f64> = b0_; let mut i_6455: i64 = b1_;         self.f_arc_29(56, 46, (40 - i_6455), (-3.141592653589793), 0, &q_6454, (rbA_6414 * 0.62), 1);
 });
        }
        ct_6430 = pal_6403.get(3);
        cd_6431 = pal_6403.get(4);
        if (L_6399.d[1].get() > 0.01) {
            CP_6432 = self.f_cpal_927(0, &cd_6431, &ct_6430);;
            a_6_9080 = (1.0 - self.f_smooth01_150_0(L_6399.d[1].get(), 0, 1));;
            i_7_9045 = 0;;
            'l9: while (i_7_9045 < 3) {
                q_4_9055 = (((((t_6378 * 1.1) + 55.0) + ((i_7_9045 * 64) as f64)) % 192.0) - 58.0);;
                self.f_drawCloud_908(&(if (i_7_9045 == 1) { self.g_CUM3_5995.clone() } else { self.g_CUM_5996.clone() }), (q_4_9055 - (a_6_9080 * (q_4_9055 + 56.0))), (vg(&([13.0, 17.0, 19.0]), i_7_9045) - (a_6_9080 * 4.0)), nd_6394, &CP_6432, 41);
                q_5_9056 = (((((t_6378 * 1.1) + 99.0) + ((i_7_9045 * 64) as f64)) % 192.0) - 58.0);;
                self.f_drawCloud_908(&self.g_CUM2_5997, (q_5_9056 - (a_6_9080 * (q_5_9056 + 56.0))), (vg(&([21.0, 12.0, 16.0]), i_7_9045) - (a_6_9080 * 4.0)), nd_6394, &CP_6432, 41);
                i_7_9045 = i_7_9045 + 1;
            }
        }
        if tr(sf_6418.on_.get()) {
            self.f_draw_610(&sf_6418, &self.g_fb_5, 128.0, 64.0, [T0_6396, T1_6397, T2_6398], &Arr::<Arr<f64>>::of(vec![pal_6403.get(0), pal_6403.get(1), pal_6403.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (L_6399.d[5].get() > 0.01) {
            self.f_deck2_912(L_6399.d[5].get(), t_6378, &self.f_mix_615(&pal_6403.get(0), &cd_6431, 0.5), &cd_6431, &self.f_mix_615(&cd_6431, &ct_6430, 0.3));
            if (fl_3_9101 > 0.02) {
                self.f_pool_642_0(16, 20, 24, &Arr::of(vec![192.0, 200.0, 240.0]), (0.4 * fl_3_9101));
            }
        }
        q_6_9057 = self.f_mix_615(&pal_6403.get(2), &pal_6403.get(1), 0.35);;
        self.f_lay_909(&self.g_OUT_5972, &amb_6410, &key_6411, (ks_6412 * T0_6396), (ks_6412 * (T1_6397 + T2_6398)), 0.0, 0.0, ((L_6399.d[6].get() * 1.05) + 0.08), &q_6_9057, (1.0 + (L_6399.d[7].get() * 0.4)));
        self.f_lake_915(&self.f_mix_615(&pal_6403.get(2), &key_6411, 0.4), t_6378, &pal_6403.get(5), &pal_6403.get(6), (0.4 + ((0.5 * ks_6412) * (1.0 - L_6399.d[7].get()))), 0, L_6399.d[8].get(), L_6399.d[9].get());
        a_7_9081 = ((orb_6413 * ks_6412) * (T1_6397 + T2_6398));;
        if (a_7_9081 > 0.03) {
            y_2_9102 = 41;;
            'l10: while (y_2_9102 < 52) {
                q_7_9058 = (1.6 + (((y_2_9102 - 41) as f64) * 0.42));;
                i_8_9046 = 0;;
                'l11: while (i_8_9046 < 3) {
                    x_6383 = (33.0 + (((self.f_nz_877_2(((y_2_9102 * 41) + (i_8_9046 * 77)), ((t_6378 * 5.0) + ((y_2_9102 * 3) as f64))) - 0.5) * q_7_9058) * 4.0));;
                    self.f_hl_619_0(i64f(m::round((x_6383 - (q_7_9058 * 0.6)))), y_2_9102, m::max(2.0, q_7_9058), &self.f_mix_615(&key_6411, &Arr::of(vec![255.0, 248.0, 224.0]), 0.5), (0.55 * a_7_9081));
                    i_8_9046 = i_8_9046 + 1;
                }
                y_2_9102 = y_2_9102 + 1;
            }
        }
        if (L_6399.d[8].get() > 0.35) {
            self.f_waves9_934(t_6378, ((L_6399.d[8].get() - 0.35) / 0.65), &self.f_mix_615(&pal_6403.get(3), &Arr::of(vec![255.0, 255.0, 255.0]), 0.35), &self.f_mix_615(&pal_6403.get(6), &pal_6403.get(0), 0.4));
        }
        if (L_6399.d[10].get() > 0.2) {
            i_9_9047 = 0;;
            'l12: while (i_9_9047 < 14) {
                a_8_9082 = (((t_6378 * 0.9) + self.f_hsh_622_0(((i_9_9047 as f64) * 3.3))) % 1.0);;
                q_8_9059 = i64f(m::floor(((t_6378 * 0.9) + self.f_hsh_622_0(((i_9_9047 as f64) * 3.3)))));;
                x_3_9108 = (self.f_hsh_622_1(((i_9_9047 * 7) + (q_8_9059 * 3))) * 46.0);;
                y_3_9103 = (43.0 + (self.f_hsh_622_1(((i_9_9047 * 5) + q_8_9059)) * 8.0));;
                self.f_hl_619_2(((x_3_9108 - 1.0) - (a_8_9082 * 1.5)), y_3_9103, (2.0 + (a_8_9082 * 3.0)), &pal_6403.get(3), ((0.5 * (1.0 - a_8_9082)) * L_6399.d[10].get()));
                i_9_9047 = i_9_9047 + 1;
            }
        }
        a_9_9083 = self.f_clamp_2(((S_6380.ev_.get() - 0.4) * 2.0), 0.0, 1.0);;
        a_10_9084 = (m::max(a_9_9083, (((w_6400.get(5) + w_6400.get(6)) + w_6400.get(11)) * 0.6)) * (1.0 - (L_6399.d[7].get() * 0.55)));;
        if (a_10_9084 > 0.02) {
            i_10_9048 = 0;;
            'l13: while (i_10_9048 < self.g_VIL_5975.len()) {
                q_9_9060 = self.g_VIL_5975.get(i_10_9048);;
                e_4_9096 = self.f_clamp_2(((a_10_9084 * 1.8) - q_9_9060[2]), 0.0, 1.0);;
                if (e_4_9096 > 0.0) {
                    self.f_px_617_0(q_9_9060[0], q_9_9060[1], [255.0, 208.0, 112.0], e_4_9096);
                    self.f_px_617_0(q_9_9060[0], ((q_9_9060[1] + 2.0) + ((if (m::sin((t_6378 + (i_10_9048 as f64))) > 0.3) { 1 } else { 0 }) as f64)), [255.0, 192.0, 96.0], (e_4_9096 * 0.4));
                }
                i_10_9048 = i_10_9048 + 1;
            }
        }
        if ((T1_6397 + T2_6398) > 0.1) {
            x_4_9109 = (((t_6378 * 2.6) % 150.0) - 10.0);;
            i_11_9049 = 0;;
            'l14: while (i_11_9049 < 4) {
                self.f_px_617_3((x_4_9109 - ((i_11_9049 * 2) as f64)), 40, [255.0, 224.0, 152.0], ((0.9 * (T1_6397 + T2_6398)) * (1.0 - L_6399.d[7].get())));
                i_11_9049 = i_11_9049 + 1;
            }
        }
        y_4_9104 = (48 - i64f(m::round((0.4 * L_6399.d[9].get()))));;
        q_10_9061 = self.f_lit_924(&Arr::of(vec![200.0, 152.0, 128.0]), 0.8, (0.2 * ks_6412), &pal_6403);;
        self.f_hl_619_3(4, y_4_9104, 15, &q_10_9061, f64::NAN);
        self.f_hl_619_3(4, (y_4_9104 + 1), 15, &self.f_mix_615(&q_10_9061, &pal_6403.get(6), 0.6), f64::NAN);
        self.f_vl_620(7, y_4_9104, 4, &self.f_mix_615(&q_10_9061, &pal_6403.get(6), 0.5), f64::NAN);
        self.f_vl_620(17, (y_4_9104 - 2), 3, &q_10_9061, f64::NAN);
        self.f_vl_620(15, (y_4_9104 + 1), 3, &self.f_mix_615(&q_10_9061, &pal_6403.get(6), 0.5), f64::NAN);
        if (L_6399.d[6].get() > 0.4) {
            self.f_hl_619_3(4, (y_4_9104 - 1), 13, &self.f_lit_924(&Arr::of(vec![255.0, 255.0, 255.0]), 0.95, 0.2, &pal_6403), ((L_6399.d[6].get() - 0.4) * 1.6));
        }
        if (L_6399.d[9].get() > 0.5) {
            self.f_hl_619_3(3, y_4_9104, 16, &pal_6403.get(6), ((L_6399.d[9].get() - 0.5) * 1.4));
        }
        a_11_9085 = (m::sin((S_6380.g_.get() * 1.3)) * (0.4 + (L_6399.d[8].get() * 1.3)));;
        x_5_9110 = (21 + i64f(m::round((m::sin((S_6380.g_.get() * 0.4)) * 0.8))));;
        y_5_9105 = (47 - i64f(m::round(((L_6399.d[9].get() * 1.2) + (if (L_6399.d[8].get() > 0.5) { (a_11_9085 * 0.6) } else { 0.0 })))));;
        q_11_9062 = self.f_lit_924(&Arr::of(vec![232.0, 88.0, 72.0]), 0.85, (0.35 * ks_6412), &pal_6403);;
        self.f_hl_619_3(x_5_9110, y_5_9105, 9, &self.f_lit_924(&Arr::of(vec![255.0, 240.0, 220.0]), 0.9, (0.3 * ks_6412), &pal_6403), f64::NAN);
        self.f_hl_619_3(x_5_9110, (y_5_9105 + 1), 9, &q_11_9062, f64::NAN);
        self.f_hl_619_3((x_5_9110 + 1), (y_5_9105 + 2), 7, &self.f_mix_615(&q_11_9062, &Arr::of(vec![64.0, 28.0, 64.0]), 0.3), f64::NAN);
        self.f_hl_619_3((x_5_9110 + 1), (y_5_9105 + 3), 7, &pal_6403.get(6), 0.6);
        if (L_6399.d[6].get() > 0.5) {
            self.f_hl_619_3(x_5_9110, (y_5_9105 - 1), 9, &self.f_lit_924(&Arr::of(vec![255.0, 255.0, 255.0]), 0.95, 0.2, &pal_6403), ((L_6399.d[6].get() - 0.5) * 2.0));
        }
        self.f_fir9_935((((L_6399.d[0].get() * self.f_gst_925(1.5, &S_6380)) * 4.0) + (0.5 * m::sin((t_6378 * 0.6)))), &self.f_lit_924(&Arr::of(vec![44.0, 132.0, 120.0]), 0.78, 0.0, &pal_6403), &self.f_lit_924(&Arr::of(vec![60.0, 156.0, 132.0]), 0.85, (0.2 * ks_6412), &pal_6403), L_6399.d[6].get(), &self.f_lit_924(&Arr::of(vec![252.0, 252.0, 255.0]), 0.92, (0.2 * ks_6412), &pal_6403), (if ((T1_6397 + T2_6398) > 0.5) { 1 } else { 0 }), &self.f_lit_924(&Arr::of(vec![88.0, 168.0, 132.0]), 0.8, (0.7 * ks_6412), &pal_6403));
        if (L_6399.d[7].get() > 0.01) {
            self.f_fogBand_913(L_6399.d[7].get(), t_6378, &self.f_mix_615(&pal_6403.get(2), &pal_6403.get(1), 0.2));
            if (w_6400.get(4) > 0.02) {
                q_12_9063 = ((26.0 + (16.0 * m::sin(((t_6378 * 0.15) - 0.4)))) - (62.0 * (1.0 - self.f_smooth01_150_1(w_6400.get(4), 0.1, 0.93))));;
                a_12_9086 = 0.9;;
                fc_6434 = self.f_mix_615(&pal_6403.get(5), &Arr::of(vec![48.0, 64.0, 108.0]), 0.42);
                self.f_rect_618_5((q_12_9063 - 9.0), 43, 17, 2, &fc_6434, (0.62 * a_12_9086));
                self.f_rect_618_5((q_12_9063 - 8.0), 45, 15, 1, &fc_6434, (0.5 * a_12_9086));
                self.f_rect_618_5((q_12_9063 - 6.0), 41, 11, 2, &fc_6434, (0.5 * a_12_9086));
                self.f_rect_618_5((q_12_9063 - 1.0), 38, 3, 3, &fc_6434, (0.5 * a_12_9086));
                i_12_9050 = 0;;
                'l15: while (i_12_9050 < 4) {
                    self.f_rect_618_6(((q_12_9063 - 5.0) + ((i_12_9050 * 3) as f64)), 41, 1, 1, [255.0, 224.0, 160.0], a_12_9086);
                    i_12_9050 = i_12_9050 + 1;
                }
                self.f_pool_642_2(q_12_9063, 42, 11, &Arr::of(vec![255.0, 184.0, 96.0]), (0.2 * a_12_9086));
            }
        }
        if ((L_6399.d[10].get() > 0.01) || (L_6399.d[11].get() > 0.01)) {
            self.f_rainOut_936(t_6378, ((L_6399.d[10].get() * 0.7) + (L_6399.d[11].get() * 0.5)), L_6399.d[0].get(), &pal_6403.get(3), w_6400.get(6));
        }
        if (L_6399.d[12].get() > 0.01) {
            self.f_flakes_937(t_6378, L_6399.d[12].get(), L_6399.d[0].get(), &self.f_lit_924(&Arr::of(vec![255.0, 255.0, 255.0]), 0.98, 0.25, &pal_6403));
        }
        if (L_6399.d[11].get() > 0.01) {
            self.f_flakes_937((t_6378 * 2.4), (L_6399.d[11].get() * 0.5), 0.3, &pal_6403.get(3));
        }
        if (L_6399.d[13].get() > 0.01) {
            self.f_hailOut_938(t_6378, L_6399.d[13].get());
        }
        if (L_6399.d[14].get() > 0.01) {
            self.f_leaves_939(t_6378, L_6399.d[14].get(), S_6380.g_.get(), &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) });
        }
        if (L_6399.d[15].get() > 0.01) {
            self.f_sheets_914(L_6399.d[15].get(), t_6378, &pal_6403.get(3));
        }
        self.f_paneWater_940(&S_6380, t_6378, dt_6379, &L_6399, &pal_6403, now_6390, ks_6412);
        fr1_6435 = self.f_lit_924(&Arr::of(vec![255.0, 250.0, 244.0]), 0.86, ((0.22 * ks_6412) * T0_6396), &pal_6403);
        fr2_6436 = self.f_lit_924(&Arr::of(vec![232.0, 228.0, 240.0]), 0.68, 0.04, &pal_6403);
        frE_6437 = self.f_lit_924(&Arr::of(vec![255.0, 244.0, 232.0]), 0.8, (((0.7 * ks_6412) * (T1_6397 + T2_6398)) + (0.2 * T0_6396)), &pal_6403);
        if (fl_3_9101 > 0.02) {
            frE_6437 = self.f_mix_615(&frE_6437, &Arr::of(vec![255.0, 255.0, 255.0]), (fl_3_9101 * 0.6));;
        }
        x_6_9111 = (45 - i64f(m::round(((4.0 * L_6399.d[17].get()) + (if (L_6399.d[0].get() > 0.4) { (1.4 * self.f_gst_925(0.5, &S_6380)) } else { 0.0 })))));;
        self.f_rect_618_3(44, 0, 5, 52, &fr2_6436, f64::NAN);
        self.f_rect_618_3(45, 0, 3, 52, &fr1_6435, f64::NAN);
        self.f_vl_620(44, 0, 52, &frE_6437, f64::NAN);
        self.f_rect_618_3((x_6_9111 - 2), 0, 3, 52, &fr1_6435, f64::NAN);
        self.f_vl_620((x_6_9111 - 2), 0, 52, &frE_6437, f64::NAN);
        self.f_vl_620(x_6_9111, 0, 52, &fr2_6436, f64::NAN);
        self.f_px_617_5((x_6_9111 - 1), 34, [232.0, 184.0, 80.0], f64::NAN);
        self.f_vl_620((x_6_9111 - 1), 35, 3, &self.f_lit_924(&Arr::of(vec![240.0, 192.0, 96.0]), 0.9, 0.3, &pal_6403), f64::NAN);
        self.f_rect_618_3(125, 0, 3, 52, &fr1_6435, f64::NAN);
        self.f_vl_620(125, 0, 52, &fr2_6436, f64::NAN);
        if ((L_6399.d[6].get() > 0.3) || (L_6399.d[11].get() > 0.2)) {
            self.f_ledge_942(L_6399.d[6].get(), L_6399.d[11].get(), &self.f_lit_924(&Arr::of(vec![252.0, 252.0, 255.0]), 0.96, (0.24 * ks_6412), &pal_6403), &self.f_lit_924(&Arr::of(vec![208.0, 220.0, 248.0]), 0.8, 0.05, &pal_6403), t_6378);
        }
        self.f_rect_618_3(0, 51, 128, 2, &fr1_6435, f64::NAN);
        self.f_hl_619_3(0, 52, 128, &fr2_6436, f64::NAN);
        self.f_hl_619_3(0, 51, 128, &self.f_mix_615(&fr1_6435, &frE_6437, 0.5), f64::NAN);
        si_6438 = pal_6403.get(9);
        if (csh_6415 > 0.01) {
            si_6438 = self.f_scl9_929(&si_6438, (1.0 - (0.14 * csh_6415)));;
        }
        self.f_rect_618_3(0, 53, 128, 10, &si_6438, f64::NAN);
        self.f_hl_619_3(0, 53, 128, &self.f_mix_615(&si_6438, &Arr::of(vec![64.0, 40.0, 72.0]), 0.22), f64::NAN);
        self.f_hl_619_3(0, 57, 62, &self.f_mix_615(&si_6438, &Arr::of(vec![255.0, 255.0, 255.0]), 0.06), f64::NAN);
        self.f_hl_619_3(30, 60, 128, &self.f_mix_615(&si_6438, &Arr::of(vec![64.0, 32.0, 64.0]), 0.05), f64::NAN);
        self.f_hl_619_3(0, 63, 128, &self.f_mix_615(&si_6438, &Arr::of(vec![64.0, 28.0, 64.0]), 0.32), f64::NAN);
        a_13_9087 = ((((ks_6412 * T0_6396) * S_6380.sd_.get()) * (1.0 - (0.0 * csh_6415))) * self.f_clamp_2(((((w_6400.get(0) + w_6400.get(1)) + w_6400.get(2)) + (w_6400.get(7) * 0.8)) + (w_6400.get(10) * 0.3)), 0.0, 1.0));;
        self.f_shade_918(76, 61.0, 44, 3.6, (0.22 + (0.1 * nd_6394)));
        if (a_13_9087 > 0.01) {
            self.f_shade_918(30, 59.0, 28, 4.6, (0.22 * a_13_9087));
        }
        if ((ks_6412 * T1_6397) > 0.05) {
            a_14_9088 = (ks_6412 * T1_6397);;
            self.f_shade_918(112, 58.5, 26, 4.6, (0.34 * a_14_9088));
            self.f_spill_917(24, 56, 34, 4, &key_6411, ((0.24 * a_14_9088) * (0.3 + (0.7 * orb_6413))), 53);
        }
        if ((ks_6412 * T2_6398) > 0.05) {
            self.f_spill_917(22, 56, 30, 4, &Arr::of(vec![80.0, 112.0, 192.0]), (((0.3 * ks_6412) * T2_6398) * (0.3 + (0.7 * orb_6413))), 53);
        }
        self.f_caustic_943(t_6378, (((ks_6412 * T0_6396) * S_6380.sd_.get()) * self.f_clamp_2((((w_6400.get(0) + w_6400.get(1)) + (w_6400.get(2) * 0.9)) + (w_6400.get(7) * 0.8)), 0.0, 1.0)), 1);
        if ((lamp_6426 * dkl_6427) > 0.05) {
            a_15_9089 = (lamp_6426 * dkl_6427);;
            self.f_spill_917(82, 58, 60, 7, &Arr::of(vec![255.0, 156.0, 72.0]), (0.32 * a_15_9089), 53);
        }
        self.f_sillThings_957(&S_6380, t_6378, &L_6399, &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, &pal_6403, now_6390, &{ let S_6380 = S_6380.clone(); let r_: std::rc::Rc<dyn Fn(&W, f64) -> f64> = std::rc::Rc::new(move |w_: &W, a0_: f64| -> f64 { w_.f_gst_925(a0_, &S_6380) }); FnV::of(r_) }, ks_6412, orb_6413, (T1_6397 + T2_6398));
        self.g_SNAP_5999.put(&self.g_fb_5, f64::NAN);
        if ((L_6399.d[9].get() + L_6399.d[18].get()) > 0.0) {
        }
        q_13_9064 = self.f_mix_615(&pal_6403.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), (0.3 * T0_6396));;
        self.f_lens_910(q_13_9064.get(0), q_13_9064.get(1), q_13_9064.get(2), 0.16);
        if ((lamp_6426 * dkl_6427) > 0.02) {
            self.f_upGlow_932(((lamp_6426 * dkl_6427) * ((0.16 + (0.22 * T2_6398)) + (0.12 * T1_6397))));
        }
        self.f_snowStep_949(&S_6380, dt_6379, ai_6424);
        a_16_9090 = m::max(0.25, (1.0 - (0.4 * T2_6398)));;
        fkc_6439 = self.f_lit_924(&Arr::of(vec![255.0, 255.0, 255.0]), 1.0, 0.3, &pal_6403);
        fkc_2_9115 = self.f_mix_615(&fkc_6439, &self.f_T3_923(&Arr::of(vec![255.0, 255.0, 255.0]), &Arr::of(vec![255.0, 232.0, 208.0]), &Arr::of(vec![255.0, 240.0, 220.0]), T0_6396, T1_6397, T2_6398), 0.55);;
        self.f_snowDraw_950(&S_6380, 0, &fkc_2_9115, 0.75);
        if (L_6399.d[19].get() > 0.01) {
            {  let t45 = S_6380.bz_.get(); let t46 = (t45 + (dt_6379 * 1.5)); S_6380.bz_.set(t46);  };
            self.f_blizzard_952(S_6380.bz_.get(), L_6399.d[19].get(), 0, &fkc_2_9115);
        }
        if (rbA_6414 > 0.0) {
        }
        self.f_cable9_944(&S_6380, dt_6379, t_6378, &L_6399, &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, ks_6412, T0_6396, T1_6397, T2_6398, 0, lamp_6426, now_6390);
        ta_6440 = self.f_mix_615(&amb_6410, &Arr::of(vec![255.0, 255.0, 255.0]), (0.18 * T0_6396));
        self.f_lay_909(&self.g_TN_5977, &ta_6440, &key_6411, ((ks_6412 * 0.9) * T0_6396), ((ks_6412 * 1.05) * (T1_6397 + T2_6398)), ((lamp_6426 * dkl_6427) * 0.66), ((lamp_6426 * dkl_6427) * 0.42), S_6380.cov_.get(), &pal_6403.get(2), 0.0);
        if (fl_3_9101 > 0.02) {
            self.f_globeFlash_933(fl_3_9101);
        }
        self.f_cable9_944(&S_6380, dt_6379, t_6378, &L_6399, &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, ks_6412, T0_6396, T1_6397, T2_6398, 1, lamp_6426, now_6390);
        i_13_9051 = 0;;
        'l16: while (i_13_9051 < self.g_EM_5978.len()) {
            q_14_9065 = self.g_EM_5978.get(i_13_9051);;
            e_5_9097 = self.f_clamp_2(((lamp_6426 * 1.7) - q_14_9065[1]), 0.0, 1.0);;
            if (e_5_9097 > 0.0) {
                self.f_emit_930(q_14_9065[0], 255, 214, 110, (e_5_9097 * q_14_9065[2]));
            }
            i_13_9051 = i_13_9051 + 1;
        }
        i_14_9052 = 0;;
        'l17: while (i_14_9052 < self.g_LAMP_5980.len()) {
            q_15_9066 = self.g_LAMP_5980.get(i_14_9052);;
            e_6_9098 = self.f_clamp_2(((lamp_6426 * 1.6) - (0.2 * (i_14_9052 as f64))), 0.0, 1.0);;
            x_7_9112 = i64f(m::floor(q_15_9066[0]));;
            self.f_rect_618_3((x_7_9112 - 1), 37, 3, 2, &self.f_mix_615(&self.f_lit_924(&Arr::of(vec![224.0, 228.0, 244.0]), 0.9, 0.2, &pal_6403), &Arr::of(vec![255.0, 240.0, 176.0]), e_6_9098), f64::NAN);
            self.f_hl_619_3((x_7_9112 - 1), 36, 3, &self.f_lit_924(&(if (S_6380.cov_.get() > 0.5) { Arr::of(vec![255.0, 255.0, 255.0]) } else { Arr::of(vec![80.0, 88.0, 144.0]) }), 0.9, 0.2, &pal_6403), f64::NAN);
            if (e_6_9098 > 0.02) {
                self.f_pool_642_3(((x_7_9112 as f64) + 0.5), 38.5, (5.0 + (2.0 * T2_6398)), &Arr::of(vec![255.0, 160.0, 64.0]), ((0.24 * e_6_9098) * dkl_6427));
            }
            i_14_9052 = i_14_9052 + 1;
        }
        e_7_9099 = self.f_clamp_2((lamp_6426 * 1.5), 0.0, 1.0);;
        q_16_9067 = self.f_mix_615(&self.f_lit_924(&Arr::of(vec![255.0, 252.0, 240.0]), 1.0, 0.3, &pal_6403), &Arr::of(vec![255.0, 232.0, 156.0]), e_7_9099);;
        self.f_ell_638(82.5, 28.5, 2.6, 2.6, &self.f_lit_924(&Arr::of(vec![192.0, 136.0, 80.0]), 0.9, 0.3, &pal_6403), f64::NAN);
        self.f_ell_638(82.5, 28.5, 2.1, 2.1, &q_16_9067, f64::NAN);
        a_17_9091 = (t_6378 * 0.01);;
        self.f_line_623(82.0, 28.0, (82.0 + (1.6 * m::sin(((a_17_9091 * 12.0) % 6.283185307179586)))), (28.0 - (1.6 * m::cos(((a_17_9091 * 12.0) % 6.283185307179586)))), &Arr::of(vec![72.0, 56.0, 108.0]), 0.9);
        self.f_px_617_5((82 + i64f(m::round(m::sin(a_17_9091)))), (28 - i64f(m::round(m::cos(a_17_9091)))), [72.0, 56.0, 108.0], f64::NAN);
        if (e_7_9099 > 0.1) {
            self.f_pool_642_4(82.5, 28.5, 7, &Arr::of(vec![255.0, 184.0, 80.0]), ((0.3 * e_7_9099) * dkl_6427));
        }
        {  let t47 = S_6380.bt_.get(); let t48 = (t47 - dt_6379); S_6380.bt_.set(t48);  };
        if (S_6380.bt_.get() < 0.0) {
            S_6380.bt_.set(24.0);;
        }
        if (S_6380.bt_.get() < 6.0) {
            {  let t49 = S_6380.bell_.get(); let t50 = (t49 + (((1.0 - S_6380.bell_.get()) * dt_6379) * 1.4)); S_6380.bell_.set(t50);  };
        } else {
            {  let t51 = S_6380.bell_.get(); let t52 = (t51 + (((if (now_6390 == 11) { 0.7 } else { (thu_6419 * 0.8) }) - S_6380.bell_.get()) * dt_6379)); S_6380.bell_.set(t52);  };
        }
        q_17_9068 = (m::sin((t_6378 * 4.4)) * S_6380.bell_.get());;
        x_8_9113 = (82 + i64f(m::round((q_17_9068 * 1.1))));;
        self.f_px_617_5(82, 22, [224.0, 168.0, 64.0], f64::NAN);
        self.f_px_617_1(x_8_9113, 23, &self.f_mix_615(&self.f_lit_924(&Arr::of(vec![255.0, 208.0, 80.0]), 1.0, 0.3, &pal_6403), &Arr::of(vec![255.0, 224.0, 128.0]), (e_7_9099 * 0.5)), f64::NAN);
        self.f_px_617_5((x_8_9113 + (if (q_17_9068 > 0.3) { 1 } else { (if (q_17_9068 < (-0.3)) { (-1) } else { 0 }) })), 24, [255.0, 232.0, 144.0], (0.6 * m::abs(q_17_9068)));
        self.f_train9_946(&S_6380, dt_6379, t_6378, now_6390, &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, ks_6412, T0_6396, T1_6397, T2_6398, lamp_6426);
        self.f_smoke9_947(t_6378, &L_6399, &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, &S_6380, ks_6412, T2_6398, lamp_6426);
        self.f_pond9_948((0.55 * (1.0 - (0.8 * L_6399.d[12].get()))));
        if (L_6399.d[19].get() > 0.01) {
            self.f_veil_953(S_6380.bz_.get(), L_6399.d[19].get(), &self.f_mix_615(&fkc_2_9115, &pal_6403.get(2), 0.3));
            self.f_blizzard_952(S_6380.bz_.get(), L_6399.d[19].get(), 1, &fkc_2_9115);
        }
        self.f_snowDraw_950(&S_6380, 1, &fkc_2_9115, 1.0);
        if (L_6399.d[10].get() > 0.05) {
            a_18_9092 = (L_6399.d[10].get() * 0.5);;
            self.f_rainShade_954(t_6378, (a_18_9092 * (1.0 - (0.35 * T2_6398))));
        }
        if (L_6399.d[20].get() > 0.01) {
            self.f_breath9_955(t_6378, L_6399.d[20].get());
        }
        q_18_9069 = self.f_mix_615(&self.f_mix_615(&pal_6403.get(2), &Arr::of(vec![255.0, 255.0, 255.0]), 0.5), &key_6411, (0.35 * nd_6394));;
        if (fl_3_9101 > 0.02) {
            q_18_9069 = self.f_mix_615(&q_18_9069, &Arr::of(vec![255.0, 255.0, 255.0]), (fl_3_9101 * 0.6));;
        }
        self.f_glassOn_916(L_6399.d[20].get(), &self.f_mix_615(&self.f_mix_615(&pal_6403.get(2), &pal_6403.get(3), 0.5), &self.f_T3_923(&Arr::of(vec![232.0, 244.0, 244.0]), &Arr::of(vec![255.0, 216.0, 176.0]), &Arr::of(vec![200.0, 204.0, 216.0]), T0_6396, T1_6397, T2_6398), 0.3), L_6399.d[16].get(), &self.f_lit_924(&Arr::of(vec![248.0, 252.0, 255.0]), 1.0, 0.2, &pal_6403), &q_18_9069, ((0.4 + (0.6 * ks_6412)) + (fl_3_9101 * 0.5)), self.f_lerp_3_1((-0.85), (-2.9), nd_6394), (((-2.42) + (0.16 * m::sin((t_6378 * 0.21)))) + (0.1 * csh_6415)), t_6378, &self.g_CLR_6013);
        if (((orb_6413 * ks_6412) * T1_6397) > 0.05) {
            a_19_9093 = ((orb_6413 * ks_6412) * T1_6397);;
            self.f_pool_642_0(50, 34, 9, &key_6411, (0.5 * a_19_9093));
        }
        self.f_lay_909(&self.g_BS_5992, &amb_6410, &key_6411, (ks_6412 * T0_6396), (ks_6412 * (T1_6397 + T2_6398)), 0.0, ((lamp_6426 * dkl_6427) * 0.35), 0.0, &pal_6403.get(2), 0.0);
        self.f_key9_956(S_6380.key_.get(), &{ let pal_6403 = pal_6403.clone(); let r_: std::rc::Rc<dyn Fn(&W, &Arr<f64>, f64, f64) -> Arr<f64>> = std::rc::Rc::new(move |w_: &W, a0_: &Arr<f64>, a1_: f64, a2_: f64| -> Arr<f64> { w_.f_lit_924(a0_, a1_, a2_, &pal_6403) }); FnV::of(r_) }, ks_6412);
        if ((w_6400.get(6) > 0.02) || (L_6399.d[18].get() > 0.02)) {
            self.f_puddle_958(t_6378, L_6399.d[18].get(), &self.f_mix_615(&pal_6403.get(2), &pal_6403.get(3), 0.4), &pal_6403, &S_6380);
        }
    }

    fn f___frame_961(&self, op_6771: f64, t_6772: f64, dt_6773: f64, tod_6774: Sym, wx_6775: Sym, wind_6776: f64, page_6777: Sym, haze_6778: f64, lights_6779: bool, k_6780: f64, tt_6781: f64, p_6782: f64) {
        let mut o_6783: R<S0> = <R<S0>>::u();
        let mut a_6784: R<S1> = <R<S1>>::u();
        let mut q_6785: R<S2> = <R<S2>>::u();
        let mut q_2_9277: R<S2> = <R<S2>>::u();
        let mut q_4_9279: R<S2> = <R<S2>>::u();
        let mut a_2_9280: R<S1> = <R<S1>>::u();
        let mut a_3_9281: R<S1> = <R<S1>>::u();
        let mut a_4_9282: R<S1> = <R<S1>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_960();
        }
        if (op_6771 == 9.0) {
            self.f_anon_611();
            self.g___c_311.st_.set(R::new(S5 { ev_: JC::new(R::new(S6 { act_: JC::new(<R<S1>>::u()) })), wk_: JC::new(<R<S7>>::u()), sglobe_: JC::new(<R<S8>>::u()) }));;
            return;
        }
        o_6783 = R::new(S0 { tod_: Cell::new(tod_6774), wx_: Cell::new(wx_6775), wind_: Cell::new(wind_6776), haze_: Cell::new(haze_6778), lights_: Cell::new(lights_6779), future_: Cell::new(wx_6775), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6777) });
        self.g___c_311.t_.set(t_6772);;
        self.g___c_311.dt_.set(dt_6773);;
        if (op_6771 == 1.0) {
            q_6785 = self.f_evCtx_154(&o_6783, &self.g___c_311);;
            a_6784 = R::new(S1 { d_: JC::new(self.g___evd_315.getf(k_6780)), t0_: Cell::new(t_6772), tt_: Cell::new(0.0), p_: Cell::new(0.0), dur_: Cell::new(tt_6781), skip_: Cell::new(false) });;
            self.g___c_311.st_.r().ev_.r().act_.set(a_6784.clone());;
            if (a_6784.d_.r().start_.get()).some() {
                self.call2((a_6784.d_.r().start_.get()), &a_6784.clone(), &q_6785.clone(), &self.g___c_311.clone());
            }
            self.g___skip_313.set(a_6784.skip_.get());;
            self.g___dur_314.set(a_6784.dur_.get());;
            if a_6784.skip_.get() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
            }
            return;
        }
        if (op_6771 == 2.0) {
            a_2_9280 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_2_9280.clone().some() {
                a_2_9280.tt_.set(tt_6781);;
                a_2_9280.p_.set(p_6782);;
                if (a_2_9280.d_.r().draw_.get()).some() {
                    q_2_9277 = self.f_evCtx_154(&o_6783, &self.g___c_311);;
                    self.f_setClip_18(0, 0, 95, 64);
                    self.call3((a_2_9280.d_.r().draw_.get()), &a_2_9280.clone(), &q_2_9277.clone(), &self.g___c_311.clone());
                    self.f_noClip_19();
                }
            }
            return;
        }
        if (op_6771 == 3.0) {
            a_3_9281 = self.g___c_311.st_.r().ev_.r().act_.get();;
            if a_3_9281.clone().some() {
                self.g___c_311.st_.r().ev_.r().act_.set(<R<S1>>::u());;
                if (a_3_9281.d_.r().end_.get()).some() {
                    q_4_9279 = self.f_evCtx_154(&o_6783, &self.g___c_311);;
                    self.call4((a_3_9281.d_.r().end_.get()), &a_3_9281.clone(), &q_4_9279.clone(), &self.g___c_311.clone());
                }
            }
            return;
        }
        a_4_9282 = self.g___c_311.st_.r().ev_.r().act_.get();;
        if a_4_9282.clone().some() {
            a_4_9282.tt_.set(tt_6781);;
            a_4_9282.p_.set(p_6782);;
        }
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_920(&self.g___c_311, &o_6783);
        self.f_noClip_19();
    }

    fn f_anon_900(&self) {
        let l_g_UPL_5989 = self.g_UPL_5989.sl();
        let mut y_6152: i64 = 0;
        let mut x_6153: i64 = 0;
        let mut d_6154: f64 = f64::NAN;
        y_6152 = 0;
        'l1: while (y_6152 < 51) {
            x_6153 = 40;
            'l2: while (x_6153 < 122) {
                d_6154 = m::sqrt((m::sq((((x_6153 - 82) as f64) / 1.15)) + m::sq(((y_6152 - 52) as f64))));
                { let t0 = ((y_6152 * 128) + x_6153); let t1 = m::pow(self.f_clamp_2((1.0 - (d_6154 / 48.0)), 0.0, 1.0), 1.35); l_g_UPL_5989.set(t0, t1); };
                x_6153 = x_6153 + 1;
            }
            y_6152 = y_6152 + 1;
        }
    }

    fn f_anon_899(&self) {
        self.f_anon_900();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            899 => { self.f_anon_899(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_902(&self) {
        let l_g_GP_5971 = self.g_GP_5971.sl();
        let l_g_RR_5968 = self.g_RR_5968.sl();
        let l_g_FRO_5990 = self.g_FRO_5990.sl();
        let l_g_BRE_5991 = self.g_BRE_5991.sl();
        let mut i_6155: i64 = 0;
        let mut x_6156: f64 = f64::NAN;
        let mut y_6157: i64 = 0;
        let mut a_6158: f64 = f64::NAN;
        let mut p_6159: i64 = 0;
        i_6155 = 0;;
        'l1: while (i_6155 < self.g_GP_5971.len()) {
            p_6159 = l_g_GP_5971.geti(i_6155);;
            x_6156 = ((p_6159 % 128) as f64);;
            y_6157 = (i32f(((p_6159 as f64) / 128.0)) | i32i(0));;
            a_6158 = ((1.0 - l_g_RR_5968.get(p_6159)) * 35.0);;
            if (a_6158 < 5.0) {
                { let t0 = p_6159; let t1 = ((a_6158 / 6.4) + (0.16 * (self.f_nz_877_1((x_6156 * 3.0), (y_6157 * 3)) - 0.5))); l_g_FRO_5990.set(t0, t1); };
            }
            { let t2 = p_6159; let t3 = self.f_clamp_2((((0.5 + (0.5 * self.f_smooth01_150_1(l_g_RR_5968.get(p_6159), 0.2, 0.9))) + (0.35 * (self.f_nz_877_1((x_6156 * 3.0), (y_6157 * 4)) - 0.5))) - (0.42 * m::exp(((-(m::sq(((x_6156 - 80.0) / 15.0)))) - m::sq((((y_6157 - 34) as f64) / 12.0)))))), 0.0, 1.0); l_g_BRE_5991.set(t2, t3); };
            i_6155 = i_6155 + 1;
        }
    }

    fn f_anon_901(&self) {
        self.f_anon_902();
    }

    fn call1(&self, f_: u16) {
        match f_ {
            901 => { self.f_anon_901(); },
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

    fn call4(&self, f_: u16, a0_: &R<S1>, a1_: &R<S2>, a2_: &R<S9>) {
        match f_ {

            _ => undef_fn(f_),
        }
    }
}
