//! Parity of the Rust port against the REF fixtures (`app/lw-ref`, design doc section 12).

use super::gfx::canvas::Canvas;
use super::gfx::color::{to_lab, FloorMemo};
use super::gfx::font::ClockCfg;
use super::rng::{Rand, Seq};
use super::scenes::air::AirView;
use super::scenes::alert::AlertView;
use super::scenes::almanac::AlmanacView;
use super::scenes::banner::BannerView;
use super::scenes::calendar::CalendarView;
use super::scenes::digest::DigestView;
use super::scenes::dryer::DryerView;
use super::scenes::energy::EnergyView;
use super::scenes::gallery::GalleryView;
use super::scenes::night::NightClock;
use super::scenes::nowplaying::NowPlayingView;
use super::scenes::printer::{PrinterState, PrinterView};
use super::scenes::ride::{RideSumView, RideView};
use super::scenes::vacuum::{VacActivity, VacState, VacuumView};
use super::scenes::washer::WasherView;
use super::scenes::weather::{Overlay, WeatherCtx};
use super::scenes::{make, render_frame, FrameCtx, SceneInput};
use super::world::{make_world, Tod, WorldIn, Wx, CLASSIC_IDS};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

/// Scenarios not covered yet. Remove entries as scenes arrive: A removes dryer, calendar, air;
/// All scenes covered.
const SKIP_SCENES: &[&str] = &[];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lw-ref")
}

fn tod(s: &str) -> Tod {
    match s {
        "day" => Tod::Day,
        "dusk" => Tod::Dusk,
        "night" => Tod::Night,
        _ => panic!("tod {s}"),
    }
}

fn wx(s: &str) -> Wx {
    match s {
        "clear" => Wx::Clear,
        "cloudy" => Wx::Cloudy,
        "rain" => Wx::Rain,
        "snow" => Wx::Snow,
        "storm" => Wx::Storm,
        _ => panic!("wx {s}"),
    }
}

/// World id of a scenario; `None` for scenes without one.
fn world_of(sc: &Value) -> Option<&'static str> {
    let id = sc["world"].as_str()?;
    CLASSIC_IDS.iter().copied().find(|w| *w == id)
}

/// Scenarios of stub worlds are skipped until the world is ported.
fn skipped(sc: &Value) -> bool {
    let id = sc["scene"].as_str().unwrap();
    SKIP_SCENES.contains(&id) || world_of(sc).is_some_and(|w| !make_world(w).unwrap().ported())
}

/// REF scenario state -> world inputs and controls.
fn world_ctx(sc: &Value) -> WeatherCtx {
    let st = &sc["state"];
    let world = world_of(sc).unwrap();
    let force = st["forceEvent"].as_str().map(|f| {
        make_world(world)
            .unwrap()
            .events()
            .iter()
            .find(|d| d.id == f)
            .unwrap_or_else(|| panic!("event {f}"))
            .id
    });
    WeatherCtx {
        world_id: world,
        world: WorldIn {
            tod: st["tod"].as_str().map(tod),
            wx: st["wx"].as_str().map(wx),
            wind: st["wind"].as_f64(),
            haze: st["haze"].as_f64(),
            lights: st["lights"].as_bool(),
            future: st["future"].as_str().map(wx),
            future_wind: st["futureWind"].as_f64(),
            ..WorldIn::default()
        },
        night_playlist: st["nightPlaylist"].as_bool().unwrap_or(false),
        paused: st["pauseEvents"].as_bool().unwrap_or(false),
        force,
        ..WeatherCtx::default()
    }
}

/// The REF album before treatment, treated by the Rust port.
fn np_art() -> super::image::Indexed {
    let src = image::open(root().join("fixtures/np-src.png"))
        .unwrap()
        .to_rgb8();
    super::image::treat_art_src(src.as_raw())
}

