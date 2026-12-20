#![allow(dead_code)]
use pi_matrix::api::{router_and_watcher, ApiConfig};
use pi_matrix::display::Drawable;
use pi_matrix::engine::EngineInputs as _;
use pi_matrix::fanlink::FanClient;
use pi_matrix::library::LibraryStore;
use pi_matrix::media::MediaStore;
use pi_matrix::models::Content;
use pi_matrix::settings::SettingsStore;
use pi_matrix::state::AppState;
use pi_matrix::stats::StatsReader;
use pi_matrix::system::{FakeOps, OsPaths, SystemOps};
use pi_matrix::update::Updater;
pub use pi_matrix::update::UpdaterOpts;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

pub struct Srv {
    pub base: String,
    pub addr: std::net::SocketAddr,
    pub state: Arc<AppState>,
    pub http: reqwest::Client,
    pub ops: Arc<FakeOps>,
    pub os: OsPaths,
    pub _dir: tempfile::TempDir,
}

pub async fn start() -> Srv {
    start_with(|f| f).await
}

/// `wrap` may decorate the recording ops (e.g. to slow them down).
pub async fn start_with(wrap: impl FnOnce(Arc<FakeOps>) -> Arc<dyn SystemOps>) -> Srv {
    start_full(wrap, |_, _| {}, UpdaterOpts::default()).await
}

/// `prep` runs on the fakes and OS paths before the updater starts (e.g. write os-release).
pub async fn start_full(
    wrap: impl FnOnce(Arc<FakeOps>) -> Arc<dyn SystemOps>,
    prep: impl FnOnce(&Arc<FakeOps>, &OsPaths),
    uopts: UpdaterOpts,
) -> Srv {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let root = dir.path().join("root");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let state = AppState::new(
        SettingsStore::open(&data),
        FanClient::connect(&dir.path().join("none.sock"), Duration::from_millis(20)),
        StatsReader::new(root, data.clone()),
        LibraryStore::open(&data),
        MediaStore::open(&data),
    );
    let os = OsPaths {
        state: dir.path().join("os-state"),
        run: dir.path().join("os-run"),
        run_pim: dir.path().join("run-pim"),
        zoneinfo: dir.path().join("zoneinfo"),
        os_release: dir.path().join("os-release"),
        app: dir.path().join("app"),
        app_pub: dir.path().join("app.pub"),
        staging: dir.path().join("staging"),
    };
    std::fs::create_dir_all(os.zoneinfo.join("Europe")).unwrap();
    std::fs::write(os.zoneinfo.join("Europe/Berlin"), "x").unwrap();
    std::fs::create_dir_all(&os.run).unwrap();
    let ops = Arc::new(FakeOps::default());
    prep(&ops, &os);
    let wrapped = wrap(ops.clone());
    let updater = Updater::spawn_with(state.clone(), wrapped.clone(), os.clone(), uopts);
    let cfg = ApiConfig {
        data_dir: data,
        unit_id: "unit-test".into(),
        reboot: Arc::new(|| {}),
        shutdown: Arc::new(|| {}),
        os: os.clone(),
        ops: wrapped,
        updater,
    };
    let (app, watcher) = router_and_watcher(state.clone(), cfg);
    watcher.spawn();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(
            l,
            app.into_make_service_with_connect_info::<pi_matrix::api::LocalAddr>(),
        )
        .await
        .unwrap()
    });
    Srv {
        base: format!("http://{addr}/api/v1"),
        addr,
        state,
        http: reqwest::Client::new(),
        ops,
        os,
        _dir: dir,
    }
}

impl Srv {
    pub fn url(&self, p: &str) -> String {
        format!("{}{p}", self.base)
    }
    pub async fn code(&self) -> String {
        let r = self
            .http
            .post(self.url("/pair/start"))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 204);
        self.shown_code()
    }
    pub fn shown_code(&self) -> String {
        match self.state.frame_inputs().shown {
            Drawable::Content(Content::Text { text, .. }) => {
                text.strip_prefix("PAIR ").unwrap().to_string()
            }
            c => panic!("no pairing text: {c:?}"),
        }
    }
    pub async fn token(&self) -> String {
        let code = self.code().await;
        let r = self
            .http
            .post(self.url("/pair"))
            .json(&json!({"code": code, "name": "test"}))
            .send()
            .await
            .unwrap();
        assert_eq!(r.status(), 200);
        r.json::<Value>().await.unwrap()["token"]
            .as_str()
            .unwrap()
            .to_string()
    }
}
