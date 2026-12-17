//! S4 washer (REF L2488-2697): `render` draws a `WasherView`; `WasherSm` maps raw HA values to it.

use crate::lw::gfx::canvas::{strip_color, strip_fill, Canvas, STRIPN};
use crate::lw::gfx::color::{clamp, hex, lerp, mix, p, scl, Rgb};
use crate::lw::gfx::font::{clock_small, measure, text, Align, ClockCfg, FontId, TextOpts};
use crate::lw::gfx::tween::ease;
use crate::lw::m;
use crate::lw::scenes::washer_programs as progs;
use std::f64::consts::{PI, TAU};

pub const LINT: u32 = 0x30;
pub const NICE: u32 = 5;

const BLACK: Rgb = hex("#000000");
const WHITE: Rgb = hex("#ffffff");
const CLOTH: [(Rgb, i32, i32); 5] = [
    (hex("#ff7a3d"), 4, 3),
    (hex("#e0457b"), 3, 3),
    (hex("#3b82f6"), 4, 2),
    (hex("#fff1dc"), 3, 2),
    (hex("#34c27e"), 4, 3),
];

/// What the scene shows. REF `washState` input plus the finish clock.
#[derive(Clone, Debug)]
pub struct WasherView {
    /// Glyph title when `known`.
    pub name: String,
    /// Segments (label, minutes); total = sum.
    pub steps: Vec<(String, f64)>,
    /// Minutes in (clamped to total when drawn; total when `done`).
    pub elapsed: f64,
    /// Minutes remaining shown on the slab (`< 1` shows `<1` / FINISHING).
    pub rem: f64,
    pub known: bool,
    pub done: bool,
    /// Animation time at which `done` began.
    pub done_t: f64,
    /// Finish time, minutes of day (may exceed 1440).
    pub fin_min: i32,
    pub clk: ClockCfg,
}

impl WasherView {
    /// REF-style state: `program` is a `PROG` key (unknown falls back to autosoak30); finish 20:15.
    pub fn from_ref(program: &str, elapsed: f64, known: bool, done: bool, done_t: f64) -> Self {
        let (name, steps) = progs::lookup(program)
            .or_else(|| progs::lookup("autosoak30"))
            .unwrap();
        let steps: Vec<(String, f64)> = steps.iter().map(|s| (s.0.to_string(), s.1)).collect();
        let tot: f64 = steps.iter().map(|s| s.1).sum();
        let el = if done { tot } else { clamp(elapsed, 0.0, tot) };
        WasherView {
            name: name.to_string(),
            steps,
            elapsed,
            rem: tot - el,
            known: known || done,
            done,
            done_t,
            fin_min: 20 * 60 + 15,
            clk: ClockCfg::default(),
        }
    }
    pub fn total(&self) -> f64 {
        self.steps.iter().map(|s| s.1).sum()
    }
    pub(crate) fn el(&self) -> f64 {
        if self.done {
            self.total()
        } else {
            clamp(self.elapsed, 0.0, self.total())
        }
    }
}

pub(crate) fn cdist(i: f64, j: f64) -> f64 {
    m::sqrt(i * i + j * j)
}

pub(crate) fn cloth_at(cv: &mut Canvas, i: usize, x: f64, y: f64) {
    let (c, w, h) = CLOTH[i % 5];
    let (rx, ry) = (m::round(x - w as f64 / 2.0), m::round(y - h as f64 / 2.0));
    cv.rect(rx, ry, w, h, c, 1.0);
    cv.px(rx, ry, WHITE, 0.35);
}

