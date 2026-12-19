//! Test cards (seam, floor, palette, sky, fonts, clock, night, strip-map), shown on request only.

use super::gfx::canvas::{strip_fill, Canvas, H, STRIPN, W};
use super::gfx::color::{hex, p, Rgb};
use super::gfx::font::{
    draw_clock, marquee, text, Align, ClockCfg, ClockOpts, Colon, FontId, TextOpts,
};
use super::gfx::text::clean;
use super::gfx::wide;
use super::m;
use super::scenes::night::{self, NightClock};
use super::scenes::{fonts, FrameCtx, Scene, SceneFlags};
use super::world::skyline::sky_at;

pub const IDS: [&str; 9] = [
    "seam",
    "floor",
    "palette",
    "sky",
    "fonts",
    "clock",
    "night",
    "strip-map",
    "text_i18n",
];

/// Panel brightness the night card forces (fraction of the user's brightness).
pub const NIGHT_CARD_SCALE: f64 = 0.15;
/// Seconds each clock format is held.
const CLOCK_HOLD: f64 = 3.0;

pub fn is_card(id: &str) -> bool {
    IDS.contains(&id)
}

struct Card {
    id: &'static str,
    clock: ClockCfg,
    now: NightClock,
    t: f64,
}

/// Builds a card scene; `clock` is the user's clock format, `now` the real time.
pub fn make(id: &str, clock: ClockCfg, now: NightClock) -> Option<Box<dyn Scene>> {
    let id = IDS.iter().find(|i| **i == id)?;
    Some(Box::new(Card {
        id,
        clock,
        now,
        t: 0.0,
    }))
}

impl Scene for Card {
    fn id(&self) -> &'static str {
        self.id
    }
    fn flags(&self) -> SceneFlags {
        match self.id {
            "night" => SceneFlags {
                bright: NIGHT_CARD_SCALE,
                lint: night::LINT,
                nofloor: night::NOFLOOR,
                photo: false,
                strip_rows: None,
            },
            // Raw rows: the floor pass and lint would lift every row to the floor and hide
            // which ones are visible.
            "floor" => SceneFlags {
                nofloor: true,
                photo: false,
                lint: 0,
                ..SceneFlags::default()
            },
            _ => SceneFlags::default(),
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        match self.id {
            "seam" => seam(cv, c.t),
            "floor" => floor(cv),
            "palette" => palette(cv),
            "sky" => sky(cv),
            "fonts" => fonts::render(cv, c.t),
            "clock" => clock(cv, c.t, &self.clock, &self.now),
            "night" => night::render(cv, c.t, &self.now),
            "text_i18n" => text_i18n(cv, c.t),
            _ => strip_map(cv, c.t),
        }
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        match self.id {
            "strip-map" => {
                let x = sweep_x(self.t);
                strip_fill(|i, _| {
                    let (xa, xb) = (
                        i * W / STRIPN,
                        ((i + 1) * W / STRIPN).max(i * W / STRIPN + 1),
                    );
                    if (xa as f64) < x + SWEEP_W && (xb as f64) > x {
                        hex("#ffffff")
                    } else {
                        hex("#000000")
                    }
                })
            }
            _ => vec![[0; 3]; STRIPN],
        }
    }
}

fn seam(cv: &mut Canvas, t: f64) {
    let gap = p::STRUCTURE;
    cv.vl(63.0, 0.0, H as i32, gap, 0.5);
    cv.vl(64.0, 0.0, H as i32, gap, 0.5);
    let left = TextOpts {
        align: Align::Right,
        ..TextOpts::default()
    };
    let right = TextOpts::default();
    // Text hugs the gap from both sides; nothing may cross x=63/64.
    for (font, s, y) in [
        (FontId::Mote, "SEAM", 3.0),
        (FontId::Glyph, "0123456789", 13.0),
        (FontId::Mote, "MWMWMW", 24.0),
    ] {
        text(cv, font, s, 62.0, y, p::TEXT, &left);
        text(cv, font, s, 66.0, y, p::TEXT, &right);
    }
    let long = "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG 0123456789";
    // Each marquee stays inside one panel.
    for (x, font) in [(4.0, FontId::Mote), (68.0, FontId::Glyph)] {
        marquee(cv, font, long, x, 36.0, 56.0, p::TEXT, t, &right);
        marquee(cv, font, long, x, 50.0, 56.0, p::TEXT2, t + 2.0, &right);
    }
}

