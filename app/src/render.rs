//! Frame rendering, white balance, strip effects. Pure.

use crate::models::{Content, Rgb, StripEffect, StripSettings};
use embedded_graphics::{
    mono_font::{ascii::FONT_9X15, MonoTextStyle},
    pixelcolor::Rgb888,
    prelude::*,
    primitives::Rectangle,
    text::{Baseline, Text},
};

pub const PANEL_W: usize = 128;
pub const PANEL_H: usize = 64;
pub const STRIP_LEDS: usize = 46;

#[derive(Clone, PartialEq, Debug)]
pub struct Frame {
    pub px: Vec<[u8; 3]>,
}

impl Frame {
    pub fn blank() -> Self {
        Self {
            px: vec![[0; 3]; PANEL_W * PANEL_H],
        }
    }
}

impl OriginDimensions for Frame {
    fn size(&self) -> Size {
        Size::new(PANEL_W as u32, PANEL_H as u32)
    }
}

impl DrawTarget for Frame {
    type Color = Rgb888;
    type Error = core::convert::Infallible;

    fn draw_iter<I: IntoIterator<Item = Pixel<Rgb888>>>(
        &mut self,
        it: I,
    ) -> Result<(), Self::Error> {
        for Pixel(p, c) in it {
            if (0..PANEL_W as i32).contains(&p.x) && (0..PANEL_H as i32).contains(&p.y) {
                self.px[p.y as usize * PANEL_W + p.x as usize] = [c.r(), c.g(), c.b()];
            }
        }
        Ok(())
    }
}

/// Text font: 9x15 (14 characters across, 15 px tall on a 64 px panel).
const CHAR_W: i32 = 9;
const CHAR_H: i32 = 15;
const SCROLL_MS_PER_PX: u64 = 33;
const SCROLL_GAP: i32 = 64;
const SCENE_MS: u64 = 3000;

pub fn wheel(p: u8) -> [u8; 3] {
    match p {
        0..=84 => [p * 3, 255 - p * 3, 0],
        85..=169 => [255 - (p - 85) * 3, 0, (p - 85) * 3],
        _ => [0, (p - 170) * 3, 255 - (p - 170) * 3],
    }
}

#[derive(Clone, Copy)]
enum Scene {
    Border,
    Gradient,
    Moving,
}

fn pixel(scene: Scene, x: usize, y: usize, t: u32) -> [u8; 3] {
    match scene {
        Scene::Border => {
            let (hx, panel) = (x % 64, x / 64);
            if hx == 0 || hx == 63 || y == 0 || y == PANEL_H - 1 {
                if panel == 0 {
                    [255, 255, 255]
                } else {
                    [255, 160, 0]
                }
            } else {
                [0, 0, 0]
            }
        }
        Scene::Gradient => {
            let r = (x * 255 / (PANEL_W - 1)) as u8;
            [r, (y * 255 / (PANEL_H - 1)) as u8, 255 - r]
        }
        Scene::Moving => {
            let t = t % 256; // periods divide 256; avoids overflow
            let h = (x as u32 * 2 + y as u32 * 2 + t * 3) % 256;
            let bar = (x as u32 + t * 2) % PANEL_W as u32;
            if bar < 3 {
                [255, 255, 255]
            } else {
                wheel(h as u8)
            }
        }
    }
}

/// Draws `text` as lines split on '\n', centred vertically; a line wider than the panel scrolls.
fn draw_text(text: &str, color: Rgb, t_ms: u64, out: &mut Frame) {
    draw_text_in(text, color, t_ms, out, 0, PANEL_W as i32);
}

