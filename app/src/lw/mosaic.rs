//! Mosaic display client: the unit joins a Mosaic group as a display endpoint over a WebSocket
//! and shows the group's current photo in the Gallery scene.
//!
//! Protocol (verified against the Mosaic server):
//! - `GET {base}/ws/display/{group}?endpoint={id}` with `Authorization: Bearer sk_...`; the client
//!   sends nothing first. Close codes 4001 (auth), 4003 (origin), 4004 (group), 4008 (full).
//! - Server: `WELCOME`, `ASSIGN`, `NO_IMAGES`, `PRELOAD`, `SWITCH`, `NIGHT_MODE`,
//!   `SETTINGS_CHANGED`, `ANNOUNCEMENT`, `CLEAR_ANNOUNCEMENT`, `DISCONNECT`; unknown types are ignored.
//! - Client: `PRELOAD_READY`, `SWITCH_COMPLETE`, `IMAGE_LOAD_FAILED`, and `HEARTBEAT` every 20 s.
//! - `image_url` is root-relative; the client asks for `width=272&format=png`; with the width alone Mosaic scales without padding, so the
//!   photo's own aspect decides portrait handling.
//!
//! The Bearer key travels only in the header, never in a URL, a log line or the status.

use super::fetch::{parse_url, Fetcher, Resolver, Url};
use super::image::{nice_thread, process_gallery, ImageStore, Photo};
use crate::models::LwMosaic;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::{AbortHandle, JoinSet};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{client_async_with_config, tungstenite, WebSocketStream};

/// Width asked of Mosaic (twice the 136x68 treatment size). No height: with one dimension the
/// server keeps the aspect and adds no padding bars.
const ASK: &str = "width=272&format=png";

/// Everything that makes the client restart when it changes.
#[derive(Clone, PartialEq, Eq)]
pub struct MosaicCfg {
    pub base_url: String,
    pub group_id: String,
    pub endpoint_id: String,
    pub api_key: String,
    pub allowed_hosts: Vec<String>,
}

impl std::fmt::Debug for MosaicCfg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MosaicCfg")
            .field("base_url", &self.base_url)
            .field("group_id", &self.group_id)
            .finish_non_exhaustive()
    }
}

impl MosaicCfg {
    /// `None` unless every field the connection needs is set.
    pub fn from_settings(m: &LwMosaic, allowed_hosts: &[String]) -> Option<Self> {
        m.configured().then(|| Self {
            base_url: m.base_url.clone(),
            group_id: m.group_id.clone(),
            endpoint_id: m.endpoint_id.clone(),
            api_key: m.api_key.clone(),
            allowed_hosts: allowed_hosts.to_vec(),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub heartbeat: Duration,
    pub base: Duration,
    pub cap: Duration,
    /// Wait after a close that retrying will not fix soon (auth, group, full, origin).
    pub long: Duration,
    /// A connection that lasted this long resets the backoff.
    pub stable: Duration,
    /// No frame at all for this long: the link is dead, reconnect.
    pub idle: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            heartbeat: Duration::from_secs(20),
            base: Duration::from_secs(1),
            cap: Duration::from_secs(60),
            long: Duration::from_secs(300),
            stable: Duration::from_secs(30),
            idle: Duration::from_secs(60),
        }
    }
}

/// Test hooks; production uses the default.
#[derive(Default, Clone)]
pub struct Opts {
    pub timing: Timing,
    pub allow_loopback: bool,
    pub resolver: Option<Resolver>,
    pub own: Option<Vec<std::net::IpAddr>>,
    /// Called after the status changed.
    pub on_status: Option<OnStatus>,
}

pub type OnStatus = Arc<dyn Fn() + Send + Sync>;

/// What `/lw/state` shows. Never contains the key.
#[derive(Clone, PartialEq, Debug)]
pub struct Status {
    /// `connecting|connected|backoff|auth_failed|group_not_found|group_full|origin_refused`.
    pub state: &'static str,
    pub connected: bool,
    pub last_error: Option<String>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Watched {
    status: Mutex<Status>,
    on_status: Option<OnStatus>,
}

type Shared = Arc<Watched>;

fn update(st: &Shared, f: impl FnOnce(&mut Status)) {
    let changed = {
        let mut g = lock(&st.status);
        let before = g.clone();
        f(&mut g);
        *g != before
    };
    if let (true, Some(cb)) = (changed, &st.on_status) {
        cb();
    }
}

fn set(st: &Shared, state: &'static str, connected: bool) {
    update(st, |g| {
        g.state = state;
        g.connected = connected;
    });
}

fn fail(st: &Shared, e: impl Into<String>) {
    let e = e.into();
    update(st, |g| g.last_error = Some(e));
}

/// A running client; dropping it stops the task.
pub struct Mosaic {
    cfg: MosaicCfg,
    status: Shared,
    stop: watch::Sender<bool>,
    stopped: Arc<AtomicBool>,
}

/// What a session needs to install photos safely.
#[derive(Clone)]
struct Env {
    /// Store epoch when the client started; installs after a `clear` are dropped.
    epoch: u64,
    stopped: Arc<AtomicBool>,
}

impl Mosaic {
    pub fn spawn(cfg: MosaicCfg, store: Arc<ImageStore>, opts: Opts) -> Mosaic {
        let status = Arc::new(Watched {
            status: Mutex::new(Status {
                state: "connecting",
                connected: false,
                last_error: None,
            }),
            on_status: opts.on_status.clone(),
        });
        let (stop, rx) = watch::channel(false);
        let (c, s) = (cfg.clone(), status.clone());
        let env = Env {
            epoch: store.epoch(),
            stopped: Arc::new(AtomicBool::new(false)),
        };
        let stopped = env.stopped.clone();
        let spawned = std::thread::Builder::new()
            .name("lw-mosaic".into())
            .spawn(move || {
                match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt.block_on(run(c, store, opts, s, rx, env)),
                    Err(e) => eprintln!("lw mosaic: {e}"),
                }
            });
        if let Err(e) = spawned {
            eprintln!("lw mosaic: {e}");
        }
        Mosaic {
            cfg,
            status,
            stop,
            stopped,
        }
    }

