#![allow(dead_code)]
use pi_matrix::api::{router_parts, ApiConfig};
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
    pub net: Arc<pi_matrix::netwatch::Handle>,
    pub updater: pi_matrix::update::UpdaterHandle,
    pub os: OsPaths,
    /// HTTPS listener serving the same router.
    pub tls_addr: std::net::SocketAddr,
    pub tls: Arc<pi_matrix::tls::TlsStore>,
    /// Plain listener with the port-80 redirect.
    pub redirect: axum::Router,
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
        nm_conf: dir.path().join("nm-conf.d"),
        proc_net: dir.path().join("proc-net"),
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
        updater: updater.clone(),
    };
    let tl = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let tls_addr = tl.local_addr().unwrap();
    let parts = router_parts(state.clone(), cfg, tls_addr.port());
    parts.watcher.spawn();
    let net = parts.net;
    let (app, tls, redirect) = (parts.https, parts.tls, parts.http);
    {
        let cfg = pi_matrix::tls_listener::server_config(tls.clone()).unwrap();
        let l = pi_matrix::tls_listener::TlsListener::new(tl, Arc::new(cfg)).unwrap();
        let app = app.clone();
        tokio::spawn(async move {
            axum::serve(
                l,
                app.into_make_service_with_connect_info::<pi_matrix::api::LocalAddr>(),
            )
            .await
            .unwrap()
        });
    }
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
        net,
        updater,
        os,
        tls_addr,
        tls,
        redirect,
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

/// Result of one HTTPS request: status, body and the DER of the leaf the server presented.
pub struct HttpsReply {
    pub status: u16,
    pub body: String,
    pub leaf: Vec<u8>,
}

#[derive(Debug)]
struct AcceptAll;

impl rustls::client::danger::ServerCertVerifier for AcceptAll {
    fn verify_server_cert(
        &self,
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &[rustls::pki_types::CertificateDer<'_>],
        _: &rustls::pki_types::ServerName<'_>,
        _: &[u8],
        _: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }
    fn verify_tls13_signature(
        &self,
        _: &[u8],
        _: &rustls::pki_types::CertificateDer<'_>,
        _: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }
    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        vec![
            rustls::SignatureScheme::ECDSA_NISTP256_SHA256,
            rustls::SignatureScheme::ECDSA_NISTP384_SHA384,
            rustls::SignatureScheme::RSA_PSS_SHA256,
            rustls::SignatureScheme::ED25519,
        ]
    }
}

impl Srv {
    /// One HTTPS request (certificate not verified); `path` is below `/api/v1`.
    pub async fn https(
        &self,
        method: &str,
        path: &str,
        token: Option<&str>,
        body: Option<&Value>,
    ) -> HttpsReply {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let cfg = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptAll))
            .with_no_client_auth();
        let tcp = tokio::net::TcpStream::connect(self.tls_addr).await.unwrap();
        let name = rustls::pki_types::ServerName::try_from("unit-test.local").unwrap();
        let mut s = tokio_rustls::TlsConnector::from(Arc::new(cfg))
            .connect(name, tcp)
            .await
            .unwrap();
        let leaf = s.get_ref().1.peer_certificates().unwrap()[0].to_vec();
        let body = body.map(|b| b.to_string()).unwrap_or_default();
        let auth = token.map_or(String::new(), |t| format!("Authorization: Bearer {t}\r\n"));
        let req = format!(
            "{method} /api/v1{path} HTTP/1.1\r\nHost: unit-test.local\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        s.write_all(req.as_bytes()).await.unwrap();
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out).await;
        let text = String::from_utf8_lossy(&out).to_string();
        let status = text.split(' ').nth(1).unwrap().parse().unwrap();
        let body = text.split_once("\r\n\r\n").map_or("", |x| x.1).to_string();
        HttpsReply { status, body, leaf }
    }
}
