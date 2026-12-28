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

#[test]
#[ignore = "writes images; needs STRIP_OUT"]
fn render_strip() {
    let out = std::path::PathBuf::from(std::env::var("STRIP_OUT").expect("STRIP_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    use Case::{Gif, World};
    let cases = [
        ("river", World("bridgeshower", Sky::Cloudy, Tod::Day)),
        ("cascade", World("snowmeltriver", Sky::Clear, Tod::Day)),
        ("sea", World("toriishore", Sky::Cloudy, Tod::Day)),
        ("snow", World("snowvillage", Sky::Snow, Tod::Night)),
        ("rain", World("lakeside", Sky::Rain, Tod::Day)),
        ("storm", World("stormplain", Sky::Storm, Tod::Day)),
        ("clear", World("sunflowerfield", Sky::Clear, Tod::Day)),
        ("windy", World("farm", Sky::Windy, Tod::Day)),
        ("fog", World("seaofclouds", Sky::Fog, Tod::Day)),
        ("space", World("cometpass", Sky::Clear, Tod::Night)),
        ("gif", Gif),
    ];
    let only = std::env::var("STRIP_CASE").ok();
    for (name, case) in cases {
        if only
            .as_ref()
            .is_some_and(|o| !o.split(',').any(|c| c == name))
        {
            continue;
        }
        let ss = |effect| StripSettings {
            on: true,
            effect,
            ..StripSettings::default()
        };
        let (motion, scene) = (ss(StripEffect::Motion), ss(StripEffect::Scene));
        let mut director = Director::new();
        let (mut fm, mut fs) = (StripFx::default(), StripFx::default());
        let (mut a, mut b) = ([[0; 3]; STRIP_LEDS], [[0; 3]; STRIP_LEDS]);
        let mut frame = Frame::blank();
        let t0 = Instant::now();
        let w = STRIP_LEDS as u32 * ZOOM;
        let rows = SECS * 60 / EVERY;
        let mut img = RgbImage::from_pixel(w * 2 + 16, rows * 3, Rgb([60, 0, 60]));
        let mut cost = Vec::new();
        for n in 0..(WARM_S + SECS) * 60 {
            let t = n as f32 / 60.0;
            let now = t0 + Duration::from_secs_f32(t);
            let lw = match case {
                World(world, sky, tod) => {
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
                                hold_s: 600,
                                world: Some(world.into()),
                                sky: Some(sky),
                                tod: Some(tod),
                            },
                        )),
                        paused: false,
                        paused_until: None,
                        show_until: Some(t0 + Duration::from_secs(600)),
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
                Gif => {
                    gif(t, &mut frame);
                    None
                }
            };
            let c = Instant::now();
            strip_layer(&motion, true, lw.as_ref(), &frame, now, t0, &mut a, &mut fm);
            cost.push(c.elapsed().as_secs_f32() * 1e6);
            strip_layer(&scene, true, lw.as_ref(), &frame, now, t0, &mut b, &mut fs);
            if n >= WARM_S * 60 && (n - WARM_S * 60).is_multiple_of(EVERY) {
                let y = (n - WARM_S * 60) / EVERY * 3;
                for (x0, bar) in [(0, &a), (w + 16, &b)] {
                    for x in 0..w {
                        // The LEDs are linear: show the light they emit.
                        let p = bar[(x / ZOOM) as usize]
                            .map(|v| ((f32::from(v) / 255.0).powf(1.0 / 2.2) * 255.0) as u8);
                        for dy in 0..3 {
                            img.put_pixel(x0 + x, y + dy, Rgb(p));
                        }
                    }
                }
            }
        }
        img.save(out.join(format!("{name}.png"))).unwrap();
        save_panel(&frame, &out.join(format!("{name}-panel.png")));
        cost.sort_by(f32::total_cmp);
        println!(
            "{name}: strip p50 {:.1} us, p99 {:.1} us; scene p50/p99 {}/{} us",
            cost[cost.len() / 2],
            cost[cost.len() * 99 / 100],
            director.status().render_us_p50,
            director.status().render_us_p99,
        );
    }
}
