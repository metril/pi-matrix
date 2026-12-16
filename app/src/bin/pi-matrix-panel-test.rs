//! Panel brightness sweep tool: shows a test pattern with chosen panel tuning.
//! Stop pi-matrix.service first (it owns the GPIO and the panels).

use pi_matrix::hw::panel::HzellerPanel;
use pi_matrix::hw::tuning::PanelTuning;
use pi_matrix::hw::Panel;
use pi_matrix::power::assess;
use pi_matrix::render::{Frame, PANEL_H, PANEL_W, STRIP_LEDS};
use pi_matrix::settings::SettingsStore;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    SIGNALLED.store(true, Relaxed);
}

const USAGE: &str = "usage: pi-matrix-panel-test [--lsb-ns N] [--pwm-bits N] [--slowdown N]
  [--slowdown-data N] [--slowdown-clock N] [--reg12 HEX] [--reg13 HEX]
  [--pattern white|gray50|bars] [--brightness 1..100] [--seconds N] [--show-refresh]
  [--no-limit] [--reinit-every SECONDS]
Defaults come from the built-in tuning plus $PI_MATRIX_DATA/panel-tuning.json.";

fn num<T: std::str::FromStr>(k: &str, v: Option<String>) -> Result<T, String> {
    v.as_deref()
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("{k} needs a number"))
}

fn hex(k: &str, v: Option<String>) -> Result<u16, String> {
    let v = v.ok_or_else(|| format!("{k} needs a hex value"))?;
    u16::from_str_radix(v.trim_start_matches("0x"), 16).map_err(|_| format!("{k}: bad hex {v}"))
}

fn pattern(name: &str) -> Result<Frame, String> {
    let mut f = Frame::blank();
    for (i, px) in f.px.iter_mut().enumerate() {
        let x = i % PANEL_W;
        *px = match name {
            "white" => [255; 3],
            "gray50" => [128; 3],
            "bars" => {
                const BARS: [[u8; 3]; 8] = [
                    [255, 255, 255],
                    [255, 255, 0],
                    [0, 255, 255],
                    [0, 255, 0],
                    [255, 0, 255],
                    [255, 0, 0],
                    [0, 0, 255],
                    [0, 0, 0],
                ];
                BARS[x * BARS.len() / PANEL_W]
            }
            _ => return Err(format!("unknown pattern {name}")),
        };
    }
    debug_assert_eq!(f.px.len(), PANEL_W * PANEL_H);
    Ok(f)
}

/// This tool always limits unless --no-limit is given, whatever is stored.
fn forced_limiter(mut p: pi_matrix::models::PowerSettings) -> pi_matrix::models::PowerSettings {
    p.limiter_enabled = true;
    p
}

fn run() -> Result<(), String> {
    let data = std::env::var("PI_MATRIX_DATA").unwrap_or_else(|_| "/var/lib/pi-matrix".into());
    let mut t = PanelTuning::load(std::path::Path::new(&data));
    let (mut pat, mut brightness, mut secs) = ("white".to_string(), 100u8, 30u64);
    let mut extra = Vec::new();
    let mut no_limit = false;
    let mut reinit_every = 0u64;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--show-refresh" {
            extra.push("--led-show-refresh".to_string());
            continue;
        }
        if a == "--no-limit" {
            no_limit = true;
            continue;
        }
        let v = args.next();
        match a.as_str() {
            "--lsb-ns" => t.lsb_ns = num(&a, v)?,
            "--pwm-bits" => t.pwm_bits = num(&a, v)?,
            "--slowdown" => t.slowdown = num(&a, v)?,
            "--slowdown-data" => t.slowdown_data = Some(num(&a, v)?),
            "--slowdown-clock" => t.slowdown_clock = Some(num(&a, v)?),
            "--reg12" => t.reg12 = hex(&a, v)?,
            "--reg13" => t.reg13 = hex(&a, v)?,
            "--pattern" => pat = v.ok_or("--pattern needs a name")?,
            "--brightness" => brightness = num(&a, v)?,
            "--reinit-every" => reinit_every = num(&a, v)?,
            "--seconds" => secs = num(&a, v)?,
            _ => return Err(USAGE.into()),
        }
    }
    let frame = pattern(&pat)?;
    eprintln!("tuning: {t:?} pattern={pat} brightness={brightness} seconds={secs}");
    let power = forced_limiter(SettingsStore::open(std::path::Path::new(&data)).get().power);
    let mut b = brightness.clamp(1, 100);
    if no_limit {
        eprintln!("WARNING: power limit bypassed; full white can exceed the 8 A J1 rating");
    } else {
        let scale = assess(&frame, b, &[[0; 3]; STRIP_LEDS], 0, &power).scale;
        b = ((f32::from(b) * scale).floor() as u8).max(1);
        eprintln!("power limit scale {scale:.3}, brightness {b}");
    }
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as *const () as usize);
        libc::signal(libc::SIGINT, on_signal as *const () as usize);
    }
    let mut panel = HzellerPanel::with_extra_flags(&t, &extra)?;
    panel.show(&frame, b);
    let end = Instant::now() + Duration::from_secs(secs);
    let mut next = Instant::now() + Duration::from_secs(reinit_every);
    while Instant::now() < end && !SIGNALLED.load(Relaxed) {
        std::thread::sleep(Duration::from_millis(50));
        if reinit_every > 0 && Instant::now() >= next {
            eprintln!("reinit");
            panel.reinit();
            next += Duration::from_secs(reinit_every);
        }
    }
    panel.off();
    drop(panel);
    Ok(())
}

fn main() {
    let r = run(); // the panel is dropped inside run
    if let Err(e) = pi_matrix::hw::panel::panels_off() {
        eprintln!("pi-matrix-panel-test: panels-off: {e}");
    }
    if let Err(e) = r {
        eprintln!("pi-matrix-panel-test: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_limiter_off_is_ignored() {
        let off = pi_matrix::models::PowerSettings {
            limiter_enabled: false,
            ..Default::default()
        };
        let p = forced_limiter(off);
        let mut f = Frame::blank();
        f.px.fill([255; 3]);
        assert!(assess(&f, 100, &[[0; 3]; STRIP_LEDS], 0, &p).scale < 1.0);
    }
}
