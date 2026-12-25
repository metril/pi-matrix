//! Living Window simulator: `lw-sim render ...`, `lw-sim thumbs` and `lw-sim sheet [--diff] --out sheet.png`.

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame};
use pi_matrix::lw::sim_look::{
    input_from_state, led_look, parse_sky, raw_look, registry_id, sheet, still_from_start, Run,
};
use std::path::PathBuf;

const USAGE: &str = "usage:\n  lw-sim render --scene <id> [--world skyline] [--state s.json] [--t 5] [--zoom 8] [--sky S] [--look raw|led] [--gif --frames N] [--seed N] [--floor L --boost B --spread S] [--tone-f F --gamma G] --out x.png\n  lw-sim thumbs [--out assets/thumbs]\n  lw-sim sheet [--diff] [--zoom 3] --out sheet.png\n  lw-sim bench [--scene <label>] [--frames 3000]\n  lw-sim bench --world <id|all> [--tod day|dusk|night] [--wx clear|cloudy|rain|snow|storm] [--sky clear|partly|windy|cloudy|fog|rain|downpour|hail|sleet|snow|lightning|storm] [--future] [--frames 3000]";

struct Args(Vec<String>);

impl Args {
    fn val(&self, k: &str) -> Option<&str> {
        self.0
            .iter()
            .position(|a| a == k)
            .and_then(|i| self.0.get(i + 1))
            .map(String::as_str)
    }
    fn flag(&self, k: &str) -> bool {
        self.0.iter().any(|a| a == k)
    }
    fn num<T: std::str::FromStr>(&self, k: &str, d: T) -> Result<T, String> {
        self.val(k)
            .map_or(Ok(d), |s| s.parse().map_err(|_| format!("bad {k}")))
    }
}

