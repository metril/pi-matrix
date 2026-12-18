//! 12 px line for text the 5x7 fonts cannot draw: CJK from the embedded Fusion Pixel 12px subset
//! (OFL-1.1, see THIRD_PARTY.md) and colour emoji from Twemoji (CC-BY 4.0) scaled to 12x12.
//! Both blobs are zlib streams in the binary, inflated into RAM on first use (about 0.4 MB for the
//! font and 55 KB for the emoji); nothing is read from disk. Rows: 0..=12, baseline row 10.
//! Characters the blob lacks (e.g. `€`) are drawn with the Glyph font on the same baseline.

use super::canvas::Canvas;
use super::color::Rgb;
use super::font::{renderable, seam_note, Align, FontId, TextOpts};
use crate::lw::m;
use flate2::read::ZlibDecoder;
use std::io::Read;
use std::sync::OnceLock;

/// Rows of one line (ink rows 0..=11, descenders to 12).
pub const LINE_H: usize = 13;
/// Row of the baseline.
const BASE: usize = 10;
/// Emoji cell width including the gap.
const EMOJI_ADV: usize = 13;

struct Cjk {
    raw: Vec<u8>,
    n: usize,
    /// Byte offset of each glyph's bitmap in `raw`.
    off: Vec<u32>,
}

struct Emoji {
    pal: Vec<Rgb>,
    cps: Vec<u32>,
    px: Vec<u8>,
}

fn inflate(z: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    ZlibDecoder::new(z)
        .read_to_end(&mut v)
        .expect("embedded blob is valid zlib");
    v
}

fn u32le(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn cjk() -> &'static Cjk {
    static C: OnceLock<Cjk> = OnceLock::new();
    C.get_or_init(|| {
        let raw = inflate(include_bytes!("../../../assets/cjk12.bin"));
        let n = u32le(&raw, 0) as usize;
        let mut off = Vec::with_capacity(n);
        let mut o = 4 + 5 * n;
        for i in 0..n {
            off.push(o as u32);
            o += (LINE_H * raw[8 + 5 * i] as usize).div_ceil(8);
        }
        Cjk { raw, n, off }
    })
}

fn emoji() -> &'static Emoji {
    static E: OnceLock<Emoji> = OnceLock::new();
    E.get_or_init(|| {
        let raw = inflate(include_bytes!("../../../assets/emoji12.bin"));
        let p = raw[0] as usize;
        let pal = (0..p)
            .map(|i| [raw[1 + 3 * i], raw[2 + 3 * i], raw[3 + 3 * i]])
            .collect();
        let at = 1 + 3 * p;
        let n = u16::from_le_bytes([raw[at], raw[at + 1]]) as usize;
        let cps = (0..n).map(|i| u32le(&raw, at + 2 + 4 * i)).collect();
        Emoji {
            pal,
            cps,
            px: raw[at + 2 + 4 * n..].to_vec(),
        }
    })
}

fn cjk_idx(c: char) -> Option<usize> {
    let f = cjk();
    let (mut lo, mut hi) = (0, f.n);
    while lo < hi {
        let mid = (lo + hi) / 2;
        match u32le(&f.raw, 4 + 5 * mid).cmp(&(c as u32)) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
        }
    }
    None
}

/// Cheap pre-check so plain text never inflates the emoji blob.
fn emoji_range(c: char) -> bool {
    matches!(c as u32, 0x203C..=0x3299 | 0x1F000..=0x1FAFF)
}

fn emoji_idx(c: char) -> Option<usize> {
    if !emoji_range(c) {
        return None;
    }
    emoji().cps.binary_search(&(c as u32)).ok()
}

/// True when the CJK font has a glyph for `c`.
pub fn in_cjk(c: char) -> bool {
    cjk_idx(c).is_some()
}

/// True when `c` is one of the bundled emoji.
pub fn is_emoji(c: char) -> bool {
    emoji_idx(c).is_some()
}

/// True when `s` can only be drawn on the 12 px line: it has an emoji or a non-Latin char that the
/// 5x7 fonts lack but the CJK font has.
pub fn needs_wide(s: &str) -> bool {
    s.chars()
        .any(|c| is_emoji(c) || (!renderable(c) && (c as u32) >= 128 && in_cjk(c)))
}

fn adv(c: char) -> usize {
    if is_emoji(c) {
        EMOJI_ADV
    } else if let Some(i) = cjk_idx(c) {
        cjk().raw[8 + 5 * i] as usize
    } else if c == ' ' {
        4
    } else {
        super::font::measure(FontId::Glyph, c.encode_utf8(&mut [0; 4]), 1) + 1
    }
}

/// Width in px of `s` on the 12 px line.
pub fn measure(s: &str) -> usize {
    s.chars().map(adv).sum()
}

