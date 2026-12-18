//! S11 now playing (REF L3059-3098): sleeve art with a spinning vinyl behind it, title marquee,
//! artist and album, elapsed / remaining time and a progress bar tinted from the art swatches.
//! Without art (the slot is empty or older than the track) a vinyl placeholder in ACCENT shows.
//! All text sits at x >= 68; long lines scroll in a 56 px window (never truncated). Rows with CJK or
//! emoji use the 12 px line (`gfx::wide`); the ASCII layout is unchanged.
//! Parity: `np-t*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::{parse_rfc3339, LwData};
use crate::lw::gfx::canvas::{strip_fill, Canvas};
use crate::lw::gfx::color::{hex, mix, mix_lab, p, Rgb};
use crate::lw::gfx::font::{fmt_time, marquee, text, Align, FontId, TextOpts};
use crate::lw::gfx::text::clean;
use crate::lw::gfx::wide;
use crate::lw::image::{Indexed, Slot, Swatches};
use crate::lw::m;
use std::sync::Arc;
use std::time::Instant;

pub const NICE: u32 = 5;
/// Text column.
const TX: f64 = 68.0;
/// Text column width.
const TW: f64 = 56.0;
const BLACK: Rgb = hex("#000000");
/// Longest duration (s) whose remaining time still fits beside the elapsed time.
const MAX_REMAIN_S: f64 = 5999.0;

#[derive(Clone, Debug, PartialEq)]
pub struct NowPlayingView {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// 0 when unknown (hides the remaining time and the bar fill).
    pub duration_s: f64,
    /// Position at scene time `t0`.
    pub position_s: f64,
    pub playing: bool,
    /// Scene time at which `position_s` was taken.
    pub t0: f64,
    pub art: Option<Arc<Indexed>>,
}

impl NowPlayingView {
    /// REF literals; `art` is the REF album (parity only).
    pub fn from_ref(art: Option<Arc<Indexed>>) -> Self {
        Self {
            title: "Midnight Drive (Extended Mix)".into(),
            artist: "NEON HORIZON".into(),
            album: "KITE HOUR".into(),
            duration_s: 215.0,
            position_s: 108.0,
            playing: true,
            t0: 0.0,
            art,
        }
    }

    /// The pushed `media` block; `None` when it is missing or expired. Art is used only while the
    /// `now_playing` slot holds exactly the revision the block names. `t` is the scene clock.
    pub fn from_data(d: &LwData, now: Instant, utc_s: f64, t: f64) -> Option<Self> {
        let (m, age) = d.media(now)?;
        let playing = m.playing();
        let mut pos = m.position_s.unwrap_or(0.0);
        if playing {
            pos += match m.position_at.as_deref().and_then(parse_rfc3339) {
                Some(at) => (utc_s - at as f64).max(0.0),
                None => age,
            };
        }
        let dur = m.duration_s.unwrap_or(0.0);
        if dur > 0.0 {
            pos = pos.min(dur);
        }
        let art = m.art_rev.and_then(|r| {
            d.images
                .0
                .get(Slot::NowPlaying)
                .filter(|(rev, _)| *rev == r)
                .map(|(_, i)| i)
        });
        let artist = clean(&m.artist);
        let title = clean(&m.title)
            .or_else(|| artist.clone())
            .unwrap_or_else(|| "NOW PLAYING".into());
        Some(Self {
            title,
            artist: artist.unwrap_or_default(),
            album: m.album.as_deref().and_then(clean).unwrap_or_default(),
            duration_s: dur,
            position_s: pos,
            playing,
            t0: t,
            art,
        })
    }

    fn swatches(&self) -> Swatches {
        self.art.as_ref().map_or(
            Swatches {
                bright: mix(p::ACCENT, p::TEXT, 0.35),
                sat: p::ACCENT,
                dark: mix(p::ACCENT, BLACK, 0.7),
            },
            |a| a.sw,
        )
    }
}

