//! Display-safe text: `clean` keeps everything a font can draw (extended Glyph, the 12 px CJK
//! font, colour emoji), strips emoji joiners / modifiers / unknown emoji, and only for characters no
//! font covers falls back to `display_text`, which folds accents, splits on separators and drops
//! unrenderable glyphs so no tofu, stray punctuation or doubled spaces reach the panel.

use super::font::renderable;
use super::wide::{in_cjk, is_emoji, needs_wide};
use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

const SEPS: [&str; 3] = [" / ", " | ", " - "];

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_alnum(s: &str) -> bool {
    s.chars().any(char::is_alphanumeric)
}

/// Drops unrenderable chars, trims edge punctuation and collapses spaces.
fn strip(s: &str) -> String {
    let kept: String = s.chars().filter(|&c| renderable(c)).collect();
    collapse(&kept)
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_string()
}

fn full(s: &str) -> bool {
    s.chars().all(renderable)
}

/// Text safe to draw, or `None` when nothing alphanumeric survives.
pub fn display_text(s: &str) -> Option<String> {
    let folded: String = s
        .chars()
        .flat_map(|c| {
            let v: Vec<char> = if renderable(c) {
                vec![c]
            } else {
                c.to_string()
                    .nfkd()
                    .filter(|&c| !is_combining_mark(c))
                    .collect()
            };
            v
        })
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    if full(&folded) {
        let t = collapse(&folded);
        return has_alnum(&t).then_some(t);
    }
    let mut segs = vec![folded.as_str()];
    for sep in SEPS {
        segs = segs.into_iter().flat_map(|x| x.split(sep)).collect();
    }
    let ok = |x: &str| has_alnum(&strip(x));
    let pick = segs
        .iter()
        .copied()
        .find(|x| full(x) && ok(x))
        .or_else(|| segs.iter().copied().find(|x| ok(x)))?;
    Some(strip(pick))
}

/// Emoji and pictographs (not the bundled ones are dropped by `clean`).
fn pictograph(c: char) -> bool {
    matches!(c as u32, 0x1F000..=0x1FAFF | 0x2190..=0x21FF | 0x2300..=0x23FF | 0x2460..=0x27BF
        | 0x2900..=0x297F | 0x2B00..=0x2BFF | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0xA9 | 0xAE)
}

