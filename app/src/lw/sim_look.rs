//! Offline simulator helpers (feature `sim`): state JSON to scene input, frame runner, LED look and sheets.

use super::gfx::canvas::Canvas;
use super::gfx::color::PhotoTone;
use super::gfx::color::{to_lab, FloorMemo};
use super::gfx::font::{text, ClockCfg, Colon, FontId, TextOpts};
use super::rng::Seq;
use super::scenes::air::AirView;
use super::scenes::alert::AlertView;
use super::scenes::banner::BannerView;
use super::scenes::calendar::CalendarView;
use super::scenes::digest::DigestView;
use super::scenes::dryer::DryerView;
use super::scenes::energy::EnergyView;
use super::scenes::night::NightClock;
use super::scenes::printer::PrinterView;
use super::scenes::ride::{RideSumView, RideView};
use super::scenes::vacuum::VacuumView;
use super::scenes::washer::{WasherRaw, WasherSm, WasherView};
use super::scenes::weather::WeatherCtx;
use super::scenes::{make, render_frame_tone, FrameCtx, Scene, SceneInput};
use super::world::{Sky, Tod, WorldIn, Wx};
use image::RgbImage;
use serde_json::Value;

pub const W: usize = 128;
pub const H: usize = 64;
/// Extra dot pitches between columns 63 and 64 (two chained 64x64 panels).
pub const SEAM: f64 = 1.5;
const FLOOR: f64 = 0.22;
const DT: f64 = 0.05;

pub fn parse_tod(s: &str) -> Result<Tod, String> {
    match s {
        "day" => Ok(Tod::Day),
        "dusk" => Ok(Tod::Dusk),
        "night" => Ok(Tod::Night),
        _ => Err(format!("bad tod {s}")),
    }
}

pub fn parse_wx(s: &str) -> Result<Wx, String> {
    match s {
        "clear" => Ok(Wx::Clear),
        "cloudy" => Ok(Wx::Cloudy),
        "rain" => Ok(Wx::Rain),
        "snow" => Ok(Wx::Snow),
        "storm" => Ok(Wx::Storm),
        _ => Err(format!("bad wx {s}")),
    }
}

pub fn parse_sky(s: &str) -> Result<Sky, String> {
    Sky::parse(s).ok_or_else(|| format!("bad sky {s}"))
}

fn opt<T>(v: &Value, k: &str, f: impl Fn(&str) -> Result<T, String>) -> Result<Option<T>, String> {
    match v[k].as_str() {
        Some(s) => f(s).map(Some),
        None => Ok(None),
    }
}

fn clock_cfg(v: &Value) -> ClockCfg {
    let mut c = ClockCfg::default();
    let k = &v["clock"];
    if let Some(b) = k["h12"].as_bool() {
        c.h12 = b;
    }
    if let Some(b) = k["seconds"].as_bool() {
        c.seconds = b;
    }
    if let Some(b) = k["lead0"].as_bool() {
        c.lead0 = b;
    }
    if k["colon"].as_str() == Some("blink") {
        c.colon = Colon::Blink;
    }
    c
}

/// Seconds into a world at which its thumbnail is taken.
pub const THUMB_T: f64 = 8.0;

/// The web picker's thumbnail of one world: a clear day, no overlay, no brightness floor.
pub fn thumb(id: &'static str) -> Result<RgbImage, String> {
    let ctx = WeatherCtx {
        world_id: id,
        world: WorldIn {
            tod: Some(Tod::Day),
            wx: Some(Wx::Clear),
            sky: Some(Sky::Clear),
            ..WorldIn::default()
        },
        ..WeatherCtx::default()
    };
    let mut run = Run::new("world", SceneInput::Weather(ctx), true, (1, 4001))?;
    run.floor = (0.0, 1.0, 0.0);
    let fb = still_from_start(&mut run, THUMB_T);
    Ok(raw_look(&fb, 1.0, 1))
}

/// A style, its world ids and its sprite.
pub type ThumbSheet = (&'static str, Vec<&'static str>, RgbImage);