/// As `draw_text`, confined to the columns `x0..x0 + w` (centred and scrolled within them).
pub(crate) fn draw_text_in(
    text: &str,
    color: Rgb,
    t_ms: u64,
    out: &mut Frame,
    x0: i32,
    w_area: i32,
) {
    let mut out = out.clipped(&Rectangle::new(
        Point::new(x0, 0),
        Size::new(w_area.max(0) as u32, PANEL_H as u32),
    ));
    let style = MonoTextStyle::new(&FONT_9X15, Rgb888::new(color.r, color.g, color.b));
    let lines: Vec<&str> = text.split('\n').collect();
    let y0 = (PANEL_H as i32 - CHAR_H * lines.len() as i32) / 2;
    for (i, line) in lines.iter().enumerate() {
        let y = y0 + CHAR_H * i as i32;
        let w = line.chars().count() as i32 * CHAR_W;
        let mut put = |x: i32| {
            let _ =
                Text::with_baseline(line, Point::new(x, y), style, Baseline::Top).draw(&mut out);
        };
        if w <= w_area {
            put(x0 + (w_area - w) / 2);
        } else {
            let period = w + SCROLL_GAP;
            let off = ((t_ms / SCROLL_MS_PER_PX) % period as u64) as i32;
            put(x0 - off);
            put(x0 + period - off);
        }
    }
}

pub fn render_content(c: &Content, t_ms: u64, out: &mut Frame) {
    match c {
        // Pages and playlists are resolved by the engine (later task); blank until then.
        Content::Blank | Content::Page { .. } | Content::Playlist { .. } => out.px.fill([0; 3]),
        Content::Solid { color } => out.px.fill([color.r, color.g, color.b]),
        Content::Text { text, color } => {
            out.px.fill([0; 3]);
            draw_text(text, *color, t_ms, out);
        }
        Content::TestPattern => {
            let scene = match (t_ms / SCENE_MS) % 3 {
                0 => Scene::Border,
                1 => Scene::Gradient,
                _ => Scene::Moving,
            };
            let t = (t_ms / 16) as u32;
            for (i, px) in out.px.iter_mut().enumerate() {
                *px = pixel(scene, i % PANEL_W, i / PANEL_W, t);
            }
        }
    }
}

pub fn apply_white_balance(f: &mut Frame, wb: [f32; 3]) {
    for px in &mut f.px {
        for (v, g) in px.iter_mut().zip(wb) {
            *v = (f32::from(*v) * g).round().clamp(0.0, 255.0) as u8;
        }
    }
}