    pub fn cfg(&self) -> &MosaicCfg {
        &self.cfg
    }

    pub fn status(&self) -> Status {
        lock(&self.status.status).clone()
    }
}

impl Drop for Mosaic {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        let _ = self.stop.send(true);
    }
}

/// Why a session ended.
enum End {
    Close(Option<u16>),
    Err(String),
}

fn rand01() -> f64 {
    let mut b = [0u8; 4];
    if getrandom::fill(&mut b).is_err() {
        return 0.5;
    }
    f64::from(u32::from_le_bytes(b)) / f64::from(u32::MAX)
}

/// Exponential backoff with jitter from the OS CSPRNG, never above `t.cap`.
pub fn backoff(t: &Timing, fails: u32, r: f64) -> Duration {
    let exp = t
        .base
        .saturating_mul(1u32 << fails.saturating_sub(1).min(16));
    let d = exp.min(t.cap);
    d.mul_f64(0.5 + 0.5 * r.clamp(0.0, 1.0))
}

async fn run(
    cfg: MosaicCfg,
    store: Arc<ImageStore>,
    o: Opts,
    st: Shared,
    mut stop: watch::Receiver<bool>,
    env: Env,
) {
    let mut fails = 0u32;
    loop {
        set(&st, "connecting", false);
        let t0 = Instant::now();
        let end = tokio::select! {
            e = session(&cfg, &store, &o, &st, &env) => e,
            _ = stop.changed() => return,
        };
        let up = t0.elapsed();
        let delay = match end {
            End::Close(Some(code @ (4001 | 4003 | 4004 | 4008))) => {
                let (state, why) = match code {
                    4001 => ("auth_failed", "Mosaic refused the key (4001)"),
                    4003 => ("origin_refused", "Mosaic refused the origin (4003)"),
                    4004 => ("group_not_found", "Mosaic group not found (4004)"),
                    _ => ("group_full", "Mosaic group is full (4008)"),
                };
                fail(&st, why);
                set(&st, state, false);
                o.timing.long
            }
            other => {
                if let End::Err(e) = &other {
                    fail(&st, e.clone());
                } else if let End::Close(c) = &other {
                    fail(
                        &st,
                        c.map_or("connection closed".into(), |c| format!("closed ({c})")),
                    );
                }
                fails = if up >= o.timing.stable { 1 } else { fails + 1 };
                set(&st, "backoff", false);
                backoff(&o.timing, fails, rand01())
            }
        };
        tokio::select! {
            () = tokio::time::sleep(delay) => {}
            _ = stop.changed() => return,
        }
    }
}

fn ws_request(u: &Url, cfg: &MosaicCfg) -> Result<tungstenite::handshake::client::Request, String> {
    let host = if u.host.contains(':') {
        format!("[{}]", u.host)
    } else {
        u.host.clone()
    };
    let uri = format!(
        "{}://{host}:{}/ws/display/{}?endpoint={}",
        if u.tls { "wss" } else { "ws" },
        u.port,
        cfg.group_id,
        cfg.endpoint_id
    );
    let mut req = uri.into_client_request().map_err(|e| e.to_string())?;
    let v = format!("Bearer {}", cfg.api_key)
        .parse()
        .map_err(|_| "bad key".to_string())?;
    req.headers_mut().insert("Authorization", v);
    // Mosaic (or the proxy in front of it) refuses an upgrade without an Origin (HTTP 403),
    // as a browser display always sends one; send the server's own origin.
    let default_port = if u.tls { 443 } else { 80 };
    let origin = if u.port == default_port {
        format!("{}://{host}", if u.tls { "https" } else { "http" })
    } else {
        format!(
            "{}://{host}:{}",
            if u.tls { "https" } else { "http" },
            u.port
        )
    };
    let o = origin.parse().map_err(|_| "bad origin".to_string())?;
    req.headers_mut().insert("Origin", o);
    Ok(req)
}

