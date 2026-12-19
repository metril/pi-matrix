use pi_matrix::fanlink::{run_daemon, DaemonConfig, FanClient, FanStatus};
use pi_matrix::hw::FakeFanIo;
use pi_matrix::models::{FanMode, FanSettings};
use pi_matrix::stats::StatsReader;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(20);

struct Daemon {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<std::io::Result<()>>>,
    io: FakeFanIo,
}

impl Daemon {
    fn start(dir: &Path, temp_mc: u32, fault_after: Duration) -> Daemon {
        Self::start_opt(dir, Some(temp_mc), fault_after)
    }

    fn start_opt(dir: &Path, temp_mc: Option<u32>, fault_after: Duration) -> Daemon {
        let root = dir.join("root");
        let tf = root.join("sys/class/thermal/thermal_zone0/temp");
        std::fs::create_dir_all(tf.parent().unwrap()).unwrap();
        if let Some(t) = temp_mc {
            std::fs::write(tf, format!("{t}\n")).unwrap();
        }
        let data = dir.join("data");
        std::fs::create_dir_all(&data).unwrap();
        let cfg = DaemonConfig {
            socket: dir.join("f.sock"),
            data_dir: data.clone(),
            stats: StatsReader::new(root, data),
            tick: TICK,
            fault_after,
        };
        let io = FakeFanIo::new();
        let stop = Arc::new(AtomicBool::new(false));
        let (b, s) = (Box::new(io.clone()), stop.clone());
        let handle = Some(spawn(move || run_daemon(cfg, b, s)));
        Daemon { stop, handle, io }
    }

    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.handle.take().unwrap().join().unwrap().unwrap();
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn wait_for(what: &str, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !f() {
        assert!(Instant::now() < end, "timeout: {what}");
        sleep(Duration::from_millis(10));
    }
}

fn manual(percent: u8) -> FanSettings {
    FanSettings {
        mode: FanMode::Manual { percent },
        ..Default::default()
    }
}

fn client(dir: &Path) -> FanClient {
    FanClient::connect(&dir.join("f.sock"), Duration::from_millis(100))
}

fn status(c: &FanClient) -> Option<FanStatus> {
    c.status()
}

#[test]
fn set_manual_applies_tenths() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    c.set([manual(50), manual(0)]).unwrap();
    wait_for("tenths", || {
        dm.io.last_tenths(0) == 5 && dm.io.last_tenths(1) == 1
    });
    wait_for("status", || {
        status(&c).is_some_and(|s| s.fans[0].percent == 50 && !s.fans[0].fault)
    });
}

#[test]
fn auto_follows_temp() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_secs(10));
    wait_for("70%", || {
        dm.io.last_tenths(0) == 7 && dm.io.last_tenths(1) == 7
    });
}

#[test]
fn settings_survive_restart() {
    let d = tempfile::tempdir().unwrap();
    let mut dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    c.set([manual(80), FanSettings::default()]).unwrap();
    wait_for("applied", || dm.io.last_tenths(0) == 8);
    dm.stop();
    assert_eq!(dm.io.last_tenths(0), 10, "idle high on stop");
    let dm2 = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    wait_for("restored", || dm2.io.last_tenths(0) == 8);
}

#[test]
fn corrupt_fans_json_falls_back_to_defaults() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("data")).unwrap();
    std::fs::write(d.path().join("data/fans.json"), "{nope").unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_secs(10));
    wait_for("default auto", || dm.io.last_tenths(0) == 7);
}

#[test]
fn invalid_set_rejected() {
    let d = tempfile::tempdir().unwrap();
    let _dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    assert!(c.set([manual(101), FanSettings::default()]).is_err());
}

