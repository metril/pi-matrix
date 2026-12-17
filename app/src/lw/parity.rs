//! Parity of the Rust port against the REF fixtures (`app/lw-ref`, design doc section 12).

use super::gfx::canvas::Canvas;
use super::gfx::color::{to_lab, FloorMemo};
use super::gfx::font::ClockCfg;
use super::rng::{Rand, Seq};
use super::scenes::night::NightClock;
use super::scenes::weather::WeatherCtx;
use super::scenes::{make, render_frame, FrameCtx, SceneInput};
use super::world::{Tod, WorldIn, Wx};
use serde_json::Value;
use std::path::PathBuf;

/// Scenarios not covered yet (washer lands with its own task). Remove entries as scenes arrive.
const SKIP_SCENES: &[&str] = &["washer"];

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
        "fonts" => SceneInput::None,
        "night" => SceneInput::Night(NightClock::reference(t)),
        "weather" => SceneInput::Weather(WeatherCtx {
            world: WorldIn {
                tod: st["tod"].as_str().map(tod),
                wx: st["wx"].as_str().map(wx),
                ..WorldIn::default()
            },
            clock: ClockCfg::default(),
        }),
        _ => panic!("scene {id}"),
    };
    let mut scene = make(id, input).unwrap();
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
        strip = render_frame(scene.as_mut(), &mut cv, &mut c, 0.22, &mut memo);
    }
    Out {
        fb: cv.fb,
        strip,
        ev: ev.draws(),
        amb: amb.draws(),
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
        let (name, id) = (s["id"].as_str().unwrap(), s["scene"].as_str().unwrap());
        if SKIP_SCENES.contains(&id) {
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