/// The image URL with the size the unit wants: root-relative paths join the base; the query's
/// own `width`, `height` and `format` are replaced.
pub fn image_url(base: &Url, raw: &str) -> Option<String> {
    let abs = if raw.starts_with('/') && !raw.starts_with("//") {
        let host = if base.host.contains(':') {
            format!("[{}]", base.host)
        } else {
            base.host.clone()
        };
        format!(
            "{}://{host}:{}{raw}",
            if base.tls { "https" } else { "http" },
            base.port
        )
    } else if raw.starts_with("http://") || raw.starts_with("https://") {
        raw.to_string()
    } else {
        return None;
    };
    let (path, q) = abs.split_once('?').unwrap_or((&abs, ""));
    let keep: Vec<&str> = q
        .split('&')
        .filter(|kv| !kv.is_empty())
        .filter(|kv| {
            let k = kv.split('=').next().unwrap_or("");
            !matches!(
                k,
                "width" | "height" | "format" | "preserve_aspect" | "mode" | "pad_color"
            )
        })
        .collect();
    let mut out = format!("{path}?");
    for kv in keep {
        out.push_str(kv);
        out.push('&');
    }
    out.push_str(ASK);
    Some(out)
}

enum Done {
    Preload(String, Result<Option<Photo>, String>),
    /// Sequence number of the ASSIGN it answers.
    Assign(u64, Result<Option<Photo>, String>),
}

/// Treats `bytes` on a low-priority thread (a decode never delays the render loop).
async fn treat(bytes: Vec<u8>, o: crate::models::LwGallery) -> Result<Option<Photo>, String> {
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        nice_thread();
        let r =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| process_gallery(&bytes, o)))
                .unwrap_or_else(|_| Err("decoder panicked".into()));
        let _ = tx.send(r);
    });
    rx.await.map_err(|_| "decoder stopped".to_string())?
}

async fn load(
    f: Fetcher,
    url: String,
    o: crate::models::LwGallery,
) -> Result<Option<Photo>, String> {
    let bytes = f.fetch(&url).await.map_err(|e| e.to_string())?;
    treat(bytes, o).await
}

fn id_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.chars().take(128).collect(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

async fn send<S>(ws: &mut S, v: Value) -> Result<(), String>
where
    S: futures_util::Sink<Message, Error = tungstenite::Error> + Unpin,
{
    ws.send(Message::text(v.to_string()))
        .await
        .map_err(|e| e.to_string())
}

async fn session(
    cfg: &MosaicCfg,
    store: &Arc<ImageStore>,
    o: &Opts,
    st: &Shared,
    env: &Env,
) -> End {
    match session_inner(cfg, store, o, st, env).await {
        Ok(end) => end,
        Err(e) => End::Err(e),
    }
}

async fn session_inner(
    cfg: &MosaicCfg,
    store: &Arc<ImageStore>,
    o: &Opts,
    st: &Shared,
    env: &Env,
) -> Result<End, String> {
    let base = parse_url(&cfg.base_url).map_err(|e| format!("base_url: {e}"))?;
    let mut fetcher = Fetcher::new(&base.host, &cfg.allowed_hosts, Some(cfg.api_key.clone()));
    fetcher.allow_loopback = o.allow_loopback;
    fetcher.resolver = o.resolver.clone();
    fetcher.own = o.own.clone();
    let ip = fetcher
        .resolve(&base.host, base.port, base.tls)
        .await
        .map_err(|e| format!("mosaic address: {e}"))?;
    let tcp = tokio::time::timeout(Duration::from_secs(10), TcpStream::connect((ip, base.port)))
        .await
        .map_err(|_| "connect timed out".to_string())?
        .map_err(|_| "connect failed".to_string())?;
    let req = ws_request(&base, cfg)?;
    let wsc = WebSocketConfig::default()
        .max_message_size(Some(256 * 1024))
        .max_frame_size(Some(256 * 1024));
    let ctx = Ctx {
        cfg,
        store,
        o,
        st,
        env,
        base: &base,
        fetcher: &fetcher,
    };
    let hs_timeout = Duration::from_secs(10);
    if base.tls {
        let name = rustls::pki_types::ServerName::try_from(base.host.clone())
            .map_err(|_| "bad host name".to_string())?;
        let tls =
            tokio::time::timeout(hs_timeout, super::fetch::tls_connector().connect(name, tcp))
                .await
                .map_err(|_| "tls handshake timed out".to_string())?
                .map_err(|_| "tls handshake failed".to_string())?;
        let ws = tokio::time::timeout(hs_timeout, client_async_with_config(req, tls, Some(wsc)))
            .await
            .map_err(|_| "handshake timed out".to_string())?;
        talk(ws, &ctx).await
    } else {
        let ws = tokio::time::timeout(hs_timeout, client_async_with_config(req, tcp, Some(wsc)))
            .await
            .map_err(|_| "handshake timed out".to_string())?;
        talk(ws, &ctx).await
    }
}

struct Ctx<'a> {
    cfg: &'a MosaicCfg,
    store: &'a Arc<ImageStore>,
    o: &'a Opts,
    st: &'a Shared,
    env: &'a Env,
    base: &'a Url,
    fetcher: &'a Fetcher,
}