#[test]
fn rpm_and_fault() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_millis(200));
    let c = client(d.path());
    // fan 1 spins, fan 2 never produces pulses
    let io = dm.io.clone();
    let feeder_stop = Arc::new(AtomicBool::new(false));
    let fs = feeder_stop.clone();
    let feeder = spawn(move || {
        while !fs.load(Ordering::Relaxed) {
            io.add_pulses(0, 1);
            sleep(Duration::from_millis(5));
        }
    });
    wait_for("fault on fan 2 only", || {
        status(&c).is_some_and(|s| s.fans[1].fault && !s.fans[0].fault && s.fans[0].rpm > 0)
    });
    feeder_stop.store(true, Ordering::Relaxed);
    feeder.join().unwrap();
}

#[test]
fn window_is_validated_live_and_does_not_delay_fault() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_millis(200));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    assert!(c.set_window(1).is_err());
    assert!(c.set_window(61).is_err());
    c.set_window(60).unwrap();
    // A 60 s window must not delay stall detection.
    let io = dm.io.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let fs = stop.clone();
    let feeder = spawn(move || {
        while !fs.load(Ordering::Relaxed) {
            io.add_pulses(0, 1);
            sleep(Duration::from_millis(5));
        }
    });
    wait_for("fault on fan 2 only", || {
        status(&c).is_some_and(|s| s.fans[1].fault && !s.fans[0].fault && s.fans[0].rpm > 0)
    });
    c.set_window(2).unwrap();
    stop.store(true, Ordering::Relaxed);
    feeder.join().unwrap();
}

#[test]
fn client_reports_unavailable_then_reconnects() {
    let d = tempfile::tempdir().unwrap();
    let c = client(d.path());
    assert!(status(&c).is_none());
    assert_eq!(c.connected_epoch(), 0);
    assert!(c
        .set([FanSettings::default(), FanSettings::default()])
        .is_err());
    let _dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let t0 = Instant::now();
    wait_for("reconnect", || status(&c).is_some());
    assert!(t0.elapsed() < Duration::from_secs(2));
    assert_eq!(c.connected_epoch(), 1);
}

#[test]
fn epoch_increments_on_daemon_restart() {
    let d = tempfile::tempdir().unwrap();
    let mut dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || c.connected_epoch() == 1);
    dm.stop();
    wait_for("lost", || status(&c).is_none());
    let _dm2 = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    wait_for("reconnect", || c.connected_epoch() == 2);
}

#[test]
fn unreadable_sensor_runs_auto_at_full_speed() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start_opt(d.path(), None, Duration::from_secs(10));
    wait_for("100%", || {
        dm.io.last_tenths(0) == 10 && dm.io.last_tenths(1) == 10
    });
    let c = client(d.path());
    wait_for("status", || {
        status(&c).is_some_and(|s| s.fans[0].percent == 100)
    });
}

#[test]
fn non_reading_client_does_not_block_shutdown() {
    use std::io::Write;
    let d = tempfile::tempdir().unwrap();
    let mut dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    let mut s = std::os::unix::net::UnixStream::connect(d.path().join("f.sock")).unwrap();
    s.set_write_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    for _ in 0..50_000 {
        if s.write_all(b"{\"get\":true}\n").is_err() {
            break;
        }
    }
    let t0 = Instant::now();
    dm.stop();
    assert!(t0.elapsed() < Duration::from_secs(3), "{:?}", t0.elapsed());
}

#[test]
fn oversized_line_drops_connection_only() {
    use std::io::{Read, Write};
    let d = tempfile::tempdir().unwrap();
    let _dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    let mut s = std::os::unix::net::UnixStream::connect(d.path().join("f.sock")).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let _ = s.write_all(&vec![b'a'; 100 * 1024]);
    let mut buf = [0u8; 16];
    assert!(matches!(s.read(&mut buf), Ok(0) | Err(_)), "closed");
    assert!(status(&c).is_some());
    let c2 = client(d.path());
    wait_for("second client", || status(&c2).is_some());
}

fn set_temp(dir: &Path, mc: u32) {
    let f = dir.join("root/sys/class/thermal/thermal_zone0/temp");
    let tmp = f.with_extension("tmp");
    std::fs::write(&tmp, format!("{mc}\n")).unwrap();
    std::fs::rename(tmp, f).unwrap();
}