/// Grey rows at sRGB 48..96 (step 8) and a black row; labels give the sRGB value.
fn floor(cv: &mut Canvas) {
    let o = TextOpts::default();
    for k in 0..7u8 {
        let v = 48 + 8 * k;
        let y = (k as usize * 8) as f64;
        cv.rect(0.0, y, 100, 8, [v, v, v], 1.0);
        text(
            cv,
            FontId::Mote,
            &format!("{v}"),
            106.0,
            y + 1.0,
            p::TEXT2,
            &o,
        );
    }
    text(cv, FontId::Mote, "BLK", 106.0, 57.0, p::TEXT2, &o);
}

fn palette(cv: &mut Canvas) {
    let sw: [(Rgb, &str); 21] = [
        (p::VOID, "VOD"),
        (p::STRUCTURE, "STR"),
        (p::SKYLINE, "SKY"),
        (p::TEXT, "TXT"),
        (p::TEXT2, "TX2"),
        (p::ACCENT, "ACC"),
        (p::OK, "OK"),
        (p::WARN, "WRN"),
        (p::DANGER, "DNG"),
        (p::SUN, "SUN"),
        (p::DUSK1, "DK1"),
        (p::DUSK2, "DK2"),
        (p::DAY1, "DY1"),
        (p::DAY2, "DY2"),
        (p::NIGHT1, "NT1"),
        (p::NIGHT2, "NT2"),
        (p::CLOUD, "CLD"),
        (p::SHADE, "SHD"),
        (p::RAIN, "RN"),
        (p::MOON, "MON"),
        (p::GLOW, "GLW"),
    ];
    let o = TextOpts::default();
    // 16px cells: four per panel, so nothing crosses the seam.
    for (i, (c, lbl)) in sw.iter().enumerate() {
        let (cx, cy) = (((i % 8) * 16) as f64, ((i / 8) * 14) as f64);
        cv.rect(cx, cy, 16, 14, *c, 1.0);
        let lum = 0.3 * c[0] as f64 + 0.59 * c[1] as f64 + 0.11 * c[2] as f64;
        let ink = if lum > 110.0 {
            [0, 0, 0]
        } else {
            [255, 255, 255]
        };
        text(cv, FontId::Mote, lbl, cx + 2.0, cy + 4.0, ink, &o);
    }
    text(cv, FontId::Mote, "TEXT Aa09", 2.0, 46.0, p::TEXT, &o);
    text(cv, FontId::Mote, "TEXT2 Aa09", 66.0, 46.0, p::TEXT2, &o);
    text(cv, FontId::Mote, "STR+SKY BESIDE", 2.0, 54.0, p::TEXT2, &o);
}

fn sky(cv: &mut Canvas) {
    let o = TextOpts::default();
    for (k, (el, lbl)) in [(0.72, "DAY"), (0.14, "DUSK"), (-0.3, "NIGHT")]
        .into_iter()
        .enumerate()
    {
        let s = sky_at(el);
        let x = (k * 43) as f64;
        cv.vgrad(
            x,
            0.0,
            42,
            64,
            &[(0.0, s[0]), (0.5, s[1]), (1.0, s[2])],
            24,
            1.0,
        );
        text(cv, FontId::Mote, lbl, x + 2.0, 2.0, p::TEXT, &o);
    }
}

