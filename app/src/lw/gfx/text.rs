//! Display-safe text for the ASCII-only pixel fonts: HA-provided strings are folded
//! (accents removed), split on separators and stripped of unrenderable glyphs so no
//! tofu, stray punctuation or doubled spaces reach the panel.

use super::font::renderable;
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
        .nfkd()
        .filter(|&c| !is_combining_mark(c))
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
        assert_eq!(d("日本語"), None);
        assert_eq!(
            d("Hello, World - Live").as_deref(),
            Some("Hello, World - Live")
        );
        assert_eq!(d("Café").as_deref(), Some("Cafe"));
        assert_eq!(d("Cafe\u{301}  Noir").as_deref(), Some("Cafe Noir"));
        assert_eq!(d("Song 🎵 Name").as_deref(), Some("Song Name"));
        assert_eq!(d("🎵🎵"), None);
        assert_eq!(d("Привет"), None);
        assert_eq!(d("Привет | Hello").as_deref(), Some("Hello"));
        assert_eq!(d("Привет Hello").as_deref(), Some("Hello"));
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
}
