//! First-run setup: the open setup endpoint and page, the setup screen watcher, captive
//! redirect and the SSH key routes. Secrets (code, psk, request body) are never logged.

use super::auth::LocalAddr;
use super::auth::{lock, random_bytes};
use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{Content, FieldError, Rgb};
use crate::system::{
    apply_setup, can_choose, network_status, read_setup_ap, set_network_priority, set_ssh_keys,
    ssh_status, validate_ssh_keys, NetPriority, NetworkStatus, SetupAp, SetupRequest, SshStatus,
    PRIORITY_OS,
};
use axum::body::Bytes;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;

const TICK: Duration = Duration::from_millis(500);
const SHOW: Duration = Duration::from_secs(10);
const APPLY_DELAY: Duration = Duration::from_millis(500);
const MAX_WRONG: u32 = 5;
const WRONG_BUDGET: usize = 20;
const WRONG_WINDOW: Duration = Duration::from_secs(3600);

#[derive(Default)]
struct SetupState {
    /// Some while the setup hotspot is up.
    code: Option<String>,
    wrong: u32,
    /// Wrong guesses over the last hour; survives code changes.
    wrongs: VecDeque<Instant>,
}

#[derive(Default)]
pub(crate) struct Setup(Mutex<SetupState>);

impl Setup {
    pub(crate) fn active(&self) -> bool {
        lock(&self.0).code.is_some()
    }
}

fn new_code() -> String {
    format!("{:06}", u32::from_le_bytes(random_bytes::<4>()) % 1_000_000)
}

/// Control characters would break the multi-line layout; replace them.
fn clean(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// One watcher step: follow `setup-ap.json` and keep the setup screen up.
pub(crate) fn tick(c: &Shared) {
    let ap = read_setup_ap(&c.cfg.os);
    match ap {
        Some(SetupAp { ssid, psk }) => {
            let code = {
                let mut s = lock(&c.setup.0);
                if s.code.is_none() {
                    s.code = Some(new_code());
                    s.wrong = 0;
                }
                s.code.clone().unwrap_or_default()
            };
            c.pairing.with_live(|live| {
                if !live {
                    c.state.set_panel_override(
                        Content::Text {
                            text: format!("WiFi {}\npw {}\ncode {code}", clean(&ssid), clean(&psk)),
                            color: Rgb {
                                r: 255,
                                g: 255,
                                b: 255,
                            },
                        },
                        SHOW,
                    );
                }
            });
        }
        None => {
            let was = lock(&c.setup.0).code.take().is_some();
            if was {
                // A live pairing code owns the panel; its own clear handles the rest.
                c.pairing.with_live(|live| {
                    if !live {
                        c.state.clear_panel_override();
                    }
                });
            }
        }
    }
}

/// Polls the setup hotspot file every 500 ms. Spawn it from inside the tokio runtime.
pub struct SetupWatcher(pub(crate) Shared);

impl SetupWatcher {
    pub fn spawn(self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut t = tokio::time::interval(TICK);
            t.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            let mut n = 0u32;
            loop {
                t.tick().await;
                let c = self.0.clone();
                n = n.wrapping_add(1);
                let _ = tokio::task::spawn_blocking(move || {
                    tick(&c);
                    // A self-signed certificate follows a changed hostname (every ~10 s).
                    if n.is_multiple_of(20) {
                        let (name, ips) = super::host::self_names(&c);
                        if let Err(e) = c.tls.ensure_hostname(&name, &ips) {
                            eprintln!("tls: cannot regenerate certificate: {e}");
                        }
                    }
                })
                .await;
            }
        })
    }
}

fn bearer(h: &HeaderMap) -> Option<&str> {
    let (scheme, t) = h
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .split_once(' ')?;
    scheme.eq_ignore_ascii_case("bearer").then_some(t.trim())
}