/// One sprite per style, the style's worlds top to bottom in catalog order.
pub fn thumb_sheets() -> Result<Vec<ThumbSheet>, String> {
    let mut styles: Vec<(&str, Vec<&str>)> = Vec::new();
    for m in &crate::lw::world::WORLD_META {
        match styles.iter_mut().find(|s| s.0 == m.style) {
            Some(s) => s.1.push(m.id),
            None => styles.push((m.style, vec![m.id])),
        }
    }
    styles
        .into_iter()
        .map(|(style, ids)| {
            let mut sheet = RgbImage::new(W as u32, (H * ids.len()) as u32);
            for (i, id) in ids.iter().enumerate() {
                image::imageops::replace(&mut sheet, &thumb(id)?, 0, (H * i) as i64);
            }
            Ok((style, ids, sheet))
        })
        .collect()
}

/// Writes `<style>.png` per style and `ids.txt` (`style id` per line, sheet order) into `dir`.
pub fn write_thumbs(dir: &std::path::Path) -> Result<(), String> {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let sheets = thumb_sheets()?;
    let err = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(dir).map_err(err)?;
    for f in std::fs::read_dir(dir).map_err(err)? {
        let p = f.map_err(err)?.path();
        if p.extension().is_some_and(|x| x == "png") {
            std::fs::remove_file(p).map_err(err)?;
        }
    }
    let mut list = String::new();
    for (style, ids, sheet) in sheets {
        let f = std::fs::File::create(dir.join(format!("{style}.png"))).map_err(err)?;
        sheet
            .write_with_encoder(PngEncoder::new_with_quality(
                std::io::BufWriter::new(f),
                CompressionType::Best,
                FilterType::Adaptive,
            ))
            .map_err(|e| e.to_string())?;
        for id in ids {
            list.push_str(&format!("{style} {id}\n"));
        }
    }
    std::fs::write(dir.join("ids.txt"), list).map_err(err)
}

