use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{Content, FieldError, Rgb};
use crate::settings::write_json_atomic;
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

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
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

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("system randomness");
    b
}

impl Tokens {
    pub fn load(dir: &Path) -> Tokens {
        let list = std::fs::read(dir.join(FILE))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Tokens {
            dir: dir.to_path_buf(),
            list: Mutex::new(list),
        }
    }

    fn valid(&self, token: &str) -> bool {
        let h = sha_hex(token);
        let mut ok = 0u8;
        for t in lock(&self.list).iter() {
            ok |= t.sha256_hex.as_bytes().ct_eq(h.as_bytes()).unwrap_u8();
        }
        ok == 1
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
        write_json_atomic(&self.dir, FILE, &next)?;
        *l = next;
        Ok(token)
    }
}

#[derive(Default)]
struct PairState {
    code: Option<(String, Instant)>,
    wrong: u32,
    starts: VecDeque<Instant>,
}

#[derive(Default)]
pub(crate) struct Pairing(Mutex<PairState>);

/// Bearer check for protected routes. `/events` also accepts `?token=`.
pub(crate) async fn require(State(c): State<Shared>, req: Request, next: Next) -> Response {
    let bearer = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::to_owned);
    let token = bearer.or_else(|| {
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

/// Show a 6-digit pairing code on the panels for 120 s. Replaces any earlier code.
#[utoipa::path(post, path = "/pair/start", tag = "pairing",
    responses((status = 204, description = "Code is shown on the panels"),
        (status = 429, body = ErrorBody, description = "More than 5 starts in a minute")))]
pub async fn pair_start(State(c): State<Shared>) -> Result<StatusCode, ApiError> {
    let code = {
        let mut p = lock(&c.pairing.0);
        let now = Instant::now();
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
        code
    };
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
        let live = match &p.code {
            Some((code, until)) if Instant::now() < *until => Some(code.clone()),
            _ => None,
        };
        let Some(code) = live else {
            p.code = None;
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        };
        if !bool::from(code.as_bytes().ct_eq(r.code.as_bytes())) {
            p.wrong += 1;
            if p.wrong >= MAX_WRONG {
                p.code = None;
            }
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        }
        p.code = None;
    }
    let (c2, name) = (c.clone(), name.to_string());
    match tokio::task::spawn_blocking(move || c2.tokens.issue(&name)).await {
        Ok(Ok(token)) => Ok(Json(PairResponse { token })),
        Ok(Err(e)) => Err(ApiError::Server(format!("cannot store token: {e}"))),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}