fn run() -> Result<(), String> {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().ok_or(USAGE)?;
    let a = Args(it.collect());
    if cmd == "bench" {
        let frames: usize = a.num("--frames", 3000)?;
        println!("{:<22} {:>9} {:>9}", "scene", "p50 us", "p99 us");
        if let Some(w) = a.val("--world") {
            let ids: Vec<&str> = if w == "all" {
                pi_matrix::lw::world::WORLD_IDS.to_vec()
            } else {
                vec![w]
            };
            let (tod, wx) = (
                a.val("--tod").unwrap_or("day"),
                a.val("--wx").unwrap_or("clear"),
            );
            let fut = if a.flag("--future") {
                format!(
                    r#","future":"{}""#,
                    if wx == "rain" { "clear" } else { "rain" }
                )
            } else {
                String::new()
            };
            let sky = a.val("--sky").map(parse_sky).transpose()?;
            let (tag, sky) = sky.map_or_else(Default::default, |k| {
                (
                    format!("-{}", k.name()),
                    format!(r#","sky":"{}""#, k.name()),
                )
            });
            for id in ids {
                let label = format!(
                    "{id}:{tod}-{wx}{tag}{}",
                    if fut.is_empty() { "" } else { "+fut" }
                );
                let state = format!(r#"{{"world":"{id}","tod":"{tod}","wx":"{wx}"{sky}{fut}}}"#);
                match pi_matrix::lw::sim_look::bench_world(id, &state, frames) {
                    Ok((p50, p99)) => println!("{label:<22} {p50:>9} {p99:>9}"),
                    Err(e) => println!("{label:<22} skipped: {e}"),
                }
            }
            return Ok(());
        }
        for (label, scene, state) in pi_matrix::lw::sim_look::BENCH {
            if a.val("--scene").is_some_and(|s| s != *label) {
                continue;
            }
            match pi_matrix::lw::sim_look::bench(scene, state, frames) {
                Ok((p50, p99)) => println!("{label:<22} {p50:>9} {p99:>9}"),
                Err(e) => println!("{label:<22} skipped: {e}"),
            }
        }
        return Ok(());
    }
    if cmd == "thumbs" {
        let dir = a.val("--out").map_or_else(
            || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/thumbs"),
            PathBuf::from,
        );
        return pi_matrix::lw::sim_look::write_thumbs(&dir);
    }
    let out = PathBuf::from(a.val("--out").ok_or("--out required")?);
    match cmd.as_str() {
        "sheet" => {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lw-ref");
            let (img, maxes) = sheet(&dir, a.flag("--diff"), a.num("--zoom", 3)?)?;
            for (id, m) in maxes {
                println!("{id}: max dE {m:.4}");
            }
            img.save(&out).map_err(|e| e.to_string())
        }
        "render" => {
            let scene = a.val("--scene").ok_or("--scene required")?;
            let t: f64 = a.num("--t", 5.0)?;
            let zoom: usize = a.num("--zoom", 8)?;
            let led = a.val("--look").unwrap_or("led") == "led";
            let mut st = match a.val("--state") {
                Some(p) => serde_json::from_slice(&std::fs::read(p).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?,
                None => serde_json::json!({}),
            };
            if let (Some(w), Some(o)) = (a.val("--world"), st.as_object_mut()) {
                if !pi_matrix::lw::world::WORLD_IDS.contains(&w) {
                    return Err(format!("unknown world {w}"));
                }
                o.entry("world").or_insert(w.into());
            }
            if let (Some(k), Some(o)) = (a.val("--sky"), st.as_object_mut()) {
                o.insert("sky".into(), parse_sky(k)?.name().into());
            }
            let seed: u32 = a.num("--seed", 1)?;
            let mut run = if let Some(card) = scene.strip_prefix("card:") {
                use pi_matrix::lw::{scenes::night::NightClock, testcards};
                let sc = testcards::make(card, Default::default(), NightClock::reference(t))
                    .ok_or("unknown card")?;
                Run::from_scene(sc, true, (seed, seed.wrapping_add(4000)))
            } else {
                Run::new(
                    registry_id(scene, t),
                    input_from_state(scene, &st, t)?,
                    st["synced"].as_bool().unwrap_or(true),
                    (seed, seed.wrapping_add(4000)),
                )?
            };
            run.floor = (
                a.num("--floor", run.floor.0)?,
                a.num("--boost", run.floor.1)?,
                a.num("--spread", run.floor.2)?,
            );
            run.tone = pi_matrix::lw::gfx::color::PhotoTone {
                f: a.num("--tone-f", run.tone.f)?,
                gamma: a.num("--gamma", run.tone.gamma)?,
                sat: a.num("--sat", run.tone.sat)?,
                faith: (st["style"].as_str() == Some("faithful")).then(|| {
                    let d = pi_matrix::models::LwGallery::default();
                    pi_matrix::lw::gfx::color::Faith {
                        map: serde_json::from_value(st["tone_map"].clone()).unwrap_or(d.tone_map),
                        black_l: d.display_black_l,
                        reflect: d.reflectance,
                        peak: d.peak,
                        amb: a.num("--amb", 0.0).unwrap_or(0.0),
                    }
                }),
            };
            let look = |fb: &[u8], b: f64| {
                if led {
                    led_look(fb, b, zoom)
                } else {
                    raw_look(fb, b, zoom)
                }
            };
            if a.flag("--gif") {
                let n: usize = a.num("--frames", 40)?;
                let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
                let mut enc = GifEncoder::new(f);
                enc.set_repeat(Repeat::Infinite)
                    .map_err(|e| e.to_string())?;
                let _ = still_from_start(&mut run, t);
                for i in 1..=n {
                    let fb = run.step(t + i as f64 * 0.05).to_vec();
                    let img = image::DynamicImage::ImageRgb8(look(&fb, run.bright)).to_rgba8();
                    enc.encode_frame(Frame::from_parts(
                        img,
                        0,
                        0,
                        Delay::from_numer_denom_ms(50, 1),
                    ))
                    .map_err(|e| e.to_string())?;
                }
                Ok(())
            } else {
                let fb = still_from_start(&mut run, t);
                look(&fb, run.bright).save(&out).map_err(|e| e.to_string())
            }
        }
        _ => Err(USAGE.into()),
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("lw-sim: {e}");
        std::process::exit(2);
    }
}