/// State JSON (REF scenario `state` shape plus the extras below) to scene input.
/// weather: tod, wx, wind, haze, lights, future, futureWind, sky, clock{h12,seconds,lead0,colon}.
/// night: hh, mm, ss (default REF mock). washer: program, elapsed, known, done, done_t, or `raw`
/// {program,state,elapsed_s,total_min,remaining_min,tod_min} through `WasherSm`.
pub fn input_from_state(scene: &str, v: &Value, t: f64) -> Result<SceneInput, String> {
    Ok(match scene {
        "fonts" => SceneInput::None,
        "night" => {
            let mut n = NightClock::reference(t);
            n.cfg = clock_cfg(v);
            for (k, f) in [("hh", 0), ("mm", 1), ("ss", 2)] {
                if let Some(x) = v[k].as_i64() {
                    match f {
                        0 => n.hh = x as i32,
                        1 => n.mm = x as i32,
                        _ => n.ss = x as i32,
                    }
                }
            }
            SceneInput::Night(n)
        }
        "weather" => SceneInput::Weather(WeatherCtx {
            world_id: v["world"]
                .as_str()
                .and_then(|w| {
                    crate::lw::world::WORLD_IDS
                        .iter()
                        .copied()
                        .find(|i| *i == w)
                })
                .unwrap_or(""),
            world: WorldIn {
                tod: opt(v, "tod", parse_tod)?,
                wx: opt(v, "wx", parse_wx)?,
                wind: v["wind"].as_f64(),
                haze: v["haze"].as_f64(),
                lights: v["lights"].as_bool(),
                future: opt(v, "future", parse_wx)?,
                future_wind: v["futureWind"].as_f64(),
                sky: opt(v, "sky", parse_sky)?,
            },
            clock: clock_cfg(v),
            ov: None,
            ..WeatherCtx::default()
        }),
        "washer" => {
            if v["raw"].is_object() {
                let r = &v["raw"];
                let raw = WasherRaw {
                    program: r["program"].as_str().unwrap_or(""),
                    state: r["state"].as_str().unwrap_or("running"),
                    elapsed_s: r["elapsed_s"].as_f64().unwrap_or(0.0),
                    total_min: r["total_min"].as_f64(),
                    remaining_min: r["remaining_min"].as_f64(),
                };
                let tod = r["tod_min"].as_i64().unwrap_or(12 * 60) as i32;
                let view = WasherSm::new()
                    .update(&raw, 0.0, t, tod, clock_cfg(v))
                    .ok_or("washer scene not shown for this raw state")?;
                SceneInput::Washer(view)
            } else {
                SceneInput::Washer(WasherView::from_ref(
                    v["program"].as_str().unwrap_or("autosoak30"),
                    v["elapsed"].as_f64().unwrap_or(0.0),
                    v["known"].as_bool().unwrap_or(true),
                    v["done"].as_bool().unwrap_or(false),
                    v["done_t"].as_f64().unwrap_or(0.0),
                ))
            }
        }
        "almanac" => SceneInput::Almanac(super::scenes::almanac::AlmanacView::reference()),
        "dryer" => SceneInput::Dryer(DryerView::from_ref(v["view"].as_str())),
        "calendar" => {
            let mut c = CalendarView::from_ref(v["min"].as_i64().unwrap_or(42) as i32);
            for (k, dst) in [("title", &mut c.title), ("title2", &mut c.title2)] {
                if let Some(s) = v[k].as_str().and_then(crate::lw::gfx::text::clean) {
                    *dst = s;
                }
            }
            SceneInput::Calendar(c)
        }
        "nowplaying" => {
            let mut n = super::scenes::nowplaying::NowPlayingView::from_ref(None);
            for (k, dst) in [
                ("title", &mut n.title),
                ("artist", &mut n.artist),
                ("album", &mut n.album),
            ] {
                if let Some(s) = v[k].as_str().and_then(crate::lw::gfx::text::clean) {
                    *dst = s;
                }
            }
            SceneInput::NowPlaying(n)
        }
        "air" => SceneInput::Air(AirView::from_ref(
            v["indoor"].as_f64().unwrap_or(48.0),
            v["outdoor"].as_f64().unwrap_or(6.0),
            v["fan"].as_u64().unwrap_or(3) as u8,
            v["preset"].as_str().unwrap_or("Manual"),
            v["filter"].as_f64().unwrap_or(23.0),
        )),
        "gallery" => {
            use crate::lw::image::{decode, gallery_src_for, lift_dark, quant_gallery};
            use crate::models::{LwDither, LwDownscale, LwGallery, LwPalette, LwPortrait, LwStyle};
            let path = v["image"].as_str().ok_or("gallery needs state.image")?;
            let s = decode(&std::fs::read(path).map_err(|e| e.to_string())?)?;
            let photo = v["photo"].as_bool().unwrap_or(true);
            let o = LwGallery {
                palette: if v["palette"].as_str() == Some("adaptive") {
                    LwPalette::Adaptive
                } else {
                    LwPalette::Fixed
                },
                style: if v["style"].as_str() == Some("faithful") {
                    LwStyle::Faithful
                } else {
                    LwStyle::PixelArt
                },
                downscale: if v["downscale"].as_str() == Some("feature") {
                    LwDownscale::Feature
                } else {
                    LwDownscale::Area
                },
                dither: if v["dither"].as_str() == Some("blue_noise") {
                    LwDither::BlueNoise
                } else {
                    LwDither::Bayer
                },
                auto_levels: v["auto_levels"].as_bool().unwrap_or(true),
                portrait: match v["portrait"].as_str() {
                    Some("fit") => LwPortrait::Fit,
                    Some("crop") => LwPortrait::Crop,
                    _ => LwPortrait::CropFit,
                },
                ..LwGallery::default()
            };
            let mut f = gallery_src_for(&s, &o).ok_or("skipped")?;
            if !photo {
                lift_dark(&mut f);
            }
            SceneInput::Gallery(crate::lw::scenes::gallery::GalleryView {
                img: std::sync::Arc::new(if photo {
                    crate::lw::image::treat_src(&f, o)
                } else {
                    quant_gallery(&f, o)
                }),
                photo,
                mo: Default::default(),
            })
        }
        "energy" => {
            SceneInput::Energy(EnergyView::from_ref(v["mode"].as_str().unwrap_or("normal")))
        }
        "printer" => {
            SceneInput::Printer(PrinterView::from_state(v).unwrap_or_else(PrinterView::demo))
        }
        "vacuum" => SceneInput::Vacuum(VacuumView::from_state(v).unwrap_or_else(VacuumView::demo)),
        "ride" => {
            SceneInput::Ride(RideView::from_state(v).unwrap_or_else(|| RideView::demo(t.floor())))
        }
        "ridesum" => SceneInput::RideSummary(if v.get("elapsed").is_some() {
            RideSumView::from_state(v)
        } else {
            RideSumView::demo()
        }),
        "banner" => SceneInput::Banner(BannerView::from_ref()),
        "alert" => SceneInput::Alert(AlertView::from_ref(v["n"].as_u64().unwrap_or(0) as usize)),
        "digest" => SceneInput::Digest(DigestView::from_ref()),
        "sentinel" => match sentinel_part(t) {
            "banner" => SceneInput::Banner(BannerView::from_ref()),
            "alert" => SceneInput::Alert(AlertView::from_ref((t / 18.0) as usize)),
            _ => SceneInput::Digest(DigestView::from_ref()),
        },
        _ => return Err(format!("unknown scene {scene}")),
    })
}