#[allow(clippy::too_many_arguments)]
fn wash_drum(cv: &mut Canvas, cx: f64, cy: f64, r: f64, lvl: f64, spin: bool, t: f64, done: bool) {
    let tq = m::floor(t * 12.0) / 12.0;
    cv.disc(cx, cy, r, hex("#14224a"), 1.0);
    if !done {
        let surf = cy + r - 2.0 * r * lvl;
        let mut j = -r;
        while j <= r {
            let mut i = -r;
            while i <= r {
                if cdist(i, j) <= r + 0.3 {
                    let y = cy + j;
                    let ys = surf + m::sin((cx + i) * 0.6 + t * 3.0) * 0.9;
                    if y > ys {
                        let c = if y < ys + 1.6 {
                            hex("#7ab8ff")
                        } else if y < ys + 5.0 {
                            hex("#2a6adf")
                        } else {
                            hex("#1d4fc0")
                        };
                        cv.px(cx + i, y, c, 1.0);
                    }
                }
                i += 1.0;
            }
            j += 1.0;
        }
        for i in 0..9 {
            let fi = i as f64;
            let bx = cx + m::sin(t * 1.3 + fi * 2.1) * r * 0.6;
            let by = cy + r - ((t * 7.0 + fi * 6.5) % f64::max(4.0, 2.0 * r * lvl));
            if cdist(bx - cx, by - cy) <= r - 1.0 && by > surf {
                cv.px(bx, by, hex("#d6f0ff"), 0.9);
            }
        }
        for (i, cl) in CLOTH.iter().enumerate() {
            let fi = i as f64;
            if spin {
                let a = fi * TAU / 5.0 + tq * 9.0;
                let x = cx + m::cos(a) * (r - 3.0);
                let yy = cy + m::sin(a) * (r - 3.0);
                cloth_at(cv, i, x, yy);
                cv.arc(cx, cy, r - 3.0, a - 0.9, a - 0.15, cl.0, 0.45, 2.0);
            } else {
                let aa = PI / 2.0 + 1.25 * m::sin(tq * 0.9 + fi * 1.3);
                let rr = r * (0.45 + 0.28 * m::cos(fi * 2.1).abs());
                let x = cx + m::cos(aa) * rr;
                let yy = cy + m::sin(aa) * rr;
                cloth_at(cv, i, x, yy);
            }
        }
        if spin {
            for i in 0..24 {
                let sa = i as f64 * TAU / 24.0 + tq * 14.0;
                cv.px(
                    cx + m::cos(sa) * (r - 1.0),
                    cy + m::sin(sa) * (r - 1.0),
                    hex("#bcd8ff"),
                    0.5,
                );
            }
        }
    }
    cv.arc(cx, cy, r - 2.0, PI * 1.05, PI * 1.45, WHITE, 0.4, 1.0);
}

/// REF `rng(9)` (mulberry32 / 2^32).
fn mulberry(seed: u32) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = s.wrapping_add(0x6D2B79F5);
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}

fn sparkles(cv: &mut Canvas, cx: f64, cy: f64, t0: f64, t: f64, k: f64) {
    let pp = ((t - t0) % 4.0) / 1.4;
    if pp > 1.0 {
        return;
    }
    let mut rr = mulberry(9);
    for i in 0..12 {
        let a = rr() * TAU;
        let sp = (14.0 + rr() * 22.0) * k;
        let x = m::round(cx + m::cos(a) * sp * ease(pp));
        let y = m::round(cy + m::sin(a) * sp * ease(pp));
        let al = 1.0 - pp;
        let col = if i % 3 != 0 { p::SUN } else { WHITE };
        cv.px(x, y, col, al);
        if i % 2 == 0 {
            cv.px(x - 1.0, y, col, al * 0.6);
            cv.px(x + 1.0, y, col, al * 0.6);
            cv.px(x, y - 1.0, col, al * 0.6);
            cv.px(x, y + 1.0, col, al * 0.6);
        }
    }
}

