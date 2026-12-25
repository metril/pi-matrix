// Converted from the JS world "marblerun" by app/worlds/convert/node/emit.mjs. Do not edit: change the converter, the patch file or the mockup.
#![allow(warnings, clippy::all)]
use super::rt::*;
use std::cell::Cell;
#[cold] fn undef_fn(i: u16) -> ! { panic!("function {i} not in table") }
static DATA: &[u8] = include_bytes!("marblerun.bin");
static BLOBS: [&[u8]; 27] = [include_bytes!("blobs/f8268c324f.bin"), include_bytes!("blobs/3d1ca3fe6b.bin"), include_bytes!("blobs/b49299a2a2.bin"), include_bytes!("blobs/8c86fbcc08.bin"), include_bytes!("blobs/7795bb1eac.bin"), include_bytes!("blobs/3e6b02e117.bin"), include_bytes!("blobs/81cfce63af.bin"), include_bytes!("blobs/0350655951.bin"), include_bytes!("blobs/64de66561e.bin"), include_bytes!("blobs/bf807119bb.bin"), include_bytes!("blobs/c088460c86.bin"), include_bytes!("blobs/ee56326d56.bin"), include_bytes!("blobs/b8daf1b69c.bin"), include_bytes!("blobs/ee48071afd.bin"), include_bytes!("blobs/5cccf0ba3a.bin"), include_bytes!("blobs/674f92dc84.bin"), include_bytes!("blobs/2a23b15628.bin"), include_bytes!("blobs/3af44861e8.bin"), include_bytes!("blobs/85668d319e.bin"), include_bytes!("blobs/bba10d15c8.bin"), include_bytes!("blobs/4f72d3afb2.bin"), include_bytes!("blobs/6325b10a48.bin"), include_bytes!("blobs/57512673ca.bin"), include_bytes!("blobs/ff3438fe9f.bin"), include_bytes!("blobs/d7857cb0d7.bin"), include_bytes!("blobs/c1a4566f58.bin"), include_bytes!("blobs/c5ad348f98.bin")];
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
    mrun2_: JC<R<S6>>,
}
impl Ld for S3 { fn ld(r: &mut Rd) -> Self { let _ = &r; S3 { ev_: Ld::ld(r), wk_: Ld::ld(r), mrun2_: Ld::ld(r) } } }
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
    sc_: Cell<f64>,
    hr_: Cell<f64>,
    t_: Cell<f64>,
    dt_: Cell<f64>,
    ch_: Cell<f64>,
    hc_: Cell<f64>,
    w_: JC<Ta<f64>>,
    w0_: JC<Ta<f64>>,
    h_: JC<Ta<f64>>,
    h0_: JC<Ta<f64>>,
    L_: JC<R<S10>>,
    wa_: Cell<f64>,
    wv_: Cell<f64>,
    dr_: Cell<f64>,
    rp_: Cell<f64>,
    fp_: Cell<f64>,
    wp_: Cell<f64>,
    gu_: Cell<f64>,
    m_: JC<Arr<R<S11>>>,
    bt_: Cell<f64>,
    bs_: Cell<f64>,
    bc_: Cell<f64>,
    bk_: Cell<f64>,
    see_: Cell<f64>,
    sv_: Cell<f64>,
    bar_: JC<Ta<f64>>,
    gt_: Cell<f64>,
    gx_: Cell<f64>,
    gr_: Cell<f64>,
    dom_: JC<Ta<f64>>,
    dv_: JC<Ta<f64>>,
    ds_: Cell<f64>,
    rod_: Cell<f64>,
    shk_: Cell<f64>,
    lamp_: Cell<f64>,
    bow_: Cell<f64>,
    wet_: Cell<f64>,
    sn_: JC<Ta<f64>>,
    fa_: Cell<f64>,
    fx_: Cell<f64>,
    fy_: Cell<f64>,
    cup_: JC<Ta<f64>>,
    ro_: Cell<f64>,
    hs_: JC<Arr<R<S16>>>,
    tl_: Cell<f64>,
    sfr_: JC<R<S12>>,
    fr_: Cell<f64>,
    fk_: Cell<f64>,
}
impl Ld for S6 { fn ld(r: &mut Rd) -> Self { let _ = &r; S6 { sc_: Ld::ld(r), hr_: Ld::ld(r), t_: Ld::ld(r), dt_: Ld::ld(r), ch_: Ld::ld(r), hc_: Ld::ld(r), w_: Ld::ld(r), w0_: Ld::ld(r), h_: Ld::ld(r), h0_: Ld::ld(r), L_: Ld::ld(r), wa_: Ld::ld(r), wv_: Ld::ld(r), dr_: Ld::ld(r), rp_: Ld::ld(r), fp_: Ld::ld(r), wp_: Ld::ld(r), gu_: Ld::ld(r), m_: Ld::ld(r), bt_: Ld::ld(r), bs_: Ld::ld(r), bc_: Ld::ld(r), bk_: Ld::ld(r), see_: Ld::ld(r), sv_: Ld::ld(r), bar_: Ld::ld(r), gt_: Ld::ld(r), gx_: Ld::ld(r), gr_: Ld::ld(r), dom_: Ld::ld(r), dv_: Ld::ld(r), ds_: Ld::ld(r), rod_: Ld::ld(r), shk_: Ld::ld(r), lamp_: Ld::ld(r), bow_: Ld::ld(r), wet_: Ld::ld(r), sn_: Ld::ld(r), fa_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), cup_: Ld::ld(r), ro_: Ld::ld(r), hs_: Ld::ld(r), tl_: Ld::ld(r), sfr_: Ld::ld(r), fr_: Ld::ld(r), fk_: Ld::ld(r) } } }
pub struct S7 {
    t_: Cell<f64>,
    dt_: Cell<f64>,
    st_: JC<R<S3>>,
    s_: JC<R<S24>>,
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
impl Ld for S9 { fn ld(r: &mut Rd) -> Self { let _ = &r; S9 { t_: Ld::ld(r), dt_: Ld::ld(r), s_: Ld::ld(r), el_: Ld::ld(r), sky_: Ld::ld(r), sunA_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), dayF_: Ld::ld(r), nightF_: Ld::ld(r), duskF_: Ld::ld(r), wind_: Ld::ld(r), wf_: Ld::ld(r), dr_: Ld::ld(r), sw_: Ld::ld(r), fl_: Ld::ld(r), wx_: Ld::ld(r), rain_: Ld::ld(r), snow_: Ld::ld(r), storm_: Ld::ld(r), cloudy_: Ld::ld(r), lights_: Ld::ld(r), haze_: Ld::ld(r), future_: Ld::ld(r), sa_: Ld::ld(r) } } }
pub struct S10 {
    /// sn wn ra fl sl th ic oc ms fg su wi cu hl fk wt pt
    d: [Cell<f64>; 17],
    x: Extra<f64>,
}
impl Ld for S10 { fn ld(r: &mut Rd) -> Self { let _ = &r; S10 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S10: [Sym; 17] = [Sym(183), Sym(187), Sym(179), Sym(186), Sym(181), Sym(176), Sym(184), Sym(173), Sym(177), Sym(178), Sym(189), Sym(175), Sym(174), Sym(180), Sym(182), Sym(185), Sym(188)];
#[inline] fn K_S10_(k: Sym) -> Option<usize> { match k.0 { 183 => Some(0), 187 => Some(1), 179 => Some(2), 186 => Some(3), 181 => Some(4), 176 => Some(5), 184 => Some(6), 173 => Some(7), 177 => Some(8), 178 => Some(9), 189 => Some(10), 175 => Some(11), 174 => Some(12), 180 => Some(13), 182 => Some(14), 185 => Some(15), 188 => Some(16), _ => None } }
impl S10 {
    fn dg(&self, k: Sym) -> f64 { match K_S10_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: f64) { match K_S10_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S11 {
    id_: Cell<f64>,
    big_: Cell<f64>,
    r_: Cell<f64>,
    c1_: JC<Arr<f64>>,
    c2_: JC<Arr<f64>>,
    md_: Cell<f64>,
    u_: Cell<f64>,
    q_: Cell<f64>,
    l_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    z_: Cell<f64>,
    ro_: Cell<f64>,
    k_: Cell<f64>,
    hx_: Cell<f64>,
    hy_: Cell<f64>,
    cp_: Cell<f64>,
    sl_: Cell<f64>,
    hop_: Cell<f64>,
    wt_: Cell<f64>,
}
impl Ld for S11 { fn ld(r: &mut Rd) -> Self { let _ = &r; S11 { id_: Ld::ld(r), big_: Ld::ld(r), r_: Ld::ld(r), c1_: Ld::ld(r), c2_: Ld::ld(r), md_: Ld::ld(r), u_: Ld::ld(r), q_: Ld::ld(r), l_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), z_: Ld::ld(r), ro_: Ld::ld(r), k_: Ld::ld(r), hx_: Ld::ld(r), hy_: Ld::ld(r), cp_: Ld::ld(r), sl_: Ld::ld(r), hop_: Ld::ld(r), wt_: Ld::ld(r) } } }
pub struct S12 {
    m_: JC<R<S21>>,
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
impl Ld for S12 { fn ld(r: &mut Rd) -> Self { let _ = &r; S12 { m_: Ld::ld(r), c_: Ld::ld(r), sl_: Ld::ld(r), levels_: Ld::ld(r), on_: Ld::ld(r), X_: Ld::ld(r), q_: Ld::ld(r), tint_: Ld::ld(r), row_: Ld::ld(r), t_: Ld::ld(r), id_: Ld::ld(r), fresh_: Ld::ld(r), rain_: Ld::ld(r), ground_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), flash_: Ld::ld(r), fx_: Ld::ld(r), fy_: Ld::ld(r), haze_: Ld::ld(r), bs_: Ld::ld(r), ub_: Ld::ld(r), bid_: Ld::ld(r), nb_: Ld::ld(r), storm_: Ld::ld(r), pn_: Ld::ld(r), free_: Ld::ld(r), px_: Ld::ld(r), bx_: Ld::ld(r), by_: Ld::ld(r), pp_: Ld::ld(r), pa_: Ld::ld(r), bolt_: Ld::ld(r), w_: Ld::ld(r), born_: Ld::ld(r), kind_: Ld::ld(r), only_: Ld::ld(r), side_: Ld::ld(r), clk_: Ld::ld(r), tb_: Ld::ld(r), u_: Ld::ld(r), sx_: Ld::ld(r), sa_: Ld::ld(r), sy_: Ld::ld(r), light_: Ld::ld(r), rest_: Ld::ld(r), base_: Ld::ld(r), from_: Ld::ld(r), last_: Ld::ld(r), py_: Ld::ld(r), gain_: Ld::ld(r), top_: Ld::ld(r), pt_: Ld::ld(r) } } }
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
static K_S14: [Sym; 3] = [Sym(190), Sym(135), Sym(136)];
#[inline] fn K_S14_(k: Sym) -> Option<usize> { match k.0 { 190 => Some(0), 135 => Some(1), 136 => Some(2), _ => None } }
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
    md_: Cell<f64>,
    x_: Cell<f64>,
    y_: Cell<f64>,
    vx_: Cell<f64>,
    vy_: Cell<f64>,
    u_: Cell<f64>,
    q_: Cell<f64>,
    r_: Cell<f64>,
    l_: Cell<f64>,
    z_: Cell<f64>,
    t_: Cell<f64>,
    n_: Cell<f64>,
}
impl Ld for S16 { fn ld(r: &mut Rd) -> Self { let _ = &r; S16 { md_: Ld::ld(r), x_: Ld::ld(r), y_: Ld::ld(r), vx_: Ld::ld(r), vy_: Ld::ld(r), u_: Ld::ld(r), q_: Ld::ld(r), r_: Ld::ld(r), l_: Ld::ld(r), z_: Ld::ld(r), t_: Ld::ld(r), n_: Ld::ld(r) } } }
pub struct S17 {
    /// oc cu wi th ms fg ra hl sl fk sn ic wt fl wn pt su
    d: [JC<Arr<f64>>; 17],
    x: Extra<Arr<f64>>,
}
impl Ld for S17 { fn ld(r: &mut Rd) -> Self { let _ = &r; S17 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S17: [Sym; 17] = [Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189)];
#[inline] fn K_S17_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 176 => Some(3), 177 => Some(4), 178 => Some(5), 179 => Some(6), 180 => Some(7), 181 => Some(8), 182 => Some(9), 183 => Some(10), 184 => Some(11), 185 => Some(12), 186 => Some(13), 187 => Some(14), 188 => Some(15), 189 => Some(16), _ => None } }
impl S17 {
    fn dg(&self, k: Sym) -> Arr<f64> { match K_S17_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: Arr<f64>) { match K_S17_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S18 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: JC<Arr<f64>>,
}
impl Ld for S18 { fn ld(r: &mut Rd) -> Self { let _ = &r; S18 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S19 {
    /// oc cu wi th ms fg ra hl sl fk sn ic wt fl wn pt su
    d: [Cell<[f64; 3]>; 17],
    x: Extra<[f64; 3]>,
}
impl Ld for S19 { fn ld(r: &mut Rd) -> Self { let _ = &r; S19 { d: std::array::from_fn(|_| Ld::ld(r)), x: Default::default(),  } } }
static K_S19: [Sym; 17] = [Sym(173), Sym(174), Sym(175), Sym(176), Sym(177), Sym(178), Sym(179), Sym(180), Sym(181), Sym(182), Sym(183), Sym(184), Sym(185), Sym(186), Sym(187), Sym(188), Sym(189)];
#[inline] fn K_S19_(k: Sym) -> Option<usize> { match k.0 { 173 => Some(0), 174 => Some(1), 175 => Some(2), 176 => Some(3), 177 => Some(4), 178 => Some(5), 179 => Some(6), 180 => Some(7), 181 => Some(8), 182 => Some(9), 183 => Some(10), 184 => Some(11), 185 => Some(12), 186 => Some(13), 187 => Some(14), 188 => Some(15), 189 => Some(16), _ => None } }
impl S19 {
    fn dg(&self, k: Sym) -> [f64; 3] { match K_S19_(k) { Some(i) => self.d[i].get(), None => self.x.get(k) } }
    fn ds(&self, k: Sym, v: [f64; 3]) { match K_S19_(k) { Some(i) => self.d[i].set(v), None => self.x.set(k, v) } }
}
pub struct S20 {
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
impl Ld for S20 { fn ld(r: &mut Rd) -> Self { let _ = &r; S20 { id_: Ld::ld(r), x0_: Ld::ld(r), x1_: Ld::ld(r), y0_: Ld::ld(r), y1_: Ld::ld(r), top_: Ld::ld(r), base_: Ld::ld(r), ground_: Ld::ld(r), light_: Ld::ld(r), from_: Ld::ld(r), levels_: Ld::ld(r), haze_: Ld::ld(r), tint_: Ld::ld(r), designs_: Ld::ld(r), free_: Ld::ld(r), rain_: Ld::ld(r), flash_: Ld::ld(r), storm_: Ld::ld(r), size_: Ld::ld(r) } } }
pub struct S21 {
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
    en_: JC<Arr<R<S22>>>,
    F_: JC<Ta<f32>>,
    c_: Cell<f64>,
    Y_: Cell<f64>,
}
impl Ld for S21 { fn ld(r: &mut Rd) -> Self { let _ = &r; S21 { w_: Ld::ld(r), h_: Ld::ld(r), sx_: Ld::ld(r), sy_: Ld::ld(r), A_: Ld::ld(r), H_: Ld::ld(r), U_: Ld::ld(r), a_: Ld::ld(r), t_: Ld::ld(r), by_: Ld::ld(r), ty_: Ld::ld(r), gx_: Ld::ld(r), gy_: Ld::ld(r), rn_: Ld::ld(r), fl_: Ld::ld(r), L_: Ld::ld(r), en_: Ld::ld(r), F_: Ld::ld(r), c_: Ld::ld(r), Y_: Ld::ld(r) } } }
pub struct S22 {
    p_: JC<Ta<i32>>,
    k_: JC<Ta<f32>>,
    v_: JC<Ta<f32>>,
    m_: JC<Ta<f32>>,
}
impl Ld for S22 { fn ld(r: &mut Rd) -> Self { let _ = &r; S22 { p_: Ld::ld(r), k_: Ld::ld(r), v_: Ld::ld(r), m_: Ld::ld(r) } } }
pub struct S23 {
    _0_: Cell<f64>,
    _1_: JC<Arr<f64>>,
    _2_: JC<Arr<f64>>,
}
impl Ld for S23 { fn ld(r: &mut Rd) -> Self { let _ = &r; S23 { _0_: Ld::ld(r), _1_: Ld::ld(r), _2_: Ld::ld(r) } } }
pub struct S24 {
}
impl Ld for S24 { fn ld(r: &mut Rd) -> Self { let _ = &r; S24 {  } } }
pub struct W {
    rng: Rng,
    st: Strs,
    g_fb_5: Ta<u8>,
    g_clip_6: R<S8>,
    g_LIN9_17: Ta<f64>,
    g_DLI9_18: Ta<f64>,
    g_TOD_84: R<S14>,
    g_SKY_KEYS_85: Arr<R<S15>>,
    g_WFLOOR_300: Cell<f64>,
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
    g_PG_5950: Arr<Sym>,
    g_TB_5953: Arr<Arr<Arr<[f64; 3]>>>,
    g_CUR_5955: Arr<Arr<f64>>,
    g_HW_5956: Ta<f64>,
    g_LV_5957: R<S17>,
    g_LT_5958: R<S19>,
    g_LK_5959: Arr<Sym>,
    g_NZ_5960: Ta<f32>,
    g_CD_5962: Ta<f32>,
    g_CL_5963: Ta<f32>,
    g_OX_5966: Cell<i64>,
    g_QX_5970: Ta<f64>,
    g_QY_5971: Ta<f64>,
    g_QN_5972: Ta<f64>,
    g_QM_5973: Ta<f64>,
    g_QZ_5976: Arr<f64>,
    g_BARS_5983: Arr<[f64; 3]>,
    g_SEE_5984: [f64; 2],
    g_QA_5988: Ta<f64>,
    g_QB_5989: Ta<f64>,
    g_MT_5993: Ta<u8>,
    g_SH_5994: Ta<f32>,
    g_RM_5995: Ta<f32>,
    g_MAT_5998: Arr<Arr<f64>>,
    g_FU_6000: Ta<u8>,
    g_FUS_6001: Ta<f32>,
    g_CX_6003: Arr<f64>,
    g_CY_6004: Arr<f64>,
    g_CT_6005: Arr<f64>,
    g_CZ_6006: Arr<f64>,
    g_BIG_6008: Arr<R<S18>>,
    g_TINY_6009: Arr<Arr<f64>>,
    g_GIANT_6012: R<S23>,
    g_PLX_6023: Arr<f64>,
    g_PLY_6024: Arr<f64>,
    g_ORD_6029: Arr<R<S11>>,
    g_LUT_6040: Ta<f32>,
    g_AMB_6041: Ta<f64>,
    g_KEY_6042: Ta<f64>,
    g_CU1_6052: Ta<f32>,
    g_CU2_6053: Ta<f32>,
    g_CS_6054: Ta<f64>,
    g_RBC_6061: Arr<[f64; 3]>,
    g_HIL_6063: Arr<f64>,
    g_TRE_6064: Arr<f64>,
    g_FLW_6067: Arr<[f64; 3]>,
    g_FLC_6068: Arr<[f64; 3]>,
    g_RIM_6073: Arr<f64>,
    g_DISC_6074: Arr<f64>,
    g_BLD_6075: [f64; 6],
    g_CUPM_6076: [f64; 8],
    g_BARM_6081: [f64; 6],
    g_LMP_6091: Arr<[f64; 3]>,
    g_LMAP_6092: JC<Ta<f32>>,
    g_FA_6099: Arr<f64>,
    g_ICX_6100: Arr<f64>,
    g_SNC_6102: Arr<Arr<f64>>,
    g_ICC_6103: Arr<Arr<f64>>,
    g_GLB_6104: Arr<[f64; 2]>,
    g_FALLS_6110: Arr<[f64; 4]>,
    g_LFC_6117: Arr<[f64; 3]>,
    g_BGC_6124: Ta<u8>,
    g_RWD_6125: Ta<f32>,
    g_x_6143: Cell<i64>,
    g_y_6144: Cell<i64>,
    g_q_6145: Cell<f64>,
}
impl Core for W {
    const ID: &'static str = "marblerun";
    fn new() -> Self {
        let d = inflate(DATA);
        let r = &mut Rd::new(&d, &BLOBS);
        W { rng: Rng::default(), st: Strs::new(r), g_fb_5: Ld::ld(r), g_clip_6: Ld::ld(r), g_LIN9_17: Ld::ld(r), g_DLI9_18: Ld::ld(r), g_TOD_84: Ld::ld(r), g_SKY_KEYS_85: Ld::ld(r), g_WFLOOR_300: Ld::ld(r), g___lateOn_304: Ld::ld(r), g___L0_305: Ld::ld(r), g___L1_306: Ld::ld(r), g___c_311: Ld::ld(r), g_DATA_3701: Ld::ld(r), g_MAPS_3706: Ld::ld(r), g_NZ_3707: Ld::ld(r), g_C64_3708: Ld::ld(r), g_RAMP_3710: Ld::ld(r), g_GAP_3711: Ld::ld(r), g_BLT_3712: Ld::ld(r), g_PUL_3713: Ld::ld(r), g_PG_5950: Ld::ld(r), g_TB_5953: Ld::ld(r), g_CUR_5955: Ld::ld(r), g_HW_5956: Ld::ld(r), g_LV_5957: Ld::ld(r), g_LT_5958: Ld::ld(r), g_LK_5959: Ld::ld(r), g_NZ_5960: Ld::ld(r), g_CD_5962: Ld::ld(r), g_CL_5963: Ld::ld(r), g_OX_5966: Ld::ld(r), g_QX_5970: Ld::ld(r), g_QY_5971: Ld::ld(r), g_QN_5972: Ld::ld(r), g_QM_5973: Ld::ld(r), g_QZ_5976: Ld::ld(r), g_BARS_5983: Ld::ld(r), g_SEE_5984: Ld::ld(r), g_QA_5988: Ld::ld(r), g_QB_5989: Ld::ld(r), g_MT_5993: Ld::ld(r), g_SH_5994: Ld::ld(r), g_RM_5995: Ld::ld(r), g_MAT_5998: Ld::ld(r), g_FU_6000: Ld::ld(r), g_FUS_6001: Ld::ld(r), g_CX_6003: Ld::ld(r), g_CY_6004: Ld::ld(r), g_CT_6005: Ld::ld(r), g_CZ_6006: Ld::ld(r), g_BIG_6008: Ld::ld(r), g_TINY_6009: Ld::ld(r), g_GIANT_6012: Ld::ld(r), g_PLX_6023: Ld::ld(r), g_PLY_6024: Ld::ld(r), g_ORD_6029: Ld::ld(r), g_LUT_6040: Ld::ld(r), g_AMB_6041: Ld::ld(r), g_KEY_6042: Ld::ld(r), g_CU1_6052: Ld::ld(r), g_CU2_6053: Ld::ld(r), g_CS_6054: Ld::ld(r), g_RBC_6061: Ld::ld(r), g_HIL_6063: Ld::ld(r), g_TRE_6064: Ld::ld(r), g_FLW_6067: Ld::ld(r), g_FLC_6068: Ld::ld(r), g_RIM_6073: Ld::ld(r), g_DISC_6074: Ld::ld(r), g_BLD_6075: Ld::ld(r), g_CUPM_6076: Ld::ld(r), g_BARM_6081: Ld::ld(r), g_LMP_6091: Ld::ld(r), g_LMAP_6092: Ld::ld(r), g_FA_6099: Ld::ld(r), g_ICX_6100: Ld::ld(r), g_SNC_6102: Ld::ld(r), g_ICC_6103: Ld::ld(r), g_GLB_6104: Ld::ld(r), g_FALLS_6110: Ld::ld(r), g_LFC_6117: Ld::ld(r), g_BGC_6124: Ld::ld(r), g_RWD_6125: Ld::ld(r), g_x_6143: Ld::ld(r), g_y_6144: Ld::ld(r), g_q_6145: Ld::ld(r) }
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
    fn f___late_995(&self) {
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
        let mut k_2_8063: i64 = 0;
        let mut k_3_8064: i64 = 0;
        let mut k_4_8065: i64 = 0;
        let mut i_2_8066: i64 = 0;
        let mut i_3_8067: i64 = 0;
        let mut i_4_8068: i64 = 0;
        let mut p_2_8073: i64 = 0;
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
        i_2_8066 = 0;;
        'l2: while (i_2_8066 < self.st.len(s_3752)) {
            v_3758 = (i32i(i32i(i32i(v_3758) << (6 & 31))) | i32f(L_3753.get((self.st.char_at(s_3752, (i_2_8066 as f64)).0 as f64))));;
            k_3759 = (k_3759 + 6);;
            if (k_3759 >= 8) {
                k_3759 = (k_3759 - 8);;
                let _ = B_3757.push(((i32i((i32i(v_3758) >> (k_3759 & 31))) & i32i(255)) as f64));
                v_3758 = (i32i(v_3758) & i32i((i32i(i32i(1) << (k_3759 & 31)) - 1)));;
            }
            i_2_8066 = i_2_8066 + 1;
        }
        i_3_8067 = 0;;
        'l3: while (i_3_8067 < 4) {
            code_3761.set(((code_3761.get() * 256.0) + { let t0 = B_3757.get({ let o_ = at_3762.get(); at_3762.set(o_ + 1); o_ }); if tr(t0) { t0 } else { 0.0 } }));;
            i_3_8067 = i_3_8067 + 1;
        }
        y_3756 = 0;;
        'l4: while (y_3756 < 40) {
            x_3755 = 0;;
            'l5: while (x_3755 < 148) {
                'c5: {
                    i_4_8068 = ((y_3756 * 148) + x_3755);;
                    l_3767 = (if (x_3755 != 0) { (i_4_8068 - 1) } else { (-1) });;
                    u_3768 = (if (y_3756 != 0) { (i_4_8068 - 148) } else { (-1) });;
                    a_3770 = { let t1 = i_4_8068; let t2 = self.f_sym_594((((((if (l_3767 < 0) { 0 } else { A_3764.geti(l_3767) }) * 16) + ((if (u_3768 < 0) { 0 } else { A_3764.geti(u_3768) }) * 4)) + (if ((u_3768 < 0) || (x_3755 == (148 - 1))) { 0 } else { A_3764.geti((u_3768 + 1)) })) * 4), 2, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); A_3764.seti(t1, t2); t2 };;
                    if !(a_3770 != 0) {
                        if (l_3767 >= 0) {
                            H_3765.seti(i_4_8068, H_3765.geti(l_3767));;
                            U_3766.seti(i_4_8068, U_3766.geti(l_3767));;
                        }
                        break 'c5;
                    }
                    p_3769 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { H_3765.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { H_3765.geti(l_3767) } else { (i32i(((H_3765.geti(l_3767) + H_3765.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    k_2_8063 = (if ((l_3767 < 0) || (u_3768 < 0)) { 0 } else { 3.min((H_3765.geti(l_3767) - H_3765.geti(u_3768)).abs()) });;
                    { let t3 = i_4_8068; let t4 = self.f_sym_594((1024 + (((p_3769 * 4) + k_2_8063) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); H_3765.seti(t3, t4); };
                    k_3_8064 = (H_3765.geti(i_4_8068) - p_3769);;
                    k_4_8065 = (if (k_3_8064 < (-1)) { 0 } else { (if (k_3_8064 < 0) { 1 } else { (if (k_3_8064 == 0) { 2 } else { (if (k_3_8064 == 1) { 3 } else { 4 }) }) }) });;
                    p_2_8073 = (if ((l_3767 < 0) || !(A_3764.geti(l_3767) != 0)) { (if (u_3768 < 0) { 0 } else { U_3766.geti(u_3768) }) } else { (if ((u_3768 < 0) || !(A_3764.geti(u_3768) != 0)) { U_3766.geti(l_3767) } else { (i32i(((U_3766.geti(l_3767) + U_3766.geti(u_3768)) + 1)) >> (1 & 31)) }) });;
                    { let t5 = i_4_8068; let t6 = self.f_sym_594((4096 + (((p_2_8073 * 5) + k_4_8065) * 16)), 4, &P_3763, &rng_3760, &code_3761, &B_3757, &at_3762); U_3766.seti(t5, t6); };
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
        let mut c_2_6917: Arr<f64> = <Arr<f64>>::u();
        c_2_6917 = self.f_C_1(&c_343);;
        r_344 = self.f_lin_9(c_2_6917.get(0));
        g_345 = self.f_lin_9(c_2_6917.get(1));
        b_346 = self.f_lin_9(c_2_6917.get(2));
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
        let mut l_2_6918: f64 = f64::NAN;
        let mut m_2_6919: f64 = f64::NAN;
        let mut s_2_6920: f64 = f64::NAN;
        l_351 = ((L_350[0] + (0.3963377774 * L_350[1])) + (0.2158037573 * L_350[2]));
        m_352 = ((L_350[0] - (0.1055613458 * L_350[1])) - (0.0638541728 * L_350[2]));
        s_353 = ((L_350[0] - (0.0894841775 * L_350[1])) - (1.291485548 * L_350[2]));
        l_2_6918 = ((l_351 * l_351) * l_351);;
        m_2_6919 = ((m_352 * m_352) * m_352);;
        s_2_6920 = ((s_353 * s_353) * s_353);;
        return Arr::<f64>::of(vec![(self.f_dlin_10((((4.0767416621 * l_2_6918) - (3.3077115913 * m_2_6919)) + (0.2309699292 * s_2_6920))) as f64), (self.f_dlin_10(((((-1.2684380046) * l_2_6918) + (2.6097574011 * m_2_6919)) - (0.3413193965 * s_2_6920))) as f64), (self.f_dlin_10(((((-0.0041960863) * l_2_6918) - (0.7034186147 * m_2_6919)) + (1.707614701 * s_2_6920))) as f64)]);
    }

    fn f_mixLab_14(&self, a_355: &Arr<f64>, b_356: &Arr<f64>, t_357: f64) -> Arr<f64> {
        let mut A_358: [f64; 3] = <[f64; 3]>::u();
        let mut B_359: [f64; 3] = <[f64; 3]>::u();
        A_358 = self.f_labOf_13(&a_355);
        B_359 = self.f_labOf_13(&b_356);
        return self.f_fromLab_12([(A_358[0] + ((B_359[0] - A_358[0]) * t_357)), (A_358[1] + ((B_359[1] - A_358[1]) * t_357)), (A_358[2] + ((B_359[2] - A_358[2]) * t_357))]);
    }

    fn f_skyAt_75(&self, el_719: f64) -> Arr<Arr<f64>> {
        let mut k_720: Arr<R<S15>> = <Arr<R<S15>>>::u();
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

    fn f_wk_88(&self, c_817: &R<S7>, o_818: &R<S0>) -> R<S9> {
        let mut s_819: R<S5> = <R<S5>>::u();
        let mut T_820: R<S13> = <R<S13>>::u();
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
        return { let t17: f64 = t_822; let t18: f64 = dt_821; let t19: R<S5> = s_819.clone(); let t20: f64 = el_826; let t21: Arr<Arr<f64>> = self.f_skyAt_75(el_826); let t22: f64 = self.f_clamp_2_0(((el_826 + 0.12) / 0.15), 0, 1); let t23: f64 = (i64f(m::round(s_819.bx_.get())) as f64); let t24: f64 = (i64f(m::round(s_819.by_.get())) as f64); let t25: f64 = self.f_clamp_2_0((el_826 / 0.5), 0, 1); let t26: f64 = self.f_clamp_2_0(((-el_826) / 0.25), 0, 1); let t27: f64 = self.f_clamp_2_0((1.0 - (m::abs((el_826 - 0.12)) / 0.2)), 0, 1); let t28: f64 = s_819.wind_.get(); let t29: f64 = wf_825; let t30: f64 = s_819.dr_.get(); let t31: f64 = s_819.sw_.get(); let t32: f64 = s_819.fl_.get(); let t33: Sym = o_818.wx_.get(); let t34: bool = ((o_818.wx_.get() == Sym(132)) || storm_823); let t35: bool = (o_818.wx_.get() == Sym(131)); let t36: bool = storm_823; let t37: bool = (o_818.wx_.get() != Sym(133)); let t38: bool = o_818.lights_.get(); let t39: f64 = o_818.haze_.get(); let t40: Sym = o_818.future_.get(); let t41: f64 = s_819.sa_.get(); R::new(S9 { t_: Cell::new(t17), dt_: Cell::new(t18), s_: JC::new(t19), el_: Cell::new(t20), sky_: JC::new(t21), sunA_: Cell::new(t22), bx_: Cell::new(t23), by_: Cell::new(t24), dayF_: Cell::new(t25), nightF_: Cell::new(t26), duskF_: Cell::new(t27), wind_: Cell::new(t28), wf_: Cell::new(t29), dr_: Cell::new(t30), sw_: Cell::new(t31), fl_: Cell::new(t32), wx_: Cell::new(t33), rain_: Cell::new(t34), snow_: Cell::new(t35), storm_: Cell::new(t36), cloudy_: Cell::new(t37), lights_: Cell::new(t38), haze_: Cell::new(t39), future_: Cell::new(t40), sa_: Cell::new(t41) }) };
    }

    fn f_sceneOf_909(&self, o_6295: &R<S0>) -> i64 {
        let mut i_6296: i64 = 0;
        i_6296 = { let x_ = o_6295.page_.get(); self.g_PG_5950.index_by(|y| *y == x_) };
        if (i_6296 >= 0) {
            return i_6296;
        }
        return (if (o_6295.wx_.get() == Sym(130)) { 11 } else { (if (o_6295.wx_.get() == Sym(131)) { 9 } else { (if (o_6295.wx_.get() == Sym(132)) { 5 } else { (if (o_6295.wind_.get() >= 18.0) { 2 } else { (if (o_6295.wx_.get() == Sym(134)) { 3 } else { 0 }) }) }) }) });
    }

    fn f_hourOf_910(&self, o_6297: &R<S0>) -> i64 {
        return (if (o_6297.tod_.get() == Sym(135)) { 1 } else { (if (o_6297.tod_.get() == Sym(136)) { 2 } else { 0 }) });
    }

    fn f_lampOn_913(&self, s_6304: &R<S6>) -> f64 {
        return (if (s_6304.hr_.get() == 2.0) { 1.0 } else { (if (s_6304.hr_.get() == 1.0) { 0.8 } else { (Arr::<f64>::of(vec![0.0, 0.0, 0.0, 0.0, 0.45, 0.0, 0.5, 0.0, 0.3, 0.0, 0.0, 0.8])).getf(s_6304.sc_.get()) }) });
    }

    fn f_at_901(&self, m_6254: &R<S11>) {
        let l_g_QA_5988 = self.g_QA_5988.sl();
        let l_g_QB_5989 = self.g_QB_5989.sl();
        let l_g_QX_5970 = self.g_QX_5970.sl();
        let l_g_QN_5972 = self.g_QN_5972.sl();
        let l_g_QY_5971 = self.g_QY_5971.sl();
        let l_g_QM_5973 = self.g_QM_5973.sl();
        let mut i_6255: f64 = f64::NAN;
        let mut t_6256: f64 = f64::NAN;
        let mut f_6257: f64 = f64::NAN;
        let mut r_6258: f64 = f64::NAN;
        i_6255 = m_6254.q_.get();
        t_6256 = m_6254.u_.get();
        'l1: while ((i_6255 < ((726 - 2) as f64)) && (l_g_QA_5988.getf((i_6255 + 1.0)) < t_6256)) {
            i_6255 = i_6255 + 1.0;
        }
        'l2: while ((i_6255 > 0.0) && (l_g_QA_5988.getf(i_6255) > t_6256)) {
            i_6255 = i_6255 - 1.0;
        }
        m_6254.q_.set(i_6255);;
        f_6257 = self.f_clamp_2_0(((t_6256 - l_g_QA_5988.getf(i_6255)) / ((l_g_QA_5988.getf((i_6255 + 1.0)) - l_g_QA_5988.getf(i_6255)) + 1e-9)), 0, 1);
        r_6258 = m_6254.r_.get();
        m_6254.l_.set((l_g_QB_5989.getf(i_6255) + ((l_g_QB_5989.getf((i_6255 + 1.0)) - l_g_QB_5989.getf(i_6255)) * f_6257)));;
        m_6254.x_.set(((l_g_QX_5970.getf(i_6255) + ((l_g_QX_5970.getf((i_6255 + 1.0)) - l_g_QX_5970.getf(i_6255)) * f_6257)) + (l_g_QN_5972.getf(i_6255) * r_6258)));;
        m_6254.y_.set(((l_g_QY_5971.getf(i_6255) + ((l_g_QY_5971.getf((i_6255 + 1.0)) - l_g_QY_5971.getf(i_6255)) * f_6257)) + (l_g_QM_5973.getf(i_6255) * r_6258)));;
        m_6254.z_.set(self.g_QZ_5976.getf(i_6255));;
    }

    fn f_smooth01_150_0(&self, p_1389: f64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_pile_919(&self, m_6338: &R<S11>, tilt_6339: f64) {
        let mut a_6340: f64 = f64::NAN;
        let mut co_6341: f64 = f64::NAN;
        let mut si_6342: f64 = f64::NAN;
        let mut u_6343: f64 = f64::NAN;
        let mut v_6344: f64 = f64::NAN;
        m_6338.x_.set((80.0 + self.g_PLX_6023.getf(m_6338.sl_.get())));;
        m_6338.y_.set(((25.0 - 1.4) + (self.g_PLY_6024.getf(m_6338.sl_.get()) * 0.75)));;
        if (tilt_6339 > 0.001) {
            a_6340 = ((-(self.f_smooth01_150_0(tilt_6339, 0, 1))) * 1.95);
            co_6341 = m::cos(a_6340);
            si_6342 = m::sin(a_6340);
            u_6343 = (((80 + 4) as f64) - m_6338.x_.get());
            v_6344 = ((m_6338.y_.get() - 25.0) + 5.0);
            m_6338.x_.set(((((80 + 4) as f64) - (u_6343 * co_6341)) + (v_6344 * si_6342)));;
            m_6338.y_.set(((((25 - 5) as f64) + (u_6343 * si_6342)) + (v_6344 * co_6341)));;
        }
    }

    fn f_hsh_622_0(&self, n_4188: f64) -> f64 {
        let mut n_2_8255: f64 = f64::NAN;
        n_2_8255 = (m::sin(((n_4188 * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8255 - (i64f(m::floor(n_2_8255)) as f64));
    }

    fn f_setup_911(&self, c_6298: &R<S7>, o_6299: &R<S0>) -> R<S6> {
        let mut s_6300: R<S6> = <R<S6>>::u();
        let mut i_6301: i64 = 0;
        let mut m_6302: R<S11> = <R<S11>>::u();
        let mut i_2_9033: i64 = 0;
        s_6300 = { let t0 = c_6298.st_.get(); let t1 = { let t2: f64 = (self.f_sceneOf_909(&o_6299) as f64); let t3: f64 = (self.f_hourOf_910(&o_6299) as f64); let t4: f64 = 1e-9; let t5: f64 = 0.05; let t6: f64 = 60.5; let t7: f64 = 60.5; let t8: Ta<f64> = Ta::<f64>::new(12.0); let t9: Ta<f64> = Ta::<f64>::new(12.0); let t10: Ta<f64> = Ta::<f64>::new(3.0); let t11: Ta<f64> = Ta::<f64>::new(3.0); let t12: R<S10> = R::new(S10 { d: [Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN), Cell::new(f64::NAN)], x: Default::default() }); let t13: f64 = (0.3 + 1e-9); let t14: f64 = 0.48; let t15: f64 = (20.0 + 1e-9); let t16: f64 = 1e-9; let t17: f64 = 1e-9; let t18: f64 = 1e-9; let t19: f64 = 1e-9; let t20: Arr<R<S11>> = Arr::<R<S11>>::of(vec![]); let t21: f64 = 1e-9; let t22: f64 = 0.0; let t23: f64 = 1e-9; let t24: f64 = 1e-9; let t25: f64 = (-1.0 + 1e-9); let t26: f64 = 1e-9; let t27: Ta<f64> = Ta::<f64>::new(6.0); let t28: f64 = (58.0 - 9.5); let t29: f64 = (-30.5); let t30: f64 = 1e-9; let t31: Ta<f64> = Ta::<f64>::new(7.0); let t32: Ta<f64> = Ta::<f64>::new(7.0); let t33: f64 = 0.0; let t34: f64 = 1e-9; let t35: f64 = 1e-9; let t36: f64 = 1e-9; let t37: f64 = (-1.5); let t38: f64 = 1e-9; let t39: Ta<f64> = Ta::<f64>::new(112.0); let t40: f64 = 1e-9; let t41: f64 = 1e-9; let t42: f64 = 1e-9; let t43: Ta<f64> = Ta::<f64>::new(8.0); let t44: f64 = 1e-9; let t45: Arr<R<S16>> = Arr::<R<S16>>::of(vec![]); let t46: f64 = 1e-9; R::new(S6 { sc_: Cell::new(t2), hr_: Cell::new(t3), t_: Cell::new(t4), dt_: Cell::new(t5), ch_: Cell::new(t6), hc_: Cell::new(t7), w_: JC::new(t8), w0_: JC::new(t9), h_: JC::new(t10), h0_: JC::new(t11), L_: JC::new(t12), wa_: Cell::new(t13), wv_: Cell::new(t14), dr_: Cell::new(t15), rp_: Cell::new(t16), fp_: Cell::new(t17), wp_: Cell::new(t18), gu_: Cell::new(t19), m_: JC::new(t20), bt_: Cell::new(t21), bs_: Cell::new(t22), bc_: Cell::new(t23), bk_: Cell::new(t24), see_: Cell::new(t25), sv_: Cell::new(t26), bar_: JC::new(t27), gt_: Cell::new(t28), gx_: Cell::new(t29), gr_: Cell::new(t30), dom_: JC::new(t31), dv_: JC::new(t32), ds_: Cell::new(t33), rod_: Cell::new(t34), shk_: Cell::new(t35), lamp_: Cell::new(t36), bow_: Cell::new(t37), wet_: Cell::new(t38), sn_: JC::new(t39), fa_: Cell::new(t40), fx_: Cell::new(t41), fy_: Cell::new(t42), cup_: JC::new(t43), ro_: Cell::new(t44), hs_: JC::new(t45), tl_: Cell::new(t46), sfr_: JC::new(<R<S12>>::u()), fr_: Cell::new(f64::NAN), fk_: Cell::new(f64::NAN) }) }; t0.mrun2_.set(t1.clone()); t1 };
        { let t50 = s_6300.w_.get(); let t51 = s_6300.sc_.get(); let t52 = { let t47 = s_6300.w0_.get(); let t48 = s_6300.sc_.get(); let t49 = 1; t47.setif(t48, t49); t49 }; t50.setif(t51, t52); };
        { let t56 = s_6300.h_.get(); let t57 = s_6300.hr_.get(); let t58 = { let t53 = s_6300.h0_.get(); let t54 = s_6300.hr_.get(); let t55 = 1; t53.setif(t54, t55); t55 }; t56.setif(t57, t58); };
        self.g_LK_5959.clone().for_each(|b0_: Sym, b1_: i64| { let mut k_6303: Sym = b0_;         s_6300.L_.r().ds(k_6303, (self.g_LV_5957.dg(k_6303).getf(s_6300.sc_.get()) + 1e-9));;
 });
        {  let t59 = (self.f_lampOn_913(&s_6300) + 1e-9); s_6300.lamp_.set(t59); };
        let _ = s_6300.sn_.r().fill(s_6300.L_.r().d[0].get(), f64::NAN, f64::NAN);
        i_6301 = 0;;
        'l1: while (i_6301 < (7 + 8)) {
            m_6302 = R::new(S11 { id_: Cell::new((i_6301 as f64)), big_: Cell::new(((if (i_6301 < 7) { 1 } else { 0 }) as f64)), r_: Cell::new((if (i_6301 < 7) { self.g_BIG_6008.at(i_6301)._0_.get() } else { 2.0 })), c1_: JC::new((if (i_6301 < 7) { self.g_BIG_6008.at(i_6301)._1_.get() } else { self.g_TINY_6009.get((i_6301 % 7)) })), c2_: JC::new((if (i_6301 < 7) { self.g_BIG_6008.at(i_6301)._2_.get() } else { self.g_TINY_6009.get((i_6301 % 7)) })), md_: Cell::new(0.0), u_: Cell::new(1e-9), q_: Cell::new(0.0), l_: Cell::new(1e-9), x_: Cell::new(1e-9), y_: Cell::new(1e-9), z_: Cell::new(0.0), ro_: Cell::new((((i_6301 as f64) * 1.7) + 1e-9)), k_: Cell::new(1e-9), hx_: Cell::new(1e-9), hy_: Cell::new(1e-9), cp_: Cell::new(-1.0), sl_: Cell::new(0.0), hop_: Cell::new(1e-9), wt_: Cell::new(1e-9) });;
            if (i_6301 < 7) {
                m_6302.u_.set(((19.945443021084003 * (0.045 + ((0.94 * (i_6301 as f64)) / 7.0))) + 1e-9));;
                self.f_at_901(&m_6302);
            } else {
                m_6302.md_.set(5.0);;
                m_6302.sl_.set(((i_6301 - 7) as f64));;
                self.f_pile_919(&m_6302, 0.0);
            }
            let _ = s_6300.m_.r().push(m_6302.clone());
            i_6301 = i_6301 + 1;
        }
        i_2_9033 = 0;;
        'l2: while (i_2_9033 < 60) {
            let _ = s_6300.hs_.get().push(R::new(S16 { md_: Cell::new(0.0), x_: Cell::new(1e-9), y_: Cell::new(1e-9), vx_: Cell::new(1e-9), vy_: Cell::new(1e-9), u_: Cell::new(1e-9), q_: Cell::new(0.0), r_: Cell::new(1.0), l_: Cell::new(1e-9), z_: Cell::new(0.0), t_: Cell::new((1.5 * self.f_hsh_622_0(((i_2_9033 as f64) * 3.3)))), n_: Cell::new((i_2_9033 as f64)) }));
            i_2_9033 = i_2_9033 + 1;
        }
        s_6300.bk_.set(10.0);;
        return s_6300.clone();
    }

    fn f_levels_914(&self, s_6305: &R<S6>, dt_6306: f64) {
        let mut L_6307: R<S10> = <R<S10>>::u();
        let mut i_6308: i64 = 0;
        let mut n_6309: Sym = Sym(0);
        let mut T_6310: f64 = f64::NAN;
        let mut a_6311: [f64; 3] = <[f64; 3]>::u();
        let mut v_6312: f64 = f64::NAN;
        L_6307 = s_6305.L_.get();
        i_6308 = 0;;
        'l1: while (i_6308 < self.g_LK_5959.len()) {
            'c1: {
                n_6309 = self.g_LK_5959.get(i_6308);;
                T_6310 = self.g_LV_5957.dg(n_6309).getf(s_6305.sc_.get());;
                if same(T_6310, L_6307.dg(n_6309)) {
                    break 'c1;
                }
                a_6311 = self.g_LT_5958.dg(n_6309);;
                if (s_6305.ch_.get() < (if (T_6310 < L_6307.dg(n_6309)) { m::min(a_6311[0], 0.6) } else { a_6311[0] })) {
                    break 'c1;
                }
                v_6312 = L_6307.dg(n_6309);;
                if (T_6310 > v_6312) {
                    L_6307.ds(n_6309, m::min(T_6310, (v_6312 + ((dt_6306 / a_6311[1]) * (0.25 + (1.1 * m::min(1.0, ((T_6310 - v_6312) + 0.2))))))));;
                } else {
                    L_6307.ds(n_6309, m::max(T_6310, (v_6312 - ((dt_6306 / a_6311[2]) * (0.25 + (1.1 * m::min(1.0, ((v_6312 - T_6310) + 0.2))))))));;
                }
            }
            i_6308 = i_6308 + 1;
        }
    }

    fn f_hues_915(&self, s_6314: &R<S6>) {
        let mut i_6315: i64 = 0;
        let mut a_6316: i64 = 0;
        let mut h_6317: i64 = 0;
        let mut j_6318: f64 = f64::NAN;
        let mut r_6319: f64 = f64::NAN;
        let mut g_6320: f64 = f64::NAN;
        let mut b_6321: f64 = f64::NAN;
        let mut w_6322: f64 = f64::NAN;
        let mut d_6323: Arr<[f64; 3]> = <Arr<[f64; 3]>>::u();
        i_6315 = 0;;
        'l1: while (i_6315 < 11) {
            r_6319 = { let a_ = { let a_ = 1e-7; b_6321 = a_; a_ }; g_6320 = a_; a_ };;
            a_6316 = 0;;
            'l2: while (a_6316 < 12) {
                'c2: {
                    w_6322 = s_6314.w_.r().get(a_6316);;
                    if (w_6322 < 0.003) {
                        break 'c2;
                    }
                    d_6323 = self.g_TB_5953.at(i_6315).get(a_6316);;
                    h_6317 = 0;;
                    'l3: while (h_6317 < 3) {
                        'c3: {
                            j_6318 = (w_6322 * s_6314.h_.r().get(h_6317));;
                            if (j_6318 < 0.001) {
                                break 'c3;
                            }
                            r_6319 = (r_6319 + (j_6318 * d_6323.at(h_6317)[0]));;
                            g_6320 = (g_6320 + (j_6318 * d_6323.at(h_6317)[1]));;
                            b_6321 = (b_6321 + (j_6318 * d_6323.at(h_6317)[2]));;
                        }
                        h_6317 = h_6317 + 1;
                    }
                }
                a_6316 = a_6316 + 1;
            }
            self.g_CUR_5955.at(i_6315).set(0, r_6319);;
            self.g_CUR_5955.at(i_6315).set(1, g_6320);;
            self.g_CUR_5955.at(i_6315).set(2, b_6321);;
            i_6315 = i_6315 + 1;
        }
    }

    fn f_clamp_2_1(&self, v_322: f64, a_323: f64, b_324: f64) -> f64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_wrap_936_0(&self, v_6437: f64, n_6438: i64) -> f64 {
        let mut v_6437 = v_6437;
        v_6437 = (v_6437 % (n_6438 as f64));;
        return (if (v_6437 < 0.0) { (v_6437 + (n_6438 as f64)) } else { v_6437 });
    }

    fn f_hopTo_920(&self, m_6345: &R<S11>, md_6346: i64) {
        m_6345.md_.set((md_6346 as f64));;
        m_6345.k_.set(1e-9);;
        m_6345.hx_.set(m_6345.x_.get());;
        m_6345.hy_.set(m_6345.y_.get());;
    }

    fn f_cupX_917_0(&self, s_6334: &R<S6>, i_6335: i64) -> f64 {
        return (104.0 + (19.0 * m::cos(((((i_6335 as f64) * 3.141592653589793) / 4.0) - s_6334.wa_.get()))));
    }

    fn f_cupY_918_0(&self, s_6336: &R<S6>, i_6337: i64) -> f64 {
        return (31.0 + (19.0 * m::sin(((((i_6337 as f64) * 3.141592653589793) / 4.0) - s_6336.wa_.get()))));
    }

    fn f_cupX_917_1(&self, s_6334: &R<S6>, i_6335: f64) -> f64 {
        return (104.0 + (19.0 * m::cos((((i_6335 * 3.141592653589793) / 4.0) - s_6334.wa_.get()))));
    }

    fn f_cupY_918_1(&self, s_6336: &R<S6>, i_6337: f64) -> f64 {
        return (31.0 + (19.0 * m::sin((((i_6337 * 3.141592653589793) / 4.0) - s_6336.wa_.get()))));
    }

    fn f_TRX_923(&self, i_6368: f64) -> f64 {
        return ((82.0 + ((i_6368 % 4.0) * 3.7)) + (if (i_6368 > 3.0) { 1.6 } else { 0.0 }));
    }

    fn f_TRY_924(&self, i_6369: f64) -> f64 {
        return (51.6 - ((if (i_6369 > 3.0) { 3 } else { 0 }) as f64));
    }

    fn f_scoop_925(&self, s_6370: &R<S6>) {
        let mut i_6371: i64 = 0;
        let mut j_6372: i64 = 0;
        let mut x_6373: f64 = f64::NAN;
        let mut m_6374: R<S11> = <R<S11>>::u();
        let mut n_6375: i64 = 0;
        let mut top_6376: R<S11> = <R<S11>>::u();
        let mut i_2_9087: i64 = 0;
        let mut i_3_9088: i64 = 0;
        n_6375 = 0;
        top_6376 = <R<S11>>::u();
        if tr(s_6370.bs_.get()) {
            return;
        }
        i_6371 = 0;;
        'l1: while (i_6371 < self.g_ORD_6029.len()) {
            if ((self.g_ORD_6029.at(i_6371).md_.get() == 0.0) && (self.g_ORD_6029.at(i_6371).u_.get() > (19.945443021084003 - 1.1))) {
                return;
            }
            i_6371 = i_6371 + 1;
        }
        i_2_9087 = 7;;
        'l2: while (i_2_9087 < s_6370.m_.r().len()) {
            if (s_6370.m_.r().at(i_2_9087).md_.get() == 6.0) {
                return;
            }
            i_2_9087 = i_2_9087 + 1;
        }
        j_6372 = 0;;
        'l3: while (j_6372 < 8) {
            x_6373 = self.f_cupX_917_0(&s_6370, j_6372);;
            if ((((self.f_cupY_918_0(&s_6370, j_6372) > ((31 + 14) as f64)) && (x_6373 > 95.0)) && (x_6373 < 100.0)) && (s_6370.cup_.r().get(j_6372) < 2.0)) {
                i_3_9088 = 7;;
                'l4: while (i_3_9088 < s_6370.m_.r().len()) {
                    m_6374 = s_6370.m_.r().get(i_3_9088);;
                    if ((m_6374.md_.get() == 7.0) && (!top_6376.clone().some() || (m_6374.sl_.get() > top_6376.sl_.get()))) {
                        top_6376 = m_6374.clone();;
                    }
                    i_3_9088 = i_3_9088 + 1;
                }
                if top_6376.clone().some() {
                    top_6376.cp_.set((j_6372 as f64));;
                    top_6376.sl_.set(s_6370.cup_.r().get(j_6372));;
                    { let t0 = s_6370.cup_.get(); let t1 = j_6372; let t2 = t0.get(t1); let n_ = t2 + 1.0; t0.set(t1, n_);  };
                    self.f_hopTo_920(&top_6376, 1);
                }
                return;
            }
            j_6372 = j_6372 + 1;
        }
    }

    fn f_pail_926(&self, s_6377: &R<S6>, dt_6378: f64) {
        let mut i_6379: i64 = 0;
        let mut n_6380: i64 = 0;
        let mut m_6381: R<S11> = <R<S11>>::u();
        let mut i_2_9091: i64 = 0;
        n_6380 = 0;
        i_6379 = 7;;
        'l1: while (i_6379 < s_6377.m_.r().len()) {
            if (s_6377.m_.r().at(i_6379).md_.get() == 5.0) {
                n_6380 = n_6380 + 1;
            }
            i_6379 = i_6379 + 1;
        }
        if !tr(s_6377.bs_.get()) {
            s_6377.bt_.set(m::max(0.0, (s_6377.bt_.get() - (dt_6378 * 0.9))));;
            if (n_6380 == 8) {
                {  let t0 = s_6377.bk_.get(); let t1 = (t0 + dt_6378); s_6377.bk_.set(t1);  };
                if (s_6377.bk_.get() > 13.0) {
                    s_6377.bs_.set(1.0);;
                    s_6377.bc_.set(1e-9);;
                }
            } else {
                s_6377.bk_.set(1e-9);;
            }
        } else {
            s_6377.bt_.set(m::min(1.0, (s_6377.bt_.get() + (dt_6378 * 1.1))));;
            if (s_6377.bt_.get() > 0.5) {
                {  let t2 = s_6377.bc_.get(); let t3 = (t2 + dt_6378); s_6377.bc_.set(t3);  };
                if (s_6377.bc_.get() > 0.17) {
                    i_2_9091 = 7;;
                    'l2: while (i_2_9091 < s_6377.m_.r().len()) {
                        m_6381 = s_6377.m_.r().get(i_2_9091);;
                        if ((m_6381.md_.get() == 5.0) && (m_6381.sl_.get() == ((n_6380 - 1) as f64))) {
                            self.f_hopTo_920(&m_6381, 6);
                            m_6381.sl_.set(((8 - n_6380) as f64));;
                            s_6377.bc_.set(1e-9);;
                            break 'l2;
                        }
                        i_2_9091 = i_2_9091 + 1;
                    }
                }
            }
            if (!(n_6380 != 0) && (s_6377.bt_.get() >= 1.0)) {
                s_6377.bs_.set(0.0);;
                s_6377.bk_.set(1e-9);;
            }
        }
    }

    fn f_giant_927(&self, s_6382: &R<S6>, dt_6383: f64) {
        let mut i_6384: i64 = 0;
        let mut v_6385: f64 = f64::NAN;
        let mut up_6386: i64 = 0;
        let mut v_3_9094: f64 = f64::NAN;
        let mut i_3_9096: i64 = 0;
        {  let t0 = s_6382.gt_.get(); let t1 = (t0 + dt_6383); s_6382.gt_.set(t1);  };
        if (s_6382.gt_.get() > 58.0) {
            s_6382.gt_.set(1e-9);;
            s_6382.gx_.set(-8.0);;
            s_6382.ds_.set(1.0);;
        }
        if ((s_6382.gx_.get() > -20.0) && (s_6382.gx_.get() < 140.0)) {
            v_6385 = (19.0 + (3.0 * m::sin((s_6382.gx_.get() * 0.09))));;
            {  let t2 = s_6382.gx_.get(); let t3 = (t2 + (v_6385 * dt_6383)); s_6382.gx_.set(t3);  };
            {  let t4 = s_6382.gr_.get(); let t5 = (t4 + ((v_6385 * dt_6383) / 6.5)); s_6382.gr_.set(t5);  };
            if (s_6382.gx_.get() > 139.0) {
                s_6382.gx_.set((-30.5));;
                s_6382.rod_.set(1e-9);;
            }
        }
        s_6382.shk_.set((if ((s_6382.gx_.get() > 40.0) && (s_6382.gx_.get() < 135.0)) { m::min(1.0, (s_6382.shk_.get() + dt_6383)) } else { m::max(0.0, (s_6382.shk_.get() - (dt_6383 * 1.4))) }));;
        if (s_6382.ds_.get() == 1.0) {
            i_6384 = 0;;
            'l1: while (i_6384 < 7) {
                if ((s_6382.dom_.r().get(i_6384) < 1.0) && (if (i_6384 != 0) { (s_6382.dom_.r().get((i_6384 - 1)) > 0.5) } else { ((s_6382.gx_.get() + 7.0) > 60.0) })) {
                    { let t6 = s_6382.dv_.get(); let t7 = i_6384; let t8 = t6.get(t7); let t9 = (t8 + (dt_6383 * (7.0 + (26.0 * s_6382.dom_.r().get(i_6384))))); t6.set(t7, t9);  };
                    s_6382.dom_.r().set(i_6384, m::min(1.0, (s_6382.dom_.r().get(i_6384) + (s_6382.dv_.r().get(i_6384) * dt_6383))));;
                }
                i_6384 = i_6384 + 1;
            }
        }
        if ((s_6382.ds_.get() == 1.0) && (s_6382.gx_.get() > 128.0)) {
            s_6382.ds_.set(2.0);;
            s_6382.rod_.set(1e-9);;
        }
        if (s_6382.ds_.get() == 2.0) {
            {  let t10 = s_6382.rod_.get(); let t11 = (t10 + dt_6383); s_6382.rod_.set(t11);  };
            up_6386 = 0;;
            i_3_9096 = 0;;
            'l2: while (i_3_9096 < 7) {
                v_3_9094 = self.f_clamp_2_0((((s_6382.rod_.get() - 0.1) - ((((7 - 1) - i_3_9096) as f64) * 0.16)) / 0.7), 0, 1);;
                { let t12 = s_6382.dom_.get(); let t13 = i_3_9096; let t14 = m::min(s_6382.dom_.r().get(i_3_9096), (1.0 - self.f_smooth01_150_0(v_3_9094, 0, 1))); t12.set(t13, t14); };
                s_6382.dv_.r().set(i_3_9096, 1e-9);;
                if (s_6382.dom_.r().get(i_3_9096) > 0.001) {
                    up_6386 = 1;;
                }
                i_3_9096 = i_3_9096 + 1;
            }
            if !(up_6386 != 0) {
                s_6382.ds_.set(0.0);;
            }
        }
    }

    fn f_move_921(&self, s_6347: &R<S6>, dt_6348: f64) {
        let l_g_QX_5970 = self.g_QX_5970.sl();
        let mut P_6349: R<S10> = <R<S10>>::u();
        let mut i_6350: i64 = 0;
        let mut j_6351: i64 = 0;
        let mut m_6352: R<S11> = <R<S11>>::u();
        let mut a_6353: f64 = f64::NAN;
        let mut n_6354: i64 = 0;
        let mut x_6356: f64 = f64::NAN;
        let mut y_6357: f64 = f64::NAN;
        let mut sp_6358: f64 = f64::NAN;
        let mut slide_6359: f64 = f64::NAN;
        let mut last_6360: f64 = f64::NAN;
        let mut ox_6361: f64 = f64::NAN;
        let mut gap_6362: f64 = f64::NAN;
        let mut full_6363: i64 = 0;
        let mut u_6364: f64 = f64::NAN;
        let mut load_6365: i64 = 0;
        let mut i_2_9056: i64 = 0;
        let mut i_3_9057: i64 = 0;
        let mut i_4_9058: i64 = 0;
        let mut i_5_9059: i64 = 0;
        let mut i_6_9060: i64 = 0;
        let mut m_3_9062: R<S11> = <R<S11>>::u();
        let mut m_4_9063: R<S11> = <R<S11>>::u();
        let mut u_3_9066: f64 = f64::NAN;
        let mut u_4_9067: i64 = 0;
        let mut u_5_9068: f64 = f64::NAN;
        let mut u_6_9069: f64 = f64::NAN;
        let mut u_7_9070: f64 = f64::NAN;
        let mut a_3_9072: i64 = 0;
        let mut j_2_9074: i64 = 0;
        let mut j_3_9075: i64 = 0;
        let mut j_5_9077: i64 = 0;
        let mut j_6_9078: i64 = 0;
        let mut x_3_9082: f64 = f64::NAN;
        let mut x_4_9083: f64 = f64::NAN;
        let mut y_3_9085: f64 = f64::NAN;
        let mut y_4_9086: f64 = f64::NAN;
        P_6349 = s_6347.L_.get();
        n_6354 = 0;
        sp_6358 = (((1.0 - (0.42 * P_6349.d[0].get())) - (0.1 * P_6349.d[3].get())) - (0.4 * P_6349.d[5].get()));
        slide_6359 = (P_6349.d[6].get() * (1.0 - (P_6349.d[0].get() * 0.8)));
        last_6360 = 1000000000.0;
        i_6350 = 0;;
        'l1: while (i_6350 < 8) {
            s_6347.cup_.r().seti(i_6350, 0);;
            i_6350 = i_6350 + 1;
        }
        i_2_9056 = 0;;
        'l2: while (i_2_9056 < 6) {
            s_6347.bar_.r().set(i_2_9056, m::max(0.0, (s_6347.bar_.r().get(i_2_9056) - (dt_6348 * 1.7))));;
            i_2_9056 = i_2_9056 + 1;
        }
        self.g_ORD_6029.set_len(0.0);
        i_3_9057 = 0;;
        'l3: while (i_3_9057 < s_6347.m_.r().len()) {
            m_6352 = s_6347.m_.r().get(i_3_9057);;
            if (m_6352.md_.get() == 0.0) {
                let _ = self.g_ORD_6029.push(m_6352.clone());
            } else {
                if ((m_6352.md_.get() == 1.0) || (m_6352.md_.get() == 2.0)) {
                    { let t0 = s_6347.cup_.get(); let t1 = m_6352.cp_.get(); let t2 = t0.getf(t1); let t3 = (t2 + ((if tr(m_6352.big_.get()) { 2 } else { 1 }) as f64)); t0.setf(t1, t3);  };
                }
            }
            i_3_9057 = i_3_9057 + 1;
        }
        let _ = self.g_ORD_6029.clone().sort(|b0_: R<S11>, b1_: R<S11>| -> f64 { let mut a_6366: R<S11> = b0_; let mut b_6367: R<S11> = b1_;         return (b_6367.u_.get() - a_6366.u_.get());
 });
        i_4_9058 = 0;;
        'l4: while (i_4_9058 < self.g_ORD_6029.len()) {
            m_3_9062 = self.g_ORD_6029.get(i_4_9058);;
            ox_6361 = m_3_9062.l_.get();;
            u_6364 = m_3_9062.u_.get();;
            a_6353 = ((sp_6358 * (if tr(m_3_9062.big_.get()) { 1.0 } else { 0.96 })) * (0.94 + (m_3_9062.r_.get() * 0.02)));;
            m_3_9062.u_.set(m::min(19.945443021084003, (m_3_9062.u_.get() + (dt_6348 * a_6353))));;
            self.f_at_901(&m_3_9062);
            gap_6362 = (((m_3_9062.r_.get() + (if (i_4_9058 != 0) { self.g_ORD_6029.at((i_4_9058 - 1)).r_.get() } else { 0.0 })) + 0.4) * (if (m_3_9062.z_.get() == 3.0) { 1.7 } else { 1.0 }));;
            if ((i_4_9058 != 0) && (m_3_9062.l_.get() > (last_6360 - gap_6362))) {
                m_3_9062.u_.set(m::max((u_6364 - (dt_6348 * 0.5)), (m_3_9062.u_.get() - (((m_3_9062.l_.get() - last_6360) + gap_6362) / 14.0))));;
                m_3_9062.u_.set(m::max(0.0, m_3_9062.u_.get()));;
                self.f_at_901(&m_3_9062);
            }
            last_6360 = m_3_9062.l_.get();;
            {  let t4 = m_3_9062.ro_.get(); let t5 = (t4 + ((((m_3_9062.l_.get() - ox_6361) / m_3_9062.r_.get()) * ((if (m_3_9062.z_.get() > 5.0) { 1 } else { (-1) }) as f64)) * (1.0 - (slide_6359 * 0.85)))); m_3_9062.ro_.set(t5);  };
            j_6351 = 0;;
            'l5: while (j_6351 < 6) {
                if ((u_6364 < self.g_BARS_5983.at(j_6351)[2]) && (m_3_9062.u_.get() >= self.g_BARS_5983.at(j_6351)[2])) {
                    s_6347.bar_.r().seti(j_6351, 1);;
                }
                j_6351 = j_6351 + 1;
            }
            if ((!tr(m_3_9062.big_.get()) && (u_6364 < 1.2383129893523177)) && (m_3_9062.u_.get() >= 1.2383129893523177)) {
                full_6363 = 0;;
                j_2_9074 = 7;;
                'l6: while (j_2_9074 < s_6347.m_.r().len()) {
                    if ((s_6347.m_.r().at(j_2_9074).md_.get() > 3.0) && (s_6347.m_.r().at(j_2_9074).md_.get() < 6.0)) {
                        full_6363 = full_6363 + 1;
                    }
                    j_2_9074 = j_2_9074 + 1;
                }
                m_3_9062.sl_.set((full_6363 as f64));;
                self.f_hopTo_920(&m_3_9062, 4);
            }
            if (m_3_9062.z_.get() == 7.0) {
                {  let t6 = m_3_9062.y_.get(); let t7 = (t6 + (((s_6347.see_.get() * (m_3_9062.x_.get() - self.g_SEE_5984[0])) / 8.0) * 1.6)); m_3_9062.y_.set(t7);  };
            }
            if ((m_3_9062.u_.get() >= (19.945443021084003 - 0.28)) && ((i_4_9058 == 0) || tr(self.g_ORD_6029.at(0).md_.get()))) {
                load_6365 = (-1);;
                j_3_9075 = 0;;
                'l7: while (j_3_9075 < 8) {
                    x_6356 = self.f_cupX_917_0(&s_6347, j_3_9075);;
                    y_6357 = self.f_cupY_918_0(&s_6347, j_3_9075);;
                    if ((((y_6357 > ((31 + 14) as f64)) && (x_6356 > 95.0)) && (x_6356 < 102.0)) && ((s_6347.cup_.r().get(j_3_9075) + ((if tr(m_3_9062.big_.get()) { 2 } else { 1 }) as f64)) <= 2.0)) {
                        load_6365 = j_3_9075;;
                    }
                    j_3_9075 = j_3_9075 + 1;
                }
                if (load_6365 >= 0) {
                    m_3_9062.cp_.set((load_6365 as f64));;
                    m_3_9062.sl_.set(s_6347.cup_.r().get(load_6365));;
                    { let t8 = s_6347.cup_.get(); let t9 = load_6365; let t10 = t8.get(t9); let t11 = (t10 + ((if tr(m_3_9062.big_.get()) { 2 } else { 1 }) as f64)); t8.set(t9, t11);  };
                    self.f_hopTo_920(&m_3_9062, 1);
                }
            }
            i_4_9058 = i_4_9058 + 1;
        }
        a_3_9072 = (-1);;
        i_5_9059 = 0;;
        'l8: while (i_5_9059 < self.g_ORD_6029.len()) {
            if (((self.g_ORD_6029.at(i_5_9059).md_.get() == 0.0) && (self.g_ORD_6029.at(i_5_9059).z_.get() == 7.0)) && (self.g_ORD_6029.at(i_5_9059).x_.get() > (self.g_SEE_5984[0] + 0.5))) {
                a_3_9072 = 1;;
            }
            i_5_9059 = i_5_9059 + 1;
        }
        {  let t12 = s_6347.sv_.get(); let t13 = (t12 + (((((a_3_9072 as f64) - s_6347.see_.get()) * 60.0) - (s_6347.sv_.get() * 9.0)) * dt_6348)); s_6347.sv_.set(t13);  };
        {  let t14 = self.f_clamp_2_1((s_6347.see_.get() + (s_6347.sv_.get() * dt_6348)), (-1.05), 1.05); s_6347.see_.set(t14); };
        i_6_9060 = 0;;
        'l9: while (i_6_9060 < s_6347.m_.r().len()) {
            m_4_9063 = s_6347.m_.r().get(i_6_9060);;
            if ((m_4_9063.md_.get() == 1.0) || (m_4_9063.md_.get() == 2.0)) {
                x_3_9082 = (self.f_cupX_917_1(&s_6347, m_4_9063.cp_.get()) + ((if tr(m_4_9063.big_.get()) { 0 } else { (if tr(m_4_9063.sl_.get()) { 2 } else { (-2) }) }) as f64));;
                y_3_9085 = ((self.f_cupY_918_1(&s_6347, m_4_9063.cp_.get()) + 3.4) - m_4_9063.r_.get());;
                if (m_4_9063.md_.get() == 1.0) {
                    {  let t15 = m_4_9063.k_.get(); let t16 = (t15 + (dt_6348 / 0.3)); m_4_9063.k_.set(t16);  };
                    u_3_9066 = m::min(1.0, m_4_9063.k_.get());;
                    m_4_9063.x_.set((m_4_9063.hx_.get() + ((x_3_9082 - m_4_9063.hx_.get()) * u_3_9066)));;
                    m_4_9063.y_.set(((m_4_9063.hy_.get() + ((y_3_9085 - m_4_9063.hy_.get()) * u_3_9066)) - ((5.0 * u_3_9066) * (1.0 - u_3_9066))));;
                    {  let t17 = m_4_9063.ro_.get(); let t18 = (t17 + (dt_6348 * 5.0)); m_4_9063.ro_.set(t18);  };
                    if (u_3_9066 >= 1.0) {
                        m_4_9063.md_.set(2.0);;
                    }
                } else {
                    m_4_9063.x_.set(x_3_9082);;
                    m_4_9063.y_.set(y_3_9085);;
                    if ((y_3_9085 < ((31 - 12) as f64)) && (self.f_cupX_917_1(&s_6347, m_4_9063.cp_.get()) < 101.0)) {
                        u_4_9067 = 1;;
                        j_5_9077 = 0;;
                        'l10: while (j_5_9077 < self.g_ORD_6029.len()) {
                            if ((self.g_ORD_6029.at(j_5_9077).md_.get() == 0.0) && (self.g_ORD_6029.at(j_5_9077).l_.get() < ((m_4_9063.r_.get() + self.g_ORD_6029.at(j_5_9077).r_.get()) + 1.5))) {
                                u_4_9067 = 0;;
                            }
                            j_5_9077 = j_5_9077 + 1;
                        }
                        j_6_9078 = 0;;
                        'l11: while (j_6_9078 < s_6347.m_.r().len()) {
                            if (s_6347.m_.r().at(j_6_9078).md_.get() == 3.0) {
                                u_4_9067 = 0;;
                            }
                            j_6_9078 = j_6_9078 + 1;
                        }
                        if (u_4_9067 != 0) {
                            self.f_hopTo_920(&m_4_9063, 3);
                        }
                    }
                }
            } else {
                if (m_4_9063.md_.get() == 3.0) {
                    {  let t19 = m_4_9063.k_.get(); let t20 = (t19 + (dt_6348 / 0.28)); m_4_9063.k_.set(t20);  };
                    u_5_9068 = m::min(1.0, m_4_9063.k_.get());;
                    m_4_9063.x_.set((m_4_9063.hx_.get() + ((l_g_QX_5970.get(1) - m_4_9063.hx_.get()) * u_5_9068)));;
                    m_4_9063.y_.set((m_4_9063.hy_.get() + (((15.0 - m_4_9063.r_.get()) - m_4_9063.hy_.get()) * u_5_9068)));;
                    {  let t21 = m_4_9063.ro_.get(); let t22 = (t21 - (dt_6348 * 5.0)); m_4_9063.ro_.set(t22);  };
                    if (u_5_9068 >= 1.0) {
                        m_4_9063.md_.set(0.0);;
                        m_4_9063.u_.set(1e-9);;
                        m_4_9063.q_.set(0.0);;
                        self.f_at_901(&m_4_9063);
                    }
                } else {
                    if (m_4_9063.md_.get() == 4.0) {
                        {  let t23 = m_4_9063.k_.get(); let t24 = (t23 + (dt_6348 / 0.34)); m_4_9063.k_.set(t24);  };
                        u_6_9069 = m::min(1.0, m_4_9063.k_.get());;
                        x_4_9083 = (80.0 + self.g_PLX_6023.getf(m_4_9063.sl_.get()));;
                        y_4_9086 = ((25.0 - 1.4) + (self.g_PLY_6024.getf(m_4_9063.sl_.get()) * 0.75));;
                        m_4_9063.x_.set((m_4_9063.hx_.get() + ((x_4_9083 - m_4_9063.hx_.get()) * u_6_9069)));;
                        m_4_9063.y_.set((m_4_9063.hy_.get() + (((y_4_9086 - m_4_9063.hy_.get()) * u_6_9069) * u_6_9069)));;
                        if (u_6_9069 >= 1.0) {
                            m_4_9063.md_.set(5.0);;
                        }
                    } else {
                        if (m_4_9063.md_.get() == 5.0) {
                            self.f_pile_919(&m_4_9063, s_6347.bt_.get());
                        } else {
                            if (m_4_9063.md_.get() == 7.0) {
                                {  let t25 = self.f_TRX_923(m_4_9063.sl_.get()); m_4_9063.x_.set(t25); };
                                {  let t26 = self.f_TRY_924(m_4_9063.sl_.get()); m_4_9063.y_.set(t26); };
                            } else {
                                if (m_4_9063.md_.get() == 6.0) {
                                    {  let t27 = m_4_9063.k_.get(); let t28 = (t27 + (dt_6348 / 0.75)); m_4_9063.k_.set(t28);  };
                                    u_7_9070 = m::min(1.0, m_4_9063.k_.get());;
                                    {  let t29 = (m_4_9063.hx_.get() + ((self.f_TRX_923(m_4_9063.sl_.get()) - m_4_9063.hx_.get()) * u_7_9070)); m_4_9063.x_.set(t29); };
                                    {  let t30 = (m_4_9063.hy_.get() + (((self.f_TRY_924(m_4_9063.sl_.get()) - m_4_9063.hy_.get()) * u_7_9070) * u_7_9070)); m_4_9063.y_.set(t30); };
                                    {  let t31 = m_4_9063.ro_.get(); let t32 = (t31 + (dt_6348 * 4.0)); m_4_9063.ro_.set(t32);  };
                                    if (u_7_9070 >= 1.0) {
                                        m_4_9063.md_.set(7.0);;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            i_6_9060 = i_6_9060 + 1;
        }
        self.f_scoop_925(&s_6347);
        self.f_pail_926(&s_6347, dt_6348);
        self.f_giant_927(&s_6347, dt_6348);
    }

    fn f_state_916(&self, k_6324: &R<S9>, c_6325: &R<S7>, o_6326: &R<S0>) -> R<S6> {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut s_6327: R<S6> = <R<S6>>::u();
        let mut dt_6328: f64 = f64::NAN;
        let mut sc_6329: i64 = 0;
        let mut hr_6330: i64 = 0;
        let mut i_6331: i64 = 0;
        let mut q_6332: f64 = f64::NAN;
        let mut P_6333: R<S10> = <R<S10>>::u();
        let mut q_2_9047: f64 = f64::NAN;
        let mut q_3_9048: f64 = f64::NAN;
        let mut i_2_9049: i64 = 0;
        let mut i_3_9050: f64 = f64::NAN;
        s_6327 = { let t0 = c_6325.st_.r().mrun2_.get(); if t0.some() { t0 } else { self.f_setup_911(&c_6325, &o_6326) } };
        dt_6328 = k_6324.dt_.get();
        sc_6329 = self.f_sceneOf_909(&o_6326);
        hr_6330 = self.f_hourOf_910(&o_6326);
        {  let t1 = s_6327.t_.get(); let t2 = (t1 + dt_6328); s_6327.t_.set(t2);  };
        s_6327.dt_.set(dt_6328);;
        if ((sc_6329 as f64) != s_6327.sc_.get()) {
            if (((((s_6327.wet_.get() > 5.0) && (s_6327.sc_.get() > 4.0)) && (s_6327.sc_.get() < 9.0)) && (sc_6329 < 2)) && (hr_6330 == 0)) {
                s_6327.bow_.set(1e-9);;
            } else {
                if (sc_6329 > 1) {
                    s_6327.bow_.set((if (s_6327.bow_.get() > 5.0) { 85.0 } else { (-1.5) }));;
                }
            }
            s_6327.sc_.set((sc_6329 as f64));;
            s_6327.ch_.set(1e-9);;
        }
        if ((hr_6330 as f64) != s_6327.hr_.get()) {
            s_6327.hr_.set((hr_6330 as f64));;
            s_6327.hc_.set(1e-9);;
            if ((hr_6330 != 0) && (s_6327.bow_.get() > 5.0)) {
                s_6327.bow_.set(85.0);;
            }
        }
        {  let t3 = s_6327.ch_.get(); let t4 = (t3 + dt_6328); s_6327.ch_.set(t4);  };
        {  let t5 = s_6327.hc_.get(); let t6 = (t5 + dt_6328); s_6327.hc_.set(t6);  };
        s_6327.wet_.set((if ((sc_6329 > 4) && (sc_6329 < 9)) { m::min(20.0, (s_6327.wet_.get() + dt_6328)) } else { m::max(0.0, (s_6327.wet_.get() - (dt_6328 * 0.6))) }));;
        if (s_6327.bow_.get() >= 0.0) {
            {  let t7 = s_6327.bow_.get(); let t8 = (t7 + dt_6328); s_6327.bow_.set(t8);  };
            if (s_6327.bow_.get() > 100.0) {
                s_6327.bow_.set((-1.5));;
            }
        }
        q_6332 = (1.0 - m::exp(((-dt_6328) * 0.5)));;
        i_6331 = 0;;
        'l1: while (i_6331 < 12) {
            { let t9 = s_6327.w0_.get(); let t10 = i_6331; let t11 = t9.get(t10); let t12 = (t11 + ((((if (i_6331 == sc_6329) { 1 } else { 0 }) as f64) - s_6327.w0_.r().get(i_6331)) * q_6332)); t9.set(t10, t12);  };
            { let t13 = s_6327.w_.get(); let t14 = i_6331; let t15 = t13.get(t14); let t16 = (t15 + ((s_6327.w0_.r().get(i_6331) - s_6327.w_.r().get(i_6331)) * q_6332)); t13.set(t14, t16);  };
            i_6331 = i_6331 + 1;
        }
        i_2_9049 = 0;;
        'l2: while (i_2_9049 < 3) {
            { let t17 = s_6327.h0_.get(); let t18 = i_2_9049; let t19 = t17.get(t18); let t20 = (t19 + ((((if (i_2_9049 == hr_6330) { 1 } else { 0 }) as f64) - s_6327.h0_.r().get(i_2_9049)) * q_6332)); t17.set(t18, t20);  };
            { let t21 = s_6327.h_.get(); let t22 = i_2_9049; let t23 = t21.get(t22); let t24 = (t23 + ((s_6327.h0_.r().get(i_2_9049) - s_6327.h_.r().get(i_2_9049)) * q_6332)); t21.set(t22, t24);  };
            l_g_HW_5956.set(i_2_9049, s_6327.h_.r().get(i_2_9049));;
            i_2_9049 = i_2_9049 + 1;
        }
        self.f_levels_914(&s_6327, dt_6328);
        P_6333 = s_6327.L_.get();;
        self.f_hues_915(&s_6327);
        q_2_9047 = self.f_lampOn_913(&s_6327);;
        if (m::min(s_6327.ch_.get(), s_6327.hc_.get()) > 2.0) {
            {  let t25 = s_6327.lamp_.get(); let t26 = (t25 + self.f_clamp_2_1((q_2_9047 - s_6327.lamp_.get()), ((-dt_6328) / 5.0), (dt_6328 / 6.0))); s_6327.lamp_.set(t26);  };
        }
        s_6327.gu_.set((0.55 + ((0.45 * m::sin((s_6327.t_.get() * 0.8))) * m::sin(((s_6327.t_.get() * 0.43) + 1.0)))));;
        {  let t27 = s_6327.dr_.get(); let t28 = (t27 + (dt_6328 * (0.8 + (5.0 * P_6333.d[1].get())))); s_6327.dr_.set(t28);  };
        {  let t29 = s_6327.rp_.get(); let t30 = (t29 + (dt_6328 * (46.0 + (30.0 * P_6333.d[2].get())))); s_6327.rp_.set(t30);  };
        {  let t31 = s_6327.fp_.get(); let t32 = (t31 + (dt_6328 * (6.0 + (5.0 * P_6333.d[1].get())))); s_6327.fp_.set(t32);  };
        {  let t33 = s_6327.wp_.get(); let t34 = (t33 + (dt_6328 * (1.0 + ((3.0 * P_6333.d[1].get()) * s_6327.gu_.get())))); s_6327.wp_.set(t34);  };
        q_3_9048 = (((((0.5 + ((0.4 * P_6333.d[1].get()) * (0.6 + (0.6 * s_6327.gu_.get())))) + (0.34 * P_6333.d[3].get())) - (0.27 * P_6333.d[0].get())) - (0.08 * P_6333.d[4].get())) - (0.25 * P_6333.d[5].get()));;
        {  let t35 = s_6327.wv_.get(); let t36 = (t35 + ((q_3_9048 - s_6327.wv_.get()) * (1.0 - m::exp(((-dt_6328) * 0.8))))); s_6327.wv_.set(t36);  };
        i_3_9050 = self.f_wrap_936_0((s_6327.t_.get() / 1.5), 1);;
        {  let t37 = s_6327.wa_.get(); let t38 = (t37 + ((s_6327.wv_.get() * dt_6328) * (1.0 + (P_6333.d[4].get() * ((if (i_3_9050 < 0.5) { (4.0 * m::sq(m::sin((i_3_9050 * 6.283185307179586)))) } else { 0.0 }) - 1.0))))); s_6327.wa_.set(t38);  };
        if (s_6327.wa_.get() > (6.283185307179586 * 40.0)) {
            {  let t39 = s_6327.wa_.get(); let t40 = (t39 - (6.283185307179586 * 40.0)); s_6327.wa_.set(t40);  };
        }
        self.f_move_921(&s_6327, dt_6328);
        return s_6327.clone();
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

    fn f_make_595(&self, c_3781: &R<S20>) -> R<S12> {
        let mut f_3782: R<S12> = <R<S12>>::u();
        f_3782 = R::new(S12 { m_: JC::new(<R<S21>>::u()), c_: JC::new(Ta::<f64>::new(33.0)), sl_: Cell::new(1e-9), levels_: Cell::new({ let t10 = c_3781.levels_.get(); if tr(t10) { t10 } else { 0.0 } }), on_: Cell::new(0.0), X_: Cell::new(1e-9), q_: JC::new(Arr::<f64>::of(vec![0.0, 0.0, 0.0])), tint_: Cell::new((if (c_3781.tint_.get().is_nan()) { 0.45 } else { c_3781.tint_.get() })), row_: Cell::new(0.0), t_: Cell::new((-(1e-9))), id_: Cell::new(self.f_idn_589({ let t0 = c_3781.id_.get(); if t0.some() { t0 } else { Sym(122) } })), fresh_: Cell::new(1.0), rain_: Cell::new((if (c_3781.rain_.get().is_nan()) { 1.0 } else { c_3781.rain_.get() })), ground_: Cell::new({ let t6 = { let t7 = c_3781.ground_.get(); if tr(t7) { t7 } else { c_3781.y1_.get() } }; if tr(t6) { t6 } else { 40.0 } }), x0_: Cell::new({ let t1 = c_3781.x0_.get(); if tr(t1) { t1 } else { 0.0 } }), x1_: Cell::new({ let t2 = c_3781.x1_.get(); if tr(t2) { t2 } else { 128.0 } }), y0_: Cell::new({ let t3 = c_3781.y0_.get(); if tr(t3) { t3 } else { 0.0 } }), y1_: Cell::new({ let t4 = c_3781.y1_.get(); if tr(t4) { t4 } else { 40.0 } }), flash_: Cell::new(1e-9), fx_: Cell::new(64.01), fy_: Cell::new(12.01), haze_: Cell::new((if (c_3781.haze_.get().is_nan()) { 0.2 } else { c_3781.haze_.get() })), bs_: Cell::new(0.0), ub_: Cell::new(9.01), bid_: Cell::new(-1.0), nb_: Cell::new(0.0), storm_: Cell::new(({ let t13 = c_3781.storm_.get(); if tr(t13) { t13 } else { 0.0 } } - 1.0)), pn_: Cell::new(0.0), free_: Cell::new({ let t12 = c_3781.free_.get(); if t12.some() { t12 } else { <[f64; 2]>::u() } }), px_: Cell::new(64.01), bx_: Cell::new(64.0), by_: Cell::new(30.0), pp_: JC::new(Ta::<i16>::new(400.0)), pa_: JC::new(Ta::<f32>::new(400.0)), bolt_: Cell::new(1e-9), w_: Cell::new(1e-9), born_: Cell::new(0.0), kind_: Cell::new(-1.0), only_: Cell::new({ let t11 = c_3781.designs_.get(); if t11.some() { t11 } else { Sym(0) } }), side_: Cell::new(1.0), clk_: Cell::new(1e-9), tb_: Cell::new(2.6), u_: Cell::new((1.0 - 1e-9)), sx_: Cell::new(f64::NAN), sa_: Cell::new(f64::NAN), sy_: Cell::new(f64::NAN), light_: Cell::new({ let t8 = c_3781.light_.get(); if tr(t8) { t8 } else { -1.0 } }), rest_: Cell::new(1e-9), base_: Cell::new({ let t5 = c_3781.base_.get(); if tr(t5) { t5 } else { 30.0 } }), from_: Cell::new({ let t9 = c_3781.from_.get(); if tr(t9) { t9 } else { -1.0 } }), last_: Cell::new(0.5), py_: Cell::new(12.01), gain_: Cell::new((if (c_3781.flash_.get().is_nan()) { 1.0 } else { c_3781.flash_.get() })), top_: Cell::new((if (c_3781.top_.get().is_nan()) { 1.0 } else { c_3781.top_.get() })), pt_: Cell::new(0.0) });
        f_3782.sy_.set(((f_3782.base_.get() - f_3782.top_.get()) / 29.0));;
        f_3782.sa_.set(m::min((f_3782.sy_.get() * 1.08), 1.0));;
        if !f_3782.free_.get().some() {
            f_3782.free_.set([f_3782.x0_.get(), f_3782.x1_.get()]);;
        }
        f_3782.sx_.set((if (c_3781.size_.get() == Sym(140)) { 1.0 } else { (if (c_3781.size_.get() == Sym(138)) { 0.66 } else { (if (c_3781.size_.get() == Sym(141)) { 0.42 } else { ((c_3781.size_.get().some() || tr(m::min(1.0, (f_3782.sy_.get() * 1.1)))) as i64 as f64) }) }) }));;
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
        let mut i_2_8076: i64 = 0;
        o_3799 = Arr::<f64>::of(vec![]);
        i_3796 = 0;;
        'l1: while (i_3796 < K_3787) {
            let _ = o_3799.push((i_3796 as f64));
            i_3796 = i_3796 + 1;
        }
        i_2_8076 = (K_3787 - 1);;
        'l2: while (i_2_8076 > 0) {
            j_3797 = i64f(m::floor((self.f_hs_588_0((id_3783 + ((b_3795 * 17) as f64)), i_2_8076) * ((i_2_8076 + 1) as f64))));;
            v_3798 = o_3799.get(i_2_8076);;
            o_3799.set(i_2_8076, o_3799.get(j_3797));;
            o_3799.set(j_3797, v_3798);;
            i_2_8076 = i_2_8076 - 1;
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
        let mut j_2_8060: i64 = 0;
        let mut f_2_8061: f64 = f64::NAN;
        let mut g_2_8062: f64 = f64::NAN;
        i_3745 = i64f(m::floor(x_3743));
        j_3746 = i64f(m::floor(y_3744));
        f_3747 = (x_3743 - (i_3745 as f64));
        g_3748 = (y_3744 - (j_3746 as f64));
        f_2_8061 = ((f_3747 * f_3747) * (3.0 - (2.0 * f_3747)));;
        g_2_8062 = ((g_3748 * g_3748) * (3.0 - (2.0 * g_3748)));;
        a_3749 = i32i(i32i((i32i(j_3746) & i32i(63))) << (6 & 31));;
        b_3750 = i32i(i32i((i32i((j_3746 + 1)) & i32i(63))) << (6 & 31));;
        j_2_8060 = (i32i((i_3745 + 1)) & i32i(63));;
        i_3745 = (i32i(i_3745) & i32i(63));;
        return ((((l_g_NZ_3707.get((a_3749 + i_3745)) * (1.0 - f_2_8061)) + (l_g_NZ_3707.get((a_3749 + j_2_8060)) * f_2_8061)) * (1.0 - g_2_8062)) + (((l_g_NZ_3707.get((b_3750 + i_3745)) * (1.0 - f_2_8061)) + (l_g_NZ_3707.get((b_3750 + j_2_8060)) * f_2_8061)) * g_2_8062));
    }

    fn f_cl_590_2(&self, v_3740: f64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < (a_3741 as f64)) { (a_3741 as f64) } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_cl_590_3(&self, v_3740: f64, a_3741: f64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { a_3741 } else { (if (v_3740 > b_3742) { b_3742 } else { v_3740 }) });
    }

    fn f_fit_598(&self, f_3800: &R<S12>) {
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
        let mut m_3828: R<S21> = <R<S21>>::u();
        let mut cw_3829: f64 = f64::NAN;
        let mut lo_3830: f64 = f64::NAN;
        let mut hi_3831: f64 = f64::NAN;
        let mut ma_3832: f64 = f64::NAN;
        let mut mb_3833: f64 = f64::NAN;
        let mut y_2_8079: i64 = 0;
        let mut y_3_8080: i64 = 0;
        let mut y_4_8081: i64 = 0;
        let mut y_5_8082: i64 = 0;
        let mut y_6_8083: i64 = 0;
        let mut x_3_8085: i64 = 0;
        let mut x_4_8086: i64 = 0;
        let mut x_5_8087: i64 = 0;
        let mut d_3_8089: f64 = f64::NAN;
        let mut c_3_8091: i64 = 0;
        let mut c_4_8092: i64 = 0;
        let mut c_5_8093: i64 = 0;
        let mut b_3_8095: f64 = f64::NAN;
        let mut a_3_8097: f64 = f64::NAN;
        let mut a_4_8098: f64 = f64::NAN;
        let mut i_3_8100: i64 = 0;
        let mut i_4_8101: i64 = 0;
        let mut i_5_8102: i64 = 0;
        let mut p_3_8104: i64 = 0;
        let mut p_4_8105: f64 = f64::NAN;
        let mut j_3_8107: i64 = 0;
        let mut j_4_8108: i64 = 0;
        let mut q_3_8110: i64 = 0;
        let mut q_4_8111: f64 = f64::NAN;
        let mut g_3_8113: i64 = 0;
        let mut g_4_8114: f64 = f64::NAN;
        let mut g_5_8115: f64 = f64::NAN;
        let mut g_6_8116: f64 = f64::NAN;
        let mut g_7_8117: f64 = f64::NAN;
        let mut g_8_8118: f64 = f64::NAN;
        let mut e_3_8120: f64 = f64::NAN;
        let mut e_4_8121: R<S22> = <R<S22>>::u();
        let mut hi_3_8124: f64 = f64::NAN;
        let mut lo_3_8126: f64 = f64::NAN;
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
                g_3_8113 = ((((y_3814 + 1) * s_3811) + x_3813) + 1);;
                if (a_3817 > 0.0) {
                    A_3825.set(g_3_8113, (a_3817 / d_3820));;
                    H_3826.set(g_3_8113, ((b_3818 / a_3817) / 15.0));;
                    U_3827.set(g_3_8113, ((c_3819 / a_3817) / 15.0));;
                }
                x_3813 = x_3813 + 1;
            }
            y_3814 = y_3814 + 1;
        }
        e_3_8120 = (1.0 + (0.35 * m::max(0.0, (1.0 - sx_3807))));;
        if (e_3_8120 > 1.01) {
            i_3_8100 = 0;;
            'l5: while (i_3_8100 < A_3825.len()) {
                { let t0 = i_3_8100; let t1 = self.f_cl_590_0((0.45 + ((H_3826.get(i_3_8100) - 0.45) * e_3_8120)), 0, 1); H_3826.set(t0, t1); };
                { let t2 = i_3_8100; let t3 = self.f_cl_590_0((0.4 + ((U_3827.get(i_3_8100) - 0.4) * e_3_8120)), 0, 1); U_3827.set(t2, t3); };
                i_3_8100 = i_3_8100 + 1;
            }
        }
        m_3828 = {  let t4 = R::new(S21 { w_: Cell::new((w_3809 as f64)), h_: Cell::new((h_3810 as f64)), sx_: Cell::new(sx_3807), sy_: Cell::new(sy_3808), A_: JC::new(A_3825.clone()), H_: JC::new(H_3826.clone()), U_: JC::new(U_3827.clone()), a_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), t_: JC::new(Ta::<f32>::new(((w_3809 * h_3810) as f64))), by_: JC::new(Ta::<i16>::new((w_3809 as f64))), ty_: JC::new(Ta::<i16>::new((w_3809 as f64))), gx_: JC::new(Ta::<f32>::new(((w_3809 + 100) as f64))), gy_: JC::new(Ta::<f32>::new((h_3810 as f64))), rn_: JC::new(k_3801.r_.get()), fl_: Cell::new(fl_3812), L_: JC::new(<Arr<f64>>::u()), en_: JC::new(<Arr<R<S22>>>::u()), F_: JC::new(<Ta<f32>>::u()), c_: Cell::new(f64::NAN), Y_: Cell::new(f64::NAN) }); f_3800.m_.set(t4.clone()); t4 };;
        x_3_8085 = 0;;
        'l6: while (x_3_8085 < w_3809) {
            { let t8 = m_3828.by_.get(); let t9 = x_3_8085; let t10 = { let t5 = m_3828.ty_.get(); let t6 = x_3_8085; let t7 = (-1); t5.seti(t6, t7); t7 }; t8.seti(t9, t10); };
            y_2_8079 = 0;;
            'l7: while (y_2_8079 < h_3810) {
                if (A_3825.get(((((y_2_8079 + 1) * s_3811) + x_3_8085) + 1)) > 0.6) {
                    if (m_3828.ty_.r().geti(x_3_8085) < 0) {
                        m_3828.ty_.r().seti(x_3_8085, y_2_8079);;
                    }
                    m_3828.by_.r().seti(x_3_8085, y_2_8079);;
                }
                y_2_8079 = y_2_8079 + 1;
            }
            x_3_8085 = x_3_8085 + 1;
        }
        ma_3832 = 0.0;
        mb_3833 = 0.0;
        m_3828.L_.set(Arr::<f64>::of(vec![0.0, 0.0]));;
        m_3828.en_.set(Arr::<R<S22>>::of(vec![]));;
        i_4_8101 = 0;;
        'l8: while (i_4_8101 < 2) {
            c_3_8091 = 0;; y_3_8080 = 1;;
            'l9: while (y_3_8080 <= h_3810) {
                if (A_3825.get(((y_3_8080 * s_3811) + (if (i_4_8101 != 0) { (w_3809 - 1) } else { 2 }))) > 0.5) {
                    c_3_8091 = c_3_8091 + 1;
                }
                y_3_8080 = y_3_8080 + 1;
            }
            q_3_8110 = i64f({ let t11 = m_3828.L_.get(); let t12 = i_4_8101; let t13 = ((if (tr(k_3801.c_.get()) && ((c_3_8091 as f64) > (3.0 * sy_3808))) { i64f(m::round(((44.0 * m::min(1.0, (sx_3807 * 1.1))) * self.f_cl_590_1((((c_3_8091 as f64) / 17.0) / sy_3808), 0.4, 1)))) } else { 0 }) as f64); t11.set(t12, t13); t13 });;
            e_4_8121 = R::new(S22 { p_: JC::new(Ta::<i32>::new(((q_3_8110 * h_3810) as f64))), k_: JC::new(Ta::<f32>::new(((q_3_8110 * h_3810) as f64))), v_: JC::new(Ta::<f32>::new(((q_3_8110 * h_3810) as f64))), m_: JC::new(Ta::<f32>::new((q_3_8110 as f64))) });;
            let _ = m_3828.en_.r().push(e_4_8121.clone());
            d_3_8089 = (((f_3800.storm_.get() * 5.0) + (f_3800.id_.get() % 97.0)) + ((i_4_8101 * 40) as f64));;
            x_4_8086 = 0;;
            'l10: while (x_4_8086 < q_3_8110) {
                u_3806 = (((x_4_8086 as f64) + 0.5) / (q_3_8110 as f64));;
                j_3_8107 = (w_3809 - 1).min((3 + i64f(m::round(((x_4_8086 as f64) * 1.35)))));;
                if (i_4_8101 != 0) {
                    j_3_8107 = ((w_3809 - 1) - j_3_8107);;
                }
                g_4_8114 = m::max(0.0, (1.0 - (1.12 * u_3806)));;
                a_3_8097 = self.f_cl_590_1((m::pow(g_4_8114, 0.95) * (1.0 + ((0.55 * u_3806) * ((self.f_nz_591(((((x_4_8086 as f64) * 0.17) / sx_3807) + d_3_8089), 3.0) * 2.0) + self.f_nz_591(((((x_4_8086 as f64) * 0.45) / sx_3807) + d_3_8089), 9.0))))), 0.05, 1);;
                a_4_8098 = (1.0 - ((1.0 - a_3_8097) * m::min(1.0, ((x_4_8086 as f64) / 3.0))));;
                b_3_8095 = (((25.5 - (4.0 * u_3806)) + (3.0 * self.f_nz_591(((((x_4_8086 as f64) * 0.09) / sx_3807) + d_3_8089), 20.0))) * sy_3808);;
                lo_3830 = { let a_ = -1.0; hi_3831 = a_; a_ };;
                y_4_8081 = (h_3810 - 1);;
                'l11: while (y_4_8081 >= 0) {
                    if (A_3825.get(((((y_4_8081 + 1) * s_3811) + j_3_8107) + 1)) > 0.5) {
                        if (hi_3831 < 0.0) {
                            hi_3831 = (y_4_8081 as f64);;
                        }
                        lo_3830 = (y_4_8081 as f64);;
                    } else {
                        if ((hi_3831 >= 0.0) && ((lo_3830 - (y_4_8081 as f64)) > (1.5 * sy_3808))) {
                            break 'l11;
                        }
                    }
                    y_4_8081 = y_4_8081 - 1;
                }
                if ((x_4_8086 != 0) && (hi_3831 >= 0.0)) {
                    lo_3830 = (ma_3832 + ((lo_3830 - ma_3832) * 0.25));;
                    hi_3831 = (mb_3833 + ((hi_3831 - mb_3833) * 0.25));;
                } else {
                    if (x_4_8086 != 0) {
                        lo_3830 = ma_3832;;
                        hi_3831 = mb_3833;;
                    }
                }
                ma_3832 = lo_3830;;
                mb_3833 = hi_3831;;
                e_4_8121.m_.r().set(x_4_8086, (0.85 * m::min(1.0, (((x_4_8086 + 1) as f64) / 4.0))));;
                y_5_8082 = 0;;
                'l12: while (y_5_8082 < h_3810) {
                    'c12: {
                        g_5_8115 = (b_3_8095 + ((((y_5_8082 as f64) + 0.5) - b_3_8095) / (if ((y_5_8082 as f64) < b_3_8095) { a_4_8098 } else { (0.2 + (0.8 * a_4_8098)) })));;
                        p_3_8104 = i64f(m::floor(g_5_8115));;
                        if (((p_3_8104 < 0) && (k_3801.c_.get() == 2.0)) && (p_3_8104 > (-5))) {
                            p_3_8104 = 0;;
                        }
                        c_4_8092 = ((y_5_8082 * q_3_8110) + x_4_8086);;
                        if ((p_3_8104 < 0) || (p_3_8104 >= h_3810)) {
                            e_4_8121.k_.r().seti(c_4_8092, 0);;
                            break 'c12;
                        }
                        e_4_8121.p_.r().seti(c_4_8092, ((p_3_8104 * w_3809) + j_3_8107));;
                        g_6_8116 = ((0.5 + (self.f_nz_591((((((x_4_8086 as f64) * 0.1) / sx_3807) + ((y_5_8082 as f64) * 0.05)) + d_3_8089), ((((y_5_8082 as f64) * 0.62) / sy_3808) + 5.0)) * 0.9)) + (self.f_nz_591(((((x_4_8086 as f64) * 0.31) / sx_3807) + d_3_8089), ((((y_5_8082 as f64) * 0.9) / sy_3808) + 31.0)) * 0.45));;
                        { let t14 = e_4_8121.k_.get(); let t15 = c_4_8092; let t16 = self.f_cl_590_0((((g_6_8116 + 0.62) - ((1.25 * u_3806) * m::sqrt(u_3806))) * 3.2), 0, 1); t14.set(t15, t16); };
                        if ((p_3_8104 as f64) < (lo_3830 - 1.0)) {
                            { let t17 = e_4_8121.k_.get(); let t18 = c_4_8092; let t19 = t17.get(t18); let t20 = (t19 * self.f_cl_590_0((1.0 - ((x_4_8086 as f64) / 12.0)), 0, 1)); t17.set(t18, t20);  };
                        }
                        g_7_8117 = self.f_cl_590_0((((p_3_8104 as f64) - lo_3830) / m::max(1.0, (hi_3831 - lo_3830))), 0, 1);;
                        { let t21 = e_4_8121.v_.get(); let t22 = c_4_8092; let t23 = (7.4 * self.f_cl_590_1((((0.86 - (0.72 * g_7_8117)) + (0.4 * self.f_nz_591(((((x_4_8086 as f64) * 0.13) / sx_3807) + d_3_8089), ((((y_5_8082 as f64) * 0.3) / sy_3808) + 50.0)))) + ((if ((((if (i_4_8101 != 0) { 1 } else { (-1) }) as f64) * f_3800.light_.get()) > 0.0) { 0.08 } else { (-0.14) }) * m::min(1.0, (u_3806 * 2.0)))), 0.03, 1)); t21.set(t22, t23); };
                    }
                    y_5_8082 = y_5_8082 + 1;
                }
                x_4_8086 = x_4_8086 + 1;
            }
            i_4_8101 = i_4_8101 + 1;
        }
        m_3828.F_.set(Ta::<f32>::new(((w_3809 * h_3810) as f64)));;
        i_5_8102 = 0;;
        'l13: while (i_5_8102 < 2) {
            if !tr(m_3828.L_.r().get(i_5_8102)) {
                y_6_8083 = 0;;
                'l14: while (y_6_8083 < h_3810) {
                    'c14: {
                        x_5_8087 = 0;;
                        'l15: while ((x_5_8087 < w_3809) && (A_3825.get((((y_6_8083 + 1) * s_3811) + (if (i_5_8102 != 0) { (w_3809 - x_5_8087) } else { (x_5_8087 + 1) }))) < 0.3)) {
                            m_3828.F_.r().seti(((y_6_8083 * w_3809) + (if (i_5_8102 != 0) { ((w_3809 - 1) - x_5_8087) } else { x_5_8087 })), 1);;
                            x_5_8087 = x_5_8087 + 1;
                        }
                        if (x_5_8087 >= w_3809) {
                            break 'c14;
                        }
                        j_4_8108 = 0;;
                        'l16: while ((j_4_8108 < 26) && ((x_5_8087 + j_4_8108) < w_3809)) {
                            c_5_8093 = (if (i_5_8102 != 0) { (((w_3809 - 1) - x_5_8087) - j_4_8108) } else { (x_5_8087 + j_4_8108) });;
                            g_8_8118 = ((0.45 + (self.f_nz_591(((((c_5_8093 as f64) * 0.09) / sx_3807) + ((i_5_8102 * 40) as f64)), ((((y_6_8083 as f64) * 0.34) / sy_3808) + 70.0)) * 1.1)) + (self.f_nz_591((((c_5_8093 as f64) * 0.3) / sx_3807), ((((y_6_8083 as f64) * 0.8) / sy_3808) + 90.0)) * 0.35));;
                            { let t24 = m_3828.F_.get(); let t25 = ((y_6_8083 * w_3809) + c_5_8093); let t26 = m::max(m_3828.F_.r().get(((y_6_8083 * w_3809) + c_5_8093)), (1.0 - self.f_cl_590_0((((j_4_8108 as f64) - (sx_3807 * ((6.5 * self.f_cl_590_2(g_8_8118, 0, 1.4)) + (m::min(11.0, (2.2 * m::abs(((((y_6_8083 as f64) / sy_3808) - 25.5) - (2.0 * self.f_nz_591((((c_5_8093 as f64) * 0.1) / sx_3807), 7.0)))))) * self.f_cl_590_0(((((y_6_8083 as f64) / sy_3808) - 20.0) / 3.0), 0, 1))))) / 3.0), 0, 1))); t24.set(t25, t26); };
                            j_4_8108 = j_4_8108 + 1;
                        }
                    }
                    y_6_8083 = y_6_8083 + 1;
                }
            }
            i_5_8102 = i_5_8102 + 1;
        }
        m_3828.c_.set(k_3801.c_.get());;
        p_4_8105 = ((if fl_3812 { (148.0 - (k_3801.f_.get() + 10.0)) } else { (k_3801.f_.get() + 10.0) }) * sx_3807);;
        q_4_8111 = (f_3800.free_.get()[1] - f_3800.free_.get()[0]);;
        f_3800.rest_.set(((((f_3800.free_.get()[0] + f_3800.free_.get()[1]) / 2.0) - p_4_8105) + (((v3_3805 - 0.5) * q_4_8111) * 0.4)));;
        lo_3_8126 = ((f_3800.x1_.get() - (w_3809 as f64)) + 4.0);;
        hi_3_8124 = (f_3800.x0_.get() - 4.0);;
        if !tr(k_3801.c_.get()) {
            lo_3_8126 = { let a_ = f_3800.rest_.get(); hi_3_8124 = a_; a_ };;
        }
        {  let t27 = (i64f(m::round(self.f_cl_590_3(f_3800.rest_.get(), lo_3_8126, hi_3_8124))) as f64); f_3800.rest_.set(t27); };
        m_3828.Y_.set((i64f(m::round(((f_3800.base_.get() - (30.0 * sy_3808)) + ((v2_3804 - 0.5) * 1.6)))) as f64));;
        f_3800.row_.set(0.0);;
        f_3800.fresh_.set(1.0);;
    }

    fn f_cl_590_4(&self, v_3740: i64, a_3741: i64, b_3742: f64) -> f64 {
        return (if (v_3740 < a_3741) { (a_3741 as f64) } else { (if ((v_3740 as f64) > b_3742) { b_3742 } else { (v_3740 as f64) }) });
    }

    fn f_step_599(&self, f_3834: &R<S12>, w_3835: f64, t_3836: f64) -> R<S12> {
        let mut dt_3837: f64 = f64::NAN;
        let mut u_3838: f64 = f64::NAN;
        let mut i_3839: f64 = f64::NAN;
        let mut p_3840: f64 = f64::NAN;
        let mut a_3841: f64 = f64::NAN;
        let mut m_3842: R<S21> = <R<S21>>::u();
        let mut k_3843: f64 = f64::NAN;
        let mut x_3844: f64 = f64::NAN;
        let mut n_3845: f64 = f64::NAN;
        let mut w_2_8127: f64 = f64::NAN;
        let mut p_2_8128: i64 = 0;
        let mut p_3_8129: f64 = f64::NAN;
        let mut p_4_8130: Arr<[f64; 2]> = <Arr<[f64; 2]>>::u();
        let mut a_2_8131: i64 = 0;
        let mut a_3_8132: f64 = f64::NAN;
        let mut u_2_8133: f64 = f64::NAN;
        let mut u_3_8134: f64 = f64::NAN;
        let mut u_4_8135: f64 = f64::NAN;
        let mut i_3_8137: i64 = 0;
        let mut k_3_8139: f64 = f64::NAN;
        let mut k_4_8140: f64 = f64::NAN;
        dt_3837 = (t_3836 - f_3834.t_.get());
        f_3834.t_.set(t_3836);;
        if !((dt_3837 > 0.0) && (dt_3837 < 0.3)) {
            dt_3837 = (if (dt_3837 > 0.0) { 0.05 } else { 0.0 });;
        }
        w_2_8127 = self.f_cl_590_0(w_3835, 0, 1);;
        if !tr(f_3834.on_.get()) {
            {  let t0 = {  let t1 = {  let t2 = 1e-9; f_3834.w_.set(t2); t2 }; f_3834.bolt_.set(t1); t1 }; f_3834.flash_.set(t0); };
            if (w_2_8127 < 0.004) {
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
            f_3834.u_.set((if tr(f_3834.born_.get()) { (1.0 - 1e-9) } else { ((1.0 - w_2_8127) + 1e-9) }));;
            self.f_fit_598(&f_3834);
        }
        m_3842 = f_3834.m_.get();;
        f_3834.born_.set(1.0);;
        p_3840 = (1.0 - w_2_8127);;
        a_3841 = (dt_3837 * m::min(m::min(0.17, (0.02 + (1.2 * m::abs((p_3840 - f_3834.u_.get()))))), ((0.03 + (0.7 * (if (f_3834.side_.get() > 0.0) { (1.03 - f_3834.u_.get()) } else { (f_3834.u_.get() + 0.02) }))) + (if (f_3834.side_.get() > 0.0) { 0.1 } else { 0.0 }))));;
        f_3834.u_.set((if (p_3840 > f_3834.u_.get()) { m::min(p_3840, (f_3834.u_.get() + a_3841)) } else { m::max(p_3840, (f_3834.u_.get() - a_3841)) }));;
        f_3834.w_.set(w_2_8127);;
        u_3838 = self.f_cl_590_0(((f_3834.u_.get() * 1.012) - 0.012), 0, 1);;
        if ((u_3838 >= 0.999) && (w_2_8127 < 0.004)) {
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
        if ((w_2_8127 > 0.8) && (u_3838 < 0.2)) {
            {  let t8 = f_3834.clk_.get(); let t9 = (t8 + dt_3837); f_3834.clk_.set(t9);  };
        }
        {  let t10 = f_3834.ub_.get(); let t11 = (t10 + dt_3837); f_3834.ub_.set(t11);  };
        if (((f_3834.clk_.get() >= f_3834.tb_.get()) && (w_2_8127 > 0.8)) && (u_3838 < 0.2)) {
            i_3839 = ((f_3834.nb_.get() + (i64f(m::floor((self.f_hs_588_1((f_3834.id_.get() + 5.0), f_3834.storm_.get()) * 14.0))) as f64)) % 14.0);;
            {  let t12 = f_3834.tb_.get(); let t13 = (t12 + self.g_GAP_3711.getf(i_3839)); f_3834.tb_.set(t13);  };
            f_3834.bs_.set(i_3839);;
            f_3834.ub_.set(0.0);;
            k_3843 = f_3834.last_.get();;
            a_2_8131 = 0;;
            'l1: while (a_2_8131 < 6) {
                x_3844 = (0.08 + (0.84 * self.f_hs_588_1(((f_3834.id_.get() + (f_3834.storm_.get() * 7.0)) + ((a_2_8131 * 3) as f64)), f_3834.nb_.get())));;
                if (m::abs((x_3844 - k_3843)) > 0.2) {
                    p_2_8128 = i64f(m::round(((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))) - f_3834.X_.get())));;
                    if (((p_2_8128 > 0) && ((p_2_8128 as f64) < m_3842.w_.get())) && (((m_3842.by_.r().geti(p_2_8128) - m_3842.ty_.r().geti(p_2_8128)) as f64) > (5.0 * m_3842.sy_.get()))) {
                        break 'l1;
                    }
                }
                a_2_8131 = a_2_8131 + 1;
            }
            f_3834.last_.set(x_3844);;
            f_3834.px_.set((f_3834.x0_.get() + (x_3844 * (f_3834.x1_.get() - f_3834.x0_.get()))));;
            p_3_8129 = self.f_cl_590_4(i64f(m::round((f_3834.px_.get() - f_3834.X_.get()))), 0, (m_3842.w_.get() - 1.0));;
            {  let t14 = (if (m_3842.by_.r().getif(p_3_8129) < 0) { (f_3834.base_.get() - (8.0 * m_3842.sy_.get())) } else { ((m_3842.Y_.get() + (m_3842.ty_.r().getif(p_3_8129) as f64)) + (((m_3842.by_.r().getif(p_3_8129) - m_3842.ty_.r().getif(p_3_8129)) as f64) * (0.25 + (0.35 * self.f_hs_588_1(f_3834.nb_.get(), f_3834.id_.get()))))) }); f_3834.py_.set(t14); };
            {  let t15 = f_3834.nb_.get(); let n_ = t15 + 1.0; f_3834.nb_.set(n_);  };
        }
        a_3_8132 = 0.0;;
        f_3834.bolt_.set(1e-9);;
        if (f_3834.ub_.get() < 2.4) {
            p_4_8130 = self.g_PUL_3713.getf(((((f_3834.nb_.get() * 2.0) + f_3834.id_.get()) + f_3834.storm_.get()) % 5.0));;
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                p_4_8130 = self.g_PUL_3713.get(((i32f(f_3834.nb_.get()) & i32i(1)) * 2));;
            }
            i_3_8137 = 0;;
            'l2: while (i_3_8137 < p_4_8130.len()) {
                'c2: {
                    u_2_8133 = (f_3834.ub_.get() - p_4_8130.at(i_3_8137)[0]);;
                    if (u_2_8133 < 0.0) {
                        break 'c2;
                    }
                    u_3_8134 = ((if (u_2_8133 < 0.07) { (u_2_8133 / 0.07) } else { m::exp(((-(u_2_8133 - 0.07)) * 4.2)) }) * p_4_8130.at(i_3_8137)[1]);;
                    if (u_3_8134 >= a_3_8132) {
                        a_3_8132 = u_3_8134;;
                        {  let t16 = ((if (((i_3_8137 != 0) && same(f_3834.bid_.get(), f_3834.nb_.get())) && tr(f_3834.pn_.get())) { f_3834.bx_.get() } else { f_3834.px_.get() }) + (((self.f_hs_588_0(f_3834.nb_.get(), i_3_8137) - 0.5) * 17.0) * m_3842.sx_.get())); f_3834.fx_.set(t16); };
                        {  let t17 = (f_3834.py_.get() + (((self.f_hs_588_0(f_3834.nb_.get(), (i_3_8137 + 5)) - 0.5) * 6.0) * m_3842.sy_.get())); f_3834.fy_.set(t17); };
                    }
                }
                i_3_8137 = i_3_8137 + 1;
            }
            if tr(self.g_BLT_3712.getf(f_3834.bs_.get())) {
                u_4_8135 = ((f_3834.ub_.get() - p_4_8130.at(1)[0]) - 0.03);;
                k_3_8139 = (0.11 + (0.09 * self.f_hs_588_0(f_3834.nb_.get(), 9)));;
                if (u_4_8135 >= 0.0) {
                    f_3834.bolt_.set((if (u_4_8135 < k_3_8139) { 1.0 } else { m::exp(((-(u_4_8135 - k_3_8139)) * 6.0)) }));;
                }
                if (f_3834.bolt_.get() < 0.03) {
                    f_3834.bolt_.set(1e-9);;
                }
            }
        }
        k_4_8140 = (self.f_cl_590_0(((w_2_8127 - 0.7) * 5.0), 0, 1) * f_3834.gain_.get());;
        f_3834.flash_.set((if (a_3_8132 < 0.02) { 1e-9 } else { (a_3_8132 * k_4_8140) }));;
        {  let t18 = f_3834.bolt_.get(); let t19 = (t18 * m::min(1.0, k_4_8140)); f_3834.bolt_.set(t19);  };
        return f_3834.clone();
    }

    fn f_lights_928(&self, s_6387: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let mut i_6388: i64 = 0;
        let mut j_6389: i64 = 0;
        let mut q_6390: i64 = 0;
        let mut a_6391: f64 = f64::NAN;
        let mut P_6392: R<S10> = <R<S10>>::u();
        let mut f_6393: f64 = f64::NAN;
        let mut j_2_9098: i64 = 0;
        P_6392 = s_6387.L_.get();
        f_6393 = (s_6387.fa_.get() * 0.5);
        j_6389 = 0;;
        'l1: while (j_6389 < 3) {
            l_g_AMB_6041.set(j_6389, ((self.g_CUR_5955.at(9).get(j_6389) / 255.0) * ((0.8 + (0.12 * l_g_HW_5956.get(0))) + (0.1 * l_g_HW_5956.get(2)))));;
            l_g_KEY_6042.set(j_6389, (((self.g_CUR_5955.at(10).get(j_6389) / 255.0) * (0.5 + (0.22 * l_g_HW_5956.get(1)))) + f_6393));;
            j_6389 = j_6389 + 1;
        }
        i_6388 = 0;;
        'l2: while (i_6388 < 17) {
            q_6390 = 0;;
            'l3: while (q_6390 < 12) {
                j_2_9098 = 0;;
                'l4: while (j_2_9098 < 3) {
                    a_6391 = self.g_MAT_5998.at(i_6388).get(j_2_9098);;
                    l_g_LUT_6040.set(((((i_6388 * 12) + q_6390) * 3) + j_2_9098), m::min(255.0, (a_6391 * ((l_g_AMB_6041.get(j_2_9098) * (0.6 + ((0.4 * (q_6390 as f64)) / ((12 - 1) as f64)))) + ((l_g_KEY_6042.get(j_2_9098) * (q_6390 as f64)) / ((12 - 1) as f64))))));;
                    j_2_9098 = j_2_9098 + 1;
                }
                q_6390 = q_6390 + 1;
            }
            i_6388 = i_6388 + 1;
        }
    }

    fn f_mx_886(&self, a_6171: &Arr<f64>, b_6172: &Arr<f64>, t_6173: f64) -> Arr<f64> {
        return Arr::<f64>::of(vec![(a_6171.get(0) + ((b_6172.get(0) - a_6171.get(0)) * t_6173)), (a_6171.get(1) + ((b_6172.get(1) - a_6171.get(1)) * t_6173)), (a_6171.get(2) + ((b_6172.get(2) - a_6171.get(2)) * t_6173))]);
    }

    fn f_white_973(&self, s_6718: &R<S6>) -> Arr<f64> {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let l_g_HW_5956 = self.g_HW_5956.sl();
        return self.f_mx_886(&Arr::<f64>::of(vec![m::min(255.0, ((250.0 * (l_g_AMB_6041.get(0) + (l_g_KEY_6042.get(0) * 0.45))) + 24.0)), m::min(255.0, ((252.0 * (l_g_AMB_6041.get(1) + (l_g_KEY_6042.get(1) * 0.45))) + 24.0)), m::min(255.0, ((255.0 * (l_g_AMB_6041.get(2) + (l_g_KEY_6042.get(2) * 0.45))) + 24.0))]), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (0.25 * l_g_HW_5956.get(0)));
    }

    fn f_h_976(&self, a_6731: [f64; 3], b_6732: [f64; 3], c_6733: [f64; 3]) -> Arr<f64> {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        return Arr::<f64>::of(vec![(((a_6731[0] * l_g_HW_5956.get(0)) + (b_6732[0] * l_g_HW_5956.get(1))) + (c_6733[0] * l_g_HW_5956.get(2))), (((a_6731[1] * l_g_HW_5956.get(0)) + (b_6732[1] * l_g_HW_5956.get(1))) + (c_6733[1] * l_g_HW_5956.get(2))), (((a_6731[2] * l_g_HW_5956.get(0)) + (b_6732[2] * l_g_HW_5956.get(1))) + (c_6733[2] * l_g_HW_5956.get(2)))]);
    }

    fn f_snowTones_975(&self, s_6725: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut P_6726: R<S10> = <R<S10>>::u();
        let mut u_6727: f64 = f64::NAN;
        let mut w_6729: Arr<f64> = <Arr<f64>>::u();
        P_6726 = s_6725.L_.get();
        u_6727 = (P_6726.d[6].get() * (1.0 - P_6726.d[0].get()));
        w_6729 = self.f_mx_886(&self.f_mx_886(&self.f_white_973(&s_6725), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), ((0.5 * l_g_HW_5956.get(0)) + (0.25 * l_g_HW_5956.get(2)))), &Arr::<f64>::of(vec![255.0, 232.0, 228.0]), (0.8 * l_g_HW_5956.get(1)));
        
        {  let t0 = self.f_h_976([182.0, 196.0, 210.0], [170.0, 162.0, 184.0], [128.0, 144.0, 186.0]); self.g_SNC_6102.set(2, t0); };
        {  let t1 = self.f_mx_886(&w_6729, &self.g_SNC_6102.get(2), u_6727); self.g_SNC_6102.set(0, t1); };
        {  let t2 = self.f_mx_886(&self.f_h_976([96.0, 146.0, 224.0], [138.0, 104.0, 186.0], [74.0, 98.0, 206.0]), &self.f_mx_886(&self.g_SNC_6102.get(2), &self.g_CUR_5955.get(4), 0.55), u_6727); self.g_SNC_6102.set(1, t2); };
        {  let t3 = self.f_h_976([44.0, 62.0, 118.0], [70.0, 40.0, 92.0], [20.0, 24.0, 74.0]); self.g_SNC_6102.set(3, t3); };
        {  let t4 = self.f_h_976([150.0, 212.0, 246.0], [186.0, 176.0, 226.0], [120.0, 170.0, 246.0]); self.g_ICC_6103.set(0, t4); };
        {  let t5 = self.f_h_976([246.0, 253.0, 255.0], [255.0, 236.0, 232.0], [222.0, 238.0, 255.0]); self.g_ICC_6103.set(1, t5); };
    }

    fn f_skyFill_931(&self) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut y_6408: i64 = 0;
        let mut x_6409: i64 = 0;
        let mut i_6410: i64 = 0;
        let mut f_6411: f64 = f64::NAN;
        let mut A_6412: Arr<f64> = <Arr<f64>>::u();
        let mut B_6413: Arr<f64> = <Arr<f64>>::u();
        let mut r_6414: f64 = f64::NAN;
        let mut g_6415: f64 = f64::NAN;
        let mut b_6416: f64 = f64::NAN;
        y_6408 = 0;;
        'l1: while (y_6408 < 42) {
            f_6411 = (((i64f(m::floor((m::min(1.0, ((y_6408 as f64) / 38.0)) * 12.0))) as f64) / 12.0) * 2.0);;
            if (f_6411 < 1.0) {
                A_6412 = self.g_CUR_5955.get(0);;
                B_6413 = self.g_CUR_5955.get(1);;
            } else {
                A_6412 = self.g_CUR_5955.get(1);;
                B_6413 = self.g_CUR_5955.get(2);;
                f_6411 = (f_6411 - 1.0);;
            }
            r_6414 = (A_6412.get(0) + ((B_6413.get(0) - A_6412.get(0)) * f_6411));;
            g_6415 = (A_6412.get(1) + ((B_6413.get(1) - A_6412.get(1)) * f_6411));;
            b_6416 = (A_6412.get(2) + ((B_6413.get(2) - A_6412.get(2)) * f_6411));;
            i_6410 = ((y_6408 * 128) * 3);;
            x_6409 = 0;;
            'l2: while (x_6409 < 128) {
                l_g_fb_5.set(i_6410, r_6414);;
                l_g_fb_5.set((i_6410 + 1), g_6415);;
                l_g_fb_5.set((i_6410 + 2), b_6416);;
                x_6409 = x_6409 + 1; i_6410 = (i_6410 + 3);;
            }
            y_6408 = y_6408 + 1;
        }
    }

    fn f_smooth01_150_1(&self, p_1389: f64, a_1390: f64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / ((b_1391 as f64) - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_bl_884_0(&self, i_6162: i64, r_6163: f64, g_6164: f64, b_6165: f64, a_6166: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6162; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6163 - (l_g_fb_5.geti(i_6162) as f64)) * a_6166)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6162 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6164 - (l_g_fb_5.geti((i_6162 + 1)) as f64)) * a_6166)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6162 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6165 - (l_g_fb_5.geti((i_6162 + 2)) as f64)) * a_6166)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_dot_885_0(&self, x_6167: i64, y_6168: i64, c_6169: [f64; 3], a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (x_6167 + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169[0], c_6169[1], c_6169[2], (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_glow_887_0(&self, cx_6174: i64, cy_6175: i64, r_6176: i64, c_6177: &Arr<f64>, a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: i64 = 0;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: i64 = 0;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + self.g_OX_5966.get());;
        x0_6182 = 0.max((cx_6174 - r_6176));
        x1_6183 = (128 - 1).min((cx_6174 + r_6176));
        y0_6184 = 0.max((cy_6175 - r_6176));
        y1_6185 = (64 - 1).min((cy_6175 + r_6176));
        y_6180 = y0_6184;;
        'l1: while (y_6180 <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while (x_6179 <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 - cx_6174) * (x_6179 - cx_6174)) + ((y_6180 - cy_6175) * (y_6180 - cy_6175))) as f64)) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177.get(0) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177.get(1) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177.get(2) * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_glow_887_1(&self, cx_6174: i64, cy_6175: i64, r_6176: i64, c_6177: [f64; 3], a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: i64 = 0;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: i64 = 0;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + self.g_OX_5966.get());;
        x0_6182 = 0.max((cx_6174 - r_6176));
        x1_6183 = (128 - 1).min((cx_6174 + r_6176));
        y0_6184 = 0.max((cy_6175 - r_6176));
        y1_6185 = (64 - 1).min((cy_6175 + r_6176));
        y_6180 = y0_6184;;
        'l1: while (y_6180 <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while (x_6179 <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 - cx_6174) * (x_6179 - cx_6174)) + ((y_6180 - cy_6175) * (y_6180 - cy_6175))) as f64)) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177[0] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177[1] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177[2] * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_smooth01_150_2(&self, p_1389: f64, a_1390: i64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - (a_1390 as f64)) / (b_1391 - (a_1390 as f64))), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_smooth01_150_3(&self, p_1389: f64, a_1390: f64, b_1391: f64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0(((p_1389 - a_1390) / (b_1391 - a_1390)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_span_616_0(&self, x0_4151: f64, x1_4152: f64, y_4153: i64, c_4154: &Arr<f64>, a_4155: f64) {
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

    fn f_px_617(&self, x_4161: i64, y_4162: i64, c_4163: &Arr<f64>, a_4164: f64) {
        let mut c_4163 = c_4163.clone();
        let mut a_4164 = a_4164;
        let mut x_2_8247: i64 = 0;
        if a_4164.is_nan() {
            a_4164 = 1.0;;
        }
        if !(a_4164 > 0.0) {
            return;
        }
        x_2_8247 = ((i32i((x_4161 + 512)) | i32i(0)) - 512);;
        if (((x_2_8247 as f64) < self.g_clip_6.x0_.get()) || ((x_2_8247 as f64) >= self.g_clip_6.x1_.get())) {
            return;
        }
        self.f_span_616_0((x_2_8247 as f64), ((x_2_8247 + 1) as f64), ((i32i((y_4162 + 512)) | i32i(0)) - 512), &c_4163, a_4164);
    }

    fn f_ell_638_0(&self, cx_4295: i64, cy_4296: f64, rx_4297: i64, ry_4298: i64, col_4299: &Arr<f64>, a_4300: f64) {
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
        let mut col_2_8277: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8278: f64 = f64::NAN;
        a_2_8278 = (if a_4300.is_nan() { 1.0 } else { a_4300 });;
        col_2_8277 = self.f_C_1(&col_4299);;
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
                    self.f_px_617(x_4302, y_4303, &col_2_8277, (if (d_4310 >= 1.0) { a_2_8278 } else { (d_4310 * a_2_8278) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_glow_887_2(&self, cx_6174: i64, cy_6175: f64, r_6176: i64, c_6177: [f64; 3], a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: i64 = 0;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + self.g_OX_5966.get());;
        x0_6182 = 0.max((cx_6174 - r_6176));
        x1_6183 = (128 - 1).min((cx_6174 + r_6176));
        y0_6184 = 0.max(i64f(m::ceil((cy_6175 - (r_6176 as f64)))));
        y1_6185 = m::min(((64 - 1) as f64), (cy_6175 + (r_6176 as f64)));
        y_6180 = y0_6184;;
        'l1: while ((y_6180 as f64) <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while (x_6179 <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 - cx_6174) * (x_6179 - cx_6174)) as f64) + (((y_6180 as f64) - cy_6175) * ((y_6180 as f64) - cy_6175)))) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177[0] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177[1] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177[2] * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_dot_885_1(&self, x_6167: i64, y_6168: f64, c_6169: [f64; 3], a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (x_6167 + self.g_OX_5966.get());;
        y_2_9021 = i64f(m::round(y_6168));;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169[0], c_6169[1], c_6169[2], (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_heavens_932(&self, s_6417: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut P_6418: R<S10> = <R<S10>>::u();
        let mut op_6419: f64 = f64::NAN;
        let mut i_6420: i64 = 0;
        let mut x_6421: i64 = 0;
        let mut y_6422: i64 = 0;
        let mut a_6423: f64 = f64::NAN;
        let mut q_6424: f64 = f64::NAN;
        let mut y_3_9116: f64 = f64::NAN;
        let mut y_4_9117: f64 = f64::NAN;
        let mut a_2_9118: f64 = f64::NAN;
        let mut a_4_9120: f64 = f64::NAN;
        P_6418 = s_6417.L_.get();
        op_6419 = self.f_clamp_2_0(((((1.0 - (P_6418.d[7].get() * 1.3)) - P_6418.d[8].get()) - P_6418.d[9].get()) - (P_6418.d[5].get() * 0.5)), 0, 1);
        if ((l_g_HW_5956.get(2) > 0.3) && (op_6419 > 0.05)) {
            i_6420 = 0;;
            'l1: while (i_6420 < 40) {
                'c1: {
                    x_6421 = i64f(m::floor((self.f_hsh_622_0((((i_6420 as f64) * 3.7) + 9.0)) * 127.0)));;
                    y_6422 = i64f(m::floor((self.f_hsh_622_0((((i_6420 as f64) * 6.1) + 4.0)) * 32.0)));;
                    if (((x_6421 - 88).abs() < 7) && ((y_6422 - 6).abs() < 7)) {
                        break 'c1;
                    }
                    self.f_dot_885_0(x_6421, y_6422, [214.0, 226.0, 255.0], (((op_6419 * self.f_smooth01_150_1(l_g_HW_5956.get(2), 0.3, 1)) * (0.35 + (0.5 * self.f_hsh_622_0(((i_6420 as f64) * 1.9))))) * (if ((x_6421 < 62) && (y_6422 < 18)) { 0.55 } else { 1.0 })));
                }
                i_6420 = i_6420 + 1;
            }
        }
        if (l_g_HW_5956.get(1) > 0.02) {
            a_6423 = (l_g_HW_5956.get(1) * (0.25 + (0.75 * P_6418.d[10].get())));;
            self.f_glow_887_0(13, 37, 34, &self.g_CUR_5955.get(2), (0.5 * a_6423));
            self.f_glow_887_1(13, 36, 17, [255.0, 226.0, 160.0], ((0.6 * a_6423) * P_6418.d[10].get()));
            y_3_9116 = ((34.0 - (60.0 * self.f_smooth01_150_0(l_g_HW_5956.get(0), 0, 1))) + (16.0 * self.f_smooth01_150_2(l_g_HW_5956.get(2), 0, 0.7)));;
            a_2_9118 = (P_6418.d[10].get() * m::min(1.0, (l_g_HW_5956.get(1) * 8.0)));;
            if (a_2_9118 > 0.3) {
                self.f_ell_638_0(13, y_3_9116, 5, 5, &Arr::of(vec![255.0, 246.0, 204.0]), self.f_smooth01_150_3(a_2_9118, 0.3, 0.7));
            }
        }
        if (l_g_HW_5956.get(2) > 0.02) {
            y_4_9117 = (6.0 + (46.0 * (1.0 - self.f_smooth01_150_2(l_g_HW_5956.get(2), 0, 0.95))));;
            q_6424 = self.f_clamp_2_0(((P_6418.d[10].get() * 1.2) - (P_6418.d[5].get() * 0.85)), 0, 1);;
            a_4_9120 = (q_6424 * self.f_smooth01_150_3(l_g_HW_5956.get(2), 0.1, 0.5));;
            if (a_4_9120 > 0.03) {
                self.f_glow_887_2(88, y_4_9117, 17, [170.0, 196.0, 255.0], (0.45 * a_4_9120));
                self.f_ell_638_0(88, y_4_9117, 4, 4, &Arr::of(vec![248.0, 246.0, 232.0]), a_4_9120);
                self.f_dot_885_1((88 + 1), (y_4_9117 - 1.0), [186.0, 194.0, 214.0], a_4_9120);
                self.f_dot_885_1((88 - 2), (y_4_9117 + 1.0), [218.0, 222.0, 228.0], a_4_9120);
                self.f_dot_885_1((88 - 1), (y_4_9117 + 2.0), [212.0, 216.0, 224.0], a_4_9120);
            }
        }
    }

    fn f_dot_885_2(&self, x_6167: f64, y_6168: f64, c_6169: [f64; 3], a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = i64f(m::round(y_6168));;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169[0], c_6169[1], c_6169[2], (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_star_990(&self, s_6856: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut u_6857: f64 = f64::NAN;
        let mut a_6858: f64 = f64::NAN;
        let mut i_6859: i64 = 0;
        u_6857 = self.f_wrap_936_0((s_6856.t_.get() + 8.0), 23);
        a_6858 = (l_g_HW_5956.get(2) * self.f_clamp_2_0(((((1.0 - s_6856.L_.r().d[7].get()) - s_6856.L_.r().d[8].get()) - s_6856.L_.r().d[9].get()) - s_6856.L_.r().d[11].get()), 0, 1));
        if ((u_6857 > 1.1) || (a_6858 < 0.3)) {
            return;
        }
        i_6859 = 0;;
        'l1: while (i_6859 < 7) {
            self.f_dot_885_2(((18.0 + (u_6857 * 34.0)) - ((i_6859 as f64) * 1.4)), ((4.0 + (u_6857 * 11.0)) - ((i_6859 as f64) * 0.45)), [230.0, 240.0, 255.0], ((a_6858 * (1.0 - ((i_6859 as f64) / 7.0))) * m::sin(((u_6857 / 1.1) * 3.141592653589793))));
            i_6859 = i_6859 + 1;
        }
    }

    fn f_bl_884_1(&self, i_6162: f64, r_6163: f64, g_6164: f64, b_6165: f64, a_6166: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6162; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6163 - (l_g_fb_5.getif(i_6162) as f64)) * a_6166)); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (i_6162 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6164 - (l_g_fb_5.getif((i_6162 + 1.0)) as f64)) * a_6166)); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (i_6162 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6165 - (l_g_fb_5.getif((i_6162 + 2.0)) as f64)) * a_6166)); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_showCloud_935(&self, A_6430: &Ta<f32>, X_6431: f64, Y_6432: i64, a_6433: f64) {
        let l_g_CS_6054 = self.g_CS_6054.sl();
        let mut i_6434: i64 = 0;
        let mut x_6435: f64 = f64::NAN;
        let mut c_6436: f64 = f64::NAN;
        let mut X_2_9122: i64 = 0;
        X_2_9122 = i64f(m::round(X_6431));;
        i_6434 = 0;;
        'l1: while (i_6434 < A_6430.len()) {
            'c1: {
                x_6435 = ((X_2_9122 as f64) + A_6430.get(i_6434));;
                if ((x_6435 < 0.0) || (x_6435 >= 128.0)) {
                    break 'c1;
                }
                c_6436 = (A_6430.get((i_6434 + 2)) * 3.0);;
                self.f_bl_884_1((((((Y_6432 as f64) + A_6430.get((i_6434 + 1))) * 128.0) + x_6435) * 3.0), l_g_CS_6054.getf(c_6436), l_g_CS_6054.getf((c_6436 + 1.0)), l_g_CS_6054.getf((c_6436 + 2.0)), a_6433);
            }
            i_6434 = (i_6434 + 3);;
        }
    }

    fn f_cumuli_937(&self, s_6439: &R<S6>) {
        let l_g_CS_6054 = self.g_CS_6054.sl();
        let mut i_6440: i64 = 0;
        let mut j_6441: i64 = 0;
        let mut a_6442: f64 = f64::NAN;
        a_6442 = self.f_smooth01_150_2(s_6439.L_.r().d[12].get(), 0, 0.8);
        i_6440 = 0;;
        'l1: while (i_6440 < 5) {
            j_6441 = 0;;
            'l2: while (j_6441 < 3) {
                l_g_CS_6054.set(((i_6440 * 3) + j_6441), (self.g_CUR_5955.at(4).get(j_6441) + ((self.g_CUR_5955.at(3).get(j_6441) - self.g_CUR_5955.at(4).get(j_6441)) * m::max(0.0, (((i_6440 as f64) - 1.6) / 2.4)))));;
                j_6441 = j_6441 + 1;
            }
            i_6440 = i_6440 + 1;
        }
        self.f_showCloud_935(&self.g_CU1_6052, (self.f_wrap_936_0(((s_6439.dr_.get() * 1.2) + 24.0), 180) - 36.0), 7, a_6442);
        self.f_showCloud_935(&self.g_CU2_6053, (self.f_wrap_936_0(((s_6439.dr_.get() * 1.2) + 104.0), 180) - 36.0), 4, a_6442);
        self.f_showCloud_935(&self.g_CU1_6052, (self.f_wrap_936_0(((s_6439.dr_.get() * 1.2) + 140.0), 180) - 36.0), 19, a_6442);
    }

    fn f_nz_878_0(&self, x_6140: f64, y_6141: f64) -> f64 {
        let l_g_NZ_5960 = self.g_NZ_5960.sl();
        return l_g_NZ_5960.get((((i32i((i32f((y_6141 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6140 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_wisps_939(&self, s_6459: &R<S6>) {
        let mut y_6460: i64 = 0;
        let mut x_6461: i64 = 0;
        let mut v_6462: f64 = f64::NAN;
        let mut a_6463: f64 = f64::NAN;
        let mut d_6464: f64 = f64::NAN;
        let mut c_6465: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6466: Arr<f64> = <Arr<f64>>::u();
        a_6463 = s_6459.L_.r().d[11].get();
        d_6464 = (s_6459.dr_.get() * 1.5);
        c_6465 = self.g_CUR_5955.get(3);
        c2_6466 = self.g_CUR_5955.get(4);
        y_6460 = 3;;
        'l1: while (y_6460 < 27) {
            x_6461 = 0;;
            'l2: while (x_6461 < 128) {
                v_6462 = ((self.f_nz_878_0(((((x_6461 as f64) * 0.6) - d_6464) + ((y_6460 as f64) * 2.6)), (((y_6460 as f64) * 2.3) + 34.0)) - 0.67) + ((a_6463 - 1.0) * 0.33));;
                if (v_6462 > 0.0) {
                    self.f_bl_884_0((((y_6460 * 128) + x_6461) * 3), (if (v_6462 > 0.05) { c_6465.get(0) } else { ((c_6465.get(0) + c2_6466.get(0)) / 2.0) }), (if (v_6462 > 0.05) { c_6465.get(1) } else { ((c_6465.get(1) + c2_6466.get(1)) / 2.0) }), (if (v_6462 > 0.05) { c_6465.get(2) } else { ((c_6465.get(2) + c2_6466.get(2)) / 2.0) }), m::min(0.75, (v_6462 * 11.0)));
                }
                x_6461 = x_6461 + 1;
            }
            y_6460 = y_6460 + 1;
        }
    }

    fn f_cdn_883_0(&self, x_6160: f64, y_6161: f64) -> i64 {
        return (((i32i((i32f((y_6161 + 6400.0)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6160 + 8192.0)) | i32i(0))) & i32i(255)));
    }

    fn f_overcast2_938(&self, s_6443: &R<S6>) {
        let l_g_CD_5962 = self.g_CD_5962.sl();
        let l_g_CL_5963 = self.g_CL_5963.sl();
        let mut P_6444: R<S10> = <R<S10>>::u();
        let mut w_6445: Ta<f64> = <Ta<f64>>::u();
        let mut y_6446: i64 = 0;
        let mut x_6447: i64 = 0;
        let mut i_6448: i64 = 0;
        let mut v_6449: i64 = 0;
        let mut f_6450: f64 = f64::NAN;
        let mut a_6451: f64 = f64::NAN;
        let mut d_6452: i64 = 0;
        let mut oc_6453: f64 = f64::NAN;
        let mut c0_6454: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6455: Arr<f64> = <Arr<f64>>::u();
        let mut q_6456: f64 = f64::NAN;
        let mut th_6457: f64 = f64::NAN;
        let mut dp_6458: f64 = f64::NAN;
        let mut a_2_9129: f64 = f64::NAN;
        P_6444 = s_6443.L_.get();
        w_6445 = s_6443.w_.get();
        d_6452 = i64f(m::floor(s_6443.dr_.get()));
        oc_6453 = m::min(1.0, P_6444.d[7].get());
        c0_6454 = self.g_CUR_5955.get(4);
        c1_6455 = self.g_CUR_5955.get(3);
        q_6456 = (((((20.0 * w_6445.get(5)) + (40.0 * w_6445.get(8))) + (9.0 * w_6445.get(9))) + (52.0 * w_6445.get(6))) + (31.0 * w_6445.get(7)));
        dp_6458 = ((((24.0 + (12.0 * w_6445.get(6))) + (6.0 * w_6445.get(5))) - (8.0 * w_6445.get(7))) - (3.0 * w_6445.get(3)));
        y_6446 = 0;;
        'l1: while (y_6446 < 38) {
            th_6457 = (((y_6446 as f64) * 0.9) + q_6456);;
            x_6447 = 0;;
            'l2: while (x_6447 < 128) {
                'c2: {
                    v_6449 = self.f_cdn_883_0((((x_6447 - d_6452) as f64) + (q_6456 * 5.0)), th_6457);;
                    a_6451 = ((((dp_6458 + ((l_g_CD_5962.get(v_6449) - 0.5) * 36.0)) - (y_6446 as f64)) / 9.0) + ((w_6445.get(3) + w_6445.get(8)) * 0.3));;
                    a_2_9129 = (if (a_6451 < 0.0) { 0.0 } else { (if (a_6451 > 1.0) { 1.0 } else { a_6451 }) });;
                    a_2_9129 = (a_2_9129 * (oc_6453 * 0.9));;
                    if (a_2_9129 < 0.02) {
                        break 'c2;
                    }
                    f_6450 = ((i64f(m::floor((l_g_CL_5963.get(v_6449) * 4.99))) as f64) / 4.0);;
                    i_6448 = (((y_6446 * 128) + x_6447) * 3);;
                    self.f_bl_884_0(i_6448, (c0_6454.get(0) + ((c1_6455.get(0) - c0_6454.get(0)) * f_6450)), (c0_6454.get(1) + ((c1_6455.get(1) - c0_6454.get(1)) * f_6450)), (c0_6454.get(2) + ((c1_6455.get(2) - c0_6454.get(2)) * f_6450)), a_2_9129);
                }
                x_6447 = x_6447 + 1;
            }
            y_6446 = y_6446 + 1;
        }
    }

    fn f_smooth01_150_4(&self, p_1389: i64, a_1390: i64, b_1391: i64) -> f64 {
        let mut t_1392: f64 = f64::NAN;
        t_1392 = self.f_clamp_2_0((((p_1389 - a_1390) as f64) / ((b_1391 - a_1390) as f64)), 0, 1);
        return ((t_1392 * t_1392) * (3.0 - (2.0 * t_1392)));
    }

    fn f_nz_878_1(&self, x_6140: f64, y_6141: i64) -> f64 {
        let l_g_NZ_5960 = self.g_NZ_5960.sl();
        return l_g_NZ_5960.get((((i32i((i32i((y_6141 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32f((x_6140 + 8192.0)) | i32i(0))) & i32i(255))));
    }

    fn f_cdn_883_1(&self, x_6160: i64, y_6161: i64) -> i64 {
        return (((i32i((i32i((y_6161 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6160 + 8192)) | i32i(0))) & i32i(255)));
    }

    fn f_stormMass_940(&self, s_6467: &R<S6>) {
        let l_g_CD_5962 = self.g_CD_5962.sl();
        let l_g_CL_5963 = self.g_CL_5963.sl();
        let mut x_6468: i64 = 0;
        let mut y_6469: i64 = 0;
        let mut v_6470: f64 = f64::NAN;
        let mut a_6471: f64 = f64::NAN;
        let mut f_6472: f64 = f64::NAN;
        let mut d_6473: f64 = f64::NAN;
        let mut m_6474: f64 = f64::NAN;
        let mut c0_6475: Arr<f64> = <Arr<f64>>::u();
        let mut c1_6476: Arr<f64> = <Arr<f64>>::u();
        let mut q_6477: i64 = 0;
        let mut a_2_9139: f64 = f64::NAN;
        d_6473 = (s_6467.dr_.get() * 0.7);
        m_6474 = s_6467.L_.r().d[8].get();
        c0_6475 = self.g_CUR_5955.get(4);
        c1_6476 = self.g_CUR_5955.get(3);
        x_6468 = 0;;
        'l1: while (x_6468 < 128) {
            f_6472 = (((26.0 + (11.5 * self.f_smooth01_150_4(x_6468, 40, 92))) + ((self.f_nz_878_1((((x_6468 * 4) as f64) - (d_6473 * 2.0)), 20) - 0.5) * 3.0)) - ((1.0 - m_6474) * 60.0));;
            y_6469 = 0;;
            'l2: while ((y_6469 as f64) < m::min(40.0, (f_6472 + 8.0))) {
                'c2: {
                    q_6477 = self.f_cdn_883_1((x_6468 - i64f(m::floor(d_6473))), (y_6469 + 22));;
                    v_6470 = self.f_clamp_2_0((((f_6472 - (y_6469 as f64)) + ((l_g_CD_5962.get(q_6477) - 0.5) * 4.0)) / 1.6), 0, 1);;
                    if (v_6470 < 0.02) {
                        break 'c2;
                    }
                    a_6471 = self.f_clamp_2_0((((l_g_CL_5963.get(q_6477) * 0.95) - 0.1) + (if (v_6470 < 0.9) { 0.2 } else { 0.0 })), 0, 1);;
                    a_2_9139 = ((i64f(m::floor((a_6471 * 4.99))) as f64) / 4.0);;
                    self.f_bl_884_0((((y_6469 * 128) + x_6468) * 3), (c0_6475.get(0) + ((c1_6476.get(0) - c0_6475.get(0)) * a_2_9139)), (c0_6475.get(1) + ((c1_6476.get(1) - c0_6475.get(1)) * a_2_9139)), (c0_6475.get(2) + ((c1_6476.get(2) - c0_6475.get(2)) * a_2_9139)), (v_6470 * 0.96));
                }
                y_6469 = y_6469 + 1;
            }
            x_6468 = x_6468 + 1;
        }
    }

    fn f_lum_601(&self, c_3879: &Arr<f64>) -> f64 {
        return ((((c_3879.get(0) * 0.3) + (c_3879.get(1) * 0.59)) + (c_3879.get(2) * 0.11)) + 1.0);
    }

    fn f_ramp_602(&self, f_3880: &R<S12>, hw_3881: &Ta<f64>, sky_3882: &Arr<Arr<f64>>, tones_3883: &Arr<Arr<f64>>) {
        let mut c_3884: Ta<f64> = <Ta<f64>>::u();
        let mut i_3885: i64 = 0;
        let mut n_3886: i64 = 0;
        let mut u_3887: f64 = f64::NAN;
        let mut k_3888: i64 = 0;
        let mut a_3889: Arr<f64> = <Arr<f64>>::u();
        let mut b_3890: Arr<f64> = <Arr<f64>>::u();
        let mut s_3891: f64 = f64::NAN;
        let mut g_3892: f64 = f64::NAN;
        let mut u_2_8157: f64 = f64::NAN;
        let mut u_4_8159: f64 = f64::NAN;
        let mut n_2_8161: i64 = 0;
        let mut n_3_8162: i64 = 0;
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
                n_2_8161 = 0;;
                'l3: while (n_2_8161 < 3) {
                    c_3884.set(((i_3885 * 3) + n_2_8161), (((vg(&self.g_RAMP_3710.at(0).at(i_3885), n_2_8161) * hw_3881.get(0)) + (vg(&self.g_RAMP_3710.at(1).at(i_3885), n_2_8161) * hw_3881.get(1))) + (vg(&self.g_RAMP_3710.at(2).at(i_3885), n_2_8161) * hw_3881.get(2))));;
                    n_2_8161 = n_2_8161 + 1;
                }
                if sky_3882.clone().some() {
                    a_3889 = sky_3882.get(0);;
                    b_3890 = sky_3882.get((sky_3882.len() - 1));;
                    f_3880.q_.r().set(0, c_3884.get((i_3885 * 3)));;
                    f_3880.q_.r().set(1, c_3884.get(((i_3885 * 3) + 1)));;
                    f_3880.q_.r().set(2, c_3884.get(((i_3885 * 3) + 2)));;
                    u_2_8157 = ((i_3885 as f64) / 7.0);;
                    g_3892 = (self.f_lum_601(&f_3880.q_.get()) / ((self.f_lum_601(&a_3889) * (1.0 - u_2_8157)) + (self.f_lum_601(&b_3890) * u_2_8157)));;
                    n_3_8162 = 0;;
                    'l4: while (n_3_8162 < 3) {
                        s_3891 = m::min(255.0, (((a_3889.get(n_3_8162) * (1.0 - u_2_8157)) + (b_3890.get(n_3_8162) * u_2_8157)) * g_3892));;
                        { let t0 = ((i_3885 * 3) + n_3_8162); let t1 = c_3884.get(t0); let t2 = (t1 + ((s_3891 - c_3884.get(((i_3885 * 3) + n_3_8162))) * f_3880.tint_.get())); c_3884.set(t0, t2);  };
                        n_3_8162 = n_3_8162 + 1;
                    }
                }
            }
            i_3885 = i_3885 + 1;
        }
        'l5: while (i_3885 < 11) {
            u_4_8159 = vg(&([0.5, 0.85, 1.0]), (i_3885 - 8));;
            c_3884.set((i_3885 * 3), (c_3884.get(21) + ((255.0 - c_3884.get(21)) * u_4_8159)));;
            c_3884.set(((i_3885 * 3) + 1), (c_3884.get(22) + ((251.0 - c_3884.get(22)) * u_4_8159)));;
            c_3884.set(((i_3885 * 3) + 2), (c_3884.get(23) + (((240.0 + (14.0 * hw_3881.get(2))) - c_3884.get(23)) * u_4_8159)));;
            i_3885 = i_3885 + 1;
        }
    }

    fn f_boil_600(&self, f_3846: &R<S12>, hw_3847: &Ta<f64>) {
        let mut m_3848: R<S21> = <R<S21>>::u();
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
        let mut q_2_8144: f64 = f64::NAN;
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
                    q_2_8144 = (((j_3863 as f64) * s_3851) + (i_3862 as f64));;
                    a_3866 = ((A_3852.getf(q_2_8144) * (1.0 - u_3864)) * (1.0 - v_3865));;
                    b_3867 = ((A_3852.getf((q_2_8144 + 1.0)) * u_3864) * (1.0 - v_3865));;
                    c_3868 = ((A_3852.getf((q_2_8144 + s_3851)) * (1.0 - u_3864)) * v_3865);;
                    d_3869 = ((A_3852.getf(((q_2_8144 + s_3851) + 1.0)) * u_3864) * v_3865);;
                    e_3870 = (((a_3866 + b_3867) + c_3868) + d_3869);;
                    if (e_3870 < 0.05) {
                        m_3848.a_.r().setif(p_3858, 0);;
                        break 'c2;
                    }
                    m_3848.a_.r().setf(p_3858, (if (e_3870 > 0.72) { 1.0 } else { ((e_3870 - 0.05) * 1.49) }));;
                    m_3848.t_.r().setf(p_3858, (((((((H_3853.getf(q_2_8144) * a_3866) + (H_3853.getf((q_2_8144 + 1.0)) * b_3867)) + (H_3853.getf((q_2_8144 + s_3851)) * c_3868)) + (H_3853.getf(((q_2_8144 + s_3851) + 1.0)) * d_3869)) * hd_3877) + (((((U_3854.getf(q_2_8144) * a_3866) + (U_3854.getf((q_2_8144 + 1.0)) * b_3867)) + (U_3854.getf((q_2_8144 + s_3851)) * c_3868)) + (U_3854.getf(((q_2_8144 + s_3851) + 1.0)) * d_3869)) * hu_3876)) / e_3870));;
                }
                x_3856 = x_3856 + 1;
            }
            y_3857 = (y_3857 + ((if tr(f_3846.fresh_.get()) { 1 } else { 3 }) as f64));;
        }
        f_3846.row_.set(((r_3855 + 1.0) % 3.0));;
        f_3846.fresh_.set(0.0);;
    }

    fn f_gnd_603(&self, f_3893: &R<S12>, x_3894: i64) -> f64 {
        return f_3893.ground_.get();
    }

    fn f_rain_604(&self, f_3895: &R<S12>, buf_3896: &Ta<u8>, bw_3897: f64, bh_3898: f64, X_3899: i64, mask_3900: &Arr<f64>) {
        let mut m_3901: R<S21> = <R<S21>>::u();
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

    fn f_put_606(&self, x_3949: i64, y_3950: f64, a_3951: f64, f_3918: &R<S12>) {
        if (f_3918.pn_.get() < 200.0) {
            f_3918.pp_.r().setif((f_3918.pn_.get() * 2.0), x_3949);;
            f_3918.pp_.r().setf(((f_3918.pn_.get() * 2.0) + 1.0), y_3950);;
            { let t0 = f_3918.pa_.get(); let t2 = {  let t1 = f_3918.pn_.get(); let n_ = t1 + 1.0; f_3918.pn_.set(n_); t1 }; let t3 = a_3951; t0.setf(t2, t3); };
        }
    }

    fn f_forge_605(&self, f_3918: &R<S12>, X_3919: i64, bw_3920: f64, bh_3921: f64, mask_3922: &Arr<f64>) {
        let mut m_3923: R<S21> = <R<S21>>::u();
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
        let mut lean_2_8180: f64 = f64::NAN;
        let mut run_2_8181: i64 = 0;
        let mut x_3_8183: i64 = 0;
        let mut k_3_8185: i64 = 0;
        let mut k_4_8186: f64 = f64::NAN;
        let mut k_5_8187: i64 = 0;
        let mut k_6_8188: i64 = 0;
        let mut k_7_8189: i64 = 0;
        let mut y0_3_8191: f64 = f64::NAN;
        let mut g_3_8193: f64 = f64::NAN;
        let mut n_3_8195: f64 = f64::NAN;
        let mut y_3_8198: f64 = f64::NAN;
        let mut y_4_8199: i64 = 0;
        let mut v_3_8201: f64 = f64::NAN;
        let mut v_4_8202: f64 = f64::NAN;
        let mut xx_2_8203: f64 = f64::NAN;
        let mut d_2_8204: i64 = 0;
        let mut i_3_8206: i64 = 0;
        let mut bn_3_8208: i64 = 0;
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
        x_3_8183 = best_3943;;
        k_3_8185 = (x_3_8183 - X_3919);;
        y0_3_8191 = (m_3923.Y_.get() + (m_3923.by_.r().geti(k_3_8185) as f64));;
        g_3_8193 = self.f_gnd_603(&f_3918, x_3_8183);;
        f_3918.bx_.set((x_3_8183 as f64));;
        f_3918.by_.set(y0_3_8191);;
        n_3_8195 = (g_3_8193 - y0_3_8191);;
        lean_2_8180 = ((self.f_R_607(sd_3924, &r_3935) - 0.5) * 0.7);;
        v_3_8201 = 0.0;;
        run_2_8181 = 0;;
        xx_3945 = (x_3_8183 as f64);;
        d_3932 = (if (self.f_R_607(sd_3924, &r_3935) < 0.5) { (-1) } else { 1 });;
        y_3_8198 = (y0_3_8191 - 3.0);;
        'l3: while (y_3_8198 < g_3_8193) {
            if ({ let o_ = run_2_8181; run_2_8181 = o_ - 1; o_ } <= 0) {
                d_3932 = (if (m::abs((xx_3945 - (x_3_8183 as f64))) > (3.0 + (n_3_8195 * 0.2))) { (if (xx_3945 > (x_3_8183 as f64)) { (-1) } else { 1 }) } else { (if (self.f_R_607(sd_3924, &r_3935) < 0.72) { (-d_3932) } else { d_3932 }) });;
                k_4_8186 = self.f_R_607(sd_3924, &r_3935);;
                v_3_8201 = (((d_3932 as f64) * (if (k_4_8186 < 0.3) { 0.2 } else { (if (k_4_8186 < 0.65) { 0.5 } else { (if (k_4_8186 < 0.9) { 0.95 } else { 1.7 }) }) })) + lean_2_8180);;
                run_2_8181 = (if ((v_3_8201 * v_3_8201) > 1.6) { 1 } else { (1 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 3.6)))) });;
            }
            i_3925 = i64f(m::round(xx_3945));;
            xx_3945 = self.f_cl_590_3((xx_3945 + v_3_8201), (f_3918.x0_.get() + 1.0), (f_3918.x1_.get() - 2.0));;
            k_5_8187 = i64f(m::round(xx_3945));;
            self.f_put_606(i_3925, y_3_8198, (if (y_3_8198 < y0_3_8191) { (0.35 + (0.2 * ((y_3_8198 - y0_3_8191) + 3.0))) } else { 1.0 }), &f_3918);
            if ((k_5_8187 - i_3925).abs() > 1) {
                bn_3936 = (i_3925 + (if (k_5_8187 > i_3925) { 1 } else { (-1) }));;
                'l4: while (bn_3936 != k_5_8187) {
                    self.f_put_606(bn_3936, y_3_8198, (if (y_3_8198 < y0_3_8191) { 0.4 } else { 1.0 }), &f_3918);
                    bn_3936 = (bn_3936 + (if (k_5_8187 > i_3925) { 1 } else { (-1) }));;
                }
            }
            let _ = S_3941.push([(i_3925 as f64), y_3_8198, v_3_8201]);
            y_3_8198 = y_3_8198 + 1.0;
        }
        bn_3_8208 = (if (n_3_8195 < 9.0) { 2 } else { (2 + i64f(m::floor((self.f_R_607(sd_3924, &r_3935) * 2.99)))) });;
        i_3_8206 = 0;;
        'l5: while (i_3_8206 < bn_3_8208) {
            'c5: {
                k_6_8188 = (3 + i64f(m::floor(((0.08 + ((0.62 * ((i_3_8206 as f64) + (self.f_R_607(sd_3924, &r_3935) * 0.8))) / (bn_3_8208 as f64))) * n_3_8195))));;
                if (k_6_8188 >= (S_3941.len() - 2)) {
                    break 'c5;
                }
                bx_3937 = S_3941.at(k_6_8188)[0];;
                by_3938 = S_3941.at(k_6_8188)[1];;
                d_2_8204 = (if ((i_3_8206 % 2) != 0) { (-1) } else { 1 });;
                if (self.f_hs_588_0(sd_3924, 3) < 0.5) {
                    d_2_8204 = (-d_2_8204);;
                }
                len_3939 = m::min(((g_3_8193 - 1.0) - by_3938), ((2 + i64f(m::floor(((0.2 + (0.32 * self.f_R_607(sd_3924, &r_3935))) * n_3_8195)))) as f64));;
                v_4_8202 = ((d_2_8204 as f64) * (0.8 + (self.f_R_607(sd_3924, &r_3935) * 0.7)));;
                xx_2_8203 = (bx_3937 + (d_2_8204 as f64));;
                y_4_8199 = 1;;
                'l6: while ((y_4_8199 as f64) <= len_3939) {
                    self.f_put_606(i64f(m::round(xx_2_8203)), (by_3938 + (y_4_8199 as f64)), (0.72 - ((0.5 * (y_4_8199 as f64)) / len_3939)), &f_3918);
                    k_7_8189 = i64f(m::round(xx_2_8203));;
                    xx_2_8203 = (xx_2_8203 + (v_4_8202 * (0.45 + (1.0 * self.f_R_607(sd_3924, &r_3935)))));;
                    if ((((i64f(m::round(xx_2_8203)) - k_7_8189)).abs() > 1) && ((y_4_8199 as f64) < len_3939)) {
                        self.f_put_606((k_7_8189 + d_2_8204), (by_3938 + (y_4_8199 as f64)), (0.66 - ((0.5 * (y_4_8199 as f64)) / len_3939)), &f_3918);
                    }
                    y_4_8199 = y_4_8199 + 1;
                }
            }
            i_3_8206 = i_3_8206 + 1;
        }
    }

    fn f_dot_609(&self, x_3972: i64, y_3973: i64, r_3974: f64, g_3975: f64, bl_3976: f64, a_3977: f64, f_3952: &R<S12>, bh_3955: f64, mask_3958: &Arr<f64>, bw_3954: f64, buf_3953: &Ta<u8>) {
        let mut j_6910: f64 = f64::NAN;
        if ((((((x_3972 as f64) < f_3952.x0_.get()) || ((x_3972 as f64) >= f_3952.x1_.get())) || ((y_3973 as f64) < f_3952.y0_.get())) || ((y_3973 as f64) >= bh_3955)) || (mask_3958.clone().some() && !tr(mask_3958.getf((((y_3973 as f64) * bw_3954) + (x_3972 as f64)))))) {
            return;
        }
        j_6910 = ((((y_3973 as f64) * bw_3954) + (x_3972 as f64)) * 3.0);;
        { let t0 = j_6910; let t1 = buf_3953.getif(t0); let t2 = ((t1 as f64) + ((r_3974 - (buf_3953.getif(j_6910) as f64)) * a_3977)); buf_3953.setf(t0, t2);  };
        { let t3 = (j_6910 + 1.0); let t4 = buf_3953.getif(t3); let t5 = ((t4 as f64) + ((g_3975 - (buf_3953.getif((j_6910 + 1.0)) as f64)) * a_3977)); buf_3953.setf(t3, t5);  };
        { let t6 = (j_6910 + 2.0); let t7 = buf_3953.getif(t6); let t8 = ((t7 as f64) + ((bl_3976 - (buf_3953.getif((j_6910 + 2.0)) as f64)) * a_3977)); buf_3953.setf(t6, t8);  };
    }

    fn f_bolt_608(&self, f_3952: &R<S12>, buf_3953: &Ta<u8>, bw_3954: f64, bh_3955: f64, X_3956: i64, hw_3957: &Ta<f64>, mask_3958: &Arr<f64>) {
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
        let mut q_2_8216: f64 = f64::NAN;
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
                    q_2_8216 = self.f_cl_590_0(((b_3965 * 1.5) - 0.3), 0, 1);;
                    self.f_dot_609(x_3960, y_3961, (hr_3967 + ((255.0 - hr_3967) * q_2_8216)), ((hg_3968 as f64) + (((254 - hg_3968) as f64) * q_2_8216)), (hb_3969 + ((246.0 - hb_3969) * q_2_8216)), (core_3966 * a_3962), &f_3952, bh_3955, &mask_3958, bw_3954, &buf_3953);
                }
                i_3959 = i_3959 + 1;
            }
            k_3964 = k_3964 + 1;
        }
    }

    fn f_draw_610(&self, f_3978: &R<S12>, buf_3979: &Ta<u8>, bw_3980: f64, bh_3981: f64, hw_3982: &Ta<f64>, sky_3983: &Arr<Arr<f64>>, tones_3984: &Arr<Arr<f64>>, mask_3985: &Arr<f64>) {
        let mut m_3986: R<S21> = <R<S21>>::u();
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
        let mut E_4009: R<S22> = <R<S22>>::u();
        let mut L_4010: f64 = f64::NAN;
        let mut M_4011: f64 = f64::NAN;
        let mut R_4012: f64 = f64::NAN;
        let mut lv_4013: f64 = f64::NAN;
        let mut hz_4014: Arr<f64> = <Arr<f64>>::u();
        let mut e_2_8218: f64 = f64::NAN;
        let mut R_2_8219: f64 = f64::NAN;
        let mut x_3_8222: f64 = f64::NAN;
        let mut x_4_8223: f64 = f64::NAN;
        let mut v_3_8225: f64 = f64::NAN;
        let mut v_4_8226: f64 = f64::NAN;
        let mut v_5_8227: f64 = f64::NAN;
        let mut v_6_8228: f64 = f64::NAN;
        let mut v_7_8229: f64 = f64::NAN;
        let mut v_8_8230: f64 = f64::NAN;
        let mut y_3_8232: f64 = f64::NAN;
        let mut y_4_8233: f64 = f64::NAN;
        let mut E_2_8235: R<S22> = <R<S22>>::u();
        let mut q_2_8236: f64 = f64::NAN;
        let mut p_3_8238: f64 = f64::NAN;
        let mut j_3_8241: f64 = f64::NAN;
        let mut i_3_8245: f64 = f64::NAN;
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
            R_2_8219 = ((10.0 * m_3986.sy_.get()) + 1.5);;
            y_3993 = 0;;
            'l2: while ((y_3993 as f64) < h_3989) {
                v_3_8225 = ((((y_3993 as f64) + Y_3991) - f_3978.fy_.get()) / R_2_8219);;
                if (v_3_8225 > 0.0) {
                    v_3_8225 = (v_3_8225 * 1.15);;
                }
                m_3986.gy_.r().set(y_3993, m::exp(((-v_3_8225) * v_3_8225)));;
                y_3993 = y_3993 + 1;
            }
        } else {
            F_4006 = 0.0;;
        }
        xa_4004 = m::max((-L_4010), (f_3978.x0_.get() - (X_3990 as f64)));;
        xb_4005 = m::min((w_3988 + M_4011), (f_3978.x1_.get() - (X_3990 as f64)));;
        y_3_8232 = m::max(0.0, (f_3978.y0_.get() - Y_3991));;
        'l3: while (((y_3_8232 < h_3989) && ((y_3_8232 + Y_3991) < f_3978.y1_.get())) && ((y_3_8232 + Y_3991) < bh_3981)) {
            H_4003 = (if hz_4014.clone().some() { (f_3978.haze_.get() * self.f_cl_590_0(((y_3_8232 - (20.0 * m_3986.sy_.get())) / (14.0 * m_3986.sy_.get())), 0, 1)) } else { 0.0 });;
            x_3_8222 = xa_4004;;
            'l4: while (x_3_8222 < xb_4005) {
                'c4: {
                    e_2_8218 = 0.0;;
                    if ((x_3_8222 < 0.0) || (x_3_8222 >= w_3988)) {
                        E_4009 = m_3986.en_.r().get((if (x_3_8222 < 0.0) { 0 } else { 1 }));;
                        q_4001 = (if (x_3_8222 < 0.0) { (((y_3_8232 * L_4010) - 1.0) - x_3_8222) } else { (((y_3_8232 * M_4011) + x_3_8222) - w_3988) });;
                        if (E_4009.k_.r().getf(q_4001) == 0.0) {
                            break 'c4;
                        }
                        p_3994 = (E_4009.p_.r().getif(q_4001) as f64);;
                        a_3995 = (m_3986.a_.r().getf(p_3994) * E_4009.k_.r().getf(q_4001));;
                        e_2_8218 = E_4009.m_.r().getf((if (x_3_8222 < 0.0) { (-1.0 - x_3_8222) } else { (x_3_8222 - w_3988) }));;
                    } else {
                        p_3994 = ((y_3_8232 * w_3988) + x_3_8222);;
                        a_3995 = m_3986.a_.r().getf(p_3994);;
                        if (Z_4008 > 0.0) {
                            a_3995 = (a_3995 * (1.0 - (Z_4008 * m_3986.F_.r().getf(p_3994))));;
                            if (x_3_8222 < 3.0) {
                                p_3994 = (p_3994 + (3.0 - x_3_8222));;
                            } else {
                                if (x_3_8222 > (w_3988 - 4.0)) {
                                    p_3994 = (p_3994 - ((x_3_8222 - w_3988) + 4.0));;
                                }
                            }
                        }
                    }
                    if (a_3995 == 0.0) {
                        break 'c4;
                    }
                    j_3999 = ((((y_3_8232 + Y_3991) * bw_3980) + x_3_8222) + (X_3990 as f64));;
                    if (mask_3985.clone().some() && !tr(mask_3985.getf(j_3999))) {
                        break 'c4;
                    }
                    v_4_8226 = (m_3986.t_.r().getf(p_3994) * 7.4);;
                    if (e_2_8218 != 0.0) {
                        v_4_8226 = (v_4_8226 + ((E_4009.v_.r().getf(q_4001) - v_4_8226) * e_2_8218));;
                    }
                    g_3997 = 0.0;;
                    if (F_4006 > 0.0) {
                        g_3997 = (m_3986.gx_.r().getf((x_3_8222 + 50.0)) * m_3986.gy_.r().getf(y_3_8232));;
                        v_4_8226 = (v_4_8226 + ((F_4006 * ((g_3997 * (2.1 + (0.5 * v_4_8226))) + 0.45)) * (if tr(lv_4013) { 0.55 } else { 1.0 })));;
                        g_3997 = (g_3997 * (F_4006 * 0.35));;
                    }
                    if tr(lv_4013) {
                        if (a_3995 < 0.5) {
                            break 'c4;
                        }
                        a_3995 = 1.0;;
                        v_5_8227 = ((((i64f(m::floor(((v_4_8226 / 8.0) * lv_4013))) as f64) + 0.5) / lv_4013) * 7.99);;
                        if ((v_5_8227 > 7.99) && (F_4006 == 0.0)) {
                            v_5_8227 = 7.99;;
                        }
                        k_4000 = (v_5_8227 - ((i32f(v_5_8227) | i32i(0)) as f64));;
                        i_3998 = (i32f(v_5_8227) | i32i(0));;
                    } else {
                        i_3998 = (i32f(v_4_8226) | i32i(0));;
                        v_4_8226 = (v_4_8226 - (i_3998 as f64));;
                        k_4000 = (if (i_3998 > 6) { v_4_8226 } else { (if (v_4_8226 > 0.68) { ((v_4_8226 - 0.68) * 3.1) } else { 0.0 }) });;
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
                    v_6_8228 = (c_3987.getf(q_4001) + ((c_3987.getf((q_4001 + 3.0)) - c_3987.getf(q_4001)) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_6_8228 = (v_6_8228 + ((hz_4014.get(0) - v_6_8228) * n_4002));;
                    }
                    { let t0 = j_3999; let t1 = buf_3979.getif(t0); let t2 = ((t1 as f64) + ((v_6_8228 - (buf_3979.getif(j_3999) as f64)) * a_3995)); buf_3979.setf(t0, t2);  };
                    v_7_8229 = (c_3987.getf((q_4001 + 1.0)) + ((c_3987.getf((q_4001 + 4.0)) - c_3987.getf((q_4001 + 1.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_7_8229 = (v_7_8229 + ((hz_4014.get(1) - v_7_8229) * n_4002));;
                    }
                    { let t3 = (j_3999 + 1.0); let t4 = buf_3979.getif(t3); let t5 = ((t4 as f64) + ((v_7_8229 - (buf_3979.getif((j_3999 + 1.0)) as f64)) * a_3995)); buf_3979.setf(t3, t5);  };
                    v_8_8230 = (c_3987.getf((q_4001 + 2.0)) + ((c_3987.getf((q_4001 + 5.0)) - c_3987.getf((q_4001 + 2.0))) * k_4000));;
                    if (n_4002 > 0.0) {
                        v_8_8230 = (v_8_8230 + ((hz_4014.get(2) - v_8_8230) * n_4002));;
                    }
                    { let t6 = (j_3999 + 2.0); let t7 = buf_3979.getif(t6); let t8 = ((t7 as f64) + ((v_8_8230 - (buf_3979.getif((j_3999 + 2.0)) as f64)) * a_3995)); buf_3979.setf(t6, t8);  };
                }
                x_3_8222 = x_3_8222 + 1.0;
            }
            y_3_8232 = y_3_8232 + 1.0;
        }
        if ((m_3986.c_.get() == 2.0) && (Y_3991 > f_3978.y0_.get())) {
            y_4_8233 = f_3978.y0_.get();;
            'l5: while (y_4_8233 < Y_3991) {
                x_4_8223 = f_3978.x0_.get();;
                'l6: while (x_4_8223 < f_3978.x1_.get()) {
                    'c6: {
                        p_3_8238 = (x_4_8223 - (X_3990 as f64));;
                        if ((p_3_8238 < (-L_4010)) || (p_3_8238 >= (w_3988 + M_4011))) {
                            break 'c6;
                        }
                        if ((p_3_8238 < 0.0) || (p_3_8238 >= w_3988)) {
                            E_2_8235 = m_3986.en_.r().get((if (p_3_8238 < 0.0) { 0 } else { 1 }));;
                            q_2_8236 = (if (p_3_8238 < 0.0) { (-1.0 - p_3_8238) } else { (p_3_8238 - w_3988) });;
                            if ((E_2_8235.k_.r().getf(q_2_8236) * m_3986.a_.r().get(E_2_8235.p_.r().getif(q_2_8236))) < 0.6) {
                                break 'c6;
                            }
                        } else {
                            if (m_3986.a_.r().getf(p_3_8238) < 0.6) {
                                break 'c6;
                            }
                        }
                        j_3_8241 = (((y_4_8233 * bw_3980) + x_4_8223) * 3.0);;
                        if (mask_3985.clone().some() && !tr(mask_3985.getf((j_3_8241 / 3.0)))) {
                            break 'c6;
                        }
                        i_3_8245 = (((Y_3991 * bw_3980) + x_4_8223) * 3.0);;
                        buf_3979.setif(j_3_8241, buf_3979.getif(i_3_8245));;
                        buf_3979.setif((j_3_8241 + 1.0), buf_3979.getif((i_3_8245 + 1.0)));;
                        buf_3979.setif((j_3_8241 + 2.0), buf_3979.getif((i_3_8245 + 2.0)));;
                    }
                    x_4_8223 = x_4_8223 + 1.0;
                }
                y_4_8233 = y_4_8233 + 1.0;
            }
        }
        if ((tr(self.g_BLT_3712.getf(f_3978.bs_.get())) && (f_3978.ub_.get() < 0.3)) && !same(f_3978.bid_.get(), f_3978.nb_.get())) {
            self.f_forge_605(&f_3978, X_3990, bw_3980, bh_3981, &mask_3985);
        }
        if (f_3978.bolt_.get() > 0.03) {
            self.f_bolt_608(&f_3978, &buf_3979, bw_3980, bh_3981, X_3990, &hw_3982, &mask_3985);
        }
    }

    fn f_rainbow_941(&self, s_6478: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut a_6479: f64 = f64::NAN;
        let mut x_6480: i64 = 0;
        let mut y_6481: i64 = 0;
        let mut d_6482: f64 = f64::NAN;
        a_6479 = (((self.f_smooth01_150_0(s_6478.bow_.get(), 7, 14) * (1.0 - self.f_smooth01_150_0(s_6478.bow_.get(), 84, 95))) * 0.62) * l_g_HW_5956.get(0));
        if (a_6479 < 0.01) {
            return;
        }
        y_6481 = 2;;
        'l1: while (y_6481 < 42) {
            x_6480 = 40;;
            'l2: while (x_6480 < 128) {
                'c2: {
                    d_6482 = (56.0 - m::sqrt(((((x_6480 - 106) * (x_6480 - 106)) + ((y_6481 - 64) * (y_6481 - 64))) as f64)));;
                    if ((d_6482 < 0.0) || (d_6482 >= 6.0)) {
                        break 'c2;
                    }
                    self.f_bl_884_0((((y_6481 * 128) + x_6480) * 3), self.g_RBC_6061.at((i32f(d_6482) | i32i(0)))[0], self.g_RBC_6061.at((i32f(d_6482) | i32i(0)))[1], self.g_RBC_6061.at((i32f(d_6482) | i32i(0)))[2], a_6479);
                }
                x_6480 = x_6480 + 1;
            }
            y_6481 = y_6481 + 1;
        }
    }

    fn f_clamp_2_2(&self, v_322: i64, a_323: i64, b_324: i64) -> i64 {
        return (if (v_322 < a_323) { a_323 } else { (if (v_322 > b_324) { b_324 } else { v_322 }) });
    }

    fn f_bl_884_2(&self, i_6162: f64, r_6163: f64, g_6164: f64, b_6165: f64, a_6166: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6162; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) + ((r_6163 - (l_g_fb_5.getif(i_6162) as f64)) * (a_6166 as f64))); l_g_fb_5.setf(t0, t2);  };
        { let t3 = (i_6162 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) + ((g_6164 - (l_g_fb_5.getif((i_6162 + 1.0)) as f64)) * (a_6166 as f64))); l_g_fb_5.setf(t3, t5);  };
        { let t6 = (i_6162 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) + ((b_6165 - (l_g_fb_5.getif((i_6162 + 2.0)) as f64)) * (a_6166 as f64))); l_g_fb_5.setf(t6, t8);  };
    }

    fn f_nz_878_2(&self, x_6140: i64, y_6141: i64) -> f64 {
        let l_g_NZ_5960 = self.g_NZ_5960.sl();
        return l_g_NZ_5960.get((((i32i((i32i((y_6141 + 6400)) | i32i(0))) & i32i(63)) * 256) + (i32i((i32i((x_6140 + 8192)) | i32i(0))) & i32i(255))));
    }

    fn f_land_943(&self, s_6486: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6487: i64 = 0;
        let mut y_6488: f64 = f64::NAN;
        let mut i_6489: f64 = f64::NAN;
        let mut P_6490: R<S10> = <R<S10>>::u();
        let mut sway_6491: f64 = f64::NAN;
        let mut t_6492: i64 = 0;
        let mut h_6493: f64 = f64::NAN;
        let mut a_6494: Arr<f64> = <Arr<f64>>::u();
        let mut b_6495: Arr<f64> = <Arr<f64>>::u();
        let mut c_6496: Arr<f64> = <Arr<f64>>::u();
        let mut sn_6497: f64 = f64::NAN;
        let mut b2_6498: Arr<f64> = <Arr<f64>>::u();
        let mut b3_6499: Arr<f64> = <Arr<f64>>::u();
        let mut w_6500: Arr<f64> = <Arr<f64>>::u();
        let mut c2_6501: Arr<f64> = <Arr<f64>>::u();
        let mut c3_6502: Arr<f64> = <Arr<f64>>::u();
        let mut q_6503: f64 = f64::NAN;
        let mut lx_6504: i64 = 0;
        let mut y_2_9145: i64 = 0;
        let mut y_3_9146: i64 = 0;
        let mut i_3_9149: i64 = 0;
        let mut i_4_9150: i64 = 0;
        let mut q_3_9152: f64 = f64::NAN;
        let mut q_4_9153: i64 = 0;
        let mut h_2_9154: Arr<f64> = <Arr<f64>>::u();
        let mut h_4_9156: f64 = f64::NAN;
        let mut h_5_9157: Arr<f64> = <Arr<f64>>::u();
        let mut h_6_9158: Arr<f64> = <Arr<f64>>::u();
        P_6490 = s_6486.L_.get();
        a_6494 = self.g_CUR_5955.get(5);
        b_6495 = self.g_CUR_5955.get(6);
        c_6496 = self.g_CUR_5955.get(7);
        sn_6497 = self.f_clamp_2_0(P_6490.d[0].get(), 0, 1);
        b2_6498 = self.f_mx_886(&b_6495, &self.g_CUR_5955.get(2), 0.24);
        b3_6499 = self.f_mx_886(&b_6495, &Arr::<f64>::of(vec![20.0, 40.0, 70.0]), 0.16);
        w_6500 = self.f_mx_886(&self.g_CUR_5955.get(8), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3);
        c2_6501 = self.f_mx_886(&c_6496, &self.g_CUR_5955.get(10), ((0.16 * P_6490.d[10].get()) + 0.05));
        c3_6502 = self.f_mx_886(&c_6496, &b_6495, 0.3);
        lx_6504 = (if (l_g_HW_5956.get(1) > 0.5) { 1 } else { 0 });
        x_6487 = 0;;
        'l1: while (x_6487 < 128) {
            sway_6491 = ((P_6490.d[1].get() * 1.6) * m::sin(((s_6486.wp_.get() * 0.9) - ((x_6487 as f64) * 0.05))));;
            t_6492 = i64f(m::round(self.g_TRE_6064.clone().get(self.f_clamp_2_2(i64f(m::round(((x_6487 as f64) - (sway_6491 * (if (self.g_TRE_6064.get(x_6487) < 34.0) { 1.0 } else { 0.4 }))))), 0, (128 - 1)))));;
            y_6488 = self.g_HIL_6063.get(x_6487);;
            'l2: while (y_6488 < 42.0) {
                i_6489 = (((y_6488 * 128.0) + (x_6487 as f64)) * 3.0);;
                if (y_6488 < (t_6492 as f64)) {
                    q_6503 = 0.92;;
                    self.f_bl_884_2(i_6489, a_6494.get(0), a_6494.get(1), a_6494.get(2), 1);
                } else {
                    h_6493 = (((self.f_nz_878_0((((x_6487 as f64) * 1.9) + 7.0), ((y_6488 * 3.1) + 3.0)) * 1.1) - ((y_6488 - (t_6492 as f64)) * 0.022)) - 0.1);;
                    h_2_9154 = (if (h_6493 > 0.5) { b2_6498.clone() } else { (if (h_6493 > 0.26) { b_6495.clone() } else { b3_6499.clone() }) });;
                    if (((y_6488 - (t_6492 as f64)) < (1.0 + (sn_6497 * 1.6))) && (sn_6497 > 0.1)) {
                        l_g_fb_5.setf(i_6489, (h_2_9154.get(0) + ((w_6500.get(0) - h_2_9154.get(0)) * sn_6497)));;
                        l_g_fb_5.setf((i_6489 + 1.0), (h_2_9154.get(1) + ((w_6500.get(1) - h_2_9154.get(1)) * sn_6497)));;
                        l_g_fb_5.setf((i_6489 + 2.0), (h_2_9154.get(2) + ((w_6500.get(2) - h_2_9154.get(2)) * sn_6497)));;
                    } else {
                        l_g_fb_5.setf(i_6489, h_2_9154.get(0));;
                        l_g_fb_5.setf((i_6489 + 1.0), h_2_9154.get(1));;
                        l_g_fb_5.setf((i_6489 + 2.0), h_2_9154.get(2));;
                    }
                }
                y_6488 = y_6488 + 1.0;
            }
            if ((t_6492 as f64) < self.g_HIL_6063.get(x_6487)) {
                y_2_9145 = t_6492;;
                'l3: while ((y_2_9145 as f64) < self.g_HIL_6063.get(x_6487)) {
                    i_3_9149 = (((y_2_9145 * 128) + x_6487) * 3);;
                    h_4_9156 = (((self.f_nz_878_0((((x_6487 as f64) * 1.9) + 7.0), (((y_2_9145 as f64) * 3.1) + 3.0)) * 1.1) - (((y_2_9145 - t_6492) as f64) * 0.022)) - 0.1);;
                    h_5_9157 = (if (h_4_9156 > 0.5) { b2_6498.clone() } else { (if (h_4_9156 > 0.26) { b_6495.clone() } else { b3_6499.clone() }) });;
                    q_3_9152 = (if (((y_2_9145 - t_6492) as f64) < (1.0 + sn_6497)) { sn_6497 } else { (if ((sn_6497 > 0.1) && (self.f_nz_878_2((x_6487 * 6), (y_2_9145 * 9)) > 0.66)) { (sn_6497 * 0.7) } else { 0.0 }) });;
                    l_g_fb_5.set(i_3_9149, (h_5_9157.get(0) + ((w_6500.get(0) - h_5_9157.get(0)) * q_3_9152)));;
                    l_g_fb_5.set((i_3_9149 + 1), (h_5_9157.get(1) + ((w_6500.get(1) - h_5_9157.get(1)) * q_3_9152)));;
                    l_g_fb_5.set((i_3_9149 + 2), (h_5_9157.get(2) + ((w_6500.get(2) - h_5_9157.get(2)) * q_3_9152)));;
                    y_2_9145 = y_2_9145 + 1;
                }
            }
            y_3_9146 = 42;;
            'l4: while (y_3_9146 < 53) {
                i_4_9150 = (((y_3_9146 * 128) + x_6487) * 3);;
                q_4_9153 = (i32i((i32f(((((x_6487 as f64) + ((((y_3_9146 - 42) * (x_6487 - 64)) as f64) * 0.05)) + 640.0) / 9.0)) | i32i(0))) & i32i(1));;
                h_6_9158 = (if (y_3_9146 < 43) { c3_6502.clone() } else { (if (q_4_9153 != 0) { c_6496.clone() } else { c2_6501.clone() }) });;
                l_g_fb_5.set(i_4_9150, h_6_9158.get(0));;
                l_g_fb_5.set((i_4_9150 + 1), h_6_9158.get(1));;
                l_g_fb_5.set((i_4_9150 + 2), h_6_9158.get(2));;
                y_3_9146 = y_3_9146 + 1;
            }
            x_6487 = x_6487 + 1;
        }
    }

    fn f_bl_884_3(&self, i_6162: i64, r_6163: f64, g_6164: f64, b_6165: f64, a_6166: i64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6162; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + ((r_6163 - (l_g_fb_5.geti(i_6162) as f64)) * (a_6166 as f64))); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6162 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + ((g_6164 - (l_g_fb_5.geti((i_6162 + 1)) as f64)) * (a_6166 as f64))); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6162 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + ((b_6165 - (l_g_fb_5.geti((i_6162 + 2)) as f64)) * (a_6166 as f64))); l_g_fb_5.set(t6, t8);  };
    }

    fn f_dot_885_3(&self, x_6167: f64, y_6168: i64, c_6169: &Arr<f64>, a_6170: i64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0)) {
            return;
        }
        self.f_bl_884_3((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1) { 1 } else { a_6170 }));
    }

    fn f_dot_885_4(&self, x_6167: i64, y_6168: i64, c_6169: &Arr<f64>, a_6170: i64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (x_6167 + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0)) {
            return;
        }
        self.f_bl_884_3((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1) { 1 } else { a_6170 }));
    }

    fn f_border_945(&self, s_6507: &R<S6>) {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let mut P_6508: R<S10> = <R<S10>>::u();
        let mut i_6509: i64 = 0;
        let mut f_6510: [f64; 3] = <[f64; 3]>::u();
        let mut x_6511: f64 = f64::NAN;
        let mut y_6512: f64 = f64::NAN;
        let mut d_6513: f64 = f64::NAN;
        let mut c_6514: Arr<f64> = <Arr<f64>>::u();
        let mut st_6515: Arr<f64> = <Arr<f64>>::u();
        let mut h_6516: f64 = f64::NAN;
        let mut k_6517: i64 = 0;
        let mut L_6518: [f64; 3] = <[f64; 3]>::u();
        let mut y_2_9161: i64 = 0;
        let mut k_2_9163: [f64; 3] = <[f64; 3]>::u();
        let mut x_3_9166: i64 = 0;
        P_6508 = s_6507.L_.get();
        st_6515 = self.f_mx_886(&self.g_CUR_5955.get(6), &self.g_CUR_5955.get(7), 0.4);
        h_6516 = self.f_clamp_2_0((((P_6508.d[0].get() + (P_6508.d[6].get() * 0.5)) + (P_6508.d[2].get() * 0.4)) + (P_6508.d[13].get() * 0.3)), 0, 1);
        L_6518 = [(l_g_AMB_6041.get(0) + (l_g_KEY_6042.get(0) * 0.5)), (l_g_AMB_6041.get(1) + (l_g_KEY_6042.get(1) * 0.5)), (l_g_AMB_6041.get(2) + (l_g_KEY_6042.get(2) * 0.5))];
        i_6509 = 0;;
        'l1: while (i_6509 < self.g_FLW_6067.len()) {
            f_6510 = self.g_FLW_6067.get(i_6509);;
            d_6513 = (((P_6508.d[1].get() * (1.6 + (1.6 * s_6507.gu_.get()))) * (0.6 + (0.4 * m::sin(((s_6507.wp_.get() * 2.2) - (f_6510[0] * 0.12)))))) + (0.4 * m::sin(((s_6507.t_.get() * 0.7) + (i_6509 as f64)))));;
            y_6512 = (f_6510[1] + (h_6516 * 1.6));;
            k_6517 = 53;;
            'l2: while ((k_6517 as f64) > y_6512) {
                x_6511 = (f_6510[0] + (d_6513 * m::sq((((53 - k_6517) as f64) / 8.0))));;
                self.f_dot_885_3(x_6511, k_6517, &st_6515, 1);
                k_6517 = k_6517 - 1;
            }
            x_3_9166 = i64f(m::round((f_6510[0] + (d_6513 * m::sq(((53.0 - y_6512) / 8.0))))));;
            y_2_9161 = i64f(m::round(y_6512));;
            k_2_9163 = self.g_FLC_6068.getf(f_6510[2]);;
            c_6514 = Arr::<f64>::of(vec![m::min(255.0, (k_2_9163[0] * L_6518[0])), m::min(255.0, (k_2_9163[1] * L_6518[1])), m::min(255.0, (k_2_9163[2] * L_6518[2]))]);;
            if (P_6508.d[0].get() > 0.5) {
                c_6514 = self.f_mx_886(&c_6514, &Arr::<f64>::of(vec![250.0, 252.0, 255.0]), (0.6 * P_6508.d[0].get()));;
            }
            self.f_dot_885_4(x_3_9166, (y_2_9161 - 1), &c_6514, 1);
            self.f_dot_885_4((x_3_9166 + 1), (y_2_9161 - 1), &c_6514, 1);
            self.f_dot_885_4(x_3_9166, y_2_9161, &self.f_mx_886(&c_6514, &st_6515, 0.35), 1);
            self.f_dot_885_4((x_3_9166 + 1), y_2_9161, &c_6514, 1);
            if (h_6516 < 0.5) {
                self.f_dot_885_4((x_3_9166 - 1), y_2_9161, &c_6514, 1);
            }
            i_6509 = i_6509 + 1;
        }
    }

    fn f_fogBack_987(&self, s_6834: &R<S6>) {
        let mut a_6835: f64 = f64::NAN;
        let mut x_6836: i64 = 0;
        let mut y_6837: i64 = 0;
        let mut i_6838: i64 = 0;
        let mut c_6839: Arr<f64> = <Arr<f64>>::u();
        let mut v_6840: f64 = f64::NAN;
        let mut q_6841: f64 = f64::NAN;
        a_6835 = s_6834.L_.r().d[9].get();
        c_6839 = self.g_CUR_5955.get(1);
        if (a_6835 < 0.02) {
            return;
        }
        y_6837 = 26;;
        'l1: while (y_6837 < 53) {
            q_6841 = (m::min(1.0, (a_6835 * (if (y_6837 < 42) { 1.0 } else { (1.0 - (((y_6837 - 42) as f64) * 0.03)) }))) * 0.97);;
            x_6836 = 0;;
            'l2: while (x_6836 < 128) {
                v_6840 = (q_6841 * (0.86 + (0.14 * self.f_nz_878_1(((x_6836 as f64) - (s_6834.t_.get() * 1.6)), (y_6837 * 2)))));;
                i_6838 = (((y_6837 * 128) + x_6836) * 3);;
                self.f_bl_884_0(i_6838, c_6839.get(0), c_6839.get(1), c_6839.get(2), (if (v_6840 > 0.98) { 0.98 } else { v_6840 }));
                x_6836 = x_6836 + 1;
            }
            y_6837 = y_6837 + 1;
        }
    }

    fn f_table_946(&self, s_6519: &R<S6>) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6520: R<S10> = <R<S10>>::u();
        let mut x_6521: i64 = 0;
        let mut y_6522: i64 = 0;
        let mut i_6523: i64 = 0;
        let mut c_6524: Arr<f64> = <Arr<f64>>::u();
        let mut e_6525: Arr<f64> = <Arr<f64>>::u();
        let mut j_6526: Arr<f64> = <Arr<f64>>::u();
        let mut g_6527: Arr<f64> = <Arr<f64>>::u();
        let mut w_6528: Arr<f64> = <Arr<f64>>::u();
        let mut h_6529: Arr<f64> = <Arr<f64>>::u();
        let mut q_6530: f64 = f64::NAN;
        let mut w_2_9168: Arr<f64> = <Arr<f64>>::u();
        let mut q_2_9172: f64 = f64::NAN;
        P_6520 = s_6519.L_.get();
        c_6524 = self.g_CUR_5955.get(8);
        e_6525 = self.f_mx_886(&c_6524, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.22);
        j_6526 = self.f_mx_886(&c_6524, &self.g_CUR_5955.get(4), 0.34);
        g_6527 = self.f_mx_886(&c_6524, &self.g_CUR_5955.get(4), 0.14);
        w_6528 = Arr::<f64>::of(vec![252.0, 253.0, 255.0]);
        w_2_9168 = self.f_mx_886(&w_6528, &self.g_CUR_5955.get(8), 0.35);;
        y_6522 = 52;;
        'l1: while (y_6522 < 64) {
            x_6521 = 0;;
            'l2: while (x_6521 < 128) {
                i_6523 = (((y_6522 * 128) + x_6521) * 3);;
                h_6529 = (if (y_6522 == 52) { e_6525.clone() } else { (if ((y_6522 == 57) || (y_6522 == 61)) { j_6526.clone() } else { (if ((y_6522 > 57) && (y_6522 < 61)) { c_6524.clone() } else { (if (y_6522 < 57) { c_6524.clone() } else { g_6527.clone() }) }) }) });;
                l_g_fb_5.set(i_6523, h_6529.get(0));;
                l_g_fb_5.set((i_6523 + 1), h_6529.get(1));;
                l_g_fb_5.set((i_6523 + 2), h_6529.get(2));;
                if (P_6520.d[0].get() > 0.02) {
                    q_6530 = self.f_clamp_2_0(((P_6520.d[0].get() * 1.7) - (0.8 * self.f_nz_878_2((x_6521 * 4), (y_6522 * 9)))), 0, 1);;
                    q_2_9172 = (if (q_6530 > 0.5) { m::min(1.0, (P_6520.d[0].get() * 1.6)) } else { q_6530 });;
                    self.f_bl_884_0(i_6523, w_2_9168.get(0), w_2_9168.get(1), w_2_9168.get(2), (q_2_9172 * 0.92));
                }
                x_6521 = x_6521 + 1;
            }
            y_6522 = y_6522 + 1;
        }
    }

    fn f_castShadow_948(&self, s_6539: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6540: f64 = f64::NAN;
        let mut k_6541: i64 = 0;
        let mut i_6542: i64 = 0;
        let mut x_6543: f64 = f64::NAN;
        let mut y_6544: i64 = 0;
        let mut w_6545: i64 = 0;
        let mut X_6546: f64 = f64::NAN;
        let mut p_6547: f64 = f64::NAN;
        a_6540 = (((((0.3 * l_g_HW_5956.get(0)) + (0.42 * l_g_HW_5956.get(1))) + (0.3 * l_g_HW_5956.get(2))) * s_6539.L_.r().d[10].get()) + 0.1);
        k_6541 = 0;;
        'l1: while (k_6541 < 7) {
            x_6543 = vg(&([6.0, 41.0, 52.0, 64.0, 76.0, 96.0, 116.0]), k_6541);;
            w_6545 = (if (k_6541 > 4) { 5 } else { 3 });;
            y_6544 = 57;;
            'l2: while (y_6544 < 64) {
                i_6542 = 0;;
                'l3: while (i_6542 < w_6545) {
                    'c3: {
                        X_6546 = ((x_6543 + (i_6542 as f64)) + (i64f(m::round((((y_6544 - 56) as f64) * (if (l_g_HW_5956.get(1) > 0.5) { 1.1 } else { 0.9 })))) as f64));
                        if ((X_6546 < 0.0) || (X_6546 >= 128.0)) {
                            break 'c3;
                        }
                        p_6547 = ((((y_6544 * 128) as f64) + X_6546) * 3.0);
                        { let t0 = p_6547; let t1 = l_g_fb_5.getif(t0); let t2 = ((t1 as f64) * (1.0 - a_6540)); l_g_fb_5.setf(t0, t2);  };
                        { let t3 = (p_6547 + 1.0); let t4 = l_g_fb_5.getif(t3); let t5 = ((t4 as f64) * (1.0 - (a_6540 * 0.92))); l_g_fb_5.setf(t3, t5);  };
                        { let t6 = (p_6547 + 2.0); let t7 = l_g_fb_5.getif(t6); let t8 = ((t7 as f64) * (1.0 - (a_6540 * 0.7))); l_g_fb_5.setf(t6, t8);  };
                    }
                    i_6542 = i_6542 + 1;
                }
                y_6544 = y_6544 + 1;
            }
            k_6541 = k_6541 + 1;
        }
    }

    fn f_dot_885_5(&self, x_6167: f64, y_6168: f64, c_6169: &Arr<f64>, a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = i64f(m::round(y_6168));;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_spots_971(&self, s_6706: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut a_6707: f64 = f64::NAN;
        let mut i_6708: i64 = 0;
        let mut m_6709: R<S11> = <R<S11>>::u();
        let mut x_6710: f64 = f64::NAN;
        let mut y_6711: f64 = f64::NAN;
        let mut h_6712: f64 = f64::NAN;
        let mut j_6713: i64 = 0;
        let mut k_6714: i64 = 0;
        let mut d_6715: f64 = f64::NAN;
        let mut c_6716: Arr<f64> = <Arr<f64>>::u();
        a_6707 = ((l_g_HW_5956.get(1) * s_6706.L_.r().d[10].get()) + ((l_g_HW_5956.get(0) * s_6706.L_.r().d[10].get()) * 0.4));
        if (a_6707 < 0.04) {
            return;
        }
        i_6708 = 0;;
        'l1: while (i_6708 < 7) {
            'c1: {
                m_6709 = s_6706.m_.r().get(i_6708);;
                if ((m_6709.md_.get() > 0.0) && (m_6709.md_.get() != 2.0)) {
                    break 'c1;
                }
                h_6712 = ((52.0 - m_6709.y_.get()) / 42.0);;
                if (h_6712 < 0.05) {
                    break 'c1;
                }
                x_6710 = ((m_6709.x_.get() + 6.0) + (h_6712 * 16.0));;
                y_6711 = (55.0 + (h_6712 * 6.0));;
                c_6716 = m_6709.c1_.get();;
                j_6713 = (-3);;
                'l2: while (j_6713 <= 3) {
                    k_6714 = (-5);;
                    'l3: while (k_6714 <= 5) {
                        'c3: {
                            d_6715 = ((((k_6714 * k_6714) as f64) / 22.0) + (((j_6713 * j_6713) as f64) / 5.0));;
                            if (d_6715 > 1.0) {
                                break 'c3;
                            }
                            self.f_dot_885_5(((x_6710 + (k_6714 as f64)) + (j_6713 as f64)), (y_6711 + (j_6713 as f64)), &self.f_mx_886(&c_6716, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), (if (d_6715 < 0.25) { 0.4 } else { 0.0 })), (a_6707 * (0.75 - (d_6715 * 0.35))));
                        }
                        k_6714 = k_6714 + 1;
                    }
                    j_6713 = j_6713 + 1;
                }
            }
            i_6708 = i_6708 + 1;
        }
    }

    fn f_dot_885_6(&self, x_6167: i64, y_6168: i64, c_6169: &Arr<f64>, a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (x_6167 + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_hailLie_985(&self, s_6815: &R<S6>) {
        let mut a_6816: f64 = f64::NAN;
        let mut i_6817: i64 = 0;
        let mut x_6818: i64 = 0;
        let mut y_6819: i64 = 0;
        let mut c_6820: Arr<f64> = <Arr<f64>>::u();
        let mut d_6821: Arr<f64> = <Arr<f64>>::u();
        a_6816 = self.f_clamp_2_0((s_6815.L_.r().d[13].get() * 1.2), 0, 1);
        c_6820 = self.f_white_973(&s_6815);
        d_6821 = self.f_mx_886(&c_6820, &self.g_CUR_5955.get(4), 0.4);
        if (a_6816 < 0.05) {
            return;
        }
        i_6817 = 0;;
        'l1: while (i_6817 < 74) {
            'c1: {
                if (self.f_hsh_622_0(((i_6817 as f64) * 1.7)) > a_6816) {
                    break 'c1;
                }
                x_6818 = (if (i_6817 < 26) { (1 + i64f(m::floor((50.0 * self.f_hsh_622_0(((i_6817 as f64) * 3.3)))))) } else { (50 + i64f(m::floor((77.0 * self.f_hsh_622_0(((i_6817 as f64) * 3.3)))))) });;
                y_6819 = (53 + i64f(m::floor((8.0 * self.f_hsh_622_0(((i_6817 as f64) * 7.1))))));;
                self.f_dot_885_4(x_6818, y_6819, &c_6820, 1);
                self.f_dot_885_4((x_6818 + 1), y_6819, &c_6820, 1);
                self.f_dot_885_6(x_6818, (y_6819 + 1), &d_6821, 0.8);
                self.f_dot_885_6((x_6818 + 1), (y_6819 + 1), &d_6821, 0.8);
            }
            i_6817 = i_6817 + 1;
        }
    }

    fn f_dot_885_7(&self, x_6167: f64, y_6168: f64, c_6169: &Arr<f64>, a_6170: i64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = i64f(m::round(y_6168));;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0)) {
            return;
        }
        self.f_bl_884_3((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1) { 1 } else { a_6170 }));
    }

    fn f_leaves_986(&self, s_6822: &R<S6>, back_6823: bool) {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let mut w_6824: f64 = f64::NAN;
        let mut i_6825: i64 = 0;
        let mut x_6826: f64 = f64::NAN;
        let mut y_6827: f64 = f64::NAN;
        let mut c_6828: [f64; 3] = <[f64; 3]>::u();
        let mut f_6829: f64 = f64::NAN;
        let mut n_6830: i64 = 0;
        let mut e_6832: i64 = 0;
        let mut q_6833: f64 = f64::NAN;
        let mut c_2_9332: Arr<f64> = <Arr<f64>>::u();
        w_6824 = self.f_smooth01_150_3(s_6822.L_.r().d[1].get(), 0.3, 0.9);
        n_6830 = 20;
        if (w_6824 < 0.02) {
            return;
        }
        i_6825 = 0;;
        'l1: while (i_6825 < n_6830) {
            'c1: {
                if ((((i_6825 + 1) as f64) / (n_6830 as f64)) > (w_6824 * 1.05)) {
                    break 'l1;
                }
                q_6833 = ((s_6822.dr_.get() * (4.4 + (1.6 * self.f_hsh_622_0(((i_6825 as f64) * 3.1))))) + (self.f_hsh_622_0(((i_6825 as f64) * 9.3)) * 190.0));;
                x_6826 = (self.f_wrap_936_0(q_6833, 190) - 20.0);;
                e_6832 = (i_6825 % 4);;
                if ((e_6832 > 0) != back_6823) {
                    break 'c1;
                }
                if (e_6832 == 0) {
                    y_6827 = (59.0 - (m::abs(m::sin(((x_6826 * 0.16) + (i_6825 as f64)))) * 4.0));;
                } else {
                    if (e_6832 == 1) {
                        y_6827 = ((34.0 + (if ((x_6826 > 8.0) && (x_6826 < 36.0)) { 0.0 } else { (3.0 * m::sin((x_6826 * 0.1))) })) + (1.5 * m::sin(((x_6826 * 0.3) + (i_6825 as f64)))));;
                    } else {
                        if (e_6832 == 2) {
                            y_6827 = (44.0 + (4.0 * m::sin(((x_6826 * 0.07) + ((i_6825 * 2) as f64)))));;
                        } else {
                            y_6827 = ((12.0 + (7.0 * m::sin(((x_6826 * 0.05) + (i_6825 as f64))))) + (x_6826 * 0.04));;
                        }
                    }
                }
                c_6828 = self.g_LFC_6117.get((i_6825 % 5));;
                c_2_9332 = Arr::<f64>::of(vec![m::min(255.0, (c_6828[0] * (l_g_AMB_6041.get(0) + (l_g_KEY_6042.get(0) * 0.6)))), m::min(255.0, (c_6828[1] * (l_g_AMB_6041.get(1) + (l_g_KEY_6042.get(1) * 0.6)))), m::min(255.0, (c_6828[2] * (l_g_AMB_6041.get(2) + (l_g_KEY_6042.get(2) * 0.6))))]);;
                f_6829 = self.f_wrap_936_0((i64f(m::floor(((x_6826 / 5.0) + (i_6825 as f64)))) as f64), 3);;
                self.f_dot_885_7(x_6826, y_6827, &c_2_9332, 1);
                if (f_6829 == 0.0) {
                    self.f_dot_885_7((x_6826 + 1.0), y_6827, &c_2_9332, 1);
                    self.f_dot_885_7((x_6826 + 1.0), (y_6827 - 1.0), &c_2_9332, 1);
                    self.f_dot_885_7((x_6826 + 2.0), (y_6827 - 1.0), &self.f_mx_886(&c_2_9332, &Arr::<f64>::of(vec![60.0, 30.0, 30.0]), 0.25), 1);
                } else {
                    if (f_6829 == 1.0) {
                        self.f_dot_885_7((x_6826 + 1.0), y_6827, &c_2_9332, 1);
                        self.f_dot_885_7((x_6826 + 2.0), y_6827, &self.f_mx_886(&c_2_9332, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3), 1);
                        self.f_dot_885_7((x_6826 - 1.0), y_6827, &c_2_9332, 1);
                    } else {
                        self.f_dot_885_7(x_6826, (y_6827 - 1.0), &self.f_mx_886(&c_2_9332, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.25), 1);
                        self.f_dot_885_7((x_6826 + 1.0), (y_6827 + 1.0), &c_2_9332, 1);
                        self.f_dot_885_7((x_6826 + 1.0), y_6827, &c_2_9332, 1);
                    }
                }
            }
            i_6825 = i_6825 + 1;
        }
    }

    fn f_rock_991(&self, s_6860: &R<S6>) -> f64 {
        let mut a_6861: f64 = f64::NAN;
        a_6861 = (s_6860.L_.r().d[8].get() * (0.55 + (0.8 * s_6860.gu_.get())));
        return (((1.05 * m::sin((s_6860.t_.get() * 2.1))) * a_6861) + (((0.2 * m::sin((s_6860.t_.get() * 12.0))) * s_6860.shk_.get()) * (1.0 - s_6860.L_.r().d[8].get())));
    }

    fn f_mp_929_0(&self, x_6394: i64, y_6395: i64, m_6396: i64, l_6397: f64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: i64 = 0;
        let mut q_6399: i64 = 0;
        x_6394 = (x_6394 + self.g_OX_5966.get());;
        if ((((x_6394 < 0) || (x_6394 >= 128)) || (y_6395 < 0)) || (y_6395 >= 64)) {
            return;
        }
        i_6398 = (((y_6395 * 128) + x_6394) * 3);
        q_6399 = (((m_6396 * 12) + (if (l_6397 < 0.0) { 0 } else { (if (l_6397 > 1.0) { (12 - 1) } else { (i32f(((l_6397 * ((12 - 1) as f64)) + 0.5)) | i32i(0)) }) })) * 3);
        l_g_fb_5.set(i_6398, l_g_LUT_6040.get(q_6399));;
        l_g_fb_5.set((i_6398 + 1), l_g_LUT_6040.get((q_6399 + 1)));;
        l_g_fb_5.set((i_6398 + 2), l_g_LUT_6040.get((q_6399 + 2)));;
    }

    fn f_ml_930(&self, x0_6400: f64, y0_6401: f64, x1_6402: f64, y1_6403: f64, m_6404: i64, l_6405: f64) {
        let mut n_6406: i64 = 0;
        let mut i_6407: i64 = 0;
        let mut x0_2_9101: i64 = 0;
        let mut y0_2_9102: i64 = 0;
        let mut x1_2_9103: i64 = 0;
        let mut y1_2_9104: i64 = 0;
        x0_2_9101 = i64f(m::round(x0_6400));;
        y0_2_9102 = i64f(m::round(y0_6401));;
        x1_2_9103 = i64f(m::round(x1_6402));;
        y1_2_9104 = i64f(m::round(y1_6403));;
        n_6406 = ((x1_2_9103 - x0_2_9101).abs()).max((y1_2_9104 - y0_2_9102).abs());
        i_6407 = 0;;
        'l1: while (i_6407 <= n_6406) {
            self.f_mp_929_0(i64f(m::round(((x0_2_9101 as f64) + ((((x1_2_9103 - x0_2_9101) * i_6407) as f64) / ({ let t0 = n_6406; if (t0 != 0) { t0 } else { 1 } } as f64))))), i64f(m::round(((y0_2_9102 as f64) + ((((y1_2_9104 - y0_2_9102) * i_6407) as f64) / ({ let t1 = n_6406; if (t1 != 0) { t1 } else { 1 } } as f64))))), m_6404, l_6405);
            i_6407 = i_6407 + 1;
        }
    }

    fn f_strut_951(&self) {
        self.f_ml_930(103.0, 31.0, 93.0, 56.0, 8, 0.8);
        self.f_ml_930(104.0, 31.0, 94.0, 56.0, 8, 0.4);
        self.f_ml_930(105.0, 31.0, 115.0, 56.0, 8, 0.8);
        self.f_ml_930(104.0, 31.0, 114.0, 56.0, 8, 0.5);
    }

    fn f_mp_929_1(&self, x_6394: f64, y_6395: f64, m_6396: i64, l_6397: f64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: f64 = f64::NAN;
        let mut q_6399: i64 = 0;
        x_6394 = (x_6394 + (self.g_OX_5966.get() as f64));;
        if ((((x_6394 < 0.0) || (x_6394 >= 128.0)) || (y_6395 < 0.0)) || (y_6395 >= 64.0)) {
            return;
        }
        i_6398 = (((y_6395 * 128.0) + x_6394) * 3.0);
        q_6399 = (((m_6396 * 12) + (if (l_6397 < 0.0) { 0 } else { (if (l_6397 > 1.0) { (12 - 1) } else { (i32f(((l_6397 * ((12 - 1) as f64)) + 0.5)) | i32i(0)) }) })) * 3);
        l_g_fb_5.setf(i_6398, l_g_LUT_6040.get(q_6399));;
        l_g_fb_5.setf((i_6398 + 1.0), l_g_LUT_6040.get((q_6399 + 1)));;
        l_g_fb_5.setf((i_6398 + 2.0), l_g_LUT_6040.get((q_6399 + 2)));;
    }

    fn f_mp_929_2(&self, x_6394: f64, y_6395: f64, m_6396: f64, l_6397: f64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: f64 = f64::NAN;
        let mut q_6399: f64 = f64::NAN;
        x_6394 = (x_6394 + (self.g_OX_5966.get() as f64));;
        if ((((x_6394 < 0.0) || (x_6394 >= 128.0)) || (y_6395 < 0.0)) || (y_6395 >= 64.0)) {
            return;
        }
        i_6398 = (((y_6395 * 128.0) + x_6394) * 3.0);
        q_6399 = (((m_6396 * 12.0) + ((if (l_6397 < 0.0) { 0 } else { (if (l_6397 > 1.0) { (12 - 1) } else { (i32f(((l_6397 * ((12 - 1) as f64)) + 0.5)) | i32i(0)) }) }) as f64)) * 3.0);
        l_g_fb_5.setf(i_6398, l_g_LUT_6040.getf(q_6399));;
        l_g_fb_5.setf((i_6398 + 1.0), l_g_LUT_6040.getf((q_6399 + 1.0)));;
        l_g_fb_5.setf((i_6398 + 2.0), l_g_LUT_6040.getf((q_6399 + 2.0)));;
    }

    fn f_wheel_952(&self, s_6554: &R<S6>, dx_6555: f64) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut i_6556: i64 = 0;
        let mut a_6557: f64 = f64::NAN;
        let mut u_6560: f64 = f64::NAN;
        let mut f_6561: f64 = f64::NAN;
        let mut dk_6562: f64 = f64::NAN;
        let mut l_6563: f64 = f64::NAN;
        let mut i_2_9184: i64 = 0;
        let mut i_3_9185: i64 = 0;
        dk_6562 = l_g_HW_5956.get(1);
        self.f_strut_951();
        i_6556 = 0;;
        'l1: while (i_6556 < self.g_RIM_6073.len()) {
            l_6563 = self.g_RIM_6073.get((i_6556 + 2));;
            if (dk_6562 > 0.02) {
                l_6563 = ((l_6563 * (1.0 - dk_6562)) + (dk_6562 * (if (self.g_RIM_6073.get(i_6556) < ((104 - 6) as f64)) { 0.95 } else { 0.25 })));;
            }
            self.f_mp_929_1(self.g_RIM_6073.get(i_6556), self.g_RIM_6073.get((i_6556 + 1)), 7, l_6563);
            i_6556 = (i_6556 + 3);;
        }
        i_2_9184 = 0;;
        'l2: while (i_2_9184 < 8) {
            a_6557 = ((((i_2_9184 as f64) * 3.141592653589793) / 4.0) - s_6554.wa_.get());;
            self.f_ml_930((104.0 + (10.0 * m::cos(a_6557))), (31.0 + (10.0 * m::sin(a_6557))), (104.0 + (17.0 * m::cos(a_6557))), (31.0 + (17.0 * m::sin(a_6557))), 8, 0.75);
            i_2_9184 = i_2_9184 + 1;
        }
        i_3_9185 = 0;;
        'l3: while (i_3_9185 < self.g_DISC_6074.len()) {
            u_6560 = ((((self.g_DISC_6074.get((i_3_9185 + 2)) + s_6554.wa_.get()) + (self.g_DISC_6074.get((i_3_9185 + 3)) * 0.07)) / 6.283185307179586) * 6.0);;
            u_6560 = (u_6560 - ((i64f(m::floor((u_6560 / 6.0))) * 6) as f64));;
            f_6561 = (u_6560 - (i64f(m::floor(u_6560)) as f64));;
            if (self.g_DISC_6074.get((i_3_9185 + 3)) < 1.8) {
                self.f_mp_929_1(self.g_DISC_6074.get(i_3_9185), self.g_DISC_6074.get((i_3_9185 + 1)), 8, 0.9);
            } else {
                self.f_mp_929_2(self.g_DISC_6074.get(i_3_9185), self.g_DISC_6074.get((i_3_9185 + 1)), (if (f_6561 < 0.14) { 8.0 } else { vg(&self.g_BLD_6075, (i64f(m::floor(u_6560)) % 6)) }), (if (f_6561 < 0.14) { 0.75 } else { ((1.05 - (f_6561 * 0.75)) * (0.6 + (self.g_DISC_6074.get((i_3_9185 + 4)) * 0.6))) }));
            }
            i_3_9185 = (i_3_9185 + 5);;
        }
    }

    fn f_mp_929_3(&self, x_6394: i64, y_6395: i64, m_6396: f64, l_6397: f64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: i64 = 0;
        let mut q_6399: f64 = f64::NAN;
        x_6394 = (x_6394 + self.g_OX_5966.get());;
        if ((((x_6394 < 0) || (x_6394 >= 128)) || (y_6395 < 0)) || (y_6395 >= 64)) {
            return;
        }
        i_6398 = (((y_6395 * 128) + x_6394) * 3);
        q_6399 = (((m_6396 * 12.0) + ((if (l_6397 < 0.0) { 0 } else { (if (l_6397 > 1.0) { (12 - 1) } else { (i32f(((l_6397 * ((12 - 1) as f64)) + 0.5)) | i32i(0)) }) }) as f64)) * 3.0);
        l_g_fb_5.set(i_6398, l_g_LUT_6040.getf(q_6399));;
        l_g_fb_5.set((i_6398 + 1), l_g_LUT_6040.getf((q_6399 + 1.0)));;
        l_g_fb_5.set((i_6398 + 2), l_g_LUT_6040.getf((q_6399 + 2.0)));;
    }

    fn f_heap_974_0(&self, x_6719: i64, y_6720: i64, h_6721: f64, c_6722: &Arr<f64>, b_6723: &Arr<f64>) {
        let mut k_6724: i64 = 0;
        k_6724 = 0;
        'l1: while ((k_6724 as f64) < h_6721) {
            self.f_dot_885_6(x_6719, (y_6720 - k_6724), &(if (k_6724 != 0) { c_6722.clone() } else { b_6723.clone() }), (h_6721 - (k_6724 as f64)));
            k_6724 = k_6724 + 1;
        }
    }

    fn f_mp_929_4(&self, x_6394: i64, y_6395: i64, m_6396: f64, l_6397: i64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: i64 = 0;
        let mut q_6399: f64 = f64::NAN;
        x_6394 = (x_6394 + self.g_OX_5966.get());;
        if ((((x_6394 < 0) || (x_6394 >= 128)) || (y_6395 < 0)) || (y_6395 >= 64)) {
            return;
        }
        i_6398 = (((y_6395 * 128) + x_6394) * 3);
        q_6399 = (((m_6396 * 12.0) + ((if (l_6397 < 0) { 0 } else { (if (l_6397 > 1) { (12 - 1) } else { (i32f((((l_6397 * (12 - 1)) as f64) + 0.5)) | i32i(0)) }) }) as f64)) * 3.0);
        l_g_fb_5.set(i_6398, l_g_LUT_6040.getf(q_6399));;
        l_g_fb_5.set((i_6398 + 1), l_g_LUT_6040.getf((q_6399 + 1.0)));;
        l_g_fb_5.set((i_6398 + 2), l_g_LUT_6040.getf((q_6399 + 2.0)));;
    }

    fn f_cups_953(&self, s_6564: &R<S6>, front_6565: i64) {
        let mut i_6566: i64 = 0;
        let mut x_6567: i64 = 0;
        let mut y_6568: i64 = 0;
        let mut j_6569: i64 = 0;
        let mut m_6570: f64 = f64::NAN;
        let mut P_6571: R<S10> = <R<S10>>::u();
        let mut sn_6572: f64 = f64::NAN;
        let mut sl_6573: f64 = f64::NAN;
        let mut c_6574: Arr<f64> = <Arr<f64>>::u();
        let mut b_6575: Arr<f64> = <Arr<f64>>::u();
        let mut g_6576: Arr<f64> = <Arr<f64>>::u();
        let mut k_6577: i64 = 0;
        let mut m_2_9192: f64 = f64::NAN;
        let mut j_2_9194: i64 = 0;
        let mut j_3_9195: i64 = 0;
        let mut j_4_9196: i64 = 0;
        let mut j_5_9197: i64 = 0;
        let mut j_6_9198: i64 = 0;
        let mut j_7_9199: i64 = 0;
        let mut k_3_9202: i64 = 0;
        P_6571 = s_6564.L_.get();
        sn_6572 = P_6571.d[0].get();
        sl_6573 = (P_6571.d[6].get() * (1.0 - P_6571.d[0].get()));
        c_6574 = self.g_SNC_6102.get(0);
        b_6575 = self.g_SNC_6102.get(1);
        g_6576 = self.g_SNC_6102.get(2);
        i_6566 = 0;;
        'l1: while (i_6566 < 8) {
            x_6567 = i64f(m::round(self.f_cupX_917_0(&s_6564, i_6566)));;
            y_6568 = i64f(m::round(self.f_cupY_918_0(&s_6564, i_6566)));;
            m_6570 = vg(&self.g_CUPM_6076, i_6566);;
            if !(front_6565 != 0) {
                j_6569 = (-4);;
                'l2: while (j_6569 <= 4) {
                    k_6577 = 1;
                    'l3: while (k_6577 < 4) {
                        self.f_mp_929_3((x_6567 + j_6569), (y_6568 + k_6577), m_6570, 0.45);
                        k_6577 = k_6577 + 1;
                    }
                    j_6569 = j_6569 + 1;
                }
                self.f_mp_929_0(x_6567, y_6568, 8, 0.9);
                if (sn_6572 > 0.02) {
                    j_2_9194 = (-4);;
                    'l4: while (j_2_9194 <= 4) {
                        self.f_heap_974_0((x_6567 + j_2_9194), (y_6568 + 3), ((4.4 * sn_6572) * (1.0 - (((j_2_9194 * j_2_9194) as f64) / 40.0))), &c_6574, &b_6575);
                        j_2_9194 = j_2_9194 + 1;
                    }
                }
                if (sl_6573 > 0.02) {
                    j_3_9195 = (-4);;
                    'l5: while (j_3_9195 <= 4) {
                        self.f_heap_974_0((x_6567 + j_3_9195), (y_6568 + 3), (sl_6573 * ((4.4 - (((j_3_9195 * j_3_9195) as f64) * 0.14)) + (((i32i((i_6566 + j_3_9195)) & i32i(1)) as f64) * 0.5))), &g_6576, &self.f_mx_886(&g_6576, &self.g_CUR_5955.get(4), 0.5));
                        j_3_9195 = j_3_9195 + 1;
                    }
                }
            } else {
                j_4_9196 = (-4);;
                'l6: while (j_4_9196 <= 4) {
                    self.f_mp_929_3((x_6567 + j_4_9196), (y_6568 + 4), m_6570, (0.55 - ((j_4_9196 as f64) * 0.05)));
                    if ((j_4_9196 > (-4)) && (j_4_9196 < 4)) {
                        self.f_mp_929_3((x_6567 + j_4_9196), (y_6568 + 5), m_6570, 0.32);
                    }
                    j_4_9196 = j_4_9196 + 1;
                }
                self.f_mp_929_3((x_6567 - 4), (y_6568 + 3), m_6570, 0.95);
                self.f_mp_929_3((x_6567 + 4), (y_6568 + 3), m_6570, 0.5);
                self.f_mp_929_4((x_6567 - 4), (y_6568 + 2), m_6570, 1);
                self.f_mp_929_3((x_6567 + 4), (y_6568 + 2), m_6570, 0.7);
                if (sn_6572 > 0.02) {
                    j_5_9197 = (-4);;
                    'l7: while (j_5_9197 <= 4) {
                        self.f_dot_885_6((x_6567 + j_5_9197), (y_6568 + 3), &b_6575, sn_6572);
                        self.f_dot_885_6((x_6567 + j_5_9197), (y_6568 + 2), &c_6574, (if ((j_5_9197 * j_5_9197) > 8) { sn_6572 } else { (sn_6572 * 0.9) }));
                        j_5_9197 = j_5_9197 + 1;
                    }
                }
                if (sl_6573 > 0.02) {
                    j_6_9198 = (-4);;
                    'l8: while (j_6_9198 <= 4) {
                        self.f_dot_885_6((x_6567 + j_6_9198), (y_6568 + 3), &(if ((i32i(((i_6566 * 3) + j_6_9198)) & i32i(3)) != 0) { g_6576.clone() } else { self.f_mx_886(&g_6576, &self.g_FA_6099, 0.5) }), sl_6573);
                        j_6_9198 = j_6_9198 + 1;
                    }
                    j_7_9199 = (-3);;
                    'l9: while (j_7_9199 < 4) {
                        m_2_9192 = (sl_6573 * (1.0 + (2.6 * self.f_hsh_622_0((((i_6566 as f64) * 5.3) + (j_7_9199 as f64))))));;
                        k_3_9202 = 0;;
                        'l10: while ((k_3_9202 as f64) < m_2_9192) {
                            self.f_dot_885_6((x_6567 + j_7_9199), ((y_6568 + (if ((j_7_9199 * j_7_9199) > 8) { 5 } else { 6 })) + k_3_9202), &self.g_ICC_6103.get((if ((k_3_9202 as f64) > (m_2_9192 - 1.5)) { 1 } else { 0 })), m::min(1.0, (m_2_9192 - (k_3_9202 as f64))));
                            k_3_9202 = k_3_9202 + 1;
                        }
                        j_7_9199 = (j_7_9199 + 2);;
                    }
                }
            }
            i_6566 = i_6566 + 1;
        }
    }

    fn f_glow_887_3(&self, cx_6174: f64, cy_6175: f64, r_6176: f64, c_6177: &Arr<f64>, a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: f64 = f64::NAN;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + (self.g_OX_5966.get() as f64));;
        x0_6182 = 0.max(i64f(m::ceil((cx_6174 - r_6176))));
        x1_6183 = m::min(((128 - 1) as f64), (cx_6174 + r_6176));
        y0_6184 = 0.max(i64f(m::ceil((cy_6175 - r_6176))));
        y1_6185 = m::min(((64 - 1) as f64), (cy_6175 + r_6176));
        y_6180 = y0_6184;;
        'l1: while ((y_6180 as f64) <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while ((x_6179 as f64) <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 as f64) - cx_6174) * ((x_6179 as f64) - cx_6174)) + (((y_6180 as f64) - cy_6175) * ((y_6180 as f64) - cy_6175)))) / r_6176));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177.get(0) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177.get(1) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177.get(2) * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_run_957_0(&self, s_6593: &R<S6>, x_6594: f64) -> f64 {
        let mut d_6595: f64 = f64::NAN;
        if !(s_6593.fr_.get() < 1.3) {
            return 0.0;
        }
        d_6595 = (((x_6594 + 14.0) - (s_6593.fr_.get() * 130.0)) / 11.0);
        return (if ((d_6595 > 2.0) || (d_6595 < -2.0)) { 0.0 } else { (s_6593.fk_.get() * m::exp(((-d_6595) * d_6595))) });
    }

    fn f_glow_887_4(&self, cx_6174: f64, cy_6175: f64, r_6176: f64, c_6177: [f64; 3], a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: f64 = f64::NAN;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + (self.g_OX_5966.get() as f64));;
        x0_6182 = 0.max(i64f(m::ceil((cx_6174 - r_6176))));
        x1_6183 = m::min(((128 - 1) as f64), (cx_6174 + r_6176));
        y0_6184 = 0.max(i64f(m::ceil((cy_6175 - r_6176))));
        y1_6185 = m::min(((64 - 1) as f64), (cy_6175 + r_6176));
        y_6180 = y0_6184;;
        'l1: while ((y_6180 as f64) <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while ((x_6179 as f64) <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 as f64) - cx_6174) * ((x_6179 as f64) - cx_6174)) + (((y_6180 as f64) - cy_6175) * ((y_6180 as f64) - cy_6175)))) / r_6176));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177[0] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177[1] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177[2] * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_ball_959(&self, m_6601: &R<S11>, x_6602: f64, y_6603: f64, r_6604: f64, ro_6605: f64, c1_6606: &Arr<f64>, c2_6607: &Arr<f64>, s_6608: &R<S6>, em_6609: f64) {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut X_6610: i64 = 0;
        let mut Y_6611: i64 = 0;
        let mut n_6612: i64 = 0;
        let mut i_6613: i64 = 0;
        let mut j_6614: i64 = 0;
        let mut u_6615: f64 = f64::NAN;
        let mut v_6616: f64 = f64::NAN;
        let mut d_6617: f64 = f64::NAN;
        let mut c_6618: Arr<f64> = <Arr<f64>>::u();
        let mut l_6619: f64 = f64::NAN;
        let mut q_6620: i64 = 0;
        let mut a_6621: f64 = f64::NAN;
        let mut co_6622: f64 = f64::NAN;
        let mut si_6623: f64 = f64::NAN;
        let mut k0_6624: f64 = f64::NAN;
        let mut k1_6625: f64 = f64::NAN;
        let mut k2_6626: f64 = f64::NAN;
        let mut dk_6627: f64 = f64::NAN;
        let mut R2_6628: f64 = f64::NAN;
        let mut rr_6629: f64 = f64::NAN;
        let mut j_2_9214: i64 = 0;
        let mut i_3_9216: i64 = 0;
        let mut u_3_9218: f64 = f64::NAN;
        let mut v_3_9220: f64 = f64::NAN;
        let mut d_2_9221: f64 = f64::NAN;
        let mut a_3_9225: f64 = f64::NAN;
        let mut a_4_9226: f64 = f64::NAN;
        X_6610 = i64f(m::floor(((x_6602 - r_6604) + 0.5)));
        Y_6611 = i64f(m::floor(((y_6603 - r_6604) + 0.5)));
        n_6612 = i64f(m::round((r_6604 * 2.0)));
        co_6622 = m::cos(ro_6605);
        si_6623 = m::sin(ro_6605);
        k0_6624 = ((l_g_AMB_6041.get(0) * 0.95) + (l_g_KEY_6042.get(0) * 0.5));
        k1_6625 = ((l_g_AMB_6041.get(1) * 0.95) + (l_g_KEY_6042.get(1) * 0.5));
        k2_6626 = ((l_g_AMB_6041.get(2) * 0.95) + (l_g_KEY_6042.get(2) * 0.5));
        dk_6627 = l_g_HW_5956.get(1);
        R2_6628 = ((n_6612 as f64) / 2.0);
        rr_6629 = (if (n_6612 < 4) { 2.6 } else { ((R2_6628 * R2_6628) + (0.1 * R2_6628)) });
        if (em_6609 > 0.0) {
            k0_6624 = (k0_6624 + ((1.02 - k0_6624) * em_6609));;
            k1_6625 = (k1_6625 + ((1.02 - k1_6625) * em_6609));;
            k2_6626 = (k2_6626 + ((1.02 - k2_6626) * em_6609));;
        }
        j_6614 = 0;;
        'l1: while (j_6614 < n_6612) {
            i_6613 = 0;;
            'l2: while (i_6613 < n_6612) {
                'c2: {
                    u_6615 = (((i_6613 as f64) + 0.5) - R2_6628);;
                    v_6616 = (((j_6614 as f64) + 0.5) - R2_6628);;
                    d_6617 = ((u_6615 * u_6615) + (v_6616 * v_6616));;
                    if (d_6617 > rr_6629) {
                        break 'c2;
                    }
                    if ((((((X_6610 + i_6613) + self.g_OX_5966.get()) < 0) || (((X_6610 + i_6613) + self.g_OX_5966.get()) >= 128)) || ((Y_6611 + j_6614) < 0)) || ((Y_6611 + j_6614) >= 64)) {
                        break 'c2;
                    }
                    q_6620 = ((((((Y_6611 + j_6614) * 128) + X_6610) + i_6613) + self.g_OX_5966.get()) * 3);;
                    u_6615 = (u_6615 / R2_6628);;
                    v_6616 = (v_6616 / R2_6628);;
                    d_2_9221 = ((u_6615 * co_6622) + (v_6616 * si_6623));;
                    a_6621 = ((v_6616 * co_6622) - (u_6615 * si_6623));;
                    c_6618 = (if ((n_6612 > 3) && (m::abs((d_2_9221 + (((0.5 * a_6621) * a_6621) * ((if (a_6621 > 0.0) { 1 } else { (-1) }) as f64)))) < 0.3)) { c2_6607.clone() } else { c1_6606.clone() });;
                    l_6619 = (1.02 - (0.32 * ((u_6615 * 0.6) + (v_6616 * 0.8))));;
                    if (((u_6615 * 0.6) + (v_6616 * 0.75)) > 0.5) {
                        l_6619 = (l_6619 + 0.26);;
                    }
                    if (dk_6627 > 0.05) {
                        l_6619 = (l_6619 + (dk_6627 * (if (u_6615 < (-0.35)) { 0.42 } else { (-0.1) })));;
                    }
                    l_g_fb_5.set(q_6620, m::min(255.0, ((c_6618.get(0) * k0_6624) * l_6619)));;
                    l_g_fb_5.set((q_6620 + 1), m::min(255.0, ((c_6618.get(1) * k1_6625) * l_6619)));;
                    l_g_fb_5.set((q_6620 + 2), m::min(255.0, ((c_6618.get(2) * k2_6626) * l_6619)));;
                }
                i_6613 = i_6613 + 1;
            }
            j_6614 = j_6614 + 1;
        }
        a_3_9225 = (0.75 + (0.25 * (l_g_HW_5956.get(0) + em_6609)));;
        if (n_6612 < 4) {
            self.f_dot_885_0(X_6610, (Y_6611 + (if (n_6612 > 2) { 0 } else { 0 })), [255.0, 255.0, 255.0], (a_3_9225 * 0.8));
        } else {
            self.f_dot_885_0((X_6610 + (if (n_6612 > 4) { 1 } else { 1 })), (Y_6611 + 1), [255.0, 255.0, 255.0], a_3_9225);
            if (n_6612 > 5) {
                self.f_dot_885_0((X_6610 + 2), (Y_6611 + 1), [255.0, 255.0, 255.0], a_3_9225);
            }
        }
        if (s_6608.fr_.get() < 1.3) {
            a_4_9226 = self.f_run_957_0(&s_6608, x_6602);;
            if (a_4_9226 > 0.03) {
                self.f_glow_887_4(x_6602, y_6603, (r_6604 + 4.0), [200.0, 200.0, 255.0], (a_4_9226 * 0.7));
                j_2_9214 = 0;;
                'l3: while (j_2_9214 < n_6612) {
                    i_3_9216 = 0;;
                    'l4: while (i_3_9216 < n_6612) {
                        u_3_9218 = (((i_3_9216 as f64) + 0.5) - R2_6628);;
                        v_3_9220 = (((j_2_9214 as f64) + 0.5) - R2_6628);;
                        if (((u_3_9218 * u_3_9218) + (v_3_9220 * v_3_9220)) <= rr_6629) {
                            self.f_dot_885_6((X_6610 + i_3_9216), (Y_6611 + j_2_9214), &self.g_FA_6099, (a_4_9226 * (if (u_3_9218 < 0.0) { 0.9 } else { 0.5 })));
                        }
                        i_3_9216 = i_3_9216 + 1;
                    }
                    j_2_9214 = j_2_9214 + 1;
                }
            }
        }
    }

    fn f_mar_960(&self, s_6630: &R<S6>, m_6631: &R<S11>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut em_6632: f64 = f64::NAN;
        let mut dy_6633: f64 = f64::NAN;
        em_6632 = (self.f_smooth01_150_1((l_g_HW_5956.get(2) + (0.35 * l_g_HW_5956.get(1))), 0.2, 1) * 0.8);
        dy_6633 = (if (m_6631.md_.get() == 0.0) { ((m::max(0.0, m::sin(((s_6630.t_.get() * 13.0) + (m_6631.id_.get() * 1.9)))) * s_6630.shk_.get()) * (if ((m_6631.z_.get() > 2.0) && (m_6631.z_.get() < 5.0)) { 0.0 } else { 1.1 })) } else { 0.0 });
        if ((em_6632 > 0.1) && tr(m_6631.big_.get())) {
            self.f_glow_887_3(m_6631.x_.get(), m_6631.y_.get(), (m_6631.r_.get() + 5.0), &m_6631.c1_.get(), (em_6632 * 0.42));
        }
        self.f_ball_959(&m_6631, m_6631.x_.get(), (m_6631.y_.get() - dy_6633), m_6631.r_.get(), m_6631.ro_.get(), &m_6631.c1_.get(), &m_6631.c2_.get(), &s_6630, em_6632);
    }

    fn f_funnel_961(&self, s_6634: &R<S6>, front_6635: i64) {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_FU_6000 = self.g_FU_6000.sl();
        let l_g_FUS_6001 = self.g_FUS_6001.sl();
        let mut p_6636: i64 = 0;
        let mut x_6637: i64 = 0;
        let mut y_6638: i64 = 0;
        let mut i_6639: i64 = 0;
        let mut k_6640: i64 = 0;
        let mut c_6641: Arr<f64> = <Arr<f64>>::u();
        let mut P_6642: R<S10> = <R<S10>>::u();
        let mut r_6644: f64 = f64::NAN;
        let mut g_6645: f64 = f64::NAN;
        let mut b_6646: f64 = f64::NAN;
        let mut f_6647: f64 = f64::NAN;
        let mut hi_6648: Arr<f64> = <Arr<f64>>::u();
        let mut dk_6649: Arr<f64> = <Arr<f64>>::u();
        let mut em_6650: f64 = f64::NAN;
        let mut f_2_9233: Arr<f64> = <Arr<f64>>::u();
        c_6641 = self.g_MAT_5998.get(4);
        P_6642 = s_6634.L_.get();
        r_6644 = (l_g_AMB_6041.get(0) + (l_g_KEY_6042.get(0) * 0.5));
        g_6645 = (l_g_AMB_6041.get(1) + (l_g_KEY_6042.get(1) * 0.5));
        b_6646 = (l_g_AMB_6041.get(2) + (l_g_KEY_6042.get(2) * 0.5));
        hi_6648 = self.f_mx_886(&c_6641, &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.6);
        dk_6649 = self.f_mx_886(&c_6641, &Arr::<f64>::of(vec![0.0, 40.0, 90.0]), 0.3);
        em_6650 = ((l_g_HW_5956.get(2) * 0.4) + (l_g_HW_5956.get(1) * 0.2));
        y_6638 = (22 - 6);;
        'l1: while (y_6638 < (22 + 13)) {
            x_6637 = (37 - 16);;
            'l2: while (x_6637 <= (37 + 16)) {
                'c2: {
                    p_6636 = ((y_6638 * 128) + x_6637);;
                    k_6640 = l_g_FU_6000.geti(p_6636);;
                    if !(k_6640 != 0) {
                        break 'c2;
                    }
                    i_6639 = ((p_6636 + self.g_OX_5966.get()) * 3);;
                    if !(front_6635 != 0) {
                        if (k_6640 == 1) {
                            self.f_bl_884_3(i_6639, (hi_6648.get(0) * r_6644), (hi_6648.get(1) * g_6645), (hi_6648.get(2) * b_6646), 1);
                        } else {
                            if (k_6640 == 2) {
                                self.f_bl_884_0(i_6639, (dk_6649.get(0) * r_6644), (dk_6649.get(1) * g_6645), (dk_6649.get(2) * b_6646), 0.5);
                            }
                        }
                    } else {
                        if (k_6640 == 3) {
                            self.f_bl_884_3(i_6639, m::min(255.0, (hi_6648.get(0) * (r_6644 + em_6650))), m::min(255.0, (hi_6648.get(1) * (g_6645 + em_6650))), m::min(255.0, (hi_6648.get(2) * (b_6646 + em_6650))), 1);
                        } else {
                            if (k_6640 > 3) {
                                f_6647 = l_g_FUS_6001.get(p_6636);;
                                f_2_9233 = (if (f_6647 > 0.85) { hi_6648.clone() } else { (if (f_6647 > 0.4) { c_6641.clone() } else { dk_6649.clone() }) });;
                                self.f_bl_884_0(i_6639, m::min(255.0, (f_2_9233.get(0) * (r_6644 + (em_6650 * 0.8)))), m::min(255.0, (f_2_9233.get(1) * (g_6645 + (em_6650 * 0.6)))), m::min(255.0, (f_2_9233.get(2) * (b_6646 + (em_6650 * 0.6)))), (if (k_6640 == 5) { 0.9 } else { 0.74 }));
                            }
                        }
                    }
                }
                x_6637 = x_6637 + 1;
            }
            y_6638 = y_6638 + 1;
        }
    }

    fn f_frame_954(&self, s_6578: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_MT_5993 = self.g_MT_5993.sl();
        let l_g_SH_5994 = self.g_SH_5994.sl();
        let l_g_RM_5995 = self.g_RM_5995.sl();
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut p_6579: i64 = 0;
        let mut i_6580: i64 = 0;
        let mut q_6581: i64 = 0;
        let mut l_6582: f64 = f64::NAN;
        let mut dk_6583: f64 = f64::NAN;
        dk_6583 = l_g_HW_5956.get(1);
        p_6579 = 0;;
        'l1: while (p_6579 < 8192) {
            'c1: {
                if !(l_g_MT_5993.geti(p_6579) != 0) {
                    break 'c1;
                }
                l_6582 = ((l_g_SH_5994.get(p_6579) * (1.0 - dk_6583)) + (l_g_RM_5995.get(p_6579) * dk_6583));;
                q_6581 = (((l_g_MT_5993.geti(p_6579) * 12) + (i32f(((l_6582 * ((12 - 1) as f64)) + 0.5)) | i32i(0))) * 3);;
                i_6580 = ((p_6579 + self.g_OX_5966.get()) * 3);;
                l_g_fb_5.set(i_6580, l_g_LUT_6040.get(q_6581));;
                l_g_fb_5.set((i_6580 + 1), l_g_LUT_6040.get((q_6581 + 1)));;
                l_g_fb_5.set((i_6580 + 2), l_g_LUT_6040.get((q_6581 + 2)));;
            }
            p_6579 = p_6579 + 1;
        }
    }

    fn f_mp_929_5(&self, x_6394: f64, y_6395: f64, m_6396: f64, l_6397: i64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: f64 = f64::NAN;
        let mut q_6399: f64 = f64::NAN;
        x_6394 = (x_6394 + (self.g_OX_5966.get() as f64));;
        if ((((x_6394 < 0.0) || (x_6394 >= 128.0)) || (y_6395 < 0.0)) || (y_6395 >= 64.0)) {
            return;
        }
        i_6398 = (((y_6395 * 128.0) + x_6394) * 3.0);
        q_6399 = (((m_6396 * 12.0) + ((if (l_6397 < 0) { 0 } else { (if (l_6397 > 1) { (12 - 1) } else { (i32f((((l_6397 * (12 - 1)) as f64) + 0.5)) | i32i(0)) }) }) as f64)) * 3.0);
        l_g_fb_5.setf(i_6398, l_g_LUT_6040.getf(q_6399));;
        l_g_fb_5.setf((i_6398 + 1.0), l_g_LUT_6040.getf((q_6399 + 1.0)));;
        l_g_fb_5.setf((i_6398 + 2.0), l_g_LUT_6040.getf((q_6399 + 2.0)));;
    }

    fn f_glow_887_5(&self, cx_6174: f64, cy_6175: f64, r_6176: i64, c_6177: &Arr<f64>, a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: f64 = f64::NAN;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + (self.g_OX_5966.get() as f64));;
        x0_6182 = 0.max(i64f(m::ceil((cx_6174 - (r_6176 as f64)))));
        x1_6183 = m::min(((128 - 1) as f64), (cx_6174 + (r_6176 as f64)));
        y0_6184 = 0.max(i64f(m::ceil((cy_6175 - (r_6176 as f64)))));
        y1_6185 = m::min(((64 - 1) as f64), (cy_6175 + (r_6176 as f64)));
        y_6180 = y0_6184;;
        'l1: while ((y_6180 as f64) <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while ((x_6179 as f64) <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 as f64) - cx_6174) * ((x_6179 as f64) - cx_6174)) + (((y_6180 as f64) - cy_6175) * ((y_6180 as f64) - cy_6175)))) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177.get(0) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177.get(1) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177.get(2) * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_bars_955(&self, s_6584: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut i_6585: i64 = 0;
        let mut b_6586: [f64; 3] = <[f64; 3]>::u();
        let mut x_6587: i64 = 0;
        let mut g_6588: f64 = f64::NAN;
        let mut m_6589: f64 = f64::NAN;
        i_6585 = 0;;
        'l1: while (i_6585 < 6) {
            b_6586 = self.g_BARS_5983.get(i_6585);;
            m_6589 = vg(&self.g_BARM_6081, i_6585);;
            g_6588 = s_6584.bar_.r().get(i_6585);;
            x_6587 = 0;;
            'l2: while (x_6587 < 8) {
                self.f_mp_929_5((b_6586[0] + (x_6587 as f64)), b_6586[1], m_6589, 1);
                self.f_mp_929_2((b_6586[0] + (x_6587 as f64)), (b_6586[1] + 1.0), m_6589, 0.7);
                self.f_mp_929_2((b_6586[0] + (x_6587 as f64)), (b_6586[1] + 2.0), m_6589, 0.35);
                if (g_6588 > 0.02) {
                    self.f_dot_885_5((b_6586[0] + (x_6587 as f64)), b_6586[1], &self.f_mx_886(&self.g_MAT_5998.getf(m_6589), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.75), g_6588);
                    self.f_dot_885_5((b_6586[0] + (x_6587 as f64)), (b_6586[1] + 1.0), &self.f_mx_886(&self.g_MAT_5998.getf(m_6589), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3), g_6588);
                }
                x_6587 = x_6587 + 1;
            }
            if (g_6588 > 0.02) {
                self.f_glow_887_5((b_6586[0] + 3.5), b_6586[1], 7, &self.g_MAT_5998.getf(m_6589), (g_6588 * (0.25 + (0.45 * (l_g_HW_5956.get(1) + l_g_HW_5956.get(2))))));
            }
            i_6585 = i_6585 + 1;
        }
    }

    fn f_mp_929_6(&self, x_6394: f64, y_6395: i64, m_6396: i64, l_6397: f64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: f64 = f64::NAN;
        let mut q_6399: i64 = 0;
        x_6394 = (x_6394 + (self.g_OX_5966.get() as f64));;
        if ((((x_6394 < 0.0) || (x_6394 >= 128.0)) || (y_6395 < 0)) || (y_6395 >= 64)) {
            return;
        }
        i_6398 = ((((y_6395 * 128) as f64) + x_6394) * 3.0);
        q_6399 = (((m_6396 * 12) + (if (l_6397 < 0.0) { 0 } else { (if (l_6397 > 1.0) { (12 - 1) } else { (i32f(((l_6397 * ((12 - 1) as f64)) + 0.5)) | i32i(0)) }) })) * 3);
        l_g_fb_5.setf(i_6398, l_g_LUT_6040.get(q_6399));;
        l_g_fb_5.setf((i_6398 + 1.0), l_g_LUT_6040.get((q_6399 + 1)));;
        l_g_fb_5.setf((i_6398 + 2.0), l_g_LUT_6040.get((q_6399 + 2)));;
    }

    fn f_seesaw_956(&self, s_6590: &R<S6>) {
        let mut x_6591: i64 = 0;
        let mut y_6592: i64 = 0;
        x_6591 = (-8);;
        'l1: while (x_6591 <= 8) {
            y_6592 = i64f(m::round(((self.g_SEE_5984[1] + (((s_6590.see_.get() * (x_6591 as f64)) / 8.0) * 1.6)) + 0.4)));;
            self.f_mp_929_6((self.g_SEE_5984[0] + (x_6591 as f64)), y_6592, 6, 0.98);
            self.f_mp_929_6((self.g_SEE_5984[0] + (x_6591 as f64)), (y_6592 + 1), 6, 0.4);
            x_6591 = x_6591 + 1;
        }
    }

    fn f_glow_887_6(&self, cx_6174: f64, cy_6175: f64, r_6176: i64, c_6177: [f64; 3], a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: f64 = f64::NAN;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: f64 = f64::NAN;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + (self.g_OX_5966.get() as f64));;
        x0_6182 = 0.max(i64f(m::ceil((cx_6174 - (r_6176 as f64)))));
        x1_6183 = m::min(((128 - 1) as f64), (cx_6174 + (r_6176 as f64)));
        y0_6184 = 0.max(i64f(m::ceil((cy_6175 - (r_6176 as f64)))));
        y1_6185 = m::min(((64 - 1) as f64), (cy_6175 + (r_6176 as f64)));
        y_6180 = y0_6184;;
        'l1: while ((y_6180 as f64) <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while ((x_6179 as f64) <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 as f64) - cx_6174) * ((x_6179 as f64) - cx_6174)) + (((y_6180 as f64) - cy_6175) * ((y_6180 as f64) - cy_6175)))) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177[0] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177[1] * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177[2] * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_ell_638_1(&self, cx_4295: f64, cy_4296: f64, rx_4297: f64, ry_4298: f64, col_4299: &Arr<f64>, a_4300: i64) {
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
        let mut col_2_8277: Arr<f64> = <Arr<f64>>::u();
        let mut a_2_8278: i64 = 0;
        a_2_8278 = (if false { 1 } else { a_4300 });;
        col_2_8277 = self.f_C_1(&col_4299);;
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
                    self.f_px_617(x_4302, y_4303, &col_2_8277, (if (d_4310 >= 1.0) { (a_2_8278 as f64) } else { (d_4310 * (a_2_8278 as f64)) }));
                }
                x_4302 = x_4302 + 1;
            }
            y_4303 = y_4303 + 1;
        }
    }

    fn f_dot_885_8(&self, x_6167: f64, y_6168: f64, c_6169: [f64; 3], a_6170: i64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = i64f(m::round(y_6168));;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0)) {
            return;
        }
        self.f_bl_884_3((((y_2_9021 * 128) + x_2_9020) * 3), c_6169[0], c_6169[1], c_6169[2], (if (a_6170 > 1) { 1 } else { a_6170 }));
    }

    fn f_lampBalls_966(&self, s_6673: &R<S6>) {
        let l_g_AMB_6041 = self.g_AMB_6041.sl();
        let l_g_KEY_6042 = self.g_KEY_6042.sl();
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut i_6674: i64 = 0;
        let mut x_6675: f64 = f64::NAN;
        let mut y_6676: f64 = f64::NAN;
        let mut l_6677: f64 = f64::NAN;
        let mut c_6678: Arr<f64> = <Arr<f64>>::u();
        l_6677 = s_6673.lamp_.get();
        i_6674 = 0;;
        'l1: while (i_6674 < 4) {
            'c1: {
                if (i_6674 == 2) {
                    break 'c1;
                }
                x_6675 = self.g_LMP_6091.at(i_6674)[0];;
                y_6676 = self.g_LMP_6091.at(i_6674)[1];;
                c_6678 = self.f_mx_886(&Arr::<f64>::of(vec![(210.0 * (l_g_AMB_6041.get(0) + (l_g_KEY_6042.get(0) * 0.4))), (225.0 * (l_g_AMB_6041.get(1) + (l_g_KEY_6042.get(1) * 0.4))), (235.0 * (l_g_AMB_6041.get(2) + (l_g_KEY_6042.get(2) * 0.4)))]), &Arr::<f64>::of(vec![255.0, 226.0, 150.0]), l_6677);
                if (l_6677 > 0.02) {
                    self.f_glow_887_6(x_6675, y_6676, 12, [255.0, 170.0, 80.0], (l_6677 * (0.35 + (0.35 * l_g_HW_5956.get(2)))));
                }
                self.f_ell_638_1((x_6675 + (self.g_OX_5966.get() as f64)), y_6676, 2.2, 2.2, &c_6678, 1);
                self.f_dot_885_8((x_6675 - 1.0), (y_6676 - 1.0), [255.0, 255.0, 255.0], 1);
            }
            i_6674 = i_6674 + 1;
        }
    }

    fn f_icicles_979(&self, s_6756: &R<S6>) {
        let mut a_6757: f64 = f64::NAN;
        let mut i_6758: i64 = 0;
        let mut j_6759: i64 = 0;
        let mut n_6760: f64 = f64::NAN;
        a_6757 = self.f_clamp_2_0(s_6756.L_.r().d[6].get(), 0, 1);
        if (a_6757 < 0.05) {
            return;
        }
        i_6758 = 0;;
        'l1: while (i_6758 < self.g_ICX_6100.len()) {
            'c1: {
                if (self.g_ICX_6100.get((i_6758 + 1)) > 60.0) {
                    break 'c1;
                }
                n_6760 = (self.g_ICX_6100.get((i_6758 + 2)) * a_6757);;
                j_6759 = 0;;
                'l2: while ((j_6759 as f64) < n_6760) {
                    self.f_dot_885_5(self.g_ICX_6100.get(i_6758), (self.g_ICX_6100.get((i_6758 + 1)) + (j_6759 as f64)), &self.g_ICC_6103.get((if ((j_6759 as f64) > (n_6760 - 1.4)) { 1 } else { 0 })), m::min(1.0, (n_6760 - (j_6759 as f64))));
                    j_6759 = j_6759 + 1;
                }
            }
            i_6758 = (i_6758 + 3);;
        }
    }

    fn f_heap_974_1(&self, x_6719: f64, y_6720: f64, h_6721: f64, c_6722: &Arr<f64>, b_6723: &Arr<f64>) {
        let mut k_6724: i64 = 0;
        k_6724 = 0;
        'l1: while ((k_6724 as f64) < h_6721) {
            self.f_dot_885_5(x_6719, (y_6720 - (k_6724 as f64)), &(if (k_6724 != 0) { c_6722.clone() } else { b_6723.clone() }), (h_6721 - (k_6724 as f64)));
            k_6724 = k_6724 + 1;
        }
    }

    fn f_snowRails_977(&self, s_6734: &R<S6>) {
        let mut P_6735: R<S10> = <R<S10>>::u();
        let mut dt_6736: f64 = f64::NAN;
        let mut i_6737: i64 = 0;
        let mut j_6738: i64 = 0;
        let mut m_6739: R<S11> = <R<S11>>::u();
        let mut h_6740: f64 = f64::NAN;
        let mut a_6741: f64 = f64::NAN;
        let mut n_6742: f64 = f64::NAN;
        let mut c_6743: Arr<f64> = <Arr<f64>>::u();
        let mut b_6744: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9267: i64 = 0;
        let mut i_3_9268: i64 = 0;
        let mut i_4_9269: i64 = 0;
        let mut i_5_9270: i64 = 0;
        let mut i_6_9271: i64 = 0;
        let mut i_7_9272: i64 = 0;
        let mut h_3_9274: f64 = f64::NAN;
        let mut j_2_9275: i64 = 0;
        P_6735 = s_6734.L_.get();
        dt_6736 = s_6734.dt_.get();
        a_6741 = m::max(P_6735.d[0].get(), (P_6735.d[6].get() * 0.6));
        n_6742 = (1.2 * a_6741);
        c_6743 = self.g_SNC_6102.get(0);
        b_6744 = self.g_SNC_6102.get(1);
        if (a_6741 < 0.02) {
            if (s_6734.sn_.r().get(0) > 0.0) {
                let _ = s_6734.sn_.r().fill(0.0, f64::NAN, f64::NAN);
            }
            return;
        }
        i_6737 = 0;;
        'l1: while (i_6737 < 112) {
            h_6740 = s_6734.sn_.r().get(i_6737);;
            { let t0 = s_6734.sn_.get(); let t1 = i_6737; let t2 = (h_6740 + self.f_clamp_2_1((a_6741 - h_6740), ((-dt_6736) * 0.2), (dt_6736 * (0.03 + (0.1 * P_6735.d[14].get()))))); t0.set(t1, t2); };
            i_6737 = i_6737 + 1;
        }
        j_6738 = 0;;
        'l2: while (j_6738 < s_6734.m_.r().len()) {
            'c2: {
                m_6739 = s_6734.m_.r().get(j_6738);;
                if tr(m_6739.md_.get()) {
                    break 'c2;
                }
                i_2_9267 = 0;;
                'l3: while (i_2_9267 < 112) {
                    if ((m::abs((self.g_CX_6003.get(i_2_9267) - m_6739.x_.get())) < m_6739.r_.get()) && (m::abs(((self.g_CY_6004.get(i_2_9267) - m_6739.y_.get()) - m_6739.r_.get())) < (if (self.g_CZ_6006.get(i_2_9267) == 6.0) { 1.3 } else { 2.5 }))) {
                        s_6734.sn_.r().set(i_2_9267, m::max(0.0, (s_6734.sn_.r().get(i_2_9267) - (dt_6736 * 9.0))));;
                    }
                    i_2_9267 = i_2_9267 + 1;
                }
            }
            j_6738 = j_6738 + 1;
        }
        i_3_9268 = 0;;
        'l4: while (i_3_9268 < 112) {
            self.f_heap_974_1(self.g_CX_6003.get(i_3_9268), (self.g_CY_6004.get(i_3_9268) - 1.0), (n_6742 + (1.1 * s_6734.sn_.r().get(i_3_9268))), &c_6743, &c_6743);
            i_3_9268 = i_3_9268 + 1;
        }
        i_4_9269 = (-8);;
        'l5: while (i_4_9269 < 9) {
            self.f_heap_974_0((64 + i_4_9269), i64f(m::round((27.0 - m::sqrt(((94 - (i_4_9269 * i_4_9269)) as f64))))), (P_6735.d[0].get() * (3.6 - (((i_4_9269 * i_4_9269) as f64) * 0.035))), &c_6743, &b_6744);
            i_4_9269 = i_4_9269 + 1;
        }
        j_2_9275 = 0;;
        'l6: while (j_2_9275 < 3) {
            i_5_9270 = (-1);;
            'l7: while (i_5_9270 < 3) {
                self.f_heap_974_1((self.g_GLB_6104.at(j_2_9275)[0] + (i_5_9270 as f64)), (self.g_GLB_6104.at(j_2_9275)[1] + ((if ((i_5_9270 < 0) || (i_5_9270 > 1)) { 1 } else { 0 }) as f64)), (P_6735.d[0].get() * 3.0), &c_6743, &b_6744);
                i_5_9270 = i_5_9270 + 1;
            }
            j_2_9275 = j_2_9275 + 1;
        }
        i_6_9271 = 0;;
        'l8: while (i_6_9271 < 4) {
            self.f_heap_974_0((2 + i_6_9271), 35, (P_6735.d[0].get() * 2.6), &c_6743, &b_6744);
            i_6_9271 = i_6_9271 + 1;
        }
        i_7_9272 = 0;;
        'l9: while (i_7_9272 < 29) {
            h_3_9274 = (((i_7_9272 - 14) as f64) / 14.5);;
            self.f_heap_974_0(((37 - 14) + i_7_9272), i64f(m::round((22.0 - (3.1 * m::sqrt((1.0 - (h_3_9274 * h_3_9274))))))), (P_6735.d[0].get() * (3.4 - (h_3_9274 * h_3_9274))), &c_6743, &b_6744);
            i_7_9272 = i_7_9272 + 1;
        }
    }

    fn f_mp_929_7(&self, x_6394: f64, y_6395: f64, m_6396: i64, l_6397: i64) {
        let l_g_LUT_6040 = self.g_LUT_6040.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut x_6394 = x_6394;
        let mut i_6398: f64 = f64::NAN;
        let mut q_6399: i64 = 0;
        x_6394 = (x_6394 + (self.g_OX_5966.get() as f64));;
        if ((((x_6394 < 0.0) || (x_6394 >= 128.0)) || (y_6395 < 0.0)) || (y_6395 >= 64.0)) {
            return;
        }
        i_6398 = (((y_6395 * 128.0) + x_6394) * 3.0);
        q_6399 = (((m_6396 * 12) + (if (l_6397 < 0) { 0 } else { (if (l_6397 > 1) { (12 - 1) } else { (i32f((((l_6397 * (12 - 1)) as f64) + 0.5)) | i32i(0)) }) })) * 3);
        l_g_fb_5.setf(i_6398, l_g_LUT_6040.get(q_6399));;
        l_g_fb_5.setf((i_6398 + 1.0), l_g_LUT_6040.get((q_6399 + 1)));;
        l_g_fb_5.setf((i_6398 + 2.0), l_g_LUT_6040.get((q_6399 + 2)));;
    }

    fn f_lips_963(&self, s_6665: &R<S6>) {
        let mut i_6666: i64 = 0;
        let mut x_6667: i64 = 0;
        let mut y_6668: i64 = 0;
        i_6666 = 0;;
        'l1: while (i_6666 < 112) {
            if ((self.g_CZ_6006.get(i_6666) == 5.0) || ((self.g_CZ_6006.get(i_6666) == 0.0) && (self.g_CX_6003.get(i_6666) > 75.0))) {
                self.f_mp_929_7(self.g_CX_6003.get(i_6666), self.g_CY_6004.get(i_6666), (if tr(self.g_CZ_6006.get(i_6666)) { 5 } else { 2 }), 1);
            }
            i_6666 = i_6666 + 1;
        }
        y_6668 = 52;;
        'l2: while (y_6668 < 58) {
            x_6667 = 79;;
            'l3: while (x_6667 < 97) {
                if (((y_6668 > 52) || (x_6667 < 80)) || (x_6667 > 95)) {
                    self.f_mp_929_0(x_6667, y_6668, 13, (if (y_6668 == 53) { 1.0 } else { (if (y_6668 > 56) { 0.3 } else { 0.62 }) }));
                }
                x_6667 = x_6667 + 1;
            }
            y_6668 = y_6668 + 1;
        }
    }

    fn f_pailDraw_962(&self, s_6651: &R<S6>) {
        let mut t_6652: f64 = f64::NAN;
        let mut a_6653: f64 = f64::NAN;
        let mut co_6654: f64 = f64::NAN;
        let mut si_6655: f64 = f64::NAN;
        let mut x_6656: i64 = 0;
        let mut y_6657: i64 = 0;
        let mut u_6658: f64 = f64::NAN;
        let mut v_6659: f64 = f64::NAN;
        let mut m_6660: i64 = 0;
        let mut px1_6661: i64 = 0;
        let mut py_6662: i64 = 0;
        let mut P_6663: R<S10> = <R<S10>>::u();
        let mut w_6664: f64 = f64::NAN;
        let mut x_3_9236: i64 = 0;
        let mut w_3_9240: f64 = f64::NAN;
        t_6652 = self.f_smooth01_150_0(s_6651.bt_.get(), 0, 1);
        a_6653 = ((-t_6652) * 1.95);
        co_6654 = m::cos(a_6653);
        si_6655 = m::sin(a_6653);
        m_6660 = 14;
        px1_6661 = (80 + 4);
        py_6662 = (25 - 5);
        P_6663 = s_6651.L_.get();
        self.f_ml_930(77.0, 28.0, 85.0, 28.0, 1, 0.9);
        self.f_ml_930(77.0, 29.0, 85.0, 29.0, 1, 0.4);
        self.f_ml_930(85.0, 20.0, 85.0, 27.0, 1, 0.8);
        y_6657 = (25 - 14);;
        'l1: while (y_6657 < (25 + 6)) {
            x_6656 = (80 - 5);;
            'l2: while (x_6656 < (80 + 16)) {
                'c2: {
                    u_6658 = (((((px1_6661 - x_6656) as f64) - 0.5) * co_6654) + ((((y_6657 as f64) + 0.5) - (py_6662 as f64)) * si_6655));;
                    v_6659 = (((-((((px1_6661 - x_6656) as f64) - 0.5))) * si_6655) + ((((y_6657 as f64) + 0.5) - (py_6662 as f64)) * co_6654));;
                    if ((v_6659 < 0.0) || (v_6659 > 7.2)) {
                        break 'c2;
                    }
                    w_6664 = (7.6 - (v_6659 * 0.16));;
                    if ((u_6658 < ((v_6659 * 0.16) - 0.3)) || (u_6658 > w_6664)) {
                        break 'c2;
                    }
                    w_3_9240 = (7.6 - u_6658);;
                    self.f_mp_929_0(x_6656, y_6657, m_6660, (if (v_6659 < 1.1) { 1.0 } else { (if (w_3_9240 < 2.2) { 0.85 } else { (if (w_3_9240 < 5.0) { 0.6 } else { 0.3 }) }) }));
                    if ((v_6659 >= 3.0) && (v_6659 < 4.2)) {
                        self.f_mp_929_0(x_6656, y_6657, 8, (0.9 - (w_3_9240 * 0.06)));
                    }
                }
                x_6656 = x_6656 + 1;
            }
            y_6657 = y_6657 + 1;
        }
        if ((P_6663.d[3].get() > 0.1) && (t_6652 < 0.1)) {
            x_3_9236 = 0;;
            'l3: while (x_3_9236 < 6) {
                self.f_dot_885_6(((80 - 2) + x_3_9236), (25 - 5), &self.f_mx_886(&self.g_CUR_5955.get(2), &Arr::<f64>::of(vec![120.0, 200.0, 255.0]), 0.5), m::min(1.0, (P_6663.d[3].get() * 3.0)));
                x_3_9236 = x_3_9236 + 1;
            }
        }
    }

    fn f_hsh_622_1(&self, n_4188: i64) -> f64 {
        let mut n_2_8255: f64 = f64::NAN;
        n_2_8255 = (m::sin((((n_4188 as f64) * 127.1) + 311.7)) * 43758.5453);;
        return (n_2_8255 - (i64f(m::floor(n_2_8255)) as f64));
    }

    fn f_snowFront_978(&self, s_6746: &R<S6>) {
        let mut P_6747: R<S10> = <R<S10>>::u();
        let mut i_6748: i64 = 0;
        let mut j_6749: i64 = 0;
        let mut m_6750: R<S11> = <R<S11>>::u();
        let mut h_6751: f64 = f64::NAN;
        let mut a_6753: f64 = f64::NAN;
        let mut c_6754: Arr<f64> = <Arr<f64>>::u();
        let mut b_6755: Arr<f64> = <Arr<f64>>::u();
        let mut i_2_9277: i64 = 0;
        let mut i_3_9278: i64 = 0;
        let mut i_4_9279: i64 = 0;
        P_6747 = s_6746.L_.get();
        a_6753 = m::max(P_6747.d[0].get(), (P_6747.d[6].get() * 0.6));
        c_6754 = self.g_SNC_6102.get(0);
        b_6755 = self.g_SNC_6102.get(1);
        if (a_6753 < 0.02) {
            return;
        }
        i_6748 = 0;;
        'l1: while (i_6748 < 112) {
            self.f_dot_885_5(self.g_CX_6003.get(i_6748), self.g_CY_6004.get(i_6748), &self.f_mx_886(&self.g_SNC_6102.get(3), &b_6755, self.f_smooth01_150_3((s_6746.sn_.r().get(i_6748) / a_6753), 0.25, 0.85)), m::min(1.0, (a_6753 * 1.4)));
            i_6748 = i_6748 + 1;
        }
        i_2_9277 = 0;;
        'l2: while (i_2_9277 < 29) {
            h_6751 = (((i_2_9277 - 14) as f64) / 14.5);;
            self.f_heap_974_0(((37 - 14) + i_2_9277), i64f(m::round((22.0 + (3.1 * m::sqrt((1.0 - (h_6751 * h_6751))))))), (P_6747.d[0].get() * 2.0), &c_6754, &b_6755);
            i_2_9277 = i_2_9277 + 1;
        }
        j_6749 = 0;;
        'l3: while (j_6749 < s_6746.m_.r().len()) {
            'c3: {
                m_6750 = s_6746.m_.r().get(j_6749);;
                if (tr(m_6750.md_.get()) || ((m_6750.z_.get() != 0.0) && (m_6750.z_.get() != 5.0))) {
                    break 'c3;
                }
                i_3_9278 = 0;;
                'l4: while (i_3_9278 < 3) {
                    if (self.f_hsh_622_1(((i_3_9278 + (i64f(m::floor((s_6746.t_.get() * 7.0))) * 3)) + (j_6749 * 11))) < (P_6747.d[0].get() * 0.8)) {
                        self.f_dot_885_5((((m_6750.x_.get() - m_6750.r_.get()) - 0.5) - ((i_3_9278 as f64) * 0.8)), (((m_6750.y_.get() + m_6750.r_.get()) - 1.0) - (2.5 * self.f_hsh_622_1((((i_3_9278 * 7) + i64f(m::floor((s_6746.t_.get() * 7.0)))) + j_6749)))), &c_6754, 0.9);
                    }
                    i_3_9278 = i_3_9278 + 1;
                }
            }
            j_6749 = j_6749 + 1;
        }
        if (s_6746.bt_.get() < 0.1) {
            i_4_9279 = 0;;
            'l5: while (i_4_9279 < 8) {
                self.f_heap_974_0(((80 - 4) + i_4_9279), (25 - 5), ((P_6747.d[0].get() * 2.4) * (1.0 - (s_6746.bt_.get() * 10.0))), &c_6754, &b_6755);
                i_4_9279 = i_4_9279 + 1;
            }
        }
    }

    fn f_run_957_1(&self, s_6593: &R<S6>, x_6594: i64) -> f64 {
        let mut d_6595: f64 = f64::NAN;
        if !(s_6593.fr_.get() < 1.3) {
            return 0.0;
        }
        d_6595 = ((((x_6594 + 14) as f64) - (s_6593.fr_.get() * 130.0)) / 11.0);
        return (if ((d_6595 > 2.0) || (d_6595 < -2.0)) { 0.0 } else { (s_6593.fk_.get() * m::exp(((-d_6595) * d_6595))) });
    }

    fn f_bl_884_4(&self, i_6162: i64, r_6163: i64, g_6164: i64, b_6165: i64, a_6166: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        { let t0 = i_6162; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) + (((r_6163 - l_g_fb_5.geti(i_6162)) as f64) * a_6166)); l_g_fb_5.set(t0, t2);  };
        { let t3 = (i_6162 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) + (((g_6164 - l_g_fb_5.geti((i_6162 + 1))) as f64) * a_6166)); l_g_fb_5.set(t3, t5);  };
        { let t6 = (i_6162 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) + (((b_6165 - l_g_fb_5.geti((i_6162 + 2))) as f64) * a_6166)); l_g_fb_5.set(t6, t8);  };
    }

    fn f_sheen_958(&self, s_6596: &R<S6>) {
        let l_g_FU_6000 = self.g_FU_6000.sl();
        let l_g_MT_5993 = self.g_MT_5993.sl();
        let mut x_6597: i64 = 0;
        let mut y_6598: i64 = 0;
        let mut p_6599: i64 = 0;
        let mut a_6600: f64 = f64::NAN;
        if !(s_6596.fr_.get() < 1.3) {
            return;
        }
        x_6597 = 0;;
        'l1: while (x_6597 < 128) {
            'c1: {
                a_6600 = self.f_run_957_1(&s_6596, x_6597);;
                if (a_6600 < 0.03) {
                    break 'c1;
                }
                y_6598 = 0;;
                'l2: while (y_6598 < 56) {
                    p_6599 = ((y_6598 * 128) + x_6597);;
                    if (l_g_FU_6000.geti(p_6599) != 0) {
                        self.f_bl_884_4((p_6599 * 3), 255, 252, 255, (a_6600 * 0.85));
                    } else {
                        if ((l_g_MT_5993.geti(p_6599) == 3) || (l_g_MT_5993.geti(p_6599) == 5)) {
                            self.f_bl_884_4((p_6599 * 3), 255, 250, 235, (a_6600 * 0.6));
                        }
                    }
                    y_6598 = y_6598 + 1;
                }
            }
            x_6597 = x_6597 + 1;
        }
    }

    fn f_gutters_980(&self, s_6761: &R<S6>) {
        let mut P_6762: R<S10> = <R<S10>>::u();
        let mut f_6763: f64 = f64::NAN;
        let mut i_6764: i64 = 0;
        let mut j_6765: i64 = 0;
        let mut c_6766: Arr<f64> = <Arr<f64>>::u();
        let mut hi_6767: Arr<f64> = <Arr<f64>>::u();
        let mut u_6768: f64 = f64::NAN;
        let mut q_6769: f64 = f64::NAN;
        let mut a_6770: f64 = f64::NAN;
        let mut x_6771: i64 = 0;
        let mut y_6772: f64 = f64::NAN;
        let mut a_2_9284: f64 = f64::NAN;
        let mut i_2_9285: i64 = 0;
        let mut i_3_9286: i64 = 0;
        let mut q_3_9288: [f64; 4] = <[f64; 4]>::u();
        let mut q_4_9289: R<S11> = <R<S11>>::u();
        let mut u_2_9290: f64 = f64::NAN;
        let mut u_4_9292: f64 = f64::NAN;
        let mut u_5_9293: f64 = f64::NAN;
        let mut u_6_9294: f64 = f64::NAN;
        let mut u_7_9295: f64 = f64::NAN;
        P_6762 = s_6761.L_.get();
        f_6763 = P_6762.d[3].get();
        c_6766 = self.f_mx_886(&self.f_mx_886(&self.g_CUR_5955.get(2), &Arr::<f64>::of(vec![96.0, 186.0, 255.0]), 0.5), &self.g_CUR_5955.get(8), 0.1);
        hi_6767 = self.f_mx_886(&self.f_white_973(&s_6761), &c_6766, 0.12);
        if (f_6763 < 0.02) {
            return;
        }
        a_6770 = m::min(1.0, (f_6763 * 2.4));;
        i_6764 = 0;;
        'l1: while (i_6764 < 112) {
            q_6769 = (if (self.g_CZ_6006.get(i_6764) == 6.0) { ((self.g_CX_6003.get(i_6764) * 0.7) - (s_6761.t_.get() * 9.0)) } else { (if (self.g_CZ_6006.get(i_6764) == 8.0) { ((self.g_CX_6003.get(i_6764) * 0.6) - (s_6761.t_.get() * 10.0)) } else { (((-self.g_CX_6003.get(i_6764)) * 0.5) - (s_6761.t_.get() * (8.0 + (6.0 * f_6763)))) }) });;
            u_6768 = self.f_wrap_936_0(q_6769, 6);;
            self.f_dot_885_5(self.g_CX_6003.get(i_6764), self.g_CY_6004.get(i_6764), &(if (u_6768 < 1.3) { hi_6767.clone() } else { c_6766.clone() }), (a_6770 * (if (u_6768 < 1.3) { 0.95 } else { 0.8 })));
            if (f_6763 > 0.5) {
                u_2_9290 = self.f_wrap_936_0(((q_6769 * 0.7) + 2.0), 5);;
                self.f_dot_885_5(self.g_CX_6003.get(i_6764), (self.g_CY_6004.get(i_6764) - 1.0), &(if (u_2_9290 < 1.0) { hi_6767.clone() } else { c_6766.clone() }), (self.f_clamp_2_0(((f_6763 * 2.0) - 1.0), 0, 1) * (if (self.g_CZ_6006.get(i_6764) == 6.0) { (if (u_2_9290 < 1.6) { 0.8 } else { 0.0 }) } else { 0.75 })));
            }
            i_6764 = i_6764 + 1;
        }
        i_2_9285 = 0;;
        'l2: while (i_2_9285 < self.g_FALLS_6110.len()) {
            'c2: {
                q_3_9288 = self.g_FALLS_6110.get(i_2_9285);;
                a_2_9284 = self.f_clamp_2_0(((f_6763 - q_3_9288[3]) * 5.0), 0, 1);;
                if (a_2_9284 < 0.02) {
                    break 'c2;
                }
                y_6772 = q_3_9288[1];;
                'l3: while (y_6772 <= q_3_9288[2]) {
                    'c3: {
                        u_4_9292 = self.f_wrap_936_0(((((y_6772 * 0.9) - (s_6761.t_.get() * 13.0)) - ((y_6772 - q_3_9288[1]) * 0.04)) + ((i_2_9285 as f64) * 2.7)), 5);;
                        if (u_4_9292 > (if (f_6763 > 0.6) { 3.9 } else { 2.6 })) {
                            break 'c3;
                        }
                        self.f_dot_885_5((q_3_9288[0] + (((if (((y_6772 - q_3_9288[1]) > 9.0) && ((i32i(i_2_9285) & i32i(1)) != 0)) { 1 } else { 0 }) * 0) as f64)), y_6772, &(if (u_4_9292 < 1.2) { hi_6767.clone() } else { c_6766.clone() }), (a_2_9284 * 0.92));
                    }
                    y_6772 = y_6772 + 1.0;
                }
                u_5_9293 = self.f_wrap_936_0(((s_6761.t_.get() * 3.0) + ((i_2_9285 as f64) * 0.37)), 1);;
                if (q_3_9288[2] > 32.0) {
                    self.f_dot_885_5(((q_3_9288[0] - 1.0) - (u_5_9293 * 2.4)), ((q_3_9288[2] - (((2.5 * u_5_9293) * (1.0 - u_5_9293)) * 4.0)) + 1.0), &hi_6767, (a_2_9284 * (1.0 - u_5_9293)));
                    u_6_9294 = self.f_wrap_936_0((u_5_9293 + 0.5), 1);;
                    self.f_dot_885_5(((q_3_9288[0] + 1.0) + (u_6_9294 * 2.4)), ((q_3_9288[2] - (((2.2 * u_6_9294) * (1.0 - u_6_9294)) * 4.0)) + 1.0), &hi_6767, (a_2_9284 * (1.0 - u_6_9294)));
                }
            }
            i_2_9285 = i_2_9285 + 1;
        }
        if (f_6763 > 0.25) {
            i_3_9286 = 0;;
            'l4: while (i_3_9286 < s_6761.m_.r().len()) {
                'c4: {
                    q_4_9289 = s_6761.m_.r().get(i_3_9286);;
                    if (((tr(q_4_9289.md_.get()) || (q_4_9289.z_.get() == 3.0)) || (q_4_9289.z_.get() == 4.0)) || (q_4_9289.z_.get() == 1.0)) {
                        break 'c4;
                    }
                    x_6771 = (if (q_4_9289.z_.get() > 5.0) { 1 } else { (-1) });;
                    j_6765 = 0;;
                    'l5: while (j_6765 < 3) {
                        u_7_9295 = self.f_wrap_936_0((((s_6761.t_.get() * 4.0) + ((j_6765 as f64) * 0.33)) + ((i_3_9286 as f64) * 0.21)), 1);;
                        self.f_dot_885_5((q_4_9289.x_.get() + ((x_6771 as f64) * (q_4_9289.r_.get() + (u_7_9295 * 2.6)))), ((((q_4_9289.y_.get() + q_4_9289.r_.get()) - 1.0) - (((9.0 * u_7_9295) * (1.0 - u_7_9295)) * f_6763)) - ((j_6765 as f64) * 0.4)), &hi_6767, ((1.0 - u_7_9295) * m::min(1.0, (f_6763 * 1.6))));
                        j_6765 = j_6765 + 1;
                    }
                }
                i_3_9286 = i_3_9286 + 1;
            }
        }
    }

    fn f_dew_989(&self, s_6849: &R<S6>) {
        let mut a_6850: f64 = f64::NAN;
        let mut i_6851: i64 = 0;
        let mut u_6852: f64 = f64::NAN;
        let mut x_6853: f64 = f64::NAN;
        let mut y_6854: f64 = f64::NAN;
        let mut c_6855: Arr<f64> = <Arr<f64>>::u();
        let mut u_2_9345: f64 = f64::NAN;
        a_6850 = self.f_clamp_2_0((((s_6849.L_.r().d[9].get() * 1.3) - 0.3) + (s_6849.L_.r().d[2].get() * 0.5)), 0, 1);
        c_6855 = self.f_mx_886(&self.f_white_973(&s_6849), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.5);
        if (a_6850 < 0.05) {
            return;
        }
        i_6851 = 0;;
        'l1: while (i_6851 < 112) {
            x_6853 = self.g_CX_6003.get(i_6851);;
            y_6854 = (self.g_CY_6004.get(i_6851) + ((if (self.g_CZ_6006.get(i_6851) == 6.0) { 5 } else { 3 }) as f64));;
            u_6852 = self.f_wrap_936_0(((s_6849.t_.get() * 0.16) + self.f_hsh_622_0(((i_6851 as f64) * 3.3))), 1);;
            if (u_6852 < 0.8) {
                if (u_6852 > 0.15) {
                    self.f_dot_885_5(x_6853, y_6854, &c_6855, (a_6850 * m::min(1.0, ((u_6852 - 0.15) * 4.0))));
                }
            } else {
                u_2_9345 = ((u_6852 - 0.8) * 5.0);;
                self.f_dot_885_5(x_6853, (y_6854 + ((u_2_9345 * u_2_9345) * 16.0)), &c_6855, (a_6850 * ((if ((y_6854 + ((u_2_9345 * u_2_9345) * 16.0)) < 60.0) { 1 } else { 0 }) as f64)));
            }
            i_6851 = (i_6851 + 4);;
        }
    }

    fn f_sway_992(&self, v_6862: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let l_g_BGC_6124 = self.g_BGC_6124.sl();
        let l_g_RWD_6125 = self.g_RWD_6125.sl();
        let mut n_6863: i64 = 0;
        let mut f_6864: f64 = f64::NAN;
        let mut y_6865: i64 = 0;
        let mut x_6866: i64 = 0;
        let mut i_6867: i64 = 0;
        let mut a_6868: i64 = 0;
        let mut d_6869: i64 = 0;
        let mut d_2_9348: f64 = f64::NAN;
        let mut x_2_9350: i64 = 0;
        n_6863 = i64f(m::floor(v_6862));
        f_6864 = (v_6862 - (n_6863 as f64));
        a_6868 = (6 - (n_6863 * 3));
        y_6865 = 0;;
        'l1: while (y_6865 < 60) {
            'c1: {
                i_6867 = ((y_6865 * 128) * 3);;
                d_6869 = 0;;
                x_6866 = 0;;
                'l2: while (x_6866 < (128 * 3)) {
                    l_g_RWD_6125.seti((x_6866 + 6), (l_g_fb_5.geti((i_6867 + x_6866)) - l_g_BGC_6124.geti((i_6867 + x_6866))));;
                    if tr(l_g_RWD_6125.get((x_6866 + 6))) {
                        d_6869 = 1;;
                    }
                    x_6866 = x_6866 + 1;
                }
                if !(d_6869 != 0) {
                    break 'c1;
                }
                x_2_9350 = 0;;
                'l3: while (x_2_9350 < (128 * 3)) {
                    d_2_9348 = (((l_g_BGC_6124.geti((i_6867 + x_2_9350)) as f64) + ((1.0 - f_6864) * { let t0 = l_g_RWD_6125.get((x_2_9350 + a_6868)); if tr(t0) { t0 } else { 0.0 } })) + (f_6864 * { let t1 = l_g_RWD_6125.get(((x_2_9350 + a_6868) - 3)); if tr(t1) { t1 } else { 0.0 } }));;
                    l_g_fb_5.set((i_6867 + x_2_9350), (if (d_2_9348 < 0.0) { 0.0 } else { (if (d_2_9348 > 255.0) { 255.0 } else { d_2_9348 }) }));;
                    x_2_9350 = x_2_9350 + 1;
                }
            }
            y_6865 = y_6865 + 1;
        }
    }

    fn f_dot_885_9(&self, x_6167: f64, y_6168: i64, c_6169: [f64; 3], a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169[0], c_6169[1], c_6169[2], (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_dot_885_10(&self, x_6167: f64, y_6168: i64, c_6169: &Arr<f64>, a_6170: f64) {
        let mut x_2_9020: i64 = 0;
        let mut y_2_9021: i64 = 0;
        x_2_9020 = (i64f(m::round(x_6167)) + self.g_OX_5966.get());;
        y_2_9021 = y_6168;;
        if (((((x_2_9020 < 0) || (x_2_9020 >= 128)) || (y_2_9021 < 0)) || (y_2_9021 >= 64)) || (a_6170 <= 0.0)) {
            return;
        }
        self.f_bl_884_0((((y_2_9021 * 128) + x_2_9020) * 3), c_6169.get(0), c_6169.get(1), c_6169.get(2), (if (a_6170 > 1.0) { 1.0 } else { a_6170 }));
    }

    fn f_wetTable_981(&self, s_6773: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut P_6774: R<S10> = <R<S10>>::u();
        let mut a_6775: f64 = f64::NAN;
        let mut x_6776: i64 = 0;
        let mut y_6777: i64 = 0;
        let mut i_6778: i64 = 0;
        let mut j_6779: i64 = 0;
        let mut u_6780: f64 = f64::NAN;
        let mut c_6781: Arr<f64> = <Arr<f64>>::u();
        let mut q_6782: f64 = f64::NAN;
        let mut hi_6783: Arr<f64> = <Arr<f64>>::u();
        let mut y_2_9299: i64 = 0;
        let mut y_3_9300: i64 = 0;
        let mut x_3_9302: f64 = f64::NAN;
        let mut x_4_9303: f64 = f64::NAN;
        let mut i_3_9305: i64 = 0;
        let mut i_4_9306: i64 = 0;
        let mut j_3_9308: i64 = 0;
        let mut j_4_9309: f64 = f64::NAN;
        let mut q_3_9311: i64 = 0;
        P_6774 = s_6773.L_.get();
        a_6775 = P_6774.d[15].get();
        c_6781 = self.g_CUR_5955.get(1);
        hi_6783 = self.f_white_973(&s_6773);
        if (a_6775 < 0.02) {
            return;
        }
        y_6777 = 53;;
        'l1: while (y_6777 < 62) {
            x_6776 = 0;;
            'l2: while (x_6776 < 128) {
                i_6778 = (((y_6777 * 128) + x_6776) * 3);;
                j_6779 = (((((105 - y_6777) * 128) + x_6776) + (if (((i32f((((y_6777 * 3) as f64) + (s_6773.t_.get() * 3.0))) & i32i(3)) == 0) && (x_6776 < 126)) { 1 } else { 0 })) * 3);;
                q_6782 = (a_6775 * ((0.2 + (0.32 * P_6774.d[3].get())) + (0.12 * l_g_HW_5956.get(2))));;
                self.f_bl_884_0(i_6778, c_6781.get(0), c_6781.get(1), c_6781.get(2), (q_6782 * 0.4));
                self.f_bl_884_4(i_6778, l_g_fb_5.geti(j_6779), l_g_fb_5.geti((j_6779 + 1)), l_g_fb_5.geti((j_6779 + 2)), (q_6782 * (if (x_6776 < 52) { 0.6 } else { 0.9 })));
                x_6776 = x_6776 + 1;
            }
            y_6777 = y_6777 + 1;
        }
        if (s_6773.lamp_.get() > 0.1) {
            j_3_9308 = 0;;
            'l3: while (j_3_9308 < 4) {
                x_3_9302 = self.g_LMP_6091.at(j_3_9308)[0];;
                y_2_9299 = 53;;
                'l4: while (y_2_9299 < 62) {
                    i_3_9305 = (-1);;
                    'l5: while (i_3_9305 < 2) {
                        self.f_dot_885_9(((x_3_9302 + (i_3_9305 as f64)) + (m::sin((((y_2_9299 as f64) * 2.1) + (s_6773.t_.get() * 2.4))) * 0.8)), y_2_9299, [255.0, 214.0, 130.0], (((a_6775 * s_6773.lamp_.get()) * (0.28 + (0.4 * l_g_HW_5956.get(2)))) * (if (i_3_9305 != 0) { 0.5 } else { 1.0 })));
                        i_3_9305 = i_3_9305 + 1;
                    }
                    y_2_9299 = y_2_9299 + 1;
                }
                j_3_9308 = j_3_9308 + 1;
            }
        }
        if (P_6774.d[2].get() > 0.05) {
            i_4_9306 = 0;;
            'l6: while (i_4_9306 < 26) {
                if (((i_4_9306 as f64) / 26.0) > P_6774.d[2].get()) {
                    break 'l6;
                }
                u_6780 = self.f_wrap_936_0(((s_6773.t_.get() * 1.5) + self.f_hsh_622_0(((i_4_9306 as f64) * 3.1))), 1);;
                q_3_9311 = i64f(m::floor(((s_6773.t_.get() * 1.5) + self.f_hsh_622_0(((i_4_9306 as f64) * 3.1)))));;
                x_4_9303 = (2.0 + (124.0 * self.f_hsh_622_0((((i_4_9306 as f64) * 7.7) + ((q_3_9311 as f64) * 1.3)))));;
                y_3_9300 = (54 + i64f(m::floor((8.0 * self.f_hsh_622_0((((i_4_9306 as f64) * 5.3) + ((q_3_9311 as f64) * 2.1)))))));;
                if (u_6780 < 0.25) {
                    self.f_dot_885_10(x_4_9303, (y_3_9300 - 1), &hi_6783, 0.8);
                } else {
                    j_4_9309 = (1.0 + (u_6780 * 2.6));;
                    self.f_dot_885_10((x_4_9303 - j_4_9309), y_3_9300, &hi_6783, ((1.0 - u_6780) * 0.7));
                    self.f_dot_885_10((x_4_9303 + j_4_9309), y_3_9300, &hi_6783, ((1.0 - u_6780) * 0.7));
                    if (u_6780 < 0.7) {
                        self.f_dot_885_10(x_4_9303, (y_3_9300 + 1), &hi_6783, ((1.0 - u_6780) * 0.5));
                    }
                }
                i_4_9306 = i_4_9306 + 1;
            }
        }
    }

    fn f_domino_969(&self, s_6690: &R<S6>, i_6691: i64) {
        let mut a_6692: f64 = f64::NAN;
        let mut co_6693: f64 = f64::NAN;
        let mut si_6694: f64 = f64::NAN;
        let mut px0_6695: i64 = 0;
        let mut x_6696: i64 = 0;
        let mut y_6697: i64 = 0;
        let mut u_6698: f64 = f64::NAN;
        let mut v_6699: f64 = f64::NAN;
        a_6692 = (self.f_smooth01_150_0(s_6690.dom_.r().get(i_6691), 0, 1) * 1.571);
        co_6693 = m::cos(a_6692);
        si_6694 = m::sin(a_6692);
        px0_6695 = ((60 + (i_6691 * 10)) + 3);
        y_6697 = 53;;
        'l1: while (y_6697 < 62) {
            x_6696 = (px0_6695 - 4);;
            'l2: while (x_6696 < (px0_6695 + 9)) {
                'c2: {
                    u_6698 = (((((x_6696 as f64) + 0.5) - (px0_6695 as f64)) * co_6693) + ((((y_6697 as f64) + 0.5) - 62.0) * si_6694));;
                    v_6699 = (((((x_6696 as f64) + 0.5) - (px0_6695 as f64)) * si_6694) - ((((y_6697 as f64) + 0.5) - 62.0) * co_6693));;
                    if ((((u_6698 > 0.0) || (u_6698 < -3.0)) || (v_6699 < 0.0)) || (v_6699 > 7.6)) {
                        break 'c2;
                    }
                    self.f_mp_929_0(x_6696, y_6697, (if (((((a_6692 < 0.3) && (v_6699 > 3.0)) && (v_6699 < 4.0)) && (u_6698 < -1.0)) && (u_6698 > -2.0)) { 8 } else { (if ((i32i(i_6691) & i32i(1)) != 0) { 11 } else { 7 }) }), (if ((u_6698 < -2.0) || (v_6699 > 7.0)) { 1.0 } else { (if (u_6698 < -1.0) { 0.75 } else { 0.35 }) }));
                }
                x_6696 = x_6696 + 1;
            }
            y_6697 = y_6697 + 1;
        }
    }

    fn f_glow_887_7(&self, cx_6174: f64, cy_6175: i64, r_6176: i64, c_6177: &Arr<f64>, a_6178: f64) {
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut cx_6174 = cx_6174;
        let mut x_6179: i64 = 0;
        let mut y_6180: i64 = 0;
        let mut d_6181: f64 = f64::NAN;
        let mut x0_6182: i64 = 0;
        let mut x1_6183: f64 = f64::NAN;
        let mut y0_6184: i64 = 0;
        let mut y1_6185: i64 = 0;
        let mut i_6186: i64 = 0;
        let mut d_2_9023: f64 = f64::NAN;
        if (a_6178 < 0.01) {
            return;
        }
        cx_6174 = (cx_6174 + (self.g_OX_5966.get() as f64));;
        x0_6182 = 0.max(i64f(m::ceil((cx_6174 - (r_6176 as f64)))));
        x1_6183 = m::min(((128 - 1) as f64), (cx_6174 + (r_6176 as f64)));
        y0_6184 = 0.max((cy_6175 - r_6176));
        y1_6185 = (64 - 1).min((cy_6175 + r_6176));
        y_6180 = y0_6184;;
        'l1: while (y_6180 <= y1_6185) {
            x_6179 = x0_6182;;
            'l2: while ((x_6179 as f64) <= x1_6183) {
                'c2: {
                    d_6181 = (1.0 - (m::sqrt(((((x_6179 as f64) - cx_6174) * ((x_6179 as f64) - cx_6174)) + (((y_6180 - cy_6175) * (y_6180 - cy_6175)) as f64))) / (r_6176 as f64)));;
                    if (d_6181 <= 0.0) {
                        break 'c2;
                    }
                    d_2_9023 = ((d_6181 * d_6181) * a_6178);;
                    i_6186 = (((y_6180 * 128) + x_6179) * 3);;
                    l_g_fb_5.set(i_6186, m::min(255.0, ((l_g_fb_5.geti(i_6186) as f64) + (c_6177.get(0) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 1), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 1)) as f64) + (c_6177.get(1) * d_2_9023))));;
                    l_g_fb_5.set((i_6186 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6186 + 2)) as f64) + (c_6177.get(2) * d_2_9023))));;
                }
                x_6179 = x_6179 + 1;
            }
            y_6180 = y_6180 + 1;
        }
    }

    fn f_front_970(&self, s_6700: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut i_6701: i64 = 0;
        let mut x_6702: i64 = 0;
        let mut c_6703: Arr<f64> = <Arr<f64>>::u();
        let mut e_6704: Arr<f64> = <Arr<f64>>::u();
        let mut hopp_6705: f64 = f64::NAN;
        let mut c_2_9255: Arr<f64> = <Arr<f64>>::u();
        let mut x_2_9256: i64 = 0;
        let mut x_3_9257: f64 = f64::NAN;
        c_6703 = self.g_CUR_5955.get(8);
        c_2_9255 = self.f_mx_886(&c_6703, &self.g_CUR_5955.get(4), 0.42);;
        e_6704 = self.f_mx_886(&self.g_CUR_5955.get(8), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.3);
        x_6702 = 0;;
        'l1: while (x_6702 < 128) {
            self.f_dot_885_4(x_6702, 62, &c_2_9255, 1);
            self.f_dot_885_4(x_6702, 63, &e_6704, 1);
            x_6702 = x_6702 + 1;
        }
        i_6701 = (7 - 1);;
        'l2: while (i_6701 >= 0) {
            self.f_domino_969(&s_6700, i_6701);
            if ((s_6700.L_.r().d[0].get() > 0.02) && (s_6700.dom_.r().get(i_6701) < 0.1)) {
                x_2_9256 = 0;;
                'l3: while (x_2_9256 < 3) {
                    self.f_heap_974_0(((60 + (i_6701 * 10)) + x_2_9256), 54, ((s_6700.L_.r().d[0].get() * 2.6) * (1.0 - (s_6700.dom_.r().get(i_6701) * 10.0))), &self.g_SNC_6102.get(0), &self.g_SNC_6102.get(1));
                    x_2_9256 = x_2_9256 + 1;
                }
            }
            i_6701 = i_6701 - 1;
        }
        if ((s_6700.gx_.get() > -20.0) && (s_6700.gx_.get() < 140.0)) {
            x_3_9257 = s_6700.gx_.get();;
            hopp_6705 = (m::abs(m::sin((x_3_9257 * 0.7))) * (if ((x_3_9257 > 60.0) && (x_3_9257 < 122.0)) { 0.7 } else { 0.0 }));
            if (l_g_HW_5956.get(2) > 0.2) {
                self.f_glow_887_7(x_3_9257, 55, 15, &self.g_GIANT_6012._1_.get(), (l_g_HW_5956.get(2) * 0.5));
            }
            self.f_ball_959(&<R<S11>>::u(), x_3_9257, (55.5 - hopp_6705), 6.5, s_6700.gr_.get(), &self.g_GIANT_6012._1_.get(), &self.g_GIANT_6012._2_.get(), &s_6700, (l_g_HW_5956.get(2) * 0.6));
        }
    }

    fn f_cloudShade_947(&self, s_6532: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6533: f64 = f64::NAN;
        let mut y_6534: i64 = 0;
        let mut x_6535: i64 = 0;
        let mut v_6536: f64 = f64::NAN;
        let mut i_6537: i64 = 0;
        let mut d_6538: f64 = f64::NAN;
        let mut v_2_9175: f64 = f64::NAN;
        a_6533 = (s_6532.L_.r().d[16].get() * (((0.34 * l_g_HW_5956.get(0)) + (0.2 * l_g_HW_5956.get(1))) + (0.22 * l_g_HW_5956.get(2))));
        d_6538 = (s_6532.dr_.get() * 2.2);
        if (a_6533 < 0.01) {
            return;
        }
        y_6534 = 34;;
        'l1: while (y_6534 < 64) {
            x_6535 = 0;;
            'l2: while (x_6535 < 128) {
                'c2: {
                    v_6536 = (self.f_nz_878_0(((((x_6535 as f64) * 0.55) - d_6538) + (((y_6534 - 34) as f64) * 0.5)), (((y_6534 as f64) * 0.4) + 8.0)) - 0.47);;
                    if (v_6536 < 0.0) {
                        break 'c2;
                    }
                    v_2_9175 = (if (v_6536 > 0.06) { a_6533 } else { ((a_6533 * v_6536) / 0.06) });;
                    i_6537 = (((y_6534 * 128) + x_6535) * 3);;
                    { let t0 = i_6537; let t1 = l_g_fb_5.geti(t0); let t2 = ((t1 as f64) * (1.0 - v_2_9175)); l_g_fb_5.set(t0, t2);  };
                    { let t3 = (i_6537 + 1); let t4 = l_g_fb_5.geti(t3); let t5 = ((t4 as f64) * (1.0 - (v_2_9175 * 0.9))); l_g_fb_5.set(t3, t5);  };
                    { let t6 = (i_6537 + 2); let t7 = l_g_fb_5.geti(t6); let t8 = ((t7 as f64) * (1.0 - (v_2_9175 * 0.6))); l_g_fb_5.set(t6, t8);  };
                }
                x_6535 = x_6535 + 1;
            }
            y_6534 = y_6534 + 1;
        }
    }

    fn f_rimBulbs_968(&self, s_6684: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut i_6685: i64 = 0;
        let mut a_6686: f64 = f64::NAN;
        let mut l_6687: f64 = f64::NAN;
        let mut x_6688: f64 = f64::NAN;
        let mut y_6689: f64 = f64::NAN;
        l_6687 = (s_6684.lamp_.get() * (l_g_HW_5956.get(2) + (l_g_HW_5956.get(1) * 0.6)));
        if (l_6687 < 0.02) {
            return;
        }
        i_6685 = 0;;
        'l1: while (i_6685 < 16) {
            a_6686 = (((((i_6685 as f64) * 3.141592653589793) / 8.0) - s_6684.wa_.get()) + (3.141592653589793 / 16.0));;
            x_6688 = (104.0 + (18.5 * m::cos(a_6686)));;
            y_6689 = (31.0 + (18.5 * m::sin(a_6686)));;
            if ((i32i(i_6685) & i32i(1)) != 0) {
                self.f_glow_887_6(x_6688, y_6689, 5, [255.0, 150.0, 70.0], (l_6687 * 0.5));
            }
            self.f_dot_885_2(x_6688, y_6689, (if ((i32i(i_6685) & i32i(1)) != 0) { [255.0, 236.0, 170.0] } else { [255.0, 170.0, 120.0] }), l_6687);
            i_6685 = i_6685 + 1;
        }
    }

    fn f_lampLight_967(&self, s_6679: &R<S6>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let l_g_MT_5993 = self.g_MT_5993.sl();
        let l_g_fb_5 = self.g_fb_5.sl();
        let mut a_6680: f64 = f64::NAN;
        let mut p_6681: i64 = 0;
        let mut i_6682: i64 = 0;
        let mut v_6683: f64 = f64::NAN;
        a_6680 = ((s_6679.lamp_.get() * ((0.35 + (0.5 * l_g_HW_5956.get(1))) + (1.15 * l_g_HW_5956.get(2)))) * (0.25 + (0.75 * (l_g_HW_5956.get(1) + l_g_HW_5956.get(2)))));
        if (a_6680 < 0.02) {
            return;
        }
        p_6681 = ((28 * 128) * 0);;
        'l1: while (p_6681 < 8192) {
            'c1: {
                v_6683 = self.g_LMAP_6092.r().get(p_6681);;
                if !tr(v_6683) {
                    break 'c1;
                }
                if ((p_6681 < (42 * 128)) && !(l_g_MT_5993.geti(p_6681) != 0)) {
                    v_6683 = (v_6683 * 0.1);;
                }
                i_6682 = (p_6681 * 3);;
                v_6683 = (v_6683 * a_6680);;
                l_g_fb_5.set(i_6682, m::min(255.0, (((l_g_fb_5.geti(i_6682) as f64) * (1.0 + v_6683)) + (26.0 * v_6683))));;
                l_g_fb_5.set((i_6682 + 1), m::min(255.0, (((l_g_fb_5.geti((i_6682 + 1)) as f64) * (1.0 + (v_6683 * 0.72))) + (14.0 * v_6683))));;
                l_g_fb_5.set((i_6682 + 2), m::min(255.0, ((l_g_fb_5.geti((i_6682 + 2)) as f64) * (1.0 + (v_6683 * 0.25)))));;
            }
            p_6681 = p_6681 + 1;
        }
    }

    fn f_fogFront_988(&self, s_6842: &R<S6>) {
        let mut a_6843: f64 = f64::NAN;
        let mut x_6844: i64 = 0;
        let mut y_6845: i64 = 0;
        let mut i_6846: i64 = 0;
        let mut c_6847: Arr<f64> = <Arr<f64>>::u();
        let mut v_6848: f64 = f64::NAN;
        let mut v_2_9340: f64 = f64::NAN;
        a_6843 = s_6842.L_.r().d[9].get();
        c_6847 = self.f_mx_886(&self.g_CUR_5955.get(1), &self.g_CUR_5955.get(3), 0.4);
        if (a_6843 < 0.02) {
            return;
        }
        y_6845 = 14;;
        'l1: while (y_6845 < 64) {
            x_6844 = 0;;
            'l2: while (x_6844 < 128) {
                'c2: {
                    v_6848 = (((self.f_nz_878_0((((x_6844 as f64) * 0.5) - (s_6842.t_.get() * 2.1)), (((y_6845 as f64) * 0.8) + 12.0)) * 1.25) - 0.28) + (((y_6845 - 34) as f64) * 0.003));;
                    if (v_6848 <= 0.0) {
                        break 'c2;
                    }
                    v_2_9340 = (m::min(0.62, (v_6848 * 0.8)) * a_6843);;
                    i_6846 = (((y_6845 * 128) + x_6844) * 3);;
                    self.f_bl_884_0(i_6846, c_6847.get(0), c_6847.get(1), c_6847.get(2), v_2_9340);
                }
                x_6844 = x_6844 + 1;
            }
            y_6845 = y_6845 + 1;
        }
    }

    fn f_hail_984(&self, s_6805: &R<S6>, dt_6806: f64) {
        let mut a_6807: f64 = f64::NAN;
        let mut i_6808: i64 = 0;
        let mut h_6809: R<S16> = <R<S16>>::u();
        let mut c_6810: [f64; 3] = <[f64; 3]>::u();
        let mut d_6811: Arr<f64> = <Arr<f64>>::u();
        let mut j_6812: i64 = 0;
        let mut y_6813: f64 = f64::NAN;
        let mut fl_6814: f64 = f64::NAN;
        let mut j_3_9325: i64 = 0;
        a_6807 = s_6805.L_.r().d[13].get();
        c_6810 = [255.0, 255.0, 255.0];
        d_6811 = self.f_mx_886(&Arr::<f64>::of(vec![170.0, 190.0, 225.0]), &self.g_CUR_5955.get(4), 0.3);
        i_6808 = 0;;
        'l1: while (i_6808 < 60) {
            'c1: {
                h_6809 = s_6805.hs_.r().get(i_6808);;
                if (h_6809.md_.get() == 0.0) {
                    {  let t0 = h_6809.t_.get(); let t1 = (t0 - dt_6806); h_6809.t_.set(t1);  };
                    if ((h_6809.t_.get() < 0.0) && (a_6807 > (((i_6808 + 1) as f64) / 64.0))) {
                        h_6809.md_.set(1.0);;
                        h_6809.t_.set(0.0);;
                        h_6809.n_.set(((h_6809.n_.get() + 31.0) % 997.0));;
                        {  let t2 = (4.0 + (122.0 * self.f_hsh_622_0((h_6809.n_.get() * 3.71)))); h_6809.x_.set(t2); };
                        {  let t3 = (-3.0 - (6.0 * self.f_hsh_622_0((h_6809.n_.get() * 1.9)))); h_6809.y_.set(t3); };
                        h_6809.vx_.set(3.0);;
                        h_6809.vy_.set(48.0);;
                        {  let t4 = (if ((i32i(i_6808) & i32i(1)) != 0) { (54.0 + (7.0 * self.f_hsh_622_0((h_6809.n_.get() * 5.3)))) } else { 99.0 }); h_6809.l_.set(t4); };
                        h_6809.q_.set(0.0);;
                    }
                    break 'c1;
                }
                if ((h_6809.md_.get() == 1.0) || (h_6809.md_.get() == 2.0)) {
                    {  let t5 = h_6809.vy_.get(); let t6 = (t5 + (90.0 * dt_6806)); h_6809.vy_.set(t6);  };
                    y_6813 = h_6809.y_.get();;
                    {  let t7 = h_6809.x_.get(); let t8 = (t7 + (h_6809.vx_.get() * dt_6806)); h_6809.x_.set(t8);  };
                    {  let t9 = h_6809.y_.get(); let t10 = (t9 + (h_6809.vy_.get() * dt_6806)); h_6809.y_.set(t10);  };
                    fl_6814 = h_6809.l_.get();;
                    if (fl_6814 > 90.0) {
                        j_6812 = 0;;
                        'l2: while (j_6812 < 112) {
                            if (((m::abs((self.g_CX_6003.get(j_6812) - h_6809.x_.get())) < 0.8) && (y_6813 <= self.g_CY_6004.get(j_6812))) && (h_6809.y_.get() >= self.g_CY_6004.get(j_6812))) {
                                if (h_6809.q_.get() > 0.0) {
                                    h_6809.md_.set(3.0);;
                                    h_6809.u_.set(self.g_CT_6005.get(j_6812));;
                                    h_6809.z_.set(((if (self.g_CZ_6006.get(j_6812) > 5.0) { 1 } else { (-1) }) as f64));;
                                    h_6809.t_.set(2.4);;
                                } else {
                                    h_6809.q_.set(1.0);;
                                    h_6809.y_.set(self.g_CY_6004.get(j_6812));;
                                    h_6809.vy_.set(-26.0);;
                                    {  let t11 = ((self.f_hsh_622_0((h_6809.n_.get() * 2.3)) - 0.5) * 5.0); h_6809.vx_.set(t11); };
                                }
                                break 'l2;
                            }
                            j_6812 = j_6812 + 1;
                        }
                        if (h_6809.y_.get() > 56.0) {
                            {  let t12 = (56.0 + (5.0 * self.f_hsh_622_0((h_6809.n_.get() * 2.1)))); h_6809.l_.set(t12); };
                        }
                    }
                    if (h_6809.y_.get() >= h_6809.l_.get()) {
                        h_6809.y_.set(h_6809.l_.get());;
                        if ({  let t13 = h_6809.q_.get(); let n_ = t13 + 1.0; h_6809.q_.set(n_); n_ } > 3.0) {
                            h_6809.md_.set(4.0);;
                            {  let t14 = (1.0 + (1.6 * self.f_hsh_622_0(h_6809.n_.get()))); h_6809.t_.set(t14); };
                        } else {
                            h_6809.vy_.set((-40.0 / (h_6809.q_.get() + 0.6)));;
                            {  let t15 = ((self.f_hsh_622_0(((h_6809.n_.get() * 7.7) + h_6809.q_.get())) - 0.5) * 22.0); h_6809.vx_.set(t15); };
                        }
                    }
                } else {
                    if (h_6809.md_.get() == 3.0) {
                        {  let t16 = h_6809.t_.get(); let t17 = (t16 - dt_6806); h_6809.t_.set(t17);  };
                        {  let t18 = h_6809.x_.get(); let t19 = (t18 + ((h_6809.z_.get() * 13.0) * dt_6806)); h_6809.x_.set(t19);  };
                        j_3_9325 = 0;;
                        'l3: while (j_3_9325 < 112) {
                            if ((m::abs((self.g_CX_6003.get(j_3_9325) - h_6809.x_.get())) < 0.8) && (m::abs((self.g_CY_6004.get(j_3_9325) - h_6809.y_.get())) < 3.0)) {
                                h_6809.y_.set(self.g_CY_6004.get(j_3_9325));;
                                break 'l3;
                            }
                            j_3_9325 = j_3_9325 + 1;
                        }
                        if ((j_3_9325 == 112) || (h_6809.t_.get() < 0.0)) {
                            h_6809.md_.set(2.0);;
                            {  let t20 = (55.0 + (6.0 * self.f_hsh_622_0((h_6809.n_.get() * 2.1)))); h_6809.l_.set(t20); };
                            h_6809.vy_.set(1e-9);;
                            h_6809.vx_.set((h_6809.z_.get() * 9.0));;
                            h_6809.q_.set(1.0);;
                        }
                    } else {
                        {  let t21 = h_6809.t_.get(); let t22 = (t21 - dt_6806); h_6809.t_.set(t22);  };
                        if (h_6809.t_.get() < 0.0) {
                            h_6809.md_.set(0.0);;
                            {  let t23 = (0.3 * self.f_hsh_622_0(h_6809.n_.get())); h_6809.t_.set(t23); };
                        }
                    }
                }
                if tr(h_6809.md_.get()) {
                    if ((h_6809.md_.get() == 4.0) && (h_6809.t_.get() < 0.8)) {
                        self.f_dot_885_2(h_6809.x_.get(), h_6809.y_.get(), c_6810, (h_6809.t_.get() / 0.8));
                    } else {
                        self.f_dot_885_7(h_6809.x_.get(), h_6809.y_.get(), &d_6811, 1);
                        self.f_dot_885_7((h_6809.x_.get() + 1.0), h_6809.y_.get(), &d_6811, 1);
                        self.f_dot_885_8(h_6809.x_.get(), (h_6809.y_.get() - 1.0), c_6810, 1);
                        self.f_dot_885_8((h_6809.x_.get() + 1.0), (h_6809.y_.get() - 1.0), c_6810, 1);
                    }
                }
            }
            i_6808 = i_6808 + 1;
        }
    }

    fn f_rainFall_982(&self, s_6784: &R<S6>) {
        let mut r_6785: f64 = f64::NAN;
        let mut n_6786: i64 = 0;
        let mut i_6787: i64 = 0;
        let mut j_6788: i64 = 0;
        let mut x_6789: f64 = f64::NAN;
        let mut y_6790: f64 = f64::NAN;
        let mut L_6791: i64 = 0;
        let mut c_6792: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6793: f64 = f64::NAN;
        let mut v_6794: f64 = f64::NAN;
        let mut n_2_9313: i64 = 0;
        r_6785 = s_6784.L_.r().d[2].get();
        n_6786 = (i64f(m::round((26.0 + (74.0 * r_6785)))) * (if (r_6785 > 0.02) { 1 } else { 0 }));
        c_6792 = self.f_mx_886(&self.f_white_973(&s_6784), &self.g_CUR_5955.get(2), 0.3);
        sl_6793 = ((s_6784.L_.r().d[1].get() * 0.5) * (0.7 + (0.5 * s_6784.gu_.get())));
        if !(n_6786 != 0) {
            return;
        }
        n_2_9313 = n_6786.min(i64f(m::round((260.0 * r_6785))));;
        L_6791 = (2 + i64f(m::round((3.0 * r_6785))));;
        i_6787 = 0;;
        'l1: while (i_6787 < n_2_9313) {
            v_6794 = (0.8 + (0.4 * self.f_hsh_622_0(((i_6787 as f64) * 2.3))));;
            y_6790 = (self.f_wrap_936_0(((s_6784.rp_.get() * v_6794) + (self.f_hsh_622_0(((i_6787 as f64) * 9.1)) * 80.0)), 80) - 10.0);;
            x_6789 = (self.f_wrap_936_0(((self.f_hsh_622_0((((i_6787 as f64) * 5.7) + ((i64f(m::floor((((s_6784.rp_.get() * v_6794) + (self.f_hsh_622_0(((i_6787 as f64) * 9.1)) * 80.0)) / 80.0))) as f64) * 0.61))) * 150.0) + (y_6790 * sl_6793)), 150) - 10.0);;
            j_6788 = 0;;
            'l2: while (j_6788 < L_6791) {
                self.f_dot_885_5((x_6789 - ((j_6788 as f64) * sl_6793)), (y_6790 - (j_6788 as f64)), &c_6792, ((0.42 + (0.36 * self.f_hsh_622_0(((i_6787 as f64) * 3.7)))) * (if ((x_6789 < 62.0) && (y_6790 < 18.0)) { 0.7 } else { 1.0 })));
                j_6788 = j_6788 + 1;
            }
            i_6787 = i_6787 + 1;
        }
    }

    fn f_flakes_983(&self, s_6795: &R<S6>) {
        let mut P_6796: R<S10> = <R<S10>>::u();
        let mut n_6797: i64 = 0;
        let mut i_6798: i64 = 0;
        let mut x_6799: f64 = f64::NAN;
        let mut y_6800: f64 = f64::NAN;
        let mut v_6801: f64 = f64::NAN;
        let mut c_6802: Arr<f64> = <Arr<f64>>::u();
        let mut sl_6803: i64 = 0;
        P_6796 = s_6795.L_.get();
        n_6797 = i64f(m::round(((115.0 * P_6796.d[14].get()) + (110.0 * P_6796.d[4].get()))));
        c_6802 = self.f_mx_886(&self.f_white_973(&s_6795), &Arr::<f64>::of(vec![255.0, 255.0, 255.0]), 0.5);
        sl_6803 = (if (P_6796.d[4].get() > P_6796.d[14].get()) { 1 } else { 0 });
        i_6798 = 0;;
        'l1: while (i_6798 < n_6797) {
            v_6801 = ((if (sl_6803 != 0) { 3.6 } else { 1.0 }) * (0.7 + (0.6 * self.f_hsh_622_0(((i_6798 as f64) * 2.9)))));;
            y_6800 = (self.f_wrap_936_0(((s_6795.fp_.get() * v_6801) + (self.f_hsh_622_0(((i_6798 as f64) * 9.7)) * 70.0)), 70) - 4.0);;
            x_6799 = (self.f_wrap_936_0((((self.f_hsh_622_0(((i_6798 as f64) * 4.3)) * 140.0) + (s_6795.dr_.get() * 0.6)) + (if (sl_6803 != 0) { (y_6800 * 0.25) } else { (2.4 * m::sin(((y_6800 * 0.12) + (i_6798 as f64)))) })), 140) - 6.0);;
            self.f_dot_885_5(x_6799, y_6800, &c_6802, (if (sl_6803 != 0) { 0.75 } else { 0.95 }));
            if ((sl_6803 != 0) && ((i_6798 % 3) != 0)) {
                self.f_dot_885_5((x_6799 - 0.3), (y_6800 - 1.0), &c_6802, 0.5);
            } else {
                if (!(sl_6803 != 0) && ((i_6798 % 5) == 0)) {
                    self.f_dot_885_5((x_6799 + 1.0), y_6800, &c_6802, 0.8);
                }
            }
            i_6798 = i_6798 + 1;
        }
    }

    fn f_anon_993(&self, c_6870: &R<S7>, o_6871: &R<S0>) {
        let l_g_HW_5956 = self.g_HW_5956.sl();
        let mut k_6872: R<S9> = <R<S9>>::u();
        let mut s_6873: R<S6> = <R<S6>>::u();
        let mut P_6874: R<S10> = <R<S10>>::u();
        let mut i_6875: i64 = 0;
        let mut m_6876: R<S11> = <R<S11>>::u();
        let mut sf_6877: R<S12> = <R<S12>>::u();
        let mut sw_6878: f64 = f64::NAN;
        let mut i_2_9352: i64 = 0;
        let mut i_3_9353: i64 = 0;
        let mut i_4_9354: i64 = 0;
        let mut m_3_9356: R<S11> = <R<S11>>::u();
        k_6872 = self.f_wk_88(&c_6870, &o_6871);
        s_6873 = self.f_state_916(&k_6872, &c_6870, &o_6871);
        P_6874 = s_6873.L_.get();
        self.g_OX_5966.set(0);;
        sf_6877 = { let t0 = s_6873.sfr_.get(); if t0.some() { t0 } else { {  let t1 = self.f_make_595(&R::new(S20 { id_: Cell::new(Sym(137)), x0_: Cell::new(0.0), x1_: Cell::new(128.0), y0_: Cell::new(f64::NAN), y1_: Cell::new(42.0), top_: Cell::new(1.0), base_: Cell::new(23.0), ground_: Cell::new(36.0), light_: Cell::new(1.0), from_: Cell::new(-1.0), levels_: Cell::new(f64::NAN), haze_: Cell::new(f64::NAN), tint_: Cell::new(f64::NAN), designs_: Cell::new(Sym(139)), free_: Cell::new([6.0, 62.0]), rain_: Cell::new(f64::NAN), flash_: Cell::new(f64::NAN), storm_: Cell::new(f64::NAN), size_: Cell::new(Sym(138)) })); s_6873.sfr_.set(t1.clone()); t1 } } };
        let _ = self.f_step_599(&sf_6877, P_6874.d[5].get(), s_6873.t_.get());
        s_6873.fa_.set(m::max(1e-9, sf_6877.flash_.get()));;
        if ((s_6873.fa_.get() > 0.12) && !(s_6873.fr_.get() < 1.3)) {
            s_6873.fr_.set(1e-9);;
            s_6873.fk_.set(1e-9);;
        }
        if (s_6873.fr_.get() < 1.3) {
            {  let t2 = s_6873.fr_.get(); let t3 = (t2 + (s_6873.dt_.get() * 1.5)); s_6873.fr_.set(t3);  };
            s_6873.fk_.set(m::max((s_6873.fk_.get() - (s_6873.dt_.get() * 0.5)), m::min((s_6873.fa_.get() * 1.6), 0.95)));;
        }
        self.f_lights_928(&s_6873);
        self.f_snowTones_975(&s_6873);
        self.g_WFLOOR_300.set((((0.5 * l_g_HW_5956.get(0)) + (0.36 * l_g_HW_5956.get(1))) + (0.22 * l_g_HW_5956.get(2))));;
        self.f_skyFill_931();
        self.f_heavens_932(&s_6873);
        self.f_star_990(&s_6873);
        if (P_6874.d[12].get() > 0.01) {
            self.f_cumuli_937(&s_6873);
        }
        if (P_6874.d[11].get() > 0.01) {
            self.f_wisps_939(&s_6873);
        }
        if (P_6874.d[7].get() > 0.01) {
            self.f_overcast2_938(&s_6873);
        }
        if (P_6874.d[8].get() > 0.01) {
            self.f_stormMass_940(&s_6873);
        }
        if tr(s_6873.sfr_.r().on_.get()) {
            self.f_draw_610(&s_6873.sfr_.get(), &self.g_fb_5, 128.0, 64.0, &self.g_HW_5956, &Arr::<Arr<f64>>::of(vec![self.g_CUR_5955.get(0), self.g_CUR_5955.get(1), self.g_CUR_5955.get(2)]), &<Arr<Arr<f64>>>::u(), &<Arr<f64>>::u());
        }
        if (s_6873.bow_.get() > 0.0) {
            self.f_rainbow_941(&s_6873);
        }
        self.f_land_943(&s_6873);
        self.f_border_945(&s_6873);
        self.f_fogBack_987(&s_6873);
        self.f_table_946(&s_6873);
        self.f_castShadow_948(&s_6873);
        self.f_spots_971(&s_6873);
        self.f_hailLie_985(&s_6873);
        self.f_leaves_986(&s_6873, true);
        sw_6878 = self.f_rock_991(&s_6873);
        if (m::abs(sw_6878) > 0.02) {
            self.g_BGC_6124.put(&self.g_fb_5, f64::NAN);
        }
        self.f_wheel_952(&s_6873, f64::NAN);
        self.f_cups_953(&s_6873, 0);
        i_6875 = 0;;
        'l1: while (i_6875 < s_6873.m_.r().len()) {
            if (s_6873.m_.r().at(i_6875).md_.get() == 2.0) {
                self.f_mar_960(&s_6873, &s_6873.m_.r().get(i_6875));
            }
            i_6875 = i_6875 + 1;
        }
        self.f_cups_953(&s_6873, 1);
        self.f_funnel_961(&s_6873, 0);
        self.f_frame_954(&s_6873);
        self.f_bars_955(&s_6873);
        self.f_seesaw_956(&s_6873);
        self.f_lampBalls_966(&s_6873);
        self.f_icicles_979(&s_6873);
        self.f_snowRails_977(&s_6873);
        i_2_9352 = 0;;
        'l2: while (i_2_9352 < s_6873.m_.r().len()) {
            if (s_6873.m_.r().at(i_2_9352).md_.get() == 7.0) {
                self.f_mar_960(&s_6873, &s_6873.m_.r().get(i_2_9352));
            }
            i_2_9352 = i_2_9352 + 1;
        }
        i_3_9353 = 0;;
        'l3: while (i_3_9353 < s_6873.m_.r().len()) {
            m_6876 = s_6873.m_.r().get(i_3_9353);;
            if ((m_6876.md_.get() != 2.0) && (m_6876.md_.get() < 4.0)) {
                self.f_mar_960(&s_6873, &m_6876);
            }
            i_3_9353 = i_3_9353 + 1;
        }
        self.f_funnel_961(&s_6873, 1);
        self.f_lips_963(&s_6873);
        i_4_9354 = 0;;
        'l4: while (i_4_9354 < s_6873.m_.r().len()) {
            m_3_9356 = s_6873.m_.r().get(i_4_9354);;
            if ((m_3_9356.md_.get() > 3.0) && (m_3_9356.md_.get() < 7.0)) {
                self.f_mar_960(&s_6873, &m_3_9356);
            }
            i_4_9354 = i_4_9354 + 1;
        }
        self.f_pailDraw_962(&s_6873);
        self.f_snowFront_978(&s_6873);
        self.f_sheen_958(&s_6873);
        self.f_gutters_980(&s_6873);
        self.f_dew_989(&s_6873);
        if (m::abs(sw_6878) > 0.02) {
            self.f_sway_992(sw_6878);
        }
        self.f_wetTable_981(&s_6873);
        self.f_front_970(&s_6873);
        if (P_6874.d[16].get() > 0.01) {
            self.f_cloudShade_947(&s_6873);
        }
        self.g_OX_5966.set(i64f(m::round(sw_6878)));;
        self.f_rimBulbs_968(&s_6873);
        self.g_OX_5966.set(0);;
        self.f_lampLight_967(&s_6873);
        self.f_fogFront_988(&s_6873);
        self.f_leaves_986(&s_6873, false);
        self.f_hail_984(&s_6873, s_6873.dt_.get());
        if (P_6874.d[2].get() > 0.01) {
            self.f_rainFall_982(&s_6873);
        }
        if ((P_6874.d[14].get() + P_6874.d[4].get()) > 0.01) {
            self.f_flakes_983(&s_6873);
        }
    }

    fn f___frame_996(&self, op_6880: f64, t_6881: f64, dt_6882: f64, tod_6883: Sym, wx_6884: Sym, wind_6885: f64, page_6886: Sym, haze_6887: f64, lights_6888: bool, k_6889: f64, tt_6890: f64, p_6891: f64) {
        let mut o_6892: R<S0> = <R<S0>>::u();
        if !(self.g___lateOn_304.get() != 0) {
            self.f___late_995();
        }
        if (op_6880 == 9.0) {
            self.f_anon_611();
            self.g___c_311.st_.set(R::new(S3 { ev_: JC::new(R::new(S4 { act_: Cell::new(f64::NAN) })), wk_: JC::new(<R<S5>>::u()), mrun2_: JC::new(<R<S6>>::u()) }));;
            return;
        }
        o_6892 = R::new(S0 { tod_: Cell::new(tod_6883), wx_: Cell::new(wx_6884), wind_: Cell::new(wind_6885), haze_: Cell::new(haze_6887), lights_: Cell::new(lights_6888), future_: Cell::new(wx_6884), fx_: Cell::new(f64::NAN), fwind_: Cell::new(f64::NAN), page_: Cell::new(page_6886) });
        self.g___c_311.t_.set(t_6881);;
        self.g___c_311.dt_.set(dt_6882);;
        self.g_WFLOOR_300.set(1.0);;
        self.f_noClip_19();
        self.f_anon_993(&self.g___c_311, &o_6892);
        self.f_noClip_19();
    }

    fn f_anon_965(&self) -> Ta<f32> {
        let mut m_6669: Ta<f32> = <Ta<f32>>::u();
        let mut p_6670: i64 = 0;
        let mut i_6671: i64 = 0;
        let mut d_6672: f64 = f64::NAN;
        m_6669 = Ta::<f32>::new(8192.0);
        p_6670 = 0;;
        'l1: while (p_6670 < 8192) {
            i_6671 = 0;;
            'l2: while (i_6671 < 4) {
                d_6672 = (m::hypot(((((p_6670 % 128) as f64) + 0.5) - self.g_LMP_6091.at(i_6671)[0]), (((((i32f(((p_6670 as f64) / 128.0)) | i32i(0)) as f64) + 0.5) - self.g_LMP_6091.at(i_6671)[1]) * 1.05)) / (self.g_LMP_6091.at(i_6671)[2] * 1.5));;
                if (d_6672 < 1.0) {
                    { let t0 = p_6670; let t1 = m_6669.get(t0); let t2 = (t1 + (((1.0 - d_6672) * (1.0 - d_6672)) * (if (i_6671 == 2) { 0.7 } else { 1.0 }))); m_6669.set(t0, t2);  };
                }
                i_6671 = i_6671 + 1;
            }
            if (m_6669.get(p_6670) < 0.01) {
                m_6669.seti(p_6670, 0);;
            }
            p_6670 = p_6670 + 1;
        }
        return m_6669.clone();
    }

    fn f_anon_964(&self) {
        self.g_LMAP_6092.set(self.f_anon_965());;
    }

    fn call0(&self, f_: u16) {
        match f_ {
            964 => { self.f_anon_964(); },
            _ => undef_fn(f_),
        }
    }

    fn f_anon_882(&self) {
        let l_g_CD_5962 = self.g_CD_5962.sl();
        let l_g_CL_5963 = self.g_CL_5963.sl();
        self.g_y_6144.set(0);;
        'l1: while (self.g_y_6144.get() < 64) {
            self.g_x_6143.set(0);;
            'l2: while (self.g_x_6143.get() < 256) {
                self.g_q_6145.set((l_g_CD_5962.get(((self.g_y_6144.get() * 256) + self.g_x_6143.get())) - l_g_CD_5962.get((((i32i((self.g_y_6144.get() + 61)) & i32i(63)) * 256) + (i32i((self.g_x_6143.get() + 253)) & i32i(255))))));;
                { let t0 = ((self.g_y_6144.get() * 256) + self.g_x_6143.get()); let t1 = self.f_clamp_2_0(((0.5 + (self.g_q_6145.get() * 1.5)) + ((l_g_CD_5962.get(((self.g_y_6144.get() * 256) + self.g_x_6143.get())) - 0.5) * 0.5)), 0, 1); l_g_CL_5963.set(t0, t1); };
                self.g_x_6143.set(self.g_x_6143.get() + 1);
            }
            self.g_y_6144.set(self.g_y_6144.get() + 1);
        }
    }

    fn call1(&self, f_: u16) {
        match f_ {
            882 => { self.f_anon_882(); },
            _ => undef_fn(f_),
        }
    }
}
