//! Bitmap fonts and text/clock helpers (REF L144-326).

use super::canvas::Canvas;
use super::color::{mix, scl, Rgb};
use super::fonts_data::{GlyphDef, GLYPH, GLYPH_H, MOTE, MOTE_H, SLAB, SLAB_H};
use super::fonts_ext::{GLYPH_EXT, MOTE_EXT};
use super::tween::ease;
use crate::lw::m;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FontId {
    Mote,
    Glyph,
    Slab,
}

struct Glyph {
    w: usize,
    d: Vec<u8>,
}

struct Font {
    h: usize,
    tr: usize,
    up: bool,
    bevel: bool,
    g: HashMap<char, Glyph>,
    /// Resolved glyph per ASCII char (fallback chain applied); index into `list`, 0 = blank.
    asc: [u16; 128],
    /// `list[0]` is the blank 3-wide glyph.
    list: Vec<Glyph>,
}

fn resolve(g: &HashMap<char, Glyph>, up: bool, ch: char) -> Option<char> {
    let upper = || {
        if !up {
            return None;
        }
        let mut u = ch.to_uppercase();
        match (u.next(), u.next()) {
            (Some(c), None) if g.contains_key(&c) => Some(c),
            _ => None,
        }
    };
    if g.contains_key(&ch) {
        return Some(ch);
    }
    upper()
        .or_else(|| g.contains_key(&' ').then_some(' '))
        .or_else(|| g.contains_key(&'?').then_some('?'))
}

fn build(defs: &[GlyphDef], ext: &[GlyphDef], h: usize, up: bool, bevel: bool) -> Font {
    let g = defs
        .iter()
        .chain(ext)
        .map(|&(ch, w, d)| {
            (
                ch,
                Glyph {
                    w,
                    d: d.bytes().map(|b| b - b'0').collect(),
                },
            )
        })
        .collect();
    let mut asc = [0u16; 128];
    let mut list = vec![Glyph {
        w: 3,
        d: vec![0; 3 * h],
    }];
    for (i, a) in asc.iter_mut().enumerate() {
        if let Some(gl) = resolve(&g, up, i as u8 as char).and_then(|c| g.get(&c)) {
            list.push(Glyph {
                w: gl.w,
                d: gl.d.clone(),
            });
            *a = (list.len() - 1) as u16;
        }
    }
    Font {
        h,
        tr: 1,
        up,
        bevel,
        g,
        asc,
        list,
    }
}

fn font(id: FontId) -> &'static Font {
    static F: OnceLock<[Font; 3]> = OnceLock::new();
    let f = F.get_or_init(|| {
        [
            build(MOTE, MOTE_EXT, MOTE_H, true, false),
            build(GLYPH, GLYPH_EXT, GLYPH_H, false, false),
            build(SLAB, &[], SLAB_H, false, true),
        ]
    });
    &f[id as usize]
}

/// Rendered bitmap (REF `grid`), scaled by `sc`.
struct Grid {
    w: usize,
    h: usize,
    d: Vec<u8>,
}

fn glyph_of(f: &Font, ch: char) -> &Glyph {
    if (ch as u32) < 128 {
        &f.list[f.asc[ch as usize] as usize]
    } else {
        resolve(&f.g, f.up, ch)
            .and_then(|c| f.g.get(&c))
            .unwrap_or(&f.list[0])
    }
}

/// Unscaled pixel width of `chars`, without rasterizing.
fn advance(f: &Font, chars: impl Iterator<Item = char>) -> usize {
    chars
        .enumerate()
        .map(|(i, ch)| glyph_of(f, ch).w + if i > 0 { f.tr } else { 0 })
        .sum()
}

fn grid(f: &Font, s: &str, sc: usize) -> Grid {
    let glyph = |ch| glyph_of(f, ch);
    let w = advance(f, s.chars());
    let h = f.h;
    let mut d = vec![0u8; (w * h).max(1)];
    let mut x = 0;
    for ch in s.chars() {
        let g = glyph(ch);
        for j in 0..h {
            for k in 0..g.w {
                if g.d[j * g.w + k] != 0 {
                    d[j * w + x + k] = 1;
                }
            }
        }
        x += g.w + f.tr;
    }
    if sc > 1 {
        let (w2, h2) = (w * sc, h * sc);
        let mut d2 = vec![0u8; (w2 * h2).max(1)];
        for y in 0..h2 {
            for xx in 0..w2 {
                d2[y * w2 + xx] = d[(y / sc) * w + xx / sc];
            }
        }
        Grid {
            w: w2,
            h: h2,
            d: d2,
        }
    } else {
        Grid { w, h, d }
    }
}

