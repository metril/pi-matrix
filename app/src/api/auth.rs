use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{Content, FieldError, Rgb};
use crate::settings::write_json_atomic_mode;
use axum::extract::{Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use axum::Json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use subtle::ConstantTimeEq;
use utoipa::ToSchema;

const FILE: &str = "tokens.json";
const CODE_TTL: Duration = Duration::from_secs(120);
const MAX_WRONG: u32 = 5;
const MAX_STARTS: usize = 5;
const START_WINDOW: Duration = Duration::from_secs(60);
const WRONG_BUDGET: usize = 20;
const WRONG_WINDOW: Duration = Duration::from_secs(3600);

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize, Deserialize, Clone)]
struct TokenEntry {
    name: String,
    sha256_hex: String,
    created_unix: u64,
}

pub(crate) struct Tokens {
    dir: PathBuf,
    list: Mutex<Vec<TokenEntry>>,
}

fn sha_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

pub(super) fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("system randomness");
    b
}

impl Tokens {
    pub fn load(dir: &Path) -> Tokens {
        let path = dir.join(FILE);
        let list = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
                eprintln!("tokens: invalid {}, moving to .bad", path.display());
                if let Err(e) = std::fs::rename(&path, dir.join("tokens.json.bad")) {
                    eprintln!("tokens: cannot move bad file: {e}");
                }
                Vec::new()
            }),
            Err(_) => Vec::new(),
        };
        Tokens {
            dir: dir.to_path_buf(),
            list: Mutex::new(list),
        }
    }

    pub(super) fn valid(&self, token: &str) -> bool {
        let h = sha_hex(token);
        let mut ok = 0u8;
        for t in lock(&self.list).iter() {
            ok |= t.sha256_hex.as_bytes().ct_eq(h.as_bytes()).unwrap_u8();
        }
        ok == 1
    }

    /// Remove and persist the entry for `token`. False if there was none.
    fn revoke(&self, token: &str) -> std::io::Result<bool> {
        let h = sha_hex(token);
        let mut l = lock(&self.list);
        let next: Vec<TokenEntry> = l.iter().filter(|t| t.sha256_hex != h).cloned().collect();
        if next.len() == l.len() {
            return Ok(false);
        }
        write_json_atomic_mode(&self.dir, FILE, &next, 0o600)?;
        *l = next;
        Ok(true)
    }

    /// Create, persist and return a new token.
    fn issue(&self, name: &str) -> std::io::Result<String> {
        let token = hex::encode(random_bytes::<32>());
        let mut l = lock(&self.list);
        let mut next = l.clone();
        next.push(TokenEntry {
            name: name.into(),
            sha256_hex: sha_hex(&token),
            created_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
        });
        write_json_atomic_mode(&self.dir, FILE, &next, 0o600)?;
        *l = next;
        Ok(token)
    }
}

#[derive(Default)]
struct PairState {
    code: Option<(String, Instant)>,
    wrong: u32,
    starts: VecDeque<Instant>,
    /// Wrong guesses over the last hour; never reset by `/pair/start`.
    wrongs: VecDeque<Instant>,
}

#[derive(Default)]
pub(crate) struct Pairing(Mutex<PairState>);

impl Pairing {
    /// Runs `f` with the pairing lock held, telling it whether a pairing code is live.
    /// Holding the lock keeps `pair_start` from interleaving with `f`.
    pub(crate) fn with_live<R>(&self, f: impl FnOnce(bool) -> R) -> R {
        let p = lock(&self.0);
        let live = matches!(&p.code, Some((_, until)) if Instant::now() < *until);
        f(live)
    }
}

fn bearer_of(req: &Request) -> Option<String> {
    req.headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, t)| t.trim().to_owned())
}

/// Bearer check for protected routes. `/events` also accepts `?token=`.
pub(crate) async fn require(State(c): State<Shared>, req: Request, next: Next) -> Response {
    let token = bearer_of(&req).or_else(|| {
        if !req.uri().path().ends_with("/events") {
            return None;
        }
        req.uri()
            .query()?
            .split('&')
            .find_map(|kv| kv.strip_prefix("token=").map(str::to_owned))
    });
    match token {
        Some(t) if c.tokens.valid(&t) => next.run(req).await,
        _ => {
            axum::response::IntoResponse::into_response(ApiError::Status(StatusCode::UNAUTHORIZED))
        }
    }
}

/// Revoke the bearer token used for this request. Other tokens are unaffected.
#[utoipa::path(delete, path = "/auth/token", tag = "pairing", security(("bearer" = [])),
    responses((status = 204, description = "Token revoked"), (status = 401, body = ErrorBody),
        (status = 500, body = ErrorBody)))]
