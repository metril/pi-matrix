// Converted from the JS world "sandcastle" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("sandcastle.bin");
static BLOBS: [&[u8]; 17] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/8c86fbcc08.bin"), include_bytes!("blobs/b82ceec985.bin"), include_bytes!("blobs/76feb737f6.bin"), include_bytes!("blobs/7f86808cd4.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    sandc_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), sandc_: Ld::ld(r) } } }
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
    t_: Cell<f64>,
    sc_: Cell<f64>,
    hr_: Cell<f64>,
    ch_: Cell<f64>,
    hc_: Cell<f64>,
    w_: JC<Ta<f64>>,
    w0_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    h0_: JC<Ta<f64>>,
    L_: JC<R<S10>>,
    b_: JC<Ta<f64>>,
    tb_: JC<Ta<f64>>,
    dr_: Cell<f64>,
    rp_: Cell<f64>,
    fp_: Cell<f64>,
    wv_: Cell<f64>,
    cb_: JC<Ta<f64>>,
    cg_: JC<Ta<f64>>,
    lamp_: Cell<f64>,
    dry_: Cell<f64>,
    bow_: Cell<f64>,
    wet_: Cell<f64>,
    e_: Cell<f64>,
    eq_: Cell<f64>,
    te_: Cell<f64>,
    held_: Cell<f64>,
    pn_: JC<Ta<f64>>,
    tp_: JC<Ta<f64>>,
    pp_: Cell<f64>,
    wsh_: Cell<f64>,
    su_: Cell<f64>,
    sr_: Cell<f64>,
    gap_: Cell<f64>,
    top_: Cell<f64>,
    yf_: Cell<f64>,
    rw_: JC<Ta<f64>>,
    fa_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    lean_: Cell<f64>,
    qso_: Cell<f64>,
    qwe_: Cell<f64>,
    key_: Cell<Sym>,
    sl_: Cell<f64>,
    sun_: Cell<f64>,
    fresh_: Cell<f64>,
    sfr_: JC<R<S11>>,
    hi_: Cell<f64>,
    lv_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { t_: Ld::ld(r), sc_: Ld::ld(r), hr_: Ld::ld(r), ch_: Ld::ld(r), hc_: Ld::ld(r), w_: Ld::ld(r), w0_: Ld::ld(r), h_: Ld::ld(r), h0_: Ld::ld(r), L_: Ld::ld(r), b_: Ld::ld(r), tb_: Ld::ld(r), dr_: Ld::ld(r), rp_: Ld::ld(r), fp_: Ld::ld(r), wv_: Ld::ld(r), cb_: Ld::ld(r), cg_: Ld::ld(r), lamp_: Ld::ld(r), dry_: Ld::ld(r), bow_: Ld::ld(r), wet_: Ld::ld(r), e_: Ld::ld(r), eq_: Ld::ld(r), te_: Ld::ld(r), held_: Ld::ld(r), pn_: Ld::ld(r), tp_: Ld::ld(r), pp_: Ld::ld(r), wsh_: Ld::ld(r), su_: Ld::ld(r), sr_: Ld::ld(r), gap_: Ld::ld(r), top_: Ld::ld(r), yf_: Ld::ld(r), rw_: Ld::ld(r), fa_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), lean_: Ld::ld(r), qso_: Ld::ld(r), qwe_: Ld::ld(r), key_: Ld::ld(r), sl_: Ld::ld(r), sun_: Ld::ld(r), fresh_: Ld::ld(r), sfr_: Ld::ld(r), hi_: Ld::ld(r), lv_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S20>>,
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
    /// am wn ra bw so sn th oc ms fg cu wi wt ic pk gu mu td mi sl hl fk
    d: [Cell<f64>; 22],
    x: Extra<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S10: [Sym; 22] = [Sym(172), Sym(190), Sym(180), Sym(192), Sym(187), Sym(184), Sym(177), Sym(174), Sym(178), Sym(179), Sym(175), Sym(176), Sym(189), Sym(185), Sym(186), Sym(188), Sym(191), Sym(173), Sym(193), Sym(182), Sym(181), Sym(183)];
#[inline] fn K_S10_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 190 => Some(1), 180 => Some(2), 192 => Some(3), 187 => Some(4), 184 => Some(5), 177 => Some(6), 174 => Some(7), 178 => Some(8), 179 => Some(9), 175 => Some(10), 176 => Some(11), 189 => Some(12), 185 => Some(13), 186 => Some(14), 188 => Some(15), 191 => Some(16), 173 => Some(17), 193 => Some(18), 182 => Some(19), 181 => Some(20), 183 => Some(21), _ => None } }
impl S10 {
    fn dg(&self, k: Sym) -> f64 { match K_S10_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S10_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S11 {
    m_: JC<R<S18>>,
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
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
pub struct S12 {
    el_: Cell<f64>,
    bx_: Cell<f64>,
    by_: Cell<f64>,
    hh_: Cell<f64>,
    mm_: Cell<f64>,
    dt_: Cell<f64>,
}
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { el_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), hh_: Ld::ld(r), mm_: Ld::ld(r), dt_: Ld::ld(r) } } }
pub struct S13 {
    /// day dusk night
    d: [JC<R<S12>>; 3],
    x: Extra<R<S12>>,
}
impl Ld for S13 { fn ld(r: &mut Rd) -> Self { let _ = &r; S13 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S13: [Sym; 3] = [Sym(197), Sym(135), Sym(136)];
#[inline] fn K_S13_(k: Sym) -> Option<usize> { match k.0 { 197 => Some(0), 135 => Some(1), 136 => Some(2), _ => None } }
impl S13 {
    fn dg(&self, k: Sym) -> R<S12> { match K_S13_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: R<S12>) { match K_S13_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S14 {
    e_: Cell<f64>,
    c_: JC<Arr<[f64; 3]>>,
}
impl Ld for S14 { fn ld(r: &mut Rd) -> Self { let _ = &r; S14 { e_: Ld::ld(r), c_: Ld::ld(r) } } }
pub struct S15 {
    /// am td oc cu wi th ms fg ra hl sl fk sn ic pk so gu wt wn mu bw mi
    d: [JC<Arr<f64>>; 22],
    x: Extra<Arr<f64>>,
}
impl Ld for S15 { fn ld(r: &mut Rd) -> Self { let _ = &r; S15 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S15: [Sym; 22] = [Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193)];
#[inline] fn K_S15_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), _ => None } }
impl S15 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S15_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S15_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S16 {
    /// am td oc cu wi th ms fg ra hl sl fk sn ic pk so gu wt wn mu bw mi
    d: [Cell<[f64; 3]>; 22],
    x: Extra<[f64; 3]>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S16: [Sym; 22] = [Sym(172), Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189), Sym(190), Sym(191), Sym(192), Sym(193)];
#[inline] fn K_S16_(k: Sym) -> Option<usize> { match k.0 { 172 => Some(0), 173 => Some(1), 174 => Some(2), 175 => Some(3), 176 => Some(4), 177 => Some(5), 178 => Some(6), 179 => Some(7), 180 => Some(8), 181 => Some(9), 182 => Some(10), 183 => Some(11), 184 => Some(12), 185 => Some(13), 186 => Some(14), 187 => Some(15), 188 => Some(16), 189 => Some(17), 190 => Some(18), 191 => Some(19), 192 => Some(20), 193 => Some(21), _ => None } }
impl S16 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S16_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S16_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S17 {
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
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S18 {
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
    en_: JC<Arr<R<S19>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S19 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S20 {
}
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S13>,
    g_SKY_KEYS_85: Arr<R<S14>>,
    g_WFLOOR_300: Cell<i64>,
    g___lateOn_304: Cell<i64>,
    g___L0_305: u16,
    g___L1_306: u16,
    g___c_311: R<S7>,
    g_DATA_3701: Arr<R<S2>>,
    g_MAPS_3706: Arr<R<S1>>,
    g_NZ_3707: Ta<f32>,
    g_C64_3708: Sym,
    g_RAMP_3710: Arr<Arr<[f64; 3]>>,
    g_GAP_3711: Arr<f64>,
    g_BLT_3712: Arr<f64>,
    g_PUL_3713: Arr<Arr<[f64; 2]>>,
    g_PG_5948: Arr<Sym>,
    g_TB_5950: Arr<Arr<Arr<[f64; 3]>>>,
    g_LV_5952: R<S15>,
    g_LT_5953: R<S16>,
    g_LK_5954: Arr<Sym>,
    g_STAND_5955: Arr<[f64; 8]>,
    g_FALLAT_5956: [f64; 8],
    g_NZ_5958: Ta<f32>,
    g_CD_5960: Ta<f32>,
    g_CL9_5961: Ta<f32>,
    g_GR_5963: Ta<f32>,
    g_PIT_5964: Ta<f32>,
    g_GUL_5965: Ta<f32>,
    g_UPN_5966: Ta<f32>,
    g_GE_5967: Ta<f32>,
    g_MT_5969: Ta<u8>,
    g_FR_5970: Ta<u8>,
    g_FRO_5971: Cell<i64>,
    g_LA_5972: Ta<f32>,
    g_LR_5973: Ta<f32>,
    g_UPT_5974: Ta<f32>,
    g_WID_5975: Ta<u8>,
    g_CX0_5976: Ta<i16>,
    g_CX1_5977: Ta<i16>,
    g_INL_5978: Arr<[f64; 3]>,
    g_WX_5980: Ta<f32>,
    g_WY_5981: Ta<f32>,
    g_WK_5982: Ta<u8>,
    g_WO_5983: Ta<f32>,
    g_WU_5984: Ta<u8>,
    g_KEEP_5996: Arr<f64>,
    g_BUCK_5997: Arr<f64>,
    g_SLIM_5998: Arr<f64>,
    g_LANT_5999: Arr<f64>,
    g_SEAT_6000: Arr<f64>,
    g_GAT_6001: Arr<f64>,
    g_GTW_6023: Arr<f64>,
    g_SHELL_6024: Arr<Sym>,
    g_PIN_6027: Arr<[f64; 4]>,
    g_GW_6029: JC<R<S6>>,
    g_JARS_6031: Arr<[f64; 2]>,
    g_CUR_6032: Arr<Arr<f64>>,
    g_HW_6034: Ta<f64>,
    g_PL_6035: Ta<f64>,
    g_RD_6037: Ta<f64>,
    g_RWt_6038: Ta<f64>,
    g_RS_6039: Ta<f64>,
    g_RI_6040: Ta<f64>,
    g_TIN_6047: NMap<[f64; 3]>,
    g_CU1_6064: Ta<f32>,
    g_CU2_6065: Ta<f32>,
    g_CS_6067: Ta<f64>,
    g_BOWC_6072: Arr<[f64; 3]>,
    g_ICI_6076: Arr<[f64; 3]>,
    g_TRK_6083: Arr<[f64; 3]>,
    g_CRS_6085: Arr<[f64; 3]>,
    g_RUN_6087: Arr<[f64; 3]>,
    g_SLD_6089: Arr<[f64; 3]>,
    g_LED_6093: Arr<[f64; 2]>,
    g_STEP_6099: [f64; 8],
    g_PTOP_6103: [f64; 3],
    g_TRE_6108: Arr<[f64; 4]>,
    g_RD9_6114: Arr<[f64; 5]>,
    g_SLP_6116: Arr<[f64; 3]>,
    g_x_6136: Cell<i64>,
    g_y_6137: Cell<i64>,
    g_q_6138: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "sandcastle";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___c_311: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_PG_5948: Ld::ld(r), g_TB_5950: Ld::ld(r), g_LV_5952: Ld::ld(r), g_LT_5953: Ld::ld(r), g_LK_5954: Ld::ld(r), g_STAND_5955: Ld::ld(r), g_FALLAT_5956: Ld::ld(r), g_NZ_5958: Ld::ld(r), g_CD_5960: Ld::ld(r), g_CL9_5961: Ld::ld(r), g_GR_5963: Ld::ld(r), g_PIT_5964: Ld::ld(r), g_GUL_5965: Ld::ld(r), g_UPN_5966: Ld::ld(r), g_GE_5967: Ld::ld(r), g_MT_5969: Ld::ld(r), g_FR_5970: Ld::ld(r), g_FRO_5971: Ld::ld(r), g_LA_5972: Ld::ld(r), g_LR_5973: Ld::ld(r), g_UPT_5974: Ld::ld(r), g_WID_5975: Ld::ld(r), g_CX0_5976: Ld::ld(r), g_CX1_5977: Ld::ld(r), g_INL_5978: Ld::ld(r), g_WX_5980: Ld::ld(r), g_WY_5981: Ld::ld(r), g_WK_5982: Ld::ld(r), g_WO_5983: Ld::ld(r), g_WU_5984: Ld::ld(r), g_KEEP_5996: Ld::ld(r), g_BUCK_5997: Ld::ld(r), g_SLIM_5998: Ld::ld(r), g_LANT_5999: Ld::ld(r), g_SEAT_6000: Ld::ld(r), g_GAT_6001: Ld::ld(r), g_GTW_6023: Ld::ld(r), g_SHELL_6024: Ld::ld(r), g_PIN_6027: Ld::ld(r), g_GW_6029: Ld::ld(r), g_JARS_6031: Ld::ld(r), g_CUR_6032: Ld::ld(r), g_HW_6034: Ld::ld(r), g_PL_6035: Ld::ld(r), g_RD_6037: Ld::ld(r), g_RWt_6038: Ld::ld(r), g_RS_6039: Ld::ld(r), g_RI_6040: Ld::ld(r), g_TIN_6047: Ld::ld(r), g_CU1_6064: Ld::ld(r), g_CU2_6065: Ld::ld(r), g_CS_6067: Ld::ld(r), g_BOWC_6072: Ld::ld(r), g_ICI_6076: Ld::ld(r), g_TRK_6083: Ld::ld(r), g_CRS_6085: Ld::ld(r), g_RUN_6087: Ld::ld(r), g_SLD_6089: Ld::ld(r), g_LED_6093: Ld::ld(r), g_STEP_6099: Ld::ld(r), g_PTOP_6103: Ld::ld(r), g_TRE_6108: Ld::ld(r), g_RD9_6114: Ld::ld(r), g_SLP_6116: Ld::ld(r), g_x_6136: Ld::ld(r), g_y_6137: Ld::ld(r), g_q_6138: Ld::ld(r) }
    }
    fn events() -> &'static [EvDef] { &EVENTS }
    fn fb(&self) -> &[Cell<u8>] { self.g_fb_5.s() }
    fn wfloor(&self) -> f64 { self.g_WFLOOR_300.get() as f64 }
    fn rng(&self) -> &Rng { &self.rng }
    fn sym(&self, s: &str) -> Sym { self.st.sym(s) }
    fn started(&self) -> (bool, f64) { (false, 0.0) }
    fn call(&self, op: f64, t: f64, dt: f64, tod: Sym, wx: Sym, wind: f64, page: Sym, haze: f64, lights: bool, k: f64, tt: f64, p: f64) { self.f___frame_978(op, t, dt, tod, wx, wind, page, haze, lights, k, tt, p); }
}
impl W {
    fn f___late_977(&self) {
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

    fn f_open_592(&self, n_3751: f64) -> R<S1> {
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
        let mut k_2_8105: i64 = 0;
        let mut k_3_8106: i64 = 0;
        let mut k_4_8107: i64 = 0;
        let mut i_2_8108: i64 = 0;
        let mut i_3_8109: i64 = 0;
        let mut i_4_8110: i64 = 0;
        let mut p_2_8115: i64 = 0;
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
        i_2_8108 = 0;;
        'l2: while (i_2_8108 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_8108 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_8108 = i_2_8108 + 1;
        }
        i_3_8109 = 0;;
        'l3: while (i_3_8109 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8109 = i_3_8109 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_8110 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_8110 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_8110 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_8110; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_8110, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_8110, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_8105 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_8110; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_8105) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_8106 = (H_3765.geti(i_4_8110) - p_3769);;
                    k_4_8107 = (if (k_3_8106 < (-1)) { 0 } else { (if (k_3_8106 < 0) { 1 } else { (if (k_3_8106 == 0) { 2 } else { (if (k_3_8106 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8115 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8110; let t6 = self.f_sym_594((4096 + (((p_2_8115 * 5) + k_4_8107) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
                }
                x_3755 = x_3755 + 1;
            }
            y_3756 = y_3756 + 1;
        }
        return { let t7 = n_3751; let t8 = R::new(S1 { A_: JC::new(A_3764.clone()), H_: JC::new(H_3765.clone()), U_: JC::new(U_3766.clone()) }); self.g_MAPS_3706.setf(t7, t8.clone()); t8 };
    }

    fn f_anon_611(&self) {
        let mut i_4015: i64 = 0;
        i_4015 = 0;
        'l1: while (i_4015 < 11) {
            let _ = self.f_open_592((i_4015 as f64));
            i_4015 = i_4015 + 1;
        }
    }

    fn f_noClip_19(&self) {
        self.g_clip_6.x0_.set(0.0);;
        self.g_clip_6.y0_.set(0.0);;
        self.g_clip_6.x1_.set(128.0);;
        self.g_clip_6.y1_.set(64.0);;
    }

    fn f_clamp_2_0(&self, v_322: f64, a_323: i64, b_324: i64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > (b_324 as f64)) { (b_324 as f64) } else { v_322 }) });
    }

    fn f_C_1(&self, h_319: [f64; 3]) -> [f64; 3] {
        let mut c_320: f64 = f64::NAN;
        let mut v_321: f64 = f64::NAN;
        return h_319;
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

    fn f_toLab_11(&self, c_343: [f64; 3]) -> [f64; 3] {
        let mut r_344: f64 = f64::NAN;
        let mut g_345: f64 = f64::NAN;
        let mut b_346: f64 = f64::NAN;
        let mut l_347: f64 = f64::NAN;
        let mut m_348: f64 = f64::NAN;
        let mut s_349: f64 = f64::NAN;
        let mut c_2_6959: [f64; 3] = <[f64; 3]>::u();
        c_2_6959 = self.f_C_1(c_343);;
        r_344 = self.f_lin_9(c_2_6959[0]);
        g_345 = self.f_lin_9(c_2_6959[1]);
        b_346 = self.f_lin_9(c_2_6959[2]);
        l_347 = m::cbrt((((0.4122214708 * r_344) + (0.5363325363 * g_345)) + (0.0514459929 * b_346)));
        m_348 = m::cbrt((((0.2119034982 * r_344) + (0.6806995451 * g_345)) + (0.1073969566 * b_346)));
        s_349 = m::cbrt((((0.0883024619 * r_344) + (0.2817188376 * g_345)) + (0.6299787005 * b_346)));
        return [(((0.2104542553 * l_347) + (0.793617785 * m_348)) - (0.0040720468 * s_349)), (((1.9779984951 * l_347) - (2.428592205 * m_348)) + (0.4505937099 * s_349)), (((0.0259040371 * l_347) + (0.7827717662 * m_348)) - (0.808675766 * s_349))];
    }

    fn f_labOf_13(&self, h_354: [f64; 3]) -> [f64; 3] {
        return self.f_toLab_11(h_354);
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

    fn f_fromLab_12(&self, L_350: [f64; 3]) -> [f64; 3] {
        let mut l_351: f64 = f64::NAN;
        let mut m_352: f64 = f64::NAN;
        let mut s_353: f64 = f64::NAN;
        let mut l_2_6960: f64 = f64::NAN;
        let mut m_2_6961: f64 = f64::NAN;
        let mut s_2_6962: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_6960 = ((l_351 * l_351) * l_351);;
        m_2_6961 = ((m_352 * m_352) * m_352);;
        s_2_6962 = ((s_353 * s_353) * s_353);;
        return [(self.f_dlin_10((((4.0767416621 * l_2_6960) - (3.3077115913 * m_2_6961)) + (0.2309699292 * s_2_6962))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6960) + (2.6097574011 * m_2_6961)) - (0.3413193965 * s_2_6962))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6960) - (0.7034186147 * m_2_6961)) + (1.707614701 * s_2_6962))) as f64)];
    }

    fn f_mixLab_14(&self, a_355: [f64; 3], b_356: [f64; 3], t_357: f64) -> [f64; 3] {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(a_355);
        B_359 = self.f_labOf_13(b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<[f64; 3]> {
        let mut k_720: Arr<R<S14>> = <Arr<R<S14>>>::u();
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
                return Arr::of([0.0, 1.0, 2.0].to_vec()).map(|b0_: f64, b1_: i64| -> [f64; 3] { let mut n_723: f64 = b0_;         return self.f_mixLab_14(k_720.at((i_721 - 1)).c_.r().getf(n_723), k_720.at(i_721).c_.r().getf(n_723), t_722);
 });
            }
            i_721 = i_721 + 1;
        }
        <Arr<[f64; 3]>>::u()
    }

    fn f_wk_88(&self, c_817: &R<S7>, o_818: &R<S0>) -> R<S9> {
        let mut s_819: R<S5> = <R<S5>>::u();
        let mut T_820: R<S12> = <R<S12>>::u();
        let mut dt_821: f64 = f64::NAN;
        let mut t_822: f64 = f64::NAN;
        let mut storm_823: bool = false;
        let mut kk_824: f64 = f64::NAN;
        let mut wf_825: f64 = f64::NAN;
        let mut el_826: f64 = f64::NAN;
        s_819 = c_817.st_.r().wk_.get();
        if !s_819.clone().some() {
            s_819 = { let t0 = c_817.st_.get(); let t1 = R::new(S5 { el_: Cell::new(f64::NAN), bx_: Cell::new(0.0), by_: Cell::new(0.0), wind_: Cell::new(o_818.wind_.get()), dr_: Cell::new(0.0), sw_: Cell::new(0.0), fl_: Cell::new((if (o_818.wx_.get() == Sym(130)) { 0.7 } else { 0.0 })), p_: JC::new(Arr::<f64>::of(vec![])), acc_: Cell::new(0.0), rp_: JC::new(Arr::<f64>::of(vec![])), sm_: JC::new(Arr::<f64>::of(vec![])), smt_: Cell::new(0.0), lx_: Cell::new(70.0), ly_: Cell::new(48.0), sa_: Cell::new((if (o_818.wx_.get() == Sym(131)) { 0.8 } else { 0.0 })), rot_: Cell::new(0.0), cr_: Cell::new(0.0), hot_: Cell::new(0.0), tw_: Cell::new(0.0) }); t0.wk_.set(t1.clone()); t1 };;
        }
        T_820 = { let t2 = self.g_TOD_84.dg(o_818.tod_.get()); if t2.some() { t2 } else { self.g_TOD_84.d[0].get() } };
        dt_821 = m::min(0.1, { let t3 = c_817.dt_.get(); if tr(t3) { t3 } else { 0.0 } });
        t_822 = c_817.t_.get();
        storm_823 = (o_818.wx_.get() == Sym(130));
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
        {  let t16 = self.f_clamp_2_0((s_819.sa_.get() + (dt_821 * (if (o_818.wx_.get() == Sym(131)) { 0.04 } else { (if ((o_818.wx_.get() == Sym(132)) || storm_823) { (-0.08) } else { (-0.015) }) }))), 0, 1); s_819.sa_.set(t16); };
        el_826 = s_819.el_.get();
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S5> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<[f64; 3]> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2_0(((el_826 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_826 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_826) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(132)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(131)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(133)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_sceneOf_917(&self, o_6393: &R<S0>) -> i64 {
        let mut n_6394: i64 = 0;
        n_6394 = { let x_ = o_6393.page_.get(); self.g_PG_5948.index_by(|y| *y == x_) };
        return (if (n_6394 >= 0) { n_6394 } else { (if (o_6393.wx_.get() == Sym(130)) { 11 } else { (if (o_6393.wx_.get() == Sym(131)) { 9 } else { (if (o_6393.wx_.get() == Sym(132)) { 5 } else { (if (o_6393.wind_.get() >= 20.0) { 2 } else { (if (o_6393.wx_.get() == Sym(134)) { 3 } else { 0 }) }) }) }) }) });
    }

    fn f_hourOf_918(&self, o_6395: &R<S0>) -> i64 {
        return (if (o_6395.tod_.get() == Sym(135)) { 1 } else { (if (o_6395.tod_.get() == Sym(136)) { 2 } else { 0 }) });
    }

    fn f_lampOn_919(&self, s_6396: &R<S6>) -> f64 {
        return (if (s_6396.hr_.get() == 2.0) { 1.0 } else { (if (s_6396.hr_.get() == 1.0) { 0.72 } else { (if ((s_6396.sc_.get() == 4.0) || (s_6396.sc_.get() == 11.0)) { 0.3 } else { 0.0 }) }) });
    }

    fn f_dryOf_922(&self, s_6402: &R<S6>) -> i64 {
        return (if (((s_6402.sc_.get() < 5.0) || (s_6402.sc_.get() == 10.0)) || (s_6402.sc_.get() == 9.0)) { 1 } else { 0 });
    }

    fn f_setup_920(&self, c_6397: &R<S7>, o_6398: &R<S0>) -> R<S6> {
        let mut s_6399: R<S6> = <R<S6>>::u();
        let mut i_6400: i64 = 0;
        let mut i_2_9206: i64 = 0;
        s_6399 = { let t0 = c_6397.st_.get(); let t1 = { let t2: f64 = 1e-9; let t3: f64 = (self.f_sceneOf_917(&o_6398) as f64); let t4: f64 = (self.f_hourOf_918(&o_6398) as f64); let t5: f64 = 99.5; let t6: f64 = 99.5; let t7: Ta<f64> = Ta::<f64>::new(12.0); let t8: Ta<f64> = Ta::<f64>::new(12.0); let t9: Ta<f64> = Ta::<f64>::new(3.0); let t10: Ta<f64> = Ta::<f64>::new(3.0); let t11: R<S10> = R::new(S10 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t12: Ta<f64> = Ta::<f64>::new(8.0); let t13: Ta<f64> = Ta::<f64>::new(8.0); let t14: f64 = 20.5; let t15: f64 = 1e-9; let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: Ta<f64> = Ta::<f64>::new(64.0); let t19: Ta<f64> = Ta::<f64>::new(64.0); let t20: f64 = 1e-9; let t21: f64 = (1.0 + 1e-9); let t22: f64 = (-1.5); let t23: f64 = 1e-9; let t24: f64 = (2.0 + 1e-9); let t25: f64 = 1e-9; let t26: f64 = 3.0; let t27: f64 = 0.0; let t28: Ta<f64> = Ta::<f64>::from(&Arr::of(self.g_PTOP_6103.to_vec())); let t29: Ta<f64> = Ta::<f64>::from(&Arr::of(self.g_PTOP_6103.to_vec())); let t30: f64 = 0.0; let t31: f64 = 0.0; let t32: f64 = 99.5; let t33: f64 = 1.02; let t34: f64 = 2.2; let t35: f64 = 49.5; let t36: f64 = 70.5; let t37: Ta<f64> = Ta::<f64>::new(64.0); let t38: f64 = 1e-9; let t39: f64 = 14.5; let t40: f64 = 7.5; let t41: f64 = 1e-9; let t42: f64 = 1e-9; let t43: f64 = 1e-9; let t44: Sym = Sym(1); let t45: f64 = 0.0; let t46: f64 = 1e-9; R::new(S6 { t_: Cell::new(t2), sc_: Cell::new(t3), hr_: Cell::new(t4), ch_: Cell::new(t5), hc_: Cell::new(t6), w_: JC::new(t7), w0_: JC::new(t8), h_: JC::new(t9), h0_: JC::new(t10), L_: JC::new(t11), b_: JC::new(t12), tb_: JC::new(t13), dr_: Cell::new(t14), rp_: Cell::new(t15), fp_: Cell::new(t16), wv_: Cell::new(t17), cb_: JC::new(t18), cg_: JC::new(t19), lamp_: Cell::new(t20), dry_: Cell::new(t21), bow_: Cell::new(t22), wet_: Cell::new(t23), e_: Cell::new(t24), eq_: Cell::new(t25), te_: Cell::new(t26), held_: Cell::new(t27), pn_: JC::new(t28), tp_: JC::new(t29), pp_: Cell::new(t30), wsh_: Cell::new(t31), su_: Cell::new(t32), sr_: Cell::new(t33), gap_: Cell::new(t34), top_: Cell::new(t35), yf_: Cell::new(t36), rw_: JC::new(t37), fa_: Cell::new(t38), fx_: Cell::new(t39), fy_: Cell::new(t40), lean_: Cell::new(t41), qso_: Cell::new(t42), qwe_: Cell::new(t43), key_: Cell::new(t44), sl_: Cell::new(t45), sun_: Cell::new(t46), fresh_: Cell::new(f64::NAN), sfr_: JC::new(<R<S11>>::u()), hi_: Cell::new(f64::NAN), lv_: Cell::new(f64::NAN) }) }; t0.sandc_.set(t1.clone()); t1 };
        { let t50 = s_6399.w_.get(); let t51 = s_6399.sc_.get(); let t52 = { let t47 = s_6399.w0_.get(); let t48 = s_6399.sc_.get(); let t49 = 1; t47.setif(t48, t49); t49 }; t50.setif(t51, t52); };
        { let t56 = s_6399.h_.get(); let t57 = s_6399.hr_.get(); let t58 = { let t53 = s_6399.h0_.get(); let t54 = s_6399.hr_.get(); let t55 = 1; t53.setif(t54, t55); t55 }; t56.setif(t57, t58); };
        self.g_LK_5954.clone().for_each(|b0_: Sym, b1_: i64| { let mut k_6401: Sym = b0_;         s_6399.L_.r().ds(k_6401, (self.g_LV_5952.dg(k_6401).getf(s_6399.sc_.get()) + 1e-9));;
 });
        i_6400 = 0;;
        'l1: while (i_6400 < 8) {
            { let t62 = s_6399.b_.get(); let t63 = i_6400; let t64 = { let t59 = s_6399.tb_.get(); let t60 = i_6400; let t61 = vg(&self.g_STAND_5955.atf(s_6399.sc_.get()), i_6400); t59.set(t60, t61); t61 }; t62.set(t63, t64); };
            i_6400 = i_6400 + 1;
        }
        {  let t65 = (self.f_lampOn_919(&s_6399) + 1e-9); s_6399.lamp_.set(t65); };
        {  let t66 = ((self.f_dryOf_922(&s_6399) as f64) + 1e-9); s_6399.dry_.set(t66); };
        if ((s_6399.sc_.get() > 6.0) && (s_6399.sc_.get() < 10.0)) {
            s_6399.e_.set((3.0 + 1e-9));;
        }
        if ((s_6399.sc_.get() == 6.0) || (s_6399.sc_.get() == 11.0)) {
            s_6399.e_.set(1e-9);;
            s_6399.eq_.set(0.5);;
            let _ = s_6399.pn_.r().fill(0.45, f64::NAN, f64::NAN);
        }
        if (s_6399.sc_.get() == 11.0) {
            s_6399.pp_.set(1.0);;
        }
        i_2_9206 = 0;;
        'l2: while (i_2_9206 < 64) {
            s_6399.rw_.r().set(i_2_9206, 1e-9);;
            i_2_9206 = i_2_9206 + 1;
        }
        s_6399.fresh_.set(1.0);;
        return s_6399.clone();
    }

    fn f_levels_923(&self, s_6403: &R<S6>, dt_6404: f64) {
        let mut L_6405: R<S10> = <R<S10>>::u();
        let mut i_6406: i64 = 0;
        let mut n_6407: Sym = Sym(0);
        let mut T_6408: f64 = f64::NAN;
        let mut a_6409: [f64; 3] = <[f64; 3]>::u();
        let mut v_6410: f64 = f64::NAN;
        let mut p_6411: f64 = f64::NAN;
        let mut i_2_9207: i64 = 0;
        let mut T_3_9210: f64 = f64::NAN;
        let mut v_3_9213: f64 = f64::NAN;
        L_6405 = s_6403.L_.get();
        i_6406 = 0;;
        'l1: while (i_6406 < self.g_LK_5954.len()) {
            'c1: {
                n_6407 = self.g_LK_5954.get(i_6406);;
                T_6408 = self.g_LV_5952.dg(n_6407).getf(s_6403.sc_.get());;
                if same(T_6408, L_6405.dg(n_6407)) {
                    break 'c1;
                }
                a_6409 = self.g_LT_5953.dg(n_6407);;
                if (s_6403.ch_.get() < (if (T_6408 < L_6405.dg(n_6407)) { m::min(a_6409[0], 0.6) } else { a_6409[0] })) {
                    break 'c1;
                }
                v_6410 = L_6405.dg(n_6407);;
                p_6411 = m::max(0.35, self.g_LV_5952.dg(n_6407).reduce(|b0_: f64, b1_: f64, b2_: i64| -> f64 { let mut p__6412: f64 = b0_; let mut q__6413: f64 = b1_;         return m::max(p__6412, q__6413);
 }, (-f64::INFINITY)));;
                if (T_6408 > v_6410) {
                    L_6405.ds(n_6407, m::min(T_6408, (v_6410 + (((dt_6404 * p_6411) / a_6409[1]) * (0.45 + (1.1 * m::min(1.0, (((T_6408 - v_6410) / p_6411) + 0.25))))))));;
                } else {
                    L_6405.ds(n_6407, m::max(T_6408, (v_6410 - (((dt_6404 * p_6411) / a_6409[2]) * (0.4 + (1.1 * m::min(1.0, (((v_6410 - T_6408) / p_6411) + 0.25))))))));;
                }
            }
            i_6406 = i_6406 + 1;
        }
        i_2_9207 = 0;;
        'l2: while (i_2_9207 < 8) {
            T_3_9210 = vg(&self.g_STAND_5955.atf(s_6403.sc_.get()), i_2_9207);;
            v_3_9213 = s_6403.b_.r().get(i_2_9207);;
            if ((T_3_9210 < v_3_9213) && (s_6403.ch_.get() > vg(&self.g_FALLAT_5956, i_2_9207))) {
                s_6403.b_.r().set(i_2_9207, m::max(T_3_9210, (v_3_9213 - (dt_6404 * (0.05 + (0.12 * m::min(1.0, ((v_3_9213 - T_3_9210) * 3.0))))))));;
            }
            i_2_9207 = i_2_9207 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_322: f64, a_323: f64, b_324: f64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_lit_925(&self, s_6414: &R<S6>, i_6415: i64) -> i64 {
        let l_g_WO_5983 = self.g_WO_5983.sl();
        let l_g_WK_5982 = self.g_WK_5982.sl();
        return (if (((((i_6415 != 40) || (s_6414.b_.r().get(7) > 0.82)) && (s_6414.lamp_.get() > ((l_g_WO_5983.get(i_6415) * 0.98) + 0.01))) && ((l_g_WK_5982.geti(i_6415) != 0) || (s_6414.dry_.get() > 0.5))) && (if ((l_g_WK_5982.geti(i_6415) != 0) && (s_6414.dry_.get() < 0.5)) { (l_g_WO_5983.get(i_6415) < 0.74) } else { true })) { 1 } else { 0 });
    }

    fn f_nz_877_0(&self, x_6133: i64, y_6134: i64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32i((y_6134 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6133 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_put_891_0(&self, x_6169: i64, y_6170: i64, a_6171: f64, r_6172: f64, up_6173: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_FR_5970 = self.g_FR_5970.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let mut p_6174: i64 = 0;
        if ((((x_6169 < 0) || (x_6169 >= 128)) || (y_6170 < 0)) || (y_6170 >= 64)) {
            return;
        }
        p_6174 = ((y_6170 * 128) + x_6169);
        l_g_MT_5969.seti(p_6174, 1);;
        l_g_FR_5970.seti(p_6174, self.g_FRO_5971.get());;
        l_g_LA_5972.set(p_6174, a_6171);;
        l_g_LR_5973.set(p_6174, r_6172);;
        l_g_UPT_5974.set(p_6174, up_6173);;
    }

    fn f_viaduct_901(&self, b_6271: f64, so_6272: f64) {
        let mut x_6273: i64 = 0;
        let mut y_6274: i64 = 0;
        let mut d_6275: i64 = 0;
        let mut a_6276: f64 = f64::NAN;
        let mut top_6277: i64 = 0;
        let mut i_6278: f64 = f64::NAN;
        x_6273 = 23;;
        'l1: while (x_6273 < 46) {
            d_6275 = ((41 - i64f(m::round((((x_6273 - 23) as f64) * 0.06)))) - (if ((so_6272 < 0.5) && ((i32i(x_6273) & i32i(3)) < 2)) { 1 } else { 0 }));;
            i_6278 = (if (b_6271 > 0.97) { 0.0 } else { m::max(0.0, ((((1.05 - b_6271) * 13.0) * (0.35 + (1.2 * self.f_nz_877_0((x_6273 * 7), 21)))) + (if ((x_6273 > 27) && (x_6273 < 40)) { ((1.0 - b_6271) * 8.0) } else { 0.0 }))) });;
            top_6277 = 53.min(i64f(m::round(((d_6275 as f64) + i_6278))));;
            y_6274 = top_6277;;
            'l2: while (y_6274 < 54) {
                'c2: {
                    a_6276 = m::abs((((((x_6273 as f64) + 0.5) - 24.5) % 7.0) - 3.5));;
                    if ((((((y_6274 > 43) && (i_6278 < 5.0)) && (x_6273 > 24)) && (x_6273 < 45)) && (a_6276 < 2.4)) && ((y_6274 > 44) || (a_6276 < 1.4))) {
                        break 'c2;
                    }
                    self.f_put_891_0(x_6273, y_6274, (if (y_6274 == top_6277) { 0.95 } else { (if (y_6274 < 44) { (0.72 - (((y_6274 - top_6277) as f64) * 0.05)) } else { (if (((x_6273 - 24) % 7) == 0) { 0.9 } else { 0.42 }) }) }), (if (y_6274 == top_6277) { 0.8 } else { (if ((y_6274 > 43) && (((x_6273 - 24) % 7) == 0)) { 0.62 } else { 0.24 }) }), (if (y_6274 == top_6277) { 0.05 } else { 0.6 }));
                }
                y_6274 = y_6274 + 1;
            }
            x_6273 = x_6273 + 1;
        }
    }

    fn f_dark_892(&self, x_6175: i64, y_6176: i64, a_6177: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let mut p_6178: i64 = 0;
        if ((((x_6175 < 0) || (x_6175 >= 128)) || (y_6176 < 0)) || (y_6176 >= 64)) {
            return;
        }
        p_6178 = ((y_6176 * 128) + x_6175);
        if (l_g_MT_5969.geti(p_6178) != 0) {
            { let t0 = p_6178; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 - a_6177); l_g_LA_5972.set(t0, t2);  };
            { let t3 = p_6178; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 - (a_6177 * 0.4)); l_g_LR_5973.set(t3, t5);  };
        }
    }

    fn f_shA_889(&self, u_6166: f64) -> f64 {
        let mut d_6167: f64 = f64::NAN;
        d_6167 = (((-0.62) * u_6166) + (0.78 * m::sqrt(m::max(0.0, (1.0 - (u_6166 * u_6166))))));
        return (0.2 + (0.7 * (if (d_6167 > 0.0) { d_6167 } else { 0.0 })));
    }

    fn f_smooth01_150_0(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_shR_890(&self, u_6168: f64) -> f64 {
        return ((0.3 - (0.07 * u_6168)) + (0.75 * self.f_smooth01_150_0((-u_6168), 0.4, 0.95)));
    }

    fn f_tower_897(&self, cx_6226: i64, yb_6227: i64, P_6228: &Arr<f64>, b_6229: f64, lean_6230: f64, wear_6231: f64, so_6232: f64, sd_6233: i64, sha_6234: i64) {
        let mut n_6235: i64 = 0;
        let mut j_6236: i64 = 0;
        let mut y_6237: i64 = 0;
        let mut hw_6238: f64 = f64::NAN;
        let mut v_6239: f64 = f64::NAN;
        let mut x_6240: i64 = 0;
        let mut u_6241: f64 = f64::NAN;
        let mut dx_6242: f64 = f64::NAN;
        let mut xa_6243: i64 = 0;
        let mut xb_6244: i64 = 0;
        let mut cut_6245: i64 = 0;
        let mut heap_6246: f64 = f64::NAN;
        let mut hh_6247: f64 = f64::NAN;
        let mut a_6248: f64 = f64::NAN;
        let mut e_6249: f64 = f64::NAN;
        let mut top_6250: bool = false;
        let mut prev_6251: f64 = f64::NAN;
        let mut c_6252: f64 = f64::NAN;
        let mut up_6253: f64 = f64::NAN;
        let mut br_6254: bool = false;
        let mut j_3_9108: i64 = 0;
        let mut y_3_9110: i64 = 0;
        let mut xa_3_9112: i64 = 0;
        let mut x_3_9114: i64 = 0;
        let mut u_2_9123: f64 = f64::NAN;
        n_6235 = P_6228.len();
        cut_6245 = (n_6235 - i64f(m::round(((n_6235 as f64) * b_6229))));
        heap_6246 = (((1.0 - b_6229) * (n_6235 as f64)) * 0.42);
        prev_6251 = 0.0;
        if (sha_6234 != 0) {
            j_6236 = cut_6245;;
            'l1: while (j_6236 < n_6235) {
                y_6237 = ((((yb_6227 - n_6235) + 1) + j_6236) + 2);;
                xa_6243 = i64f(m::round(((cx_6226 as f64) + P_6228.get(j_6236))));;
                x_6240 = xa_6243;;
                'l2: while (x_6240 < (xa_6243 + sha_6234)) {
                    self.f_dark_892(x_6240, y_6237, (0.2 - (0.02 * ((x_6240 - xa_6243) as f64))));
                    x_6240 = x_6240 + 1;
                }
                j_6236 = j_6236 + 1;
            }
        }
        j_3_9108 = 0;;
        'l3: while (j_3_9108 < n_6235) {
            'c3: {
                y_3_9110 = (((yb_6227 - n_6235) + 1) + j_3_9108);;
                v_6239 = (1.0 - ((j_3_9108 as f64) / (n_6235 as f64)));;
                hw_6238 = (if (j_3_9108 < cut_6245) { 0.0 } else { P_6228.get(j_3_9108) });;
                dx_6242 = ((lean_6230 * v_6239) * v_6239);;
                if (wear_6231 > 0.01) {
                    hw_6238 = (hw_6238 * (1.0 - (((wear_6231 * 0.34) * v_6239) * (0.7 + (0.6 * self.f_nz_877_0((sd_6233 * 9), (j_3_9108 * 5)))))));;
                }
                if (((j_3_9108 >= cut_6245) && (b_6229 < 0.97)) && ((j_3_9108 - cut_6245) < 3)) {
                    hw_6238 = m::max(0.6, (hw_6238 * (0.45 + (0.2 * ((j_3_9108 - cut_6245) as f64)))));;
                }
                if ((heap_6246 > 0.8) && (((n_6235 - j_3_9108) as f64) <= heap_6246)) {
                    hh_6247 = (((P_6228.get((n_6235 - 1)) + 2.0) + (4.0 * (1.0 - b_6229))) * m::sqrt((1.0 - ((((n_6235 - j_3_9108) - 1) as f64) / heap_6246))));;
                    if (hh_6247 > hw_6238) {
                        hw_6238 = (hh_6247 + (0.8 * (self.f_nz_877_0((j_3_9108 * 9), sd_6233) - 0.5)));;
                        dx_6242 = 0.0;;
                    }
                }
                if (hw_6238 < 0.3) {
                    prev_6251 = hw_6238;;
                    break 'c3;
                }
                c_6252 = ((cx_6226 as f64) + dx_6242);;
                xa_3_9112 = i64f(m::round((c_6252 - hw_6238)));;
                xb_6244 = (xa_3_9112 + 1).max(i64f(m::round((c_6252 + hw_6238))));;
                br_6254 = ((j_3_9108 < (cut_6245 + 1)) || (hw_6238 > (prev_6251 + 0.6)));;
                top_6250 = (br_6254 && (j_3_9108 < (n_6235 - 1)));;
                x_3_9114 = xa_3_9112;;
                'l4: while (x_3_9114 < xb_6244) {
                    u_6241 = ((((x_3_9114 as f64) + 0.5) - c_6252) / m::max(hw_6238, 0.5));;
                    u_2_9123 = self.f_clamp_2_1(u_6241, (-0.97), 0.97);;
                    a_6248 = self.f_shA_889(u_2_9123);;
                    e_6249 = self.f_shR_890(u_2_9123);;
                    up_6253 = (0.52 + ((0.3 * v_6239) * 0.0));;
                    if (top_6250 && (m::abs((((x_3_9114 as f64) + 0.5) - c_6252)) >= (prev_6251 - 0.6))) {
                        a_6248 = (m::max(a_6248, 0.6) + (0.26 * (1.0 - (so_6232 * 0.5))));;
                        e_6249 = (e_6249 + (if (u_2_9123 < 0.3) { 0.32 } else { 0.12 }));;
                        up_6253 = 0.06;;
                    } else {
                        if (((j_3_9108 != 0) && (P_6228.get((j_3_9108 - 1)) > (P_6228.get(j_3_9108) + 0.6))) && (j_3_9108 > cut_6245)) {
                            a_6248 = (a_6248 - 0.26);;
                            e_6249 = (e_6249 - 0.1);;
                            up_6253 = 0.9;;
                        }
                    }
                    if (hw_6238 < 1.3) {
                        a_6248 = (if (x_3_9114 == xa_3_9112) { 0.9 } else { 0.4 });;
                        e_6249 = (if (x_3_9114 == xa_3_9112) { 0.85 } else { 0.35 });;
                        up_6253 = 0.3;;
                    }
                    self.f_put_891_0(x_3_9114, y_3_9110, a_6248, e_6249, up_6253);
                    x_3_9114 = x_3_9114 + 1;
                }
                prev_6251 = hw_6238;;
            }
            j_3_9108 = j_3_9108 + 1;
        }
    }

    fn f_merlons_899(&self, cx_6258: i64, y_6259: i64, w_6260: f64, lean_6261: f64) {
        let mut x_6262: i64 = 0;
        x_6262 = i64f(m::round((((cx_6258 as f64) - w_6260) + lean_6261)));
        'l1: while (x_6262 < i64f(m::round((((cx_6258 as f64) + w_6260) + lean_6261)))) {
            if (((x_6262 - i64f(m::round((((cx_6258 as f64) - w_6260) + lean_6261)))) % 3) < 2) {
                self.f_put_891_0(x_6262, y_6259, (self.f_shA_889(((((x_6262 as f64) + 0.5) - (cx_6258 as f64)) / w_6260)) + 0.1), (self.f_shR_890(((((x_6262 as f64) + 0.5) - (cx_6258 as f64)) / w_6260)) + 0.2), 0.05);
            }
            x_6262 = x_6262 + 1;
        }
    }

    fn f_flutes_900_0(&self, cx_6263: i64, y0_6264: i64, h_6265: i64, w_6266: f64, a_6267: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let mut y_6268: i64 = 0;
        let mut x_6269: i64 = 0;
        let mut p_6270: i64 = 0;
        y_6268 = y0_6264;
        'l1: while (y_6268 < (y0_6264 + h_6265)) {
            x_6269 = i64f(m::round(((cx_6263 as f64) - w_6266)));
            'l2: while (x_6269 < i64f(m::round(((cx_6263 as f64) + w_6266)))) {
                p_6270 = ((y_6268 * 128) + x_6269);
                if ((x_6269 >= 0) && (l_g_MT_5969.geti(p_6270) == 1)) {
                    { let t0 = p_6270; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + ((if ((i32i((x_6269 - i64f(m::round(((cx_6263 as f64) - w_6266))))) & i32i(1)) != 0) { (-0.16) } else { 0.1 }) * a_6267)); l_g_LA_5972.set(t0, t2);  };
                    { let t3 = p_6270; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + ((if ((i32i((x_6269 - i64f(m::round(((cx_6263 as f64) - w_6266))))) & i32i(1)) != 0) { (-0.06) } else { 0.05 }) * a_6267)); l_g_LR_5973.set(t3, t5);  };
                }
                x_6269 = x_6269 + 1;
            }
            y_6268 = y_6268 + 1;
        }
    }

    fn f_win_893_0(&self, id_6179: i64, x_6180: i64, y_6181: i64, w_6182: i64, h_6183: i64, shel_6184: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_WK_5982 = self.g_WK_5982.sl();
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let mut i_6185: i64 = 0;
        let mut j_6186: i64 = 0;
        let mut p_6187: i64 = 0;
        let mut any_6188: i64 = 0;
        let mut x_2_9083: i64 = 0;
        let mut y_2_9084: i64 = 0;
        let mut i_3_9086: i64 = 0;
        let mut p_3_9088: i64 = 0;
        let mut p_4_9089: i64 = 0;
        x_2_9083 = x_6180;;
        y_2_9084 = y_6181;;
        any_6188 = 0;
        j_6186 = 0;;
        'l1: while (j_6186 < h_6183) {
            i_6185 = 0;;
            'l2: while (i_6185 < w_6182) {
                'c2: {
                    if ((((h_6183 > 2) && (w_6182 > 2)) && (j_6186 == 0)) && ((i_6185 == 0) || (i_6185 == (w_6182 - 1)))) {
                        break 'c2;
                    }
                    if (((x_2_9083 + i_6185) < 0) || ((x_2_9083 + i_6185) >= 128)) {
                        break 'c2;
                    }
                    p_6187 = ((((y_2_9084 + j_6186) * 128) + x_2_9083) + i_6185);;
                    if (l_g_MT_5969.geti(p_6187) == 1) {
                        l_g_MT_5969.seti(p_6187, 2);;
                        l_g_WID_5975.seti(p_6187, id_6179);;
                        any_6188 = 1;;
                    }
                }
                i_6185 = i_6185 + 1;
            }
            j_6186 = j_6186 + 1;
        }
        if (any_6188 != 0) {
            i_3_9086 = 0;;
            'l3: while (i_3_9086 < w_6182) {
                p_3_9088 = ((((y_2_9084 + h_6183) * 128) + x_2_9083) + i_3_9086);;
                if (l_g_MT_5969.geti(p_3_9088) == 1) {
                    { let t0 = p_3_9088; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + 0.22); l_g_LA_5972.set(t0, t2);  };
                    { let t3 = p_3_9088; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + 0.12); l_g_LR_5973.set(t3, t5);  };
                    l_g_UPT_5974.set(p_3_9088, 0.2);;
                }
                i_3_9086 = i_3_9086 + 1;
            }
            p_4_9089 = (((y_2_9084 * 128) + x_2_9083) + w_6182);;
            if (l_g_MT_5969.geti(p_4_9089) == 1) {
                { let t6 = p_4_9089; let t7 = l_g_LA_5972.get(t6); let t8 = (t7 + 0.12); l_g_LA_5972.set(t6, t8);  };
            }
            l_g_WX_5980.set(id_6179, ((x_2_9083 as f64) + ((w_6182 as f64) / 2.0)));;
            l_g_WY_5981.set(id_6179, ((y_2_9084 as f64) + ((h_6183 as f64) / 2.0)));;
            l_g_WK_5982.seti(id_6179, shel_6184);;
            l_g_WU_5984.seti(id_6179, 1);;
        }
    }

    fn f_bridge_902(&self, b_6279: f64) {
        let mut x_6280: i64 = 0;
        let mut y_6281: i64 = 0;
        let mut n_6282: i64 = 0;
        if (b_6279 < 0.02) {
            return;
        }
        n_6282 = i64f(m::round((6.0 * b_6279)));
        x_6280 = 101;;
        'l1: while (x_6280 < 111) {
            'c1: {
                if ((x_6280 >= (101 + n_6282)) && (x_6280 < (111 - n_6282))) {
                    break 'c1;
                }
                y_6281 = 28;;
                'l2: while (y_6281 < 33) {
                    'c2: {
                        if ((y_6281 > 29) && ((m::sq(((((x_6280 as f64) + 0.5) - 106.0) / 4.6)) + m::sq((((y_6281 as f64) - 33.5) / 4.0))) < 1.0)) {
                            break 'c2;
                        }
                        self.f_put_891_0(x_6280, y_6281, (if (y_6281 == 28) { 0.95 } else { (0.5 - (((y_6281 - 28) as f64) * 0.05)) }), (if (y_6281 == 28) { 0.7 } else { 0.3 }), (if (y_6281 == 28) { 0.04 } else { 0.6 }));
                    }
                    y_6281 = y_6281 + 1;
                }
            }
            x_6280 = x_6280 + 1;
        }
    }

    fn f_hole_894(&self, x_6189: i64, y_6190: i64, w_6191: i64, h_6192: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let mut j_6193: i64 = 0;
        let mut i_6194: i64 = 0;
        let mut p_6195: i64 = 0;
        j_6193 = 0;
        'l1: while (j_6193 < h_6192) {
            i_6194 = 0;
            'l2: while (i_6194 < w_6191) {
                'c2: {
                    if ((((h_6192 > 2) && (w_6191 > 2)) && (j_6193 == 0)) && ((i_6194 == 0) || (i_6194 == (w_6191 - 1)))) {
                        break 'c2;
                    }
                    p_6195 = ((((y_6190 + j_6193) * 128) + x_6189) + i_6194);
                    if (l_g_MT_5969.geti(p_6195) == 1) {
                        l_g_MT_5969.seti(p_6195, 0);;
                    }
                }
                i_6194 = i_6194 + 1;
            }
            j_6193 = j_6193 + 1;
        }
    }

    fn f_gem_895_0(&self, x_6196: i64, y_6197: i64, c_6198: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let mut p_6199: i64 = 0;
        p_6199 = ((y_6197 * 128) + x_6196);
        if (l_g_MT_5969.geti(p_6199) == 1) {
            l_g_MT_5969.seti(p_6199, 3);;
            l_g_WID_5975.seti(p_6199, c_6198);;
        }
    }

    fn f_ring_896(&self, cx_6200: i64, w_6201: f64, yb_6202: i64, yl_6203: i64, yr_6204: i64, bul_6205: f64, bat_6206: f64, er_6207: f64, so_6208: f64, sd_6209: i64) {
        let mut x_6210: i64 = 0;
        let mut y_6211: i64 = 0;
        let mut u_6212: f64 = f64::NAN;
        let mut t_6213: f64 = f64::NAN;
        let mut hw_6214: f64 = f64::NAN;
        let mut ym_6215: f64 = f64::NAN;
        let mut d_6216: i64 = 0;
        let mut a_6217: f64 = f64::NAN;
        let mut rr_6218: f64 = f64::NAN;
        let mut X0_6219: i64 = 0;
        let mut X1_6220: i64 = 0;
        let mut ang_6221: f64 = f64::NAN;
        let mut f_6222: f64 = f64::NAN;
        let mut e_6223: f64 = f64::NAN;
        let mut mer_6224: i64 = 0;
        let mut up_6225: f64 = f64::NAN;
        let mut t_2_9093: i64 = 0;
        let mut e_3_9096: f64 = f64::NAN;
        let mut y_3_9098: i64 = 0;
        let mut y_4_9099: i64 = 0;
        ym_6215 = (((yl_6203.min(yr_6204) as f64) - bul_6205) - 3.0);
        X0_6219 = 0.max(i64f(m::floor((((cx_6200 as f64) - w_6201) - (bat_6206 * 14.0)))));
        X1_6220 = (128 - 1).min(i64f(m::ceil((((cx_6200 as f64) + w_6201) + (bat_6206 * 14.0)))));
        mer_6224 = (if (so_6208 < 0.62) { (if (so_6208 < 0.3) { 2 } else { 1 }) } else { 0 });
        x_6210 = X0_6219;;
        'l1: while (x_6210 <= X1_6220) {
            u_6212 = self.f_clamp_2_0(((((x_6210 as f64) + 0.5) - (cx_6200 as f64)) / w_6201), (-1), 1);;
            t_6213 = (((yl_6203 as f64) + ((((yr_6204 - yl_6203) as f64) * (u_6212 + 1.0)) / 2.0)) - (bul_6205 * (1.0 - (u_6212 * u_6212))));;
            if (er_6207 > 0.01) {
                e_6223 = self.f_smooth01_150_0((1.0 - u_6212), 0.1, 1.3);;
                t_6213 = (t_6213 + (er_6207 * ((2.0 + (9.0 * e_6223)) + (5.0 * self.f_nz_877_0(((x_6210 * 6) + sd_6209), 9)))));;
            }
            t_2_9093 = i64f(m::round(t_6213));;
            if (t_2_9093 > yb_6202) {
                t_2_9093 = yb_6202;;
            }
            if ((((mer_6224 != 0) && (er_6207 < 0.3)) && ((i32i((x_6210 + sd_6209)) & i32i(3)) < 2)) && (m::abs(u_6212) < 0.985)) {
                y_6211 = 1;;
                'l2: while (y_6211 <= mer_6224) {
                    self.f_put_891_0(x_6210, (t_2_9093 - y_6211), (self.f_shA_889(u_6212) + (if ((i32i((x_6210 + sd_6209)) & i32i(3)) != 0) { (-0.12) } else { 0.16 })), (self.f_shR_890(u_6212) + (if ((i32i((x_6210 + sd_6209)) & i32i(3)) != 0) { 0.0 } else { 0.22 })), 0.12);
                    y_6211 = y_6211 + 1;
                }
            }
            y_3_9098 = 1;;
            'l3: while (y_3_9098 < 5) {
                self.f_dark_892(x_6210, ((t_2_9093 - y_3_9098) - mer_6224), (0.17 - ((y_3_9098 as f64) * 0.03)));
                y_3_9098 = y_3_9098 + 1;
            }
            y_4_9099 = t_2_9093;;
            'l4: while (y_4_9099 <= yb_6202) {
                'c4: {
                    d_6216 = (y_4_9099 - t_2_9093);;
                    hw_6214 = (w_6201 + (bat_6206 * (d_6216 as f64)));;
                    rr_6218 = ((((x_6210 as f64) + 0.5) - (cx_6200 as f64)) / hw_6214);;
                    if ((rr_6218 <= -1.0) || (rr_6218 >= 1.0)) {
                        break 'c4;
                    }
                    ang_6221 = m::asin(rr_6218);;
                    a_6217 = self.f_shA_889(rr_6218);;
                    f_6222 = ((((ang_6221 * 5.4) + 40.0) + ((sd_6209 as f64) * 0.17)) % 1.0);;
                    up_6225 = (0.3 + (if (d_6216 < 2) { ((d_6216 as f64) * 0.12) } else { 0.3 }));;
                    if (d_6216 == 0) {
                        a_6217 = (m::max(a_6217, 0.62) + (0.3 * (1.0 - (so_6208 * 0.4))));;
                        e_3_9096 = (self.f_shR_890(rr_6218) + 0.34);;
                        up_6225 = 0.05;;
                    } else {
                        e_3_9096 = self.f_shR_890(rr_6218);;
                        if (d_6216 == 1) {
                            a_6217 = (a_6217 + 0.06);;
                        }
                        if ((f_6222 < 0.2) && (d_6216 > 1)) {
                            a_6217 = (a_6217 + (0.11 * (1.0 - so_6208)));;
                            e_3_9096 = (e_3_9096 + 0.05);;
                        } else {
                            if ((f_6222 < 0.34) && (d_6216 > 1)) {
                                a_6217 = (a_6217 - (0.13 * (1.0 - so_6208)));;
                            }
                        }
                        if ((d_6216 > 2) && (((d_6216 + sd_6209) % 5) == 0)) {
                            a_6217 = (a_6217 - 0.07);;
                        }
                        a_6217 = (a_6217 - m::min(0.12, ((d_6216 as f64) * 0.008)));;
                    }
                    self.f_put_891_0(x_6210, y_4_9099, a_6217, e_3_9096, up_6225);
                }
                y_4_9099 = y_4_9099 + 1;
            }
            x_6210 = x_6210 + 1;
        }
    }

    fn f_win_893_1(&self, id_6179: i64, x_6180: f64, y_6181: i64, w_6182: i64, h_6183: i64, shel_6184: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_WK_5982 = self.g_WK_5982.sl();
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let mut i_6185: i64 = 0;
        let mut j_6186: i64 = 0;
        let mut p_6187: i64 = 0;
        let mut any_6188: i64 = 0;
        let mut x_2_9083: i64 = 0;
        let mut y_2_9084: i64 = 0;
        let mut i_3_9086: i64 = 0;
        let mut p_3_9088: i64 = 0;
        let mut p_4_9089: i64 = 0;
        x_2_9083 = i64f(m::round(x_6180));;
        y_2_9084 = y_6181;;
        any_6188 = 0;
        j_6186 = 0;;
        'l1: while (j_6186 < h_6183) {
            i_6185 = 0;;
            'l2: while (i_6185 < w_6182) {
                'c2: {
                    if ((((h_6183 > 2) && (w_6182 > 2)) && (j_6186 == 0)) && ((i_6185 == 0) || (i_6185 == (w_6182 - 1)))) {
                        break 'c2;
                    }
                    if (((x_2_9083 + i_6185) < 0) || ((x_2_9083 + i_6185) >= 128)) {
                        break 'c2;
                    }
                    p_6187 = ((((y_2_9084 + j_6186) * 128) + x_2_9083) + i_6185);;
                    if (l_g_MT_5969.geti(p_6187) == 1) {
                        l_g_MT_5969.seti(p_6187, 2);;
                        l_g_WID_5975.seti(p_6187, id_6179);;
                        any_6188 = 1;;
                    }
                }
                i_6185 = i_6185 + 1;
            }
            j_6186 = j_6186 + 1;
        }
        if (any_6188 != 0) {
            i_3_9086 = 0;;
            'l3: while (i_3_9086 < w_6182) {
                p_3_9088 = ((((y_2_9084 + h_6183) * 128) + x_2_9083) + i_3_9086);;
                if (l_g_MT_5969.geti(p_3_9088) == 1) {
                    { let t0 = p_3_9088; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + 0.22); l_g_LA_5972.set(t0, t2);  };
                    { let t3 = p_3_9088; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + 0.12); l_g_LR_5973.set(t3, t5);  };
                    l_g_UPT_5974.set(p_3_9088, 0.2);;
                }
                i_3_9086 = i_3_9086 + 1;
            }
            p_4_9089 = (((y_2_9084 * 128) + x_2_9083) + w_6182);;
            if (l_g_MT_5969.geti(p_4_9089) == 1) {
                { let t6 = p_4_9089; let t7 = l_g_LA_5972.get(t6); let t8 = (t7 + 0.12); l_g_LA_5972.set(t6, t8);  };
            }
            l_g_WX_5980.set(id_6179, ((x_2_9083 as f64) + ((w_6182 as f64) / 2.0)));;
            l_g_WY_5981.set(id_6179, ((y_2_9084 as f64) + ((h_6183 as f64) / 2.0)));;
            l_g_WK_5982.seti(id_6179, shel_6184);;
            l_g_WU_5984.seti(id_6179, 1);;
        }
    }

    fn f_stands_898(&self, b_6255: f64, n_6256: i64, j_6257: i64) -> bool {
        return (j_6257 >= ((n_6256 - i64f(m::round(((n_6256 as f64) * b_6255)))) + 1));
    }

    fn f_win_893_2(&self, id_6179: i64, x_6180: f64, y_6181: f64, w_6182: i64, h_6183: i64, shel_6184: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_WK_5982 = self.g_WK_5982.sl();
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let mut i_6185: i64 = 0;
        let mut j_6186: i64 = 0;
        let mut p_6187: i64 = 0;
        let mut any_6188: i64 = 0;
        let mut x_2_9083: i64 = 0;
        let mut y_2_9084: i64 = 0;
        let mut i_3_9086: i64 = 0;
        let mut p_3_9088: i64 = 0;
        let mut p_4_9089: i64 = 0;
        x_2_9083 = i64f(m::round(x_6180));;
        y_2_9084 = i64f(m::round(y_6181));;
        any_6188 = 0;
        j_6186 = 0;;
        'l1: while (j_6186 < h_6183) {
            i_6185 = 0;;
            'l2: while (i_6185 < w_6182) {
                'c2: {
                    if ((((h_6183 > 2) && (w_6182 > 2)) && (j_6186 == 0)) && ((i_6185 == 0) || (i_6185 == (w_6182 - 1)))) {
                        break 'c2;
                    }
                    if (((x_2_9083 + i_6185) < 0) || ((x_2_9083 + i_6185) >= 128)) {
                        break 'c2;
                    }
                    p_6187 = ((((y_2_9084 + j_6186) * 128) + x_2_9083) + i_6185);;
                    if (l_g_MT_5969.geti(p_6187) == 1) {
                        l_g_MT_5969.seti(p_6187, 2);;
                        l_g_WID_5975.seti(p_6187, id_6179);;
                        any_6188 = 1;;
                    }
                }
                i_6185 = i_6185 + 1;
            }
            j_6186 = j_6186 + 1;
        }
        if (any_6188 != 0) {
            i_3_9086 = 0;;
            'l3: while (i_3_9086 < w_6182) {
                p_3_9088 = ((((y_2_9084 + h_6183) * 128) + x_2_9083) + i_3_9086);;
                if (l_g_MT_5969.geti(p_3_9088) == 1) {
                    { let t0 = p_3_9088; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + 0.22); l_g_LA_5972.set(t0, t2);  };
                    { let t3 = p_3_9088; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + 0.12); l_g_LR_5973.set(t3, t5);  };
                    l_g_UPT_5974.set(p_3_9088, 0.2);;
                }
                i_3_9086 = i_3_9086 + 1;
            }
            p_4_9089 = (((y_2_9084 * 128) + x_2_9083) + w_6182);;
            if (l_g_MT_5969.geti(p_4_9089) == 1) {
                { let t6 = p_4_9089; let t7 = l_g_LA_5972.get(t6); let t8 = (t7 + 0.12); l_g_LA_5972.set(t6, t8);  };
            }
            l_g_WX_5980.set(id_6179, ((x_2_9083 as f64) + ((w_6182 as f64) / 2.0)));;
            l_g_WY_5981.set(id_6179, ((y_2_9084 as f64) + ((h_6183 as f64) / 2.0)));;
            l_g_WK_5982.seti(id_6179, shel_6184);;
            l_g_WU_5984.seti(id_6179, 1);;
        }
    }

    fn f_gem_895_1(&self, x_6196: f64, y_6197: f64, c_6198: i64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let mut p_6199: i64 = 0;
        p_6199 = ((i64f(m::round(y_6197)) * 128) + i64f(m::round(x_6196)));
        if (l_g_MT_5969.geti(p_6199) == 1) {
            l_g_MT_5969.seti(p_6199, 3);;
            l_g_WID_5975.seti(p_6199, c_6198);;
        }
    }

    fn f_flutes_900_1(&self, cx_6263: f64, y0_6264: i64, h_6265: i64, w_6266: i64, a_6267: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let mut y_6268: i64 = 0;
        let mut x_6269: i64 = 0;
        let mut p_6270: i64 = 0;
        y_6268 = y0_6264;
        'l1: while (y_6268 < (y0_6264 + h_6265)) {
            x_6269 = i64f(m::round((cx_6263 - (w_6266 as f64))));
            'l2: while (x_6269 < i64f(m::round((cx_6263 + (w_6266 as f64))))) {
                p_6270 = ((y_6268 * 128) + x_6269);
                if ((x_6269 >= 0) && (l_g_MT_5969.geti(p_6270) == 1)) {
                    { let t0 = p_6270; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + ((if ((i32i((x_6269 - i64f(m::round((cx_6263 - (w_6266 as f64)))))) & i32i(1)) != 0) { (-0.16) } else { 0.1 }) * a_6267)); l_g_LA_5972.set(t0, t2);  };
                    { let t3 = p_6270; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + ((if ((i32i((x_6269 - i64f(m::round((cx_6263 - (w_6266 as f64)))))) & i32i(1)) != 0) { (-0.06) } else { 0.05 }) * a_6267)); l_g_LR_5973.set(t3, t5);  };
                }
                x_6269 = x_6269 + 1;
            }
            y_6268 = y_6268 + 1;
        }
    }

    fn f_frieze_906(&self, b_6311: f64) {
        let mut x_6312: i64 = 0;
        if (b_6311 < 0.6) {
            return;
        }
        x_6312 = 48;
        'l1: while (x_6312 < 124) {
            'c1: {
                if ((x_6312 - 76).abs() < 18) {
                    break 'c1;
                }
                self.f_gem_895_0(x_6312, 54, (if ((x_6312 % 4) != 0) { 0 } else { 1 }));
                self.f_gem_895_0((x_6312 + 1), 54, (if ((x_6312 % 4) != 0) { 0 } else { 1 }));
            }
            x_6312 = (x_6312 + 6);;
        }
    }

    fn f_halo9_903(&self, x0_6283: i64, x1_6284: i64, y0_6285: i64, y1_6286: i64) {
        let mut y_6287: i64 = 0;
        let mut x_6288: i64 = 0;
        let mut d_6289: i64 = 0;
        y_6287 = y0_6285;
        'l1: while (y_6287 <= y1_6286) {
            x_6288 = x0_6283;
            'l2: while (x_6288 <= x1_6284) {
                d_6289 = ((0.max(((x0_6283 + 2) - x_6288))).max(((x_6288 - x1_6284) + 3))).max(((y0_6285 + 2) - y_6287));
                self.f_dark_892(x_6288, y_6287, (0.24 - ((d_6289 as f64) * 0.07)));
                x_6288 = x_6288 + 1;
            }
            y_6287 = y_6287 + 1;
        }
    }

    fn f_gate_905(&self, b_6302: f64, so_6303: f64) {
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let mut x_6304: i64 = 0;
        let mut y_6305: i64 = 0;
        let mut i_6306: i64 = 0;
        let mut d_6307: i64 = 0;
        let mut t_6308: f64 = f64::NAN;
        let mut top_6309: i64 = 0;
        let mut n_6310: i64 = 0;
        let mut i_2_9149: i64 = 0;
        let mut i_3_9150: i64 = 0;
        let mut x_2_9151: i64 = 0;
        let mut x_3_9152: i64 = 0;
        let mut x_4_9153: i64 = 0;
        let mut y_3_9156: i64 = 0;
        let mut y_4_9157: i64 = 0;
        let mut y_5_9158: i64 = 0;
        t_6308 = self.f_clamp_2_0((0.2 + (0.8 * b_6302)), 0, 1);
        top_6309 = (45 + i64f(m::round(((1.0 - b_6302) * 15.0))));
        n_6310 = self.g_GTW_6023.len();
        i_6306 = 0;;
        'l1: while (i_6306 < 2) {
            self.f_halo9_903((76 - 18), (76 + 20), ((57 - i64f(m::round(((n_6310 as f64) * t_6308)))) - 3), 56);
            i_6306 = i_6306 + 1;
        }
        x_6304 = (76 - 6);;
        'l2: while (x_6304 < (76 + 6)) {
            d_6307 = (if (b_6302 > 0.97) { 0 } else { i64f(m::round((((self.f_nz_877_0((x_6304 * 9), 40) - 0.3) * 8.0) * (1.0 - b_6302)))) });;
            y_6305 = (top_6309 + d_6307).max(44);;
            'l3: while (y_6305 <= 57) {
                i_2_9149 = ((y_6305 - top_6309) - d_6307);;
                self.f_put_891_0(x_6304, y_6305, (if (i_2_9149 == 0) { 0.98 } else { ((0.7 - ((i_2_9149 as f64) * 0.012)) + (if (x_6304 < (76 - 3)) { (-0.12) } else { 0.0 })) }), (if (i_2_9149 == 0) { 0.7 } else { 0.34 }), (if (i_2_9149 == 0) { 0.05 } else { 0.55 }));
                y_6305 = y_6305 + 1;
            }
            x_6304 = x_6304 + 1;
        }
        if ((b_6302 > 0.97) && (so_6303 < 0.7)) {
            x_2_9151 = (76 - 4);;
            'l4: while (x_2_9151 < (76 + 5)) {
                self.f_put_891_0(x_2_9151, 44, 0.86, 0.66, 0.05);
                self.f_put_891_0((x_2_9151 + 1), 44, 0.8, 0.6, 0.05);
                x_2_9151 = (x_2_9151 + 3);;
            }
        }
        self.f_tower_897((76 - 10), 57, &self.g_GTW_6023, t_6308, 0.0, 0.0, so_6303, 11, 0);
        self.f_tower_897((76 + 10), 57, &self.g_GTW_6023, t_6308, 0.0, 0.0, so_6303, 13, 4);
        if (b_6302 > 0.97) {
            if (so_6303 < 0.7) {
                self.f_merlons_899((76 - 10), (57 - n_6310), 5.0, 0.0);
                self.f_merlons_899((76 + 10), (57 - n_6310), 5.0, 0.0);
            }
            self.f_flutes_900_0((76 - 10), ((57 - n_6310) + 2), 4, 5.5, (1.0 - (so_6303 * 0.7)));
            self.f_flutes_900_0((76 + 10), ((57 - n_6310) + 2), 4, 5.5, (1.0 - (so_6303 * 0.7)));
        }
        y_3_9156 = 38;;
        'l5: while (y_3_9156 <= 57) {
            x_3_9152 = (76 - 16);;
            'l6: while (x_3_9152 < (76 + 16)) {
                if (((y_3_9156 as f64) > (57.0 - ((n_6310 as f64) * t_6308))) || (((x_3_9152 - 76).abs() < 6) && (y_3_9156 >= top_6309))) {
                    i_3_9150 = ((y_3_9156 * 128) + x_3_9152);;
                    if (((x_3_9152 - 76).abs() < 6) || (m::abs((m::abs((((x_3_9152 as f64) + 0.5) - 76.0)) - 10.0)) < 5.0)) {
                        { let t0 = i_3_9150; let t1 = l_g_LA_5972.get(t0); let t2 = (t1 + 0.12); l_g_LA_5972.set(t0, t2);  };
                        { let t3 = i_3_9150; let t4 = l_g_LR_5973.get(t3); let t5 = (t4 + 0.05); l_g_LR_5973.set(t3, t5);  };
                    }
                }
                x_3_9152 = x_3_9152 + 1;
            }
            y_3_9156 = y_3_9156 + 1;
        }
        y_4_9157 = 51.max((top_6309 + 3));;
        if (y_4_9157 < (57 - 3)) {
            self.f_win_893_0(40, (76 - 3), y_4_9157, 6, ((57 + 1) - y_4_9157), 1);
        }
        if (b_6302 > 0.9) {
            y_5_9158 = 0;;
            'l7: while (y_5_9158 < 3) {
                x_4_9153 = 0;;
                'l8: while (x_4_9153 < 5) {
                    if (self.st.char_at(self.g_SHELL_6024.get(y_5_9158), (x_4_9153 as f64)) != Sym(48)) {
                        self.f_gem_895_0(((76 - 3) + x_4_9153), (47 + y_5_9158), (if (self.st.char_at(self.g_SHELL_6024.get(y_5_9158), (x_4_9153 as f64)) == Sym(121)) { 0 } else { 1 }));
                    }
                    x_4_9153 = x_4_9153 + 1;
                }
                y_5_9158 = y_5_9158 + 1;
            }
        }
        if (t_6308 > 0.8) {
            self.f_win_893_0(41, (76 - 11), 48, 2, 4, 1);
            self.f_win_893_0(42, (76 + 9), 48, 2, 4, 1);
            self.f_gem_895_0((76 - 14), 54, 2);
            self.f_gem_895_0((76 - 11), 54, 3);
            self.f_gem_895_0((76 - 8), 54, 2);
            self.f_gem_895_0((76 + 6), 54, 3);
            self.f_gem_895_0((76 + 9), 54, 2);
            self.f_gem_895_0((76 + 12), 54, 3);
        }
    }

    fn f_turret_904(&self, e_6290: f64, q_6291: f64) {
        let mut i_6292: i64 = 0;
        let mut j_6293: i64 = 0;
        let mut y_6294: i64 = 0;
        let mut x_6295: i64 = 0;
        let mut hw_6296: f64 = f64::NAN;
        let mut n_6297: i64 = 0;
        let mut f_6298: f64 = f64::NAN;
        let mut u_6299: f64 = f64::NAN;
        let mut h_6300: i64 = 0;
        let mut base_6301: i64 = 0;
        let mut j_3_9139: i64 = 0;
        let mut hw_3_9141: f64 = f64::NAN;
        let mut x_3_9143: i64 = 0;
        let mut x_4_9144: i64 = 0;
        let mut u_3_9146: f64 = f64::NAN;
        if (e_6290 > 0.2) {
            self.f_halo9_903((107 - 6), (107 + 7), (i64f(m::round((61.0 - (e_6290 * 5.0)))) - 2), 56);
        }
        n_6297 = i64f(m::floor((e_6290 + 0.000001)));
        f_6298 = (e_6290 - (n_6297 as f64));
        base_6301 = 61;
        if (q_6291 > 0.02) {
            j_6293 = 0;;
            'l1: while (j_6293 < i64f(m::round((4.6 * q_6291)))) {
                hw_6296 = ((5.0 + (2.6 * q_6291)) * m::sqrt((1.0 - ((j_6293 as f64) / ((4.6 * q_6291) + 0.4)))));;
                x_6295 = i64f(m::round((107.0 - hw_6296)));;
                'l2: while (x_6295 < i64f(m::round((107.0 + hw_6296)))) {
                    u_6299 = self.f_clamp_2_1(((((x_6295 as f64) + 0.5) - 107.0) / hw_6296), (-0.96), 0.96);;
                    self.f_put_891_0(x_6295, (base_6301 - j_6293), (self.f_shA_889(u_6299) + (if (j_6293 == (i64f(m::round((4.6 * q_6291))) - 1)) { 0.15 } else { 0.0 })), (self.f_shR_890(u_6299) + 0.08), (if (j_6293 > 2) { 0.1 } else { 0.4 }));
                    x_6295 = x_6295 + 1;
                }
                j_6293 = j_6293 + 1;
            }
        }
        i_6292 = 0;;
        'l3: while (i_6292 < 3) {
            h_6300 = (if (i_6292 < n_6297) { 5 } else { (if (i_6292 == n_6297) { i64f(m::round((5.0 * f_6298))) } else { 0 }) });;
            j_3_9139 = 0;;
            'l4: while (j_3_9139 < h_6300) {
                y_6294 = ((base_6301 - (i_6292 * 5)) - j_3_9139);;
                hw_3_9141 = (((4.7 - ((i_6292 as f64) * 0.7)) - (if (j_3_9139 > 0) { 0.25 } else { 0.0 })) - (if (j_3_9139 > 3) { 0.1 } else { 0.0 }));;
                x_3_9143 = i64f(m::round((107.0 - hw_3_9141)));;
                'l5: while (x_3_9143 < i64f(m::round((107.0 + hw_3_9141)))) {
                    u_3_9146 = ((((x_3_9143 as f64) + 0.5) - 107.0) / hw_3_9141);;
                    self.f_put_891_0(x_3_9143, y_6294, ((self.f_shA_889(u_3_9146) + (if (j_3_9139 == (h_6300 - 1)) { 0.22 } else { (if ((i32i((x_3_9143 - i64f(m::round((107.0 - hw_3_9141))))) & i32i(1)) != 0) { (-0.12) } else { 0.07 }) })) - (if (j_3_9139 == 0) { 0.16 } else { 0.0 })), (self.f_shR_890(u_3_9146) + (if (j_3_9139 == (h_6300 - 1)) { 0.22 } else { 0.0 })), (if (j_3_9139 == (h_6300 - 1)) { 0.05 } else { 0.5 }));
                    x_3_9143 = x_3_9143 + 1;
                }
                j_3_9139 = j_3_9139 + 1;
            }
            i_6292 = i_6292 + 1;
        }
        if ((n_6297 == 3) && (f_6298 < 0.01)) {
            x_4_9144 = (107 - 3);;
            'l6: while (x_4_9144 < (107 + 4)) {
                self.f_put_891_0(x_4_9144, (base_6301 - 15), 0.95, 0.75, 0.05);
                x_4_9144 = (x_4_9144 + 2);;
            }
        }
    }

    fn f_hsh_622_0(&self, n_4188: f64) -> f64 {
        let mut n_2_8297: f64 = f64::NAN;
        n_2_8297 = (m::sin(((n_4188 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8297 - (i64f(m::floor(n_2_8297)) as f64));
    }

    fn f_hsh_622_1(&self, n_4188: i64) -> f64 {
        let mut n_2_8297: f64 = f64::NAN;
        n_2_8297 = (m::sin((((n_4188 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8297 - (i64f(m::floor(n_2_8297)) as f64));
    }

    fn f_put_891_1(&self, x_6169: i64, y_6170: f64, a_6171: f64, r_6172: f64, up_6173: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_FR_5970 = self.g_FR_5970.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let mut p_6174: f64 = f64::NAN;
        if ((((x_6169 < 0) || (x_6169 >= 128)) || (y_6170 < 0.0)) || (y_6170 >= 64.0)) {
            return;
        }
        p_6174 = ((y_6170 * 128.0) + (x_6169 as f64));
        l_g_MT_5969.setif(p_6174, 1);;
        l_g_FR_5970.setif(p_6174, self.g_FRO_5971.get());;
        l_g_LA_5972.setf(p_6174, a_6171);;
        l_g_LR_5973.setf(p_6174, r_6172);;
        l_g_UPT_5974.setf(p_6174, up_6173);;
    }

    fn f_pinnacle_907(&self, i_6313: i64, g_6314: f64, lean_6315: f64, q_6316: f64) {
        let mut P_6317: [f64; 4] = <[f64; 4]>::u();
        let mut n_6318: i64 = 0;
        let mut j_6319: i64 = 0;
        let mut v_6320: f64 = f64::NAN;
        let mut hw_6321: f64 = f64::NAN;
        let mut x_6322: i64 = 0;
        let mut xa_6323: i64 = 0;
        let mut xb_6324: i64 = 0;
        let mut u_6325: f64 = f64::NAN;
        let mut c_6326: f64 = f64::NAN;
        let mut z_6327: f64 = f64::NAN;
        P_6317 = self.g_PIN_6027.get(i_6313);
        n_6318 = 3.max(i64f(m::round((P_6317[2] * g_6314))));
        j_6319 = 0;;
        'l1: while (j_6319 < n_6318) {
            v_6320 = ((j_6319 as f64) / P_6317[2]);;
            hw_6321 = ((((P_6317[3] * (1.0 - (v_6320 * 0.86))) * (0.78 + (0.62 * self.f_hsh_622_0((((i_6313 * 17) as f64) + ((i64f(m::floor(((j_6319 as f64) / 2.0))) as f64) * 3.1)))))) + (if (j_6319 < 2) { 0.8 } else { 0.0 })) + (q_6316 * (0.max((3 - j_6319)) as f64)));;
            if (j_6319 > (n_6318 - 3)) {
                hw_6321 = m::min(hw_6321, (0.6 + ((((n_6318 - j_6319) - 1) as f64) * 0.5)));;
            }
            c_6326 = (((P_6317[0] + 0.5) + (((self.f_hsh_622_1(((i_6313 * 7) + i64f(m::floor(((j_6319 as f64) / 2.0))))) - 0.5) * 1.1) * v_6320)) + ((lean_6315 * v_6320) * v_6320));;
            xa_6323 = i64f(m::round((c_6326 - hw_6321)));;
            xb_6324 = (xa_6323 + 1).max(i64f(m::round((c_6326 + hw_6321))));;
            x_6322 = xa_6323;;
            'l2: while (x_6322 < xb_6324) {
                u_6325 = self.f_clamp_2_1(((((x_6322 as f64) + 0.5) - c_6326) / m::max(hw_6321, 0.6)), (-0.95), 0.95);;
                z_6327 = (if ((i32i(j_6319) & i32i(1)) != 0) { 0.1 } else { (-0.08) });;
                self.f_put_891_1(x_6322, (P_6317[1] - (j_6319 as f64)), (self.f_shA_889(u_6325) + z_6327), ((0.34 + (self.f_shR_890(u_6325) * 0.42)) + (z_6327 * 0.8)), (if ((i32i(j_6319) & i32i(1)) != 0) { 0.2 } else { 0.55 }));
                x_6322 = x_6322 + 1;
            }
            j_6319 = j_6319 + 1;
        }
    }

    fn f_order9_888(&self) {
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_WO_5983 = self.g_WO_5983.sl();
        let mut i_6165: i64 = 0;
        i_6165 = 0;
        'l1: while (i_6165 < 64) {
            if (l_g_WU_5984.geti(i_6165) != 0) {
                { let t0 = i_6165; let t1 = (if (i_6165 == 40) { 0.02 } else { (if (i_6165 == 2) { 0.7 } else { self.f_clamp_2_1(((0.05 + (((57.0 - l_g_WY_5981.get(i_6165)) / 48.0) * 0.62)) + (0.26 * self.f_hsh_622_0((((i_6165 as f64) * 5.77) + 1.0)))), 0.03, 0.97) }) }); l_g_WO_5983.set(t0, t1); };
            }
            i_6165 = i_6165 + 1;
        }
    }

    fn f_model_908(&self, s_6328: &R<S6>) {
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_WK_5982 = self.g_WK_5982.sl();
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_CX0_5976 = self.g_CX0_5976.sl();
        let l_g_CX1_5977 = self.g_CX1_5977.sl();
        let mut P_6329: R<S10> = <R<S10>>::u();
        let mut b_6330: Ta<f64> = <Ta<f64>>::u();
        let mut so_6331: f64 = f64::NAN;
        let mut wl_6332: f64 = f64::NAN;
        let mut we_6333: f64 = f64::NAN;
        let mut i_6334: i64 = 0;
        let mut x_6335: f64 = f64::NAN;
        let mut y_6336: f64 = f64::NAN;
        let mut p_6337: i64 = 0;
        let mut t_6338: f64 = f64::NAN;
        let mut i_2_9167: i64 = 0;
        let mut i_3_9168: i64 = 0;
        let mut i_4_9169: i64 = 0;
        let mut i_5_9170: i64 = 0;
        let mut i_6_9171: i64 = 0;
        let mut t_3_9173: f64 = f64::NAN;
        let mut t_4_9174: f64 = f64::NAN;
        let mut t_5_9175: f64 = f64::NAN;
        let mut x_3_9177: f64 = f64::NAN;
        let mut x_4_9178: f64 = f64::NAN;
        let mut x_5_9179: f64 = f64::NAN;
        let mut x_6_9180: i64 = 0;
        let mut y_3_9182: f64 = f64::NAN;
        let mut y_4_9183: f64 = f64::NAN;
        let mut y_5_9184: f64 = f64::NAN;
        let mut y_6_9185: i64 = 0;
        P_6329 = s_6328.L_.get();
        b_6330 = s_6328.b_.get();
        so_6331 = s_6328.qso_.get();
        wl_6332 = s_6328.lean_.get();
        we_6333 = s_6328.qwe_.get();
        let _ = self.g_MT_5969.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_FR_5970.fill(0.0, f64::NAN, f64::NAN);
        let _ = self.g_WU_5984.fill(0.0, f64::NAN, f64::NAN);
        self.g_FRO_5971.set(0);;
        if (b_6330.get(6) > 0.02) {
            self.f_viaduct_901(b_6330.get(6), so_6331);
        }
        self.f_tower_897(20, 54, &self.g_SEAT_6000, b_6330.get(5), 0.0, 0.0, so_6331, 3, 0);
        if (b_6330.get(5) > 0.98) {
            if (so_6331 < 0.6) {
                self.f_merlons_899(20, (54 - 21), 4.4, 0.0);
            }
            self.f_flutes_900_0(20, (54 - 20), 6, 4.8, (1.0 - (so_6331 * 0.7)));
        }
        if (b_6330.get(5) > 0.75) {
            self.f_win_893_0(0, (20 - 1), (54 - 12), 2, 4, 1);
        }
        if (b_6330.get(5) > 0.4) {
            self.f_win_893_0(1, (20 - 1), (54 - 5), 2, 3, 1);
        }
        self.f_bridge_902(b_6330.get(4));
        self.f_tower_897(74, 22, &self.g_KEEP_5996, b_6330.get(0), (wl_6332 * 0.7), (we_6333 * 0.5), so_6331, 1, 0);
        if (b_6330.get(0) > 0.7) {
            self.f_hole_894((74 - 4), 9, 3, 4);
            self.f_hole_894(74, 9, 3, 4);
            l_g_WX_5980.seti(2, 74);;
            l_g_WY_5981.seti(2, 11);;
            l_g_WK_5982.seti(2, 1);;
            l_g_WU_5984.seti(2, 1);;
        }
        self.f_win_893_0(3, (74 - 3), 15, 2, 3, 1);
        self.f_win_893_0(4, (74 + 1), 15, 2, 3, 1);
        self.f_gem_895_0((74 - 1), 7, 2);
        self.f_gem_895_0((74 - 3), 8, 4);
        self.f_gem_895_0((74 + 2), 8, 2);
        if (b_6330.get(0) < 0.95) {
            self.f_gem_895_0(0, 0, 0);
        }
        self.f_ring_896(75, 13.5, 32, 21, 20, 1.0, 0.12, 0.0, so_6331, 1);
        i_6334 = 0;;
        'l1: while (i_6334 < 5) {
            self.f_win_893_1((5 + i_6334), ((75.0 + (13.0 * m::sin(((-0.95) + ((i_6334 as f64) * 0.46))))) - 1.0), 23, (if ((i_6334 == 0) || (i_6334 == 4)) { 1 } else { 2 }), 3, 1);
            i_6334 = i_6334 + 1;
        }
        self.f_tower_897(58, 41, &self.g_SLIM_5998, b_6330.get(2), (wl_6332 * 1.6), we_6333, so_6331, 5, 3);
        if self.f_stands_898(b_6330.get(2), 25, 10) {
            self.f_win_893_0(10, (58 - 1), (41 - 15), 1, 3, 1);
        }
        if self.f_stands_898(b_6330.get(2), 25, 16) {
            self.f_win_893_0(11, (58 - 1), (41 - 8), 1, 3, 1);
        }
        self.f_ring_896(78, 22.0, 44, 32, 24, 1.2, 0.14, 0.0, so_6331, 3);
        i_2_9167 = 0;;
        'l2: while (i_2_9167 < 7) {
            t_6338 = ((-1.12) + ((i_2_9167 as f64) * 0.37));;
            x_6335 = (78.0 + (21.6 * m::sin(t_6338)));;
            y_6336 = ((32.0 - ((8.0 * (m::sin(t_6338) + 1.0)) / 2.0)) + 2.6);;
            self.f_win_893_2((12 + i_2_9167), (x_6335 - 1.0), y_6336, (if ((i_2_9167 % 6) == 0) { 1 } else { 2 }), 3, 1);
            i_2_9167 = i_2_9167 + 1;
        }
        i_3_9168 = 0;;
        'l3: while (i_3_9168 < 9) {
            t_3_9173 = ((-1.2) + ((i_3_9168 as f64) * 0.29));;
            x_3_9177 = (78.0 + (22.0 * m::sin(t_3_9173)));;
            self.f_gem_895_1(x_3_9177, (((32.0 - ((8.0 * (m::sin(t_3_9173) + 1.0)) / 2.0)) + 8.0) + ((i32i(i_3_9168) & i32i(1)) as f64)), (if ((i_3_9168 % 3) == 0) { 3 } else { (i_3_9168 % 3) }));
            i_3_9168 = i_3_9168 + 1;
        }
        self.f_tower_897(97, 37, &self.g_BUCK_5997, b_6330.get(1), (wl_6332 * 1.1), (we_6333 * 0.6), so_6331, 7, 5);
        if (b_6330.get(1) > 0.98) {
            if (so_6331 < 0.7) {
                self.f_merlons_899(97, (37 - 25), 4.8, (wl_6332 * 1.1));
            }
            self.f_flutes_900_1((97.0 + wl_6332), (37 - 24), 6, 5, (1.0 - (so_6331 * 0.7)));
        }
        if self.f_stands_898(b_6330.get(1), 25, 8) {
            self.f_win_893_0(19, (97 - 1), (37 - 17), 2, 4, 1);
        }
        if self.f_stands_898(b_6330.get(1), 25, 15) {
            self.f_win_893_0(20, (97 - 1), (37 - 9), 2, 3, 1);
        }
        self.f_ring_896(81, 32.0, 54, 43, 33, 1.6, 0.16, 0.0, so_6331, 5);
        i_4_9169 = 0;;
        'l4: while (i_4_9169 < 9) {
            t_4_9174 = ((-1.2) + ((i_4_9169 as f64) * 0.3));;
            x_4_9178 = (81.0 + (31.6 * m::sin(t_4_9174)));;
            y_3_9182 = ((43.0 - ((10.0 * (m::sin(t_4_9174) + 1.0)) / 2.0)) + 2.4);;
            if ((m::abs((x_4_9178 - 76.0)) > 17.0) || (y_3_9182 < 37.0)) {
                self.f_win_893_2((21 + i_4_9169), (x_4_9178 - 1.0), y_3_9182, (if ((i_4_9169 == 0) || (i_4_9169 == 8)) { 1 } else { 2 }), (if ((i_4_9169 % 3) == 1) { 4 } else { 3 }), 1);
            }
            i_4_9169 = i_4_9169 + 1;
        }
        self.f_tower_897(113, 48, &self.g_LANT_5999, b_6330.get(3), (wl_6332 * 1.2), (we_6333 * 0.7), so_6331, 9, 0);
        if self.f_stands_898(b_6330.get(3), 25, 4) {
            p_6337 = (((48 - 25) + 1) + 4);;
            self.f_hole_894((113 - 1), p_6337, 2, 3);
            l_g_WX_5980.seti(30, 113);;
            l_g_WY_5981.set(30, ((p_6337 as f64) + 1.5));;
            l_g_WK_5982.seti(30, 1);;
            l_g_WU_5984.seti(30, 1);;
        }
        if self.f_stands_898(b_6330.get(3), 25, 13) {
            self.f_win_893_0(31, (113 - 1), (48 - 11), 2, 4, 1);
        }
        self.f_ring_896(84, 43.0, 56, 52, 44, 1.6, 0.1, (1.0 - b_6330.get(7)), so_6331, 4);
        i_5_9170 = 0;;
        'l5: while (i_5_9170 < 8) {
            t_5_9175 = ((-0.62) + ((i_5_9170 as f64) * 0.27));;
            x_5_9179 = (84.0 + (42.6 * m::sin(t_5_9175)));;
            y_4_9183 = ((52.0 - ((8.0 * (m::sin(t_5_9175) + 1.0)) / 2.0)) + 2.4);;
            if ((m::abs((x_5_9179 - 76.0)) > 17.0) && ((b_6330.get(7) > 0.9) || (i_5_9170 > 3))) {
                self.f_win_893_2((32 + i_5_9170), (x_5_9179 - 1.0), (y_4_9183 + ((if (b_6330.get(7) < 0.9) { 4 } else { 0 }) as f64)), 2, 3, 1);
            }
            i_5_9170 = i_5_9170 + 1;
        }
        self.f_tower_897(46, 56, &self.g_GAT_6001, (0.25 + (0.75 * b_6330.get(7))), 0.0, 0.0, so_6331, 11, 3);
        if ((b_6330.get(7) > 0.98) && (so_6331 < 0.7)) {
            self.f_merlons_899(46, 42, 3.4, 0.0);
        }
        if (b_6330.get(7) > 0.55) {
            self.f_win_893_0(43, 45, 47, 2, 3, 1);
        }
        self.f_frieze_906(b_6330.get(7));
        self.f_gate_905(b_6330.get(7), so_6331);
        self.g_FRO_5971.set(1);;
        self.f_turret_904(s_6328.e_.get(), s_6328.eq_.get());
        self.f_halo9_903(114, 127, 42, 56);
        i_6_9171 = 0;;
        'l6: while (i_6_9171 < 3) {
            self.f_pinnacle_907((if (i_6_9171 == 0) { 1 } else { (if (i_6_9171 == 1) { 0 } else { 2 }) }), s_6328.pn_.r().get((if (i_6_9171 == 0) { 1 } else { (if (i_6_9171 == 1) { 0 } else { 2 }) })), (wl_6332 * 0.8), (0.4 + (so_6331 * 0.6)));
            i_6_9171 = i_6_9171 + 1;
        }
        self.g_JARS_6031.clone().for_each(|b0_: [f64; 2], b1_: i64| { let mut q_6339: [f64; 2] = b0_; let mut n_6340: i64 = b1_;         let mut y0_6341: f64 = f64::NAN;
        y0_6341 = q_6339[1];
        y_5_9184 = (y0_6341 - 5.0);;
        'l7: while (y_5_9184 < (y0_6341 + 6.0)) {
            if (l_g_MT_5969.getif(((y_5_9184 * 128.0) + q_6339[0])) == 1) {
                break 'l7;
            }
            y_5_9184 = y_5_9184 + 1.0;
        }
        if ((y_5_9184 < (y0_6341 + 5.0)) && (m::abs((y_5_9184 - y0_6341)) < 4.0)) {
            l_g_WX_5980.set((44 + n_6340), (q_6339[0] + 0.5));;
            l_g_WY_5981.set((44 + n_6340), (y_5_9184 - 1.0));;
            l_g_WK_5982.seti((44 + n_6340), 0);;
            l_g_WU_5984.seti((44 + n_6340), 1);;
        }
 });
        self.f_order9_888();
        y_6_9185 = 0;;
        'l8: while (y_6_9185 < 64) {
            l_g_CX0_5976.seti(y_6_9185, 127);;
            l_g_CX1_5977.seti(y_6_9185, (-1));;
            x_6_9180 = 0;;
            'l9: while (x_6_9180 < 128) {
                if (l_g_MT_5969.geti(((y_6_9185 * 128) + x_6_9180)) != 0) {
                    if (x_6_9180 < l_g_CX0_5976.geti(y_6_9185)) {
                        l_g_CX0_5976.seti(y_6_9185, x_6_9180);;
                    }
                    l_g_CX1_5977.seti(y_6_9185, x_6_9180);;
                }
                x_6_9180 = x_6_9180 + 1;
            }
            y_6_9185 = y_6_9185 + 1;
        }
    }

    fn f_useModel_975(&self, s_6918: &R<S6>) {
        let mut b_6919: Ta<f64> = <Ta<f64>>::u();
        let mut key_6920: Sym = Sym(0);
        b_6919 = s_6918.b_.get();
        key_6920 = self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.cat(self.st.num((i64f(m::round((b_6919.get(0) * 23.0))) as f64)), Sym(97)), self.st.num((i64f(m::round((b_6919.get(1) * 25.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(2) * 25.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(3) * 25.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(4) * 6.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(5) * 21.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(6) * 40.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((b_6919.get(7) * 40.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((s_6918.e_.get() * 5.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((s_6918.eq_.get() * 9.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((s_6918.pn_.r().get(0) * 17.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((s_6918.pn_.r().get(1) * 22.0))) as f64))), Sym(97)), self.st.num((i64f(m::round((s_6918.pn_.r().get(2) * 12.0))) as f64))), Sym(97)), self.st.num(s_6918.qso_.get())), Sym(97)), self.st.num(s_6918.qwe_.get())), Sym(97)), self.st.num((i64f(m::round((s_6918.lean_.get() * 3.0))) as f64)));
        if ((s_6918.key_.get() == key_6920) && (self.g_GW_6029.get().same(&s_6918.clone()))) {
            return;
        }
        s_6918.key_.set(key_6920);;
        self.f_model_908(&s_6918);
        self.g_GW_6029.set(s_6918.clone());;
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: f64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / ((b_1391 as f64) - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_need_958(&self, s_6773: &R<S6>, i_6774: i64) -> f64 {
        let mut d_6775: f64 = f64::NAN;
        d_6775 = (vg(&self.g_STAND_5955.atf(s_6773.sc_.get()), i_6774) - s_6773.b_.r().get(i_6774));
        return (if (d_6775 > 0.002) { d_6775 } else { 0.0 });
    }

    fn f_repairing_959(&self, s_6776: &R<S6>) -> bool {
        let mut i_6777: i64 = 0;
        i_6777 = 0;
        'l1: while (i_6777 < 8) {
            if tr(self.f_need_958(&s_6776, i_6777)) {
                return true;
            }
            i_6777 = i_6777 + 1;
        }
        return false;
    }

    fn f_front9_961(&self, s_6786: &R<S6>) -> f64 {
        return (14.0 + (s_6786.su_.get() * 31.0));
    }

    fn f_sea_960(&self, s_6778: &R<S6>, dt_6779: f64) {
        let mut i_6780: i64 = 0;
        let mut y_6781: i64 = 0;
        let mut v_6782: f64 = f64::NAN;
        let mut rep_6783: bool = false;
        let mut calm_6784: bool = false;
        let mut wild_6785: bool = false;
        let mut i_2_9422: i64 = 0;
        let mut i_4_9424: i64 = 0;
        let mut i_5_9425: i64 = 0;
        let mut i_6_9426: i64 = 0;
        let mut i_7_9427: i64 = 0;
        let mut i_8_9428: i64 = 0;
        let mut y_3_9431: i64 = 0;
        calm_6784 = ((s_6778.sc_.get() != 6.0) && (s_6778.sc_.get() != 11.0));
        wild_6785 = ((s_6778.sc_.get() > 6.0) && (s_6778.sc_.get() < 10.0));
        if (s_6778.su_.get() < 8.4) {
            {  let t0 = s_6778.su_.get(); let t1 = (t0 + (dt_6779 * s_6778.sr_.get())); s_6778.su_.set(t1);  };
        } else {
            {  let t2 = s_6778.gap_.get(); let t3 = (t2 + dt_6779); s_6778.gap_.set(t3);  };
        }
        if (((s_6778.su_.get() >= 8.4) && (s_6778.sc_.get() == 11.0)) && (s_6778.gap_.get() > 0.4)) {
            s_6778.su_.set(1e-9);;
            s_6778.gap_.set(1e-9);;
            s_6778.sr_.set(1.5);;
            s_6778.top_.set(38.0);;
            s_6778.wsh_.set(((if tr(s_6778.pp_.get()) { 1 } else { (if (s_6778.L_.r().d[3].get() > 0.2) { 2 } else { 0 }) }) as f64));;
            s_6778.te_.set(0.0);;
            i_6780 = 0;;
            'l1: while (i_6780 < 8) {
                s_6778.tb_.r().seti(i_6780, 0);;
                i_6780 = i_6780 + 1;
            }
            i_2_9422 = 0;;
            'l2: while (i_2_9422 < 3) {
                s_6778.tp_.r().seti(i_2_9422, 0);;
                i_2_9422 = i_2_9422 + 1;
            }
        }
        if ((((s_6778.su_.get() >= 8.4) && calm_6784) && (s_6778.gap_.get() > (if self.f_repairing_959(&s_6778) { 0.1 } else { 3.4 }))) && (s_6778.ch_.get() > 3.2)) {
            rep_6783 = self.f_repairing_959(&s_6778);;
            s_6778.su_.set(1e-9);;
            s_6778.gap_.set(1e-9);;
            s_6778.sr_.set((if rep_6783 { 1.6 } else { 1.02 }));;
            s_6778.wsh_.set(((if tr(s_6778.pp_.get()) { 2 } else { 0 }) as f64));;
            s_6778.top_.set(((if rep_6783 { (-5) } else { 49 }) as f64));;
            i_4_9424 = 0;;
            'l3: while (i_4_9424 < 8) {
                { let t4 = s_6778.tb_.get(); let t5 = i_4_9424; let t6 = (if ((i_4_9424 == 4) && ((self.f_need_958(&s_6778, 3) > 0.01) || (self.f_need_958(&s_6778, 1) > 0.01))) { s_6778.b_.r().get(4) } else { m::min(m::max(s_6778.b_.r().get(i_4_9424), vg(&self.g_STAND_5955.atf(s_6778.sc_.get()), i_4_9424)), (s_6778.b_.r().get(i_4_9424) + vg(&self.g_STEP_6099, i_4_9424))) }); t4.set(t5, t6); };
                i_4_9424 = i_4_9424 + 1;
            }
            s_6778.te_.set(((if (s_6778.e_.get() > 2.9) { (if ((wild_6785 || rep_6783) || !tr(s_6778.held_.get())) { 3 } else { 0 }) } else { 3.min((i64f(m::floor((s_6778.e_.get() + 0.02))) + 1)) }) as f64));;
            s_6778.held_.set(((if (s_6778.e_.get() > 2.9) { 1 } else { 0 }) as f64));;
            i_5_9425 = 0;;
            'l4: while (i_5_9425 < 3) {
                s_6778.tp_.r().set(i_5_9425, m::min(vg(&self.g_PTOP_6103, i_5_9425), (s_6778.pn_.r().get(i_5_9425) + 0.16)));;
                i_5_9425 = i_5_9425 + 1;
            }
        }
        if (((s_6778.wsh_.get() == 2.0) && (s_6778.su_.get() < 3.0)) && (self.f_front9_961(&s_6778) >= 74.0)) {
            if (s_6778.sc_.get() == 11.0) {
                s_6778.pp_.set(1.0);;
            } else {
                if calm_6784 {
                    s_6778.pp_.set(0.0);;
                }
            }
            s_6778.wsh_.set(3.0);;
        }
        if ((s_6778.su_.get() < 8.4) && (s_6778.su_.get() > 0.7)) {
            {  let t7 = (58.0 - ((58.0 - s_6778.top_.get()) * self.f_smooth01_150_0(s_6778.su_.get(), 0.7, 3.7))); s_6778.yf_.set(t7); };
            if (s_6778.su_.get() < 3.8) {
                y_6781 = 0.max(i64f(m::ceil(s_6778.yf_.get())));;
                'l5: while (y_6781 < 64) {
                    s_6778.rw_.r().set(y_6781, m::min(0.95, (s_6778.rw_.r().get(y_6781) + (dt_6779 * 6.0))));;
                    y_6781 = y_6781 + 1;
                }
            }
        } else {
            s_6778.yf_.set((70.0 + 1e-9));;
        }
        y_3_9431 = 0;;
        'l6: while (y_3_9431 < 64) {
            s_6778.rw_.r().set(y_3_9431, m::max(1e-9, (s_6778.rw_.r().get(y_3_9431) - (dt_6779 * (if (y_3_9431 > 52) { 0.04 } else { 0.085 })))));;
            y_3_9431 = y_3_9431 + 1;
        }
        if ((calm_6784 && (s_6778.su_.get() > 3.5)) && (s_6778.su_.get() < 8.4)) {
            i_6_9426 = 0;;
            'l7: while (i_6_9426 < 8) {
                if (s_6778.tb_.r().get(i_6_9426) > s_6778.b_.r().get(i_6_9426)) {
                    s_6778.b_.r().set(i_6_9426, m::min(s_6778.tb_.r().get(i_6_9426), (s_6778.b_.r().get(i_6_9426) + (((dt_6779 * vg(&self.g_STEP_6099, i_6_9426)) * s_6778.sr_.get()) / 2.6))));;
                }
                i_6_9426 = i_6_9426 + 1;
            }
            if ((s_6778.te_.get() > s_6778.e_.get()) && !tr(s_6778.sl_.get())) {
                s_6778.e_.set(m::min(s_6778.te_.get(), (s_6778.e_.get() + ((dt_6779 * 0.55) * s_6778.sr_.get()))));;
                if (s_6778.e_.get() >= (s_6778.te_.get() - 0.000001)) {
                    s_6778.e_.set((s_6778.te_.get() + 1e-9));;
                }
            }
            i_7_9427 = 0;;
            'l8: while (i_7_9427 < 3) {
                if (s_6778.tp_.r().get(i_7_9427) > s_6778.pn_.r().get(i_7_9427)) {
                    s_6778.pn_.r().set(i_7_9427, m::min(s_6778.tp_.r().get(i_7_9427), (s_6778.pn_.r().get(i_7_9427) + ((dt_6779 * 0.06) * s_6778.sr_.get()))));;
                }
                i_7_9427 = i_7_9427 + 1;
            }
        }
        if ((((s_6778.su_.get() < 8.4) && (s_6778.su_.get() > 3.2)) && (s_6778.te_.get() == 0.0)) && (s_6778.e_.get() > 0.1)) {
            s_6778.sl_.set(1.0);;
        }
        if ((!calm_6784 && (s_6778.e_.get() > 0.02)) && (s_6778.ch_.get() > 6.0)) {
            s_6778.sl_.set(1.0);;
        }
        if tr(s_6778.sl_.get()) {
            s_6778.e_.set(m::max(0.0, (s_6778.e_.get() - (dt_6779 * 1.05))));;
            s_6778.eq_.set(m::min(1.0, (s_6778.eq_.get() + (dt_6779 * 0.42))));;
            if (s_6778.e_.get() <= 0.02) {
                s_6778.e_.set(1e-9);;
                s_6778.sl_.set(0.0);;
            }
        } else {
            if (s_6778.eq_.get() > (if calm_6784 { 0.0 } else { 0.5 })) {
                s_6778.eq_.set(m::max((if calm_6784 { 1e-9 } else { 0.5 }), (s_6778.eq_.get() - (dt_6779 * (if (s_6778.e_.get() > 0.9) { 0.12 } else { 0.03 })))));;
            }
        }
        v_6782 = (if ((s_6778.sc_.get() == 6.0) || (s_6778.sc_.get() == 11.0)) { 0.45 } else { 1.001 });;
        i_8_9428 = 0;;
        'l9: while (i_8_9428 < 3) {
            if (s_6778.pn_.r().get(i_8_9428) > v_6782) {
                s_6778.pn_.r().set(i_8_9428, m::max(v_6782, (s_6778.pn_.r().get(i_8_9428) - (dt_6779 * 0.06))));;
            }
            i_8_9428 = i_8_9428 + 1;
        }
    }

    fn f_bend_927(&self, s_6427: &R<S6>, dt_6428: f64) {
        let mut P_6429: R<S10> = <R<S10>>::u();
        P_6429 = s_6427.L_.get();
        {  let t0 = s_6427.lean_.get(); let t1 = (t0 + (((if (P_6429.d[1].get() > 0.3) { ((1.9 * P_6429.d[1].get()) * (0.75 + ((0.35 * m::sin((s_6427.t_.get() * 0.9))) * m::sin((s_6427.t_.get() * 0.37))))) } else { 0.0 }) - s_6427.lean_.get()) * (1.0 - m::exp(((-dt_6428) * 1.4))))); s_6427.lean_.set(t1);  };
        s_6427.qso_.set(((i64f(m::round((P_6429.d[4].get() * 12.0))) as f64) / 12.0));;
        {  let t2 = (((i64f(m::round((self.f_clamp_2_0((P_6429.d[1].get() - 0.15), 0, 1) * 10.0))) as f64) / 10.0) * (1.0 - P_6429.d[5].get())); s_6427.qwe_.set(t2); };
    }

    fn f_ramp_910(&self, o_6342: &Ta<f64>, a_6343: &Arr<f64>, b_6344: &Arr<f64>, c_6345: &Arr<f64>, d_6346: &Arr<f64>) {
        let mut i_6347: i64 = 0;
        let mut j_6348: i64 = 0;
        let mut t_6349: f64 = f64::NAN;
        let mut p_6350: Arr<f64> = <Arr<f64>>::u();
        let mut q_6351: Arr<f64> = <Arr<f64>>::u();
        i_6347 = 0;;
        'l1: while (i_6347 < 40) {
            t_6349 = (((i_6347 as f64) / ((40 - 1) as f64)) * 3.0);;
            if (t_6349 < 1.0) {
                p_6350 = a_6343.clone();;
                q_6351 = b_6344.clone();;
            } else {
                if (t_6349 < 2.0) {
                    p_6350 = b_6344.clone();;
                    q_6351 = c_6345.clone();;
                    t_6349 = (t_6349 - 1.0);;
                } else {
                    p_6350 = c_6345.clone();;
                    q_6351 = d_6346.clone();;
                    t_6349 = (t_6349 - 2.0);;
                }
            }
            j_6348 = 0;;
            'l2: while (j_6348 < 3) {
                o_6342.set(((i_6347 * 3) + j_6348), (p_6350.get(j_6348) + ((q_6351.get(j_6348) - p_6350.get(j_6348)) * t_6349)));;
                j_6348 = j_6348 + 1;
            }
            i_6347 = i_6347 + 1;
        }
    }

    fn f_mx_911(&self, a_6352: &Arr<f64>, b_6353: &Arr<f64>, t_6354: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_6352.get(0) + ((b_6353.get(0) - a_6352.get(0)) * t_6354)), (a_6352.get(1) + ((b_6353.get(1) - a_6352.get(1)) * t_6354)), (a_6352.get(2) + ((b_6353.get(2) - a_6352.get(2)) * t_6354))]);
    }

    fn f_hues_912(&self, s_6355: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_PL_6035 = self.g_PL_6035.sl();
        let mut n_6356: i64 = 0;
        let mut h_6357: i64 = 0;
        let mut z_6358: i64 = 0;
        let mut a_6359: f64 = f64::NAN;
        let mut r_6360: f64 = f64::NAN;
        let mut g_6361: f64 = f64::NAN;
        let mut b_6362: f64 = f64::NAN;
        let mut u_6363: [f64; 3] = <[f64; 3]>::u();
        let mut j_6364: i64 = 0;
        let mut c_6365: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6366: Arr<f64> = <Arr<f64>>::u();
        let mut li_6367: Arr<f64> = <Arr<f64>>::u();
        let mut am_6368: Arr<f64> = <Arr<f64>>::u();
        let mut c_3_9199: Arr<f64> = <Arr<f64>>::u();
        n_6356 = 0;;
        'l1: while (n_6356 < 14) {
            r_6360 = { let a_ = { let a_ = 1e-7; b_6362 = a_; a_ }; g_6361 = a_; a_ };;
            h_6357 = 0;;
            'l2: while (h_6357 < 3) {
                'c2: {
                    if (l_g_HW_6034.get(h_6357) < 0.001) {
                        break 'c2;
                    }
                    z_6358 = 0;;
                    'l3: while (z_6358 < 12) {
                        'c3: {
                            a_6359 = (s_6355.w_.r().get(z_6358) * l_g_HW_6034.get(h_6357));;
                            if (a_6359 < 0.001) {
                                break 'c3;
                            }
                            u_6363 = self.g_TB_5950.at(n_6356).at(z_6358).get(h_6357);;
                            r_6360 = (r_6360 + (u_6363[0] * a_6359));;
                            g_6361 = (g_6361 + (u_6363[1] * a_6359));;
                            b_6362 = (b_6362 + (u_6363[2] * a_6359));;
                        }
                        z_6358 = z_6358 + 1;
                    }
                }
                h_6357 = h_6357 + 1;
            }
            c_6365 = self.g_CUR_6032.get(n_6356);;
            c_6365.set(0, r_6360);;
            c_6365.set(1, g_6361);;
            c_6365.set(2, b_6362);;
            n_6356 = n_6356 + 1;
        }
        self.f_ramp_910(&self.g_RD_6037, &self.g_CUR_6032.get(11), &self.g_CUR_6032.get(10), &self.g_CUR_6032.get(9), &self.g_CUR_6032.get(8));
        c_3_9199 = self.g_CUR_6032.get(2);;
        dk_6366 = self.f_mx_911(&self.g_CUR_6032.get(11), &Arr::<f64>::of(vec![20.0, 16.0, 40.0]), 0.3);
        self.f_ramp_910(&self.g_RWt_6038, &dk_6366, &self.f_mx_911(&self.g_CUR_6032.get(11), &self.g_CUR_6032.get(10), 0.6), &self.f_mx_911(&self.g_CUR_6032.get(10), &self.g_CUR_6032.get(9), 0.4), &self.f_mx_911(&self.g_CUR_6032.get(9), &self.f_mx_911(&c_3_9199, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.35), 0.6));
        li_6367 = self.g_CUR_6032.get(13);
        am_6368 = self.g_CUR_6032.get(12);
        self.f_ramp_910(&self.g_RS_6039, &self.f_mx_911(&am_6368, &Arr::<f64>::of(vec![60.0, 90.0, 170.0]), 0.4), &self.f_mx_911(&am_6368, &li_6367, 0.12), &self.f_mx_911(&am_6368, &li_6367, 0.72), &self.f_mx_911(&li_6367, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.3 + (0.6 * l_g_HW_6034.get(0)))));
        self.f_ramp_910(&self.g_RI_6040, &self.f_mx_911(&self.g_CUR_6032.get(11), &Arr::<f64>::of(vec![40.0, 110.0, 170.0]), 0.45), &self.f_mx_911(&self.g_CUR_6032.get(10), &Arr::<f64>::of(vec![90.0, 170.0, 220.0]), 0.55), &self.f_mx_911(&self.g_CUR_6032.get(9), &Arr::<f64>::of(vec![150.0, 215.0, 240.0]), 0.55), &self.f_mx_911(&self.g_CUR_6032.get(8), &Arr::<f64>::of(vec![225.0, 250.0, 255.0]), 0.6));
        j_6364 = 0;;
        'l4: while (j_6364 < 3) {
            l_g_PL_6035.set(j_6364, (((am_6368.get(j_6364) * 0.36) + (li_6367.get(j_6364) * 0.7)) / 255.0));;
            j_6364 = j_6364 + 1;
        }
    }

    fn f_state_926(&self, k_6416: &R<S9>, c_6417: &R<S7>, o_6418: &R<S0>) -> R<S6> {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let mut s_6419: R<S6> = <R<S6>>::u();
        let mut dt_6420: f64 = f64::NAN;
        let mut sc_6421: i64 = 0;
        let mut hr_6422: i64 = 0;
        let mut i_6423: i64 = 0;
        let mut q_6424: f64 = f64::NAN;
        let mut v_6425: f64 = f64::NAN;
        let mut P_6426: R<S10> = <R<S10>>::u();
        let mut i_2_9215: i64 = 0;
        let mut i_3_9216: i64 = 0;
        let mut i_4_9217: i64 = 0;
        let mut i_5_9218: i64 = 0;
        let mut v_2_9219: i64 = 0;
        let mut v_3_9220: i64 = 0;
        let mut v_4_9221: f64 = f64::NAN;
        s_6419 = { let t0 = c_6417.st_.r().sandc_.get(); if t0.some() { t0 } else { self.f_setup_920(&c_6417, &o_6418) } };
        dt_6420 = k_6416.dt_.get();
        sc_6421 = self.f_sceneOf_917(&o_6418);
        hr_6422 = self.f_hourOf_918(&o_6418);
        s_6419.t_.set(k_6416.t_.get());;
        if ((sc_6421 as f64) != s_6419.sc_.get()) {
            if (((((s_6419.wet_.get() > 5.0) && (s_6419.sc_.get() > 4.0)) && (s_6419.sc_.get() < 9.0)) && (sc_6421 < 2)) && (hr_6422 == 0)) {
                s_6419.bow_.set(1e-9);;
            } else {
                if (sc_6421 > 1) {
                    s_6419.bow_.set((if (s_6419.bow_.get() > 5.0) { 90.0 } else { (-1.5) }));;
                }
            }
            s_6419.sc_.set((sc_6421 as f64));;
            s_6419.ch_.set(1e-9);;
        }
        if ((hr_6422 as f64) != s_6419.hr_.get()) {
            s_6419.hr_.set((hr_6422 as f64));;
            s_6419.hc_.set(1e-9);;
        }
        {  let t1 = s_6419.ch_.get(); let t2 = (t1 + dt_6420); s_6419.ch_.set(t2);  };
        {  let t3 = s_6419.hc_.get(); let t4 = (t3 + dt_6420); s_6419.hc_.set(t4);  };
        s_6419.wet_.set((if ((sc_6421 > 4) && (sc_6421 < 9)) { m::min(20.0, (s_6419.wet_.get() + dt_6420)) } else { m::max(0.0, (s_6419.wet_.get() - (dt_6420 * 0.6))) }));;
        q_6424 = (1.0 - m::exp(((-dt_6420) * 0.5)));;
        i_6423 = 0;;
        'l1: while (i_6423 < 12) {
            { let t5 = s_6419.w0_.get(); let t6 = i_6423; let t7 = t5.get(t6); let t8 = (t7 + ((((if (i_6423 == sc_6421) { 1 } else { 0 }) as f64) - s_6419.w0_.r().get(i_6423)) * q_6424)); t5.set(t6, t8);  };
            { let t9 = s_6419.w_.get(); let t10 = i_6423; let t11 = t9.get(t10); let t12 = (t11 + ((s_6419.w0_.r().get(i_6423) - s_6419.w_.r().get(i_6423)) * q_6424)); t9.set(t10, t12);  };
            i_6423 = i_6423 + 1;
        }
        i_2_9215 = 0;;
        'l2: while (i_2_9215 < 3) {
            { let t13 = s_6419.h0_.get(); let t14 = i_2_9215; let t15 = t13.get(t14); let t16 = (t15 + ((((if (i_2_9215 == hr_6422) { 1 } else { 0 }) as f64) - s_6419.h0_.r().get(i_2_9215)) * q_6424)); t13.set(t14, t16);  };
            { let t17 = s_6419.h_.get(); let t18 = i_2_9215; let t19 = t17.get(t18); let t20 = (t19 + ((s_6419.h0_.r().get(i_2_9215) - s_6419.h_.r().get(i_2_9215)) * q_6424)); t17.set(t18, t20);  };
            l_g_HW_6034.set(i_2_9215, s_6419.h_.r().get(i_2_9215));;
            i_2_9215 = i_2_9215 + 1;
        }
        self.f_levels_923(&s_6419, dt_6420);
        P_6426 = s_6419.L_.get();;
        {  let t21 = s_6419.wv_.get(); let t22 = (t21 + (dt_6420 * (0.5 + (0.5 * P_6426.d[0].get())))); s_6419.wv_.set(t22);  };
        {  let t23 = s_6419.dr_.get(); let t24 = (t23 + (dt_6420 * (0.8 + (4.0 * P_6426.d[1].get())))); s_6419.dr_.set(t24);  };
        {  let t25 = s_6419.rp_.get(); let t26 = (t25 + (dt_6420 * (50.0 + (26.0 * P_6426.d[2].get())))); s_6419.rp_.set(t26);  };
        {  let t27 = s_6419.fp_.get(); let t28 = (t27 + (dt_6420 * (6.5 + (5.0 * P_6426.d[1].get())))); s_6419.fp_.set(t28);  };
        if (s_6419.bow_.get() >= 0.0) {
            {  let t29 = s_6419.bow_.get(); let t30 = (t29 + dt_6420); s_6419.bow_.set(t30);  };
            if (s_6419.bow_.get() > 100.0) {
                s_6419.bow_.set((-1.5));;
            }
        }
        v_6425 = self.f_lampOn_919(&s_6419);;
        if (m::min(s_6419.ch_.get(), s_6419.hc_.get()) > 2.5) {
            {  let t31 = s_6419.lamp_.get(); let t32 = (t31 + self.f_clamp_2_1((v_6425 - s_6419.lamp_.get()), ((-dt_6420) / 5.0), (dt_6420 / 9.0))); s_6419.lamp_.set(t32);  };
        }
        v_2_9219 = self.f_dryOf_922(&s_6419);;
        {  let t33 = s_6419.dry_.get(); let t34 = (t33 + self.f_clamp_2_1(((v_2_9219 as f64) - s_6419.dry_.get()), ((-dt_6420) / 3.0), (dt_6420 / 6.0))); s_6419.dry_.set(t34);  };
        i_3_9216 = 0;;
        'l3: while (i_3_9216 < 64) {
            v_3_9220 = self.f_lit_925(&s_6419, i_3_9216);;
            { let t35 = s_6419.cb_.get(); let t36 = i_3_9216; let t37 = t35.get(t36); let t38 = (t37 + self.f_clamp_2_1(((v_3_9220 as f64) - s_6419.cb_.r().get(i_3_9216)), ((-dt_6420) * 1.6), (dt_6420 * 1.1))); t35.set(t36, t38);  };
            i_3_9216 = i_3_9216 + 1;
        }
        if tr(s_6419.fresh_.get()) {
            s_6419.fresh_.set(0.0);;
            self.g_GW_6029.set(<R<S6>>::u());;
            self.f_useModel_975(&s_6419);
            i_4_9217 = 0;;
            'l4: while (i_4_9217 < 64) {
                { let t39 = s_6419.cb_.get(); let t40 = i_4_9217; let t41 = self.f_lit_925(&s_6419, i_4_9217); t39.seti(t40, t41); };
                i_4_9217 = i_4_9217 + 1;
            }
        }
        i_5_9218 = 0;;
        'l5: while (i_5_9218 < 64) {
            v_4_9221 = (if (P_6426.d[1].get() > 0.3) { (1.0 - ((0.62 * self.f_smooth01_150_1(P_6426.d[1].get(), 0.3, 1)) * self.f_smooth01_150_0(m::sin((((s_6419.t_.get() * 1.1) - (l_g_WX_5980.get(i_5_9218) * 0.05)) - 2.2)), 0.1, 0.8))) } else { 1.0 });;
            s_6419.cg_.r().set(i_5_9218, (s_6419.cb_.r().get(i_5_9218) * v_4_9221));;
            i_5_9218 = i_5_9218 + 1;
        }
        self.f_sea_960(&s_6419, dt_6420);
        self.f_bend_927(&s_6419, dt_6420);
        self.f_hues_912(&s_6419);
        return s_6419.clone();
    }

    fn f_skyFill_928(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6430: i64 = 0;
        let mut x_6431: i64 = 0;
        let mut i_6432: i64 = 0;
        let mut f_6433: f64 = f64::NAN;
        let mut A_6434: Arr<f64> = <Arr<f64>>::u();
        let mut B_6435: Arr<f64> = <Arr<f64>>::u();
        let mut r_6436: f64 = f64::NAN;
        let mut g_6437: f64 = f64::NAN;
        let mut b_6438: f64 = f64::NAN;
        y_6430 = 0;;
        'l1: while (y_6430 < 47) {
            f_6433 = (((i64f(m::floor((m::min(1.0, ((0.max((y_6430 - 1)) as f64) / 43.0)) * 13.0))) as f64) / 13.0) * 2.0);;
            if (f_6433 < 1.0) {
                A_6434 = self.g_CUR_6032.get(0);;
                B_6435 = self.g_CUR_6032.get(1);;
            } else {
                A_6434 = self.g_CUR_6032.get(1);;
                B_6435 = self.g_CUR_6032.get(2);;
                f_6433 = (f_6433 - 1.0);;
            }
            r_6436 = (A_6434.get(0) + ((B_6435.get(0) - A_6434.get(0)) * f_6433));;
            g_6437 = (A_6434.get(1) + ((B_6435.get(1) - A_6434.get(1)) * f_6433));;
            b_6438 = (A_6434.get(2) + ((B_6435.get(2) - A_6434.get(2)) * f_6433));;
            i_6432 = ((y_6430 * 128) * 3);;
            x_6431 = 0;;
            'l2: while (x_6431 < 128) {
                l_g_fb_5.set(i_6432, r_6436);;
                l_g_fb_5.set((i_6432 + 1), g_6437);;
                l_g_fb_5.set((i_6432 + 2), b_6438);;
                x_6431 = x_6431 + 1; i_6432 = (i_6432 + 3);;
            }
            y_6430 = y_6430 + 1;
        }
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

    fn f_make_595(&self, c_3781: &R<S17>) -> R<S11> {
        let mut f_3782: R<S11> = <R<S11>>::u();
        f_3782 = R::new(S11 { m_: JC::new(<R<S18>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(139)) { 1.0 } else { (if (c_3781.size_.get() == Sym(138)) { 0.66 } else { (if (c_3781.size_.get() == Sym(140)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8118: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_8118 = (K_3787 - 1);;
        'l2: while (i_2_8118 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_8118) * ((i_2_8118 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_8118);;
            o_3799.set(i_2_8118, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_8118 = i_2_8118 - 1;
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
        L_3786 = { let t0 = only_3785; if t0.some() { t0 } else { Sym(141) } };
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
        let mut j_2_8102: i64 = 0;
        let mut f_2_8103: f64 = f64::NAN;
        let mut g_2_8104: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_8103 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_8104 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8102 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_8103)) + (l_g_NZ_3707.get((a_3749 + j_2_8102)) * f_2_8103)) * (1.0 - g_2_8104)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_8103)) + (l_g_NZ_3707.get((b_3750 + j_2_8102)) * f_2_8103)) * g_2_8104));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S11>) {
        let mut k_3801: R<S2> = <R<S2>>::u();
        let mut M_3802: R<S1> = <R<S1>>::u();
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
        let mut m_3828: R<S18> = <R<S18>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_8121: i64 = 0;
        let mut y_3_8122: i64 = 0;
        let mut y_4_8123: i64 = 0;
        let mut y_5_8124: i64 = 0;
        let mut y_6_8125: i64 = 0;
        let mut x_3_8127: i64 = 0;
        let mut x_4_8128: i64 = 0;
        let mut x_5_8129: i64 = 0;
        let mut d_3_8131: f64 = f64::NAN;
        let mut c_3_8133: i64 = 0;
        let mut c_4_8134: i64 = 0;
        let mut c_5_8135: i64 = 0;
        let mut b_3_8137: f64 = f64::NAN;
        let mut a_3_8139: f64 = f64::NAN;
        let mut a_4_8140: f64 = f64::NAN;
        let mut i_3_8142: i64 = 0;
        let mut i_4_8143: i64 = 0;
        let mut i_5_8144: i64 = 0;
        let mut p_3_8146: i64 = 0;
        let mut p_4_8147: f64 = f64::NAN;
        let mut j_3_8149: i64 = 0;
        let mut j_4_8150: i64 = 0;
        let mut q_3_8152: i64 = 0;
        let mut q_4_8153: f64 = f64::NAN;
        let mut g_3_8155: i64 = 0;
        let mut g_4_8156: f64 = f64::NAN;
        let mut g_5_8157: f64 = f64::NAN;
        let mut g_6_8158: f64 = f64::NAN;
        let mut g_7_8159: f64 = f64::NAN;
        let mut g_8_8160: f64 = f64::NAN;
        let mut e_3_8162: f64 = f64::NAN;
        let mut e_4_8163: R<S19> = <R<S19>>::u();
        let mut hi_3_8166: f64 = f64::NAN;
        let mut lo_3_8168: f64 = f64::NAN;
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
                g_3_8155 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_8155, (a_3817 / d_3820));;
                    H_3826.set(g_3_8155, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_8155, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_8162 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_8162 > 1.01) {
            i_3_8142 = 0;;
            'l5: while (i_3_8142 < A_3825.len()) {
                { let t0 = i_3_8142; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_8142) - 0.45) * e_3_8162)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_8142; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_8142) - 0.4) * e_3_8162)), 0, 1); U_3827.set(t2, t3); };
                i_3_8142 = i_3_8142 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S18 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S19>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_8127 = 0;;
        'l6: while (x_3_8127 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_8127; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_8127; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8121 = 0;;
            'l7: while (y_2_8121 < h_3810) {
                if (A_3825.get(((((y_2_8121 + 1) * s_3811) + x_3_8127) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_8127) < 0) {
                        m_3828.ty_.r().seti(x_3_8127, y_2_8121);;
                    }
                    m_3828.by_.r().seti(x_3_8127, y_2_8121);;
                }
                y_2_8121 = y_2_8121 + 1;
            }
            x_3_8127 = x_3_8127 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S19>>::of(vec![]));;
        i_4_8143 = 0;;
        'l8: while (i_4_8143 < 2) {
            c_3_8133 = 0;; y_3_8122 = 1;;
            'l9: while (y_3_8122 <= h_3810) {
                if (A_3825.get(((y_3_8122 * s_3811) + (if (i_4_8143 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_8133 = c_3_8133 + 1;
                }
                y_3_8122 = y_3_8122 + 1;
            }
            q_3_8152 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_8143; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_8133 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_8133 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8163 = R::new(S19 { p_: JC::new(Ta::<i32>::new(((q_3_8152 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8152 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8152 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8152 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_8163.clone());
            d_3_8131 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_8143 * 40) as f64));;
            x_4_8128 = 0;;
            'l10: while (x_4_8128 < q_3_8152) {
                u_3806 = (((x_4_8128 as f64) + 0.5) / (q_3_8152 as f64));;
                j_3_8149 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_8128 as f64) * 1.35)))));;
                if (i_4_8143 != 0) {
                    j_3_8149 = ((w_3809 - 1) - j_3_8149);;
                }
                g_4_8156 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_8139 = self.f_cl_590_1((m::pow(g_4_8156, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_8128 as f64) * 0.17) / sx_3807) + d_3_8131), 3.0) * 2.0) + self.f_nz_591(((((x_4_8128 as f64) * 0.45) / sx_3807) + d_3_8131), 9.0))))), 0.05, 1);;
                a_4_8140 = (1.0 - ((1.0 - a_3_8139) * m::min(1.0, ((x_4_8128 as f64) / 3.0))));;
                b_3_8137 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_8128 as f64) * 0.09) / sx_3807) + d_3_8131), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_8123 = (h_3810 - 1);;
                'l11: while (y_4_8123 >= 0) {
                    if (A_3825.get(((((y_4_8123 + 1) * s_3811) + j_3_8149) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_8123 as f64);;
                        }
                        lo_3830 = (y_4_8123 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_8123 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_8123 = y_4_8123 - 1;
                }
                if ((x_4_8128 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_8128 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_8163.m_.r().set(x_4_8128, (0.85 * m::min(1.0, (((x_4_8128 + 1) as f64) / 4.0))));;
                y_5_8124 = 0;;
                'l12: while (y_5_8124 < h_3810) {
                    'c12: {
                        g_5_8157 = (b_3_8137 + ((((y_5_8124 as f64) + 0.5) - b_3_8137) / (if ((y_5_8124 as f64) < b_3_8137) { a_4_8140 } else { (0.2 + (0.8 * a_4_8140)) })));;
                        p_3_8146 = i64f(m::floor(g_5_8157));;
                        if (((p_3_8146 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_8146 > (-5))) {
                            p_3_8146 = 0;;
                        }
                        c_4_8134 = ((y_5_8124 * q_3_8152) + x_4_8128);;
                        if ((p_3_8146 < 0) || (p_3_8146 >= h_3810)) {
                            e_4_8163.k_.r().seti(c_4_8134, 0);;
                            break 'c12;
                        }
                        e_4_8163.p_.r().seti(c_4_8134, ((p_3_8146 * w_3809) + j_3_8149));;
                        g_6_8158 = ((0.5 + (self.f_nz_591((((((x_4_8128 as f64) * 0.1) / sx_3807) + ((y_5_8124 as f64) * 0.05)) + d_3_8131), ((((y_5_8124 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8128 as f64) * 0.31) / sx_3807) + d_3_8131), ((((y_5_8124 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_8163.k_.get(); let t15 = c_4_8134; let t16 = self.f_cl_590_0((((g_6_8158 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8146 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_8163.k_.get(); let t18 = c_4_8134; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8128 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8159 = self.f_cl_590_0((((p_3_8146 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_8163.v_.get(); let t22 = c_4_8134; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8159)) + (0.4 * self.f_nz_591(((((x_4_8128 as f64) * 0.13) / sx_3807) + d_3_8131), ((((y_5_8124 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_8143 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8124 = y_5_8124 + 1;
                }
                x_4_8128 = x_4_8128 + 1;
            }
            i_4_8143 = i_4_8143 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_8144 = 0;;
        'l13: while (i_5_8144 < 2) {
            if !tr(m_3828.L_.r().get(i_5_8144)) {
                y_6_8125 = 0;;
                'l14: while (y_6_8125 < h_3810) {
                    'c14: {
                        x_5_8129 = 0;;
                        'l15: while ((x_5_8129 < w_3809) && (A_3825.get((((y_6_8125 + 1) * s_3811) + (if (i_5_8144 != 0) { (w_3809 - x_5_8129) } else { (x_5_8129 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_8125 * w_3809) + (if (i_5_8144 != 0) { ((w_3809 - 1) - x_5_8129) } else { x_5_8129 })), 1);;
                            x_5_8129 = x_5_8129 + 1;
                        }
                        if (x_5_8129 >= w_3809) {
                            break 'c14;
                        }
                        j_4_8150 = 0;;
                        'l16: while ((j_4_8150 < 26) && ((x_5_8129 + j_4_8150) < w_3809)) {
                            c_5_8135 = (if (i_5_8144 != 0) { (((w_3809 - 1) - x_5_8129) - j_4_8150) } else { (x_5_8129 + j_4_8150) });;
                            g_8_8160 = ((0.45 + (self.f_nz_591(((((c_5_8135 as f64) * 0.09) / sx_3807) + ((i_5_8144 * 40) as f64)), ((((y_6_8125 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8135 as f64) * 0.3) / sx_3807), ((((y_6_8125 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_8125 * w_3809) + c_5_8135); let t26 = m::max(m_3828.F_.r().get(((y_6_8125 * w_3809) + c_5_8135)), (1.0 - self.f_cl_590_0((((j_4_8150 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_8160, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8125 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_8135 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_8125 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8150 = j_4_8150 + 1;
                        }
                    }
                    y_6_8125 = y_6_8125 + 1;
                }
            }
            i_5_8144 = i_5_8144 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_8147 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_8153 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_8147) + (((v3_3805 - 0.5) * q_4_8153) * 0.4)));;
        lo_3_8168 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_8166 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_8168 = { let a_ = f_3800.rest_.get(); hi_3_8166 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_8168, hi_3_8166))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S11>, w_3835: f64, t_3836: f64) -> R<S11> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S18> = <R<S18>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_8169: f64 = f64::NAN;
        let mut p_2_8170: i64 = 0;
        let mut p_3_8171: f64 = f64::NAN;
        let mut p_4_8172: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8173: i64 = 0;
        let mut a_3_8174: f64 = f64::NAN;
        let mut u_2_8175: f64 = f64::NAN;
        let mut u_3_8176: f64 = f64::NAN;
        let mut u_4_8177: f64 = f64::NAN;
        let mut i_3_8179: i64 = 0;
        let mut k_3_8181: f64 = f64::NAN;
        let mut k_4_8182: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8169 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_8169 < 0.004) {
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
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8169) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_8169);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_8169);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_8169 < 0.004)) {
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
        if ((w_2_8169 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_8169 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_8173 = 0;;
            'l1: while (a_2_8173 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_8173 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_8170 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_8170 > 0) && ((p_2_8170 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_8170) - m_3842.ty_.r().geti(p_2_8170)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8173 = a_2_8173 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_8171 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_8171) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_8171) as f64)) + (((m_3842.by_.r().getif(p_3_8171) - m_3842.ty_.r().getif(p_3_8171)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_8174 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_8172 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_8172 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8179 = 0;;
            'l2: while (i_3_8179 < p_4_8172.len()) {
                'c2: {
                    u_2_8175 = (f_3834.ub_.get() - p_4_8172.at(i_3_8179)[0]);;
                    if (u_2_8175 < 0.0) {
                        break 'c2;
                    }
                    u_3_8176 = ((if (u_2_8175 < 0.07) { (u_2_8175 / 0.07) } else { m::exp(((-(u_2_8175 - 0.07)) * 4.2)) }) * p_4_8172.at(i_3_8179)[1]);;
                    if (u_3_8176 >= a_3_8174) {
                        a_3_8174 = u_3_8176;;
                        {  let t16 = ((if (((i_3_8179 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_8179) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_8179 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_8179 = i_3_8179 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_8177 = ((f_3834.ub_.get() - p_4_8172.at(1)[0]) - 0.03);;
                k_3_8181 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_8177 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_8177 < k_3_8181) { 1.0 } else { m::exp(((-(u_4_8177 - k_3_8181)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8182 = (self.f_cl_590_0(((w_2_8169 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_8174 < 0.02) { 1e-9 } else { (a_3_8174 * k_4_8182) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8182)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_bl_913_0(&self, i_6369: i64, r_6370: f64, g_6371: f64, b_6372: f64, a_6373: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6369; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6370 - (l_g_fb_5.geti(i_6369) as f64)) * a_6373)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6369 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6371 - (l_g_fb_5.geti((i_6369 + 1)) as f64)) * a_6373)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6369 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6372 - (l_g_fb_5.geti((i_6369 + 2)) as f64)) * a_6373)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_dot_914_0(&self, x_6374: i64, y_6375: i64, c_6376: [f64; 3], a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = x_6374;;
        y_2_9201 = y_6375;;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376[0], c_6376[1], c_6376[2], (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_glow_916_0(&self, X_6380: f64, Y_6381: i64, R_6382: i64, c_6383: &Arr<f64>, a_6384: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6385: i64 = 0;
        let mut y_6386: i64 = 0;
        let mut d_6387: f64 = f64::NAN;
        let mut i_6388: i64 = 0;
        let mut x0_6389: i64 = 0;
        let mut x1_6390: f64 = f64::NAN;
        let mut y1_6391: i64 = 0;
        let mut R2_6392: i64 = 0;
        let mut d_2_9203: f64 = f64::NAN;
        if (a_6384 < 0.01) {
            return;
        }
        x0_6389 = 0.max(i64f(m::ceil((X_6380 - (R_6382 as f64)))));
        x1_6390 = m::min(127.0, (X_6380 + (R_6382 as f64)));
        y1_6391 = 63.min((Y_6381 + R_6382));
        R2_6392 = (R_6382 * R_6382);
        y_6386 = 0.max((Y_6381 - R_6382));;
        'l1: while (y_6386 <= y1_6391) {
            x_6385 = x0_6389;;
            'l2: while ((x_6385 as f64) <= x1_6390) {
                d_6387 = (1.0 - (((((x_6385 as f64) - X_6380) * ((x_6385 as f64) - X_6380)) + (((y_6386 - Y_6381) * (y_6386 - Y_6381)) as f64)) / (R2_6392 as f64)));;
                if (d_6387 > 0.0) {
                    d_2_9203 = ((d_6387 * d_6387) * a_6384);;
                    i_6388 = (((y_6386 * 128) + x_6385) * 3);;
                    { let t0 = i_6388; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6383.get(0) - (l_g_fb_5.geti(i_6388) as f64)) * d_2_9203)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6388 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6383.get(1) - (l_g_fb_5.geti((i_6388 + 1)) as f64)) * d_2_9203)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6388 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6383.get(2) - (l_g_fb_5.geti((i_6388 + 2)) as f64)) * d_2_9203)); l_g_fb_5.set(t6, t8);  };
                }
                x_6385 = x_6385 + 1;
            }
            y_6386 = y_6386 + 1;
        }
    }

    fn f_glow_916_1(&self, X_6380: f64, Y_6381: i64, R_6382: i64, c_6383: [f64; 3], a_6384: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6385: i64 = 0;
        let mut y_6386: i64 = 0;
        let mut d_6387: f64 = f64::NAN;
        let mut i_6388: i64 = 0;
        let mut x0_6389: i64 = 0;
        let mut x1_6390: f64 = f64::NAN;
        let mut y1_6391: i64 = 0;
        let mut R2_6392: i64 = 0;
        let mut d_2_9203: f64 = f64::NAN;
        if (a_6384 < 0.01) {
            return;
        }
        x0_6389 = 0.max(i64f(m::ceil((X_6380 - (R_6382 as f64)))));
        x1_6390 = m::min(127.0, (X_6380 + (R_6382 as f64)));
        y1_6391 = 63.min((Y_6381 + R_6382));
        R2_6392 = (R_6382 * R_6382);
        y_6386 = 0.max((Y_6381 - R_6382));;
        'l1: while (y_6386 <= y1_6391) {
            x_6385 = x0_6389;;
            'l2: while ((x_6385 as f64) <= x1_6390) {
                d_6387 = (1.0 - (((((x_6385 as f64) - X_6380) * ((x_6385 as f64) - X_6380)) + (((y_6386 - Y_6381) * (y_6386 - Y_6381)) as f64)) / (R2_6392 as f64)));;
                if (d_6387 > 0.0) {
                    d_2_9203 = ((d_6387 * d_6387) * a_6384);;
                    i_6388 = (((y_6386 * 128) + x_6385) * 3);;
                    { let t0 = i_6388; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6383[0] - (l_g_fb_5.geti(i_6388) as f64)) * d_2_9203)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6388 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6383[1] - (l_g_fb_5.geti((i_6388 + 1)) as f64)) * d_2_9203)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6388 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6383[2] - (l_g_fb_5.geti((i_6388 + 2)) as f64)) * d_2_9203)); l_g_fb_5.set(t6, t8);  };
                }
                x_6385 = x_6385 + 1;
            }
            y_6386 = y_6386 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_smooth01_150_3(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_span_616_0(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: [f64; 3], a_4155: f64) {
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

    fn f_px_617(&self, x_4161: i64, y_4162: i64, c_4163: [f64; 3], a_4164: f64) {
        let mut c_4163 = c_4163;
        let mut a_4164 = a_4164;
        let mut x_2_8289: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8289 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8289 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8289 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8289 as f64), ((x_2_8289 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), c_4163, a_4164);
    }

    fn f_ell_638_0(&self, cx_4295: f64, cy_4296: f64, rx_4297: f64, ry_4298: f64, col_4299: [f64; 3], a_4300: f64) {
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
        let mut col_2_8319: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_8320: f64 = f64::NAN;
        a_2_8320 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_8319 = self.f_C_1(col_4299);;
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
                    self.f_px_617(x_4302, y_4303, col_2_8319, (if (d_4310 >= 1.0) { a_2_8320 } else { (d_4310 * a_2_8320) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_glow_916_2(&self, X_6380: i64, Y_6381: f64, R_6382: i64, c_6383: [f64; 3], a_6384: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6385: i64 = 0;
        let mut y_6386: i64 = 0;
        let mut d_6387: f64 = f64::NAN;
        let mut i_6388: i64 = 0;
        let mut x0_6389: i64 = 0;
        let mut x1_6390: i64 = 0;
        let mut y1_6391: f64 = f64::NAN;
        let mut R2_6392: i64 = 0;
        let mut d_2_9203: f64 = f64::NAN;
        if (a_6384 < 0.01) {
            return;
        }
        x0_6389 = 0.max((X_6380 - R_6382));
        x1_6390 = 127.min((X_6380 + R_6382));
        y1_6391 = m::min(63.0, (Y_6381 + (R_6382 as f64)));
        R2_6392 = (R_6382 * R_6382);
        y_6386 = 0.max(i64f(m::ceil((Y_6381 - (R_6382 as f64)))));;
        'l1: while ((y_6386 as f64) <= y1_6391) {
            x_6385 = x0_6389;;
            'l2: while (x_6385 <= x1_6390) {
                d_6387 = (1.0 - (((((x_6385 - X_6380) * (x_6385 - X_6380)) as f64) + (((y_6386 as f64) - Y_6381) * ((y_6386 as f64) - Y_6381))) / (R2_6392 as f64)));;
                if (d_6387 > 0.0) {
                    d_2_9203 = ((d_6387 * d_6387) * a_6384);;
                    i_6388 = (((y_6386 * 128) + x_6385) * 3);;
                    { let t0 = i_6388; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((c_6383[0] - (l_g_fb_5.geti(i_6388) as f64)) * d_2_9203)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6388 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((c_6383[1] - (l_g_fb_5.geti((i_6388 + 1)) as f64)) * d_2_9203)); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6388 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((c_6383[2] - (l_g_fb_5.geti((i_6388 + 2)) as f64)) * d_2_9203)); l_g_fb_5.set(t6, t8);  };
                }
                x_6385 = x_6385 + 1;
            }
            y_6386 = y_6386 + 1;
        }
    }

    fn f_ell_638_1(&self, cx_4295: i64, cy_4296: f64, rx_4297: i64, ry_4298: i64, col_4299: [f64; 3], a_4300: f64) {
        let mut m_4301: i64 = 0;
        let mut x_4302: i64 = 0;
        let mut y_4303: i64 = 0;
        let mut x0_4304: i64 = 0;
        let mut x1_4305: i64 = 0;
        let mut y0_4306: i64 = 0;
        let mut y1_4307: i64 = 0;
        let mut u_4308: f64 = f64::NAN;
        let mut v_4309: f64 = f64::NAN;
        let mut d_4310: f64 = f64::NAN;
        let mut col_2_8319: [f64; 3] = <[f64; 3]>::u();
        let mut a_2_8320: f64 = f64::NAN;
        a_2_8320 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_8319 = self.f_C_1(col_4299);;
        m_4301 = rx_4297.min(ry_4298);
        x0_4304 = ((cx_4295 - rx_4297) - 1);
        x1_4305 = ((cx_4295 + rx_4297) + 1);
        y0_4306 = i64f(m::floor(((cy_4296 - (ry_4298 as f64)) - 1.0)));
        y1_4307 = i64f(m::ceil(((cy_4296 + (ry_4298 as f64)) + 1.0)));
        y_4303 = y0_4306;;
        'l1: while (y_4303 <= y1_4307) {
            x_4302 = x0_4304;;
            'l2: while (x_4302 <= x1_4305) {
                u_4308 = ((((x_4302 as f64) + 0.5) - (cx_4295 as f64)) / (rx_4297 as f64));
                v_4309 = ((((y_4303 as f64) + 0.5) - cy_4296) / (ry_4298 as f64));
                d_4310 = (((1.0 - m::sqrt(((u_4308 * u_4308) + (v_4309 * v_4309)))) * (m_4301 as f64)) + 0.5);
                if (d_4310 > 0.0) {
                    self.f_px_617(x_4302, y_4303, col_2_8319, (if (d_4310 >= 1.0) { a_2_8320 } else { (d_4310 * a_2_8320) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_dot_914_1(&self, x_6374: f64, y_6375: f64, c_6376: [f64; 3], a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = i64f(m::floor(x_6374));;
        y_2_9201 = i64f(m::floor(y_6375));;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376[0], c_6376[1], c_6376[2], (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_dot_914_2(&self, x_6374: i64, y_6375: f64, c_6376: [f64; 3], a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = x_6374;;
        y_2_9201 = i64f(m::floor(y_6375));;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376[0], c_6376[1], c_6376[2], (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_heavens_929(&self, s_6439: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let mut P_6440: R<S10> = <R<S10>>::u();
        let mut op_6441: f64 = f64::NAN;
        let mut i_6442: i64 = 0;
        let mut x_6443: i64 = 0;
        let mut y_6444: i64 = 0;
        let mut a_6445: f64 = f64::NAN;
        let mut su_6446: f64 = f64::NAN;
        let mut y_3_9233: f64 = f64::NAN;
        let mut y_4_9234: f64 = f64::NAN;
        let mut a_2_9235: f64 = f64::NAN;
        let mut a_4_9237: f64 = f64::NAN;
        P_6440 = s_6439.L_.get();
        op_6441 = self.f_clamp_2_0(((((1.0 - (P_6440.d[7].get() * 1.3)) - P_6440.d[8].get()) - P_6440.d[9].get()) - (P_6440.d[6].get() * 0.7)), 0, 1);
        su_6446 = self.f_clamp_2_0((((1.0 - (m::max(0.0, (P_6440.d[7].get() - 0.3)) * 2.3)) - (P_6440.d[9].get() * 0.8)) - P_6440.d[8].get()), 0, 1);
        s_6439.sun_.set(su_6446);;
        if ((l_g_HW_6034.get(2) > 0.3) && (op_6441 > 0.05)) {
            i_6442 = 0;;
            'l1: while (i_6442 < 46) {
                'c1: {
                    x_6443 = i64f(m::floor((self.f_hsh_622_0((((i_6442 as f64) * 3.3) + 5.0)) * 127.0)));;
                    y_6444 = i64f(m::floor((self.f_hsh_622_0((((i_6442 as f64) * 8.1) + 2.0)) * 38.0)));;
                    if (((x_6443 - 38).abs() < 7) && ((y_6444 - 21).abs() < 7)) {
                        break 'c1;
                    }
                    self.f_dot_914_0(x_6443, y_6444, [220.0, 230.0, 255.0], (((op_6441 * self.f_smooth01_150_1(l_g_HW_6034.get(2), 0.3, 1)) * (0.3 + (0.5 * self.f_hsh_622_0(((i_6442 as f64) * 1.9))))) * (if ((x_6443 < 62) && (y_6444 < 18)) { 0.6 } else { 1.0 })));
                }
                i_6442 = i_6442 + 1;
            }
        }
        if (l_g_HW_6034.get(1) > 0.02) {
            a_6445 = ((l_g_HW_6034.get(1) * (0.3 + (0.7 * su_6446))) * (1.0 - (0.6 * P_6440.d[8].get())));;
            self.f_glow_916_0(35.5, 45, 38, &self.g_CUR_6032.get(2), (0.55 * a_6445));
            self.f_glow_916_1(35.5, 44, 21, [255.0, 236.0, 180.0], ((0.75 * a_6445) * su_6446));
            y_3_9233 = ((42.0 - (60.0 * self.f_smooth01_150_2(l_g_HW_6034.get(0), 0, 1))) + (16.0 * self.f_smooth01_150_3(l_g_HW_6034.get(2), 0, 0.7)));;
            a_2_9235 = (su_6446 * m::min(1.0, (l_g_HW_6034.get(1) * 8.0)));;
            if (a_2_9235 > 0.03) {
                self.f_ell_638_0(35.5, y_3_9233, 5.4, 5.4, [255.0, 248.0, 212.0], a_2_9235);
            }
        }
        if (l_g_HW_6034.get(2) > 0.02) {
            y_4_9234 = (21.0 + (34.0 * (1.0 - self.f_smooth01_150_3(l_g_HW_6034.get(2), 0, 0.95))));;
            a_4_9237 = ((su_6446 * self.f_smooth01_150_0(l_g_HW_6034.get(2), 0.1, 0.6)) * (1.0 - P_6440.d[6].get()));;
            if (a_4_9237 > 0.03) {
                self.f_glow_916_2(38, y_4_9234, 16, [190.0, 214.0, 255.0], (0.5 * a_4_9237));
                self.f_ell_638_1(38, y_4_9234, 4, 4, [248.0, 248.0, 236.0], a_4_9237);
                self.f_dot_914_1((38.0 - 1.5), (y_4_9234 - 1.0), [206.0, 214.0, 226.0], a_4_9237);
                self.f_dot_914_2((38 + 1), (y_4_9234 + 1.0), [212.0, 220.0, 232.0], a_4_9237);
                self.f_dot_914_1((38.0 - 0.5), (y_4_9234 + 1.5), [212.0, 220.0, 232.0], a_4_9237);
            }
        }
    }

    fn f_m_936(&self, v_6468: f64) -> f64 {
        let mut v_6468 = v_6468;
        v_6468 = (v_6468 % 176.0);;
        return (if (v_6468 < 0.0) { (v_6468 + 176.0) } else { v_6468 });
    }

    fn f_bl_913_1(&self, i_6369: f64, r_6370: f64, g_6371: f64, b_6372: f64, a_6373: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6369; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6370 - (l_g_fb_5.getif(i_6369) as f64)) * a_6373)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (i_6369 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6371 - (l_g_fb_5.getif((i_6369 + 1.0)) as f64)) * a_6373)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (i_6369 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6372 - (l_g_fb_5.getif((i_6369 + 2.0)) as f64)) * a_6373)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_showCloud_934(&self, A_6455: &Ta<f32>, X_6456: f64, Y_6457: i64, a_6458: f64, cs_6459: &Ta<f64>) {
        let mut i_6460: i64 = 0;
        let mut x_6461: f64 = f64::NAN;
        let mut c_6462: f64 = f64::NAN;
        let mut X_2_9238: i64 = 0;
        X_2_9238 = i64f(m::round(X_6456));;
        i_6460 = 0;;
        'l1: while (i_6460 < A_6455.len()) {
            'c1: {
                x_6461 = ((X_2_9238 as f64) + A_6455.get(i_6460));;
                if ((x_6461 < 0.0) || (x_6461 >= 128.0)) {
                    break 'c1;
                }
                c_6462 = (A_6455.get((i_6460 + 2)) * 3.0);;
                self.f_bl_913_1((((((Y_6457 as f64) + A_6455.get((i_6460 + 1))) * 128.0) + x_6461) * 3.0), cs_6459.getf(c_6462), cs_6459.getf((c_6462 + 1.0)), cs_6459.getf((c_6462 + 2.0)), a_6458);
            }
            i_6460 = (i_6460 + 3);;
        }
    }

    fn f_cumuli_935(&self, s_6463: &R<S6>) {
        let l_g_CS_6067 = self.g_CS_6067.sl();
        let mut i_6464: i64 = 0;
        let mut j_6465: i64 = 0;
        let mut a_6466: f64 = f64::NAN;
        a_6466 = self.f_smooth01_150_2(s_6463.L_.r().d[10].get(), 0, 1);
        i_6464 = 0;;
        'l1: while (i_6464 < 5) {
            j_6465 = 0;;
            'l2: while (j_6465 < 3) {
                l_g_CS_6067.set(((i_6464 * 3) + j_6465), (self.g_CUR_6032.at(7).get(j_6465) + ((self.g_CUR_6032.at(6).get(j_6465) - self.g_CUR_6032.at(7).get(j_6465)) * (if (i_6464 < 1) { 0.0 } else { (((i_6464 as f64) - 0.6) / 3.4) }))));;
                j_6465 = j_6465 + 1;
            }
            i_6464 = i_6464 + 1;
        }
        self.f_showCloud_934(&self.g_CU1_6064, (self.f_m_936(((s_6463.dr_.get() * 1.1) + 6.0)) - 34.0), 20, a_6466, &self.g_CS_6067);
        self.f_showCloud_934(&self.g_CU2_6065, (self.f_m_936(((s_6463.dr_.get() * 1.1) + 96.0)) - 34.0), 11, a_6466, &self.g_CS_6067);
        self.f_showCloud_934(&self.g_CU1_6064, (self.f_m_936(((s_6463.dr_.get() * 1.1) + 128.0)) - 34.0), 12, a_6466, &self.g_CS_6067);
    }

    fn f_nz_877_1(&self, x_6133: f64, y_6134: f64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32f((y_6134 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6133 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_wisps_938(&self, s_6485: &R<S6>) {
        let mut y_6486: i64 = 0;
        let mut x_6487: i64 = 0;
        let mut v_6488: f64 = f64::NAN;
        let mut a_6489: f64 = f64::NAN;
        let mut d_6490: f64 = f64::NAN;
        let mut c_6491: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6492: Arr<f64> = <Arr<f64>>::u();
        a_6489 = s_6485.L_.r().d[11].get();
        d_6490 = (s_6485.dr_.get() * 1.4);
        c_6491 = self.g_CUR_6032.get(6);
        c2_6492 = self.g_CUR_6032.get(7);
        y_6486 = 4;;
        'l1: while (y_6486 < 30) {
            x_6487 = 0;;
            'l2: while (x_6487 < 128) {
                v_6488 = (((self.f_nz_877_1(((((x_6487 as f64) * 0.7) - d_6490) + ((y_6486 as f64) * 2.2)), (((y_6486 as f64) * 2.6) + 14.0)) - 0.69) + ((a_6489 - 1.0) * 0.3)) - (((y_6486 - 15).abs() as f64) * 0.008));;
                if (v_6488 > 0.0) {
                    self.f_bl_913_0((((y_6486 * 128) + x_6487) * 3), (if (v_6488 > 0.05) { c_6491.get(0) } else { ((c_6491.get(0) + c2_6492.get(0)) / 2.0) }), (if (v_6488 > 0.05) { c_6491.get(1) } else { ((c_6491.get(1) + c2_6492.get(1)) / 2.0) }), (if (v_6488 > 0.05) { c_6491.get(2) } else { ((c_6491.get(2) + c2_6492.get(2)) / 2.0) }), m::min(0.72, (v_6488 * 12.0)));
                }
                x_6487 = x_6487 + 1;
            }
            y_6486 = y_6486 + 1;
        }
    }

    fn f_cdn_883_0(&self, x_6154: f64, y_6155: f64) -> i64 {
        return (((i32i((i32f((y_6155 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6154 + 8192.0)) | i32i(0))) & i32i(255)));
    }

    fn f_overcast2_937(&self, s_6469: &R<S6>) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_CD_5960 = self.g_CD_5960.sl();
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut P_6470: R<S10> = <R<S10>>::u();
        let mut w_6471: Ta<f64> = <Ta<f64>>::u();
        let mut y_6472: i64 = 0;
        let mut x_6473: i64 = 0;
        let mut i_6474: i64 = 0;
        let mut v_6475: i64 = 0;
        let mut f_6476: f64 = f64::NAN;
        let mut a_6477: f64 = f64::NAN;
        let mut d_6478: i64 = 0;
        let mut oc_6479: f64 = f64::NAN;
        let mut c0_6480: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6481: Arr<f64> = <Arr<f64>>::u();
        let mut q_6482: f64 = f64::NAN;
        let mut th_6483: f64 = f64::NAN;
        let mut dp_6484: f64 = f64::NAN;
        P_6470 = s_6469.L_.get();
        w_6471 = s_6469.w_.get();
        d_6478 = i64f(m::floor(s_6469.dr_.get()));
        oc_6479 = m::min(1.0, P_6470.d[7].get());
        c0_6480 = self.g_CUR_6032.get(7);
        c1_6481 = self.g_CUR_6032.get(6);
        q_6482 = (((((20.0 * w_6471.get(5)) + (40.0 * w_6471.get(8))) + (9.0 * w_6471.get(9))) + (52.0 * w_6471.get(6))) + (31.0 * w_6471.get(7)));
        dp_6484 = ((((25.0 + (12.0 * w_6471.get(6))) + (6.0 * w_6471.get(5))) - (8.0 * w_6471.get(7))) - (3.0 * w_6471.get(3)));
        y_6472 = 0;;
        'l1: while (y_6472 < 44) {
            th_6483 = (((y_6472 as f64) * 0.9) + q_6482);;
            x_6473 = 0;;
            'l2: while (x_6473 < 128) {
                'c2: {
                    i_6474 = ((y_6472 * 128) + x_6473);;
                    if (l_g_MT_5969.geti(i_6474) != 0) {
                        break 'c2;
                    }
                    v_6475 = self.f_cdn_883_0((((x_6473 - d_6478) as f64) + (q_6482 * 5.0)), th_6483);;
                    a_6477 = (self.f_clamp_2_0(((((dp_6484 + ((l_g_CD_5960.get(v_6475) - 0.5) * 38.0)) - (y_6472 as f64)) / 9.0) + ((w_6471.get(3) + w_6471.get(8)) * 0.3)), 0, 1) * oc_6479);;
                    if (a_6477 < 0.02) {
                        break 'c2;
                    }
                    f_6476 = ((i64f(m::floor((l_g_CL9_5961.get(v_6475) * 6.99))) as f64) / 6.0);;
                    i_6474 = (i_6474 * 3);;
                    a_6477 = (a_6477 * 0.92);;
                    self.f_bl_913_0(i_6474, (c0_6480.get(0) + ((c1_6481.get(0) - c0_6480.get(0)) * f_6476)), (c0_6480.get(1) + ((c1_6481.get(1) - c0_6480.get(1)) * f_6476)), (c0_6480.get(2) + ((c1_6481.get(2) - c0_6480.get(2)) * f_6476)), a_6477);
                }
                x_6473 = x_6473 + 1;
            }
            y_6472 = y_6472 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_nz_877_2(&self, x_6133: f64, y_6134: i64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32i((y_6134 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6133 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_cdn_883_1(&self, x_6154: i64, y_6155: i64) -> i64 {
        return (((i32i((i32i((y_6155 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6154 + 8192)) | i32i(0))) & i32i(255)));
    }

    fn f_stormMass_939(&self, s_6493: &R<S6>) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_CD_5960 = self.g_CD_5960.sl();
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut x_6494: i64 = 0;
        let mut y_6495: i64 = 0;
        let mut v_6496: f64 = f64::NAN;
        let mut a_6497: f64 = f64::NAN;
        let mut f_6498: f64 = f64::NAN;
        let mut d_6499: f64 = f64::NAN;
        let mut m_6500: f64 = f64::NAN;
        let mut c0_6501: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6502: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_9253: f64 = f64::NAN;
        d_6499 = (s_6493.dr_.get() * 0.7);
        m_6500 = s_6493.L_.r().d[8].get();
        c0_6501 = self.g_CUR_6032.get(7);
        c1_6502 = self.g_CUR_6032.get(6);
        x_6494 = 0;;
        'l1: while (x_6494 < 128) {
            f_6498 = ((((30.0 + (17.0 * self.f_smooth01_150_4(x_6494, 40, 84))) - (3.0 * self.f_smooth01_150_4(x_6494, 10, 34))) + ((self.f_nz_877_2((((x_6494 as f64) * 1.3) - d_6499), 20) - 0.5) * 7.0)) - ((1.0 - m_6500) * 60.0));;
            y_6495 = 0;;
            'l2: while ((y_6495 as f64) < m::min(46.0, (f_6498 + 9.0))) {
                'c2: {
                    if (l_g_MT_5969.geti(((y_6495 * 128) + x_6494)) != 0) {
                        break 'c2;
                    }
                    v_6496 = self.f_clamp_2_0((((f_6498 - (y_6495 as f64)) + ((l_g_CD_5960.get(self.f_cdn_883_1((x_6494 - i64f(m::floor(d_6499))), (y_6495 + 20))) - 0.5) * 24.0)) / 3.0), 0, 1);;
                    if (v_6496 < 0.02) {
                        break 'c2;
                    }
                    a_6497 = self.f_clamp_2_0((((l_g_CL9_5961.get(self.f_cdn_883_1((x_6494 - i64f(m::floor(d_6499))), (y_6495 + 20))) * 0.95) - 0.08) + (if (v_6496 < 0.9) { 0.2 } else { 0.0 })), 0, 1);;
                    a_2_9253 = ((i64f(m::floor((a_6497 * 6.99))) as f64) / 6.0);;
                    self.f_bl_913_0((((y_6495 * 128) + x_6494) * 3), (c0_6501.get(0) + ((c1_6502.get(0) - c0_6501.get(0)) * a_2_9253)), (c0_6501.get(1) + ((c1_6502.get(1) - c0_6501.get(1)) * a_2_9253)), (c0_6501.get(2) + ((c1_6502.get(2) - c0_6501.get(2)) * a_2_9253)), (v_6496 * 0.96));
                }
                y_6495 = y_6495 + 1;
            }
            x_6494 = x_6494 + 1;
        }
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S11>, hw_3881: &Ta<f64>, sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_8199: f64 = f64::NAN;
        let mut u_4_8201: f64 = f64::NAN;
        let mut n_2_8203: i64 = 0;
        let mut n_3_8204: i64 = 0;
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
                n_2_8203 = 0;;
                'l3: while (n_2_8203 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_8203), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_8203) * hw_3881.get(0)) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_8203) * hw_3881.get(1))) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_8203) * hw_3881.get(2))));;
                    n_2_8203 = n_2_8203 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_8199 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_8199)) + (self.f_lum_601(&b_3890) * u_2_8199)));;
                    n_3_8204 = 0;;
                    'l4: while (n_3_8204 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_8204) * (1.0 - u_2_8199)) + (b_3890.get(n_3_8204) * u_2_8199)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_8204); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_8204))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_8204 = n_3_8204 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_8201 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_8201)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_8201)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881.get(2))) - c_3884.get(23)) * u_4_8201)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S11>, hw_3847: &Ta<f64>) {
        let mut m_3848: R<S18> = <R<S18>>::u();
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
        let mut q_2_8186: f64 = f64::NAN;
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
        hu_3876 = hw_3847.get(1);
        hd_3877 = (hw_3847.get(0) + hw_3847.get(2));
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
                    q_2_8186 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_8186) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_8186 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_8186 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_8186 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_8186) * a_3866) + (H_3853.getf((q_2_8186 + 1.0)) * b_3867)) + (H_3853.getf((q_2_8186 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_8186 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_8186) * a_3866) + (U_3854.getf((q_2_8186 + 1.0)) * b_3867)) + (U_3854.getf((q_2_8186 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_8186 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603_0(&self, f_3893: &R<S11>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S11>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S18> = <R<S18>>::u();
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
                    n_3915 = m::min((r_3906[2] * m_3901.sy_.get()), ((self.f_gnd_603_0(&f_3895, (x_3904 + X_3899)) - y_3905) + 1.0));;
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

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S11>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S11>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S18> = <R<S18>>::u();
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
        let mut lean_2_8222: f64 = f64::NAN;
        let mut run_2_8223: i64 = 0;
        let mut x_3_8225: i64 = 0;
        let mut k_3_8227: i64 = 0;
        let mut k_4_8228: f64 = f64::NAN;
        let mut k_5_8229: i64 = 0;
        let mut k_6_8230: i64 = 0;
        let mut k_7_8231: i64 = 0;
        let mut y0_3_8233: f64 = f64::NAN;
        let mut g_3_8235: f64 = f64::NAN;
        let mut n_3_8237: f64 = f64::NAN;
        let mut y_3_8240: f64 = f64::NAN;
        let mut y_4_8241: i64 = 0;
        let mut v_3_8243: f64 = f64::NAN;
        let mut v_4_8244: f64 = f64::NAN;
        let mut xx_2_8245: f64 = f64::NAN;
        let mut d_2_8246: i64 = 0;
        let mut i_3_8248: i64 = 0;
        let mut bn_3_8250: i64 = 0;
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
                g_3930 = self.f_gnd_603_0(&f_3918, x_3927);;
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
        x_3_8225 = best_3943;;
        k_3_8227 = (x_3_8225 - X_3919);;
        y0_3_8233 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_8227) as f64));;
        g_3_8235 = self.f_gnd_603_0(&f_3918, x_3_8225);;
        f_3918.bx_.set((x_3_8225 as f64));;
        f_3918.by_.set(y0_3_8233);;
        n_3_8237 = (g_3_8235 - y0_3_8233);;
        lean_2_8222 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_8243 = 0.0;;
        run_2_8223 = 0;;
        xx_3945 = (x_3_8225 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_8240 = (y0_3_8233 - 3.0);;
        'l3: while (y_3_8240 < g_3_8235) {
            if ({ let o_ = run_2_8223; run_2_8223 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_8225 as f64))) > (3.0 + (n_3_8237 * 0.2))) { (if (xx_3945 > (x_3_8225 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_8228 = self.f_R_607(sd_3924, &r_3935);;
                v_3_8243 = (((d_3932 as f64) * (if (k_4_8228 < 0.3) { 0.2 } else { (if (k_4_8228 < 0.65) { 0.5 } else { (if (k_4_8228 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8222);;
                run_2_8223 = (if ((v_3_8243 * v_3_8243) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_8243), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_8229 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_8240, (if (y_3_8240 < y0_3_8233) { (0.35 + (0.2 * ((y_3_8240 - y0_3_8233) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_8229 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_8229 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_8229) {
                    self.f_put_606(bn_3936, y_3_8240, (if (y_3_8240 < y0_3_8233) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_8229 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_8240, v_3_8243]);
            y_3_8240 = y_3_8240 + 1.0;
        }
        bn_3_8250 = (if (n_3_8237 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_8248 = 0;;
        'l5: while (i_3_8248 < bn_3_8250) {
            'c5: {
                k_6_8230 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8248 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_8250 as f64))) * n_3_8237))));;
                if (k_6_8230 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_8230)[0];;
                by_3938 = S_3941.at(k_6_8230)[1];;
                d_2_8246 = (if ((i_3_8248 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_8246 = (-d_2_8246);;
                }
                len_3939 = m::min(((g_3_8235 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_8237)))) as f64));;
                v_4_8244 = ((d_2_8246 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_8245 = (bx_3937 + (d_2_8246 as f64));;
                y_4_8241 = 1;;
                'l6: while ((y_4_8241 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_8245)), (by_3938 + (y_4_8241 as f64)), (0.72 - ((0.5 * (y_4_8241 as f64)) / len_3939)), &f_3918);
                    k_7_8231 = i64f(m::round(xx_2_8245));;
                    xx_2_8245 = (xx_2_8245 + (v_4_8244 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_8245)) - k_7_8231)).abs() > 1) && ((y_4_8241 as f64) < len_3939)) {
                        self.f_put_606((k_7_8231 + d_2_8246), (by_3938 + (y_4_8241 as f64)), (0.66 - ((0.5 * (y_4_8241 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_8241 = y_4_8241 + 1;
                }
            }
            i_3_8248 = i_3_8248 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S11>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_6952: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_6952 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_6952; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_6952) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_6952 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_6952 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_6952 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_6952 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S11>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: &Ta<f64>, mask_3958: &Arr<f64>) {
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
        let mut q_2_8258: f64 = f64::NAN;
        b_3965 = f_3952.bolt_.get();
        core_3966 = m::min(1.0, (b_3965 * 1.25));
        hr_3967 = (210.0 + (45.0 * hw_3957.get(1)));
        hg_3968 = 200;
        hb_3969 = (255.0 - (40.0 * hw_3957.get(1)));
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
                    q_2_8258 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_8258)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_8258)), (hb_3969 + ((246.0 - hb_3969) * q_2_8258)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S11>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: &Ta<f64>, sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S18> = <R<S18>>::u();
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
        let mut E_4009: R<S19> = <R<S19>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8260: f64 = f64::NAN;
        let mut R_2_8261: f64 = f64::NAN;
        let mut x_3_8264: f64 = f64::NAN;
        let mut x_4_8265: f64 = f64::NAN;
        let mut v_3_8267: f64 = f64::NAN;
        let mut v_4_8268: f64 = f64::NAN;
        let mut v_5_8269: f64 = f64::NAN;
        let mut v_6_8270: f64 = f64::NAN;
        let mut v_7_8271: f64 = f64::NAN;
        let mut v_8_8272: f64 = f64::NAN;
        let mut y_3_8274: f64 = f64::NAN;
        let mut y_4_8275: f64 = f64::NAN;
        let mut E_2_8277: R<S19> = <R<S19>>::u();
        let mut q_2_8278: f64 = f64::NAN;
        let mut p_3_8280: f64 = f64::NAN;
        let mut j_3_8283: f64 = f64::NAN;
        let mut i_3_8287: f64 = f64::NAN;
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
        self.f_ramp_602(&f_3978, &hw_3982, &sky_3983, &tones_3984);
        self.f_boil_600(&f_3978, &hw_3982);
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
            R_2_8261 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_8267 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_8261);;
                if (v_3_8267 > 0.0) {
                    v_3_8267 = (v_3_8267 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_8267) * v_3_8267)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_8274 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_8274 < h_3989) && ((y_3_8274 + Y_3991) < f_3978.y1_.get())) && ((y_3_8274 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_8274 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8264 = xa_4004;;
            'l4: while (x_3_8264 < xb_4005) {
                'c4: {
                    e_2_8260 = 0.0;;
                    if ((x_3_8264 < 0.0) || (x_3_8264 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_8264 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_8264 < 0.0) { (((y_3_8274 * L_4010) - 1.0) - x_3_8264) } else { (((y_3_8274 * M_4011) + x_3_8264) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_8260 = E_4009.m_.r().getf((if (x_3_8264 < 0.0) { (-1.0 - x_3_8264) } else { (x_3_8264 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_8274 * w_3988) + x_3_8264);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_8264 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_8264));;
                            } else {
                                if (x_3_8264 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_8264 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_8274 + Y_3991) * bw_3980) + x_3_8264) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_8268 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_8260 != 0.0) {
                        v_4_8268 = (v_4_8268 + ((E_4009.v_.r().getf(q_4001) - v_4_8268) * e_2_8260));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_8264 + 50.0)) * m_3986.gy_.r().getf(y_3_8274));;
                        v_4_8268 = (v_4_8268 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_8268))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_8269 = ((((i64f(m::floor(((v_4_8268 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_8269 > 7.99) && (F_4006 == 0.0)) {
                            v_5_8269 = 7.99;;
                        }
                        k_4000 = (v_5_8269 - ((i32f(v_5_8269) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_8269) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_8268) | i32i(0));;
                        v_4_8268 = (v_4_8268 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_8268 } else { (if (v_4_8268 > 0.68) { ((v_4_8268 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8270 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_8270 = (v_6_8270 + ((hz_4014.get(0) - v_6_8270) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_8270 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_8271 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_8271 = (v_7_8271 + ((hz_4014.get(1) - v_7_8271) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_8271 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_8272 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_8272 = (v_8_8272 + ((hz_4014.get(2) - v_8_8272) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_8272 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_8264 = x_3_8264 + 1.0;
            }
            y_3_8274 = y_3_8274 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_8275 = f_3978.y0_.get();;
            'l5: while (y_4_8275 < Y_3991) {
                x_4_8265 = f_3978.x0_.get();;
                'l6: while (x_4_8265 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_8280 = (x_4_8265 - (X_3990 as f64));;
                        if ((p_3_8280 < (-L_4010)) || (p_3_8280 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_8280 < 0.0) || (p_3_8280 >= w_3988)) {
                            E_2_8277 = m_3986.en_.r().get((if (p_3_8280 < 0.0) { 0 } else { 1 }));;
                            q_2_8278 = (if (p_3_8280 < 0.0) { (-1.0 - p_3_8280) } else { (p_3_8280 - w_3988) });;
                            if ((E_2_8277.k_.r().getf(q_2_8278) * m_3986.a_.r().get(E_2_8277.p_.r().getif(q_2_8278))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_8280) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8283 = (((y_4_8275 * bw_3980) + x_4_8265) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_8283 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8287 = (((Y_3991 * bw_3980) + x_4_8265) * 3.0);;
                        buf_3979.setif(j_3_8283, buf_3979.getif(i_3_8287));;
                        buf_3979.setif((j_3_8283 + 1.0), buf_3979.getif((i_3_8287 + 1.0)));;
                        buf_3979.setif((j_3_8283 + 2.0), buf_3979.getif((i_3_8287 + 2.0)));;
                    }
                    x_4_8265 = x_4_8265 + 1.0;
                }
                y_4_8275 = y_4_8275 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, &hw_3982, &mask_3985);
        }
    }

    fn f_rainbow_940(&self, s_6503: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let mut b_6504: f64 = f64::NAN;
        let mut a_6505: f64 = f64::NAN;
        let mut x_6506: i64 = 0;
        let mut y_6507: i64 = 0;
        let mut d_6508: f64 = f64::NAN;
        b_6504 = s_6503.bow_.get();
        a_6505 = (if (b_6504 < 0.0) { 0.0 } else { (((self.f_smooth01_150_2(b_6504, 7, 14) * (1.0 - self.f_smooth01_150_2(b_6504, 84, 95))) * 0.6) * l_g_HW_6034.get(0)) });
        if (a_6505 < 0.01) {
            return;
        }
        y_6507 = 0;;
        'l1: while (y_6507 < 46) {
            x_6506 = 30;;
            'l2: while (x_6506 < 128) {
                'c2: {
                    if (l_g_MT_5969.geti(((y_6507 * 128) + x_6506)) != 0) {
                        break 'c2;
                    }
                    d_6508 = (47.0 - m::sqrt(((((x_6506 - 78) * (x_6506 - 78)) + ((y_6507 - 52) * (y_6507 - 52))) as f64)));;
                    if ((d_6508 < 0.0) || (d_6508 >= 6.0)) {
                        break 'c2;
                    }
                    self.f_bl_913_0((((y_6507 * 128) + x_6506) * 3), self.g_BOWC_6072.at((i32f(d_6508) | i32i(0)))[0], self.g_BOWC_6072.at((i32f(d_6508) | i32i(0)))[1], self.g_BOWC_6072.at((i32f(d_6508) | i32i(0)))[2], a_6505);
                }
                x_6506 = x_6506 + 1;
            }
            y_6507 = y_6507 + 1;
        }
    }

    fn f_tint_915(&self, h_6378: [f64; 3]) -> Arr<f64> {
        let l_g_PL_6035 = self.g_PL_6035.sl();
        let mut c_6379: [f64; 3] = <[f64; 3]>::u();
        c_6379 = self.g_TIN_6047.get(ckey(&h_6378));
        if !c_6379.some() {
            c_6379 = { let t0 = h_6378; let t1 = self.f_C_1(h_6378); self.g_TIN_6047.set(ckey(&t0), t1); t1 };;
        }
        return Arr::<f64>::of(vec![m::min(255.0, (c_6379[0] * l_g_PL_6035.get(0))), m::min(255.0, (c_6379[1] * l_g_PL_6035.get(1))), m::min(255.0, (c_6379[2] * l_g_PL_6035.get(2)))]);
    }

    fn f_dot_914_3(&self, x_6374: f64, y_6375: f64, c_6376: &Arr<f64>, a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = i64f(m::floor(x_6374));;
        y_2_9201 = i64f(m::floor(y_6375));;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376.get(0), c_6376.get(1), c_6376.get(2), (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_gull_957(&self, s_6766: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let mut a_6767: f64 = f64::NAN;
        let mut u_6768: f64 = f64::NAN;
        let mut x_6769: f64 = f64::NAN;
        let mut y_6770: f64 = f64::NAN;
        let mut w_6771: f64 = f64::NAN;
        let mut c_6772: Arr<f64> = <Arr<f64>>::u();
        a_6767 = self.f_clamp_2_0(((((((1.0 - (s_6766.L_.r().d[7].get() * 0.4)) - (s_6766.L_.r().d[2].get() * 3.0)) - (s_6766.L_.r().d[9].get() * 2.0)) - (s_6766.L_.r().d[8].get() * 2.0)) - (s_6766.L_.r().d[5].get() * 2.0)) - (l_g_HW_6034.get(2) * 2.0)), 0, 1);
        if (a_6767 < 0.3) {
            return;
        }
        u_6768 = ((s_6766.t_.get() * 3.2) % 190.0);;
        x_6769 = (-8.0 + u_6768);;
        if (x_6769 > 56.0) {
            return;
        }
        y_6770 = (31.0 - (5.0 * m::sin((u_6768 * 0.05))));;
        w_6771 = ((m::sin((s_6766.t_.get() * 5.0)) * 0.9) + 0.3);;
        c_6772 = self.f_tint_915([255.0, 255.0, 255.0]);;
        self.f_dot_914_3(x_6769, y_6770, &c_6772, a_6767);
        y_6770 = (y_6770 - ((if (w_6771 > 0.0) { 1 } else { 0 }) as f64));;
        self.f_dot_914_3((x_6769 - 1.0), y_6770, &c_6772, a_6767);
        self.f_dot_914_3((x_6769 + 1.0), y_6770, &c_6772, a_6767);
        y_6770 = (y_6770 - ((if (w_6771 > 0.5) { 1 } else { (if (w_6771 < (-0.2)) { (-1) } else { 0 }) }) as f64));;
        self.f_dot_914_3((x_6769 - 2.0), y_6770, &c_6772, a_6767);
        self.f_dot_914_3((x_6769 + 2.0), y_6770, &c_6772, a_6767);
    }

    fn f_clamp_2_2(&self, v_322: f64, a_323: i64, b_324: f64) -> f64 {
        return (if (v_322 < (a_323 as f64)) { (a_323 as f64) } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_shade_941(&self, s_6509: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_CX0_5976 = self.g_CX0_5976.sl();
        let l_g_CX1_5977 = self.g_CX1_5977.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_WID_5975 = self.g_WID_5975.sl();
        let l_g_RD_6037 = self.g_RD_6037.sl();
        let l_g_RI_6040 = self.g_RI_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_LR_5973 = self.g_LR_5973.sl();
        let l_g_GR_5963 = self.g_GR_5963.sl();
        let l_g_FR_5970 = self.g_FR_5970.sl();
        let l_g_UPN_5966 = self.g_UPN_5966.sl();
        let l_g_PIT_5964 = self.g_PIT_5964.sl();
        let l_g_GUL_5965 = self.g_GUL_5965.sl();
        let l_g_PL_6035 = self.g_PL_6035.sl();
        let l_g_UPT_5974 = self.g_UPT_5974.sl();
        let l_g_RS_6039 = self.g_RS_6039.sl();
        let l_g_RWt_6038 = self.g_RWt_6038.sl();
        let mut P_6510: R<S10> = <R<S10>>::u();
        let mut x_6511: i64 = 0;
        let mut y_6512: i64 = 0;
        let mut p_6513: i64 = 0;
        let mut i_6514: i64 = 0;
        let mut l_6515: f64 = f64::NAN;
        let mut w_6516: f64 = f64::NAN;
        let mut n_6517: i64 = 0;
        let mut m_6518: i64 = 0;
        let mut r_6519: f64 = f64::NAN;
        let mut g_6520: f64 = f64::NAN;
        let mut b_6521: f64 = f64::NAN;
        let mut h0_6522: f64 = f64::NAN;
        let mut h1_6523: f64 = f64::NAN;
        let mut flat_6524: f64 = f64::NAN;
        let mut sn_6525: f64 = f64::NAN;
        let mut ic_6526: f64 = f64::NAN;
        let mut pk_6527: f64 = f64::NAN;
        let mut gu_6528: f64 = f64::NAN;
        let mut wt_6529: f64 = f64::NAN;
        let mut cu_6530: f64 = f64::NAN;
        let mut F_6531: f64 = f64::NAN;
        let mut d_6532: f64 = f64::NAN;
        let mut rw_6533: Ta<f64> = <Ta<f64>>::u();
        let mut yf_6534: f64 = f64::NAN;
        let mut k_6535: f64 = f64::NAN;
        let mut cb_6536: f64 = f64::NAN;
        let mut th_6537: f64 = f64::NAN;
        let mut iq_6538: f64 = f64::NAN;
        let mut hi_6539: f64 = f64::NAN;
        let mut r_3_9263: [f64; 3] = <[f64; 3]>::u();
        let mut r_4_9264: f64 = f64::NAN;
        let mut g_3_9266: f64 = f64::NAN;
        let mut b_3_9268: f64 = f64::NAN;
        let mut k_3_9270: f64 = f64::NAN;
        let mut k_4_9271: f64 = f64::NAN;
        let mut k_5_9272: i64 = 0;
        let mut k_6_9273: f64 = f64::NAN;
        let mut k_7_9274: f64 = f64::NAN;
        let mut k_8_9275: f64 = f64::NAN;
        let mut k_9_9276: f64 = f64::NAN;
        P_6510 = s_6509.L_.get();
        h0_6522 = (l_g_HW_6034.get(0) + (l_g_HW_6034.get(2) * 0.86));
        h1_6523 = l_g_HW_6034.get(1);
        flat_6524 = self.f_clamp_2_2((((((P_6510.d[7].get() * 0.62) - (P_6510.d[12].get() * 0.42)) + (P_6510.d[8].get() * 0.5)) + (P_6510.d[9].get() * 0.4)) - P_6510.d[6].get()), 0, 0.72);
        sn_6525 = P_6510.d[5].get();
        ic_6526 = P_6510.d[13].get();
        pk_6527 = P_6510.d[14].get();
        gu_6528 = P_6510.d[15].get();
        wt_6529 = P_6510.d[12].get();
        cu_6530 = P_6510.d[10].get();
        F_6531 = s_6509.fa_.get();
        d_6532 = (s_6509.dr_.get() * 1.5);
        rw_6533 = s_6509.rw_.get();
        yf_6534 = s_6509.yf_.get();
        iq_6538 = self.f_clamp_2_2(((sn_6525 * 1.1) - 0.25), 0, 0.85);
        hi_6539 = s_6509.hi_.get();
        y_6512 = 0;;
        'l1: while (y_6512 < 64) {
            x_6511 = l_g_CX0_5976.geti(y_6512);;
            'l2: while (x_6511 <= l_g_CX1_5977.geti(y_6512)) {
                'c2: {
                    p_6513 = ((y_6512 * 128) + x_6511);;
                    m_6518 = l_g_MT_5969.geti(p_6513);;
                    if !(m_6518 != 0) {
                        break 'c2;
                    }
                    i_6514 = (p_6513 * 3);;
                    if (m_6518 == 2) {
                        cb_6536 = s_6509.cg_.r().get(l_g_WID_5975.geti(p_6513));;
                        r_6519 = (l_g_RD_6037.get(0) * 0.72);;
                        g_6520 = (l_g_RD_6037.get(1) * 0.72);;
                        b_6521 = (l_g_RD_6037.get(2) * 0.8);;
                        if (iq_6538 > 0.0) {
                            r_6519 = (r_6519 + (((l_g_RI_6040.get(0) - r_6519) * iq_6538) * 0.6));;
                            g_6520 = (g_6520 + (((l_g_RI_6040.get(1) - g_6520) * iq_6538) * 0.6));;
                            b_6521 = (b_6521 + (((l_g_RI_6040.get(2) - b_6521) * iq_6538) * 0.6));;
                        }
                        if (cb_6536 > 0.01) {
                            k_6535 = (cb_6536 * (0.88 + ((0.12 * m::sin(((s_6509.t_.get() * 5.0) + ((l_g_WID_5975.geti(p_6513) as f64) * 2.3)))) * m::sin(((s_6509.t_.get() * 3.1) + (l_g_WID_5975.geti(p_6513) as f64))))));;
                            r_6519 = (r_6519 + ((255.0 - r_6519) * k_6535));;
                            g_6520 = (g_6520 + ((214.0 - g_6520) * k_6535));;
                            b_6521 = (b_6521 + ((112.0 - b_6521) * k_6535));;
                        }
                        l_g_fb_5.set(i_6514, r_6519);;
                        l_g_fb_5.set((i_6514 + 1), g_6520);;
                        l_g_fb_5.set((i_6514 + 2), b_6521);;
                        break 'c2;
                    }
                    l_6515 = ((l_g_LA_5972.get(p_6513) * h0_6522) + (l_g_LR_5973.get(p_6513) * h1_6523));;
                    if (flat_6524 > 0.01) {
                        l_6515 = (l_6515 + (((0.56 + ((l_6515 - 0.56) * 0.5)) - l_6515) * flat_6524));;
                    }
                    l_6515 = (l_6515 + l_g_GR_5963.get(p_6513));;
                    if (F_6531 > 0.02) {
                        l_6515 = (l_6515 + ((F_6531 * 0.3) * (if (l_g_LR_5973.get(p_6513) > 0.5) { 1.0 } else { 0.3 })));;
                    }
                    if (cu_6530 > 0.02) {
                        k_3_9270 = self.f_nz_877_1(((((x_6511 as f64) * 0.62) - ((y_6512 as f64) * 0.5)) - (d_6532 * 0.62)), (12.0 + ((y_6512 as f64) * 0.12)));;
                        k_4_9271 = self.f_clamp_2_0(((k_3_9270 - 0.5) * 7.0), 0, 1);;
                        l_6515 = (l_6515 - (((0.3 * cu_6530) * k_4_9271) * (1.0 - (h1_6523 * 0.5))));;
                    }
                    w_6516 = (if (l_g_FR_5970.geti(p_6513) != 0) { 0.0 } else { self.f_clamp_2_2(((((y_6512 as f64) - 46.5) + (l_g_GR_5963.get(p_6513) * 14.0)) * 0.14), 0, 0.85) });;
                    if (l_g_FR_5970.geti(p_6513) != 0) {
                        l_6515 = (l_6515 + (0.07 + (0.12 * h1_6523)));;
                    } else {
                        l_6515 = (l_6515 - (w_6516 * 0.1));;
                    }
                    if (wt_6529 > 0.01) {
                        w_6516 = m::max(w_6516, self.f_clamp_2_0((((wt_6529 * 1.7) - (0.7 * l_g_UPN_5966.get(p_6513))) + l_g_GR_5963.get(p_6513)), 0, 1));;
                    }
                    k_5_9272 = (i32f(((y_6512 as f64) + ((l_g_UPN_5966.get(p_6513) - 0.6) * 5.0))) | i32i(0));;
                    k_6_9273 = rw_6533.get((if (k_5_9272 < 0) { 0 } else { (if (k_5_9272 > 63) { 63 } else { k_5_9272 }) }));;
                    l_6515 = (l_6515 - (0.15 * k_6_9273));;
                    if (k_6_9273 > w_6516) {
                        w_6516 = k_6_9273;;
                    }
                    if (yf_6534 < 64.0) {
                        k_7_9274 = (((y_6512 as f64) + ((l_g_UPN_5966.get(p_6513) - 0.6) * 5.0)) - yf_6534);;
                        if ((k_7_9274 > (-0.5)) && (k_7_9274 < 1.8)) {
                            l_6515 = (l_6515 + 0.3);;
                        }
                    }
                    if (pk_6527 > 0.02) {
                        l_6515 = (l_6515 + ((l_g_PIT_5964.get(p_6513) * m::min(1.0, pk_6527)) * ((if (pk_6527 > (self.f_hsh_622_1((i32i(p_6513) >> (2 & 31))) * 0.9)) { 1 } else { 0 }) as f64)));;
                    }
                    if ((gu_6528 > 0.02) && (l_g_GUL_5965.get(p_6513) < gu_6528)) {
                        l_6515 = (l_6515 - 0.24);;
                        w_6516 = m::min(1.0, (w_6516 + 0.3));;
                    }
                    if (m_6518 == 3) {
                        r_3_9263 = self.g_INL_5978.get(l_g_WID_5975.geti(p_6513));;
                        k_8_9275 = self.f_clamp_2_1((0.45 + (l_6515 * 0.6)), 0.3, 1.1);;
                        l_g_fb_5.set(i_6514, m::min(255.0, ((r_3_9263[0] * k_8_9275) * l_g_PL_6035.get(0))));;
                        l_g_fb_5.set((i_6514 + 1), m::min(255.0, ((r_3_9263[1] * k_8_9275) * l_g_PL_6035.get(1))));;
                        l_g_fb_5.set((i_6514 + 2), m::min(255.0, ((r_3_9263[2] * k_8_9275) * l_g_PL_6035.get(2))));;
                        break 'c2;
                    }
                    n_6517 = (if (l_6515 < 0.0) { 0 } else { (if (l_6515 > 1.0) { (40 - 1) } else { (i32f((l_6515 * ((40 - 1) as f64))) | i32i(0)) }) });;
                    n_6517 = (n_6517 * 3);;
                    th_6537 = (l_g_UPT_5974.get(p_6513) + (if (l_g_UPT_5974.get(p_6513) > 0.25) { (((l_g_UPN_5966.get(p_6513) - 0.6) * 0.9) + 0.12) } else { l_g_GR_5963.get(p_6513) }));;
                    if ((sn_6525 > 0.01) && (th_6537 < (sn_6525 * 0.98))) {
                        l_g_fb_5.set(i_6514, l_g_RS_6039.get(n_6517));;
                        l_g_fb_5.set((i_6514 + 1), l_g_RS_6039.get((n_6517 + 1)));;
                        l_g_fb_5.set((i_6514 + 2), l_g_RS_6039.get((n_6517 + 2)));;
                        break 'c2;
                    }
                    r_4_9264 = (l_g_RD_6037.get(n_6517) + ((l_g_RWt_6038.get(n_6517) - l_g_RD_6037.get(n_6517)) * w_6516));;
                    g_3_9266 = (l_g_RD_6037.get((n_6517 + 1)) + ((l_g_RWt_6038.get((n_6517 + 1)) - l_g_RD_6037.get((n_6517 + 1))) * w_6516));;
                    b_3_9268 = (l_g_RD_6037.get((n_6517 + 2)) + ((l_g_RWt_6038.get((n_6517 + 2)) - l_g_RD_6037.get((n_6517 + 2))) * w_6516));;
                    if (iq_6538 > 0.0) {
                        r_4_9264 = (r_4_9264 + ((l_g_RI_6040.get(n_6517) - r_4_9264) * iq_6538));;
                        g_3_9266 = (g_3_9266 + ((l_g_RI_6040.get((n_6517 + 1)) - g_3_9266) * iq_6538));;
                        b_3_9268 = (b_3_9268 + ((l_g_RI_6040.get((n_6517 + 2)) - b_3_9268) * iq_6538));;
                    }
                    if ((ic_6526 > 0.05) && (((l_g_GR_5963.get(p_6513) * 9.0) + (l_g_LA_5972.get(p_6513) * 0.5)) > (1.02 - (ic_6526 * 0.28)))) {
                        k_9_9276 = (0.62 * ic_6526);;
                        r_4_9264 = (r_4_9264 + ((l_g_RS_6039.get(((40 - 1) * 3)) - r_4_9264) * k_9_9276));;
                        g_3_9266 = (g_3_9266 + ((l_g_RS_6039.get((((40 - 1) * 3) + 1)) - g_3_9266) * k_9_9276));;
                        b_3_9268 = (b_3_9268 + ((l_g_RS_6039.get((((40 - 1) * 3) + 2)) - b_3_9268) * k_9_9276));;
                    }
                    l_g_fb_5.set(i_6514, r_4_9264);;
                    l_g_fb_5.set((i_6514 + 1), g_3_9266);;
                    l_g_fb_5.set((i_6514 + 2), b_3_9268);;
                }
                x_6511 = x_6511 + 1;
            }
            y_6512 = y_6512 + 1;
        }
    }

    fn f_candles_942(&self, s_6540: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_WU_5984 = self.g_WU_5984.sl();
        let l_g_WX_5980 = self.g_WX_5980.sl();
        let l_g_WY_5981 = self.g_WY_5981.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_LA_5972 = self.g_LA_5972.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut i_6541: i64 = 0;
        let mut a_6542: f64 = f64::NAN;
        let mut fl_6543: f64 = f64::NAN;
        let mut dk_6544: f64 = f64::NAN;
        let mut x_6545: i64 = 0;
        let mut y_6546: i64 = 0;
        let mut p_6547: i64 = 0;
        let mut X_6548: f64 = f64::NAN;
        let mut Y_6549: f64 = f64::NAN;
        let mut d_6550: f64 = f64::NAN;
        let mut j_6551: i64 = 0;
        let mut R_6552: i64 = 0;
        let mut R2_6553: i64 = 0;
        let mut q_6554: f64 = f64::NAN;
        let mut d_3_9292: f64 = f64::NAN;
        dk_6544 = self.f_clamp_2_0((((l_g_HW_6034.get(2) + (l_g_HW_6034.get(1) * 0.62)) + (s_6540.L_.r().d[8].get() * 0.2)) + (s_6540.L_.r().d[9].get() * 0.2)), 0, 1);
        i_6541 = 0;;
        'l1: while (i_6541 < 64) {
            'c1: {
                a_6542 = s_6540.cg_.r().get(i_6541);;
                if ((a_6542 < 0.02) || !(l_g_WU_5984.geti(i_6541) != 0)) {
                    break 'c1;
                }
                fl_6543 = (0.86 + ((0.14 * m::sin(((s_6540.t_.get() * 4.3) + ((i_6541 as f64) * 1.7)))) * m::sin(((s_6540.t_.get() * 2.7) + (i_6541 as f64)))));;
                X_6548 = l_g_WX_5980.get(i_6541);;
                Y_6549 = l_g_WY_5981.get(i_6541);;
                R_6552 = (if (i_6541 == 40) { 15 } else { (if (i_6541 == 2) { 10 } else { 9 }) });;
                R2_6553 = (R_6552 * R_6552);;
                q_6554 = (((a_6542 * fl_6543) * 0.62) * dk_6544);;
                y_6546 = 0.max(i64f(m::ceil((Y_6549 - (R_6552 as f64)))));;
                'l2: while ((y_6546 as f64) <= m::min(63.0, (Y_6549 + (R_6552 as f64)))) {
                    x_6545 = 0.max(i64f(m::ceil((X_6548 - (R_6552 as f64)))));;
                    'l3: while ((x_6545 as f64) <= m::min(127.0, (X_6548 + (R_6552 as f64)))) {
                        'c3: {
                            p_6547 = ((y_6546 * 128) + x_6545);;
                            if (l_g_MT_5969.geti(p_6547) != 1) {
                                break 'c3;
                            }
                            d_6550 = (1.0 - ((((((x_6545 as f64) + 0.5) - X_6548) * (((x_6545 as f64) + 0.5) - X_6548)) + ((((y_6546 as f64) - Y_6549) * ((y_6546 as f64) - Y_6549)) * 1.2)) / (R2_6553 as f64)));;
                            if (d_6550 <= 0.0) {
                                break 'c3;
                            }
                            d_3_9292 = ((((d_6550 * d_6550) * 0.95) * q_6554) * (0.6 + (0.5 * l_g_LA_5972.get(p_6547))));;
                            j_6551 = (p_6547 * 3);;
                            { let t0 = j_6551; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((255 - l_g_fb_5.geti(j_6551)) as f64) * d_3_9292)); l_g_fb_5.set(t0, t2);  };
                            { let t3 = (j_6551 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((164 - l_g_fb_5.geti((j_6551 + 1))) as f64) * d_3_9292)); l_g_fb_5.set(t3, t5);  };
                            { let t6 = (j_6551 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((((84 - l_g_fb_5.geti((j_6551 + 2))) as f64) * d_3_9292) * 0.8)); l_g_fb_5.set(t6, t8);  };
                        }
                        x_6545 = x_6545 + 1;
                    }
                    y_6546 = y_6546 + 1;
                }
                if ((i_6541 == 2) || (i_6541 == 30)) {
                    self.f_dot_914_1(X_6548, (Y_6549 + 1.0), [255.0, 226.0, 140.0], a_6542);
                    self.f_dot_914_1(X_6548, Y_6549, [255.0, 244.0, 190.0], (a_6542 * fl_6543));
                    if (i_6541 == 2) {
                        self.f_dot_914_1((X_6548 - 3.0), (Y_6549 + 1.0), [255.0, 214.0, 120.0], a_6542);
                        self.f_dot_914_1((X_6548 + 2.0), (Y_6549 + 1.0), [255.0, 214.0, 120.0], a_6542);
                    }
                }
                if (i_6541 > 43) {
                    self.f_dot_914_1(X_6548, Y_6549, [255.0, 232.0, 150.0], a_6542);
                    self.f_dot_914_1(X_6548, (Y_6549 - 1.0), [255.0, 206.0, 110.0], (a_6542 * 0.6));
                }
            }
            i_6541 = i_6541 + 1;
        }
    }

    fn f_icicles_943(&self, s_6555: &R<S6>) {
        let l_g_RS_6039 = self.g_RS_6039.sl();
        let l_g_RI_6040 = self.g_RI_6040.sl();
        let mut i_6556: i64 = 0;
        let mut j_6557: i64 = 0;
        let mut q_6558: [f64; 3] = <[f64; 3]>::u();
        let mut n_6559: i64 = 0;
        let mut a_6560: f64 = f64::NAN;
        let mut c_6561: [f64; 3] = <[f64; 3]>::u();
        let mut c2_6562: [f64; 3] = <[f64; 3]>::u();
        let mut u_6563: f64 = f64::NAN;
        let mut y_6564: f64 = f64::NAN;
        a_6560 = s_6555.L_.r().d[13].get();
        c_6561 = [l_g_RS_6039.get(((40 - 1) * 3)), l_g_RS_6039.get((((40 - 1) * 3) + 1)), l_g_RS_6039.get((((40 - 1) * 3) + 2))];
        c2_6562 = [l_g_RI_6040.get(60), l_g_RI_6040.get(61), l_g_RI_6040.get(62)];
        i_6556 = 0;;
        'l1: while (i_6556 < self.g_ICI_6076.len()) {
            'c1: {
                q_6558 = self.g_ICI_6076.get(i_6556);;
                if (((i_6556 < 5) && (s_6555.b_.r().get(6) < 0.9)) || (((i_6556 > 4) && (i_6556 < 8)) && (s_6555.b_.r().get(4) < 0.9))) {
                    break 'c1;
                }
                u_6563 = (((s_6555.t_.get() * 0.05) + self.f_hsh_622_0(((i_6556 as f64) * 3.9))) % 1.0);;
                n_6559 = i64f(m::round((((q_6558[2] + 1.0) * a_6560) * (if (u_6563 < 0.86) { (0.5 + (u_6563 * 0.6)) } else { 0.4 }))));;
                j_6557 = 0;;
                'l2: while (j_6557 < n_6559) {
                    self.f_dot_914_1(q_6558[0], (q_6558[1] + (j_6557 as f64)), (if (j_6557 != 0) { c_6561 } else { c2_6562 }), 0.9);
                    j_6557 = j_6557 + 1;
                }
                if (((s_6555.sc_.get() == 8.0) && (u_6563 > 0.86)) && (u_6563 < 0.91)) {
                    y_6564 = ((q_6558[1] + 3.0) + (((u_6563 - 0.86) * 20.0) * 12.0));;
                    self.f_dot_914_1(q_6558[0], y_6564, c_6561, 0.9);
                }
            }
            i_6556 = i_6556 + 1;
        }
    }

    fn f_trickles_948(&self, s_6668: &R<S6>) {
        let mut P_6669: R<S10> = <R<S10>>::u();
        let mut a_6670: f64 = f64::NAN;
        let mut i_6671: i64 = 0;
        let mut j_6672: i64 = 0;
        let mut q_6673: [f64; 3] = <[f64; 3]>::u();
        let mut u_6674: f64 = f64::NAN;
        let mut y_6675: f64 = f64::NAN;
        let mut x_6676: f64 = f64::NAN;
        let mut c_6677: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6678: Arr<f64> = <Arr<f64>>::u();
        P_6669 = s_6668.L_.get();
        a_6670 = self.f_clamp_2_0(((1.0 - (P_6669.d[12].get() * 1.4)) - (P_6669.d[5].get() * 1.5)), 0, 1);
        c_6677 = self.g_CUR_6032.get(8);
        c2_6678 = self.g_CUR_6032.get(9);
        if (a_6670 < 0.05) {
            return;
        }
        i_6671 = 0;;
        'l1: while (i_6671 < self.g_TRK_6083.len()) {
            'c1: {
                q_6673 = self.g_TRK_6083.get(i_6671);;
                u_6674 = ((s_6668.t_.get() + ((i_6671 as f64) * 5.3)) % 17.0);;
                if (u_6674 > 6.5) {
                    break 'c1;
                }
                j_6672 = 0;;
                'l2: while (j_6672 < 14) {
                    'c2: {
                        y_6675 = ((((s_6668.t_.get() * 9.0) + ((((j_6672 as f64) * q_6673[2]) / 14.0) * 1.7)) + (self.f_hsh_622_1(j_6672) * 2.0)) % q_6673[2]);;
                        if (((u_6674 < 1.0) && (y_6675 > (u_6674 * q_6673[2]))) || ((u_6674 > 5.4) && (y_6675 < ((u_6674 - 5.4) * q_6673[2])))) {
                            break 'c2;
                        }
                        x_6676 = (q_6673[0] + (((if (self.f_hsh_622_0(((j_6672 as f64) * 3.3)) < 0.5) { 0 } else { 1 }) * (if (y_6675 > (q_6673[2] * 0.5)) { 1 } else { 0 })) as f64));;
                        self.f_dot_914_3(x_6676, ((q_6673[1] + 1.0) + y_6675), &(if ((i32i(j_6672) & i32i(1)) != 0) { c_6677.clone() } else { c2_6678.clone() }), (0.62 * a_6670));
                    }
                    j_6672 = j_6672 + 1;
                }
            }
            i_6671 = i_6671 + 1;
        }
    }

    fn f_runnels_950(&self, s_6692: &R<S6>) {
        let mut a_6693: f64 = f64::NAN;
        let mut i_6694: i64 = 0;
        let mut j_6695: i64 = 0;
        let mut q_6696: [f64; 3] = <[f64; 3]>::u();
        let mut n_6697: f64 = f64::NAN;
        let mut y_6698: f64 = f64::NAN;
        let mut x_6699: f64 = f64::NAN;
        let mut m_6700: f64 = f64::NAN;
        let mut c_6701: Arr<f64> = <Arr<f64>>::u();
        let mut k_6702: f64 = f64::NAN;
        a_6693 = (self.f_clamp_2_0((s_6692.L_.r().d[2].get() * 1.2), 0, 1) * s_6692.L_.r().d[12].get());
        m_6700 = s_6692.L_.r().d[16].get();
        c_6701 = self.f_mx_911(&self.g_CUR_6032.get(5), &self.g_CUR_6032.get(9), 0.35);
        if (a_6693 < 0.05) {
            return;
        }
        i_6694 = 0;;
        'l1: while (i_6694 < self.g_RUN_6087.len()) {
            'c1: {
                q_6696 = self.g_RUN_6087.get(i_6694);;
                if ((m_6700 < 0.3) && ((i_6694 % 3) == 1)) {
                    break 'c1;
                }
                n_6697 = q_6696[2];;
                if ((m::abs((q_6696[0] - 76.0)) < 17.0) && (q_6696[1] > 34.0)) {
                    break 'c1;
                }
                j_6695 = 0;;
                'l2: while ((j_6695 as f64) < n_6697) {
                    y_6698 = (q_6696[1] + (j_6695 as f64));;
                    x_6699 = (q_6696[0] + (i64f(m::round((m::sin((((j_6695 as f64) * 0.7) + (i_6694 as f64))) * 0.9))) as f64));;
                    k_6702 = self.f_nz_877_2(((((i_6694 * 40) + (j_6695 * 6)) as f64) - (s_6692.t_.get() * (40.0 + (14.0 * m_6700)))), (i_6694 * 11));;
                    if (k_6702 > (0.52 - (0.12 * m_6700))) {
                        self.f_dot_914_3(x_6699, y_6698, &c_6701, (a_6693 * (0.5 + (0.45 * m_6700))));
                        if ((m_6700 > 0.4) && (k_6702 > 0.5)) {
                            self.f_dot_914_3((x_6699 + 1.0), y_6698, &c_6701, (0.4 * m_6700));
                        }
                    }
                    j_6695 = j_6695 + 1;
                }
            }
            i_6694 = i_6694 + 1;
        }
    }

    fn f_bore_962(&self, s_6787: &R<S6>) -> f64 {
        let mut u_6788: f64 = f64::NAN;
        u_6788 = s_6787.su_.get();
        return (if (u_6788 > 7.8) { 0.0 } else { (self.f_smooth01_150_3(u_6788, 0, 1.4) * (1.0 - self.f_smooth01_150_0(u_6788, 4.2, 7.8))) });
    }

    fn f_clamp_2_3(&self, v_322: f64, a_323: f64, b_324: i64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > (b_324 as f64)) { (b_324 as f64) } else { v_322 }) });
    }

    fn f_beach_944(&self, s_6565: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_GE_5967 = self.g_GE_5967.sl();
        let l_g_GR_5963 = self.g_GR_5963.sl();
        let l_g_PIT_5964 = self.g_PIT_5964.sl();
        let l_g_UPN_5966 = self.g_UPN_5966.sl();
        let l_g_RS_6039 = self.g_RS_6039.sl();
        let l_g_RD_6037 = self.g_RD_6037.sl();
        let l_g_RWt_6038 = self.g_RWt_6038.sl();
        let l_g_RI_6040 = self.g_RI_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6566: R<S10> = <R<S10>>::u();
        let mut x_6567: i64 = 0;
        let mut y_6568: i64 = 0;
        let mut p_6569: i64 = 0;
        let mut i_6570: i64 = 0;
        let mut e_6571: f64 = f64::NAN;
        let mut lev_6572: f64 = f64::NAN;
        let mut d_6573: f64 = f64::NAN;
        let mut r_6574: f64 = f64::NAN;
        let mut g_6575: f64 = f64::NAN;
        let mut b_6576: f64 = f64::NAN;
        let mut n_6577: i64 = 0;
        let mut l_6578: f64 = f64::NAN;
        let mut sw_6579: f64 = f64::NAN;
        let mut t_6580: f64 = f64::NAN;
        let mut q_6581: f64 = f64::NAN;
        let mut ym_6583: f64 = f64::NAN;
        let mut a_6584: f64 = f64::NAN;
        let mut k_6585: f64 = f64::NAN;
        let mut ph_6586: f64 = f64::NAN;
        let mut w_6587: f64 = f64::NAN;
        let mut B_6588: f64 = f64::NAN;
        let mut sn_6589: f64 = f64::NAN;
        let mut wt_6590: f64 = f64::NAN;
        let mut cn_6591: Arr<f64> = <Arr<f64>>::u();
        let mut cf_6592: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6593: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6594: Arr<f64> = <Arr<f64>>::u();
        let mut am_6595: f64 = f64::NAN;
        let mut mu_6597: f64 = f64::NAN;
        let mut xs_6598: i64 = 0;
        let mut front_6599: f64 = f64::NAN;
        let mut j_6600: i64 = 0;
        let mut gl_6601: f64 = f64::NAN;
        let mut cu_6604: f64 = f64::NAN;
        let mut sk_6605: Arr<f64> = <Arr<f64>>::u();
        let mut wat_6607: bool = false;
        let mut sc_6608: [f64; 3] = <[f64; 3]>::u();
        let mut su_6609: f64 = f64::NAN;
        let mut sx_6610: f64 = f64::NAN;
        let mut base_6611: f64 = f64::NAN;
        let mut mc_6612: [f64; 3] = <[f64; 3]>::u();
        let mut l_2_9306: f64 = f64::NAN;
        let mut k_3_9309: f64 = f64::NAN;
        let mut k_4_9310: f64 = f64::NAN;
        let mut w_2_9311: f64 = f64::NAN;
        let mut q_2_9313: f64 = f64::NAN;
        let mut q_3_9314: f64 = f64::NAN;
        let mut a_2_9321: f64 = f64::NAN;
        let mut a_4_9323: f64 = f64::NAN;
        let mut a_5_9324: f64 = f64::NAN;
        let mut a_6_9325: f64 = f64::NAN;
        let mut a_7_9326: f64 = f64::NAN;
        let mut a_8_9327: f64 = f64::NAN;
        let mut a_9_9328: f64 = f64::NAN;
        let mut ym_2_9329: i64 = 0;
        let mut xs_2_9331: i64 = 0;
        P_6566 = s_6565.L_.get();
        sw_6579 = (0.05 + (0.05 * P_6566.d[0].get()));
        t_6580 = s_6565.t_.get();
        B_6588 = self.f_bore_962(&s_6565);
        sn_6589 = P_6566.d[5].get();
        wt_6590 = P_6566.d[12].get();
        cn_6591 = self.g_CUR_6032.get(4);
        cf_6592 = self.g_CUR_6032.get(3);
        cr_6593 = self.g_CUR_6032.get(5);
        sl_6594 = self.g_CUR_6032.get(2);
        am_6595 = P_6566.d[0].get();
        mu_6597 = P_6566.d[16].get();
        cu_6604 = P_6566.d[10].get();
        sk_6605 = self.g_CUR_6032.get(1);
        sc_6608 = [self.g_CUR_6032.at(13).get(0), self.g_CUR_6032.at(13).get(1), self.g_CUR_6032.at(13).get(2)];
        su_6609 = (m::max(l_g_HW_6034.get(1), (l_g_HW_6034.get(2) * 0.9)) * (0.15 + (0.85 * { let t0 = s_6565.sun_.get(); if tr(t0) { t0 } else { 0.0 } })));
        sx_6610 = (if (l_g_HW_6034.get(1) > l_g_HW_6034.get(2)) { 35.5 } else { 38.0 });
        base_6611 = ((P_6566.d[17].get() + (sw_6579 * m::sin((t_6580 * 0.7)))) + (0.02 * m::sin((t_6580 * 1.9))));
        mc_6612 = [((self.g_CUR_6032.at(10).get(0) * 0.62) + (cn_6591.get(0) * 0.38)), ((self.g_CUR_6032.at(10).get(1) * 0.62) + (cn_6591.get(1) * 0.38)), ((self.g_CUR_6032.at(10).get(2) * 0.62) + (cn_6591.get(2) * 0.38))];
        s_6565.lv_.set(base_6611);;
        front_6599 = (if (s_6565.su_.get() < 8.4) { self.f_front9_961(&s_6565) } else { 300.0 });;
        y_6568 = 46;;
        'l1: while (y_6568 < 64) {
            x_6567 = 0;;
            'l2: while (x_6567 < 128) {
                'c2: {
                    p_6569 = ((y_6568 * 128) + x_6567);;
                    if (l_g_MT_5969.geti(p_6569) != 0) {
                        break 'c2;
                    }
                    i_6570 = (p_6569 * 3);;
                    e_6571 = l_g_GE_5967.get(p_6569);;
                    lev_6572 = (base_6611 + ((0.035 * m::sin(((((x_6567 as f64) * 0.21) + (t_6580 * 0.8)) + (y_6568 as f64)))) * am_6595));;
                    if ((x_6567 > 24) && (B_6588 > 0.01)) {
                        lev_6572 = (lev_6572 + ((B_6588 * 0.26) * ((if ((x_6567 as f64) < front_6599) { 1 } else { 0 }) as f64)));;
                    } else {
                        lev_6572 = (lev_6572 + (B_6588 * 0.1));;
                    }
                    if ((x_6567 > 44) && (y_6568 > 53)) {
                        lev_6572 = (lev_6572 + (mu_6597 * 0.42));;
                    }
                    d_6573 = (lev_6572 - e_6571);;
                    if ((y_6568 < 49) && (x_6567 < 46)) {
                        d_6573 = m::max(d_6573, 0.3);;
                    }
                    wat_6607 = (d_6573 > 0.0);;
                    l_6578 = (((0.72 + (l_g_GR_5963.get(p_6569) * 1.1)) + ((self.f_nz_877_2(((x_6567 as f64) * 1.6), (y_6568 * 6)) - 0.5) * (if (x_6567 > 52) { 0.24 } else { 0.12 }))) - (0.16 * l_g_HW_6034.get(1)));;
                    if (cu_6604 > 0.02) {
                        k_6585 = self.f_clamp_2_0(((self.f_nz_877_1(((((x_6567 as f64) * 0.62) - ((y_6568 as f64) * 0.5)) - (s_6565.dr_.get() * 0.93)), (12.0 + ((y_6568 as f64) * 0.12))) - 0.5) * 7.0), 0, 1);;
                        l_6578 = (l_6578 - ((0.3 * cu_6604) * k_6585));;
                    }
                    if ((P_6566.d[14].get() > 0.05) && (e_6571 > 0.9)) {
                        l_6578 = (l_6578 + (l_g_PIT_5964.get(p_6569) * P_6566.d[14].get()));;
                    }
                    w_6587 = self.f_clamp_2_0((1.0 + (d_6573 * 2.6)), 0, 1);;
                    if ((y_6568 > 57) && (x_6567 > 50)) {
                        w_6587 = (w_6587 * 0.8);;
                    }
                    q_6581 = self.f_clamp_2_0((P_6566.d[18].get() + ((0.6 * l_g_HW_6034.get(2)) * (1.0 - sn_6589))), 0, 1);;
                    if (q_6581 > 0.02) {
                        w_6587 = m::max(w_6587, self.f_clamp_2_2((((q_6581 * 1.5) - (0.75 * self.f_nz_877_2((((x_6567 as f64) * 1.7) + 30.0), (y_6568 * 5)))) + 0.05), 0, 0.95));;
                    }
                    w_2_9311 = m::max(w_6587, (wt_6590 * self.f_clamp_2_0((1.5 - (l_g_UPN_5966.get(p_6569) * 0.7)), 0, 1)));;
                    l_2_9306 = self.f_clamp_2_0(l_6578, 0, 1);;
                    n_6577 = ((i32f((l_2_9306 * ((40 - 1) as f64))) | i32i(0)) * 3);;
                    if ((((sn_6589 > 0.02) && !wat_6607) && ((w_2_9311 - (wt_6590 * 0.6)) < 0.8)) && ((l_g_UPN_5966.get(p_6569) * 0.75) < sn_6589)) {
                        r_6574 = l_g_RS_6039.get(n_6577);;
                        g_6575 = l_g_RS_6039.get((n_6577 + 1));;
                        b_6576 = l_g_RS_6039.get((n_6577 + 2));;
                        w_2_9311 = 0.0;;
                    } else {
                        r_6574 = (l_g_RD_6037.get(n_6577) + ((l_g_RWt_6038.get(n_6577) - l_g_RD_6037.get(n_6577)) * w_2_9311));;
                        g_6575 = (l_g_RD_6037.get((n_6577 + 1)) + ((l_g_RWt_6038.get((n_6577 + 1)) - l_g_RD_6037.get((n_6577 + 1))) * w_2_9311));;
                        b_6576 = (l_g_RD_6037.get((n_6577 + 2)) + ((l_g_RWt_6038.get((n_6577 + 2)) - l_g_RD_6037.get((n_6577 + 2))) * w_2_9311));;
                        if ((sn_6589 > 0.3) && !wat_6607) {
                            k_3_9309 = (0.4 * sn_6589);;
                            r_6574 = (r_6574 + ((l_g_RI_6040.get(n_6577) - r_6574) * k_3_9309));;
                            g_6575 = (g_6575 + ((l_g_RI_6040.get((n_6577 + 1)) - g_6575) * k_3_9309));;
                            b_6576 = (b_6576 + ((l_g_RI_6040.get((n_6577 + 2)) - b_6576) * k_3_9309));;
                        }
                    }
                    gl_6601 = (if wat_6607 { (0.5 + (0.16 * (1.0 - m::min(1.0, (am_6595 * 1.6))))) } else { (if (w_2_9311 > 0.4) { ((w_2_9311 - 0.4) * 0.95) } else { 0.0 }) });;
                    if wat_6607 {
                        q_2_9313 = self.f_clamp_2_0((((y_6568 - 46) as f64) / 12.0), 0, 1);;
                        a_6584 = self.f_clamp_2_2((0.55 + (d_6573 * 2.6)), 0, 0.95);;
                        r_6574 = (r_6574 + (((cf_6592.get(0) + ((cn_6591.get(0) - cf_6592.get(0)) * q_2_9313)) - r_6574) * a_6584));;
                        g_6575 = (g_6575 + (((cf_6592.get(1) + ((cn_6591.get(1) - cf_6592.get(1)) * q_2_9313)) - g_6575) * a_6584));;
                        b_6576 = (b_6576 + (((cf_6592.get(2) + ((cn_6591.get(2) - cf_6592.get(2)) * q_2_9313)) - b_6576) * a_6584));;
                        if ((mu_6597 > 0.02) && (x_6567 > 20)) {
                            a_2_9321 = ((mu_6597 * 0.7) * m::min(1.0, (((x_6567 - 20) as f64) / 30.0)));;
                            r_6574 = (r_6574 + ((mc_6612[0] - r_6574) * a_2_9321));;
                            g_6575 = (g_6575 + ((mc_6612[1] - g_6575) * a_2_9321));;
                            b_6576 = (b_6576 + ((mc_6612[2] - b_6576) * a_2_9321));;
                        }
                    }
                    if (gl_6601 > 0.02) {
                        if (y_6568 > 53) {
                            ym_6583 = (if (x_6567 < 44) { (53.0 - (((y_6568 - 54) as f64) * 1.7)) } else { (56.0 - (((y_6568 - 57) as f64) * 2.4)) });;
                            ym_2_9329 = (if (ym_6583 < 1.0) { 1 } else { (i32f(ym_6583) | i32i(0)) });;
                            xs_6598 = (x_6567 + (if wat_6607 { i64f(m::round(((self.f_nz_877_2((((x_6567 * 4) as f64) + (t_6580 * 9.0)), (y_6568 * 11)) - 0.5) * 3.4))) } else { 0 }));;
                            xs_2_9331 = (if (xs_6598 < 0) { 0 } else { (if (xs_6598 > 127) { 127 } else { xs_6598 }) });;
                            j_6600 = (((ym_2_9329 * 128) + xs_2_9331) * 3);;
                            r_6574 = (r_6574 + (((l_g_fb_5.geti(j_6600) as f64) - r_6574) * gl_6601));;
                            g_6575 = (g_6575 + (((l_g_fb_5.geti((j_6600 + 1)) as f64) - g_6575) * gl_6601));;
                            b_6576 = (b_6576 + (((l_g_fb_5.geti((j_6600 + 2)) as f64) - b_6576) * gl_6601));;
                        } else {
                            r_6574 = (r_6574 + (((sl_6594.get(0) - r_6574) * gl_6601) * 0.7));;
                            g_6575 = (g_6575 + (((sl_6594.get(1) - g_6575) * gl_6601) * 0.7));;
                            b_6576 = (b_6576 + (((sl_6594.get(2) - b_6576) * gl_6601) * 0.7));;
                        }
                    }
                    if wat_6607 {
                        ph_6586 = (((m::pow(((y_6568 - 45) as f64), 0.72) * 2.5) - (s_6565.wv_.get() * 2.0)) + (self.f_nz_877_2(((x_6567 as f64) * 1.4), ((y_6568 * 2) + 9)) * 2.4));;
                        q_3_9314 = m::sin(ph_6586);;
                        if ((x_6567 < 50) && (am_6595 > 0.05)) {
                            if ((q_3_9314 > 0.72) && (d_6573 > 0.05)) {
                                a_4_9323 = ((m::min(0.8, ((q_3_9314 - 0.72) * 3.4)) * m::min(1.0, (am_6595 * 1.2))) * (if (y_6568 < 50) { 0.6 } else { 1.0 }));;
                                if (self.f_nz_877_2((((x_6567 * 3) as f64) + (t_6580 * 2.0)), (y_6568 * 7)) > (0.62 - (0.3 * am_6595))) {
                                    r_6574 = (r_6574 + ((cr_6593.get(0) - r_6574) * a_4_9323));;
                                    g_6575 = (g_6575 + ((cr_6593.get(1) - g_6575) * a_4_9323));;
                                    b_6576 = (b_6576 + ((cr_6593.get(2) - b_6576) * a_4_9323));;
                                }
                            } else {
                                if ((q_3_9314 < 0.0) && (q_3_9314 > (-0.6))) {
                                    a_5_9324 = (0.18 * m::min(1.0, am_6595));;
                                    r_6574 = (r_6574 + ((cf_6592.get(0) - r_6574) * a_5_9324));;
                                    g_6575 = (g_6575 + ((cf_6592.get(1) - g_6575) * a_5_9324));;
                                    b_6576 = (b_6576 + ((cf_6592.get(2) - b_6576) * a_5_9324));;
                                }
                            }
                        }
                        if ((d_6573 < (0.05 + (0.03 * am_6595))) && (self.f_nz_877_2((((x_6567 * 5) as f64) + (t_6580 * 1.3)), (y_6568 * 13)) > 0.36)) {
                            a_6_9325 = (0.72 * self.f_clamp_2_3(((am_6595 * 1.5) + B_6588), 0.2, 1));;
                            r_6574 = (r_6574 + ((cr_6593.get(0) - r_6574) * a_6_9325));;
                            g_6575 = (g_6575 + ((cr_6593.get(1) - g_6575) * a_6_9325));;
                            b_6576 = (b_6576 + ((cr_6593.get(2) - b_6576) * a_6_9325));;
                        }
                        if (((mu_6597 > 0.3) && (x_6567 > 44)) && (y_6568 > 53)) {
                            k_4_9310 = self.f_nz_877_2((((x_6567 * 5) as f64) - (t_6580 * 20.0)), (y_6568 * 19));;
                            if (k_4_9310 > 0.66) {
                                a_7_9326 = (0.55 * mu_6597);;
                                r_6574 = (r_6574 + ((cr_6593.get(0) - r_6574) * a_7_9326));;
                                g_6575 = (g_6575 + ((cr_6593.get(1) - g_6575) * a_7_9326));;
                                b_6576 = (b_6576 + ((cr_6593.get(2) - b_6576) * a_7_9326));;
                            }
                        }
                    }
                    if (((su_6609 > 0.05) && (wat_6607 || (w_2_9311 > 0.75))) && (x_6567 < 60)) {
                        a_8_9327 = (m::abs((((x_6567 as f64) + 0.5) - sx_6610)) / (2.6 + (((y_6568 - 46) as f64) * 0.5)));;
                        if ((a_8_9327 < 1.0) && (self.f_nz_877_2((((x_6567 * 4) as f64) + (t_6580 * 5.0)), (y_6568 * 13)) > (0.26 + (a_8_9327 * 0.4)))) {
                            a_9_9328 = ((su_6609 * (0.85 - (a_8_9327 * 0.5))) * (if wat_6607 { 1.0 } else { 0.55 }));;
                            r_6574 = (r_6574 + ((sc_6608[0] - r_6574) * a_9_9328));;
                            g_6575 = (g_6575 + ((sc_6608[1] - g_6575) * a_9_9328));;
                            b_6576 = (b_6576 + ((sc_6608[2] - b_6576) * a_9_9328));;
                        }
                    }
                    l_g_fb_5.set(i_6570, r_6574);;
                    l_g_fb_5.set((i_6570 + 1), g_6575);;
                    l_g_fb_5.set((i_6570 + 2), b_6576);;
                }
                x_6567 = x_6567 + 1;
            }
            y_6568 = y_6568 + 1;
        }
    }

    fn f_castShadow_945(&self, s_6613: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let mut a_6614: f64 = f64::NAN;
        let mut x_6615: i64 = 0;
        let mut y_6616: i64 = 0;
        let mut p_6617: i64 = 0;
        let mut u_6618: f64 = f64::NAN;
        let mut c_6619: Arr<f64> = <Arr<f64>>::u();
        a_6614 = ((l_g_HW_6034.get(1) * { let t0 = s_6613.sun_.get(); if tr(t0) { t0 } else { 0.0 } }) * 0.5);
        if (a_6614 < 0.02) {
            return;
        }
        c_6619 = self.g_CUR_6032.get(11);
        y_6616 = 58;;
        'l1: while (y_6616 < 64) {
            x_6615 = 50;;
            'l2: while (x_6615 < 128) {
                'c2: {
                    p_6617 = ((y_6616 * 128) + x_6615);;
                    if (l_g_MT_5969.geti(p_6617) != 0) {
                        break 'c2;
                    }
                    u_6618 = (((x_6615 as f64) - (((y_6616 - 56) as f64) * 2.6)) % 21.0);;
                    if (u_6618 < 0.0) {
                        u_6618 = (u_6618 + 21.0);;
                    }
                    if (u_6618 < 12.0) {
                        self.f_bl_913_0((p_6617 * 3), c_6619.get(0), c_6619.get(1), c_6619.get(2), (a_6614 * m::min(m::min(1.0, ((12.0 - u_6618) / 2.0)), ((u_6618 + 1.0) / 2.0))));
                    } else {
                        self.f_bl_913_0((p_6617 * 3), self.g_CUR_6032.at(8).get(0), self.g_CUR_6032.at(8).get(1), self.g_CUR_6032.at(8).get(2), (a_6614 * 0.35));
                    }
                }
                x_6615 = x_6615 + 1;
            }
            y_6616 = y_6616 + 1;
        }
    }

    fn f_bl_913_2(&self, i_6369: i64, r_6370: i64, g_6371: i64, b_6372: i64, a_6373: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6369; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_6370 - l_g_fb_5.geti(i_6369)) as f64) * a_6373)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6369 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_6371 - l_g_fb_5.geti((i_6369 + 1))) as f64) * a_6373)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6369 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_6372 - l_g_fb_5.geti((i_6369 + 2))) as f64) * a_6373)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_gateLight_973(&self, s_6906: &R<S6>) {
        let l_g_HW_6034 = self.g_HW_6034.sl();
        let mut a_6907: f64 = f64::NAN;
        let mut x_6908: i64 = 0;
        let mut y_6909: i64 = 0;
        let mut w_6910: f64 = f64::NAN;
        let mut k_6911: f64 = f64::NAN;
        a_6907 = ((s_6906.cg_.r().get(40) * (l_g_HW_6034.get(2) + (l_g_HW_6034.get(1) * 0.7))) * (1.0 - s_6906.L_.r().d[16].get()));
        if ((a_6907 < 0.03) || (s_6906.b_.r().get(7) < 0.6)) {
            return;
        }
        y_6909 = 58;;
        'l1: while (y_6909 < 64) {
            w_6910 = (3.0 + (((y_6909 - 57) as f64) * 0.45));;
            x_6908 = i64f(m::floor((76.0 - w_6910)));;
            'l2: while ((x_6908 as f64) < (76.0 + w_6910)) {
                k_6911 = self.f_nz_877_1((((x_6908 * 5) as f64) + (s_6906.t_.get() * 7.0)), (((y_6909 * 17) as f64) - (s_6906.t_.get() * 2.0)));;
                if (k_6911 > 0.36) {
                    self.f_bl_913_2((((y_6909 * 128) + x_6908) * 3), 255, 206, 116, (a_6907 * (0.72 - (((y_6909 - 58) as f64) * 0.07))));
                }
                x_6908 = x_6908 + 1;
            }
            y_6909 = y_6909 + 1;
        }
    }

    fn f_slides_951(&self, s_6703: &R<S6>) {
        let mut i_6704: i64 = 0;
        let mut j_6705: i64 = 0;
        let mut q_6706: [f64; 3] = <[f64; 3]>::u();
        let mut T_6707: f64 = f64::NAN;
        let mut v_6708: f64 = f64::NAN;
        let mut y_6709: f64 = f64::NAN;
        let mut x_6710: f64 = f64::NAN;
        let mut u_6711: f64 = f64::NAN;
        let mut c_6712: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6713: Arr<f64> = <Arr<f64>>::u();
        c_6712 = self.g_CUR_6032.get(9);
        c2_6713 = self.g_CUR_6032.get(11);
        i_6704 = 0;;
        'l1: while (i_6704 < 9) {
            'c1: {
                if (i_6704 < 8) {
                    T_6707 = vg(&self.g_STAND_5955.atf(s_6703.sc_.get()), i_6704);;
                    if !((T_6707 < (s_6703.b_.r().get(i_6704) - 0.005)) && (s_6703.ch_.get() > vg(&self.g_FALLAT_5956, i_6704))) {
                        break 'c1;
                    }
                    q_6706 = self.g_SLD_6089.get(i_6704);;
                } else {
                    if !tr(s_6703.sl_.get()) {
                        break 'c1;
                    }
                    q_6706 = [107.0, ((61 - 16) as f64), 16.0];;
                }
                v_6708 = (if (i_6704 < 8) { s_6703.b_.r().get(i_6704) } else { (s_6703.e_.get() / 3.0) });;
                j_6705 = 0;;
                'l2: while (j_6705 < 22) {
                    u_6711 = (((s_6703.t_.get() * (1.1 + (0.4 * self.f_hsh_622_1(j_6705)))) + self.f_hsh_622_0(((j_6705 as f64) * 4.7))) % 1.0);;
                    y_6709 = ((q_6706[1] + (q_6706[2] * (1.0 - v_6708))) + (((u_6711 * u_6711) * q_6706[2]) * v_6708));;
                    x_6710 = (q_6706[0] + ((self.f_hsh_622_0((((j_6705 as f64) * 2.9) + (i_6704 as f64))) - 0.5) * (5.0 + (9.0 * u_6711))));;
                    self.f_dot_914_3(x_6710, y_6709, &(if ((i32i(j_6705) & i32i(1)) != 0) { c_6712.clone() } else { c2_6713.clone() }), 0.9);
                    if ((j_6705 % 3) == 0) {
                        self.f_dot_914_3((x_6710 + 1.0), y_6709, &c_6712, 0.8);
                    }
                    j_6705 = j_6705 + 1;
                }
            }
            i_6704 = i_6704 + 1;
        }
    }

    fn f_dot_914_4(&self, x_6374: f64, y_6375: i64, c_6376: [f64; 3], a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = i64f(m::floor(x_6374));;
        y_2_9201 = y_6375;;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376[0], c_6376[1], c_6376[2], (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_splashFan_947_0(&self, s_6651: &R<S6>, x0_6652: f64, y0_6653: f64, v_6654: f64, h_6655: i64, sd_6656: i64) {
        let mut i_6657: i64 = 0;
        let mut j_6658: i64 = 0;
        let mut q_6659: f64 = f64::NAN;
        let mut n_6660: f64 = f64::NAN;
        let mut r_6661: f64 = f64::NAN;
        let mut x_6662: f64 = f64::NAN;
        let mut y_6663: f64 = f64::NAN;
        let mut cr_6664: Arr<f64> = <Arr<f64>>::u();
        let mut cn_6665: Arr<f64> = <Arr<f64>>::u();
        let mut g_6666: f64 = f64::NAN;
        let mut a_6667: f64 = f64::NAN;
        if ((v_6654 < 0.0) || (v_6654 > 1.7)) {
            return;
        }
        cr_6664 = self.g_CUR_6032.get(5);
        cn_6665 = self.f_mx_911(&self.g_CUR_6032.get(4), &self.g_CUR_6032.get(5), 0.55);
        g_6666 = m::sin((m::min(1.0, (v_6654 / 1.5)) * 3.141592653589793));
        a_6667 = (1.0 - self.f_smooth01_150_0(v_6654, 0.95, 1.7));
        i_6657 = 0;;
        'l1: while (i_6657 < 17) {
            q_6659 = (((i_6657 - 8) as f64) / 8.0);;
            n_6660 = ((((h_6655 as f64) * (0.45 + (0.7 * self.f_hsh_622_0((((i_6657 as f64) * 3.7) + (sd_6656 as f64)))))) * (1.0 - (0.45 * m::abs(q_6659)))) * g_6666);;
            j_6658 = 0;;
            'l2: while ((j_6658 as f64) < n_6660) {
                'c2: {
                    r_6661 = ((j_6658 as f64) / n_6660);;
                    x_6662 = ((x0_6652 + (q_6659 * (3.0 + ((j_6658 as f64) * 0.62)))) + (v_6654 * 3.0));;
                    y_6663 = (((y0_6653 - (j_6658 as f64)) + ((v_6654 * v_6654) * 3.0)) + (r_6661 * 0.0));;
                    if ((r_6661 > 0.62) && (self.f_hsh_622_1((((i_6657 * 9) + j_6658) + sd_6656)) < ((r_6661 - 0.5) * 1.4))) {
                        break 'c2;
                    }
                    self.f_dot_914_3(x_6662, y_6663, &(if ((r_6661 < 0.3) && (self.f_hsh_622_1((i_6657 + (j_6658 * 3))) < 0.4)) { cn_6665.clone() } else { cr_6664.clone() }), (a_6667 * (1.0 - (r_6661 * 0.3))));
                    if ((r_6661 < 0.5) && ((h_6655 as f64) > 8.5)) {
                        self.f_dot_914_3((x_6662 + 1.0), y_6663, &cr_6664, (a_6667 * 0.9));
                    }
                }
                j_6658 = j_6658 + 1;
            }
            i_6657 = i_6657 + 1;
        }
    }

    fn f_slump_971(&self, s_6880: &R<S6>) {
        let mut P_6881: R<S10> = <R<S10>>::u();
        let mut a_6882: f64 = f64::NAN;
        let mut wh_6883: f64 = f64::NAN;
        let mut u_6884: f64 = f64::NAN;
        let mut n_6885: i64 = 0;
        let mut q_6886: [f64; 3] = <[f64; 3]>::u();
        let mut x_6887: i64 = 0;
        let mut y_6888: i64 = 0;
        let mut y0_6889: f64 = f64::NAN;
        let mut h_6890: f64 = f64::NAN;
        let mut i_6891: i64 = 0;
        let mut k_6892: i64 = 0;
        let mut c_6893: Ta<f64> = <Ta<f64>>::u();
        let mut T_6894: i64 = 0;
        let mut k_3_9479: f64 = f64::NAN;
        P_6881 = s_6880.L_.get();
        a_6882 = m::max(P_6881.d[16].get(), (if (s_6880.sc_.get() == 11.0) { (P_6881.d[8].get() * 0.8) } else { 0.0 }));
        wh_6883 = m::max(P_6881.d[5].get(), P_6881.d[19].get());
        T_6894 = (if (a_6882 > wh_6883) { 7 } else { 11 });
        if (m::max(a_6882, wh_6883) < 0.5) {
            return;
        }
        u_6884 = (s_6880.t_.get() % (T_6894 as f64));;
        n_6885 = (i64f(m::floor((s_6880.t_.get() / (T_6894 as f64)))) % 6);;
        if (u_6884 > 3.4) {
            return;
        }
        q_6886 = self.g_SLP_6116.get(n_6885);;
        y0_6889 = (q_6886[1] + (if (u_6884 < 0.5) { (u_6884 * 2.0) } else { (1.0 + (((u_6884 - 0.5) * (u_6884 - 0.5)) * 12.0)) }));;
        x_6887 = (-7);;
        'l1: while (x_6887 < 8) {
            h_6890 = (((4.2 - ((x_6887.abs() as f64) * 0.42)) * (0.7 + (0.7 * self.f_hsh_622_0((((x_6887 as f64) * 3.7) + (n_6885 as f64)))))) + (m::min(5.0, ((if (u_6884 > 0.5) { (u_6884 - 0.5) } else { 0.0 }) * 4.0)) * self.f_hsh_622_0((((x_6887 as f64) * 5.1) + ((n_6885 * 3) as f64)))));;
            i_6891 = 0;;
            'l2: while ((i_6891 as f64) < h_6890) {
                'c2: {
                    y_6888 = i64f(m::round(((y0_6889 - (i_6891 as f64)) + (self.f_hsh_622_0((((x_6887 as f64) * 1.9) + (n_6885 as f64))) * 2.0))));;
                    if (((y_6888 as f64) < (q_6886[1] - 1.0)) || ((y_6888 as f64) > q_6886[2])) {
                        break 'c2;
                    }
                    k_6892 = (i64f(m::floor((self.f_clamp_2_0((((0.72 - ((i_6891 as f64) * 0.1)) - ((x_6887 as f64) * 0.025)) + (0.2 * (self.f_hsh_622_1(((x_6887 * 7) + (i_6891 * 3))) - 0.5))), 0, 1) * ((40 - 1) as f64)))) * 3);;
                    c_6893 = (if (wh_6883 > a_6882) { self.g_RS_6039.clone() } else { self.g_RWt_6038.clone() });;
                    self.f_dot_914_4((q_6886[0] + (x_6887 as f64)), y_6888, [c_6893.get(k_6892), c_6893.get((k_6892 + 1)), c_6893.get((k_6892 + 2))], m::min(1.0, (u_6884 * 4.0)));
                }
                i_6891 = i_6891 + 1;
            }
            x_6887 = x_6887 + 1;
        }
        k_3_9479 = (0.5 + m::sqrt(((q_6886[2] - q_6886[1]) / 12.0)));;
        if (q_6886[2] > 50.0) {
            self.f_splashFan_947_0(&s_6880, q_6886[0], q_6886[2], ((u_6884 - k_3_9479) * 1.3), 8, n_6885);
        }
    }

    fn f_RSW_969(&self) -> Arr<f64> {
        let l_g_RS_6039 = self.g_RS_6039.sl();
        let mut i_6868: i64 = 0;
        i_6868 = ((40 - 1) * 3);
        return Arr::<f64>::of(vec![l_g_RS_6039.get(i_6868), l_g_RS_6039.get((i_6868 + 1)), l_g_RS_6039.get((i_6868 + 2))]);
    }

    fn f_treasures_965(&self, s_6814: &R<S6>) {
        let l_g_PL_6035 = self.g_PL_6035.sl();
        let mut i_6815: i64 = 0;
        let mut q_6816: [f64; 4] = <[f64; 4]>::u();
        let mut c_6817: Arr<f64> = <Arr<f64>>::u();
        let mut r_6818: [f64; 3] = <[f64; 3]>::u();
        let mut sn_6819: f64 = f64::NAN;
        let mut dn_6820: f64 = f64::NAN;
        let mut W3S_6821: Arr<f64> = <Arr<f64>>::u();
        let mut g_6822: f64 = f64::NAN;
        let mut h_6823: f64 = f64::NAN;
        let mut h_2_9446: Arr<f64> = <Arr<f64>>::u();
        sn_6819 = self.f_clamp_2_2((s_6814.L_.r().d[5].get() * 1.3), 0, 0.9);
        dn_6820 = (1.0 - (0.75 * s_6814.L_.r().d[16].get()));
        W3S_6821 = self.f_RSW_969();
        i_6815 = 0;;
        'l1: while (i_6815 < self.g_TRE_6108.len()) {
            q_6816 = self.g_TRE_6108.get(i_6815);;
            r_6818 = self.g_INL_5978.getf(q_6816[2]);;
            c_6817 = self.f_mx_911(&Arr::<f64>::of(vec![m::min(255.0, (r_6818[0] * l_g_PL_6035.get(0))), m::min(255.0, (r_6818[1] * l_g_PL_6035.get(1))), m::min(255.0, (r_6818[2] * l_g_PL_6035.get(2)))]), &W3S_6821, sn_6819);;
            if (q_6816[3] == 0.0) {
                self.f_dot_914_3(q_6816[0], q_6816[1], &c_6817, dn_6820);
                self.f_dot_914_3((q_6816[0] + 1.0), q_6816[1], &self.f_mx_911(&c_6817, &self.g_CUR_6032.get(10), 0.3), dn_6820);
                g_6822 = m::max(0.0, m::sin(((s_6814.t_.get() * 0.9) + ((i_6815 as f64) * 2.1))));;
                h_6823 = (((((g_6822 * g_6822) * g_6822) * (1.0 - sn_6819)) * (0.4 + (0.6 * s_6814.sun_.get()))) * dn_6820);;
                if (h_6823 > 0.05) {
                    self.f_dot_914_3(q_6816[0], q_6816[1], &self.g_CUR_6032.get(13), h_6823);
                }
            } else {
                h_2_9446 = self.f_mx_911(&c_6817, &self.g_CUR_6032.get(10), 0.45);;
                self.f_dot_914_3((q_6816[0] - 1.0), q_6816[1], &c_6817, dn_6820);
                self.f_dot_914_3(q_6816[0], q_6816[1], &h_2_9446, dn_6820);
                self.f_dot_914_3((q_6816[0] + 1.0), q_6816[1], &c_6817, dn_6820);
                if (q_6816[3] == 1.0) {
                    self.f_dot_914_3((q_6816[0] - 1.0), (q_6816[1] - 1.0), &c_6817, dn_6820);
                    self.f_dot_914_3(q_6816[0], (q_6816[1] - 1.0), &c_6817, dn_6820);
                    self.f_dot_914_3((q_6816[0] + 1.0), (q_6816[1] - 1.0), &self.f_mx_911(&c_6817, &self.g_CUR_6032.get(10), 0.2), dn_6820);
                }
            }
            i_6815 = i_6815 + 1;
        }
    }

    fn f_nz_877_3(&self, x_6133: i64, y_6134: f64) -> f64 {
        let l_g_NZ_5958 = self.g_NZ_5958.sl();
        return l_g_NZ_5958.get((((i32i((i32f((y_6134 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6133 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_splashFan_947_1(&self, s_6651: &R<S6>, x0_6652: i64, y0_6653: i64, v_6654: f64, h_6655: f64, sd_6656: i64) {
        let mut i_6657: i64 = 0;
        let mut j_6658: i64 = 0;
        let mut q_6659: f64 = f64::NAN;
        let mut n_6660: f64 = f64::NAN;
        let mut r_6661: f64 = f64::NAN;
        let mut x_6662: f64 = f64::NAN;
        let mut y_6663: f64 = f64::NAN;
        let mut cr_6664: Arr<f64> = <Arr<f64>>::u();
        let mut cn_6665: Arr<f64> = <Arr<f64>>::u();
        let mut g_6666: f64 = f64::NAN;
        let mut a_6667: f64 = f64::NAN;
        if ((v_6654 < 0.0) || (v_6654 > 1.7)) {
            return;
        }
        cr_6664 = self.g_CUR_6032.get(5);
        cn_6665 = self.f_mx_911(&self.g_CUR_6032.get(4), &self.g_CUR_6032.get(5), 0.55);
        g_6666 = m::sin((m::min(1.0, (v_6654 / 1.5)) * 3.141592653589793));
        a_6667 = (1.0 - self.f_smooth01_150_0(v_6654, 0.95, 1.7));
        i_6657 = 0;;
        'l1: while (i_6657 < 17) {
            q_6659 = (((i_6657 - 8) as f64) / 8.0);;
            n_6660 = (((h_6655 * (0.45 + (0.7 * self.f_hsh_622_0((((i_6657 as f64) * 3.7) + (sd_6656 as f64)))))) * (1.0 - (0.45 * m::abs(q_6659)))) * g_6666);;
            j_6658 = 0;;
            'l2: while ((j_6658 as f64) < n_6660) {
                'c2: {
                    r_6661 = ((j_6658 as f64) / n_6660);;
                    x_6662 = (((x0_6652 as f64) + (q_6659 * (3.0 + ((j_6658 as f64) * 0.62)))) + (v_6654 * 3.0));;
                    y_6663 = ((((y0_6653 - j_6658) as f64) + ((v_6654 * v_6654) * 3.0)) + (r_6661 * 0.0));;
                    if ((r_6661 > 0.62) && (self.f_hsh_622_1((((i_6657 * 9) + j_6658) + sd_6656)) < ((r_6661 - 0.5) * 1.4))) {
                        break 'c2;
                    }
                    self.f_dot_914_3(x_6662, y_6663, &(if ((r_6661 < 0.3) && (self.f_hsh_622_1((i_6657 + (j_6658 * 3))) < 0.4)) { cn_6665.clone() } else { cr_6664.clone() }), (a_6667 * (1.0 - (r_6661 * 0.3))));
                    if ((r_6661 < 0.5) && (h_6655 > 8.5)) {
                        self.f_dot_914_3((x_6662 + 1.0), y_6663, &cr_6664, (a_6667 * 0.9));
                    }
                }
                j_6658 = j_6658 + 1;
            }
            i_6657 = i_6657 + 1;
        }
    }

    fn f_swell_963(&self, s_6789: &R<S6>) {
        let mut F_6790: f64 = f64::NAN;
        let mut amp_6791: f64 = f64::NAN;
        let mut x_6792: i64 = 0;
        let mut y_6793: i64 = 0;
        let mut k_6794: f64 = f64::NAN;
        let mut h_6795: f64 = f64::NAN;
        let mut top_6796: i64 = 0;
        let mut yb_6797: f64 = f64::NAN;
        let mut i_6798: i64 = 0;
        let mut q_6799: i64 = 0;
        let mut cr_6800: Arr<f64> = <Arr<f64>>::u();
        let mut cn_6801: Arr<f64> = <Arr<f64>>::u();
        let mut cf_6802: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6803: Arr<f64> = <Arr<f64>>::u();
        let mut c_6804: Arr<f64> = <Arr<f64>>::u();
        let mut a_6805: f64 = f64::NAN;
        if (s_6789.su_.get() > 4.2) {
            return;
        }
        F_6790 = self.f_front9_961(&s_6789);
        amp_6791 = ((self.f_smooth01_150_0(s_6789.su_.get(), 0.1, 0.8) * (1.0 - self.f_smooth01_150_2(F_6790, 92, 116))) * (0.75 + (0.45 * s_6789.L_.r().d[0].get())));
        cr_6800 = self.g_CUR_6032.get(5);
        cn_6801 = self.g_CUR_6032.get(4);
        cf_6802 = self.f_mx_911(&self.g_CUR_6032.get(3), &self.g_CUR_6032.get(4), 0.4);
        cm_6803 = self.f_mx_911(&self.g_CUR_6032.get(4), &self.g_CUR_6032.get(5), 0.25);
        if (amp_6791 < 0.05) {
            return;
        }
        x_6792 = 4.max(i64f(m::floor((F_6790 - 23.0))));;
        'l1: while (((x_6792 as f64) <= (F_6790 + 1.0)) && (x_6792 < 128)) {
            'c1: {
                k_6794 = (F_6790 - (x_6792 as f64));;
                h_6795 = (((4.6 * amp_6791) * (if (k_6794 < 1.6) { ((k_6794 + 1.2) / 2.8) } else { m::exp(((-(k_6794 - 1.6)) / 8.0)) })) + ((self.f_nz_877_2((((x_6792 * 5) as f64) - (s_6789.t_.get() * 3.0)), 12) - 0.5) * 1.1));;
                if (h_6795 < 0.7) {
                    break 'c1;
                }
                yb_6797 = (if (x_6792 < 44) { (56.0 + (((x_6792 - 14) as f64) * 0.05)) } else { 58.0 });;
                top_6796 = i64f(m::round((yb_6797 - h_6795)));;
                y_6793 = top_6796;;
                'l2: while ((y_6793 as f64) <= (yb_6797 + 1.0)) {
                    if (y_6793 > 63) {
                        break 'l2;
                    }
                    i_6798 = (((y_6793 * 128) + x_6792) * 3);;
                    q_6799 = (y_6793 - top_6796);;
                    if (((q_6799 == 0) || (((q_6799 < 2) && (k_6794 < 7.0)) && (k_6794 > 0.6))) || ((k_6794 > 7.0) && (self.f_nz_877_3(((x_6792 * 5) + (y_6793 * 9)), (((y_6793 * 13) as f64) + s_6789.t_.get())) > 0.58))) {
                        c_6804 = cr_6800.clone();;
                        a_6805 = (0.95 - (0.03 * k_6794));;
                    } else {
                        if ((k_6794 < 1.7) || ((q_6799 > 2) && (k_6794 < 4.0))) {
                            c_6804 = cf_6802.clone();;
                            a_6805 = 0.85;;
                        } else {
                            c_6804 = (if ((q_6799 < 3) && (k_6794 < 9.0)) { cm_6803.clone() } else { cn_6801.clone() });;
                            a_6805 = (0.85 * (1.0 - (k_6794 / 24.0)));;
                        }
                    }
                    self.f_bl_913_0(i_6798, c_6804.get(0), c_6804.get(1), c_6804.get(2), a_6805);
                    y_6793 = y_6793 + 1;
                }
            }
            x_6792 = x_6792 + 1;
        }
        self.f_splashFan_947_1(&s_6789, (76 - 15), 56, (((s_6789.su_.get() - 1.5) * 1.05) / s_6789.sr_.get()), (9.0 * amp_6791), 3);
        self.f_splashFan_947_1(&s_6789, (76 + 5), 56, (((s_6789.su_.get() - 2.1) * 1.05) / s_6789.sr_.get()), (7.0 * amp_6791), 8);
    }

    fn f_cdn_883_2(&self, x_6154: f64, y_6155: i64) -> i64 {
        return (((i32i((i32i((y_6155 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6154 + 8192.0)) | i32i(0))) & i32i(255)));
    }

    fn f_dot_914_5(&self, x_6374: i64, y_6375: i64, c_6376: &Arr<f64>, a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = x_6374;;
        y_2_9201 = y_6375;;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376.get(0), c_6376.get(1), c_6376.get(2), (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_backwash_964(&self, s_6806: &R<S6>) {
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut u_6807: f64 = f64::NAN;
        let mut a_6808: f64 = f64::NAN;
        let mut x_6809: i64 = 0;
        let mut F_6811: f64 = f64::NAN;
        let mut c_6812: Arr<f64> = <Arr<f64>>::u();
        let mut q_6813: f64 = f64::NAN;
        u_6807 = s_6806.su_.get();
        F_6811 = self.f_front9_961(&s_6806);
        c_6812 = self.g_CUR_6032.get(5);
        if ((u_6807 > 7.6) || (u_6807 < 0.6)) {
            return;
        }
        a_6808 = (1.0 - self.f_smooth01_150_0(u_6807, 4.6, 7.6));;
        x_6809 = 44;;
        'l1: while (x_6809 < 126) {
            'c1: {
                if ((x_6809 as f64) > (F_6811 - 6.0)) {
                    break 'l1;
                }
                if (self.f_hsh_622_0(((i64f(m::floor((((x_6809 as f64) / 3.0) + (0.6 * m::sin((x_6809 as f64)))))) as f64) * 2.7)) < 0.4) {
                    break 'c1;
                }
                q_6813 = l_g_CL9_5961.get(self.f_cdn_883_2((((x_6809 as f64) * 3.7) - (s_6806.t_.get() * 1.5)), 11));;
                if (q_6813 > 0.52) {
                    self.f_dot_914_5(x_6809, 57, &c_6812, ((0.7 * a_6808) * m::min(1.0, ((q_6813 - 0.45) * 6.0))));
                }
                if (q_6813 > 0.7) {
                    self.f_dot_914_5(x_6809, 56, &c_6812, ((0.6 * a_6808) * (1.0 - self.f_smooth01_150_1(u_6807, 3.4, 5))));
                }
                if (l_g_CL9_5961.get(self.f_cdn_883_2((((x_6809 as f64) * 3.1) + (s_6806.t_.get() * 2.0)), 38)) > 0.6) {
                    self.f_dot_914_5(x_6809, 58, &c_6812, (0.5 * a_6808));
                }
            }
            x_6809 = x_6809 + 1;
        }
    }

    fn f_dot_914_6(&self, x_6374: f64, y_6375: i64, c_6376: &Arr<f64>, a_6377: f64) {
        let mut x_2_9200: i64 = 0;
        let mut y_2_9201: i64 = 0;
        x_2_9200 = i64f(m::floor(x_6374));;
        y_2_9201 = y_6375;;
        if ((((x_2_9200 < 0) || (x_2_9200 >= 128)) || (y_2_9201 < 0)) || (y_2_9201 >= 64)) {
            return;
        }
        self.f_bl_913_0((((y_2_9201 * 128) + x_2_9200) * 3), c_6376.get(0), c_6376.get(1), c_6376.get(2), (if a_6377.is_nan() { 1.0 } else { a_6377 }));
    }

    fn f_breaker_946(&self, s_6620: &R<S6>, off_6621: f64, sc_6622: f64) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut P_6623: R<S10> = <R<S10>>::u();
        let mut v_6624: f64 = f64::NAN;
        let mut u_6625: f64 = f64::NAN;
        let mut id_6626: i64 = 0;
        let mut xp_6627: f64 = f64::NAN;
        let mut yb_6628: f64 = f64::NAN;
        let mut h_6629: f64 = f64::NAN;
        let mut br_6630: f64 = f64::NAN;
        let mut x_6631: i64 = 0;
        let mut y_6632: i64 = 0;
        let mut top_6633: i64 = 0;
        let mut i_6634: i64 = 0;
        let mut k_6635: f64 = f64::NAN;
        let mut q_6636: i64 = 0;
        let mut hx_6637: f64 = f64::NAN;
        let mut n_6638: i64 = 0;
        let mut fo_6639: f64 = f64::NAN;
        let mut a_6640: f64 = f64::NAN;
        let mut cd_6641: Arr<f64> = <Arr<f64>>::u();
        let mut cn_6642: Arr<f64> = <Arr<f64>>::u();
        let mut cr_6643: Arr<f64> = <Arr<f64>>::u();
        let mut sh_6644: i64 = 0;
        let mut g0_6645: Arr<f64> = <Arr<f64>>::u();
        let mut g1_6646: Arr<f64> = <Arr<f64>>::u();
        let mut g2_6647: Arr<f64> = <Arr<f64>>::u();
        let mut g3_6648: Arr<f64> = <Arr<f64>>::u();
        let mut GG_6649: Arr<Arr<f64>> = <Arr<Arr<f64>>>::u();
        let mut z_6650: Arr<f64> = <Arr<f64>>::u();
        let mut k_2_9338: f64 = f64::NAN;
        let mut hx_2_9340: f64 = f64::NAN;
        let mut fo_2_9344: f64 = f64::NAN;
        let mut y_2_9346: i64 = 0;
        let mut q_2_9349: f64 = f64::NAN;
        let mut q_3_9350: f64 = f64::NAN;
        P_6623 = s_6620.L_.get();
        v_6624 = ((s_6620.t_.get() / 7.2) + off_6621);
        u_6625 = (v_6624 % 1.0);
        id_6626 = (i64f(m::floor(v_6624)) % 7);
        xp_6627 = ((22.0 + (7.0 * self.f_hsh_622_0((((id_6626 as f64) * 3.3) + off_6621)))) + (u_6625 * 9.0));
        yb_6628 = (47.0 + (13.0 * m::pow(u_6625, 1.2)));
        h_6629 = ((((25.0 * sc_6622) * self.f_smooth01_150_0(u_6625, 0.05, 0.58)) * (1.0 - self.f_smooth01_150_0(u_6625, 0.62, 0.9))) * P_6623.d[3].get());
        br_6630 = self.f_smooth01_150_0(u_6625, 0.5, 0.78);
        a_6640 = (1.0 - self.f_smooth01_150_1(u_6625, 0.88, 1));
        cd_6641 = self.g_CUR_6032.get(3);
        cn_6642 = self.g_CUR_6032.get(4);
        cr_6643 = self.g_CUR_6032.get(5);
        sh_6644 = i64f(m::floor((u_6625 * 30.0)));
        if (P_6623.d[3].get() < 0.05) {
            return;
        }
        g0_6645 = self.f_mx_911(&cn_6642, &cr_6643, 0.3);
        g1_6646 = Arr::<f64>::of(vec![(cn_6642.get(0) * 0.86), (cn_6642.get(1) * 1.04), (cn_6642.get(2) * 0.96)]);
        g2_6647 = self.f_mx_911(&g1_6646, &cd_6641, 0.6);
        g3_6648 = Arr::<f64>::of(vec![(cd_6641.get(0) * 0.84), (cd_6641.get(1) * 0.92), (cd_6641.get(2) * 0.9)]);
        GG_6649 = Arr::<Arr<f64>>::of(vec![g0_6645.clone(), g1_6646.clone(), g1_6646.clone(), g2_6647.clone(), g3_6648.clone()]);
        x_6631 = 0;;
        'l1: while (x_6631 < 58) {
            'c1: {
                k_6635 = ((((x_6631 as f64) - xp_6627) - 5.0) / (if ((x_6631 as f64) > (xp_6627 + 5.0)) { 8.4 } else { 24.0 }));;
                hx_6637 = (((h_6629 * (0.42 + (0.58 * m::exp(((-k_6635) * k_6635))))) * (1.0 - self.f_smooth01_150_4(x_6631, 40, 60))) + (((self.f_nz_877_2((((x_6631 as f64) * 2.6) - (sh_6644 as f64)), (7 + id_6626)) - 0.5) * 3.0) * m::min(1.0, (h_6629 / 8.0))));;
                hx_2_9340 = m::max(0.0, hx_6637);;
                if (hx_2_9340 < 0.8) {
                    break 'c1;
                }
                top_6633 = i64f(m::round((yb_6628 - hx_2_9340)));;
                n_6638 = i64f(m::round(((yb_6628 + 1.5) + (2.5 * br_6630))));;
                fo_6639 = ((m::min(hx_2_9340, (2.0 + (hx_2_9340 * 0.08))) + (br_6630 * (hx_2_9340 + 5.0))) + (((self.f_nz_877_0(((x_6631 * 3) + sh_6644), 30) - 0.5) * 3.0) * m::min(1.0, (h_6629 / 8.0))));;
                fo_2_9344 = m::max(2.0, fo_6639);;
                y_6632 = top_6633;;
                'l2: while (y_6632 < n_6638) {
                    'c2: {
                        i_6634 = ((y_6632 * 128) + x_6631);;
                        if (((y_6632 < 0) || (y_6632 > 63)) || ((l_g_MT_5969.geti(i_6634) != 0) && ((x_6631 > 42) || ((y_6632 < 50) && (x_6631 > 38))))) {
                            break 'c2;
                        }
                        i_6634 = (i_6634 * 3);;
                        q_6636 = (y_6632 - top_6633);;
                        if ((q_6636 as f64) < fo_2_9344) {
                            q_2_9349 = (if (q_6636 < 2) { 0.0 } else { self.f_clamp_2_0((((0.62 - l_g_CL9_5961.get(self.f_cdn_883_0(((((x_6631 as f64) * 1.6) - (u_6625 * 40.0)) + ((id_6626 * 30) as f64)), (((y_6632 as f64) * 1.5) + (u_6625 * 14.0))))) * 1.9) + (((q_6636 as f64) / (hx_2_9340 + 6.0)) * 0.35)), 0, 1) });;
                            q_3_9350 = (((i64f(m::floor((q_2_9349 * 3.99))) as f64) / 3.0) * 0.62);;
                            self.f_bl_913_0(i_6634, (cr_6643.get(0) + ((cn_6642.get(0) - cr_6643.get(0)) * q_3_9350)), (cr_6643.get(1) + ((cn_6642.get(1) - cr_6643.get(1)) * q_3_9350)), (cr_6643.get(2) + ((cn_6642.get(2) - cr_6643.get(2)) * q_3_9350)), (0.96 * a_6640));
                            break 'c2;
                        }
                        z_6650 = GG_6649.clone().get(i64f(m::floor((self.f_clamp_2_2(((((q_6636 as f64) - fo_2_9344) / m::max(3.0, (((n_6638 - top_6633) as f64) - fo_2_9344))) * 1.05), 0, 0.99) * 5.0))));;
                        self.f_bl_913_0(i_6634, z_6650.get(0), z_6650.get(1), z_6650.get(2), (0.96 * a_6640));
                        if (self.f_nz_877_0((((x_6631 * 3) + (y_6632 * 3)) - sh_6644), (y_6632 + (id_6626 * 9))) > 0.66) {
                            self.f_bl_913_0(i_6634, g0_6645.get(0), g0_6645.get(1), g0_6645.get(2), (0.45 * a_6640));
                        }
                    }
                    y_6632 = y_6632 + 1;
                }
                if ((hx_2_9340 > 6.0) && (self.f_hsh_622_0((((x_6631 as f64) * 3.1) + (id_6626 as f64))) > 0.55)) {
                    k_2_9338 = ((2.0 + (4.0 * self.f_hsh_622_0((((x_6631 as f64) * 7.7) + (id_6626 as f64))))) * m::min(1.0, (h_6629 / 14.0)));;
                    y_2_9346 = 1;;
                    'l3: while ((y_2_9346 as f64) < k_2_9338) {
                        self.f_dot_914_6(((x_6631 as f64) + ((y_2_9346 as f64) * 1.4)), (top_6633 - y_2_9346), &cr_6643, ((0.8 * (1.0 - ((y_2_9346 as f64) / 7.0))) * a_6640));
                        y_2_9346 = y_2_9346 + 1;
                    }
                }
            }
            x_6631 = x_6631 + 1;
        }
        if (s_6620.b_.r().get(5) > 0.3) {
            self.f_splashFan_947_1(&s_6620, 21, 49, ((u_6625 - 0.5) * 7.2), ((20.0 * sc_6622) * P_6623.d[3].get()), (3 + (id_6626 * 5)));
        }
        self.f_splashFan_947_1(&s_6620, 44, 50, ((u_6625 - 0.6) * 7.2), ((31.0 * sc_6622) * P_6623.d[3].get()), (5 + (id_6626 * 5)));
    }

    fn f_torrent_972(&self, s_6895: &R<S6>) {
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut m_6896: f64 = f64::NAN;
        let mut x_6897: i64 = 0;
        let mut y_6898: i64 = 0;
        let mut k_6899: f64 = f64::NAN;
        let mut g_6900: f64 = f64::NAN;
        let mut q_6901: f64 = f64::NAN;
        let mut c_6902: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6903: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6904: Arr<f64> = <Arr<f64>>::u();
        let mut a_6905: f64 = f64::NAN;
        m_6896 = (s_6895.L_.r().d[16].get() * ((if (s_6895.sc_.get() == 11.0) { 0 } else { 1 }) as f64));
        c_6902 = self.f_mx_911(&self.g_CUR_6032.get(5), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.15);
        c2_6903 = self.f_mx_911(&self.g_CUR_6032.get(9), &self.g_CUR_6032.get(4), 0.35);
        c3_6904 = self.f_mx_911(&self.g_CUR_6032.get(10), &self.g_CUR_6032.get(4), 0.35);
        a_6905 = self.f_smooth01_150_0(m_6896, 0.25, 0.9);
        if (a_6905 < 0.02) {
            return;
        }
        y_6898 = 52;;
        'l1: while (y_6898 < 64) {
            g_6900 = (if (y_6898 < 57) { 3.0 } else { (3.4 + (((y_6898 - 56) as f64) * 2.4)) });;
            x_6897 = i64f(m::round((76.0 - g_6900)));;
            'l2: while ((x_6897 as f64) < (76.0 + g_6900)) {
                q_6901 = ((((x_6897 as f64) + 0.5) - 76.0) / g_6900);;
                k_6899 = ((((0.5 * l_g_CL9_5961.get(self.f_cdn_883_0(((q_6901 * 34.0) + 90.0), (((y_6898 * 3) as f64) - (s_6895.t_.get() * 28.0))))) + (0.5 * l_g_CL9_5961.get(self.f_cdn_883_0(((q_6901 * 60.0) + 40.0), (((y_6898 * 4) as f64) - (s_6895.t_.get() * 41.0)))))) + ((self.f_hsh_622_0((((x_6897 as f64) * 3.1) + 7.0)) - 0.5) * 0.14)) - (m::abs(q_6901) * 0.05));;
                self.f_bl_913_0((((y_6898 * 128) + x_6897) * 3), (if (k_6899 > 0.54) { c_6902.get(0) } else { (if (k_6899 > 0.43) { c2_6903.get(0) } else { c3_6904.get(0) }) }), (if (k_6899 > 0.54) { c_6902.get(1) } else { (if (k_6899 > 0.43) { c2_6903.get(1) } else { c3_6904.get(1) }) }), (if (k_6899 > 0.54) { c_6902.get(2) } else { (if (k_6899 > 0.43) { c2_6903.get(2) } else { c3_6904.get(2) }) }), (a_6905 * 0.92));
                x_6897 = x_6897 + 1;
            }
            y_6898 = y_6898 + 1;
        }
    }

    fn f_hailLie_955(&self, s_6751: &R<S6>) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let mut a_6752: f64 = f64::NAN;
        let mut i_6753: i64 = 0;
        let mut x_6754: f64 = f64::NAN;
        let mut y_6755: f64 = f64::NAN;
        let mut c_6756: Arr<f64> = <Arr<f64>>::u();
        a_6752 = (self.f_clamp_2_0(s_6751.L_.r().d[14].get(), 0, 1) * self.f_clamp_2_0(((s_6751.L_.r().d[20].get() * 1.4) + (if (s_6751.sc_.get() == 7.0) { 0.3 } else { 0.0 })), 0, 1));
        c_6756 = self.f_mx_911(&self.g_CUR_6032.get(5), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.6);
        if (a_6752 < 0.03) {
            return;
        }
        i_6753 = 0;;
        'l1: while (i_6753 < 70) {
            'c1: {
                if (self.f_hsh_622_0(((i_6753 as f64) * 6.1)) < a_6752) {
                    x_6754 = (52.0 + (self.f_hsh_622_0(((i_6753 as f64) * 3.9)) * 75.0));;
                    y_6755 = (58.5 + (self.f_hsh_622_0(((i_6753 as f64) * 8.3)) * 5.4));;
                    if (l_g_MT_5969.geti(((i64f(m::floor(y_6755)) * 128) + i64f(m::floor(x_6754)))) != 0) {
                        break 'c1;
                    }
                    self.f_dot_914_3(x_6754, y_6755, &c_6756, 0.95);
                }
            }
            i_6753 = i_6753 + 1;
        }
    }

    fn f_hailRoll_970(&self, s_6869: &R<S6>) {
        let mut a_6870: f64 = f64::NAN;
        let mut i_6871: i64 = 0;
        let mut q_6873: [f64; 5] = <[f64; 5]>::u();
        let mut u_6874: f64 = f64::NAN;
        let mut v_6875: f64 = f64::NAN;
        let mut x_6876: f64 = f64::NAN;
        let mut y_6877: f64 = f64::NAN;
        let mut c_6878: [f64; 3] = <[f64; 3]>::u();
        let mut d_6879: Arr<f64> = <Arr<f64>>::u();
        a_6870 = s_6869.L_.r().d[20].get();
        c_6878 = [255.0, 255.0, 255.0];
        d_6879 = self.g_CUR_6032.get(10);
        if (a_6870 < 0.05) {
            return;
        }
        i_6871 = 0;;
        'l1: while (i_6871 < 21) {
            'c1: {
                if (self.f_hsh_622_0(((i_6871 as f64) * 2.7)) > a_6870) {
                    break 'c1;
                }
                q_6873 = self.g_RD9_6114.get((i_6871 % 3));;
                v_6875 = ((s_6869.t_.get() * (0.2 + (0.1 * self.f_hsh_622_0(((i_6871 as f64) * 3.9))))) + self.f_hsh_622_0(((i_6871 as f64) * 8.3)));;
                u_6874 = (1.0 - ((2.0 * (v_6875 % 1.0)) * 1.02));;
                x_6876 = (q_6873[0] + (q_6873[1] * u_6874));;
                y_6877 = ((((q_6873[2] + (((q_6873[3] - q_6873[2]) * (u_6874 + 1.0)) / 2.0)) - (q_6873[4] * (1.0 - (u_6874 * u_6874)))) - 1.0) - (m::abs(m::sin((v_6875 * 38.0))) * 2.2));;
                self.f_dot_914_1(x_6876, y_6877, c_6878, f64::NAN);
                self.f_dot_914_1((x_6876 + 1.0), y_6877, c_6878, 0.85);
                self.f_dot_914_3(x_6876, (y_6877 + 1.0), &d_6879, 0.4);
            }
            i_6871 = i_6871 + 1;
        }
    }

    fn f_clamp_2_4(&self, v_322: i64, a_323: i64, b_324: i64) -> i64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_washed_966(&self, s_6824: &R<S6>) {
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut w_6825: Arr<f64> = <Arr<f64>>::u();
        let mut ir_6826: Arr<f64> = <Arr<f64>>::u();
        let mut r_6827: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6828: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6829: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6830: Arr<f64> = <Arr<f64>>::u();
        let mut u_6831: f64 = f64::NAN;
        let mut q_6832: f64 = f64::NAN;
        let mut X_6833: i64 = 0;
        let mut Y_6834: i64 = 0;
        let mut x_6835: i64 = 0;
        let mut y_6836: i64 = 0;
        let mut h_6837: i64 = 0;
        let mut a_6838: f64 = f64::NAN;
        let mut m_6839: i64 = 0;
        let mut x_2_9448: i64 = 0;
        let mut x_3_9449: i64 = 0;
        let mut x_4_9450: i64 = 0;
        let mut x_5_9451: i64 = 0;
        w_6825 = self.f_tint_915([208.0, 144.0, 88.0]);
        ir_6826 = self.f_tint_915([168.0, 180.0, 200.0]);
        r_6827 = self.f_tint_915([240.0, 72.0, 60.0]);
        r2_6828 = self.f_tint_915([184.0, 44.0, 56.0]);
        hi_6829 = self.f_tint_915([255.0, 144.0, 128.0]);
        dk_6830 = self.f_mx_911(&r2_6828, &self.g_CUR_6032.get(11), 0.55);
        u_6831 = (if (s_6824.su_.get() < 8.4) { s_6824.su_.get() } else { 0.0 });
        q_6832 = (self.f_smooth01_150_1(u_6831, 1.95, 3) * (1.0 - self.f_smooth01_150_0(u_6831, 3.6, 7.4)));
        X_6833 = i64f(m::round((64.4 + (5.0 * q_6832))));
        Y_6834 = (63 - i64f(m::round((q_6832 * 0.9))));
        a_6838 = (0.8 + (q_6832 * 7.0));
        m_6839 = i64f(m::round((3.0 - (2.4 * m::cos(a_6838)))));
        x_6835 = 52;;
        'l1: while (x_6835 < 63) {
            self.f_dot_914_5(x_6835, 63, &self.g_CUR_6032.get(10), f64::NAN);
            if ((x_6835 > 52) && (x_6835 < 62)) {
                self.f_dot_914_5(x_6835, 62, &self.g_CUR_6032.get((if (x_6835 > 57) { 8 } else { 9 })), f64::NAN);
            }
            x_6835 = x_6835 + 1;
        }
        x_2_9448 = 54;;
        'l2: while (x_2_9448 < 59) {
            if (x_2_9448 != 57) {
                self.f_dot_914_5(x_2_9448, 61, &w_6825, f64::NAN);
            }
            x_2_9448 = x_2_9448 + 1;
        }
        self.f_dot_914_5(53, 61, &r_6827, f64::NAN);
        self.f_dot_914_5(53, 60, &hi_6829, f64::NAN);
        self.f_dot_914_5(59, 61, &ir_6826, f64::NAN);
        self.f_dot_914_5(60, 61, &ir_6826, f64::NAN);
        self.f_dot_914_5(59, 60, &self.f_mx_911(&ir_6826, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.45), f64::NAN);
        self.f_dot_914_5(61, 61, &self.g_CUR_6032.get(8), f64::NAN);
        x_3_9449 = 0;;
        'l3: while (x_3_9449 < 7) {
            h_6837 = (if (x_3_9449 < 2) { 4 } else { (if (x_3_9449 < 4) { 5 } else { 6 }) });;
            y_6836 = 0;;
            'l4: while (y_6836 < h_6837) {
                if ((x_3_9449 < 6) || ((y_6836 > 0) && (y_6836 < 5))) {
                    self.f_dot_914_5((X_6833 + x_3_9449), ((Y_6834 - y_6836) - (if (x_3_9449 < 2) { 1 } else { 0 })), &(if (x_3_9449 == 6) { hi_6829.clone() } else { (if (x_3_9449 == 5) { (if ((y_6836 == 0) || (y_6836 == 5)) { hi_6829.clone() } else { dk_6830.clone() }) } else { (if (y_6836 > (h_6837 - 2)) { hi_6829.clone() } else { (if (y_6836 < 2) { r2_6828.clone() } else { r_6827.clone() }) }) }) }), f64::NAN);
                }
                y_6836 = y_6836 + 1;
            }
            x_3_9449 = x_3_9449 + 1;
        }
        if (m::sin(a_6838) > (-0.2)) {
            x_4_9450 = 2;;
            'l5: while (x_4_9450 < 5) {
                self.f_dot_914_5((X_6833 + x_4_9450), (Y_6834 - self.f_clamp_2_4(m_6839, 0, 4)), &ir_6826, f64::NAN);
                x_4_9450 = x_4_9450 + 1;
            }
        }
        x_5_9451 = (-1);;
        'l6: while (x_5_9451 < 8) {
            if (l_g_CL9_5961.get(self.f_cdn_883_2((((x_5_9451 * 5) as f64) + (s_6824.t_.get() * 9.0)), 23)) > 0.5) {
                self.f_dot_914_5((X_6833 + x_5_9451), 63, &self.g_CUR_6032.get(5), 0.7);
            }
            x_5_9451 = x_5_9451 + 1;
        }
    }

    fn f_toys_968(&self, s_6856: &R<S6>) {
        let mut w_6857: Arr<f64> = <Arr<f64>>::u();
        let mut ir_6858: Arr<f64> = <Arr<f64>>::u();
        let mut r_6859: Arr<f64> = <Arr<f64>>::u();
        let mut r2_6860: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6861: Arr<f64> = <Arr<f64>>::u();
        let mut i_6862: i64 = 0;
        let mut x_6863: i64 = 0;
        let mut y_6864: i64 = 0;
        let mut sn_6865: f64 = f64::NAN;
        let mut hl_6866: f64 = f64::NAN;
        let mut wh_6867: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9461: i64 = 0;
        let mut i_3_9462: i64 = 0;
        let mut i_4_9463: i64 = 0;
        let mut x_2_9464: i64 = 0;
        let mut x_3_9465: i64 = 0;
        let mut x_4_9466: i64 = 0;
        let mut x_5_9467: i64 = 0;
        let mut x_6_9468: f64 = f64::NAN;
        let mut x_7_9469: f64 = f64::NAN;
        if tr(s_6856.pp_.get()) {
            self.f_washed_966(&s_6856);
            return;
        }
        w_6857 = self.f_tint_915([208.0, 144.0, 88.0]);
        ir_6858 = self.f_tint_915([168.0, 180.0, 200.0]);
        r_6859 = self.f_tint_915([240.0, 72.0, 60.0]);
        r2_6860 = self.f_tint_915([184.0, 44.0, 56.0]);
        hi_6861 = self.f_tint_915([255.0, 144.0, 128.0]);
        sn_6865 = s_6856.L_.r().d[5].get();
        hl_6866 = (s_6856.L_.r().d[20].get() * m::min(1.0, s_6856.L_.r().d[14].get()));
        wh_6867 = self.f_RSW_969();
        i_6862 = 0;;
        'l1: while (i_6862 < 6) {
            self.f_dot_914_5(55, (59 - i_6862), &w_6857, f64::NAN);
            i_6862 = i_6862 + 1;
        }
        self.f_dot_914_5(54, 53, &r_6859, f64::NAN);
        self.f_dot_914_5(55, 53, &hi_6861, f64::NAN);
        self.f_dot_914_5(56, 53, &r_6859, f64::NAN);
        x_6863 = 54;;
        'l2: while (x_6863 < 57) {
            self.f_dot_914_5(x_6863, 60, &(if (x_6863 == 54) { self.f_mx_911(&ir_6858, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.45) } else { ir_6858.clone() }), f64::NAN);
            self.f_dot_914_5(x_6863, 61, &ir_6858, f64::NAN);
            x_6863 = x_6863 + 1;
        }
        x_2_9464 = 53;;
        'l3: while (x_2_9464 < 58) {
            self.f_dot_914_5(x_2_9464, 62, &(if (x_2_9464 == 53) { self.g_CUR_6032.get(8) } else { self.g_CUR_6032.get(9) }), f64::NAN);
            x_2_9464 = x_2_9464 + 1;
        }
        y_6864 = 0;;
        'l4: while (y_6864 < 5) {
            x_3_9465 = 0;;
            'l5: while (x_3_9465 < 6) {
                'c5: {
                    if ((y_6864 > 2) && ((x_3_9465 == 0) || (x_3_9465 == 5))) {
                        break 'c5;
                    }
                    self.f_dot_914_5((60 + x_3_9465), (58 + y_6864), &(if (y_6864 == 0) { (if (x_3_9465 == 0) { hi_6861.clone() } else { r_6859.clone() }) } else { (if (x_3_9465 < 2) { hi_6861.clone() } else { (if (x_3_9465 > 3) { r2_6860.clone() } else { r_6859.clone() }) }) }), f64::NAN);
                }
                x_3_9465 = x_3_9465 + 1;
            }
            y_6864 = y_6864 + 1;
        }
        x_4_9466 = 1;;
        'l6: while (x_4_9466 < 5) {
            self.f_dot_914_5((60 + x_4_9466), 57, &self.g_CUR_6032.get((if (x_4_9466 < 3) { 8 } else { 9 })), f64::NAN);
            x_4_9466 = x_4_9466 + 1;
        }
        x_5_9467 = 0;;
        'l7: while (x_5_9467 < 6) {
            self.f_dot_914_5((60 + x_5_9467), 63, &self.g_CUR_6032.get(11), 0.3);
            x_5_9467 = x_5_9467 + 1;
        }
        if (sn_6865 > 0.4) {
            x_6_9468 = self.f_smooth01_150_0(sn_6865, 0.4, 0.8);;
            i_2_9461 = 0;;
            'l8: while (i_2_9461 < 6) {
                self.f_dot_914_5((60 + i_2_9461), 57, &wh_6867, x_6_9468);
                i_2_9461 = i_2_9461 + 1;
            }
            i_3_9462 = 1;;
            'l9: while (i_3_9462 < 5) {
                self.f_dot_914_5((60 + i_3_9462), 56, &wh_6867, self.f_smooth01_150_1(sn_6865, 0.7, 1));
                i_3_9462 = i_3_9462 + 1;
            }
            i_4_9463 = 54;;
            'l10: while (i_4_9463 < 57) {
                self.f_dot_914_5(i_4_9463, 52, &wh_6867, x_6_9468);
                i_4_9463 = i_4_9463 + 1;
            }
        } else {
            if (hl_6866 > 0.3) {
                x_7_9469 = self.f_smooth01_150_0(hl_6866, 0.3, 0.8);;
                self.f_dot_914_5(61, 57, &wh_6867, x_7_9469);
                self.f_dot_914_5(63, 57, &wh_6867, x_7_9469);
                self.f_dot_914_5(62, 56, &wh_6867, x_7_9469);
                self.f_dot_914_5(64, 57, &wh_6867, x_7_9469);
            }
        }
    }

    fn f_bl_913_3(&self, i_6369: i64, r_6370: f64, g_6371: f64, b_6372: f64, a_6373: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6369; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6370 - (l_g_fb_5.geti(i_6369) as f64)) * (a_6373 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6369 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6371 - (l_g_fb_5.geti((i_6369 + 1)) as f64)) * (a_6373 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6369 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6372 - (l_g_fb_5.geti((i_6369 + 2)) as f64)) * (a_6373 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_wash_967(&self, s_6840: &R<S6>) {
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut F_6841: f64 = f64::NAN;
        let mut tall_6842: bool = false;
        let mut H9_6843: f64 = f64::NAN;
        let mut x_6844: i64 = 0;
        let mut y_6845: i64 = 0;
        let mut k_6846: f64 = f64::NAN;
        let mut h_6847: f64 = f64::NAN;
        let mut top_6848: i64 = 0;
        let mut q_6849: i64 = 0;
        let mut v_6850: f64 = f64::NAN;
        let mut cr_6851: Arr<f64> = <Arr<f64>>::u();
        let mut cn_6852: Arr<f64> = <Arr<f64>>::u();
        let mut cf_6853: Arr<f64> = <Arr<f64>>::u();
        let mut cm_6854: Arr<f64> = <Arr<f64>>::u();
        let mut c_6855: Arr<f64> = <Arr<f64>>::u();
        if (!tr(s_6840.wsh_.get()) || (s_6840.su_.get() > 4.0)) {
            return;
        }
        F_6841 = self.f_front9_961(&s_6840);
        tall_6842 = (s_6840.wsh_.get() > 1.0);
        H9_6843 = (((if tall_6842 { 17.0 } else { 5.5 }) * self.f_smooth01_150_2(F_6841, 34, 62)) * (1.0 - self.f_smooth01_150_2(F_6841, 82, 116)));
        cr_6851 = self.g_CUR_6032.get(5);
        cn_6852 = self.g_CUR_6032.get(4);
        cf_6853 = self.f_mx_911(&self.g_CUR_6032.get(3), &self.g_CUR_6032.get(4), 0.35);
        cm_6854 = self.f_mx_911(&self.g_CUR_6032.get(4), &self.g_CUR_6032.get(5), 0.35);
        if (H9_6843 < 0.7) {
            return;
        }
        x_6844 = 30.max(i64f(m::floor((F_6841 - 46.0))));;
        'l1: while (((x_6844 as f64) <= (F_6841 + 1.0)) && (x_6844 < 128)) {
            'c1: {
                k_6846 = (F_6841 - (x_6844 as f64));;
                h_6847 = (((H9_6843 * (if (k_6846 < 7.0) { m::pow(((k_6846 + 1.0) / 8.0), 0.62) } else { (if (k_6846 < 21.0) { (1.0 - ((k_6846 - 7.0) * 0.018)) } else { (0.748 * m::exp(((-(k_6846 - 21.0)) / 9.0))) }) })) * self.f_smooth01_150_4(x_6844, 26, 50)) + (((self.f_nz_877_2((((x_6844 * 5) as f64) - (s_6840.t_.get() * 5.0)), 33) - 0.2) * 2.6) * m::min(1.0, (H9_6843 / 6.0))));;
                if (h_6847 < 1.0) {
                    break 'c1;
                }
                top_6848 = i64f(m::round((64.0 - h_6847)));;
                y_6845 = top_6848;;
                'l2: while (y_6845 < 64) {
                    q_6849 = (y_6845 - top_6848);;
                    v_6850 = l_g_CL9_5961.get(self.f_cdn_883_2((((x_6844 as f64) * 1.7) - (F_6841 * 1.2)), ((y_6845 * 2) + 5)));;
                    v_6850 = (v_6850 + (((0.5 - ((q_6849 as f64) / h_6847)) * 0.22) + (if (k_6846 > 14.0) { 0.1 } else { 0.0 })));;
                    c_6855 = (if ((q_6849 < 1) || ((q_6849 < 3) && (v_6850 > 0.42))) { cr_6851.clone() } else { (if ((q_6849 > 1) && (k_6846 < (2.0 + ((q_6849 as f64) * 0.42)))) { (if (v_6850 > 0.52) { cn_6852.clone() } else { cf_6853.clone() }) } else { (if (v_6850 > 0.68) { cr_6851.clone() } else { (if (v_6850 > 0.54) { cm_6854.clone() } else { (if (v_6850 > 0.36) { cn_6852.clone() } else { cf_6853.clone() }) }) }) }) });;
                    self.f_bl_913_3((((y_6845 * 128) + x_6844) * 3), c_6855.get(0), c_6855.get(1), c_6855.get(2), 1);
                    y_6845 = y_6845 + 1;
                }
            }
            x_6844 = x_6844 + 1;
        }
    }

    fn f_cdn_883_3(&self, x_6154: i64, y_6155: f64) -> i64 {
        return (((i32i((i32f((y_6155 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6154 + 8192)) | i32i(0))) & i32i(255)));
    }

    fn f_fogVeil_952(&self, s_6715: &R<S6>) {
        let l_g_MT_5969 = self.g_MT_5969.sl();
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        let mut a_6716: f64 = f64::NAN;
        let mut x_6717: i64 = 0;
        let mut y_6718: i64 = 0;
        let mut p_6719: i64 = 0;
        let mut v_6720: f64 = f64::NAN;
        let mut c_6721: Arr<f64> = <Arr<f64>>::u();
        let mut c0_6722: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6723: Arr<f64> = <Arr<f64>>::u();
        let mut d_6724: f64 = f64::NAN;
        let mut dd_6725: i64 = 0;
        let mut br_6726: f64 = f64::NAN;
        let mut h_6728: f64 = f64::NAN;
        let mut h_2_9392: f64 = f64::NAN;
        let mut h_3_9393: f64 = f64::NAN;
        let mut h_4_9394: f64 = f64::NAN;
        a_6716 = s_6715.L_.r().d[9].get();
        c_6721 = self.f_mx_911(&self.g_CUR_6032.get(2), &self.g_CUR_6032.get(1), 0.25);
        c0_6722 = self.f_mx_911(&self.g_CUR_6032.get(0), &self.g_CUR_6032.get(1), 0.15);
        d_6724 = (s_6715.t_.get() * 1.2);
        dd_6725 = i64f(m::floor((s_6715.t_.get() * 1.2)));
        br_6726 = (0.5 + (0.5 * m::sin((s_6715.t_.get() * 0.26))));
        if (a_6716 < 0.02) {
            return;
        }
        y_6718 = 0;;
        'l1: while (y_6718 < 64) {
            c1_6723 = self.f_mx_911(&c0_6722, &c_6721, self.f_smooth01_150_4(y_6718, 2, 34));;
            if (y_6718 > 46) {
                c1_6723 = self.f_mx_911(&c1_6723, &self.g_CUR_6032.get(4), (0.35 * self.f_smooth01_150_4(y_6718, 46, 58)));;
            }
            x_6717 = 0;;
            'l2: while (x_6717 < 128) {
                p_6719 = ((y_6718 * 128) + x_6717);;
                h_6728 = ((y_6718 as f64) + ((self.f_nz_877_1((((x_6717 as f64) * 0.9) - d_6724), (20.0 + ((y_6718 as f64) * 0.6))) - 0.5) * 17.0));;
                if (a_6716 < 0.4) {
                    v_6720 = (a_6716 * (0.35 + (0.5 * self.f_smooth01_150_2(h_6728, 14, 44))));;
                } else {
                    v_6720 = (0.05 + (0.91 * self.f_smooth01_150_0(h_6728, (13.0 + (7.0 * br_6726)), (25.0 + (9.0 * br_6726)))));;
                    if (y_6718 > 49) {
                        v_6720 = (v_6720 * (1.0 - ((0.62 * self.f_smooth01_150_4(y_6718, 49, 59)) * self.f_smooth01_150_4(x_6717, 30, 62))));;
                    }
                    if (!(l_g_MT_5969.geti(p_6719) != 0) && (y_6718 < 46)) {
                        v_6720 = m::max(v_6720, 0.62);;
                    }
                    v_6720 = (v_6720 * self.f_smooth01_150_1(a_6716, 0.2, 1));;
                }
                h_2_9392 = (if (l_g_MT_5969.geti(p_6719) != 0) { (0.8 + (0.12 * self.f_nz_877_1((((x_6717 as f64) * 1.1) - (d_6724 * 2.2)), ((y_6718 as f64) * 1.6)))) } else { 0.96 });;
                if (v_6720 > h_2_9392) {
                    v_6720 = h_2_9392;;
                }
                h_3_9393 = (l_g_CL9_5961.get(self.f_cdn_883_3((x_6717 - dd_6725), (((y_6718 as f64) * 0.8) + 11.0))) - 0.5);;
                h_4_9394 = ((i64f(m::floor((h_3_9393 * 8.0))) as f64) * 2.4);;
                self.f_bl_913_0((p_6719 * 3), (c1_6723.get(0) + h_4_9394), (c1_6723.get(1) + h_4_9394), (c1_6723.get(2) + h_4_9394), v_6720);
                x_6717 = x_6717 + 1;
            }
            y_6718 = y_6718 + 1;
        }
    }

    fn f_spindrift_949(&self, s_6679: &R<S6>) {
        let mut a_6680: f64 = f64::NAN;
        let mut i_6681: i64 = 0;
        let mut j_6682: i64 = 0;
        let mut q_6683: [f64; 3] = <[f64; 3]>::u();
        let mut n_6684: f64 = f64::NAN;
        let mut x_6685: f64 = f64::NAN;
        let mut y_6686: f64 = f64::NAN;
        let mut g_6687: f64 = f64::NAN;
        let mut u_6688: f64 = f64::NAN;
        let mut c_6689: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6690: Arr<f64> = <Arr<f64>>::u();
        let mut v_6691: f64 = f64::NAN;
        let mut j_3_9368: i64 = 0;
        let mut u_3_9370: f64 = f64::NAN;
        let mut x_3_9373: f64 = f64::NAN;
        let mut y_3_9375: f64 = f64::NAN;
        a_6680 = (self.f_smooth01_150_1(s_6679.L_.r().d[1].get(), 0.3, 1) * (1.0 - (0.75 * s_6679.L_.r().d[12].get())));
        c_6689 = self.g_CUR_6032.get(8);
        c2_6690 = self.g_CUR_6032.get(9);
        if (a_6680 < 0.03) {
            return;
        }
        i_6681 = 0;;
        'l1: while (i_6681 < self.g_CRS_6085.len()) {
            q_6683 = self.g_CRS_6085.get(i_6681);;
            g_6687 = (0.35 + (0.65 * self.f_smooth01_150_0(m::sin((((s_6679.t_.get() * 1.1) - (q_6683[0] * 0.05)) + 0.6)), (-0.4), 0.8)));;
            n_6684 = (26.0 * g_6687);;
            j_6682 = 0;;
            'l2: while (j_6682 < 34) {
                u_6688 = (((s_6679.t_.get() * (1.0 + (0.3 * self.f_hsh_622_0(((j_6682 as f64) * 1.7))))) + self.f_hsh_622_0((((j_6682 as f64) * 5.1) + (i_6681 as f64)))) % 1.0);;
                v_6691 = (u_6688 * n_6684);;
                x_6685 = ((q_6683[0] + (v_6691 * 1.15)) + s_6679.lean_.get());;
                y_6686 = ((((q_6683[1] - 1.0) + (v_6691 * 0.12)) + (((self.f_hsh_622_0((((j_6682 as f64) * 7.3) + (i_6681 as f64))) - 0.45) * v_6691) * 0.32)) + (m::sin(((v_6691 * 0.35) - (s_6679.t_.get() * 5.0))) * 0.7));;
                self.f_dot_914_3(x_6685, y_6686, &(if ((j_6682 % 3) != 0) { c_6689.clone() } else { c2_6690.clone() }), (((a_6680 * (1.0 - u_6688)) * 0.8) * q_6683[2]));
                if (u_6688 < 0.5) {
                    self.f_dot_914_3((x_6685 + 1.0), y_6686, &c_6689, ((a_6680 * (1.0 - u_6688)) * 0.5));
                }
                j_6682 = j_6682 + 1;
            }
            i_6681 = i_6681 + 1;
        }
        j_3_9368 = 0;;
        'l3: while (j_3_9368 < 46) {
            u_3_9370 = (((s_6679.t_.get() * (0.9 + (0.4 * self.f_hsh_622_1(j_3_9368)))) + self.f_hsh_622_0(((j_3_9368 as f64) * 3.7))) % 1.0);;
            x_3_9373 = (46.0 + (u_3_9370 * 86.0));;
            y_3_9375 = ((58.0 + (self.f_hsh_622_0(((j_3_9368 as f64) * 9.1)) * 6.0)) - (m::sin(((u_3_9370 * 20.0) + (j_3_9368 as f64))) * 0.5));;
            self.f_dot_914_3(x_3_9373, y_3_9375, &c_6689, (0.55 * a_6680));
            self.f_dot_914_3((x_3_9373 - 1.0), y_3_9375, &c_6689, (0.4 * a_6680));
            j_3_9368 = j_3_9368 + 1;
        }
    }

    fn f_rainFall_953(&self, s_6729: &R<S6>) {
        let mut a_6730: f64 = f64::NAN;
        let mut n_6731: i64 = 0;
        let mut i_6732: i64 = 0;
        let mut j_6733: i64 = 0;
        let mut x_6734: f64 = f64::NAN;
        let mut y_6735: f64 = f64::NAN;
        let mut l_6736: i64 = 0;
        let mut sl_6737: f64 = f64::NAN;
        let mut c_6738: Arr<f64> = <Arr<f64>>::u();
        let mut hv_6739: f64 = f64::NAN;
        let mut u_6740: f64 = f64::NAN;
        let mut i_2_9397: i64 = 0;
        let mut u_3_9400: f64 = f64::NAN;
        let mut y_3_9402: f64 = f64::NAN;
        let mut x_3_9404: f64 = f64::NAN;
        let mut j_3_9406: i64 = 0;
        a_6730 = s_6729.L_.r().d[2].get();
        n_6731 = i64f(m::round((150.0 * a_6730)));
        sl_6737 = ((0.1 + (0.55 * s_6729.L_.r().d[1].get())) + (0.12 * (1.0 - m::min(1.0, a_6730))));
        c_6738 = self.f_mx_911(&self.g_CUR_6032.get(5), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.25);
        hv_6739 = self.f_smooth01_150_1(a_6730, 0.5, 1);
        if (n_6731 < 1) {
            return;
        }
        i_6732 = 0;;
        'l1: while (i_6732 < n_6731) {
            l_6736 = ((3 + i64f(m::round(((4.0 * hv_6739) * self.f_hsh_622_1(i_6732))))) + (i_6732 % 3));;
            u_6740 = (((s_6729.rp_.get() * (0.9 + (0.35 * self.f_hsh_622_0(((i_6732 as f64) * 3.1))))) + (self.f_hsh_622_0(((i_6732 as f64) * 7.7)) * 90.0)) % 84.0);;
            y_6735 = (u_6740 - 10.0);;
            x_6734 = (((self.f_hsh_622_0((((i_6732 as f64) * 5.3) + (i64f(m::floor((((s_6729.rp_.get() * (0.9 + (0.35 * self.f_hsh_622_0(((i_6732 as f64) * 3.1))))) + (self.f_hsh_622_0(((i_6732 as f64) * 7.7)) * 90.0)) / 84.0))) as f64))) * 150.0) - 20.0) + (y_6735 * sl_6737));;
            j_6733 = 0;;
            'l2: while (j_6733 < l_6736) {
                self.f_dot_914_3((x_6734 - ((j_6733 as f64) * sl_6737)), (y_6735 - (j_6733 as f64)), &c_6738, ((0.2 + (0.25 * self.f_hsh_622_0(((i_6732 as f64) * 2.1)))) * (1.0 + (0.35 * hv_6739))));
                j_6733 = j_6733 + 1;
            }
            i_6732 = i_6732 + 1;
        }
        i_2_9397 = 0;;
        'l3: while ((i_2_9397 as f64) < (26.0 * a_6730)) {
            u_3_9400 = (((s_6729.t_.get() * 2.2) + self.f_hsh_622_0(((i_2_9397 as f64) * 3.3))) % 1.0);;
            j_3_9406 = i64f(m::floor(((s_6729.t_.get() * 2.2) + self.f_hsh_622_0(((i_2_9397 as f64) * 3.3)))));;
            x_3_9404 = (self.f_hsh_622_0((((i_2_9397 as f64) * 9.7) + ((j_3_9406 as f64) * 1.3))) * 128.0);;
            y_3_9402 = (50.0 + (self.f_hsh_622_0((((i_2_9397 as f64) * 4.1) + ((j_3_9406 as f64) * 2.7))) * 13.0));;
            if (u_3_9400 < 0.5) {
                self.f_dot_914_3(((x_3_9404 - 1.0) - (u_3_9400 * 2.0)), ((y_3_9402 - 1.0) - (u_3_9400 * 2.0)), &c_6738, (0.7 * (1.0 - u_3_9400)));
                self.f_dot_914_3(((x_3_9404 + 1.0) + (u_3_9400 * 2.0)), ((y_3_9402 - 1.0) - (u_3_9400 * 2.0)), &c_6738, (0.7 * (1.0 - u_3_9400)));
            }
            i_2_9397 = i_2_9397 + 1;
        }
    }

    fn f_hailFall_954(&self, s_6741: &R<S6>) {
        let mut a_6742: f64 = f64::NAN;
        let mut i_6743: i64 = 0;
        let mut u_6744: f64 = f64::NAN;
        let mut x_6745: f64 = f64::NAN;
        let mut y_6746: f64 = f64::NAN;
        let mut j_6747: i64 = 0;
        let mut q_6748: [f64; 2] = <[f64; 2]>::u();
        let mut c_6749: Arr<f64> = <Arr<f64>>::u();
        let mut v_6750: f64 = f64::NAN;
        let mut v_2_9407: f64 = f64::NAN;
        let mut y_2_9413: f64 = f64::NAN;
        a_6742 = s_6741.L_.r().d[20].get();
        c_6749 = self.f_mx_911(&self.g_CUR_6032.get(5), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.7);
        if (a_6742 < 0.02) {
            return;
        }
        i_6743 = 0;;
        'l1: while ((i_6743 as f64) < (60.0 * a_6742)) {
            v_6750 = ((s_6741.t_.get() * (0.9 + (0.3 * self.f_hsh_622_0(((i_6743 as f64) * 3.1))))) + self.f_hsh_622_0(((i_6743 as f64) * 7.7)));;
            u_6744 = (v_6750 % 1.0);;
            j_6747 = i64f(m::floor(v_6750));;
            q_6748 = self.g_LED_6093.clone().get(i64f(m::floor((self.f_hsh_622_0((((i_6743 as f64) * 4.4) + ((j_6747 as f64) * 3.3))) * (self.g_LED_6093.len() as f64)))));;
            x_6745 = (q_6748[0] + ((self.f_hsh_622_0((((i_6743 as f64) * 2.2) + (j_6747 as f64))) - 0.5) * 9.0));;
            if (u_6744 < 0.5) {
                y_6746 = (q_6748[1] - ((0.5 - u_6744) * 130.0));;
                self.f_dot_914_3((x_6745 - ((0.5 - u_6744) * 12.0)), y_6746, &c_6749, f64::NAN);
                self.f_dot_914_3((x_6745 - ((0.5 - u_6744) * 12.0)), (y_6746 - 1.0), &c_6749, 0.45);
            } else {
                v_2_9407 = ((u_6744 - 0.5) * 2.0);;
                y_2_9413 = ((q_6748[1] - 1.0) - (m::sin((v_2_9407 * 3.141592653589793)) * (4.0 + (4.0 * self.f_hsh_622_1(i_6743)))));;
                x_6745 = (x_6745 + ((v_2_9407 * (self.f_hsh_622_1(((i_6743 * 5) + j_6747)) - 0.3)) * 13.0));;
                self.f_dot_914_3(x_6745, y_2_9413, &c_6749, f64::NAN);
            }
            i_6743 = i_6743 + 1;
        }
    }

    fn f_flakes_956(&self, s_6757: &R<S6>) {
        let mut P_6758: R<S10> = <R<S10>>::u();
        let mut n_6759: i64 = 0;
        let mut i_6760: i64 = 0;
        let mut x_6761: f64 = f64::NAN;
        let mut y_6762: f64 = f64::NAN;
        let mut v_6763: f64 = f64::NAN;
        let mut c_6764: Arr<f64> = <Arr<f64>>::u();
        let mut sp_6765: f64 = f64::NAN;
        let mut c_2_9417: Arr<f64> = <Arr<f64>>::u();
        P_6758 = s_6757.L_.get();
        n_6759 = i64f(m::round(((80.0 * P_6758.d[21].get()) + (60.0 * P_6758.d[19].get()))));
        c_6764 = Arr::<f64>::of(vec![255.0, 255.0, 255.0]);
        if (n_6759 < 1) {
            return;
        }
        c_2_9417 = self.f_mx_911(&self.g_CUR_6032.get(13), &c_6764, 0.55);;
        i_6760 = 0;;
        'l1: while (i_6760 < n_6759) {
            sp_6765 = (if ((P_6758.d[19].get() > P_6758.d[21].get()) && ((i_6760 % 2) != 0)) { 4.5 } else { 1.0 });;
            v_6763 = (((s_6757.fp_.get() * (0.7 + (0.5 * self.f_hsh_622_0(((i_6760 as f64) * 3.7))))) * sp_6765) + (self.f_hsh_622_0(((i_6760 as f64) * 7.1)) * 70.0));;
            y_6762 = ((v_6763 % 70.0) - 3.0);;
            x_6761 = ((((self.f_hsh_622_0((((i_6760 as f64) * 5.9) + (i64f(m::floor((v_6763 / 70.0))) as f64))) * 140.0) + (if (sp_6765 > 1.0) { (y_6762 * 0.35) } else { ((m::sin(((s_6757.t_.get() * 0.7) + (i_6760 as f64))) * 2.4) + ((y_6762 * 0.2) * P_6758.d[1].get())) })) % 134.0) - 3.0);;
            self.f_dot_914_3(x_6761, y_6762, &c_2_9417, (if (sp_6765 > 1.0) { 0.6 } else { 0.95 }));
            if ((i_6760 % 4) == 0) {
                self.f_dot_914_3((x_6761 + ((if (sp_6765 > 1.0) { 0 } else { 1 }) as f64)), (y_6762 + ((if (sp_6765 > 1.0) { (-1) } else { 0 }) as f64)), &c_2_9417, 0.7);
            }
            i_6760 = i_6760 + 1;
        }
    }

    fn f_anon_974(&self, c_6912: &R<S7>, o_6913: &R<S0>) {
        let mut k_6914: R<S9> = <R<S9>>::u();
        let mut s_6915: R<S6> = <R<S6>>::u();
        let mut P_6916: R<S10> = <R<S10>>::u();
        let mut sf_6917: R<S11> = <R<S11>>::u();
        k_6914 = self.f_wk_88(&c_6912, &o_6913);
        s_6915 = self.f_state_926(&k_6914, &c_6912, &o_6913);
        P_6916 = s_6915.L_.get();
        self.f_useModel_975(&s_6915);
        self.f_skyFill_928();
        sf_6917 = { let t0 = s_6915.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S17 { id_: Cell::new(Sym(137)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(44.0), top_: Cell::new(1.0), base_: Cell::new(29.0), ground_: Cell::new(41.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(67)), free_: Cell::new([4.0, 54.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); s_6915.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&sf_6917, s_6915.L_.r().d[6].get(), s_6915.t_.get());
        s_6915.fa_.set(m::max(1e-9, sf_6917.flash_.get()));;
        self.f_heavens_929(&s_6915);
        if (P_6916.d[10].get() > 0.01) {
            self.f_cumuli_935(&s_6915);
        }
        if (P_6916.d[11].get() > 0.01) {
            self.f_wisps_938(&s_6915);
        }
        if (P_6916.d[7].get() > 0.01) {
            self.f_overcast2_937(&s_6915);
        }
        if (P_6916.d[8].get() > 0.01) {
            self.f_stormMass_939(&s_6915);
        }
        if tr(s_6915.sfr_.r().on_.get()) {
            self.f_draw_610(&s_6915.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HW_6034, &Arr::<Arr<f64>>::of(vec![self.g_CUR_6032.get(0), self.g_CUR_6032.get(1), self.g_CUR_6032.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (s_6915.bow_.get() > 0.0) {
            self.f_rainbow_940(&s_6915);
        }
        self.f_gull_957(&s_6915);
        self.f_shade_941(&s_6915);
        self.f_candles_942(&s_6915);
        if (P_6916.d[13].get() > 0.05) {
            self.f_icicles_943(&s_6915);
        }
        self.f_trickles_948(&s_6915);
        self.f_runnels_950(&s_6915);
        self.f_beach_944(&s_6915);
        self.f_castShadow_945(&s_6915);
        self.f_gateLight_973(&s_6915);
        self.f_slides_951(&s_6915);
        self.f_slump_971(&s_6915);
        self.f_treasures_965(&s_6915);
        self.f_swell_963(&s_6915);
        self.f_backwash_964(&s_6915);
        if (P_6916.d[3].get() > 0.05) {
            self.f_breaker_946(&s_6915, 0.5, 0.6);
            self.f_breaker_946(&s_6915, 0.0, 1.0);
        }
        if (P_6916.d[16].get() > 0.2) {
            self.f_torrent_972(&s_6915);
        }
        self.f_hailLie_955(&s_6915);
        self.f_hailRoll_970(&s_6915);
        self.f_toys_968(&s_6915);
        self.f_wash_967(&s_6915);
        if (P_6916.d[9].get() > 0.01) {
            self.f_fogVeil_952(&s_6915);
        }
        self.f_spindrift_949(&s_6915);
        if (P_6916.d[2].get() > 0.01) {
            self.f_rainFall_953(&s_6915);
        }
        self.f_hailFall_954(&s_6915);
        self.f_flakes_956(&s_6915);
    }

    fn f___frame_978(&self, op_6922: f64, t_6923: f64, dt_6924: f64, tod_6925: Sym, wx_6926: Sym, wind_6927: f64, page_6928: Sym, haze_6929: f64, lights_6930: bool, k_6931: f64, tt_6932: f64, p_6933: f64) {
        let mut o_6934: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_977();
        }
        if (op_6922 == 9.0) {
            self.f_anon_611();
            self.g___c_311.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), sandc_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6934 = R::new(S0 { tod_: Cell::new(tod_6925), wx_: Cell::new(wx_6926), wind_: Cell::new(wind_6927), haze_: Cell::new(haze_6929), lights_: Cell::new(lights_6930), future_: Cell::new(wx_6926), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6928) });
        self.g___c_311.t_.set(t_6923);;
        self.g___c_311.dt_.set(dt_6924);;
        self.g_WFLOOR_300.set(1);;
        self.f_noClip_19();
        self.f_anon_974(&self.g___c_311, &o_6934);
        self.f_noClip_19();
    }

    fn f_smooth01_150_5(&self, p_1389: i64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 as f64) - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_anon_885(&self) {
        let l_g_GR_5963 = self.g_GR_5963.sl();
        let l_g_UPN_5966 = self.g_UPN_5966.sl();
        let l_g_PIT_5964 = self.g_PIT_5964.sl();
        let l_g_GUL_5965 = self.g_GUL_5965.sl();
        let l_g_GE_5967 = self.g_GE_5967.sl();
        let mut x_6156: f64 = f64::NAN;
        let mut y_6157: i64 = 0;
        let mut i_6158: i64 = 0;
        let mut p_6159: i64 = 0;
        let mut q_6160: i64 = 0;
        let mut e_6161: i64 = 0;
        let mut m_6162: f64 = f64::NAN;
        let mut p_2_9062: i64 = 0;
        let mut p_3_9063: i64 = 0;
        let mut p_4_9064: i64 = 0;
        let mut x_3_9066: i64 = 0;
        let mut x_4_9067: f64 = f64::NAN;
        let mut x_5_9068: i64 = 0;
        let mut y_3_9070: i64 = 0;
        let mut y_4_9071: i64 = 0;
        let mut y_5_9072: i64 = 0;
        let mut q_3_9074: f64 = f64::NAN;
        let mut q_4_9075: f64 = f64::NAN;
        let mut e_3_9077: i64 = 0;
        let mut e_4_9078: f64 = f64::NAN;
        let mut m_3_9080: f64 = f64::NAN;
        let mut m_4_9081: f64 = f64::NAN;
        let mut m_5_9082: f64 = f64::NAN;
        p_6159 = 0;;
        'l1: while (p_6159 < 8192) {
            x_6156 = ((p_6159 % 128) as f64);;
            y_6157 = (i32f(((p_6159 as f64) / 128.0)) | i32i(0));;
            { let t0 = p_6159; let t1 = (((self.f_hsh_622_0(((p_6159 as f64) * 1.37)) - 0.5) * 0.09) + ((self.f_hsh_622_0((((i64f(m::floor((x_6156 / 2.0))) as f64) * 3.1) + ((y_6157 as f64) * 17.7))) - 0.5) * 0.06)); l_g_GR_5963.set(t0, t1); };
            { let t2 = p_6159; let t3 = ((0.42 + (0.5 * self.f_nz_877_2((x_6156 * 5.0), (y_6157 * 4)))) + (0.22 * (self.f_hsh_622_0(((p_6159 as f64) * 2.3)) - 0.5))); l_g_UPN_5966.set(t2, t3); };
            p_6159 = p_6159 + 1;
        }
        y_3_9070 = 3;;
        'l2: while (y_3_9070 < 64) {
            x_3_9066 = 2;;
            'l3: while (x_3_9066 < (128 - 3)) {
                'c3: {
                    q_6160 = (x_3_9066 + i64f(m::floor((self.f_hsh_622_0((((x_3_9066 as f64) * 3.3) + (y_3_9070 as f64))) * 4.0))));;
                    e_6161 = (y_3_9070 + i64f(m::floor((self.f_hsh_622_0(((x_3_9066 as f64) + ((y_3_9070 as f64) * 5.1))) * 3.0))));;
                    if ((e_6161 > 62) || (q_6160 > 125)) {
                        break 'c3;
                    }
                    p_2_9062 = ((e_6161 * 128) + q_6160);;
                    { let t4 = p_2_9062; let t5 = l_g_PIT_5964.get(t4); let t6 = (t5 - 0.42); l_g_PIT_5964.set(t4, t6);  };
                    { let t7 = (p_2_9062 + 1); let t8 = l_g_PIT_5964.get(t7); let t9 = (t8 - 0.3); l_g_PIT_5964.set(t7, t9);  };
                    { let t10 = (p_2_9062 + 128); let t11 = l_g_PIT_5964.get(t10); let t12 = (t11 + 0.2); l_g_PIT_5964.set(t10, t12);  };
                    { let t13 = ((p_2_9062 + 128) + 1); let t14 = l_g_PIT_5964.get(t13); let t15 = (t14 + 0.26); l_g_PIT_5964.set(t13, t15);  };
                }
                x_3_9066 = (x_3_9066 + 5);;
            }
            y_3_9070 = (y_3_9070 + 4);;
        }
        i_6158 = 0;;
        'l4: while (i_6158 < 30) {
            x_4_9067 = (40.0 + (self.f_hsh_622_0(((i_6158 as f64) * 4.3)) * 84.0));;
            y_4_9071 = (20 + i64f(m::floor((self.f_hsh_622_0(((i_6158 as f64) * 7.9)) * 22.0))));;
            m_6162 = self.f_hsh_622_0(((i_6158 as f64) * 2.9));;
            e_3_9077 = 0;;
            'l5: while ((e_3_9077 < 26) && ((y_4_9071 + e_3_9077) < 57)) {
                x_4_9067 = (x_4_9067 + ((self.f_nz_877_0(((i_6158 * 31) + (e_3_9077 * 5)), (i_6158 * 7)) - 0.5) * 1.6));;
                p_3_9063 = (((y_4_9071 + e_3_9077) * 128) + i64f(m::round(x_4_9067)));;
                if (l_g_GUL_5965.get(p_3_9063) > m_6162) {
                    l_g_GUL_5965.set(p_3_9063, ((m_6162 * 0.8) + ((e_3_9077 as f64) * 0.006)));;
                }
                if ((e_3_9077 > 9) && (l_g_GUL_5965.get((p_3_9063 + 1)) > m_6162)) {
                    l_g_GUL_5965.set((p_3_9063 + 1), ((m_6162 * 0.8) + 0.3));;
                }
                e_3_9077 = e_3_9077 + 1;
            }
            i_6158 = i_6158 + 1;
        }
        y_5_9072 = 46;;
        'l6: while (y_5_9072 < 64) {
            x_5_9068 = 0;;
            'l7: while (x_5_9068 < 128) {
                p_4_9064 = ((y_5_9072 * 128) + x_5_9068);;
                e_4_9078 = ((0.1 + ((((y_5_9072 - 47) as f64) / 17.0) * 0.66)) + ((self.f_nz_877_2(((x_5_9068 as f64) * 2.2), (y_5_9072 * 5)) - 0.5) * 0.16));;
                e_4_9078 = (e_4_9078 + (self.f_smooth01_150_5(x_5_9068, (42.0 + (((y_5_9072 - 58) as f64) * 0.8)), (58.0 + (((y_5_9072 - 58) as f64) * 0.8))) * 1.3));;
                if (y_5_9072 < 56) {
                    e_4_9078 = (e_4_9078 + (self.f_smooth01_150_4(x_5_9068, 36, 44) * 1.0));;
                }
                if ((x_5_9068 > 12) && (x_5_9068 < 44)) {
                    q_3_9074 = (56.6 + (0.5 * m::sin(((x_5_9068 as f64) * 0.13))));;
                    m_3_9080 = (m::abs(((y_5_9072 as f64) - q_3_9074)) / (2.2 + (((44 - x_5_9068) as f64) * 0.06)));;
                    if (m_3_9080 < 1.0) {
                        e_4_9078 = m::min(e_4_9078, ((0.02 + ((0.3 * m_3_9080) * m_3_9080)) + (((44 - x_5_9068) as f64) * 0.012)));;
                    }
                }
                if (x_5_9068 >= 44) {
                    q_4_9075 = ((((59.4 + (5.2 * self.f_smooth01_150_4(x_5_9068, 62, 70))) - (1.4 * self.f_smooth01_150_4(x_5_9068, 86, 92))) - (4.6 * self.f_smooth01_150_4(x_5_9068, 96, 104))) + (0.5 * m::sin(((x_5_9068 as f64) * 0.5))));;
                    if ((y_5_9072 as f64) < q_4_9075) {
                        m_4_9081 = (m::abs(((y_5_9072 as f64) - ((56.0 + q_4_9075) / 2.0))) / ((q_4_9075 - 55.0) / 2.0));;
                        e_4_9078 = (0.02 + ((0.3 * m_4_9081) * m_4_9081));;
                    } else {
                        e_4_9078 = m::min(1.35, (((0.36 + (((y_5_9072 as f64) - q_4_9075) * 0.13)) + (self.f_smooth01_150_4(x_5_9068, 98, 112) * 0.3)) + ((self.f_nz_877_0((x_5_9068 * 3), (y_5_9072 * 7)) - 0.5) * 0.1)));;
                    }
                    m_5_9082 = (m::sq((((x_5_9068 as f64) - 98.5) / 5.6)) + m::sq((((y_5_9072 - 62) as f64) / 1.7)));;
                    if ((m_5_9082 < 1.3) && (y_5_9072 > 59)) {
                        e_4_9078 = m::min(e_4_9078, ((0.3 * m_5_9082) - 0.12));;
                    }
                }
                l_g_GE_5967.set(p_4_9064, e_4_9078);;
                x_5_9068 = x_5_9068 + 1;
            }
            y_5_9072 = y_5_9072 + 1;
        }
    }

    fn f_anon_884(&self) {
        self.f_anon_885();
    }

    fn call0(&self, f_: u16) {
        match f_ {
            884 => { self.f_anon_884(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_881(&self) {
        let l_g_CD_5960 = self.g_CD_5960.sl();
        let l_g_CL9_5961 = self.g_CL9_5961.sl();
        self.g_y_6137.set(0);;
        'l1: while (self.g_y_6137.get() < 64) {
            self.g_x_6136.set(0);;
            'l2: while (self.g_x_6136.get() < 256) {
                self.g_q_6138.set(0.0);;
                (Arr::<[f64; 3]>::of(vec![[2.0, 2.0, 0.6], [4.0, 5.0, 0.4]])).for_each(|b0_: [f64; 3], b1_: i64| { let mut d_6153: [f64; 3] = b0_;         self.g_q_6138.set((self.g_q_6138.get() + ((l_g_CD_5960.get(((self.g_y_6137.get() * 256) + self.g_x_6136.get())) - l_g_CD_5960.get((((i32f((((self.g_y_6137.get() + 64) as f64) - d_6153[1])) & i32i(63)) * 256) + (i32f((((self.g_x_6136.get() + 256) as f64) - d_6153[0])) & i32i(255))))) * d_6153[2])));;
 });
                { let t0 = ((self.g_y_6137.get() * 256) + self.g_x_6136.get()); let t1 = self.f_clamp_2_0(((0.5 + (self.g_q_6138.get() * 1.5)) + ((l_g_CD_5960.get(((self.g_y_6137.get() * 256) + self.g_x_6136.get())) - 0.5) * 0.35)), 0, 1); l_g_CL9_5961.set(t0, t1); };
                self.g_x_6136.set(self.g_x_6136.get() + 1);
            }
            self.g_y_6137.set(self.g_y_6137.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            881 => { self.f_anon_881(); },
            _ => undef_fn(f_),
        }
    }
}