/// Draws one text row at `y` (the ASCII row position); a 12 px row (CJK / emoji) starts one px
/// higher. Returns the extra rows it needs below the ASCII row height.
fn line(cv: &mut Canvas, font: FontId, s: &str, y: f64, col: Rgb, t: f64) -> bool {
    if s.is_empty() {
        return false;
    }
    let o = TextOpts::default();
    if wide::needs_wide(s) {
        wide::marquee(cv, s, TX, y - 1.0, TW, col, t, &o);
        return true;
    }
    marquee(cv, font, s, TX, y, TW, col, t, &o);
    false
}

pub fn render(cv: &mut Canvas, t: f64, v: &NowPlayingView) {
    let a = v.swatches();
    let (cx, cy) = (39.0, 32.0);
    let tq = m::floor(if v.playing { t } else { v.t0 } * 12.0) / 12.0;
    let rot = tq * 3.46;
    for y in 6..58 {
        for x in 13..=65 {
            let (fx, fy) = (f64::from(x), f64::from(y));
            let dd = m::sqrt((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy));
            if dd > 26.0 {
                continue;
            }
            let mut col = if (m::floor(dd) as i64) % 3 == 0 {
                hex("#26324f")
            } else {
                hex("#14203a")
            };
            let th = m::atan2(fy - cy, fx - cx);
            let wv = m::pow(m::cos(2.0 * (th - rot)).max(0.0), 14.0);
            if wv > 0.25 && dd > 8.0 {
                col = mix(col, a.bright, wv * 0.55);
            }
            if dd < 8.0 {
                col = if dd < 1.4 { BLACK } else { a.sat };
            }
            if dd < 8.0 && dd > 6.2 {
                col = mix(a.sat, BLACK, 0.35);
            }
            cv.px(fx, fy, col, 1.0);
        }
    }
    match &v.art {
        Some(img) => {
            for y in 0..img.h.min(56) {
                for x in 0..img.w.min(56) {
                    cv.px(4.0 + x as f64, 4.0 + y as f64, img.at(x, y), 1.0);
                }
            }
        }
        None => {
            // Sleeve placeholder: a dark square with an accent vinyl.
            cv.rect(4.0, 4.0, 56, 56, hex("#0c1426"), 1.0);
            for y in 4..60 {
                for x in 4..60 {
                    let (fx, fy) = (f64::from(x) - 31.5, f64::from(y) - 31.5);
                    let dd = m::sqrt(fx * fx + fy * fy);
                    if dd > 24.0 {
                        continue;
                    }
                    let col = if dd < 7.0 {
                        if dd < 1.4 {
                            BLACK
                        } else {
                            a.sat
                        }
                    } else if (m::floor(dd) as i64) % 3 == 0 {
                        mix(a.dark, a.sat, 0.25)
                    } else {
                        mix(a.dark, BLACK, 0.4)
                    };
                    cv.px(f64::from(x), f64::from(y), col, 1.0);
                }
            }
        }
    }
    let oc = mix(a.dark, BLACK, 0.2);
    cv.hl(3.0, 3.0, 58, oc, 1.0);
    cv.hl(3.0, 60.0, 58, oc, 1.0);
    cv.vl(3.0, 3.0, 58, oc, 1.0);
    cv.vl(60.0, 3.0, 58, oc, 1.0);
    // ASCII rows: title 7, artist 20, album 27. A 12 px title fits the gap above the artist; a
    // 12 px artist pushes the album down.
    line(cv, FontId::Glyph, &v.title, 7.0, a.bright, t);
    let artist = if wide::needs_wide(&v.artist) {
        v.artist.clone()
    } else {
        v.artist.to_uppercase()
    };
    let album = if wide::needs_wide(&v.album) {
        v.album.clone()
    } else {
        v.album.to_uppercase()
    };
    let aw = line(
        cv,
        FontId::Mote,
        &artist,
        20.0,
        mix(a.bright, BLACK, 0.25),
        t,
    );
    let ay = if aw { 33.0 } else { 27.0 };
    line(
        cv,
        FontId::Mote,
        &album,
        ay,
        mix(a.sat, hex("#ffffff"), 0.15),
        t,
    );
    let dur = v.duration_s;
    let mut el = v.position_s + if v.playing { t - v.t0 } else { 0.0 };
    if dur > 0.0 {
        el = el.min(dur);
    }
    let fr = if dur > 0.0 { el / dur } else { 0.0 };
    let tc = mix(a.bright, BLACK, 0.2);
    let o = TextOpts::default();
    text(cv, FontId::Mote, &fmt_time(el), TX, 46.0, tc, &o);
    if dur > 0.0 && dur <= MAX_REMAIN_S {
        let r = TextOpts {
            align: Align::Right,
            ..TextOpts::default()
        };
        text(
            cv,
            FontId::Mote,
            &format!("-{}", fmt_time(dur - el)),
            124.0,
            46.0,
            tc,
            &r,
        );
    }
    let w = m::round(56.0 * fr) as i32;
    cv.hl(TX, 56.0, 56, mix(a.dark, a.bright, 0.25), 1.0);
    cv.hl(TX, 56.0, w, a.bright, 1.0);
    cv.rect(TX + f64::from(w) - 1.0, 55.0, 2, 3, a.sat, 1.0);
}

