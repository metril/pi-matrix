//! Controller: settings, fans link, render engine and the HTTP API and web UI on `PI_MATRIX_PORT` (default 80).

use pi_matrix::api::{router_parts, ApiConfig, LocalAddr};
use pi_matrix::engine::Engine;
use pi_matrix::fanlink::FanClient;
use pi_matrix::helper::HelperOps;
use pi_matrix::hw::{Panel, Strip};
use pi_matrix::library::LibraryStore;
use pi_matrix::media::MediaStore;
use pi_matrix::settings::SettingsStore;
use pi_matrix::state::AppState;
use pi_matrix::stats::StatsReader;
use pi_matrix::system::OsPaths;
use std::future::IntoFuture;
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

/// Main listener port from `PI_MATRIX_PORT`: u16 > 0, else 80.
fn listen_port(v: Option<&str>) -> u16 {
    match v.map(|v| (v, v.parse::<u16>())) {
        None => 80,
        Some((_, Ok(p))) if p > 0 => p,
        Some((v, r)) => {
            if r.is_err() {
                eprintln!("pi-matrix: bad PI_MATRIX_PORT {v}, using 80");
            }
            80
        }
    }
}

/// HTTPS port from `PI_MATRIX_TLS_PORT`: default 443, `0` turns HTTPS off.
fn tls_port(v: Option<&str>) -> u16 {
    match v.map(|v| (v, v.parse::<u16>())) {
        None => 443,
        Some((_, Ok(p))) => p,
        Some((v, Err(_))) => {
            eprintln!("pi-matrix: bad PI_MATRIX_TLS_PORT {v}, using 443");
            443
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

/// `--verify-app <dir>`: exit 0 and print `min_os=<ver>` iff `<dir>` is exactly its signed bundle.
fn verify_app(dir: &str) -> i32 {
    let os = OsPaths::from_env();
    let key = match std::fs::read_to_string(&os.app_pub)
        .map_err(|e| format!("{}: {e}", os.app_pub.display()))
        .and_then(|p| pi_matrix::appbundle::parse_pubkey(&p))
    {
        Ok(k) => k,
        Err(e) => {
            eprintln!("pi-matrix: verify-app: {e}");
            return 1;
        }
    };
    match pi_matrix::appbundle::verify_dir(std::path::Path::new(dir), &key) {
        Ok(m) => {
            println!("min_os={}", m.min_os.unwrap_or_default());
            0
        }
        Err(e) => {
            eprintln!("pi-matrix: verify-app: {e}");
            1
        }
    }
}

/// Listener bound before privileges are dropped (port 80 needs root).
fn bind_std(addr: (&str, u16)) -> std::io::Result<std::net::TcpListener> {
    let l = std::net::TcpListener::bind(addr)?;
    l.set_nonblocking(true)?;
    Ok(l)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--verify-app") {
        std::process::exit(args.get(i + 1).map_or(2, |d| verify_app(d)));
    }
    if args.iter().any(|a| a == "--panels-off") {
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
    // Everything that needs root is open now: bind the ports, then become `pi-matrix`.
    let main_l = match bind_std((
        "0.0.0.0",
        listen_port(std::env::var("PI_MATRIX_PORT").ok().as_deref()),
    )) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("pi-matrix: listen: {e}");
            std::process::exit(1);
        }
    };
    // Without a bound HTTPS port port 80 serves the app itself instead of redirecting.
    let want_tls = tls_port(std::env::var("PI_MATRIX_TLS_PORT").ok().as_deref());
    let tls_l = (want_tls != 0)
        .then(|| bind_std(("0.0.0.0", want_tls)))
        .and_then(|r| match r {
            Ok(l) => Some(l),
            Err(e) => {
                eprintln!("pi-matrix: https listen on {want_tls}: {e}");
                None
            }
        });
    if let Err(e) = pi_matrix::privs::drop_to("pi-matrix") {
        eprintln!("pi-matrix: {e}");
        std::process::exit(1);
    }
    let engine = Engine::spawn(state.clone(), panel, strip);
    // Root operations go to the helper; without it the endpoints that need them answer 503.
    let ops: Arc<dyn pi_matrix::system::SystemOps> = Arc::new(HelperOps::from_env());
    let os = OsPaths::from_env();
    pi_matrix::lw::chrony::use_ops(ops.clone(), os.clone());
    pi_matrix::lw::ptp::spawn(&state, ops.clone());
    {
        // Off the start path: it asks the helper to reload NetworkManager.
        let (ops, os) = (ops.clone(), os.clone());
        std::thread::spawn(move || {
            if let Err(e) = pi_matrix::system::retire_internet_check(&os, &*ops) {
                eprintln!("pi-matrix: cannot turn the internet check off: {e}");
            }
        });
    }
    let app_dir = os.app.clone();
    let (confirm_ops, confirm_paths) = (ops.clone(), os.clone());
    let updater = pi_matrix::update::Updater::spawn(state.clone(), ops.clone(), os.clone());
    let cfg = ApiConfig {
        data_dir: data,
        unit_id,
        reboot: {
            let (ops, st) = (ops.clone(), state.clone());
            Arc::new(move || {
                st.flush();
                let _ = ops.run(&["systemctl", "reboot"]);
            })
        },
        shutdown: {
            let (ops, st) = (ops.clone(), state.clone());
            Arc::new(move || {
                st.flush();
                let _ = ops.run(&["systemctl", "poweroff"]);
            })
        },
        os,
        ops,
        updater,
    };
    let parts = router_parts(state.clone(), cfg, want_tls);
    let (watcher, tls, net) = (parts.watcher, parts.tls, parts.net);
    let (app, tls_app) = if tls_l.is_some() {
        (parts.http, Some(parts.https))
    } else {
        (parts.https, None)
    };
    // Idempotent: runs from the signal path, an early server exit or a bind failure.
    let blank = {
        let st = state.clone();
        let engine = std::sync::Mutex::new(Some(engine));
        Arc::new(move || {
            let e = engine.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(mut e) = e {
                st.shutdown();
                e.stop();
                // The engine blanked the panel. Only root can open the GPIO chip to hold the
                // lines: after the drop that is left to ExecStopPost (`--panels-off`).
                // SAFETY: geteuid has no preconditions.
                if unsafe { libc::geteuid() } == 0 {
                    panels_off();
                }
            }
        })
    };
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let res = rt.block_on(async {
        watcher.spawn();
        tokio::spawn(pi_matrix::netwatch::listen(
            pi_matrix::netwatch::SystemBus,
            net,
        ));
        let l = tokio::net::TcpListener::from_std(main_l)?;
        tokio::spawn(async {
            loop {
                pi_matrix::watchdog::http_tick();
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        });
        pi_matrix::watchdog::http_tick();
        pi_matrix::watchdog::spawn_monitor();
        pi_matrix::watchdog::notify("READY=1");
        // A new app version stays on probation until it has kept serving for a while.
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(15)).await;
            let v = env!("CARGO_PKG_VERSION");
            if pi_matrix::appbundle::pending(&app_dir).as_deref() == Some(v) {
                let r = pi_matrix::helper::Req::AppConfirm { version: v.into() };
                if let Err(e) = confirm_ops.privileged(&r, &confirm_paths) {
                    eprintln!("pi-matrix: cannot confirm app version: {e}");
                }
            }
        });
        let bl = blank.clone();
        let http = axum::serve(l, app.into_make_service_with_connect_info::<LocalAddr>())
            .with_graceful_shutdown(wait_signalled(&SIGNALLED));
        let https = match (tls_l, tls_app) {
            (Some(l), Some(app)) => {
                let cfg = pi_matrix::tls_listener::server_config(tls)?;
                let l = pi_matrix::tls_listener::TlsListener::new(
                    tokio::net::TcpListener::from_std(l)?,
                    Arc::new(cfg),
                )?;
                Some(
                    axum::serve(l, app.into_make_service_with_connect_info::<LocalAddr>())
                        .with_graceful_shutdown(wait_signalled(&SIGNALLED)),
                )
            }
            _ => None,
        };
        let both = async move {
            match https {
                Some(h) => futures_util::future::try_join(http.into_future(), h.into_future())
                    .await
                    .map(|_| ()),
                None => http.await,
            }
        };
        run_until_drained(both, &SIGNALLED, move || bl(), DRAIN_GRACE).await
    });
    blank();
    if let Err(e) = res {
        eprintln!("pi-matrix: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{listen_port, parse_unit_id, run_until_drained, tls_port};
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
        assert_eq!(listen_port(None), 80);
        assert_eq!(listen_port(Some("8091")), 8091);
        assert_eq!(listen_port(Some("0")), 80);
        assert_eq!(listen_port(Some("x")), 80);
        assert_eq!(listen_port(Some("70000")), 80);
    }

    #[test]
    fn tls_port_env_parsing() {
        assert_eq!(tls_port(None), 443);
        assert_eq!(tls_port(Some("8443")), 8443);
        assert_eq!(tls_port(Some("0")), 0);
        assert_eq!(tls_port(Some("x")), 443);
    }

    #[test]
    fn unit_id_trims_nuls_and_whitespace() {
        assert_eq!(parse_unit_id(b"10000000abcd1234\0"), "10000000abcd1234");
        assert_eq!(parse_unit_id(b" ab12\0\n"), "ab12");
        assert_eq!(parse_unit_id(b"\0"), "unknown");
        assert_eq!(parse_unit_id(b""), "unknown");
    }
}