pub fn strip_pixels(s: &StripSettings, t_ms: u64, out: &mut [[u8; 3]; STRIP_LEDS]) {
    if !s.on {
        out.fill([0; 3]);
        return;
    }
    let c = [s.color.r, s.color.g, s.color.b];
    match s.effect {
        // `scene` and `motion` are drawn by the engine from the frame.
        StripEffect::Solid | StripEffect::Scene | StripEffect::Motion => out.fill(c),
        StripEffect::Rainbow => {
            let t = ((t_ms / 16) % 256) as u32;
            for (i, px) in out.iter_mut().enumerate() {
                *px = wheel(((i * 256 / STRIP_LEDS) as u32 + t) as u8);
            }
        }
        StripEffect::Breathe => {
            let ph = (t_ms % 4000) as f32 / 4000.0 * std::f32::consts::TAU;
            let k = 0.5 - 0.5 * ph.cos();
            out.fill(c.map(|v| (f32::from(v) * k).round() as u8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Rgb, StripEffect};

    const W: Rgb = Rgb {
        r: 255,
        g: 255,
        b: 255,
    };

    fn text(s: &str) -> Content {
        Content::Text {
            text: s.into(),
            color: W,
        }
    }

    #[test]
    fn multiline_text_is_stacked_and_centred() {
        let mut f = Frame::blank();
        render_content(&text("a\nb\nc"), 0, &mut f);
        // 3 lines of 15 px centred in 64 px: rows 9..54, nothing outside
        let rows = |r: std::ops::Range<usize>| {
            f.px[r.start * PANEL_W..r.end * PANEL_W]
                .iter()
                .any(|p| *p != [0; 3])
        };
        assert!(!rows(0..9));
        assert!(!rows(54..PANEL_H));
        for l in 0..3 {
            assert!(rows(9 + l * 15..24 + l * 15), "line {l}");
        }
    }

    #[test]
    fn white_balance_scales_channels() {
        let mut f = Frame::blank();
        f.px[0] = [200, 100, 50];
        f.px[1] = [255, 255, 255];
        apply_white_balance(&mut f, [1.0, 0.5, 0.0]);
        assert_eq!(f.px[0], [200, 50, 0]);
        assert_eq!(f.px[1], [255, 128, 0]);
    }

    #[test]
    fn text_longer_than_panel_scrolls() {
        let c = text("a very long scrolling message that overflows");
        let (mut a, mut b) = (Frame::blank(), Frame::blank());
        render_content(&c, 0, &mut a);
        render_content(&c, 1000, &mut b);
        assert_ne!(a, b);
    }

    #[test]
    fn short_text_is_static_and_centred() {
        let c = text("Hi");
        let (mut a, mut b) = (Frame::blank(), Frame::blank());
        render_content(&c, 0, &mut a);
        render_content(&c, 5000, &mut b);
        assert_eq!(a, b);
        assert!(a.px.iter().any(|p| *p != [0; 3]));
        // nothing near the edges
        assert!(a.px[..PANEL_W].iter().all(|p| *p == [0; 3]));
        let xs: Vec<usize> = (0..a.px.len())
            .filter(|i| a.px[*i] != [0; 3])
            .map(|i| i % PANEL_W)
            .collect();
        let (lo, hi) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        assert!(lo.abs_diff(PANEL_W - 1 - hi) <= 9);
    }

    #[test]
    fn blank_solid_and_pattern() {
        let mut f = Frame::blank();
        render_content(&Content::Solid { color: W }, 0, &mut f);
        assert!(f.px.iter().all(|p| *p == [255; 3]));
        render_content(&Content::Blank, 0, &mut f);
        assert!(f.px.iter().all(|p| *p == [0; 3]));
        render_content(&Content::TestPattern, 0, &mut f);
        assert_eq!(f.px[0], [255, 255, 255]); // border scene
        assert_eq!(f.px[64], [255, 160, 0]);
        render_content(&Content::TestPattern, 3000, &mut f);
        assert_eq!(f.px[0], [0, 0, 255]); // gradient
    }

    #[test]
    fn huge_time_does_not_panic() {
        let t = u64::MAX / 2;
        let mut f = Frame::blank();
        for k in 0..3 {
            render_content(
                &Content::TestPattern,
                t - t % 9000 + k * 3000 + 6000,
                &mut f,
            );
        }
        render_content(&Content::TestPattern, t, &mut f);
        let mut s = StripSettings {
            on: true,
            effect: StripEffect::Rainbow,
            ..StripSettings::default()
        };
        let mut o = [[0; 3]; STRIP_LEDS];
        strip_pixels(&s, t, &mut o);
        s.effect = StripEffect::Breathe;
        strip_pixels(&s, t, &mut o);
        render_content(&text("long long long long long long"), t, &mut f);
    }

    #[test]
    fn strip_effects() {
        let mut s = StripSettings {
            on: true,
            brightness: 255,
            color: Rgb {
                r: 10,
                g: 20,
                b: 30,
            },
            effect: StripEffect::Solid,
            ..StripSettings::default()
        };
        let mut o = [[9; 3]; STRIP_LEDS];
        strip_pixels(&s, 0, &mut o);
        assert!(o.iter().all(|p| *p == [10, 20, 30]));
        s.effect = StripEffect::Rainbow;
        let (mut a, mut b) = (o, o);
        strip_pixels(&s, 0, &mut a);
        strip_pixels(&s, 1000, &mut b);
        assert_ne!(a, b);
        assert_eq!(a[0], [0, 255, 0]);
        s.effect = StripEffect::Breathe;
        strip_pixels(&s, 0, &mut a);
        assert_eq!(a[0], [0, 0, 0]);
        strip_pixels(&s, 2000, &mut a);
        assert_eq!(a[0], [10, 20, 30]);
        s.on = false;
        strip_pixels(&s, 2000, &mut a);
        assert!(a.iter().all(|p| *p == [0; 3]));
    }
}
