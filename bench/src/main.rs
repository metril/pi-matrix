#![cfg_attr(not(feature = "hw"), allow(dead_code, clippy::drop_non_drop))]
mod fan;
#[cfg(feature = "hw")]
mod hw;
#[cfg(not(feature = "hw"))]
#[path = "hw_stub.rs"]
mod hw;
mod logic;
mod stats;

use clap::{Parser, Subcommand};
use logic::{Sample, Scene};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(
    about = "Pi 4 bench test: HUB75 panels, WS2812B strip, UART-PWM fans. Needs root.\n\
Extra --led-* flags are passed to the panel library (brightness defaults to 100; output is linear unless BENCH_CIE=1)."
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// UART paths, GPIO chip, isolated cores, audio module, throttle flags
    Check,
    /// Colours, numbered halves, border, gradient, moving pattern
    Panels,
    /// Solid colours, walking pixel, rainbow
    Strip {
        #[arg(long, default_value_t = 64)]
        brightness: u8,
    },
    /// Hold one fan at a percentage, the other at 100 %
    Fan {
        #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
        n: u8,
        #[arg(value_parser = clap::value_parser!(u32).range(0..=100))]
        percent: u32,
    },
    /// Hold each fan at 100 then 30 and compare
    Fans,
    /// Panels + strip + stepping fans, with periodic log and PASS/FAIL
    All {
        #[arg(long, default_value_t = 30.0)]
        minutes: f64,
    },
}

type Stop = Arc<AtomicBool>;

static STOP: std::sync::OnceLock<Stop> = std::sync::OnceLock::new();

/// Failure exit: stop everything, give panels and strip up to 300 ms to blank, then exit.
/// The fan UART lines idle high (100 %) once their queue drains.
pub fn emergency(code: i32) -> ! {
    if let Some(s) = STOP.get() {
        s.store(true, Relaxed);
    }
    let end = Instant::now() + Duration::from_millis(300);
    while hw::LIVE.load(Relaxed) > 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    std::process::exit(code)
}

/// Sleep up to `d`, returning false early if stopped.
fn wait(stop: &Stop, d: Duration) -> bool {
    let end = Instant::now() + d;
    while Instant::now() < end {
        if stop.load(Relaxed) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20).min(end - Instant::now()));
    }
    !stop.load(Relaxed)
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        "PASS"
    } else {
        "FAIL"
    }
}