/// Registry id of the REF sentinel phase at `t` (banner 0-6 s, alert 6-12 s, digest 12-18 s).
pub fn sentinel_part(t: f64) -> &'static str {
    match t % 18.0 {
        ph if ph < 6.0 => "banner",
        ph if ph < 12.0 => "alert",
        _ => "digest",
    }
}

/// Registry id for a scenario scene (`sentinel` is three scenes over time).
pub fn registry_id(scene: &str, t: f64) -> &str {
    if scene == "sentinel" {
        sentinel_part(t)
    } else {
        scene
    }
}

/// Frame runner: shared scene state across frames, two deterministic RNG streams.
pub struct Run {
    scene: Box<dyn Scene>,
    cv: Canvas,
    memo: FloorMemo,
    ev: Seq,
    amb: Seq,
    synced: bool,
    pub bright: f64,
    /// Floor, chroma boost and spread (default: the sim's fixed 0.22 floor).
    pub floor: (f64, f64, f64),
    pub tone: PhotoTone,
}

impl Run {
    pub fn new(
        id: &str,
        input: SceneInput,
        synced: bool,
        seeds: (u32, u32),
    ) -> Result<Run, String> {
        let scene = make(id, input).ok_or_else(|| format!("cannot build scene {id}"))?;
        let bright = scene.flags().bright;
        Ok(Run {
            scene,
            cv: Canvas::new(),
            memo: FloorMemo::new(),
            ev: Seq::new(seeds.0),
            amb: Seq::new(seeds.1),
            synced,
            bright,
            floor: (FLOOR, 1.0, 0.0),
            tone: PhotoTone::default(),
        })
    }

    /// Runner for an already built scene (test cards).
    pub fn from_scene(scene: Box<dyn Scene>, synced: bool, seeds: (u32, u32)) -> Run {
        let bright = scene.flags().bright;
        Run {
            scene,
            cv: Canvas::new(),
            memo: FloorMemo::new(),
            ev: Seq::new(seeds.0),
            amb: Seq::new(seeds.1),
            synced,
            bright,
            floor: (FLOOR, 1.0, 0.0),
            tone: PhotoTone::default(),
        }
    }

    /// Renders one frame at `t` (after lint and floor, before `bright`); returns the framebuffer.
    pub fn step(&mut self, t: f64) -> &[u8] {
        let mut c = FrameCtx {
            t,
            dt: DT,
            synced: self.synced,
            ev: &mut self.ev,
            amb: &mut self.amb,
        };
        render_frame_tone(
            self.scene.as_mut(),
            &mut self.cv,
            &mut c,
            self.floor,
            self.tone,
            &mut self.memo,
        );
        &self.cv.fb
    }

    /// Warm-up frames at 0.05 steps ending with a frame at exactly `t`.
    pub fn still(&mut self, t: f64, warmup: usize) -> Vec<u8> {
        for i in 0..warmup {
            self.step(t - (warmup - i) as f64 * DT);
        }
        self.step(t).to_vec()
    }
}

/// Runs frames from 0 in 0.05 steps up to `t` (capped at 400 warm-up frames), returns the final fb.
pub fn still_from_start(run: &mut Run, t: f64) -> Vec<u8> {
    let n = ((t / DT).round() as usize).min(400);
    run.still(t, n)
}

