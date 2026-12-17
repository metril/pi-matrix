//! Fonts specimen scene (REF L3188).

use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::p;
use crate::lw::gfx::font::{text, FontId, TextOpts};
use crate::lw::m;

pub fn render(cv: &mut Canvas, t: f64) {
    let o = TextOpts::default();
    text(
        cv,
        FontId::Mote,
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        4.0,
        2.0,
        p::TEXT,
        &o,
    );
    text(
        cv,
        FontId::Mote,
        "0123456789 :.-/%°+",
        4.0,
        9.0,
        p::TEXT2,
        &o,
    );
    text(
        cv,
        FontId::Glyph,
        "The quick brown fox",
        4.0,
        16.0,
        p::TEXT,
        &o,
    );
    text(
        cv,
        FontId::Glyph,
        "jumps over 0123456789",
        4.0,
        27.0,
        p::TEXT2,
        &o,
    );
    let pg = (m::floor(t / 3.0) as i64) % 2 != 0;
    let so = TextOpts {
        outline: Some([0, 0, 0]),
        ..o
    };
    text(
        cv,
        FontId::Slab,
        if pg { "12:%°WMH-" } else { "0123456789" },
        4.0,
        40.0,
        if pg { p::SUN } else { p::TEXT },
        &so,
    );
    text(
        cv,
        FontId::Mote,
        "MOTE 3X5  GLYPH 5X7  SLAB 15",
        4.0,
        58.0,
        p::ACCENT,
        &o,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_pages() {
        let (mut a, mut b) = (Canvas::new(), Canvas::new());
        render(&mut a, 1.0);
        render(&mut b, 4.0);
        assert!(a.fb.iter().any(|&v| v != 0));
        assert_ne!(a.fb, b.fb);
    }
}