/// True when the text fonts (Mote, Glyph) have a glyph for `ch` (no `?` or blank fallback).
pub fn renderable(ch: char) -> bool {
    (0..2).all(|i| {
        let f = &font_by_index(i);
        f.g.contains_key(&ch)
            || (f.up && {
                let mut u = ch.to_uppercase();
                matches!((u.next(), u.next()), (Some(c), None) if f.g.contains_key(&c))
            })
    })
}

fn font_by_index(i: usize) -> &'static Font {
    font([FontId::Mote, FontId::Glyph, FontId::Slab][i])
}

pub fn measure(id: FontId, s: &str, sc: usize) -> usize {
    advance(font(id), s.chars()) * sc.max(1)
}

/// Width of `s` with every digit as wide as `0`, so it holds still while digits change.
pub fn measure_stable(id: FontId, s: &str) -> usize {
    let zero = |c: char| if c.is_ascii_digit() { '0' } else { c };
    advance(font(id), s.chars().map(zero))
}

pub fn height(id: FontId) -> usize {
    font(id).h
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Left,
    Right,
    Center,
}

#[derive(Clone, Copy, Debug)]
pub struct TextOpts {
    pub align: Align,
    pub outline: Option<Rgb>,
    pub glow: bool,
    pub glow_color: Option<Rgb>,
    pub shadow: bool,
    pub scale: usize,
    pub a: f64,
    pub bevel: bool,
}

impl Default for TextOpts {
    fn default() -> Self {
        TextOpts {
            align: Align::Left,
            outline: None,
            glow: false,
            glow_color: None,
            shadow: false,
            scale: 1,
            a: 1.0,
            bevel: true,
        }
    }
}