pub fn out_size(zoom: usize) -> (usize, usize) {
    (((W as f64 + SEAM) * zoom as f64).round() as usize, H * zoom)
}

/// Raw look: nearest upscale of fb*bright.
pub fn raw_look(fb: &[u8], bright: f64, zoom: usize) -> RgbImage {
    let mut img = RgbImage::new((W * zoom) as u32, (H * zoom) as u32);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let i = ((y as usize / zoom) * W + x as usize / zoom) * 3;
        *p = image::Rgb([0, 1, 2].map(|k| (fb[i + k] as f64 * bright).min(255.0) as u8));
    }
    img
}

fn box_half(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let (nw, nh) = (w / 2, h / 2);
    let mut o = vec![0.0; nw * nh * 3];
    for y in 0..nh {
        for x in 0..nw {
            for k in 0..3 {
                let s = |dx, dy| src[((y * 2 + dy) * w + x * 2 + dx) * 3 + k];
                o[(y * nw + x) * 3 + k] = (s(0, 0) + s(1, 0) + s(0, 1) + s(1, 1)) / 4.0;
            }
        }
    }
    o
}

fn blur(buf: &mut [f32], w: usize, h: usize, sigma: f64) {
    let r = (sigma * 3.0).ceil() as isize;
    let ker: Vec<f32> = {
        let k: Vec<f64> = (-r..=r)
            .map(|i| (-((i * i) as f64) / (2.0 * sigma * sigma)).exp())
            .collect();
        let s: f64 = k.iter().sum();
        k.iter().map(|v| (v / s) as f32).collect()
    };
    let mut tmp = vec![0.0f32; buf.len()];
    for y in 0..h {
        for x in 0..w {
            for k in 0..3 {
                let mut a = 0.0;
                for (j, kv) in ker.iter().enumerate() {
                    let xx = (x as isize + j as isize - r).clamp(0, w as isize - 1) as usize;
                    a += kv * buf[(y * w + xx) * 3 + k];
                }
                tmp[(y * w + x) * 3 + k] = a;
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            for k in 0..3 {
                let mut a = 0.0;
                for (j, kv) in ker.iter().enumerate() {
                    let yy = (y as isize + j as isize - r).clamp(0, h as isize - 1) as usize;
                    a += kv * tmp[(yy * w + x) * 3 + k];
                }
                buf[(y * w + x) * 3 + k] = a;
            }
        }
    }
}

/// LED look (REF painter): round dots with an off-state, a 1.5-pitch seam gap between x=63 and 64,
/// and a blurred glow of the 32x16 downscale (blur 5/640 of the panel width, alpha 0.85).
pub fn led_look(fb: &[u8], bright: f64, zoom: usize) -> RgbImage {
    let (pw, ph) = out_size(zoom);
    let pit = zoom as f64;
    let rr = pit * 0.4;
    let src: Vec<f32> = fb
        .iter()
        .map(|&v| (v as f64 * bright).min(255.0) as f32)
        .collect();
    let tiny = box_half(&box_half(&src, W, H), W / 2, H / 2);
    let (tw, th) = (W / 4, H / 4);
    let mut glow = vec![0.0f32; pw * ph * 3];
    for y in 0..ph {
        let fy = ((y as f64 + 0.5) * th as f64 / ph as f64 - 0.5).clamp(0.0, th as f64 - 1.0);
        let (y0, ty) = (fy.floor() as usize, (fy - fy.floor()) as f32);
        let y1 = (y0 + 1).min(th - 1);
        for x in 0..pw {
            let fx = ((x as f64 + 0.5) * tw as f64 / pw as f64 - 0.5).clamp(0.0, tw as f64 - 1.0);
            let (x0, tx) = (fx.floor() as usize, (fx - fx.floor()) as f32);
            let x1 = (x0 + 1).min(tw - 1);
            for k in 0..3 {
                let g = |xx: usize, yy: usize| tiny[(yy * tw + xx) * 3 + k];
                let top = g(x0, y0) * (1.0 - tx) + g(x1, y0) * tx;
                let bot = g(x0, y1) * (1.0 - tx) + g(x1, y1) * tx;
                glow[(y * pw + x) * 3 + k] = top * (1.0 - ty) + bot * ty;
            }
        }
    }
    blur(&mut glow, pw, ph, pw as f64 * 5.0 / 640.0);
    let off = [13.0f32, 13.0, 15.0];
    let mut img = RgbImage::new(pw as u32, ph as u32);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (xu, yu) = (x as usize, y as usize);
        let xp = (xu as f64 + 0.5) / pit;
        let col = if xp < 64.0 {
            Some(xp.floor() as usize)
        } else if xp >= 64.0 + SEAM {
            Some((xp - SEAM).floor() as usize)
        } else {
            None
        };
        let mut o = [0.0f32; 3];
        if let Some(c) = col.filter(|&c| c < W) {
            let row = yu / zoom;
            let cx = (c as f64 + 0.5 + if c >= 64 { SEAM } else { 0.0 }) * pit;
            let cy = (row as f64 + 0.5) * pit;
            let d = ((xu as f64 + 0.5 - cx).powi(2) + (yu as f64 + 0.5 - cy).powi(2)).sqrt();
            let cov = (rr + 0.5 - d).clamp(0.0, 1.0) as f32;
            for k in 0..3 {
                o[k] = (src[(row * W + c) * 3 + k] + off[k]) * cov;
            }
        }
        for k in 0..3 {
            o[k] += 0.85 * glow[(yu * pw + xu) * 3 + k];
            p.0[k] = o[k].clamp(0.0, 255.0) as u8;
        }
    }
    img
}