/// The treatment is exact: pixels and swatches equal REF `genAlbum` output.
#[test]
fn np_treatment_matches_ref_exactly() {
    let fx = root().join("fixtures");
    let a = np_art();
    let want = image::open(fx.join("np-art.png")).unwrap().to_rgb8();
    let got: Vec<u8> = a.px.iter().flat_map(|&i| a.pal[i as usize]).collect();
    let bad = got
        .chunks(3)
        .zip(want.as_raw().chunks(3))
        .filter(|(g, w)| g != w)
        .count();
    assert_eq!(bad, 0, "treated pixels differ");
    let sw: Value = serde_json::from_slice(&std::fs::read(fx.join("np-sw.json")).unwrap()).unwrap();
    let rgb = |v: &Value| -> [u8; 3] {
        let v = v.as_array().unwrap();
        [0, 1, 2].map(|i| v[i].as_u64().unwrap() as u8)
    };
    assert_eq!(a.sw.bright, rgb(&sw["bright"]));
    assert_eq!(a.sw.sat, rgb(&sw["sat"]));
    assert_eq!(a.sw.dark, rgb(&sw["dark"]));
    let pal: Vec<[u8; 3]> = sw["pal"].as_array().unwrap().iter().map(rgb).collect();
    assert_eq!(a.pal[..16], pal[..]);
}

/// The REF photo `idx` before the dark lift (stored as u16 x4), lifted as REF `photoData` does.
fn gal_photo(idx: usize) -> Vec<f32> {
    use std::io::Read;
    let gz = std::fs::read(root().join(format!("fixtures/gal-src-{idx}.u16.gz"))).unwrap();
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&gz[..])
        .read_to_end(&mut raw)
        .unwrap();
    let mut f: Vec<f32> = raw
        .chunks(2)
        .map(|b| f32::from(u16::from_le_bytes([b[0], b[1]])) / 4.0)
        .collect();
    super::image::lift_dark(&mut f);
    f
}

fn gal_opts(adaptive: bool) -> crate::models::LwGallery {
    crate::models::LwGallery {
        palette: if adaptive {
            crate::models::LwPalette::Adaptive
        } else {
            crate::models::LwPalette::Fixed
        },
        dither: crate::models::LwDither::Bayer,
        ..Default::default()
    }
}

/// The gallery treatment is exact: pixels and the adaptive palette equal REF `quantPhoto` and `kmeansPal`.
#[test]
fn gal_treatment_matches_ref_exactly() {
    let fx = root().join("fixtures");
    for idx in 0..3 {
        let f = gal_photo(idx);
        for (k, ad) in [('f', false), ('a', true)] {
            let q = super::image::quant_gallery(&f, gal_opts(ad));
            let want = image::open(fx.join(format!("gal-q-{idx}{k}.png")))
                .unwrap()
                .to_rgb8();
            let got: Vec<u8> = q.px.iter().flat_map(|&i| q.pal[i as usize]).collect();
            assert_eq!(got.len(), want.as_raw().len());
            let bad = got
                .chunks(3)
                .zip(want.as_raw().chunks(3))
                .filter(|(g, w)| g != w)
                .count();
            assert_eq!(bad, 0, "gal {idx}{k}: treated pixels differ");
            if ad {
                let pal: Value = serde_json::from_slice(
                    &std::fs::read(fx.join(format!("gal-pal-{idx}a.json"))).unwrap(),
                )
                .unwrap();
                let pal: Vec<[u8; 3]> = pal
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| [0, 1, 2].map(|i| c[i].as_u64().unwrap() as u8))
                    .collect();
                assert_eq!(q.pal, pal, "gal {idx}: adaptive palette");
            }
        }
    }
}

struct Out {
    fb: Vec<u8>,
    strip: Vec<[u8; 3]>,
    ev: u64,
    amb: u64,
}