/// Token, or the live setup code while in setup mode.
fn authorize(c: &Shared, h: &HeaderMap, code: Option<&str>) -> Result<(), ApiError> {
    let has_bearer = bearer(h).is_some();
    if bearer(h).is_some_and(|t| c.tokens.valid(t)) {
        return Ok(());
    }
    // An invalid token without a code is not a code guess.
    if has_bearer && code.is_none() {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED));
    }
    let mut s = lock(&c.setup.0);
    let Some(live) = s.code.clone() else {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED));
    };
    let now = Instant::now();
    while s.wrongs.front().is_some_and(|t| now - *t >= WRONG_WINDOW) {
        s.wrongs.pop_front();
    }
    if s.wrongs.len() >= WRONG_BUDGET {
        return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
    }
    if code.is_some_and(|g| bool::from(live.as_bytes().ct_eq(g.as_bytes()))) {
        return Ok(());
    }
    s.wrong += 1;
    s.wrongs.push_back(now);
    if s.wrong >= MAX_WRONG {
        s.code = Some(new_code());
        s.wrong = 0;
    }
    Err(ApiError::Status(StatusCode::FORBIDDEN))
}

/// Apply Wi-Fi, country, hostname and time zone. Allowed with a bearer token, or with the
/// code shown on the panels while the setup hotspot is up. The change runs after the reply.
#[utoipa::path(post, path = "/setup", tag = "system", security(()), request_body = SetupRequest,
    responses((status = 202, description = "Accepted; applied in about half a second"),
        (status = 401, body = ErrorBody, description = "Not in setup mode and no valid token"),
        (status = 403, body = ErrorBody, description = "Wrong code; 5 wrong codes make a new one"),
        (status = 429, body = ErrorBody, description = "20 wrong codes in the last hour"),
        (status = 422, body = FieldError),
        (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn post_setup(
    State(c): State<Shared>,
    h: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let json = h
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(';')
                .next()
                .is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json"))
        });
    if !json {
        return Err(ApiError::Status(StatusCode::UNSUPPORTED_MEDIA_TYPE));
    }
    // Read only the code first: a right code with a bad body is a 422, not a wrong guess.
    let v: Result<serde_json::Value, _> = serde_json::from_slice(&body);
    let code = v
        .as_ref()
        .ok()
        .and_then(|v| v.get("code"))
        .and_then(|c| c.as_str())
        .map(str::to_owned);
    authorize(&c, &h, code.as_deref())?;
    let r: SetupRequest = v
        .and_then(serde_json::from_value)
        .map_err(|_| ApiError::Field(FieldError::new("body", "invalid JSON body")))?;
    r.validate(&c.cfg.os).map_err(ApiError::Field)?;
    need_helper(&c)?;
    {
        // The code is single use in effect: a fresh one follows every accepted request.
        let mut st = lock(&c.setup.0);
        if st.code.is_some() {
            st.code = Some(new_code());
            st.wrong = 0;
        }
    }
    let c2 = c.clone();
    tokio::spawn(async move {
        tokio::time::sleep(APPLY_DELAY).await;
        let res = tokio::task::spawn_blocking(move || {
            // One apply at a time: overlapping nmcli sequences would corrupt each other.
            let _g = lock(&c2.apply);
            apply_setup(&r, &c2.cfg.os, &*c2.cfg.ops)
        })
        .await;
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => eprintln!("setup: apply failed: {e}"),
            Err(_) => eprintln!("setup: apply task failed"),
        }
    });
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize, ToSchema)]
pub struct SshKeys {
    /// authorized_keys text, one key per line (at most 10)
    pub keys: String,
    /// The pairing code currently shown on the panels (`POST /pair/start`); proves physical
    /// presence. Single use.
    pub code: String,
}

/// 503 while the root helper cannot be reached; privileged operations never run any other way.
pub(super) fn need_helper(c: &Shared) -> Result<(), ApiError> {
    if c.cfg.ops.available() {
        Ok(())
    } else {
        Err(helper_down())
    }
}

fn helper_down() -> ApiError {
    ApiError::StatusMsg(StatusCode::SERVICE_UNAVAILABLE, "helper unavailable".into())
}