impl Ctx<'_> {
    /// Installs a photo unless the client was stopped or the store cleared since it started.
    fn install(&self, p: Photo) {
        if !self.env.stopped.load(Ordering::Relaxed) {
            self.store.install_gallery_at(self.env.epoch, p);
        }
    }
}

type Hs<S> =
    Result<(WebSocketStream<S>, tungstenite::handshake::client::Response), tungstenite::Error>;

async fn talk<S>(hs: Hs<S>, c: &Ctx<'_>) -> Result<End, String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut ws = match hs {
        Ok((w, _)) => w,
        Err(tungstenite::Error::Http(r)) => {
            let code = r.status().as_u16();
            return Ok(if matches!(code, 401 | 403) {
                End::Close(Some(4001))
            } else {
                End::Err(format!("handshake refused ({code})"))
            });
        }
        Err(_) => return Err("handshake failed".into()),
    };
    let _ = c.cfg;
    // ASSIGN results older than the last SWITCH install are stale.
    let mut counter = 0u64;
    let mut floor = 0u64;
    let mut last_rx = tokio::time::Instant::now();
    let (tx, mut rx) = mpsc::channel::<Done>(4);
    let mut tasks: JoinSet<()> = JoinSet::new();
    // The photo being fetched for the next SWITCH, and the one ready for it.
    let mut pending: Option<(String, AbortHandle)> = None;
    let mut staged: Option<(String, Option<Photo>)> = None;
    let mut assign: Option<AbortHandle> = None;
    let mut beat = tokio::time::interval(c.o.timing.heartbeat);
    beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    beat.tick().await;
    let spawn_load =
        |tasks: &mut JoinSet<()>,
         raw: &str,
         mk: Box<dyn FnOnce(Result<Option<Photo>, String>) -> Done + Send>| {
            let url = image_url(c.base, raw);
            let (f, o, tx) = (c.fetcher.clone(), c.store.gallery_opts(), tx.clone());
            tasks.spawn(async move {
                let r = match url {
                    Some(u) => load(f, u, o).await,
                    None => Err("bad image_url".into()),
                };
                let _ = tx.send(mk(r)).await;
            })
        };
    loop {
        tokio::select! {
            () = tokio::time::sleep_until(last_rx + c.o.timing.idle) => {
                return Err("no data from Mosaic".into());
            }
            Some(_) = tasks.join_next(), if !tasks.is_empty() => {}
            _ = beat.tick() => {
                send(&mut ws, json!({"type": "HEARTBEAT"})).await?;
                // The protocol-level Ping is answered by the server's stack, so a quiet but
                // healthy link keeps producing inbound frames (Pong) for the idle deadline.
                ws.send(Message::Ping(Vec::new().into())).await.map_err(|e| e.to_string())?;
            }
            Some(d) = rx.recv() => match d {
                Done::Preload(id, r) => {
                    if pending.as_ref().is_none_or(|p| p.0 != id) {
                        continue;
                    }
                    pending = None;
                    match r {
                        Ok(p) => {
                            staged = Some((id, p));
                            send(&mut ws, json!({"type": "PRELOAD_READY"})).await?;
                        }
                        Err(e) => {
                            fail(c.st, e.clone());
                            send(&mut ws, json!({"type": "IMAGE_LOAD_FAILED", "image_id": id, "error": e})).await?;
                        }
                    }
                }
                Done::Assign(seq, r) => match r {
                    Ok(p) => {
                        if let (true, Some(p)) = (seq > floor, p) {
                            c.install(p);
                        }
                    }
                    Err(e) => fail(c.st, e),
                },
            },
            m = ws.next() => {
                let Some(m) = m else { return Ok(End::Close(None)) };
                let m = m.map_err(|_| "connection error".to_string())?;
                last_rx = tokio::time::Instant::now();
                let text = match m {
                    Message::Text(t) => t,
                    Message::Close(f) => {
                        return Ok(End::Close(f.map(|f| u16::from(f.code))));
                    }
                    _ => continue,
                };
                let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
                match v["type"].as_str().unwrap_or("") {
                    "WELCOME" => {
                        set(c.st, "connected", true);
                        c.store.set_mosaic_kb(v["settings"]["ken_burns"].as_bool() == Some(true));
                    }
                    "SETTINGS_CHANGED" => {
                        if let Some(b) = v["settings"]["ken_burns"].as_bool() {
                            c.store.set_mosaic_kb(b);
                        }
                    }
                    "ASSIGN" => {
                        if let Some(a) = assign.take() { a.abort(); }
                        let raw = v["image_url"].as_str().unwrap_or("");
                        counter += 1;
                        let seq = counter;
                        assign = Some(spawn_load(&mut tasks, raw, Box::new(move |r| Done::Assign(seq, r))));
                    }
                    "NO_IMAGES" => fail(c.st, "the group has no images"),
                    "PRELOAD" => {
                        if let Some((_, a)) = pending.take() { a.abort(); }
                        staged = None;
                        let id = id_of(&v["image_id"]);
                        let raw = v["image_url"].as_str().unwrap_or("");
                        let i2 = id.clone();
                        let h = spawn_load(&mut tasks, raw, Box::new(move |r| Done::Preload(i2, r)));
                        pending = Some((id, h));
                    }
                    "SWITCH" => match staged.take() {
                        Some((_, p)) => {
                            // A skipped portrait, or a switch inside `min_hold_s`, leaves the last
                            // photo up; the switch still counts.
                            let hold = u64::from(c.store.gallery_opts().min_hold_s);
                            let held = hold > 0
                                && c.store
                                    .info(super::image::Slot::Gallery)
                                    .is_some_and(|i| i.age_s < hold);
                            if let (Some(p), false) = (p, held) {
                                c.install(p);
                            }
                            counter += 1;
                            floor = counter;
                            send(&mut ws, json!({"type": "SWITCH_COMPLETE"})).await?;
                        }
                        None => {
                            let id = pending.as_ref().map(|p| p.0.clone()).unwrap_or_default();
                            send(&mut ws, json!({"type": "IMAGE_LOAD_FAILED", "image_id": id, "error": "not ready"})).await?;
                        }
                    },
                    "DISCONNECT" => {
                        let why = v["reason"].as_str().unwrap_or("").chars().take(80).collect::<String>();
                        return Ok(End::Err(format!("disconnected by Mosaic {why}").trim().to_string()));
                    }
                    // NIGHT_MODE, ANNOUNCEMENT, CLEAR_ANNOUNCEMENT and unknown types.
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn upgrade_sends_the_server_origin() {
        let cfg = |b: &str| MosaicCfg {
            base_url: b.into(),
            group_id: "g".into(),
            endpoint_id: "e".into(),
            api_key: "sk_x".into(),
            allowed_hosts: vec![],
        };
        for (base, want) in [
            ("https://mosaic.invalid", "https://mosaic.invalid"),
            ("http://mosaic.invalid:8000", "http://mosaic.invalid:8000"),
            ("http://mosaic.invalid", "http://mosaic.invalid"),
        ] {
            let c = cfg(base);
            let r = ws_request(&parse_url(base).unwrap(), &c).unwrap();
            assert_eq!(r.headers()["Origin"], want);
        }
    }
    use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
    use tokio_tungstenite::tungstenite::protocol::CloseFrame;

    const KEY: &str = "sk_test_key";

    type Ws = WebSocketStream<TcpStream>;
    type Log = Arc<Mutex<Vec<String>>>;

    fn png() -> Vec<u8> {
        let img =
            image::RgbImage::from_fn(272, 136, |x, y| image::Rgb([(x % 256) as u8, y as u8, 80]));
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    fn portrait_png() -> Vec<u8> {
        let img =
            image::RgbImage::from_fn(136, 272, |x, y| image::Rgb([200, (y % 256) as u8, x as u8]));
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    }

    /// One listener serving the WebSocket (`/ws/display/...`, `script` per connection number)
    /// and the images (`/api/image/ok*` is a PNG, everything else 404). `log` gets the upgrade
    /// request line with its Authorization header and every image request line.
    async fn fake<F, Fut>(script: F) -> (u16, Log)
    where
        F: Fn(usize, Ws) -> Fut + Send + Sync + Clone + 'static,
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        let log: Log = Arc::default();
        let lg = log.clone();
        tokio::spawn(async move {
            let mut n = 0;
            loop {
                let Ok((mut s, _)) = l.accept().await else {
                    return;
                };
                let (lg, script) = (lg.clone(), script.clone());
                let conn = n;
                tokio::spawn(async move {
                    let mut b = vec![0u8; 4096];
                    let k = s.peek(&mut b).await.unwrap_or(0);
                    let head = String::from_utf8_lossy(&b[..k]).to_string();
                    let line = head.lines().next().unwrap_or("").to_string();
                    if line.contains("/ws/display/") {
                        let auth = head
                            .lines()
                            .find(|l| l.to_ascii_lowercase().starts_with("authorization:"))
                            .unwrap_or("")
                            .to_string();
                        lg.lock().unwrap().push(format!("{line} | {auth}"));
                        let ws = tokio_tungstenite::accept_async(s).await.unwrap();
                        script(conn, ws).await;
                    } else {
                        let _ = s.read(&mut b).await;
                        lg.lock().unwrap().push(line.clone());
                        if line.contains("slow") {
                            tokio::time::sleep(Duration::from_millis(500)).await;
                        }
                        let r = if line.contains("/api/image/ok")
                            || line.contains("/api/image/port")
                        {
                            let p = if line.contains("/api/image/port") {
                                portrait_png()
                            } else {
                                png()
                            };
                            let mut r = format!("HTTP/1.0 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\n\r\n", p.len()).into_bytes();
                            r.extend(p);
                            r
                        } else {
                            b"HTTP/1.0 404 Not Found\r\n\r\n".to_vec()
                        };
                        let _ = s.write_all(&r).await;
                    }
                });
                n += 1;
            }
        });
        (port, log)
    }

    fn start(port: u16, store: &Arc<ImageStore>) -> Mosaic {
        let cfg = MosaicCfg {
            base_url: format!("http://mosaic.invalid:{port}"),
            group_id: "grp1".into(),
            endpoint_id: "pi-matrix".into(),
            api_key: KEY.into(),
            allowed_hosts: vec![],
        };
        let resolver: Resolver = Arc::new(|_| vec![IpAddr::V4(Ipv4Addr::LOCALHOST)]);
        Mosaic::spawn(
            cfg,
            store.clone(),
            Opts {
                timing: Timing {
                    heartbeat: Duration::from_millis(120),
                    base: Duration::from_millis(40),
                    cap: Duration::from_millis(160),
                    long: Duration::from_millis(900),
                    stable: Duration::from_secs(30),
                    idle: Duration::from_millis(700),
                },
                allow_loopback: true,
                resolver: Some(resolver),
                on_status: None,
                own: Some(vec![]),
            },
        )
    }

    async fn recv(ws: &mut Ws) -> Value {
        loop {
            let m = tokio::time::timeout(Duration::from_secs(5), ws.next())
                .await
                .expect("client message")
                .expect("open")
                .expect("ok");
            if let Message::Text(t) = m {
                return serde_json::from_str(&t).unwrap();
            }
        }
    }

    /// Next client message that is not a heartbeat (those tick on their own under load).
    async fn recv_msg(ws: &mut Ws) -> Value {
        loop {
            let m = recv(ws).await;
            if m["type"] != "HEARTBEAT" {
                return m;
            }
        }
    }

    async fn tx(ws: &mut Ws, v: Value) {
        ws.send(Message::text(v.to_string())).await.unwrap();
    }

    async fn until(mut f: impl FnMut() -> bool) {
        for _ in 0..600 {
            if f() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("condition not reached");
    }

    #[tokio::test]
    async fn handshake_preload_switch_heartbeat_and_reconnect() {
        let (port, log) = fake(|n, mut ws| async move {
            tx(&mut ws, json!({"type": "WELCOME", "browser_id": "b", "group_id": "grp1"})).await;
            if n == 0 {
                tx(&mut ws, json!({"type": "NIGHT_MODE", "active": true})).await;
                tx(&mut ws, json!({"type": "SOMETHING_NEW"})).await;
                tx(&mut ws, json!({"type": "PRELOAD", "image_id": "a", "image_url": "/api/image/ok1.png?width=10&x=1&format=jpg&height=5", "switch_at": 1})).await;
                assert_eq!(recv_msg(&mut ws).await["type"], "PRELOAD_READY");
                tx(&mut ws, json!({"type": "SWITCH", "timestamp": 1, "cycle": 1})).await;
                assert_eq!(recv_msg(&mut ws).await["type"], "SWITCH_COMPLETE");
                assert_eq!(recv(&mut ws).await["type"], "HEARTBEAT");
                // A failed preload is reported; a switch without a staged image fails too.
                tx(&mut ws, json!({"type": "PRELOAD", "image_id": "b", "image_url": "/api/image/missing.png"})).await;
                let f = recv_msg(&mut ws).await;
                assert_eq!((f["type"].as_str(), f["image_id"].as_str()), (Some("IMAGE_LOAD_FAILED"), Some("b")));
                tx(&mut ws, json!({"type": "SWITCH"})).await;
                assert_eq!(recv_msg(&mut ws).await["type"], "IMAGE_LOAD_FAILED");
                let _ = ws.close(None).await;
            } else {
                // Second connection: ASSIGN installs at once.
                tx(&mut ws, json!({"type": "ASSIGN", "image_id": "c", "image_url": "/api/image/ok2.png", "cycle": 2})).await;
                tokio::time::sleep(Duration::from_millis(600)).await;
            }
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let m = start(port, &store);
        until(|| store.get(super::super::image::Slot::Gallery).is_some()).await;
        let rev1 = store.get(super::super::image::Slot::Gallery).unwrap().0;
        assert!(m.status().connected || m.status().state != "connecting");
        // Reconnects after the close and the ASSIGN replaces the photo.
        until(|| {
            store
                .get(super::super::image::Slot::Gallery)
                .is_some_and(|g| g.0 > rev1)
        })
        .await;
        let l = log.lock().unwrap().clone();
        let ws_lines: Vec<_> = l.iter().filter(|x| x.contains("/ws/display/")).collect();
        assert!(ws_lines.len() >= 2, "{l:?}");
        assert!(
            ws_lines[0].starts_with("GET /ws/display/grp1?endpoint=pi-matrix "),
            "{l:?}"
        );
        assert!(ws_lines[0].contains(&format!("Bearer {KEY}")), "{l:?}");
        // The key is in the header only, and the size is overridden.
        assert!(
            l.iter()
                .all(|x| !x.split(" | ").next().unwrap().contains(KEY)),
            "{l:?}"
        );
        let img = l.iter().find(|x| x.contains("ok1.png")).unwrap();
        assert!(img.contains("x=1&width=272&format=png"), "{img}");
        assert!(!img.contains("width=10") && !img.contains("jpg"), "{img}");
        assert!(!format!("{:?}", m.status()).contains(KEY));
    }

    #[tokio::test]
    async fn skipped_portrait_keeps_the_photo_and_still_completes_the_switch() {
        let (port, log) = fake(|_, mut ws| async move {
            for (id, url) in [
                ("a", "/api/image/ok1.png"),
                (
                    "b",
                    "/api/image/port1.png?height=9&mode=crop&preserve_aspect=false&pad_color=red",
                ),
            ] {
                tx(
                    &mut ws,
                    json!({"type": "PRELOAD", "image_id": id, "image_url": url}),
                )
                .await;
                assert_eq!(recv_msg(&mut ws).await["type"], "PRELOAD_READY");
                tx(&mut ws, json!({"type": "SWITCH"})).await;
                loop {
                    let m = recv(&mut ws).await;
                    if m["type"] != "HEARTBEAT" {
                        assert_eq!(m["type"], "SWITCH_COMPLETE", "{m}");
                        break;
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(400)).await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        store.set_gallery_opts(crate::models::LwGallery {
            portrait: crate::models::LwPortrait::Skip,
            ..Default::default()
        });
        let _m = start(port, &store);
        let g = super::super::image::Slot::Gallery;
        until(|| store.get(g).is_some()).await;
        let rev = store.get(g).unwrap().0;
        until(|| log.lock().unwrap().iter().any(|l| l.contains("port1"))).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(store.get(g).unwrap().0, rev);
        let l = log.lock().unwrap().clone();
        let req = l.iter().find(|x| x.contains("port1")).unwrap();
        assert!(req.contains("?width=272&format=png "), "{req}");
        assert!(
            !req.contains("height") && !req.contains("mode") && !req.contains("pad_color"),
            "{req}"
        );
    }

    #[tokio::test]
    async fn min_hold_keeps_the_photo_but_completes_the_switch_and_welcome_sets_ken_burns() {
        let (port, _) = fake(|_, mut ws| async move {
            tx(
                &mut ws,
                json!({"type": "WELCOME", "settings": {"ken_burns": true}}),
            )
            .await;
            for id in ["a", "b"] {
                tx(
                    &mut ws,
                    json!({"type": "PRELOAD", "image_id": id, "image_url": "/api/image/ok1.png"}),
                )
                .await;
                loop {
                    let m = recv(&mut ws).await;
                    if m["type"] != "HEARTBEAT" {
                        assert_eq!(m["type"], "PRELOAD_READY");
                        break;
                    }
                }
                tx(&mut ws, json!({"type": "SWITCH"})).await;
                loop {
                    let m = recv(&mut ws).await;
                    if m["type"] != "HEARTBEAT" {
                        assert_eq!(m["type"], "SWITCH_COMPLETE", "{m}");
                        break;
                    }
                }
            }
            tx(
                &mut ws,
                json!({"type": "SETTINGS_CHANGED", "settings": {"ken_burns": false}}),
            )
            .await;
            tokio::time::sleep(Duration::from_millis(400)).await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        store.set_gallery_opts(crate::models::LwGallery {
            min_hold_s: 3600,
            ..Default::default()
        });
        let _m = start(port, &store);
        let g = super::super::image::Slot::Gallery;
        until(|| store.mosaic_kb()).await;
        until(|| store.get(g).is_some()).await;
        let rev = store.get(g).unwrap().0;
        // The second switch completed (the fake asserts it) without replacing the photo.
        until(|| !store.mosaic_kb()).await;
        assert_eq!(store.get(g).unwrap().0, rev);
    }

    #[tokio::test]
    async fn portrait_is_installed_by_default_with_crop_fit() {
        let (port, _) = fake(|_, mut ws| async move {
            tx(
                &mut ws,
                json!({"type": "ASSIGN", "image_id": "p", "image_url": "/api/image/port2.png"}),
            )
            .await;
            tokio::time::sleep(Duration::from_millis(500)).await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let _m = start(port, &store);
        until(|| store.get(super::super::image::Slot::Gallery).is_some()).await;
    }

    #[tokio::test]
    async fn auth_close_backs_off_long_and_reports() {
        let (port, log) = fake(|_, mut ws| async move {
            let _ = ws
                .close(Some(CloseFrame {
                    code: CloseCode::Library(4001),
                    reason: "auth".into(),
                }))
                .await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let m = start(port, &store);
        until(|| m.status().state == "auth_failed").await;
        assert!(!m.status().connected);
        assert!(m.status().last_error.unwrap().contains("4001"));
        // Long backoff (900 ms here): no second attempt for a while.
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert_eq!(
            log.lock()
                .unwrap()
                .iter()
                .filter(|x| x.contains("/ws/"))
                .count(),
            1
        );
        until(|| log.lock().unwrap().len() >= 2).await;
    }

    #[tokio::test]
    async fn silent_link_reconnects() {
        let (port, log) = fake(|_, mut ws| async move {
            tx(&mut ws, json!({"type": "WELCOME"})).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let _m = start(port, &store);
        until(|| {
            log.lock()
                .unwrap()
                .iter()
                .filter(|x| x.contains("/ws/"))
                .count()
                >= 2
        })
        .await;
    }

    #[tokio::test]
    async fn quiet_link_with_pongs_stays_up_and_without_them_reconnects() {
        // The server says nothing for 3x the idle deadline but its stack answers Pings (it reads).
        let (port, log) = fake(|_, mut ws| async move {
            tx(&mut ws, json!({"type": "WELCOME"})).await;
            let _ = tokio::time::timeout(Duration::from_millis(2200), async {
                while ws.next().await.is_some() {}
            })
            .await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let _m = start(port, &store);
        tokio::time::sleep(Duration::from_millis(2100)).await;
        assert_eq!(
            log.lock()
                .unwrap()
                .iter()
                .filter(|x| x.contains("/ws/"))
                .count(),
            1
        );
        // A server that never reads sends no Pong: the deadline trips.
        let (port, log) = fake(|_, mut ws| async move {
            tx(&mut ws, json!({"type": "WELCOME"})).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
        })
        .await;
        let _m2 = start(port, &store);
        until(|| {
            log.lock()
                .unwrap()
                .iter()
                .filter(|x| x.contains("/ws/"))
                .count()
                >= 2
        })
        .await;
    }

    #[tokio::test]
    async fn stale_assign_never_replaces_a_switched_photo() {
        let (port, _) = fake(|_, mut ws| async move {
            tx(
                &mut ws,
                json!({"type": "ASSIGN", "image_id": "s", "image_url": "/api/image/ok_slow.png"}),
            )
            .await;
            tx(
                &mut ws,
                json!({"type": "PRELOAD", "image_id": "a", "image_url": "/api/image/ok1.png"}),
            )
            .await;
            assert_eq!(recv_msg(&mut ws).await["type"], "PRELOAD_READY");
            tx(&mut ws, json!({"type": "SWITCH"})).await;
            assert_eq!(recv_msg(&mut ws).await["type"], "SWITCH_COMPLETE");
            for _ in 0..10 {
                tokio::time::sleep(Duration::from_millis(200)).await;
                tx(&mut ws, json!({"type": "NIGHT_MODE"})).await;
            }
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let _m = start(port, &store);
        let g = super::super::image::Slot::Gallery;
        until(|| store.get(g).is_some()).await;
        let rev = store.get(g).unwrap().0;
        // The slow ASSIGN finishes after the SWITCH and is dropped.
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert_eq!(store.get(g).unwrap().0, rev);
    }

    #[tokio::test]
    async fn photos_arriving_after_a_clear_are_dropped() {
        let (port, log) = fake(|_, mut ws| async move {
            tokio::time::sleep(Duration::from_millis(300)).await;
            tx(
                &mut ws,
                json!({"type": "ASSIGN", "image_id": "c", "image_url": "/api/image/ok2.png"}),
            )
            .await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        })
        .await;
        let store = Arc::new(ImageStore::default());
        let _m = start(port, &store);
        until(|| !log.lock().unwrap().is_empty()).await;
        store.clear();
        tokio::time::sleep(Duration::from_millis(1000)).await;
        assert!(store.get(super::super::image::Slot::Gallery).is_none());
    }

    #[test]
    fn backoff_is_exponential_jittered_and_capped() {
        let t = Timing::default();
        assert_eq!(backoff(&t, 1, 1.0), Duration::from_secs(1));
        assert_eq!(backoff(&t, 3, 1.0), Duration::from_secs(4));
        assert_eq!(backoff(&t, 3, 0.0), Duration::from_secs(2));
        for n in 1..40 {
            assert!(backoff(&t, n, 1.0) <= t.cap);
        }
        assert_eq!(backoff(&t, 99, 1.0), t.cap);
    }

    #[test]
    fn image_urls() {
        let b = parse_url("https://mosaic.invalid").unwrap();
        assert_eq!(
            image_url(&b, "/api/image/a.png?width=1&k=v").unwrap(),
            "https://mosaic.invalid:443/api/image/a.png?k=v&width=272&format=png"
        );
        assert_eq!(image_url(&b, "rel/x").as_deref(), None);
        assert_eq!(image_url(&b, "//evil.invalid/x"), None);
        assert!(image_url(&b, "https://cdn.invalid/p.png")
            .unwrap()
            .contains("cdn.invalid"));
    }

    #[test]
    fn debug_output_hides_the_key() {
        let cfg = MosaicCfg {
            base_url: "http://mosaic.invalid".into(),
            group_id: "g".into(),
            endpoint_id: "e".into(),
            api_key: KEY.into(),
            allowed_hosts: vec![],
        };
        assert!(!format!("{cfg:?}").contains(KEY));
        let m = LwMosaic {
            api_key: KEY.into(),
            ..LwMosaic::default()
        };
        assert!(!format!("{m:?}").contains(KEY));
    }
}