pub(crate) fn porthole_washer(cv: &mut Canvas, cx: f64, cy: f64, t: f64, v: &WasherView) {
    let done = v.done;
    cv.ring(cx, cy, 11.0, hex("#8fa0c0"), 1.0, 2.0);
    wash_drum(cv, cx, cy, 9.0, 0.42, false, t, done);
    if done {
        let pp = ease((t - v.done_t) / 1.1);
        let dcx = cx - 10.0 * pp;
        let rx = f64::max(2.0, m::round(11.0 - 9.0 * pp));
        let mut j = -10.0;
        while j <= 10.0 {
            let mut i = -rx;
            while i <= rx {
                let q = (i / rx) * (i / rx) + (j / 10.0) * (j / 10.0);
                if q <= 1.0 {
                    if q > 0.6 {
                        cv.px(dcx + i, cy + j, hex("#fff1dc"), 1.0);
                    } else if pp < 0.9 {
                        cv.px(dcx + i, cy + j, hex("#9fc6ff"), 0.3);
                    }
                }
                i += 1.0;
            }
            j += 1.0;
        }
    }
}

fn first_char(s: &str) -> String {
    s.chars().take(1).collect()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn timeline(
    cv: &mut Canvas,
    x0: i32,
    w: i32,
    y: i32,
    h: i32,
    steps: &[(String, f64)],
    el: f64,
    done: bool,
    t: f64,
    col: Rgb,
    done_col: Rgb,
    labels: bool,
) {
    let n = steps.len();
    let tot: f64 = steps.iter().map(|s| s.1).sum();
    let col = if done { done_col } else { col };
    let sc = (w - (n as i32 - 1)) as f64 / tot;
    let br = mix(col, WHITE, 0.12 + 0.2 * (0.5 + 0.5 * m::sin(t * TAU / 2.4)));
    let mut cum = 0.0;
    let (fy, fh) = (y as f64, h);
    for (i, (label, dur)) in steps.iter().enumerate() {
        let a = x0 + m::round(cum * sc) as i32 + i as i32;
        let b = x0 + m::round((cum + dur) * sc) as i32 + i as i32;
        let sw = b - a;
        let (s0, s1) = (cum, cum + dur);
        let past = done || el >= s1;
        let cur = !past && el > s0;
        cum = s1;
        let fa = a as f64;
        if past {
            cv.rect(fa, fy, sw, fh, col, 1.0);
        } else {
            cv.hl(fa, fy, sw, p::STRUCTURE, 1.0);
            cv.hl(fa, fy + h as f64 - 1.0, sw, p::STRUCTURE, 1.0);
            cv.vl(fa, fy, h, p::STRUCTURE, 1.0);
            cv.vl(fa + sw as f64 - 1.0, fy, h, p::STRUCTURE, 1.0);
            if cur {
                let fw = f64::max(
                    1.0,
                    f64::min(sw as f64, m::round((el - s0) / (s1 - s0) * sw as f64)),
                );
                cv.rect(fa, fy, fw as i32, fh, br, 1.0);
                cv.vl(
                    fa + f64::min(fw, (sw - 1) as f64),
                    fy - 3.0,
                    3,
                    p::TEXT,
                    1.0,
                );
            }
        }
        if labels {
            let mut nm = label.clone();
            let mut lw = measure(FontId::Mote, &nm, 1) as i32;
            if lw > sw {
                nm = first_char(&nm);
                lw = measure(FontId::Mote, &nm, 1) as i32;
            }
            let mut lx = a + ((sw - lw) >> 1);
            if lx <= 63 && lx + lw >= 65 {
                nm = first_char(&nm);
                lw = measure(FontId::Mote, &nm, 1) as i32;
                lx = a + ((sw - lw) >> 1);
                if lx <= 63 && lx + lw >= 65 {
                    lw = sw + 1;
                }
            }
            if lw <= sw {
                let c = if past || cur {
                    p::TEXT2
                } else {
                    hex("#667391")
                };
                text(
                    cv,
                    FontId::Mote,
                    &nm,
                    lx as f64,
                    fy + h as f64 + 1.0,
                    c,
                    &TextOpts::default(),
                );
            }
        }
    }
}

fn indeterminate(cv: &mut Canvas, x0: i32, w: i32, y: i32, h: i32, el: f64, col: Rgb) {
    let fw = f64::min(w as f64, m::round(el / 70.0 * w as f64)) as i32;
    let (fx, fy) = (x0 as f64, y as f64);
    cv.hl(fx, fy, w, p::STRUCTURE, 1.0);
    cv.hl(fx, fy + h as f64 - 1.0, w, p::STRUCTURE, 1.0);
    cv.vl(fx, fy, h, p::STRUCTURE, 1.0);
    cv.vl(fx + w as f64 - 1.0, fy, h, p::STRUCTURE, 1.0);
    for x in (x0 + fw)..(x0 + w - 1) {
        for j in 1..(h - 1) {
            if (x + j) % 3 == 0 {
                cv.px(x as f64, fy + j as f64, p::STRUCTURE, 0.7);
            }
        }
    }
    cv.rect(fx, fy, fw, h, scl(col, 0.45), 1.0);
    let hx = f64::min(f64::max((fw - 1) as f64, 0.0), (w - 1) as f64);
    cv.vl(fx + hx, fy - 3.0, 3, p::TEXT2, 1.0);
}

fn opts_outline() -> TextOpts {
    TextOpts {
        outline: Some(BLACK),
        ..TextOpts::default()
    }
}

pub fn render(cv: &mut Canvas, t: f64, v: &WasherView) {
    let (tot, done, known, el, rem) = (v.total(), v.done, v.known, v.el(), v.rem);
    let fin_txt = if known || done {
        format!("DONE {}", clock_small(v.fin_min, &v.clk))
    } else {
        "DONE ?".to_string()
    };
    let d = TextOpts::default();
    if done {
        sparkles(cv, 13.0, 13.0, v.done_t, t, 0.55);
    }
    porthole_washer(cv, 13.0, 13.0, t, v);
    let (title, tc) = if known {
        (v.name.as_str(), p::TEXT)
    } else if done {
        ("Washer", p::TEXT2)
    } else {
        ("Detecting", p::TEXT2)
    };
    text(cv, FontId::Glyph, title, 66.0, 3.0, tc, &d);
    if done {
        let o = TextOpts {
            outline: Some(BLACK),
            ..d
        };
        text(cv, FontId::Slab, "DONE", 30.0, 14.0, p::OK, &o);
        text(cv, FontId::Mote, "DOOR OPEN", 66.0, 33.0, p::TEXT2, &d);
    } else if !known {
        text(
            cv,
            FontId::Slab,
            &(m::floor(v.elapsed) as i64).to_string(),
            30.0,
            14.0,
            p::TEXT2,
            &opts_outline(),
        );
        text(cv, FontId::Mote, "MIN IN", 30.0, 33.0, p::TEXT2, &d);
        text(cv, FontId::Mote, "ELAPSED", 66.0, 16.0, p::TEXT2, &d);
    } else if rem < 1.0 {
        text(cv, FontId::Slab, "<1", 30.0, 14.0, p::TEXT, &opts_outline());
        text(cv, FontId::Mote, "MIN LEFT", 30.0, 33.0, p::TEXT2, &d);
        text(cv, FontId::Mote, "FINISHING", 66.0, 16.0, p::OK, &d);
    } else {
        text(
            cv,
            FontId::Slab,
            &(m::round(rem) as i64).to_string(),
            30.0,
            14.0,
            p::TEXT,
            &opts_outline(),
        );
        text(cv, FontId::Mote, "MIN LEFT", 30.0, 33.0, p::TEXT2, &d);
        let mut cs = 0.0;
        let mut nm = "";
        for (label, dur) in &v.steps {
            if nm.is_empty() && el < cs + dur {
                nm = label;
            }
            cs += dur;
        }
        text(
            cv,
            FontId::Mote,
            &format!("NOW {nm}"),
            66.0,
            16.0,
            p::ACCENT,
            &d,
        );
    }
    if known {
        timeline(
            cv,
            3,
            122,
            44,
            6,
            &v.steps,
            el,
            done,
            t,
            p::ACCENT,
            p::OK,
            true,
        );
    } else {
        indeterminate(cv, 3, 122, 44, 6, el, p::ACCENT);
    }
    let left = if done && !known {
        String::new()
    } else if done {
        format!("{}M TOTAL", m::round(tot) as i64)
    } else if known {
        format!("{}M IN", m::floor(el) as i64)
    } else {
        "LOCKS IN ~12M".to_string()
    };
    text(cv, FontId::Mote, &left, 3.0, 57.0, p::TEXT2, &d);
    let rc = if done { p::OK } else { p::TEXT };
    let ro = TextOpts {
        align: Align::Right,
        ..d
    };
    text(cv, FontId::Mote, &fin_txt, 125.0, 57.0, rc, &ro);
}

/// REF `scenes.washer.strip`.
pub fn strip(t: f64, v: &WasherView) -> Vec<Rgb> {
    let known = v.known;
    let tot = v.total();
    let el = v.el();
    let u0 = if known {
        el / tot
    } else {
        f64::min(1.0, el / 70.0)
    };
    if v.done {
        let ph = t % 12.0;
        if ph < 4.5 {
            let pos = ((ph % 1.5) / 1.5) * (STRIPN as f64 + 8.0) - 4.0;
            return strip_fill(|i, _| {
                let d = pos - i as f64;
                if (0.0..8.0).contains(&d) {
                    scl(p::OK, 1.0 - d / 8.0)
                } else {
                    scl(p::OK, 0.08)
                }
            });
        }
        return strip_color(p::OK, 0.4 + 0.3 * (0.5 + 0.5 * m::sin(t * TAU / 6.0)));
    }
    strip_fill(|_, u| {
        if u <= u0 {
            scl(p::ACCENT, if known { 1.0 } else { 0.45 })
        } else {
            scl(p::ACCENT, 0.12)
        }
    })
}

// ---------- state machine (design §4, §13 A2/A3) ----------

/// Raw HA values.
#[derive(Clone, Debug)]
pub struct WasherRaw<'a> {
    /// `sensor.washer_program` (`off`, `detecting...`, `Autosoak 30`, ...).
    pub program: &'a str,
    /// `sensor.washer_state` (`running`, `ending`, `finished`, `off`, ...).
    pub state: &'a str,
    pub elapsed_s: f64,
    pub total_min: Option<f64>,
    pub remaining_min: Option<f64>,
}