fn render(sc: &Value) -> Out {
    let id = sc["scene"].as_str().unwrap();
    let t = sc["t"].as_f64().unwrap();
    let n = sc["warmup"].as_u64().unwrap();
    let st = &sc["state"];
    let input = match id {
        _ if id.starts_with("world:") => SceneInput::Weather(world_ctx(sc)),
        "fonts" => SceneInput::None,
        "night" => SceneInput::Night(NightClock::reference(t)),
        "weather" => SceneInput::Weather(WeatherCtx {
            world: WorldIn {
                tod: st["tod"].as_str().map(tod),
                wx: st["wx"].as_str().map(wx),
                ..WorldIn::default()
            },
            ..world_ctx(sc)
        }),
        "washer" => SceneInput::Washer(WasherView::from_ref(
            st["program"].as_str().unwrap(),
            st["elapsed"].as_f64().unwrap(),
            st["known"].as_bool().unwrap(),
            st["done"].as_bool().unwrap(),
            t - n as f64 * 0.05,
        )),
        "almanac" => SceneInput::Almanac(AlmanacView {
            tod: tod(st["tod"].as_str().unwrap()),
            ..AlmanacView::reference()
        }),
        "dryer" => SceneInput::Dryer(DryerView::from_ref(st["view"].as_str())),
        "calendar" => {
            SceneInput::Calendar(CalendarView::from_ref(st["min"].as_i64().unwrap() as i32))
        }
        "air" => SceneInput::Air(AirView::from_ref(
            st["indoor"].as_f64().unwrap_or(48.0),
            st["outdoor"].as_f64().unwrap_or(6.0),
            st["fan"].as_u64().unwrap_or(3) as u8,
            st["preset"].as_str().unwrap_or("Manual"),
            st["filter"].as_f64().unwrap_or(23.0),
        )),
        "energy" => SceneInput::Energy(EnergyView::from_ref(
            st["mode"].as_str().unwrap_or("normal"),
        )),
        "gallery" => SceneInput::Gallery(GalleryView {
            img: Arc::new(super::image::quant_gallery(
                &gal_photo(st["photo"].as_u64().unwrap() as usize),
                gal_opts(st["palette"].as_str() == Some("adaptive")),
            )),
            photo: false,
            mo: Default::default(),
        }),
        "nowplaying" => SceneInput::NowPlaying(NowPlayingView::from_ref(Some(Arc::new(np_art())))),
        "printer" => SceneInput::Printer(PrinterView::from_state(st).unwrap()),
        "vacuum" => SceneInput::Vacuum(VacuumView::from_state(st).unwrap()),
        "ride" => SceneInput::Ride(RideView::from_state(st).unwrap()),
        "ridesum" => SceneInput::RideSummary(RideSumView::from_state(st)),
        // REF sentinel cycles 18 s: banner 0-6, alert 6-12 (kind n % 3), digest 12-18.
        "sentinel" => match sentinel_part(t) {
            "banner" => SceneInput::Banner(BannerView::from_ref()),
            "alert" => SceneInput::Alert(AlertView::from_ref((t / 18.0) as usize)),
            _ => SceneInput::Digest(DigestView::from_ref()),
        },
        _ => panic!("scene {id}"),
    };
    let mut scene = make(
        if id.starts_with("world:") {
            "world"
        } else if id == "sentinel" {
            sentinel_part(t)
        } else {
            id
        },
        input,
    )
    .unwrap();
    let mut ev = Seq::new(sc["seeds"]["ev"].as_u64().unwrap() as u32);
    let mut amb = Seq::new(sc["seeds"]["amb"].as_u64().unwrap() as u32);
    let synced = st["synced"].as_bool().unwrap_or(true);
    let mut cv = Canvas::new();
    let mut memo = FloorMemo::new();
    let mut strip = Vec::new();
    for i in 0..=n {
        // Frame i of n warm-up frames at t-(n-i)*0.05, then the captured frame at t (i == n).
        let ft = if i == n { t } else { t - (n - i) as f64 * 0.05 };
        let mut c = FrameCtx {
            t: ft,
            dt: 0.05,
            synced,
            ev: &mut ev,
            amb: &mut amb,
        };
        strip = render_frame(scene.as_mut(), &mut cv, &mut c, 0.22, 1.0, 0.0, &mut memo);
    }
    Out {
        fb: cv.fb,
        strip,
        ev: ev.draws(),
        amb: amb.draws(),
    }
}

/// Registry id of the REF sentinel phase at `t`.
fn sentinel_part(t: f64) -> &'static str {
    match t % 18.0 {
        ph if ph < 6.0 => "banner",
        ph if ph < 12.0 => "alert",
        _ => "digest",
    }
}

fn de(a: &[u8], b: &[u8]) -> f64 {
    let (la, lb) = (to_lab([a[0], a[1], a[2]]), to_lab([b[0], b[1], b[2]]));
    ((la[0] - lb[0]).powi(2) + (la[1] - lb[1]).powi(2) + (la[2] - lb[2]).powi(2)).sqrt()
}