fn de(a: &[u8], b: &[u8]) -> f64 {
    let (la, lb) = (to_lab([a[0], a[1], a[2]]), to_lab([b[0], b[1], b[2]]));
    ((la[0] - lb[0]).powi(2) + (la[1] - lb[1]).powi(2) + (la[2] - lb[2]).powi(2)).sqrt()
}

/// Per-pixel OKLab distance heatmap (0 = dark grey, ramp to red at dE >= 0.1) and the max dE.
pub fn diff_heat(a: &[u8], b: &[u8], zoom: usize) -> (RgbImage, f64) {
    let (pw, ph) = out_size(zoom);
    let mut max = 0.0f64;
    let d: Vec<f64> = a
        .as_chunks::<3>()
        .0
        .iter()
        .zip(b.as_chunks::<3>().0.iter())
        .map(|(x, y)| {
            let v = if x == y { 0.0 } else { de(x, y) };
            max = max.max(v);
            v
        })
        .collect();
    let mut img = RgbImage::new(pw as u32, ph as u32);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let c = ((x as usize * W) / pw).min(W - 1);
        let v = d[(y as usize / zoom) * W + c];
        *p = if v == 0.0 {
            image::Rgb([16, 16, 16])
        } else {
            let k = (v / 0.1).min(1.0);
            image::Rgb([
                (60.0 + 195.0 * k) as u8,
                (200.0 * (1.0 - k)) as u8,
                (140.0 * (1.0 - k)) as u8,
            ])
        };
    }
    (img, max)
}

fn label(s: &str, w: usize, zoom: usize) -> RgbImage {
    let mut cv = Canvas::new();
    text(
        &mut cv,
        FontId::Mote,
        &s.to_ascii_uppercase(),
        1.0,
        1.0,
        [220, 220, 220],
        &TextOpts::default(),
    );
    let f = zoom.max(1);
    let mut img = RgbImage::new(w as u32, (8 * f) as u32);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (sx, sy) = (x as usize / f, y as usize / f);
        *p = if sx < W {
            let i = (sy * W + sx) * 3;
            image::Rgb([cv.fb[i], cv.fb[i + 1], cv.fb[i + 2]])
        } else {
            image::Rgb([0, 0, 0])
        };
    }
    img
}

