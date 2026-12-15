//! Fans daemon: owns the fan PWM and tach, serves `$PI_MATRIX_RUN/fans.sock`.

#[cfg(feature = "hw")]
fn main() {
    use pi_matrix::fanlink::{run_daemon, DaemonConfig};
    use pi_matrix::hw::fan_io::RealFanIo;
    use pi_matrix::stats::StatsReader;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;
    use std::time::Duration;

    static SIGNALLED: AtomicBool = AtomicBool::new(false);
    extern "C" fn on_signal(_: libc::c_int) {
        SIGNALLED.store(true, Relaxed);
    }

    let env = |k: &str, d: &str| PathBuf::from(std::env::var(k).unwrap_or_else(|_| d.into()));
    let (run, data) = (
        env("PI_MATRIX_RUN", "/run/pi-matrix"),
        env("PI_MATRIX_DATA", "/var/lib/pi-matrix"),
    );
    let io = match RealFanIo::start() {
        Ok(io) => io,
        Err(e) => {
            eprintln!("pi-matrix-fans: {e}");
            std::process::exit(1);
        }
    };
    let stop = Arc::new(AtomicBool::new(false));
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as usize);
        libc::signal(libc::SIGINT, on_signal as usize);
    }
    let s = stop.clone();
    std::thread::spawn(move || {
        while !SIGNALLED.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(50));
        }
        s.store(true, Relaxed);
    });
    let cfg = DaemonConfig {
        socket: run.join("fans.sock"),
        stats: StatsReader::new("/".into(), data.clone()),
        data_dir: data,
        tick: Duration::from_secs(1),
        fault_after: Duration::from_secs(10),
    };
    if let Err(e) = run_daemon(cfg, Box::new(io), stop) {
        eprintln!("pi-matrix-fans: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(feature = "hw"))]
fn main() {
    eprintln!("pi-matrix-fans: built without the `hw` feature, cannot drive the fans");
    std::process::exit(1);
}