pub async fn revoke_token(State(c): State<Shared>, req: Request) -> Result<StatusCode, ApiError> {
    let Some(t) = bearer_of(&req) else {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED));
    };
    match tokio::task::spawn_blocking(move || c.tokens.revoke(&t)).await {
        Ok(Ok(true)) => Ok(StatusCode::NO_CONTENT),
        Ok(Ok(false)) => Err(ApiError::Status(StatusCode::UNAUTHORIZED)),
        Ok(Err(e)) => Err(ApiError::Server(format!("cannot store tokens: {e}"))),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

/// Show a 6-digit pairing code on the panels for 120 s. A live code is never replaced:
/// a new one is possible only after it expired, was used or was cancelled.
#[utoipa::path(post, path = "/pair/start", tag = "pairing",
    responses((status = 204, description = "Code is shown on the panels"),
        (status = 409, body = ErrorBody, description = "A code is already live"),
        (status = 429, body = ErrorBody, description = "More than 5 starts in a minute, or the wrong-code budget is used up")))]
pub async fn pair_start(State(c): State<Shared>) -> Result<StatusCode, ApiError> {
    {
        let mut p = lock(&c.pairing.0);
        let now = Instant::now();
        while p.wrongs.front().is_some_and(|t| now - *t >= WRONG_WINDOW) {
            p.wrongs.pop_front();
        }
        if p.wrongs.len() >= WRONG_BUDGET {
            return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
        }
        if matches!(&p.code, Some((_, until)) if now < *until) {
            return Err(ApiError::Status(StatusCode::CONFLICT));
        }
        while p.starts.front().is_some_and(|t| now - *t >= START_WINDOW) {
            p.starts.pop_front();
        }
        if p.starts.len() >= MAX_STARTS {
            return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
        }
        p.starts.push_back(now);
        let n = u32::from_le_bytes(random_bytes::<4>()) % 1_000_000;
        let code = format!("{n:06}");
        p.code = Some((code.clone(), now + CODE_TTL));
        p.wrong = 0;
        c.state.set_panel_override(
            Content::Text {
                text: format!("PAIR {code}"),
                color: Rgb {
                    r: 255,
                    g: 255,
                    b: 255,
                },
            },
            CODE_TTL,
        );
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub struct PairRequest {
    pub code: String,
    /// Label for the client, 1-64 characters
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct PairResponse {
    /// 64 hex characters; send as `Authorization: Bearer <token>`
    pub token: String,
}

/// Exchange the code on the panel for a bearer token. The code is single use;
/// 5 wrong attempts cancel it.
#[utoipa::path(post, path = "/pair", tag = "pairing", request_body = PairRequest,
    responses((status = 200, body = PairResponse),
        (status = 403, body = ErrorBody, description = "Wrong, expired or cancelled code"),
        (status = 429, body = ErrorBody, description = "20 wrong codes in the last hour; the current code is cancelled"),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn pair(
    State(c): State<Shared>,
    Body(r): Body<PairRequest>,
) -> Result<Json<PairResponse>, ApiError> {
    let name = r.name.trim();
    if name.is_empty() || name.chars().count() > 64 {
        return Err(ApiError::Field(FieldError::new("name", "1-64 characters")));
    }
    {
        let mut p = lock(&c.pairing.0);
        let now = Instant::now();
        while p.wrongs.front().is_some_and(|t| now - *t >= WRONG_WINDOW) {
            p.wrongs.pop_front();
        }
        if p.wrongs.len() >= WRONG_BUDGET {
            p.code = None;
            c.state.clear_panel_override();
            return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
        }
        let live = match &p.code {
            Some((code, until)) if Instant::now() < *until => Some(code.clone()),
            _ => None,
        };
        let Some(code) = live else {
            p.code = None;
            c.state.clear_panel_override();
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        };
        if !bool::from(code.as_bytes().ct_eq(r.code.as_bytes())) {
            p.wrong += 1;
            p.wrongs.push_back(now);
            if p.wrong >= MAX_WRONG || p.wrongs.len() >= WRONG_BUDGET {
                p.code = None;
                c.state.clear_panel_override();
            }
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        }
        p.code = None;
        c.state.clear_panel_override();
    }
    let (c2, name) = (c.clone(), name.to_string());
    match tokio::task::spawn_blocking(move || c2.tokens.issue(&name)).await {
        Ok(Ok(token)) => Ok(Json(PairResponse { token })),
        Ok(Err(e)) => Err(ApiError::Server(format!("cannot store token: {e}"))),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}