fn main() {
    // Split off --led-* flags for the panel library before clap sees them.
    let (led, rest): (Vec<String>, Vec<String>) =
        std::env::args().partition(|a| a.starts_with("--led-"));
    let cli = Cli::parse_from(rest);
    let stop: Stop = Arc::new(AtomicBool::new(false));
    let _ = STOP.set(stop.clone());
    for s in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        // First registered: a second signal kills the process (lines then idle high).
        signal_hook::flag::register_conditional_shutdown(s, 1, stop.clone())
            .expect("signal handler");
        signal_hook::flag::register(s, stop.clone()).expect("signal handler");
    }
    // A dead thread must not leave the fans queued: exit, the lines idle high.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        hook(i);
        emergency(1);
    }));
    // Panels and strip need /dev/mem; fans need only the dialout and gpio groups.
    let needs_root = matches!(cli.cmd, Cmd::Panels | Cmd::Strip { .. } | Cmd::All { .. });
    // SAFETY: geteuid has no preconditions.
    if needs_root && unsafe { libc::geteuid() } != 0 {
        eprintln!("must run as root");
        std::process::exit(2);
    }
    let r = match cli.cmd {
        Cmd::Check => Ok(check()),
        Cmd::Panels => panels(&led, &stop),
        Cmd::Strip { brightness } => strip(brightness, &stop),
        Cmd::Fan { n, percent } => fan_hold(n, percent, &stop),
        Cmd::Fans => fans(&stop),
        Cmd::All { minutes } => all(&led, minutes, &stop),
    };
    match r {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

fn check() -> bool {
    let mut all_ok = true;
    let mut row = |name: &str, ok: bool, info: String| {
        println!("{} {name}: {info}", verdict(ok));
        all_ok &= ok;
    };
    for (i, t) in fan::ttys().into_iter().enumerate() {
        row(
            &format!("fan {} UART", i + 1),
            t.is_some(),
            t.unwrap_or("not found".into()),
        );
    }
    let chip = fan::gpio_chip();
    row(
        "GPIO chip",
        chip.is_some(),
        chip.unwrap_or("not found".into()),
    );
    let iso = std::fs::read_to_string("/sys/devices/system/cpu/isolated").unwrap_or_default();
    row(
        "core 3 isolated",
        logic::cpulist_has(&iso, 3),
        format!("isolated=[{}]", iso.trim()),
    );
    let snd = stats::module_loaded("snd_bcm2835");
    row(
        "snd_bcm2835 not loaded",
        !snd,
        if snd {
            "loaded".into()
        } else {
            "absent".into()
        },
    );
    match stats::throttled() {
        Some(v) => row(
            "throttle flags",
            v == 0,
            format!("{v:#x} ({})", logic::throttle_names(v)),
        ),
        None => row("throttle flags", false, "unreadable".into()),
    }
    println!(
        "temp {:.1} C, clock {:.0} MHz",
        stats::temp_c(),
        stats::clock_mhz()
    );
    println!("{}", verdict(all_ok));
    all_ok
}

fn panels(led: &[String], stop: &Stop) -> Result<bool, String> {
    let s = |c| Scene::Solid(c);
    let sec = Duration::from_secs;
    let script = vec![
        (s([255, 0, 0]), sec(2)),
        (s([0, 255, 0]), sec(2)),
        (s([0, 0, 255]), sec(2)),
        (s([255, 255, 255]), sec(2)),
        (Scene::Numbers, sec(5)),
        (Scene::Border, sec(3)),
        (Scene::Gradient, sec(3)),
    ];
    println!("panels: R, G, B, white, numbers+arrows, border, gradient, then moving 15 s");
    let p = hw::start_panels(
        logic::panel_flags(led)?,
        script,
        Some(sec(15)),
        stop.clone(),
    )?;
    let _oe = fan::shifter_oe_high()?;
    let fps = p.fps.clone();
    while !p.finished() {
        wait(stop, Duration::from_millis(200));
    }
    p.join();
    let v = fps.lock().unwrap().clone();
    if v.is_empty() {
        println!("no fps measured (stopped early)");
    } else {
        println!(
            "moving pattern: {:.1} fps avg, {:.1} min over {} s",
            v.iter().sum::<f32>() / v.len() as f32,
            v.iter().cloned().fold(f32::MAX, f32::min),
            v.len()
        );
    }
    println!("check flicker, colours, order and orientation by eye");
    Ok(true)
}

fn strip(brightness: u8, stop: &Stop) -> Result<bool, String> {
    let mut st = hw::Strip::new(brightness)?;
    for (name, c) in [("red", 0xFF0000), ("green", 0x00FF00), ("blue", 0x0000FF)] {
        println!("strip: {name}");
        st.fill(c);
        st.show();
        if !wait(stop, Duration::from_secs(2)) {
            return Ok(true);
        }
    }
    println!("strip: walking pixel");
    for i in 0..logic::STRIP_LEDS {
        st.fill(0);
        st.set(i, 0xFFFFFF);
        st.show();
        if !wait(stop, Duration::from_millis(120)) {
            return Ok(true);
        }
    }
    println!("strip: rainbow 10 s");
    let t0 = Instant::now();
    let mut t = 0;
    while t0.elapsed() < Duration::from_secs(10) {
        (0..logic::STRIP_LEDS).for_each(|i| st.set(i, logic::strip_rainbow(i, t)));
        st.show();
        t += 2;
        if !wait(stop, Duration::from_millis(30)) {
            break;
        }
    }
    println!("check that all 46 LEDs light, colours are R, G, B, and nothing flickers");
    Ok(true)
}

fn fan_hold(n: u8, pct: u32, stop: &Stop) -> Result<bool, String> {
    let fans = fan::Fans::start()?;
    let i = usize::from(n - 1);
    fans.set(i, logic::tenths(pct));
    println!(
        "fan {n} held at {} %, the other at 100 %. Ctrl-C to stop",
        u32::from(logic::tenths(pct)) * 10
    );
    let mut m = fans.meter();
    while wait(stop, Duration::from_secs(2)) {
        let r = m.read();
        println!("rpm fan1 {} fan2 {}", r[0], r[1]);
    }
    Ok(true)
}

/// Settle 6 s, then average three 2 s readings. None if stopped.
fn settle_and_measure(fans: &fan::Fans, stop: &Stop) -> Option<[u32; 2]> {
    let mut m = fans.meter();
    if !wait(stop, Duration::from_secs(6)) {
        return None;
    }
    m.read();
    let mut sum = [0u32; 2];
    for _ in 0..3 {
        if !wait(stop, Duration::from_secs(2)) {
            return None;
        }
        let r = m.read();
        println!("  rpm fan1 {} fan2 {}", r[0], r[1]);
        sum = [sum[0] + r[0], sum[1] + r[1]];
    }
    Some(sum.map(|v| v / 3))
}

fn fans(stop: &Stop) -> Result<bool, String> {
    let f = fan::Fans::start()?;
    let mut ok = true;
    for held in 0..2usize {
        println!("fan {} at 100 %", held + 1);
        f.all_full();
        let Some(full) = settle_and_measure(&f, stop) else {
            return Ok(false);
        };
        println!("fan {} at 30 %, the other at 100 %", held + 1);
        f.set(held, 3);
        let Some(low) = settle_and_measure(&f, stop) else {
            return Ok(false);
        };
        let o = 1 - held;
        let pass = logic::fan_hold_ok((full[held], low[held]), (full[o], low[o]));
        println!(
            "{} fan {}: held {} -> {} rpm, other {} -> {} rpm",
            verdict(pass),
            held + 1,
            full[held],
            low[held],
            full[o],
            low[o]
        );
        ok &= pass;
    }
    println!("{}", verdict(ok));
    Ok(ok)
}

fn all(led: &[String], minutes: f64, stop: &Stop) -> Result<bool, String> {
    let fans = fan::Fans::start()?;
    let mut strip = hw::Strip::new(64)?; // strip first: the panel library may drop root otherwise
    let p = hw::start_panels(logic::panel_flags(led)?, vec![], None, stop.clone())?;
    let _oe = fan::shifter_oe_high()?;
    let baseline = stats::throttled().ok_or("cannot read throttle flags")?;
    if baseline & 0xF0000 != 0 {
        println!(
            "WARNING: sticky throttle flags already set ({}): this run cannot detect those conditions; reboot first for a clean result",
            logic::throttle_names(baseline & 0xF0000)
        );
    }
    println!(
        "running {minutes} min; log every 5 s. Flicker is judged by eye: watch panels and strip."
    );
    let (end, mut next_log) = (
        Instant::now() + Duration::from_secs_f64(minutes * 60.0),
        Instant::now() + Duration::from_secs(5),
    );
    let (mut next_step, mut step, mut t) = (Instant::now(), 0usize, 0u32);
    let mut meter = fans.meter();
    let mut samples: Vec<Sample> = vec![];
    // 30..100 %, up then down.
    let ladder: Vec<u8> = (3..=10).chain((4..10).rev()).collect();
    while !stop.load(Relaxed) && Instant::now() < end && !p.finished() {
        if Instant::now() >= next_step {
            let d = ladder[step % ladder.len()];
            (0..2).for_each(|i| fans.set(i, d));
            step += 1;
            next_step += Duration::from_secs(20);
        }
        (0..logic::STRIP_LEDS).for_each(|i| strip.set(i, logic::strip_rainbow(i, t)));
        strip.show();
        t += 2;
        if Instant::now() >= next_log {
            next_log += Duration::from_secs(5);
            let v: Vec<f32> = std::mem::take(&mut *p.fps.lock().unwrap());
            let (mn, avg) = if v.is_empty() {
                (0.0, 0.0)
            } else {
                (
                    v.iter().cloned().fold(f32::MAX, f32::min),
                    v.iter().sum::<f32>() / v.len() as f32,
                )
            };
            let flags = stats::throttled();
            let s = Sample {
                fps_min: mn,
                fps_avg: avg,
                rpm: meter.read(),
                temp_c: stats::temp_c(),
                flags,
            };
            println!(
                "fps {:.1}/{:.1} min/avg  rpm {}/{}  fan {}%  {:.1} C  {:.0} MHz  throttle {}",
                s.fps_min,
                s.fps_avg,
                s.rpm[0],
                s.rpm[1],
                ladder[(step - 1) % ladder.len()] * 10,
                s.temp_c,
                stats::clock_mhz(),
                flags.map_or("unreadable".into(), |f| format!(
                    "{f:#x} ({})",
                    logic::throttle_names(f)
                ))
            );
            samples.push(s);
        }
        wait(stop, Duration::from_millis(30));
    }
    let interrupted = stop.load(Relaxed);
    stop.store(true, Relaxed);
    fans.all_full();
    p.join();
    drop(strip);
    drop(fans);
    let reasons = logic::evaluate(&samples, baseline);
    if interrupted {
        println!("interrupted: partial run, {} samples", samples.len());
    }
    if reasons.is_empty() {
        println!("PASS (flicker not measured: judge it by eye)");
    } else {
        println!("FAIL:");
        reasons.iter().for_each(|r| println!("  - {r}"));
        println!("(flicker not measured: judge it by eye)");
    }
    Ok(reasons.is_empty())
}