pub struct NowPlayingScene {
    view: NowPlayingView,
    t: f64,
}

impl NowPlayingScene {
    pub fn new(view: NowPlayingView) -> Self {
        Self { view, t: 0.0 }
    }
}

impl Scene for NowPlayingScene {
    fn id(&self) -> &'static str {
        "nowplaying"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags::default()
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        self.t = c.t;
        render(cv, c.t, &self.view);
    }
    fn strip(&self, _cv: &Canvas) -> Vec<Rgb> {
        let a = self.view.swatches();
        let cols = [a.sat, a.bright, mix(a.dark, a.sat, 0.5)];
        let off = self.t * 0.04;
        strip_fill(|_, u| {
            let v = ((u + off) % 1.0) * 3.0;
            let k = m::floor(v);
            mix_lab(cols[k as usize % 3], cols[(k as usize + 1) % 3], v - k)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::data::{LwMedia, LwSnapshot};
    use crate::lw::image::treat_art_src;
    use std::time::Duration;

    const UTC: f64 = 1_767_268_800.0;

    fn data(m: LwMedia, at: Instant) -> LwData {
        let mut d = LwData::default();
        d.apply(
            &LwSnapshot {
                media: Some(Some(m)),
                ..LwSnapshot::default()
            },
            at,
            true,
        );
        d
    }

    fn track(art_rev: Option<u64>) -> LwMedia {
        LwMedia {
            state: Some("playing".into()),
            title: "T".into(),
            artist: "A".into(),
            duration_s: Some(200.0),
            position_s: Some(30.0),
            position_at: Some("2026-01-01T11:59:50Z".into()),
            art_rev,
            ..LwMedia::default()
        }
    }

    #[test]
    fn position_advances_while_playing_only() {
        let t0 = Instant::now();
        let d = data(track(None), t0);
        let v = NowPlayingView::from_data(&d, t0, UTC, 5.0).unwrap();
        assert!((v.position_s - 40.0).abs() < 1e-6, "{}", v.position_s);
        assert_eq!(v.t0, 5.0);
        let mut m = track(None);
        m.state = Some("paused".into());
        let v = NowPlayingView::from_data(&data(m, t0), t0, UTC, 0.0).unwrap();
        assert!((v.position_s - 30.0).abs() < 1e-6 && !v.playing);
        // Never past the end.
        let mut m = track(None);
        m.position_s = Some(195.0);
        let v = NowPlayingView::from_data(&data(m, t0), t0, UTC, 0.0).unwrap();
        assert_eq!(v.position_s, 200.0);
    }

    #[test]
    fn expires_after_24_hours() {
        let t0 = Instant::now();
        let d = data(track(None), t0);
        let late = t0 + Duration::from_secs(24 * 3600 + 1);
        assert!(NowPlayingView::from_data(&d, late, UTC, 0.0).is_none());
    }

    #[test]
    fn art_only_when_the_slot_revision_matches() {
        let t0 = Instant::now();
        let d = data(track(Some(7)), t0);
        let v = NowPlayingView::from_data(&d, t0, UTC, 0.0).unwrap();
        assert!(v.art.is_none(), "empty slot: placeholder");
        let art = Arc::new(treat_art_src(&[90u8; 56 * 56 * 3]));
        d.images.0.install(Slot::NowPlaying, 6, art.clone());
        assert!(NowPlayingView::from_data(&d, t0, UTC, 0.0)
            .unwrap()
            .art
            .is_none());
        d.images.0.install(Slot::NowPlaying, 7, art);
        assert!(NowPlayingView::from_data(&d, t0, UTC, 0.0)
            .unwrap()
            .art
            .is_some());
        let d2 = data(track(Some(8)), t0);
        assert!(NowPlayingView::from_data(&d2, t0, UTC, 0.0)
            .unwrap()
            .art
            .is_none());
    }

    #[test]
    fn placeholder_draws_in_accent() {
        let mut cv = Canvas::new();
        let mut v = NowPlayingView::from_ref(None);
        v.title.clear();
        render(&mut cv, 1.0, &v);
        // The vinyl label (radius < 7 at the sleeve centre) is the accent colour.
        assert_eq!(cv.getpx(36.0, 32.0), p::ACCENT);
    }
}

#[cfg(test)]
mod i18n_tests {
    use super::*;
    use crate::lw::data::{LwMedia, LwSnapshot};
    use crate::lw::gfx::font::{seamlog_start, seamlog_take};

    fn view(title: &str, artist: &str, album: &str) -> NowPlayingView {
        NowPlayingView {
            title: title.into(),
            artist: artist.into(),
            album: album.into(),
            ..NowPlayingView::from_ref(None)
        }
    }

    #[test]
    fn cjk_text_survives_from_data() {
        let mut d = LwData::default();
        let now = Instant::now();
        let m = LwMedia {
            state: Some("playing".into()),
            title: "まぁいっか / Oh Well".into(),
            artist: "White Girl".into(),
            album: Some("ポップコーン \" Popcorn \"".into()),
            ..LwMedia::default()
        };
        d.apply(
            &LwSnapshot {
                media: Some(Some(m)),
                ..LwSnapshot::default()
            },
            now,
            true,
        );
        let v = NowPlayingView::from_data(&d, now, 1_767_268_800.0, 0.0).unwrap();
        assert_eq!(v.title, "まぁいっか / Oh Well");
        assert_eq!(v.album, "ポップコーン \" Popcorn \"");
    }

    #[test]
    fn wide_rows_keep_the_seam_and_the_art_clear() {
        for v in [
            view(
                "まぁいっか / Oh Well",
                "White Girl",
                "ポップコーン \" Popcorn \"",
            ),
            view("Midnight", "宇多田ヒカル", "初恋 😊"),
            view(
                "你好世界 你好世界 你好世界",
                "안녕하세요 안녕하세요",
                "Ελλάδα Привет",
            ),
        ] {
            for t in [0.0, 1.0, 4.0, 9.0, 33.0] {
                let mut cv = Canvas::new();
                seamlog_start();
                render(&mut cv, t, &v);
                assert!(seamlog_take().is_empty(), "{v:?} t={t}");
            }
        }
    }

    #[test]
    fn ascii_rows_do_not_move() {
        // The 12 px title only uses the gap above the artist: the ASCII artist row is the same.
        let rows = |v: &NowPlayingView| {
            let mut cv = Canvas::new();
            render(&mut cv, 0.0, v);
            (20..32)
                .map(|y| cv.fb[(y * 128 + 68) * 3..(y * 128 + 124) * 3].to_vec())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            rows(&view("Midnight", "ARTIST", "ALBUM")),
            rows(&view("まぁいっか", "ARTIST", "ALBUM"))
        );
    }
}