/// Draws `s` on the 12 px line, top row at `y`; returns the width. Emoji keep their colour, the rest
/// takes `col`; `o.a` is the opacity and `o.align` the anchor.
pub fn text(cv: &mut Canvas, s: &str, x: f64, y: f64, col: Rgb, o: &TextOpts) -> usize {
    let w = measure(s);
    let mut x = x;
    match o.align {
        Align::Right => x -= w as f64,
        Align::Center => x -= (w >> 1) as f64,
        Align::Left => {}
    }
    let (x, y) = (m::round(x), m::round(y));
    seam_note(cv, "Wide", s, x, w, y);
    let f = cjk();
    let mut cx = 0usize;
    for c in s.chars() {
        let (px, py) = (x + cx as f64, y);
        if let Some(i) = emoji_idx(c) {
            let e = emoji();
            for j in 0..12 {
                for k in 0..12 {
                    let v = e.px[i * 144 + j * 12 + k] as usize;
                    if v != 0 {
                        cv.px(px + k as f64, py + j as f64, e.pal[v - 1], o.a);
                    }
                }
            }
        } else if let Some(i) = cjk_idx(c) {
            let gw = f.raw[8 + 5 * i] as usize;
            let base = f.off[i] as usize;
            for j in 0..LINE_H {
                for k in 0..gw {
                    let b = j * gw + k;
                    if f.raw[base + (b >> 3)] >> (7 - (b & 7)) & 1 == 1 {
                        cv.px(px + k as f64, py + j as f64, col, o.a);
                    }
                }
            }
        } else if c != ' ' {
            let g = TextOpts {
                align: Align::Left,
                ..*o
            };
            super::font::text(
                cv,
                FontId::Glyph,
                c.encode_utf8(&mut [0; 4]),
                px,
                py + (BASE - 6) as f64,
                col,
                &g,
            );
        }
        cx += adv(c);
    }
    w
}

/// Like `font::marquee` for the 12 px line: scrolls inside the window `w` px wide at `x` when too long.
#[allow(clippy::too_many_arguments)]
pub fn marquee(cv: &mut Canvas, s: &str, x: f64, y: f64, w: f64, col: Rgb, t: f64, o: &TextOpts) {
    let tw = measure(s) as f64;
    if tw <= w {
        text(cv, s, x, y, col, o);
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
        saved.y0.max(y),
        w.min(saved.x1 - x),
        LINE_H as f64,
    );
    text(cv, s, x - off, y, col, o);
    cv.clip = saved;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        assert_eq!(measure(""), 0);
        assert_eq!(measure("東京"), 24);
        assert_eq!(measure("😊"), EMOJI_ADV);
        assert_eq!(measure("東😊"), 12 + EMOJI_ADV);
        // Latin comes from the CJK font's proportional glyphs; `€` (not in the blob) from Glyph.
        assert_eq!(measure("A"), 8);
        assert!(in_cjk('A') && !in_cjk('€'));
        assert_eq!(
            measure("€"),
            super::super::font::measure(FontId::Glyph, "€", 1) + 1
        );
        assert_eq!(
            measure(" "),
            cjk().raw[8 + 5 * cjk_idx(' ').unwrap()] as usize
        );
    }

    #[test]
    fn blob_sets() {
        for c in "まぁいっかアカ東京晴れ你好世界안녕하세요「」、。！".chars()
        {
            assert!(in_cjk(c), "{c}");
        }
        // 2350 KS X 1001 syllables, JIS X 0208 kanji and GB2312 level 1 sit in the blob.
        let hangul = ('\u{ac00}'..='\u{d7a3}').filter(|&c| in_cjk(c)).count();
        assert_eq!(hangul, 2350);
        assert!(('\u{4e00}'..='\u{9fff}').filter(|&c| in_cjk(c)).count() > 6000);
        for c in "❤🔥⭐🎵😊☀🌧🎉👍🍕".chars() {
            assert!(is_emoji(c), "{c}");
        }
        assert!(!is_emoji('🫠'));
    }

    #[test]
    fn needs_wide_only_for_non_latin_scripts() {
        for s in ["Hello", "Café", "Привет", "Ελλάδα", "~@"] {
            assert!(!needs_wide(s), "{s}");
        }
        assert!(needs_wide("あ") && needs_wide("a😊"));
    }

    #[test]
    fn draws_emoji_in_colour() {
        let mut cv = Canvas::new();
        text(&mut cv, "❤", 70.0, 10.0, [10, 20, 30], &TextOpts::default());
        let lit: Vec<&[u8]> = cv
            .fb
            .chunks(3)
            .filter(|p| p.iter().any(|v| *v != 0))
            .collect();
        assert!(lit.len() > 40);
        assert!(
            lit.iter().any(|p| p[0] > 150 && p[1] < 80),
            "red heart expected"
        );
        assert!(
            lit.iter().all(|p| p != &[10, 20, 30]),
            "not tinted by the text colour"
        );
    }

    #[test]
    fn marquee_never_leaves_its_window() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let s = "これは長いテキストです。これは長いテキストです 😊";
        for t in [0.0, 2.0, 5.0, 9.0, 30.0] {
            let mut cv = Canvas::new();
            seamlog_start();
            marquee(
                &mut cv,
                s,
                68.0,
                7.0,
                56.0,
                [255; 3],
                t,
                &TextOpts::default(),
            );
            assert!(seamlog_take().is_empty());
            for y in 0..64 {
                for x in (0..68).chain(124..128) {
                    assert_eq!(cv.fb[(y * 128 + x) * 3..][..3], [0, 0, 0], "t={t} x={x}");
                }
            }
        }
    }
}