/// Renders every scenario in `scenarios.json` (directory `dir`) into a grid; with `diff`, each cell
/// is followed by its dE heatmap against the fixture. Returns the image and `(id, max dE)` per scenario.
pub fn sheet(
    dir: &std::path::Path,
    diff: bool,
    zoom: usize,
) -> Result<(RgbImage, Vec<(String, f64)>), String> {
    let sc: Value = serde_json::from_slice(
        &std::fs::read(dir.join("scenarios.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let list = sc["scenarios"].as_array().ok_or("no scenarios")?;
    let (tw, th) = out_size(zoom);
    let lh = 8 * zoom.max(1);
    let per = if diff { 2 } else { 1 };
    let cols = if diff { 2 } else { 3 };
    let (cw, ch) = (tw + 4, th + lh + 4);
    let rows = list.len().div_ceil(cols);
    let mut sheet = RgbImage::from_pixel(
        (cols * per * cw) as u32,
        (rows * ch) as u32,
        image::Rgb([5, 5, 6]),
    );
    let mut maxes = Vec::new();
    for (n, s) in list.iter().enumerate() {
        let id = s["id"].as_str().ok_or("id")?;
        let scene = s["scene"].as_str().ok_or("scene")?;
        let t = s["t"].as_f64().ok_or("t")?;
        let warm = s["warmup"].as_u64().unwrap_or(0) as usize;
        let st = &s["state"];
        let mut st2 = st.clone();
        if scene == "washer" {
            st2["done_t"] = (t - warm as f64 * DT).into();
        }
        let input = input_from_state(scene, &st2, t)?;
        let seeds = (
            s["seeds"]["ev"].as_u64().unwrap_or(1) as u32,
            s["seeds"]["amb"].as_u64().unwrap_or(1) as u32,
        );
        let mut run = Run::new(
            registry_id(scene, t),
            input,
            st["synced"].as_bool().unwrap_or(true),
            seeds,
        )?;
        let fb = run.still(t, warm);
        let (col, row) = (n % cols, n / cols);
        let (ox, oy) = ((col * per * cw) as i64, (row * ch) as i64);
        image::imageops::overlay(
            &mut sheet,
            &led_look(&fb, run.bright, zoom),
            ox + 2,
            oy + lh as i64 + 2,
        );
        let mut cap = id.to_string();
        if diff {
            let fx = image::open(dir.join("fixtures").join(format!("{id}.png")))
                .map_err(|e| e.to_string())?
                .to_rgb8();
            let (heat, m) = diff_heat(&fb, fx.as_raw(), zoom);
            image::imageops::overlay(&mut sheet, &heat, ox + cw as i64 + 2, oy + lh as i64 + 2);
            cap = format!("{id} dE {m:.4}");
            maxes.push((id.to_string(), m));
        }
        image::imageops::overlay(&mut sheet, &label(&cap, cw, zoom), ox + 2, oy);
    }
    Ok((sheet, maxes))
}

/// Bench targets: (label, scene id, state JSON). `card:*` are test cards, `director:*` run the Director.
pub const BENCH: &[(&str, &str, &str)] = &[
    ("fonts", "fonts", "{}"),
    ("night", "night", "{}"),
    (
        "weather:day-clear",
        "weather",
        r#"{"tod":"day","wx":"clear"}"#,
    ),
    (
        "weather:day-rain",
        "weather",
        r#"{"tod":"day","wx":"rain"}"#,
    ),
    (
        "weather:dusk-snow",
        "weather",
        r#"{"tod":"dusk","wx":"snow"}"#,
    ),
    (
        "weather:night-storm",
        "weather",
        r#"{"tod":"night","wx":"storm","future":"rain"}"#,
    ),
    ("washer", "washer", "{}"),
    ("almanac", "almanac", "{}"),
    ("dryer:single", "dryer", r#"{"view":"single"}"#),
    ("dryer:split", "dryer", r#"{"view":"split"}"#),
    ("calendar", "calendar", "{}"),
    ("air", "air", "{}"),
    ("energy", "energy", "{}"),
    ("banner", "banner", "{}"),
    ("alert", "alert", "{}"),
    ("digest", "digest", "{}"),
    ("card:seam", "card:seam", "{}"),
    ("card:floor", "card:floor", "{}"),
    ("card:palette", "card:palette", "{}"),
    ("card:sky", "card:sky", "{}"),
    ("card:fonts", "card:fonts", "{}"),
    ("card:clock", "card:clock", "{}"),
    ("card:night", "card:night", "{}"),
    ("card:strip-map", "card:strip-map", "{}"),
    ("card:text_i18n", "card:text_i18n", "{}"),
    ("director:auto-day", "director:day", "{}"),
    ("director:auto-night", "director:night", "{}"),
    ("director:laundry", "director:laundry", "{}"),
    ("director:p0-alert", "director:p0", "{}"),
];

/// Per-frame render time in microseconds: (p50, p99). Includes lint and floor.
/// Weather-scene bench of one world; worlds not ported yet are reported as errors.
pub fn bench_world(id: &str, state: &str, frames: usize) -> Result<(u32, u32), String> {
    match crate::lw::world::make_world(id) {
        None => Err("unknown world".into()),
        Some(w) if !w.ported() => Err("not ported".into()),
        Some(_) => bench("weather", state, frames),
    }
}

pub fn bench(scene: &str, state: &str, frames: usize) -> Result<(u32, u32), String> {
    use std::time::Instant;
    let v: Value = serde_json::from_str(state).map_err(|e| e.to_string())?;
    let mut us = Vec::with_capacity(frames);
    if let Some(mode) = scene.strip_prefix("director:") {
        use super::{Director, LwInputs, LwMode, LwPlaylist, Wall};
        use crate::models::{LwSettings, LwSite};
        use crate::pages::LocalTime;
        let settings = LwSettings {
            site: Some(LwSite {
                lat: 40.0,
                lon: -74.0,
            }),
            ..LwSettings::default()
        };
        use super::data::{LwHouse, LwSnapshot, LwWasher};
        let mut data = super::data::LwData::default();
        let snap = match mode {
            "laundry" => LwSnapshot {
                washer: Some(Some(LwWasher {
                    state: Some("running".into()),
                    program: Some("Cottons Medium".into()),
                    elapsed_s: Some(600.0),
                    total_min: Some(35.0),
                    time_remaining_min: Some(25.0),
                })),
                ..Default::default()
            },
            "p0" => LwSnapshot {
                house: Some(Some(LwHouse {
                    alarm: Some("triggered".into()),
                    ..Default::default()
                })),
                ..Default::default()
            },
            _ => LwSnapshot::default(),
        };
        data.apply(&snap, Instant::now(), true);
        let inp = LwInputs {
            settings,
            data: std::sync::Arc::new(data),
            rev: 1,
            time: Default::default(),
            control: None,
            paused: false,
            paused_until: None,
            show_until: None,
        };
        let hour = if mode == "night" { 23 } else { 12 };
        let mut d = Director::new();
        let mut f = crate::render::Frame::blank();
        let t0 = Instant::now();
        for k in 0..frames {
            let wall = Wall {
                utc_s: 1.8e9,
                local: LocalTime {
                    year: 2026,
                    month: 12,
                    day: 17,
                    weekday: 4,
                    hour,
                    minute: 0,
                    second: (k % 60) as u8,
                },
            };
            // One real render every call: step the clock by 40 ms, walking through the rotation.
            let now = t0 + std::time::Duration::from_millis(40 * k as u64);
            let s = Instant::now();
            d.render(now, wall, &inp, &LwMode::Playlist(LwPlaylist::Auto), &mut f);
            us.push(s.elapsed().as_micros() as u32);
        }
    } else {
        let t = 5.0;
        let mut run = if let Some(card) = scene.strip_prefix("card:") {
            let sc = super::testcards::make(card, ClockCfg::default(), NightClock::reference(t))
                .ok_or("unknown card")?;
            Run::from_scene(sc, true, (1, 4001))
        } else {
            Run::new(scene, input_from_state(scene, &v, t)?, true, (1, 4001))?
        };
        for k in 0..frames {
            let s = std::time::Instant::now();
            run.step(t + k as f64 * 0.033);
            us.push(s.elapsed().as_micros() as u32);
        }
    }
    us.sort_unstable();
    Ok((
        us[us.len() / 2],
        us[(us.len() * 99 / 100).min(us.len() - 1)],
    ))
}

#[cfg(test)]
mod thumb_tests {
    #[test]
    fn thumbnails_are_deterministic() {
        for id in ["skyline", "lamp"] {
            assert!(
                super::thumb(id).unwrap() == super::thumb(id).unwrap(),
                "{id}"
            );
        }
    }
}
