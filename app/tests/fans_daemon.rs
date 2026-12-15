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
        let root = dir.join("root");
        let tf = root.join("sys/class/thermal/thermal_zone0/temp");
        std::fs::create_dir_all(tf.parent().unwrap()).unwrap();
        std::fs::write(tf, format!("{temp_mc}\n")).unwrap();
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
