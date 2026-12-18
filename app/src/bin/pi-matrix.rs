//! Controller: settings, fans link, render engine and the HTTP API and web UI on `PI_MATRIX_PORT` (default 8080).

use pi_matrix::api::{router_and_watcher, ApiConfig};
use pi_matrix::engine::Engine;
use pi_matrix::fanlink::FanClient;
use pi_matrix::hw::{Panel, Strip};
use pi_matrix::library::LibraryStore;
use pi_matrix::media::MediaStore;
use pi_matrix::settings::SettingsStore;
use pi_matrix::state::AppState;
use pi_matrix::stats::StatsReader;
use pi_matrix::system::{CommandOps, OsPaths};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;

type Outputs = (Box<dyn Panel>, Box<dyn Strip>);

static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_: libc::c_int) {
    SIGNALLED.store(true, Relaxed);
}

/// How long open connections (e.g. an events socket) get to finish after a stop signal.
const DRAIN_GRACE: Duration = Duration::from_secs(3);

async fn wait_signalled(flag: &AtomicBool) {
    while !flag.load(Relaxed) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Runs `serve`; on the stop signal blanks the outputs first (`blank`, independent of
/// the server), then gives `serve` at most `grace` to drain before dropping it.
async fn run_until_drained<F, E>(
    serve: F,
    flag: &'static AtomicBool,
    blank: impl Fn() + Send + Sync + 'static,
    grace: Duration,
) -> Result<(), E>
where
    F: std::future::IntoFuture<Output = Result<(), E>>,
{
    let blank = Arc::new(blank);
    let b = blank.clone();
    let blanker = tokio::spawn(async move {
        wait_signalled(flag).await;
        let _ = tokio::task::spawn_blocking(move || b()).await;
    });
    let res = tokio::select! {
        r = serve.into_future() => r,
        () = async {
            wait_signalled(flag).await;
            tokio::time::sleep(grace).await;
        } => Ok(()),
    };
    if flag.load(Relaxed) {
        let _ = blanker.await;
    } else {
        // Server ended on its own: blank now instead of waiting for a signal.
        blanker.abort();
        let _ = tokio::task::spawn_blocking(move || blank()).await;
    }
    res
}

/// Board serial from `/proc/device-tree/serial-number` (NUL-terminated), else "unknown".
fn parse_unit_id(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    let s = s.trim_matches(|c: char| c == '\0' || c.is_whitespace());
    if s.is_empty() {
        "unknown".into()
    } else {
        s.to_string()
    }
}

/// Main listener port from `PI_MATRIX_PORT`: u16 > 0, else 8080.
fn listen_port(v: Option<&str>) -> u16 {
    match v.map(|v| (v, v.parse::<u16>())) {
        None => 8080,
        Some((_, Ok(p))) if p > 0 => p,
        Some((v, r)) => {
            if r.is_err() {
                eprintln!("pi-matrix: bad PI_MATRIX_PORT {v}, using 8080");
            }
            8080
        }
    }
}

#[cfg(feature = "hw")]
fn panels_off() {
    if let Err(e) = pi_matrix::hw::panel::panels_off() {
        eprintln!("pi-matrix: panels-off: {e}");
    }
}

#[cfg(not(feature = "hw"))]
fn panels_off() {}

#[cfg(feature = "hw")]
fn outputs(data: &std::path::Path) -> Result<Outputs, String> {
    use pi_matrix::hw::{panel::HzellerPanel, strip::Ws281xStrip, tuning::PanelTuning};
    let tuning = PanelTuning::load(data);
    Ok((
        Box::new(HzellerPanel::new(&tuning)?),
        Box::new(Ws281xStrip::new()?),
    ))
}

#[cfg(not(feature = "hw"))]
fn outputs(_data: &std::path::Path) -> Result<Outputs, String> {
    eprintln!("pi-matrix: built without `hw`, using fake outputs");
    Ok((
        Box::new(pi_matrix::hw::FakePanel::default()),
        Box::new(pi_matrix::hw::FakeStrip::default()),
    ))
}

fn main() {
    if std::env::args().any(|a| a == "--panels-off") {
        panels_off();
        return;
    }
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGTERM, on_signal as *const () as usize);
        libc::signal(libc::SIGINT, on_signal as *const () as usize);
    }
    let env = |k: &str, d: &str| PathBuf::from(std::env::var(k).unwrap_or_else(|_| d.into()));
    let (run, data) = (
        env("PI_MATRIX_RUN", "/run/pi-matrix"),
        env("PI_MATRIX_DATA", "/var/lib/pi-matrix"),
    );
    let unit_id =
        parse_unit_id(&std::fs::read("/proc/device-tree/serial-number").unwrap_or_default());

    let settings = SettingsStore::open(&data);
    let fans = FanClient::connect(&run.join("fans.sock"), Duration::from_secs(1));
    let state = AppState::new(
        settings,
        fans,
        StatsReader::new("/".into(), data.clone()),
        LibraryStore::open(&data),
        MediaStore::open(&data),
    );
    state.set_reinit_interval(pi_matrix::hw::tuning::PanelTuning::load(&data).reinit_interval_s);
    state.start_pollers(Duration::from_secs(1));

    let (panel, strip) = match outputs(&data) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("pi-matrix: {e}");
            std::process::exit(1);
        }
    };
    let engine = Engine::spawn(state.clone(), panel, strip);
    let ops: Arc<dyn pi_matrix::system::SystemOps> = Arc::new(CommandOps);
    pi_matrix::lw::ptp::spawn(&state, ops.clone());
    let os = OsPaths::from_env();
    let app_dir = os.app.clone();
    let updater = pi_matrix::update::Updater::spawn(state.clone(), ops.clone(), os.clone());
    let cfg = ApiConfig {
        data_dir: data,
        unit_id,
        reboot: Arc::new(|| {
            let _ = std::process::Command::new("systemctl")
                .arg("reboot")
                .status();
        }),
        shutdown: Arc::new(|| {
            let _ = std::process::Command::new("systemctl")
                .arg("poweroff")
                .status();
        }),
        os,
        ops,
        updater,
    };
    let (app, watcher) = router_and_watcher(state.clone(), cfg);
    let captive_port = std::env::var("PI_MATRIX_CAPTIVE_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .unwrap_or(80);
    // Idempotent: runs from the signal path, an early server exit or a bind failure.
    let blank = {
        let st = state.clone();
        let engine = std::sync::Mutex::new(Some(engine));
        Arc::new(move || {
            let e = engine.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(mut e) = e {
                st.shutdown();
                e.stop();
                panels_off();
            }
        })
    };
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let res = rt.block_on(async {
        watcher.spawn();
        // Captive portal port; failing to bind (e.g. not root) is not fatal.
        match tokio::net::TcpListener::bind(("0.0.0.0", captive_port)).await {
            Ok(l) => {
                let app = app.clone();
                tokio::spawn(async move {
                    if let Err(e) = axum::serve(
                        l,
                        app.into_make_service_with_connect_info::<pi_matrix::api::LocalAddr>(),
                    )
                    .await
                    {
                        eprintln!("pi-matrix: captive listener: {e}");
                    }
                });
            }
            Err(e) => eprintln!("pi-matrix: captive port {captive_port}: {e}"),
        }
        let l = tokio::net::TcpListener::bind((
            "0.0.0.0",
            listen_port(std::env::var("PI_MATRIX_PORT").ok().as_deref()),
        ))
        .await?;
        // A new app version stays on probation until it has kept serving for a while.
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(15)).await;
            pi_matrix::appbundle::confirm(&app_dir, env!("CARGO_PKG_VERSION"));
        });
        let bl = blank.clone();
        run_until_drained(
            axum::serve(
                l,
                app.into_make_service_with_connect_info::<pi_matrix::api::LocalAddr>(),
            )
            .with_graceful_shutdown(wait_signalled(&SIGNALLED)),
            &SIGNALLED,
            move || bl(),
            DRAIN_GRACE,
        )
        .await
    });
    blank();
    if let Err(e) = res {
        eprintln!("pi-matrix: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{listen_port, parse_unit_id, run_until_drained};
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use std::sync::Arc;
    use std::time::Duration;

    #[tokio::test]
    async fn blanks_even_if_server_never_drains() {
        static FLAG: AtomicBool = AtomicBool::new(false);
        let blanked = Arc::new(AtomicBool::new(false));
        let b = blanked.clone();
        FLAG.store(true, Relaxed);
        let r: Result<(), ()> = run_until_drained(
            std::future::pending(),
            &FLAG,
            move || b.store(true, Relaxed),
            Duration::from_millis(100),
        )
        .await;
        assert!(r.is_ok());
        assert!(blanked.load(Relaxed));
    }

    #[tokio::test]
    async fn blanks_when_server_ends_without_signal() {
        static FLAG: AtomicBool = AtomicBool::new(false);
        let blanked = Arc::new(AtomicBool::new(false));
        let b = blanked.clone();
        let r: Result<(), ()> = run_until_drained(
            std::future::ready(Ok(())),
            &FLAG,
            move || b.store(true, Relaxed),
            Duration::from_secs(60),
        )
        .await;
        assert!(r.is_ok());
        assert!(blanked.load(Relaxed));
    }

    #[test]
    fn port_env_parsing() {
        assert_eq!(listen_port(None), 8080);
        assert_eq!(listen_port(Some("8091")), 8091);
        assert_eq!(listen_port(Some("0")), 8080);
        assert_eq!(listen_port(Some("x")), 8080);
        assert_eq!(listen_port(Some("70000")), 8080);
    }

    #[test]
    fn unit_id_trims_nuls_and_whitespace() {
        assert_eq!(parse_unit_id(b"10000000abcd1234\0"), "10000000abcd1234");
        assert_eq!(parse_unit_id(b" ab12\0\n"), "ab12");
        assert_eq!(parse_unit_id(b"\0"), "unknown");
        assert_eq!(parse_unit_id(b""), "unknown");
    }
}