/// Text ready for the panel: emoji decoration (ZWJ tails, VS15/16, skin tones, flags, keycap marks)
/// is removed, unknown emoji are stripped, spaces are collapsed. When every remaining char is
/// drawable by some font (`needs_wide` tells which line) it is returned as is; otherwise
/// `display_text` has the last word. `None` when nothing alphanumeric or drawable is left.
pub fn clean(s: &str) -> Option<String> {
    let mut out = String::new();
    let mut after_zwj = false;
    for c in s.nfc() {
        if std::mem::take(&mut after_zwj) && !c.is_alphanumeric() {
            continue; // ZWJ sequence: keep the first emoji only
        }
        match c as u32 {
            0x200D => after_zwj = true,
            0x200B
            | 0x200C
            | 0x200E
            | 0x200F
            | 0xFE00..=0xFE0F
            | 0x20E3
            | 0x1F3FB..=0x1F3FF
            | 0x1F1E6..=0x1F1FF
            | 0xE0020..=0xE007F => {}
            _ if c.is_whitespace() => out.push(' '),
            _ if c.is_control() => {}
            _ if is_emoji(c) => out.push(c),
            _ if pictograph(c) && !renderable(c) => {}
            _ => out.push(c),
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let wide = needs_wide(&out);
    let ok = |c: char| renderable(c) || (wide && (in_cjk(c) || is_emoji(c)));
    if out.chars().all(ok) {
        return (wide || has_alnum(&out)).then_some(out);
    }
    // Chars no font covers: fold them (accents, compatibility forms) when the fold is drawable,
    // otherwise drop just them; everything covered (CJK, emoji, Latin) stays.
    let mut kept = String::new();
    for c in out.chars() {
        if ok(c) {
            kept.push(c);
        } else {
            let f: String = c
                .to_string()
                .nfkd()
                .filter(|&x| !is_combining_mark(x))
                .collect();
            if f.chars().all(ok) {
                kept.push_str(&f);
            } else {
                kept.push(' ');
            }
        }
    }
    let kept = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept = kept.trim_matches(|c: char| c == ' ' || c.is_ascii_punctuation());
    let wide = needs_wide(kept);
    (wide || has_alnum(kept)).then(|| kept.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Option<String> {
        display_text(s)
    }

    #[test]
    fn cases() {
        assert_eq!(d("まぁいっか / Oh Well").as_deref(), Some("Oh Well"));
        assert_eq!(d("ポップコーン \" Popcorn \"").as_deref(), Some("Popcorn"));
        assert_eq!(d("日本語"), None); // display_text alone has no CJK glyphs
        assert_eq!(
            d("Hello, World - Live").as_deref(),
            Some("Hello, World - Live")
        );
        assert_eq!(d("Café").as_deref(), Some("Café"));
        assert_eq!(d("Cafe\u{301}  Noir").as_deref(), Some("Cafe Noir"));
        assert_eq!(d("Song 🎵 Name").as_deref(), Some("Song Name"));
        assert_eq!(d("🎵🎵"), None);
        assert_eq!(d("Привет").as_deref(), Some("Привет"));
        assert_eq!(d("שלום"), None);
        assert_eq!(d("Rock @ Night").as_deref(), Some("Rock Night"));
        assert_eq!(d("שלום | Hello").as_deref(), Some("Hello"));
        assert_eq!(d("שלום Hello").as_deref(), Some("Hello"));
        assert_eq!(d("Ｈｅｌｌｏ").as_deref(), Some("Hello"));
    }

    #[test]
    fn never_panics() {
        for s in [
            "",
            " ",
            "\u{200f}שלום",
            "\u{301}",
            "a\u{0}b",
            "- / -",
            "🇯🇵",
            "\"\"",
        ] {
            if let Some(t) = d(s) {
                assert!(t.chars().all(renderable) && has_alnum(&t), "{s:?}");
            }
        }
    }

    fn drawable(s: &str) -> bool {
        let w = needs_wide(s);
        s.chars()
            .all(|c| renderable(c) || (w && (in_cjk(c) || is_emoji(c))))
    }

    #[test]
    fn every_card_char_and_symbol_is_covered() {
        for (l, r) in crate::lw::testcards::I18N_PAGES {
            for s in l.iter().chain(r.iter()) {
                let c = clean(s).unwrap();
                assert!(drawable(&c), "{s:?} -> {c:?}");
                // Nothing but emoji decoration is removed.
                let kept: String = s
                    .chars()
                    .filter(|&c| !"\u{fe0f}\u{200d}\u{1f3fd}".contains(c))
                    .collect();
                assert!(
                    c.chars().count() <= kept.chars().count() && !c.is_empty(),
                    "{s:?}"
                );
            }
        }
        for c in "°€£¥→←↑↓•…–—“”‘’".chars() {
            assert!(renderable(c), "{c}");
        }
        let ranges = [
            0xC0..=0xFF,
            0x100..=0x17F,
            0x391..=0x3C9,
            0x410..=0x44F,
            0x401..=0x401,
            0x451..=0x451,
            0x404..=0x404,
            0x454..=0x454,
            0x406..=0x407,
            0x456..=0x457,
            0x490..=0x491,
        ];
        let skip = ['\u{d7}', '\u{f7}', '\u{3a2}'];
        let mut missing = String::new();
        for r in ranges {
            for cp in r {
                let c = char::from_u32(cp).unwrap();
                if !skip.contains(&c) && !renderable(c) {
                    missing.push(c);
                }
            }
        }
        assert_eq!(missing, "");
        for c in "¡¿¢£¥§©®ªº«»±µ·×÷ß".chars() {
            assert!(renderable(c), "{c}");
        }
    }

    #[test]
    fn fallback_selection() {
        // Plain Latin / Greek / Cyrillic stay on the 5x7 line.
        for s in ["Café Müller", "Ελλάδα", "Привет", "21°C €5"] {
            assert_eq!(clean(s).as_deref(), Some(s));
            assert!(!needs_wide(s), "{s}");
        }
        // CJK or emoji switch the run to the 12 px line, Latin stays inline.
        for s in ["東京 晴れ", "안녕하세요", "Hi 你好", "🔥"] {
            assert_eq!(clean(s).as_deref(), Some(s));
            assert!(needs_wide(s), "{s}");
        }
        // Emoji decoration: VS16, skin tone, ZWJ tail, flag, keycap, unknown emoji.
        assert_eq!(clean("❤\u{fe0f} 🌧\u{fe0f}").as_deref(), Some("❤ 🌧"));
        assert_eq!(clean("👍🏽").as_deref(), Some("👍"));
        assert_eq!(clean("👨\u{200d}👩\u{200d}👧 ok").as_deref(), Some("👨 ok"));
        assert_eq!(clean("🇯🇵 Tokyo").as_deref(), Some("Tokyo"));
        assert_eq!(clean("1\u{fe0f}\u{20e3}").as_deref(), Some("1"));
        assert_eq!(clean("🫠 Hi").as_deref(), Some("Hi"));
        assert_eq!(clean("🫠"), None);
        // Chars no font covers are dropped on their own; the rest stays.
        assert_eq!(clean("שלום Hello").as_deref(), Some("Hello"));
        assert_eq!(clean("Rock @ Night").as_deref(), Some("Rock Night"));
        assert_eq!(clean("Hello ﬁsh").as_deref(), Some("Hello fish"));
        assert_eq!(clean("Привет | שלום"), Some("Привет".into()));
        assert_eq!(clean("東京 שלום 🔥").as_deref(), Some("東京 🔥"));
        // "똠" is not among the 2,350 KS X 1001 syllables.
        assert!(!in_cjk('똠'));
        assert_eq!(clean("안녕 똠양꿍").as_deref(), Some("안녕 양꿍"));
        assert_eq!(clean("  "), None);
        assert_eq!(clean("",), None);
    }
}