#[cfg(any(test, feature = "sim"))]
thread_local! {
    static SEAMLOG: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// Starts collecting text that crosses the panel seam (x 63..65) on this thread.
#[cfg(any(test, feature = "sim"))]
pub fn seamlog_start() {
    SEAMLOG.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Stops collecting and returns the entries.
#[cfg(any(test, feature = "sim"))]
pub fn seamlog_take() -> Vec<String> {
    SEAMLOG.with(|s| s.borrow_mut().take().unwrap_or_default())
}

/// Records a run of `w` px at (`x`, `y`) when it crosses the panel seam (test / sim builds only).
#[cfg_attr(not(any(test, feature = "sim")), allow(unused_variables))]
pub fn seam_note(cv: &Canvas, tag: &str, s: &str, x: f64, w: usize, y: f64) {
    #[cfg(any(test, feature = "sim"))]
    if x.max(cv.clip.x0) <= 63.0 && (x + w as f64).min(cv.clip.x1) >= 65.0 {
        SEAMLOG.with(|l| {
            if let Some(v) = l.borrow_mut().as_mut() {
                v.push(format!("{tag}:{s}@{x},{y}"));
            }
        });
    }
}

pub fn text(cv: &mut Canvas, id: FontId, s: &str, x: f64, y: f64, col: Rgb, o: &TextOpts) -> usize {
    text_fn(cv, id, s, x, y, &|_, _| col, o)
}

/// REF `text` with a per-cell colour function `col(i, j)`.
pub fn text_fn(
    cv: &mut Canvas,
    id: FontId,
    s: &str,
    x: f64,
    y: f64,
    col: &dyn Fn(i32, i32) -> Rgb,
    o: &TextOpts,
) -> usize {
    let f = font(id);
    let g = grid(f, s, o.scale.max(1));
    let (w, h, d) = (g.w, g.h, &g.d);
    let a = o.a;
    let mut x = x;
    match o.align {
        Align::Right => x -= w as f64,
        Align::Center => x -= (w >> 1) as f64,
        Align::Left => {}
    }
    let x = m::round(x);
    let y = m::round(y);
    #[cfg(any(test, feature = "sim"))]
    if id != FontId::Slab && x.max(cv.clip.x0) <= 63.0 && (x + w as f64).min(cv.clip.x1) >= 65.0 {
        SEAMLOG.with(|l| {
            if let Some(v) = l.borrow_mut().as_mut() {
                v.push(format!("{:?}:{}@{},{}", id, s, x, y));
            }
        });
    }
    let at = |i: i32, j: i32| -> bool {
        i >= 0
            && j >= 0
            && (i as usize) < w
            && (j as usize) < h
            && d[j as usize * w + i as usize] == 1
    };
    if o.outline.is_some() || o.glow || o.shadow {
        for j in -1..=(h as i32) {
            for i in -1..=(w as i32) {
                if at(i, j) {
                    continue;
                }
                let (px, py) = (x + i as f64, y + j as f64);
                if o.shadow && at(i - 1, j - 1) {
                    cv.px(px, py, [0, 0, 0], 0.7 * a);
                }
                let ring8 = at(i - 1, j)
                    || at(i + 1, j)
                    || at(i, j - 1)
                    || at(i, j + 1)
                    || at(i - 1, j - 1)
                    || at(i + 1, j - 1)
                    || at(i - 1, j + 1)
                    || at(i + 1, j + 1);
                if let (Some(oc), true) = (o.outline, ring8) {
                    cv.px(px, py, oc, a);
                } else if o.glow && (at(i - 1, j) || at(i + 1, j) || at(i, j - 1) || at(i, j + 1)) {
                    cv.px(px, py, o.glow_color.unwrap_or_else(|| col(0, 0)), 0.35 * a);
                }
            }
        }
    }
    let bev = f.bevel && o.bevel;
    for j in 0..h as i32 {
        for i in 0..w as i32 {
            if d[j as usize * w + i as usize] != 1 {
                continue;
            }
            let mut c = col(i, j);
            if bev {
                if !at(i, j - 1) {
                    c = mix(c, [255, 255, 255], 0.18);
                } else if !at(i, j + 1) {
                    c = scl(c, 0.78);
                }
            }
            cv.px(x + i as f64, y + j as f64, c, a);
        }
    }
    w
}

#[allow(clippy::too_many_arguments)]
pub fn marquee(
    cv: &mut Canvas,
    id: FontId,
    s: &str,
    x: f64,
    y: f64,
    w: f64,
    col: Rgb,
    t: f64,
    o: &TextOpts,
) {
    let tw = measure(id, s, o.scale) as f64;
    if tw <= w {
        text(cv, id, s, x, y, col, o);
        return;
    }
    let l = tw - w + 4.0;
    let cyc = 3.0 + l / 20.0;
    let p = t % cyc;
    let off = if p < 1.5 {
        0.0
    } else {
        l.min(m::floor((p - 1.5) * 20.0))
    };
    let saved = cv.clip;
    cv.set_clip(
        saved.x0.max(x),
        saved.y0.max(y - 1.0),
        w.min(saved.x1 - x),
        16.0,
    );
    text(cv, id, s, x - off, y, col, o);
    cv.clip = saved;
}

pub fn fmt_time(sec: f64) -> String {
    let sec = m::floor(sec).max(0.0) as i64;
    format!("{}:{:02}", sec / 60, sec % 60)
}

// ---------- clock helpers (REF L300-326) ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Colon {
    Steady,
    Blink,
}

#[derive(Clone, Copy, Debug)]
pub struct ClockCfg {
    pub h12: bool,
    pub seconds: bool,
    pub lead0: bool,
    pub colon: Colon,
}

impl Default for ClockCfg {
    /// REF `CLKD`.
    fn default() -> Self {
        ClockCfg {
            h12: true,
            seconds: false,
            lead0: false,
            colon: Colon::Steady,
        }
    }
}

fn hour_val(hh: i32, k: &ClockCfg) -> i32 {
    if k.h12 {
        match hh % 12 {
            0 => 12,
            v => v,
        }
    } else {
        hh
    }
}

fn hour_str(hh: i32, k: &ClockCfg) -> String {
    let h = hour_val(hh, k);
    if k.lead0 && h < 10 {
        format!("0{h}")
    } else {
        h.to_string()
    }
}

/// Stable layout box (width, height) of an unscaled [`draw_clock`].
pub fn clock_box(hh: i32, k: &ClockCfg) -> (usize, usize) {
    let two = k.lead0 || hour_val(hh, k) >= 10;
    let sw = measure(FontId::Slab, if two { "00:00" } else { "0:00" }, 1);
    let mut ex = 0;
    let mut h = height(FontId::Slab);
    if k.h12 {
        ex = measure(FontId::Mote, "PM", 1);
    }
    if k.seconds {
        ex = ex.max(measure(FontId::Glyph, "00", 1));
        h = h.max(8 + height(FontId::Glyph));
    }
    (sw + if ex > 0 { 3 + ex } else { 0 }, h)
}

fn colon_on(k: &ClockCfg, t: f64, force: bool) -> bool {
    force || k.colon != Colon::Blink || (m::floor(t * 2.0) as i64) % 2 == 0
}

pub fn clock_small(mins: i32, k: &ClockCfg) -> String {
    let hh = (mins / 60) % 24;
    let mm = mins % 60;
    let ap = if k.h12 {
        if hh >= 12 {
            "PM"
        } else {
            "AM"
        }
    } else {
        ""
    };
    format!("{}:{:02}{}", hour_str(hh, k), mm, ap)
}

#[derive(Clone, Copy, Debug)]
pub struct ClockOpts {
    pub center: bool,
    pub scale: usize,
    pub steady: bool,
    /// Seconds since the last wall-clock second boundary; digits roll while it is inside
    /// the transition window. `INFINITY` (default) disables rolling; `steady` also does.
    pub since: f64,
    pub fx: TextOpts,
}

impl Default for ClockOpts {
    fn default() -> Self {
        ClockOpts {
            center: false,
            scale: 1,
            steady: false,
            since: f64::INFINITY,
            fx: TextOpts::default(),
        }
    }
}

/// Odometer roll: 220 ms per digit, each digit to the left starting 40 ms later.
const ROLL_S: f64 = 0.22;
const STAGGER_S: f64 = 0.04;

fn prev_second(hh: i32, mm: i32, ss: i32) -> (i32, i32, i32) {
    if ss > 0 {
        (hh, mm, ss - 1)
    } else if mm > 0 {
        (hh, mm - 1, 59)
    } else {
        ((hh + 23) % 24, 59, 59)
    }
}

/// `H:MM` (or `HH:MM`) into `b`; returns the length.
fn clock_bytes(h: i32, mm: i32, lead0: bool, colon: u8, b: &mut [u8; 5]) -> usize {
    let mut n = 0;
    if h >= 10 {
        b[n] = b'0' + (h / 10) as u8;
        n += 1;
    } else if lead0 {
        b[n] = b'0';
        n += 1;
    }
    b[n] = b'0' + (h % 10) as u8;
    b[n + 1] = colon;
    b[n + 2] = b'0' + (mm / 10) as u8;
    b[n + 3] = b'0' + (mm % 10) as u8;
    n + 4
}

/// Draw `cur` scrolled up into the cell `[x, x+w) x [y, y+h)` while `prev` scrolls out; `p` 0..1.
#[allow(clippy::too_many_arguments)]
fn roll_cell(
    cv: &mut Canvas,
    id: FontId,
    cur: &str,
    prev: Option<&str>,
    x: f64,
    y: f64,
    (w, h): (usize, usize),
    col: Rgb,
    op: &TextOpts,
    p: f64,
) {
    let (x, y) = (m::round(x), m::round(y));
    let Some(prev) = prev else {
        text(cv, id, cur, x, y, col, op);
        return;
    };
    let dy = m::round(p * h as f64);
    let saved = cv.clip;
    let (x1, y1) = (saved.x1.min(x + w as f64), saved.y1.min(y + h as f64));
    let (x0, y0) = (saved.x0.max(x), saved.y0.max(y));
    cv.set_clip(x0, y0, x1 - x0, y1 - y0);
    if p < 1.0 {
        text(cv, id, prev, x, y - dy, col, op);
    }
    text(cv, id, cur, x, y + h as f64 - dy, col, op);
    cv.clip = saved;
}

/// Slab clock; 12h adds Mote AM/PM top-right, seconds sit bottom-right. Returns total width.
#[allow(clippy::too_many_arguments)]
pub fn draw_clock(
    cv: &mut Canvas,
    x: f64,
    y: f64,
    hh: i32,
    mm: i32,
    ss: i32,
    k: &ClockCfg,
    t: f64,
    col: Rgb,
    o: &ClockOpts,
) -> usize {
    let sc = o.scale.max(1);
    let s = format!(
        "{}{}{:02}",
        hour_str(hh, k),
        if colon_on(k, t, o.steady) { ':' } else { ' ' },
        mm
    );
    let sf = if sc == 1 { FontId::Glyph } else { FontId::Mote };
    let sw = measure(FontId::Slab, &s, sc);
    let mut ex = 0;
    let gap = if sc > 1 { 4 } else { 3 };
    if k.h12 {
        ex = measure(FontId::Mote, "PM", 1);
    }
    if k.seconds {
        ex = ex.max(measure(sf, "00", 1));
    }
    let total = sw + if ex > 0 { gap + ex } else { 0 };
    let mut x = x;
    if o.center {
        x -= (total >> 1) as f64;
    }
    let op = TextOpts {
        scale: sc,
        align: Align::Left,
        ..o.fx
    };
    // Odometer plan: per-digit start rank (0 = rightmost changing digit), or `None`.
    let mut cb = [0u8; 5];
    let mut pb = [0u8; 5];
    let (mut cl, mut pl) = (0, 0);
    let mut rk = [None::<u8>; 5];
    let mut sk = [None::<u8>; 2];
    let mut n = 0u8;
    if !o.steady && o.since.is_finite() && o.since >= 0.0 {
        let (ph, pm, ps) = prev_second(hh, mm, ss);
        let colon = if colon_on(k, t, o.steady) { b':' } else { b' ' };
        let lead0 = k.lead0;
        cl = clock_bytes(hour_val(hh, k), mm, lead0, colon, &mut cb);
        pl = clock_bytes(hour_val(ph, k), pm, lead0, colon, &mut pb);
        if k.seconds {
            for d in [1usize, 0] {
                let (c, q) = (
                    if d == 0 { ss / 10 } else { ss % 10 },
                    if d == 0 { ps / 10 } else { ps % 10 },
                );
                if c != q {
                    sk[d] = Some(n);
                    n += 1;
                }
            }
        }
        for i in (0..cl).rev() {
            let q = (i + pl).checked_sub(cl).map_or(b' ', |j| pb[j]);
            if cb[i].is_ascii_digit() && cb[i] != q {
                rk[i] = Some(n);
                n += 1;
            }
        }
        if n == 0 || o.since >= ROLL_S + STAGGER_S * f64::from(n - 1) {
            n = 0;
        }
    }
    let prog = |r: u8| ease((o.since - STAGGER_S * f64::from(r)) / ROLL_S);
    if n == 0 {
        text(cv, FontId::Slab, &s, x, y, col, &op);
    } else {
        let sf_ = font(FontId::Slab);
        let (ch, tr) = (sf_.h * sc, sf_.tr * sc);
        for i in 0..cl {
            let cx = x + (measure(FontId::Slab, &s[..i], sc) + if i > 0 { tr } else { 0 }) as f64;
            let cur = core::str::from_utf8(&cb[i..=i]).unwrap_or(" ");
            let w = measure(FontId::Slab, cur, sc);
            let prev = rk[i].map(|_| {
                (i + pl)
                    .checked_sub(cl)
                    .map_or(" ", |j| core::str::from_utf8(&pb[j..=j]).unwrap_or(" "))
            });
            let p = rk[i].map_or(1.0, prog);
            roll_cell(cv, FontId::Slab, cur, prev, cx, y, (w, ch), col, &op, p);
        }
    }
    if ex > 0 {
        let ax = x + (sw + gap) as f64;
        let o2 = TextOpts {
            outline: o.fx.outline,
            ..TextOpts::default()
        };
        if k.h12 {
            let ap = if hh >= 12 { "PM" } else { "AM" };
            text(cv, FontId::Mote, ap, ax, y, col, &o2);
        }
        if k.seconds {
            let sy = if sc == 1 {
                y + 8.0
            } else {
                y + (15 * sc) as f64 - 5.0
            };
            let sc2 = mix(col, [0, 0, 0], 0.25);
            let st = format!("{ss:02}");
            if n == 0 {
                text(cv, sf, &st, ax, sy, sc2, &o2);
            } else {
                let ps = prev_second(hh, mm, ss).2;
                let pst = [b'0' + (ps / 10) as u8, b'0' + (ps % 10) as u8];
                let (fh, ftr) = (font(sf).h, font(sf).tr);
                for d in 0..2 {
                    let dx = ax + (measure(sf, &st[..d], 1) + if d > 0 { ftr } else { 0 }) as f64;
                    let cur = &st[d..=d];
                    let w = measure(sf, cur, 1);
                    let prev = sk[d].map(|_| core::str::from_utf8(&pst[d..=d]).unwrap_or(" "));
                    let p = sk[d].map_or(1.0, prog);
                    roll_cell(cv, sf, cur, prev, dx, sy, (w, fh), sc2, &o2, p);
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        use FontId::*;
        // Hand-derived from REF glyph tables (sum of glyph widths + 1px tracking).
        assert_eq!(measure(Mote, "ABCDEFGHIJKLMNOPQRSTUVWXYZ", 1), 26 * 3 + 25);
        assert_eq!(measure(Mote, "H14", 1), 3 * 3 + 2);
        assert_eq!(measure(Mote, "h14", 1), 11); // upper-case fallback
        assert_eq!(measure(Mote, "PM", 1), 7);
        assert_eq!(measure(Glyph, "The quick brown fox", 1), 99);
        assert_eq!(measure(Slab, "0123456789", 1), 9 * 8 + 6 + 9 + 9);
        assert_eq!(measure(Slab, "12:34", 1), 6 + 9 + 2 + 9 + 9 + 4);
        assert_eq!(measure(Slab, "12:34", 2), (6 + 9 + 2 + 9 + 9 + 4) * 2);
        assert_eq!(measure(Mote, "", 1), 0);
        assert_eq!(measure(Mote, "~", 1), 2); // falls back to space
    }

    fn clock_frame(hh: i32, mm: i32, ss: i32, o: &ClockOpts) -> Vec<u8> {
        let mut cv = Canvas::new();
        let k = ClockCfg {
            seconds: true,
            ..ClockCfg::default()
        };
        draw_clock(&mut cv, 4.0, 4.0, hh, mm, ss, &k, 0.0, [255, 255, 255], o);
        cv.fb
    }

    #[test]
    fn odometer_roll() {
        let st = ClockOpts::default();
        let at = |since| ClockOpts { since, ..st };
        let (cur, prev) = (clock_frame(10, 5, 0, &st), clock_frame(10, 4, 59, &st));
        let mid = clock_frame(10, 5, 0, &at(0.1));
        assert_ne!(mid, cur);
        assert_ne!(mid, prev);
        // Start of the window shows the old digits; the end equals the static frame.
        assert_eq!(clock_frame(10, 5, 0, &at(0.0)), prev);
        let end = ROLL_S + STAGGER_S * 6.0;
        assert_eq!(clock_frame(10, 5, 0, &at(end)), cur);
        assert_eq!(clock_frame(10, 5, 0, &at(0.45)), cur);
        // Only seconds change mid-minute: still rolls.
        assert_ne!(clock_frame(10, 5, 7, &at(0.1)), clock_frame(10, 5, 7, &st));
        // Scaled clocks roll too.
        let sc = ClockOpts { scale: 2, ..st };
        let s2 = |since| clock_frame(10, 5, 0, &ClockOpts { since, ..sc });
        assert_ne!(s2(0.1), clock_frame(10, 5, 0, &sc));
        assert_eq!(s2(0.5), clock_frame(10, 5, 0, &sc));
    }

    #[test]
    fn odometer_hour_gains_digit() {
        // 9:59:59 -> 10:00:00: the new leading "1" cell rolls in from blank, not from a stale "9".
        let at0 = ClockOpts {
            since: 0.0,
            ..ClockOpts::default()
        };
        let fb = clock_frame(10, 0, 0, &at0);
        let (w, h) = (measure(FontId::Slab, "1", 1), font(FontId::Slab).h);
        for y in 4..4 + h {
            for x in 4..4 + w {
                let i = (y * crate::lw::gfx::canvas::W + x) * 3;
                assert_eq!(&fb[i..i + 3], &[0, 0, 0], "leading cell lit at ({x},{y})");
            }
        }
    }

    #[test]
    fn odometer_night_is_instant() {
        let st = ClockOpts {
            steady: true,
            ..ClockOpts::default()
        };
        let rolled = ClockOpts { since: 0.1, ..st };
        assert_eq!(clock_frame(10, 5, 0, &rolled), clock_frame(10, 5, 0, &st));
    }

    #[test]
    fn clock_strings() {
        let k = ClockCfg::default();
        assert_eq!(clock_small(23 * 60 + 5, &k), "11:05PM");
        assert_eq!(clock_small(0, &k), "12:00AM");
        let k2 = ClockCfg {
            h12: false,
            lead0: true,
            ..k
        };
        assert_eq!(clock_small(5 * 60 + 7, &k2), "05:07");
        assert_eq!(fmt_time(65.9), "1:05");
    }
}