#[test]
fn parity_with_ref() {
    let dir = root();
    let sc: Value =
        serde_json::from_slice(&std::fs::read(dir.join("scenarios.json")).unwrap()).unwrap();
    let mut fails = Vec::new();
    let mut ran = 0;
    for s in sc["scenarios"].as_array().unwrap() {
        let name = s["id"].as_str().unwrap();
        if skipped(s) {
            continue;
        }
        ran += 1;
        let out = render(s);
        let fx = image::open(dir.join("fixtures").join(format!("{name}.png")))
            .unwrap()
            .to_rgb8();
        let want = fx.as_raw();
        assert_eq!(want.len(), out.fb.len());
        let world = !s["world"].is_null();
        let (mut sum, mut over_exact, mut over_05, mut max) = (0.0, 0, 0, 0.0f64);
        for (a, b) in out.fb.chunks(3).zip(want.chunks(3)) {
            let d = if a == b { 0.0 } else { de(a, b) };
            sum += d;
            max = max.max(d);
            if d > 0.01 {
                over_exact += 1;
            }
            if d > 0.05 {
                over_05 += 1;
            }
        }
        let n = (out.fb.len() / 3) as f64;
        let ok = if world {
            sum / n <= 0.02 && (n - over_05 as f64) / n >= 0.97
        } else {
            over_exact as f64 / n <= 0.005
        };
        eprintln!(
            "{name}: maxdE={max:.4} mean={:.5} >0.01={:.3}% >0.05={:.3}%",
            sum / n,
            over_exact as f64 * 100.0 / n,
            over_05 as f64 * 100.0 / n
        );
        if !ok {
            fails.push(format!("{name}: pixels"));
        }
        let js: Value = serde_json::from_slice(
            &std::fs::read(dir.join("fixtures").join(format!("{name}.strip.json"))).unwrap(),
        )
        .unwrap();
        if js["draws"]["ev"].as_u64() != Some(out.ev)
            || js["draws"]["amb"].as_u64() != Some(out.amb)
        {
            fails.push(format!(
                "{name}: draws rust ev={} amb={} ref {}",
                out.ev, out.amb, js["draws"]
            ));
        }
        let want_strip: Vec<[u8; 3]> = js["strip"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                let c = c.as_array().unwrap();
                [0, 1, 2].map(|i| c[i].as_u64().unwrap() as u8)
            })
            .collect();
        if want_strip != out.strip {
            let bad = want_strip
                .iter()
                .zip(&out.strip)
                .filter(|(a, b)| a != b)
                .count();
            // Strip cells derive from pixels; allow the same tolerance class (per-cell dE <= 0.05 for worlds).
            let tol = if world { 0.05 } else { 0.01 };
            let worst = want_strip
                .iter()
                .zip(&out.strip)
                .map(|(a, b)| de(a, b))
                .fold(0.0, f64::max);
            if worst > tol {
                fails.push(format!(
                    "{name}: strip {bad} cells differ, worst dE {worst:.4}"
                ));
            }
        }
    }
    assert!(ran > 0);
    assert!(fails.is_empty(), "parity failures:\n{}", fails.join("\n"));
}