fn clock(cv: &mut Canvas, t: f64, user: &ClockCfg, now: &NightClock) {
    let steady = ClockCfg {
        colon: Colon::Steady,
        ..*user
    };
    let blink = ClockCfg {
        colon: Colon::Blink,
        ..*user
    };
    let variants: [(ClockCfg, &str); 7] = [
        (*user, "SETTINGS"),
        (
            ClockCfg {
                h12: true,
                ..steady
            },
            "12H",
        ),
        (
            ClockCfg {
                h12: false,
                ..steady
            },
            "24H",
        ),
        (
            ClockCfg {
                lead0: true,
                ..steady
            },
            "LEAD0",
        ),
        (
            ClockCfg {
                seconds: true,
                ..steady
            },
            "SEC",
        ),
        (blink, "BLINK"),
        (steady, "NO SYNC DOT"),
    ];
    let ph = (m::floor(t / CLOCK_HOLD).max(0.0) as usize) % variants.len();
    let (cfg, lbl) = &variants[ph];
    let o = ClockOpts {
        center: true,
        scale: 2,
        steady: false,
        since: f64::INFINITY,
        fx: TextOpts::default(),
    };
    draw_clock(cv, 64.0, 15.0, now.hh, now.mm, now.ss, cfg, t, p::TEXT, &o);
    text(
        cv,
        FontId::Mote,
        lbl,
        4.0,
        50.0,
        p::TEXT2,
        &TextOpts::default(),
    );
    if ph == variants.len() - 1 {
        cv.rect(1.0, 1.0, 2, 2, hex("#8a5a00"), 1.0);
    }
}

/// Seconds each text_i18n page is held.
const I18N_HOLD: f64 = 4.0;

/// Left-half / right-half lines of each text_i18n page; every line stays inside one panel.
pub const I18N_PAGES: [([&str; 4], [&str; 4]); 3] = [
    (
        ["「まぁいっか」", "東京 晴れ", "你好世界", "안녕하세요"],
        ["Привет", "Ελλάδα", "Café Müller", "21°C €5"],
    ),
    (
        ["❤️ 🔥 ⭐", "🎵 😊 ☀️", "🌧️ 🎉 👍", "🍕"],
        ["Café ❤️ 東京", "まぁ 🎵 Hi", "👍🏽 Ok 👨‍👩‍👧", "Ωmega Ж ñ ÿ"],
    ),
    (
        [
            "Zażółć gęślą",
            "Žluťoučký kůň",
            "Ünïcödé ß œ",
            "Go ← ↑ → ↓ • …",
        ],
        ["“Quote” ‘it’s’", "£5 ¥100 €9", "Ærø Øl Ð þ", "ı İ ł Ł ħ Ħ"],
    ),
];

/// Pages of mixed-script text: the 12 px CJK / emoji line and the extended 5x7 font.
fn text_i18n(cv: &mut Canvas, t: f64) {
    let page = (m::floor(t.max(0.0) / I18N_HOLD) as usize) % I18N_PAGES.len();
    let (left, right) = &I18N_PAGES[page];
    let o = TextOpts::default();
    for (x, lines) in [(2.0, left), (66.0, right)] {
        for (i, s) in lines.iter().enumerate() {
            let y = 2.0 + 15.0 * i as f64;
            let s = clean(s).unwrap_or_default();
            if wide::needs_wide(&s) {
                wide::marquee(cv, &s, x, y, 60.0, p::TEXT, t, &o);
            } else {
                marquee(cv, FontId::Glyph, &s, x, y + 2.0, 60.0, p::TEXT, t, &o);
            }
        }
    }
}

const SWEEP_W: f64 = 4.0;

fn sweep_x(t: f64) -> f64 {
    m::floor((t * 24.0) % W as f64)
}