fn auto(h: f32) -> FanSettings {
    FanSettings {
        hysteresis_c: h,
        ..Default::default()
    }
}

/// Wait for two further ticks of the control loop and return the fan 1 tenths.
fn settled(dm: &Daemon) -> u8 {
    let n = dm.io.ticks(0);
    wait_for("ticks", || dm.io.ticks(0) >= n + 3);
    dm.io.last_tenths(0)
}

#[test]
fn hysteresis_holds_jitter_rises_at_once_and_falls_past_margin() {
    let d = tempfile::tempdir().unwrap();
    // Default curve 40 C 30 %, 55 C 50 %, 70 C 100 %; hysteresis 2 C.
    let dm = Daemon::start(d.path(), 41_000, Duration::from_secs(10));
    wait_for("40%", || dm.io.last_tenths(0) == 4);
    // Jitter across the 30/40 boundary never flips.
    for mc in [40_000, 39_500, 41_500, 40_000, 39_000] {
        set_temp(d.path(), mc);
        assert_eq!(settled(&dm), 4, "{mc}");
    }
    // A rise is immediate.
    set_temp(d.path(), 48_000);
    wait_for("50%", || dm.io.last_tenths(0) == 5);
    // A fall waits for the margin: at 46 C the raw curve is 40 %, the held value 50 %.
    set_temp(d.path(), 46_000);
    assert_eq!(settled(&dm), 5);
    // Well below, it steps down to the curve at temp + hysteresis, not below.
    set_temp(d.path(), 38_000);
    wait_for("30%", || dm.io.last_tenths(0) == 3);
}

#[test]
fn zero_hysteresis_is_the_plain_curve_and_applies_live() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 41_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    wait_for("40%", || dm.io.last_tenths(0) == 4);
    set_temp(d.path(), 40_000);
    assert_eq!(settled(&dm), 4, "held by the default 2 C");
    // Pushing 0 takes effect on the running daemon: the held value is released at once.
    c.set([auto(0.0), auto(0.0)]).unwrap();
    wait_for("30%", || dm.io.last_tenths(0) == 3);
    set_temp(d.path(), 41_000);
    wait_for("40% again", || dm.io.last_tenths(0) == 4);
    set_temp(d.path(), 40_000);
    wait_for("30% at once", || dm.io.last_tenths(0) == 3);
}

#[test]
fn manual_and_mode_switch_bypass_hysteresis() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    wait_for("70%", || dm.io.last_tenths(0) == 7);
    // Manual follows the setting exactly, however far down.
    c.set([manual(20), auto(10.0)]).unwrap();
    wait_for("manual 20%", || dm.io.last_tenths(0) == 2);
    // Back to auto: the first evaluation is the raw curve, not held at the old level.
    c.set([auto(10.0), auto(10.0)]).unwrap();
    wait_for("raw 70%", || dm.io.last_tenths(0) == 7);
    set_temp(d.path(), 30_000);
    // Fall is limited only by the curve at temp + 10 C (40 C): 30 %.
    wait_for("30%", || dm.io.last_tenths(0) == 3);
}

#[test]
fn hysteresis_does_not_change_fault_detection() {
    let d = tempfile::tempdir().unwrap();
    let dm = Daemon::start(d.path(), 60_000, Duration::from_millis(200));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    c.set([auto(10.0), auto(0.0)]).unwrap();
    wait_for("fault on both", || {
        status(&c).is_some_and(|s| s.fans[0].fault && s.fans[1].fault)
    });
    drop(dm);
}

#[test]
fn out_of_range_hysteresis_rejected() {
    let d = tempfile::tempdir().unwrap();
    let _dm = Daemon::start(d.path(), 30_000, Duration::from_secs(10));
    let c = client(d.path());
    wait_for("connect", || status(&c).is_some());
    assert!(c.set([auto(10.5), auto(2.0)]).is_err());
    assert!(c.set([auto(-1.0), auto(2.0)]).is_err());
    assert!(c.set([auto(10.0), auto(0.0)]).is_ok());
}