#[utoipa::path(put, path = "/system/ssh-key", tag = "system", security(("bearer" = [])),
    request_body = SshKeys,
    responses((status = 204), (status = 403, body = ErrorBody, description = "Wrong or expired code"),
        (status = 422, body = FieldError), (status = 429, body = ErrorBody),
        (status = 500, body = ErrorBody), (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn put_ssh_key(
    State(c): State<Shared>,
    ConnectInfo(addr): ConnectInfo<LocalAddr>,
    Body(k): Body<SshKeys>,
) -> Result<StatusCode, ApiError> {
    validate_ssh_keys(&k.keys).map_err(ApiError::Field)?;
    need_helper(&c)?;
    c.pairing.consume(&c.state, &k.code, addr.1.ip())?;
    ssh(c, Some(k.keys)).await
}

#[utoipa::path(delete, path = "/system/ssh-key", tag = "system", security(("bearer" = [])),
    responses((status = 204), (status = 500, body = ErrorBody), (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn delete_ssh_key(State(c): State<Shared>) -> Result<StatusCode, ApiError> {
    need_helper(&c)?;
    ssh(c, None).await
}

async fn ssh(c: Shared, keys: Option<String>) -> Result<StatusCode, ApiError> {
    match tokio::task::spawn_blocking(move || set_ssh_keys(keys.as_deref(), &c.cfg.os, &*c.cfg.ops))
        .await
    {
        Ok(Ok(())) => Ok(StatusCode::NO_CONTENT),
        Ok(Err(e)) if e.starts_with(crate::helper::UNAVAILABLE) => Err(helper_down()),
        Ok(Err(e)) => Err(ApiError::Server(e)),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

/// Captive portal detection: in setup mode, unknown non-API paths go to the setup page.
pub async fn fallback(State(c): State<Shared>, req: Request) -> Response {
    let p = req.uri().path();
    if c.setup.active() && p != "/api" && !p.starts_with("/api/") {
        (StatusCode::FOUND, [(header::LOCATION, "/setup")]).into_response()
    } else {
        ApiError::Status(StatusCode::NOT_FOUND).into_response()
    }
}

#[utoipa::path(get, path = "/system/ssh-key", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = SshStatus), (status = 500, body = ErrorBody),
        (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn get_ssh_key(State(c): State<Shared>) -> Result<Json<SshStatus>, ApiError> {
    need_helper(&c)?;
    match tokio::task::spawn_blocking(move || ssh_status(&c.cfg.os, &*c.cfg.ops)).await {
        Ok(Ok(s)) => Ok(Json(s)),
        Ok(Err(e)) if e.starts_with(crate::helper::UNAVAILABLE) => Err(helper_down()),
        Ok(Err(e)) => Err(ApiError::Server(e)),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

#[utoipa::path(get, path = "/system/network", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = NetworkStatus), (status = 500, body = ErrorBody)))]
pub async fn get_network(State(c): State<Shared>) -> Result<Json<NetworkStatus>, ApiError> {
    tokio::task::spawn_blocking(move || network_status(&c.cfg.os, &*c.cfg.ops))
        .await
        .map(Json)
        .map_err(|e| ApiError::Server(e.to_string()))
}

#[utoipa::path(put, path = "/system/network/primary", tag = "system", security(("bearer" = [])),
    request_body = NetPriority,
    responses((status = 204), (status = 409, body = ErrorBody, description = "OS too old"),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody),
        (status = 503, body = ErrorBody, description = "helper unavailable")))]
pub async fn put_network_primary(
    State(c): State<Shared>,
    Body(n): Body<NetPriority>,
) -> Result<StatusCode, ApiError> {
    need_helper(&c)?;
    if !can_choose(&c.cfg.os) {
        return Err(ApiError::StatusMsg(
            StatusCode::CONFLICT,
            format!("Needs OS {PRIORITY_OS}"),
        ));
    }
    let res = tokio::task::spawn_blocking(move || {
        // Not during a setup's nmcli sequence.
        let _g = lock(&c.apply);
        set_network_priority(&n, &c.cfg.os, &*c.cfg.ops)
    });
    match res.await {
        Ok(Ok(())) => Ok(StatusCode::NO_CONTENT),
        Ok(Err(e)) if e.starts_with(crate::helper::UNAVAILABLE) => Err(helper_down()),
        Ok(Err(e)) => Err(ApiError::Server(e)),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}