fn strip_map(cv: &mut Canvas, t: f64) {
    let x = sweep_x(t);
    cv.rect(x, 0.0, SWEEP_W as i32, H as i32, hex("#ffffff"), 1.0);
    // Ticks at each strip cell boundary along the bottom.
    for i in 0..=STRIPN {
        cv.px((i * W / STRIPN) as f64, 63.0, p::TEXT2, 1.0);
    }
    let o = TextOpts::default();
    text(cv, FontId::Mote, "STRIP LED", 2.0, 2.0, p::TEXT, &o);
    text(cv, FontId::Mote, "FOLLOWS BAR", 66.0, 2.0, p::TEXT, &o);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::gfx::color::FloorMemo;
    use crate::lw::gfx::font::{seamlog_start, seamlog_take};
    use crate::lw::rng::Seq;
    use crate::lw::scenes::render_frame;

    #[test]
    fn every_card_renders_without_seam_violations() {
        let mut memo = FloorMemo::new();
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        for id in IDS {
            for t in [0.0, 2.5, 7.0, 20.0] {
                let mut cv = Canvas::new();
                let mut sc = make(id, ClockCfg::default(), NightClock::reference(t)).unwrap();
                seamlog_start();
                let mut c = FrameCtx {
                    t,
                    dt: 0.033,
                    synced: true,
                    ev: &mut ev,
                    amb: &mut amb,
                };
                let strip = render_frame(sc.as_mut(), &mut cv, &mut c, 0.22, 1.0, 0.0, &mut memo);
                assert_eq!(strip.len(), STRIPN);
                // The fonts specimen is REF's own and spans the gap by design.
                assert!(id == "fonts" || seamlog_take().is_empty(), "{id} t={t}");
                assert!(cv.fb.iter().any(|v| *v != 0), "{id} blank");
            }
        }
        assert!(make("nope", ClockCfg::default(), NightClock::reference(0.0)).is_none());
    }

    #[test]
    fn text_i18n_pages_stay_inside_their_panel() {
        use crate::lw::gfx::font::{seamlog_start, seamlog_take};
        let mut cv;
        for page in 0..I18N_PAGES.len() {
            for dt in [0.0, 1.0, 2.5, 3.9] {
                let t = page as f64 * I18N_HOLD + dt;
                cv = Canvas::new();
                seamlog_start();
                text_i18n(&mut cv, t);
                assert!(seamlog_take().is_empty(), "page {page} t={t}");
                assert!(cv.fb.iter().any(|v| *v != 0));
                // Clear of the seam: columns 62..66 stay black.
                for y in 0..H {
                    for x in 62..66 {
                        assert_eq!(
                            cv.fb[(y * W + x) * 3..][..3],
                            [0, 0, 0],
                            "page {page} x={x}"
                        );
                    }
                }
            }
        }
        // The pages differ and the page index wraps.
        let (mut a, mut b) = (Canvas::new(), Canvas::new());
        text_i18n(&mut a, 0.0);
        text_i18n(&mut b, I18N_HOLD);
        assert!(a.fb != b.fb);
    }

    #[test]
    fn strip_map_lights_cells_under_column() {
        let mut cv = Canvas::new();
        let mut sc = make("strip-map", ClockCfg::default(), NightClock::reference(0.0)).unwrap();
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        let mut c = FrameCtx {
            t: 5.0,
            dt: 0.03,
            synced: true,
            ev: &mut ev,
            amb: &mut amb,
        };
        sc.draw(&mut cv, &mut c);
        let x = sweep_x(5.0) as usize;
        let s = sc.strip(&cv);
        let lit: Vec<usize> = (0..STRIPN).filter(|i| s[*i][0] > 0).collect();
        assert!(!lit.is_empty());
        for i in lit {
            let (xa, xb) = (i * W / STRIPN, (i + 1) * W / STRIPN);
            assert!(xa < x + 4 && xb > x, "cell {i}");
        }
    }

    #[test]
    fn night_card_scale_is_a_reduction() {
        let sc = make("night", ClockCfg::default(), NightClock::reference(0.0)).unwrap();
        assert!((sc.flags().bright - 0.15).abs() < 1e-9);
    }

    #[test]
    fn floor_card_shows_raw_rows() {
        let card = make("floor", ClockCfg::default(), NightClock::reference(0.0)).unwrap();
        let f = card.flags();
        assert!(f.nofloor && f.lint == 0);
    }
}
