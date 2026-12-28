//! Developer tool, never shipped: renders the strip of `motion` (and `scene`, for comparison)
//! over time through the real Director.
//! `STRIP_OUT=/dir cargo nextest run -p pi-matrix --lib --run-ignored only -E 'test(render_strip)'`
//! (`STRIP_CASE=rain,gif` picks cases; add `--release` for cost numbers).

use super::*;
use crate::lw::world::{Sky, Tod};
use crate::lw::{LwControl, LwMode, LwPlaylist, TimeStatus};
use crate::models::LwSettings;
use image::{Rgb, RgbImage};

const SECS: u32 = 10;
const WARM_S: u32 = 5;
const ZOOM: u32 = 8;
/// Simulated length of the lightning run, s.
const COUNT_S: u32 = 180;
/// Longest simulated wait for a real lightning flash, s.
const STORM_S: u32 = 600;
/// One image row (3 px) per this many frames.
const EVERY: u32 = 3;

enum Case {
    World(&'static str, Sky, Tod),
    /// A 10 fps animation shown as ordinary content.
    Gif,
}

/// Sunset sea with rolling waves and a boat crossing to the left.
fn gif(t: f32, f: &mut Frame) {
    let t = (t * 10.0).floor() / 10.0;
    for y in 0..PANEL_H {
        for x in 0..PANEL_W {
            let (fx, fy) = (x as f32, y as f32);
            let mut c = if y < 36 {
                [200, 90 + y as u8 * 2, 60]
            } else {
                let w = ((fx - 18.0 * t) / 7.0 + fy / 3.0).sin() * ((fx - 18.0 * t) / 3.1).sin();
                if w > 0.45 {
                    [150, 210, 235]
                } else {
                    [15, 55, 110]
                }
            };
            let bx = (140.0 - 14.0 * t).rem_euclid(160.0) - 16.0;
            if (fx - bx).abs() < 9.0 - (fy - 44.0).max(0.0) && (40..50).contains(&y) {
                c = [230, 60, 40];
            }
            f.px[y * PANEL_W + x] = c;
        }
    }
}

fn save_panel(f: &Frame, path: &std::path::Path) {
    let img = RgbImage::from_fn(PANEL_W as u32 * 4, PANEL_H as u32 * 4, |x, y| {
        Rgb(f.px[(y / 4) as usize * PANEL_W + (x / 4) as usize])
    });
    img.save(path).unwrap();
}

type Bar = [[u8; 3]; STRIP_LEDS];

/// Mean brightness, 0..1.
fn mean(px: &[[u8; 3]]) -> f32 {
    let sum: f32 = px
        .iter()
        .map(|p| 0.21 * f32::from(p[0]) + 0.72 * f32::from(p[1]) + 0.07 * f32::from(p[2]))
        .sum();
    sum / (px.len() * 255) as f32
}

/// Frames at which `v` rises by more than `d` from its last trough.
fn rises(v: impl Iterator<Item = f32>, d: f32) -> Vec<usize> {
    let (mut low, mut high, mut up) = (f32::MAX, 0.0f32, false);
    let mut out = Vec::new();
    for (n, l) in v.enumerate() {
        if up {
            high = high.max(l);
            if l < high - d {
                (up, low) = (false, l);
            }
        } else {
            low = low.min(l);
            if l > low + d {
                (up, high) = (true, l);
                out.push(n);
            }
        }
    }
    out
}

fn render_case(out: &std::path::Path, name: &str, case: &Case) {
    let ss = |effect| StripSettings {
        on: true,
        effect,
        ..StripSettings::default()
    };
    let (motion, scene) = (ss(StripEffect::Motion), ss(StripEffect::Scene));
    let storm = name == "lightning";
    let mut director = Director::new();
    let (mut fm, mut fs) = (StripFx::default(), StripFx::default());
    let (mut a, mut b) = ([[0; 3]; STRIP_LEDS], [[0; 3]; STRIP_LEDS]);
    let mut frame = Frame::blank();
    let t0 = Instant::now();
    let mut bars: Vec<(Bar, Bar)> = Vec::new();
    let mut picture = Vec::new();
    let mut cost = Vec::new();
    // Share of the time each LED is pouring.
    let mut poured = [0.0f32; STRIP_LEDS];
    let mut raw = std::env::var_os("STRIP_RAW").map(|_| Vec::new());
    // First frame of the saved window.
    let mut first = (!storm).then_some((WARM_S * 60) as usize);
    let mut n = 0u32;
    loop {
        // The storm runs on for a while after the saved window, to count its flashes.
        let done = match first {
            Some(f) => n as usize >= f + (SECS * 60) as usize && (!storm || n >= COUNT_S * 60),
            None => n >= STORM_S * 60,
        };
        if done {
            break;
        }
        let t = n as f32 / 60.0;
        let now = t0 + Duration::from_secs_f32(t);
        let lw = match *case {
            Case::World(world, sky, tod) => {
                let inp = LwInputs {
                    settings: LwSettings::default(),
                    data: Arc::default(),
                    rev: 1,
                    time: TimeStatus {
                        synced: true,
                        ..Default::default()
                    },
                    control: Some((
                        1,
                        LwControl::Show {
                            scene: "weather".into(),
                            hold_s: 3600,
                            world: Some(world.into()),
                            sky: Some(sky),
                            tod: Some(tod),
                        },
                    )),
                    paused: false,
                    paused_until: None,
                    show_until: Some(t0 + Duration::from_secs(3600)),
                };
                let wall = Wall {
                    utc_s: 1_800_000_000.0 + f64::from(t),
                    local: LocalTime {
                        year: 2026,
                        month: 6,
                        day: 17,
                        weekday: 3,
                        hour: 12,
                        minute: 30,
                        second: (t as u8) % 60,
                    },
                };
                let mode = LwMode::Playlist(LwPlaylist::Auto);
                let o = director.render(now, wall, &inp, &mode, &mut frame);
                assert!(director.status().world.is_some());
                Some(o)
            }
            Case::Gif => {
                gif(t, &mut frame);
                None
            }
        };
        if let Some(r) = raw.as_mut() {
            if n >= WARM_S * 60 {
                r.extend_from_slice(frame.px.as_flattened());
            }
        }
        let c = Instant::now();
        strip_layer(&motion, true, lw.as_ref(), &frame, now, t0, &mut a, &mut fm);
        cost.push(c.elapsed().as_secs_f32() * 1e6);
        strip_layer(&scene, true, lw.as_ref(), &frame, now, t0, &mut b, &mut fs);
        for (sum, p) in poured.iter_mut().zip(fm.motion.pouring()) {
            *sum += f32::from(u8::from(*p > 0.3));
        }
        bars.push((a, b));
        picture.push(mean(&frame.px));
        if first.is_none() && n >= WARM_S * 60 {
            let jump = picture[n as usize] - picture[n as usize - 12];
            if jump > 0.015 {
                first = Some(n as usize - 3 * 60);
            }
        }
        n += 1;
    }
    let first = first.unwrap_or_else(|| panic!("{name}: no flash in {STORM_S} s"));
    let w = STRIP_LEDS as u32 * ZOOM;
    let rows = SECS * 60 / EVERY;
    let mut img = RgbImage::from_pixel(w * 2 + 16, rows * 3, Rgb([60, 0, 60]));
    for row in 0..rows {
        let (a, b) = &bars[first + (row * EVERY) as usize];
        for (x0, bar) in [(0, a), (w + 16, b)] {
            for x in 0..w {
                // The LEDs are linear: show the light they emit.
                let p = bar[(x / ZOOM) as usize]
                    .map(|v| ((f32::from(v) / 255.0).powf(1.0 / 2.2) * 255.0) as u8);
                for dy in 0..3 {
                    img.put_pixel(x0 + x, row * 3 + dy, Rgb(p));
                }
            }
        }
    }
    if let Some(r) = raw {
        std::fs::write(out.join(format!("{name}.raw")), r).unwrap();
    }
    img.save(out.join(format!("{name}.png"))).unwrap();
    save_panel(&frame, &out.join(format!("{name}-panel.png")));
    if storm {
        let pic = rises(picture.iter().copied(), 0.015);
        let bar = rises(bars.iter().map(|(a, _)| mean(a)), 0.08);
        for p in pic.iter().filter(|p| **p >= first).take(4) {
            let near = (p.saturating_sub(12)..(p + 12).min(bars.len())).map(|i| mean(&bars[i].0));
            println!(
                "{name}: picture flash at {:.2} s ({:.2} -> {:.2}), bar {:.2} -> {:.2}",
                *p as f32 / 60.0,
                picture[p.saturating_sub(12)],
                picture[*p],
                mean(&bars[p.saturating_sub(12)].0),
                near.fold(0.0, f32::max),
            );
        }
        let worst = (0..bar.len())
            .map(|i| bar[i..].iter().take_while(|f| **f < bar[i] + 60).count())
            .max()
            .unwrap_or(0);
        println!(
            "{name}: {:.0} s run, {} picture flashes, {} bar flashes, at most {worst} in one second",
            bars.len() as f32 / 60.0,
            pic.len(),
            bar.len(),
        );
        assert!(worst <= 3);
    }
    let map: String = poured
        .iter()
        .map(|p| char::from(b"-123456789#"[(p * 10.0 / n as f32) as usize]))
        .collect();
    println!("{name}: pour {map}");
    cost.sort_by(f32::total_cmp);
    println!(
        "{name}: strip p50 {:.1} us, p99 {:.1} us; director p50/p99 {}/{} us",
        cost[cost.len() / 2],
        cost[cost.len() * 99 / 100],
        director.status().render_us_p50,
        director.status().render_us_p99,
    );
}

#[test]
#[ignore = "writes images; needs STRIP_OUT"]
fn render_strip() {
    let out = std::path::PathBuf::from(std::env::var("STRIP_OUT").expect("STRIP_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    use Case::{Gif, World};
    let cases = [
        ("river", World("bridgeshower", Sky::Cloudy, Tod::Day)),
        ("cascade", World("snowmeltriver", Sky::Clear, Tod::Day)),
        ("gorge", World("waterfallgorge", Sky::Clear, Tod::Day)),
        ("lava", World("lavavalley", Sky::Clear, Tod::Day)),
        ("geyser", World("geyserbasin", Sky::Clear, Tod::Day)),
        ("sea", World("toriishore", Sky::Cloudy, Tod::Day)),
        ("partly", World("coast", Sky::Partly, Tod::Day)),
        ("snow", World("snowvillage", Sky::Snow, Tod::Night)),
        ("rain", World("lakeside", Sky::Rain, Tod::Day)),
        ("storm", World("stormplain", Sky::Storm, Tod::Day)),
        ("lightning", World("stormplain", Sky::Lightning, Tod::Day)),
        ("clear", World("sunflowerfield", Sky::Clear, Tod::Day)),
        ("windy", World("farm", Sky::Windy, Tod::Day)),
        ("fog", World("seaofclouds", Sky::Fog, Tod::Day)),
        ("space", World("cometpass", Sky::Clear, Tod::Night)),
        ("gif", Gif),
    ];
    let only = std::env::var("STRIP_CASE").ok();
    let picked: Vec<_> = cases
        .iter()
        .filter(|(name, _)| {
            only.as_ref()
                .is_none_or(|o| o.split(',').any(|c| c == *name))
        })
        .collect();
    let jobs: usize = std::env::var("STRIP_JOBS").map_or(4, |v| v.parse().unwrap());
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                while let Some((name, case)) = picked.get(next.fetch_add(1, Relaxed)) {
                    render_case(&out, name, case);
                }
            });
        }
    });
}