/// Nothing may cross the panel seam (x 63..65) for any scene, representative state and time.
/// The `fonts` specimen sheet is excluded: it is a dev page that deliberately spans the seam.
#[test]
fn seam_guard() {
    use super::gfx::font::{seamlog_start, seamlog_take};
    type Mk = Box<dyn Fn(f64) -> SceneInput>;
    let mut cases: Vec<(&str, Mk)> = vec![(
        "night",
        Box::new(|t| SceneInput::Night(NightClock::reference(t))),
    )];
    for td in [Tod::Day, Tod::Dusk, Tod::Night] {
        for w in [Wx::Clear, Wx::Cloudy, Wx::Rain, Wx::Snow, Wx::Storm] {
            cases.push((
                "weather",
                Box::new(move |_| {
                    SceneInput::Weather(WeatherCtx {
                        world: WorldIn {
                            tod: Some(td),
                            wx: Some(w),
                            ..WorldIn::default()
                        },
                        clock: ClockCfg::default(),
                        ov: None,
                        ..WeatherCtx::default()
                    })
                }),
            ));
        }
    }
    for td in [Tod::Day, Tod::Dusk, Tod::Night] {
        cases.push((
            "almanac",
            Box::new(move |_| {
                SceneInput::Almanac(AlmanacView {
                    tod: td,
                    ..AlmanacView::reference()
                })
            }),
        ));
    }
    // Real almanac data: long day delta, 10 hour day, polar placeholders.
    for (rise, set, len, delta, pct) in [
        (-1, -1, 0, -12, 100),
        (6 * 60 + 5, 21 * 60 + 58, 953, -11, 100),
    ] {
        cases.push((
            "almanac",
            Box::new(move |_| {
                SceneInput::Almanac(AlmanacView {
                    rise,
                    set,
                    len,
                    len_delta: delta,
                    illum_pct: pct,
                    ..AlmanacView::reference()
                })
            }),
        ));
    }
    // Real overlays: 3-digit temperatures, wide captions, unknown temperature, 24h clock with seconds.
    let ovs = [
        (Some(-100), Some((-105, -110)), "RAIN 11PM", true),
        (Some(110), Some((115, 100)), "STORM NOW", false),
        (Some(-9), Some((-100, -101)), "CLOUDY", true),
        (None, None, "CLEAR", false),
    ];
    for (temp, hi_lo, cap, future) in ovs {
        for (h12, seconds, lead0) in [(true, false, false), (false, true, true)] {
            cases.push((
                "weather",
                Box::new(move |_| {
                    SceneInput::Weather(WeatherCtx {
                        world: WorldIn {
                            tod: Some(Tod::Day),
                            wx: Some(Wx::Rain),
                            ..WorldIn::default()
                        },
                        clock: ClockCfg {
                            h12,
                            seconds,
                            lead0,
                            ..ClockCfg::default()
                        },
                        ov: Some(Overlay {
                            hh: 23,
                            mm: 59,
                            ss: 58,
                            frac: f64::INFINITY,
                            temp,
                            temp_c: temp.map(f64::from),
                            hi_lo,
                            caption: cap.to_string(),
                            future,
                        }),
                        ..WeatherCtx::default()
                    })
                }),
            ));
        }
    }
    // Every world under the overlay with 3-digit temperatures.
    for world_id in CLASSIC_IDS {
        for td in [Tod::Day, Tod::Dusk, Tod::Night] {
            cases.push((
                "weather",
                Box::new(move |_| {
                    SceneInput::Weather(WeatherCtx {
                        world_id,
                        world: WorldIn {
                            tod: Some(td),
                            wx: Some(Wx::Rain),
                            ..WorldIn::default()
                        },
                        clock: ClockCfg::default(),
                        ov: Some(Overlay {
                            hh: 12,
                            mm: 30,
                            ss: 0,
                            frac: f64::INFINITY,
                            temp: Some(-101),
                            temp_c: Some(-101.0),
                            hi_lo: Some((-100, -110)),
                            caption: "RAIN 11PM".to_string(),
                            future: true,
                        }),
                        ..WeatherCtx::default()
                    })
                }),
            ));
        }
    }
    for (prog, el, known, done) in [
        ("autosoak30", 20.0, true, false),
        ("autosoak30", 20.0, false, false),
        ("autosoak30", 70.0, true, true),
        ("cottonsMed", 25.0, true, false),
        ("autosoak30", 0.0, true, false),
    ] {
        cases.push((
            "washer",
            Box::new(move |_| SceneInput::Washer(WasherView::from_ref(prog, el, known, done, 0.0))),
        ));
    }
    // M4 scenes. Worst-case labels (64-character titles, 3-digit PM2.5, 600-minute elapsed).
    for v in [None, Some("single"), Some("split")] {
        cases.push((
            "dryer",
            Box::new(move |_| SceneInput::Dryer(DryerView::from_ref(v))),
        ));
    }
    // Dryer: 600 min elapsed, 1 min typical, long washer program name, unknown washer finish.
    for (view, el0, typ, known) in [
        (Some("single"), 600.0, 1.0, true),
        (Some("split"), 600.0, 1.0, false),
        (None, 0.0, 600.0, true),
        (Some("single"), 0.0, 600.0, true),
    ] {
        cases.push((
            "dryer",
            Box::new(move |_| {
                let mut v = DryerView::from_ref(view);
                v.el0_min = el0;
                v.typical_min = typ;
                if let Some(w) = v.washer.as_mut() {
                    w.name = "W".repeat(64);
                    w.known = known;
                    w.rem = 999.0;
                }
                SceneInput::Dryer(v)
            }),
        ));
    }
    for (mins, all_day) in [(600, false), (1440, false), (0, true), (15, false)] {
        cases.push((
            "calendar",
            Box::new(move |_| {
                let mut v = CalendarView::from_ref(mins);
                v.title = "T".repeat(64);
                v.title2 = "u".repeat(64);
                v.all_day = all_day;
                if all_day {
                    v.tail = "ALL DAY".into();
                }
                SceneInput::Calendar(v)
            }),
        ));
    }
    for (i, o, f, pre) in [
        (999.0, 999.0, 3, "W".repeat(64)),
        (100.0, 0.0, 2, String::new()),
    ] {
        cases.push((
            "air",
            Box::new(move |_| SceneInput::Air(AirView::from_ref(i, o, f, &pre, 0.0))),
        ));
    }
    for mins in [42, 12, 0] {
        cases.push((
            "calendar",
            Box::new(move |_| SceneInput::Calendar(CalendarView::from_ref(mins))),
        ));
    }
    for (i, o, f) in [(48.0, 6.0, 3), (7.0, 50.0, 1), (150.0, 120.0, 2)] {
        cases.push((
            "air",
            Box::new(move |_| SceneInput::Air(AirView::from_ref(i, o, f, "Manual", 23.0))),
        ));
    }
    for mode in ["normal", "peak", "outage"] {
        cases.push((
            "energy",
            Box::new(move |_| SceneInput::Energy(EnergyView::from_ref(mode))),
        ));
    }
    cases.push((
        "banner",
        Box::new(|_| SceneInput::Banner(BannerView::from_ref())),
    ));
    for n in 0..3 {
        cases.push((
            "alert",
            Box::new(move |_| SceneInput::Alert(AlertView::from_ref(n))),
        ));
    }
    cases.push((
        "digest",
        Box::new(|_| SceneInput::Digest(DigestView::from_ref())),
    ));
    // Worst-case labels: 5-character circuits with big watts, 64-character titles, many digits.
    {
        use super::scenes::banner::BannerKind;
        use super::scenes::digest::{DigestCard, DigestIcon};
        use super::scenes::energy::{EnergyCircuit, EnergyUps};
        let long = "W".repeat(64);
        let long2 = long.clone();
        cases.push((
            "energy",
            Box::new(move |_| {
                let mut v = EnergyView::from_ref("normal");
                v.circuits = [(1, 12345.0), (5, 7.0), (5, 3210.0), (2, 1.0), (5, 99999.0)]
                    .iter()
                    .enumerate()
                    .map(|(ci, &(n, w)): (usize, &(usize, f64))| EnergyCircuit {
                        labels: vec!["WWWWW"[..n].to_string(), "W".into()],
                        w,
                        ci,
                    })
                    .collect();
                v.total_w = 99999.0;
                v.ups = (0..5)
                    .map(|_| EnergyUps {
                        name: "WWWWW".into(),
                        load_pct: Some(100.0),
                        charge: Some(0.5),
                        on_battery: true,
                        demo_drain: false,
                    })
                    .collect();
                v.outage = true;
                v.outage_line = long2.clone();
                SceneInput::Energy(v)
            }),
        ));
        for kind in [
            BannerKind::Garage,
            BannerKind::Window,
            BannerKind::Event,
            BannerKind::Laundry,
        ] {
            let l = long.clone();
            cases.push((
                "banner",
                Box::new(move |_| {
                    let mut v = BannerView::from_ref();
                    v.kind = kind;
                    v.label = l.clone();
                    v.detail = l.clone();
                    SceneInput::Banner(v)
                }),
            ));
        }
        let l = long.clone();
        cases.push((
            "alert",
            Box::new(move |_| {
                let mut v = AlertView::from_ref(0);
                v.line_a = l.clone();
                v.line_b = l.clone();
                v.since_s = 1e9;
                SceneInput::Alert(v)
            }),
        ));
        for n in 1..=3 {
            for garage in [true, false] {
                let l = long.clone();
                cases.push((
                    "digest",
                    Box::new(move |_| {
                        let cards = (0..n)
                            .map(|i| DigestCard {
                                icon: if garage && i == 0 {
                                    DigestIcon::Garage
                                } else {
                                    DigestIcon::Window
                                },
                                a: l.clone(),
                                b: l.clone(),
                            })
                            .collect();
                        SceneInput::Digest(DigestView { cards, t0: 0.0 })
                    }),
                ));
            }
        }
    }
    // Now playing: 64-character, short and empty labels, with and without art.
    for (title, artist, album, art) in [
        ("W".repeat(64), "W".repeat(64), "W".repeat(64), true),
        ("W".repeat(64), "W".repeat(64), "W".repeat(64), false),
        ("Hi".into(), "A".into(), "B".into(), true),
        (String::new(), String::new(), String::new(), false),
    ] {
        cases.push((
            "nowplaying",
            Box::new(move |_| {
                let mut v = NowPlayingView::from_ref(art.then(|| Arc::new(np_art())));
                (v.title, v.artist, v.album) = (title.clone(), artist.clone(), album.clone());
                SceneInput::NowPlaying(v)
            }),
        ));
    }
    // Gallery: both palettes, both dithers, empty-ish and busy photos; the scene draws no text.
    for (ad, fs) in [(false, false), (true, false), (false, true), (true, true)] {
        cases.push((
            "gallery",
            Box::new(move |_| {
                let mut o = gal_opts(ad);
                if fs {
                    o.dither = crate::models::LwDither::Fs;
                }
                SceneInput::Gallery(GalleryView {
                    img: Arc::new(super::image::quant_gallery(&gal_photo(1), o)),
                    photo: false,
                    mo: Default::default(),
                })
            }),
        ));
    }
    // Printer and vacuum: every state, worst-case numbers and 64-character free text.
    for state in [
        PrinterState::Prepare,
        PrinterState::Printing,
        PrinterState::Paused,
        PrinterState::Finish,
        PrinterState::Failed,
    ] {
        for (big, f) in [(false, false), (true, false), (true, true)] {
            cases.push((
                "printer",
                Box::new(move |_| {
                    let mut v = PrinterView::demo();
                    v.state = state;
                    v.fahrenheit = f;
                    if big {
                        v.progress = 100.0;
                        v.eta_s = Some(1e9);
                        v.layer = Some(99999.0);
                        v.layers = Some(99999.0);
                        v.nozzle_c = Some(999.0);
                        v.bed_c = Some(-50.0);
                        v.stage = "W".repeat(64);
                        v.error = "W".repeat(64);
                    }
                    SceneInput::Printer(v)
                }),
            ));
        }
    }
    for state in [
        VacState::Cleaning,
        VacState::Returning,
        VacState::Docked,
        VacState::Idle,
        VacState::Paused,
        VacState::Error,
    ] {
        for (big, act) in [
            (false, None),
            (true, Some(VacActivity::Emptying)),
            (true, Some(VacActivity::WashingMop)),
            (true, Some(VacActivity::Charging)),
        ] {
            cases.push((
                "vacuum",
                Box::new(move |_| {
                    let mut v = VacuumView::demo();
                    v.state = state;
                    v.activity = act;
                    if big {
                        v.battery_pct = Some(100.0);
                        v.area_m2 = Some(999.0);
                        v.clean_min = Some(5999.0);
                        v.progress_pct = None;
                        v.room = "W".repeat(64);
                        v.error = "W".repeat(64);
                    }
                    SceneInput::Vacuum(v)
                }),
            ));
        }
    }
    // Ride and summary: worst-case numbers in both unit systems, and all dashes.
    for imperial in [false, true] {
        cases.push((
            "ride",
            Box::new(move |_| {
                let mut v = RideView::demo(0.0);
                v.watts = Some(3000.0);
                v.cadence_rpm = Some(250.0);
                v.speed_kph = Some(400.0);
                v.elapsed_s = Some(1e9);
                v.imperial = imperial;
                SceneInput::Ride(v)
            }),
        ));
        cases.push((
            "ride",
            Box::new(move |_| SceneInput::Ride(RideView::empty(1000, imperial))),
        ));
        cases.push((
            "ridesum",
            Box::new(move |_| {
                let mut v = RideSumView::demo();
                v.elapsed_s = Some(1e9);
                v.distance_km = Some(9999.0);
                v.kcal = Some(99999.0);
                v.avg_w = Some(3000.0);
                v.max_w = Some(3000.0);
                v.est_ftp_w = Some(3000);
                v.imperial = imperial;
                SceneInput::RideSummary(v)
            }),
        ));
    }
    for (id, mk) in &cases {
        for t in [0.0, 2.5, 7.0] {
            let mut sc = make(id, mk(t)).unwrap();
            let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
            let (mut cv, mut memo) = (Canvas::new(), FloorMemo::new());
            seamlog_start();
            let n = ((t / 0.05) as usize).min(60);
            for i in 0..=n {
                let mut c = FrameCtx {
                    t: t - (n - i) as f64 * 0.05,
                    dt: 0.05,
                    synced: true,
                    ev: &mut ev,
                    amb: &mut amb,
                };
                render_frame(sc.as_mut(), &mut cv, &mut c, 0.22, 1.0, 0.0, &mut memo);
            }
            let log = seamlog_take();
            assert!(log.is_empty(), "{id} t={t}: {log:?}");
        }
    }
}