const DONE_HOLD_S: f64 = 30.0 * 60.0;

#[derive(Default)]
pub struct WasherSm {
    prev_p: f64,
    last_elapsed_s: Option<f64>,
    done_since: Option<f64>,
    done_t: f64,
    done_fin: i32,
    last: Option<(String, Vec<(String, f64)>)>,
    /// Bits of the total `last` was built for.
    seg_total: Option<u64>,
    /// Raw program string locked this cycle.
    last_prog: Option<String>,
}

impl WasherSm {
    pub fn new() -> Self {
        Self::default()
    }

    fn reset_playhead(&mut self) {
        self.prev_p = 0.0;
        self.last_elapsed_s = None;
    }

    /// `now_s` monotonic seconds, `anim_t` scene animation time, `tod_min` local minutes of day.
    /// `None` means the washer scene is not shown.
    pub fn update(
        &mut self,
        raw: &WasherRaw,
        now_s: f64,
        anim_t: f64,
        tod_min: i32,
        clk: ClockCfg,
    ) -> Option<WasherView> {
        let (st, pl) = (raw.state.trim(), raw.program.trim());
        let is = |s: &str, any: &[&str]| any.iter().any(|a| s.eq_ignore_ascii_case(a));
        let finished = st.eq_ignore_ascii_case("finished");
        let detecting = pl
            .as_bytes()
            .get(..9)
            .is_some_and(|h| h.eq_ignore_ascii_case(b"detecting"));
        // §13 A4: unknown/unavailable are null, not idle.
        let null_prog = is(pl, &["", "unknown", "unavailable", "none"]);
        let idle_prog = is(pl, &["off", "idle"]);
        let off_state = is(st, &["", "off", "idle"]);
        let active = !finished && (detecting || !(idle_prog || off_state));
        let detecting = detecting || (active && null_prog && self.last_prog.is_none());
        if active && detecting {
            self.last = None;
            self.last_prog = None;
        }
        if active && self.done_since.take().is_some() {
            self.last = None;
            self.last_prog = None;
        }
        if finished && self.done_since.is_none() {
            self.done_since = Some(now_s);
            self.done_t = anim_t;
            self.done_fin = tod_min;
            self.reset_playhead();
        }
        if let Some(ds) = self.done_since {
            if now_s - ds <= DONE_HOLD_S {
                let known = self.last.is_some();
                let (name, steps) = self
                    .last
                    .clone()
                    .unwrap_or_else(|| ("Washer".to_string(), Vec::new()));
                let tot: f64 = steps.iter().map(|s| s.1).sum();
                return Some(WasherView {
                    name,
                    steps,
                    elapsed: tot,
                    rem: 0.0,
                    known,
                    done: true,
                    done_t: self.done_t,
                    fin_min: self.done_fin,
                    clk,
                });
            } else if !finished {
                self.done_since = None;
            }
        }
        if !active {
            self.reset_playhead();
            self.last = None;
            self.last_prog = None;
            return None;
        }
        let el_min = raw.elapsed_s / 60.0;
        let prog: &str = if null_prog {
            self.last_prog.as_deref().unwrap_or("")
        } else {
            pl
        };
        let total = if detecting {
            None
        } else {
            raw.total_min
                .filter(|v| *v > 0.0)
                .or_else(|| progs::lookup(prog).map(|(_, s)| s.iter().map(|x| x.1).sum()))
        };
        let Some(total) = total else {
            self.reset_playhead();
            let (_, steps) = progs::segments("autosoak30", 70.0);
            let mut v = WasherView::from_ref("autosoak30", el_min, false, false, 0.0);
            v.steps = steps;
            v.clk = clk;
            v.fin_min = tod_min;
            return Some(v);
        };
        if let Some(prev) = self.last_elapsed_s {
            if prev - raw.elapsed_s > 300.0 {
                self.prev_p = 0.0;
            }
        }
        self.last_elapsed_s = Some(raw.elapsed_s);
        self.prev_p = f64::max(self.prev_p, clamp(el_min / total, 0.0, 1.0));
        // Segments only change with the program or its total; the clone below is the one
        // per-frame copy.
        let hit = self.seg_total == Some(total.to_bits())
            && self.last.is_some()
            && self.last_prog.as_deref() == Some(prog);
        if !hit {
            self.last = Some(progs::segments(prog, total));
            self.seg_total = Some(total.to_bits());
        }
        if !null_prog && self.last_prog.as_deref() != Some(prog) {
            self.last_prog = Some(prog.to_string());
        }
        let (name, steps) = self.last.clone().unwrap_or_default();
        let rem = raw.remaining_min.unwrap_or(total - el_min);
        Some(WasherView {
            name,
            steps,
            elapsed: lerp(0.0, total, self.prev_p),
            rem,
            known: true,
            done: false,
            done_t: 0.0,
            fin_min: tod_min + m::round(f64::max(rem, 0.0)) as i32,
            clk,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::color::{finish_frame, floor_pass, FloorMemo};
    use serde_json::Value;

    fn raw<'a>(
        program: &'a str,
        state: &'a str,
        el_s: f64,
        total: Option<f64>,
        rem: Option<f64>,
    ) -> WasherRaw<'a> {
        WasherRaw {
            program,
            state,
            elapsed_s: el_s,
            total_min: total,
            remaining_min: rem,
        }
    }
    fn up(sm: &mut WasherSm, r: &WasherRaw, now: f64) -> Option<WasherView> {
        sm.update(r, now, 0.0, 600, ClockCfg::default())
    }

    #[test]
    fn idle_and_detecting() {
        let mut sm = WasherSm::new();
        assert!(up(&mut sm, &raw("off", "off", 0.0, None, None), 0.0).is_none());
        let v = up(
            &mut sm,
            &raw("detecting...", "running", 125.0, None, None),
            1.0,
        )
        .unwrap();
        assert!(!v.known && !v.done);
        assert_eq!(m::floor(v.elapsed), 2.0);
    }

    #[test]
    fn playhead_monotonic_and_reset() {
        let mut sm = WasherSm::new();
        let a = up(
            &mut sm,
            &raw("Cottons Medium", "running", 1200.0, Some(35.0), Some(15.0)),
            0.0,
        )
        .unwrap();
        assert!(a.known && (a.elapsed - 20.0).abs() < 1e-9);
        // small backwards jitter keeps the playhead
        let b = up(
            &mut sm,
            &raw("Cottons Medium", "running", 1100.0, Some(35.0), Some(16.0)),
            1.0,
        )
        .unwrap();
        assert!((b.elapsed - 20.0).abs() < 1e-9);
        // drop > 300 s resets
        let c = up(
            &mut sm,
            &raw("Cottons Medium", "running", 600.0, Some(35.0), Some(25.0)),
            2.0,
        )
        .unwrap();
        assert!((c.elapsed - 10.0).abs() < 1e-9);
    }

    #[test]
    fn finishing_and_total_scaling() {
        let mut sm = WasherSm::new();
        let v = up(
            &mut sm,
            &raw("Autosoak 30", "running", 4150.0, Some(70.0), Some(0.0)),
            0.0,
        )
        .unwrap();
        assert!(v.rem < 1.0 && !v.done);
        assert_eq!(v.fin_min, 600);
        let v = up(
            &mut sm,
            &raw("Cottons Heavy", "running", 60.0, Some(80.0), None),
            1.0,
        )
        .unwrap();
        assert!((v.total() - 80.0).abs() < 1e-9);
        assert!((v.rem - 79.0).abs() < 1e-9);
        assert_eq!(v.fin_min, 679);
    }

    #[test]
    fn unknown_program_one_segment() {
        let mut sm = WasherSm::new();
        let v = up(
            &mut sm,
            &raw("Quick Wash", "running", 0.0, Some(20.0), None),
            0.0,
        )
        .unwrap();
        assert_eq!((v.steps.len(), v.name.as_str()), (1, "Quick Wash"));
        assert_eq!(v.total(), 20.0);
    }

    #[test]
    fn done_hold_and_new_cycle() {
        let mut sm = WasherSm::new();
        up(
            &mut sm,
            &raw("Cottons Medium", "running", 600.0, Some(35.0), None),
            0.0,
        );
        let d = up(
            &mut sm,
            &raw("Cottons Medium", "finished", 2100.0, Some(35.0), None),
            10.0,
        )
        .unwrap();
        assert!(d.done && d.name == "Cottons Medium");
        // off/idle still holds
        assert!(
            up(&mut sm, &raw("off", "off", 0.0, None, None), 1000.0)
                .unwrap()
                .done
        );
        // expires after 30 min
        assert!(up(&mut sm, &raw("off", "off", 0.0, None, None), 10.0 + 1801.0).is_none());
        // finished that stays finished does not re-arm the hold
        let mut sm2 = WasherSm::new();
        assert!(
            up(&mut sm2, &raw("x", "finished", 0.0, None, None), 0.0)
                .unwrap()
                .done
        );
        assert!(up(&mut sm2, &raw("x", "finished", 0.0, None, None), 1900.0).is_none());
        // new cycle clears hold
        let mut sm = WasherSm::new();
        up(
            &mut sm,
            &raw("Cottons Medium", "finished", 2100.0, None, None),
            0.0,
        )
        .unwrap();
        let v = up(
            &mut sm,
            &raw("detecting...", "running", 5.0, None, None),
            60.0,
        )
        .unwrap();
        assert!(!v.done && !v.known);
    }

    #[test]
    fn done_without_last_is_unknown() {
        let mut sm = WasherSm::new();
        let v = up(&mut sm, &raw("x", "finished", 0.0, None, None), 0.0).unwrap();
        assert!(v.done && !v.known && v.total() == 0.0);
        // previous cycle's program does not leak into the next cycle's Done
        let mut sm = WasherSm::new();
        up(
            &mut sm,
            &raw("Cottons Medium", "running", 600.0, Some(35.0), None),
            0.0,
        );
        up(&mut sm, &raw("off", "off", 0.0, None, None), 1.0);
        let v = up(&mut sm, &raw("x", "finished", 0.0, None, None), 2.0).unwrap();
        assert!(v.done && !v.known);
        let mut cv = Canvas::new();
        render(&mut cv, 0.0, &v);
        strip(0.0, &v);
    }

    #[test]
    fn null_program_while_running() {
        for null in ["unknown", "unavailable"] {
            let mut sm = WasherSm::new();
            // never locked: Detecting view, scene stays up
            let v = up(&mut sm, &raw(null, "running", 125.0, None, None), 0.0).unwrap();
            assert!(!v.known && !v.done);
            // locked this cycle: keep program
            up(
                &mut sm,
                &raw("Cottons Medium", "running", 600.0, Some(35.0), None),
                1.0,
            );
            let v = up(&mut sm, &raw(null, "ending", 660.0, Some(35.0), None), 2.0).unwrap();
            assert!(v.known && v.name == "Cottons Medium");
            // off state with null program: inactive
            assert!(up(&mut sm, &raw(null, "off", 0.0, None, None), 3.0).is_none());
            // and the lock does not survive the reset
            let v = up(&mut sm, &raw(null, "running", 10.0, None, None), 4.0).unwrap();
            assert!(!v.known);
        }
    }

    #[test]
    fn matches_fixtures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("lw-ref");
        let sc: Value =
            serde_json::from_slice(&std::fs::read(dir.join("scenarios.json")).unwrap()).unwrap();
        let mut n = 0;
        for s in sc["scenarios"].as_array().unwrap() {
            if s["scene"] != "washer" {
                continue;
            }
            n += 1;
            let id = s["id"].as_str().unwrap();
            let (t, warm) = (
                s["t"].as_f64().unwrap(),
                s["warmup"].as_u64().unwrap() as i32,
            );
            let st = &s["state"];
            let done_t = t - warm as f64 * 0.05;
            let v = WasherView::from_ref(
                st["program"].as_str().unwrap(),
                st["elapsed"].as_f64().unwrap(),
                st["known"].as_bool().unwrap(),
                st["done"].as_bool().unwrap(),
                done_t,
            );
            let mut cv = Canvas::new();
            render(&mut cv, t, &v);
            finish_frame(&mut cv.fb, LINT);
            floor_pass(&mut cv.fb, 0.22, 1.0, 0.0, false, &mut FloorMemo::new());
            let img = image::load_from_memory(
                &std::fs::read(dir.join(format!("fixtures/{id}.png"))).unwrap(),
            )
            .unwrap()
            .to_rgb8();
            let bad = img
                .as_raw()
                .iter()
                .zip(&cv.fb)
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(bad, 0, "{id}: {bad} bytes differ");
            let sj: Value = serde_json::from_slice(
                &std::fs::read(dir.join(format!("fixtures/{id}.strip.json"))).unwrap(),
            )
            .unwrap();
            let want: Vec<[u8; 3]> = sj["strip"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| [0, 1, 2].map(|i| c[i].as_u64().unwrap() as u8))
                .collect();
            assert_eq!(strip(t, &v), want, "{id} strip");
        }
        assert_eq!(n, 5);
    }
}
