use super::{ApiError, Body, ErrorBody, Shared};
use crate::models::{Content, FieldError, Rgb};
use crate::settings::write_json_atomic_mode;
use axum::extract::connect_info::Connected;
use axum::extract::{ConnectInfo, RawQuery, Request, State};
use axum::http::{header, HeaderMap, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::Response;
use axum::serve::IncomingStream;
use axum::Json;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::net::IpAddr;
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
    /// Last use by token id, kept in memory only (no flash writes per request).
    used: Mutex<std::collections::HashMap<String, u64>>,
}

/// A paired client as listed by `GET /auth/tokens`. Never carries the token or its hash.
#[derive(Serialize, ToSchema)]
pub struct TokenInfo {
    /// Stable handle for `DELETE /auth/tokens/{id}`.
    pub id: String,
    pub name: String,
    pub created_unix: u64,
    /// Last request with this token since the app started, if any.
    pub last_used_unix: Option<u64>,
}

/// Id derived from the stored hash through another hash, so it reveals nothing usable.
fn token_id(sha256_hex: &str) -> String {
    hex::encode(&Sha256::digest(format!("pi-matrix-token-id:{sha256_hex}").as_bytes())[..8])
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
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
            used: Mutex::default(),
        }
    }

    pub(super) fn valid(&self, token: &str) -> bool {
        let h = sha_hex(token);
        let mut ok = 0u8;
        let mut hit = None;
        for t in lock(&self.list).iter() {
            let m = t.sha256_hex.as_bytes().ct_eq(h.as_bytes()).unwrap_u8();
            if m == 1 {
                hit = Some(token_id(&t.sha256_hex));
            }
            ok |= m;
        }
        if let Some(id) = hit {
            lock(&self.used).insert(id, now_unix());
        }
        ok == 1
    }

    pub(super) fn infos(&self) -> Vec<TokenInfo> {
        let used = lock(&self.used);
        lock(&self.list)
            .iter()
            .map(|t| {
                let id = token_id(&t.sha256_hex);
                TokenInfo {
                    last_used_unix: used.get(&id).copied(),
                    id,
                    name: t.name.clone(),
                    created_unix: t.created_unix,
                }
            })
            .collect()
    }

    /// Remove the token with this id. False if there is none.
    fn revoke_id(&self, id: &str) -> std::io::Result<bool> {
        let mut l = lock(&self.list);
        let next: Vec<TokenEntry> = l
            .iter()
            .filter(|t| token_id(&t.sha256_hex) != id)
            .cloned()
            .collect();
        if next.len() == l.len() {
            return Ok(false);
        }
        write_json_atomic_mode(&self.dir, FILE, &next, 0o600)?;
        *l = next;
        Ok(true)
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
            created_unix: now_unix(),
        });
        write_json_atomic_mode(&self.dir, FILE, &next, 0o600)?;
        *l = next;
        Ok(token)
    }
}

/// Challenge answers allowed per `START_WINDOW`.
const MAX_CHALLENGES: usize = 30;
/// Challenge answers allowed per `START_WINDOW` across all clients together.
const MAX_CHALLENGES_ALL: usize = 300;

#[derive(Default)]
struct PairState {
    challenges: VecDeque<Instant>,
    challenges_ip: std::collections::HashMap<IpAddr, VecDeque<Instant>>,
    code: Option<(String, Instant)>,
    wrong: u32,
    starts: VecDeque<Instant>,
    /// Wrong guesses over the last hour per client address; never reset by `/pair/start`.
    /// One host burning its budget does not block the others.
    wrongs: std::collections::HashMap<IpAddr, VecDeque<Instant>>,
}

/// Wrong guesses allowed per hour across all hosts together (brute force from many addresses).
const WRONG_BUDGET_ALL: usize = 200;

impl PairState {
    fn trim(&mut self, now: Instant) {
        self.wrongs.retain(|_, q| {
            while q.front().is_some_and(|t| now - *t >= WRONG_WINDOW) {
                q.pop_front();
            }
            !q.is_empty()
        });
    }

    /// This host, or everyone together, has used up the wrong-code budget.
    fn exhausted(&self, ip: IpAddr) -> bool {
        self.wrongs
            .get(&ip)
            .is_some_and(|q| q.len() >= WRONG_BUDGET)
            || self.wrongs.values().map(VecDeque::len).sum::<usize>() >= WRONG_BUDGET_ALL
    }
}

#[derive(Default)]
pub(crate) struct Pairing(Mutex<PairState>);

impl Pairing {
    /// Check `code` against the live pairing code (shown on the panel) for a request from
    /// `ip`. A right code is consumed; a wrong one counts against `ip` and the code
    /// (5 wrong cancel it). Used by `/pair` and by actions that need physical presence.
    pub(crate) fn consume(
        &self,
        state: &crate::state::AppState,
        code: &str,
        ip: IpAddr,
    ) -> Result<(), ApiError> {
        let mut p = lock(&self.0);
        let now = Instant::now();
        p.trim(now);
        if p.exhausted(ip) {
            p.code = None;
            state.clear_panel_override();
            return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
        }
        let live = match &p.code {
            Some((c, until)) if now < *until => Some(c.clone()),
            _ => None,
        };
        let Some(live) = live else {
            p.code = None;
            state.clear_panel_override();
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        };
        if !bool::from(live.as_bytes().ct_eq(code.as_bytes())) {
            p.wrong += 1;
            p.wrongs.entry(ip).or_default().push_back(now);
            if p.wrong >= MAX_WRONG || p.exhausted(ip) {
                p.code = None;
                state.clear_panel_override();
            }
            return Err(ApiError::Status(StatusCode::FORBIDDEN));
        }
        p.code = None;
        state.clear_panel_override();
        Ok(())
    }

    /// Runs `f` with the pairing lock held, telling it whether a pairing code is live.
    /// Holding the lock keeps `pair_start` from interleaving with `f`.
    pub(crate) fn with_live<R>(&self, f: impl FnOnce(bool) -> R) -> R {
        let p = lock(&self.0);
        let live = matches!(&p.code, Some((_, until)) if Instant::now() < *until);
        f(live)
    }
}

pub(super) fn bearer_in(h: &HeaderMap) -> Option<String> {
    h.get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, t)| t.trim().to_owned())
}

/// The bearer token of a request; `/events` also accepts `?token=`.
pub(super) fn token_of(h: &HeaderMap, uri: &Uri) -> Option<String> {
    bearer_in(h).or_else(|| {
        if !uri.path().ends_with("/events") {
            return None;
        }
        uri.query()?
            .split('&')
            .find_map(|kv| kv.strip_prefix("token=").map(str::to_owned))
    })
}

/// Bearer check for protected routes. `/events` also accepts `?token=`.
pub(crate) async fn require(State(c): State<Shared>, req: Request, next: Next) -> Response {
    match token_of(req.headers(), req.uri()) {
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
    let Some(t) = bearer_in(req.headers()) else {
        return Err(ApiError::Status(StatusCode::UNAUTHORIZED));
    };
    let c2 = c.clone();
    match tokio::task::spawn_blocking(move || c2.tokens.revoke(&t)).await {
        Ok(Ok(true)) => {
            // Wake the live event sockets; each one closes if its own token is gone.
            let _ = c.revoked.send(());
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(Ok(false)) => Err(ApiError::Status(StatusCode::UNAUTHORIZED)),
        Ok(Err(e)) => Err(ApiError::Server(format!("cannot store tokens: {e}"))),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

/// List the paired clients (never the tokens themselves).
#[utoipa::path(get, path = "/auth/tokens", tag = "pairing", security(("bearer" = [])),
    responses((status = 200, body = Vec<TokenInfo>), (status = 401, body = ErrorBody)))]
pub async fn list_tokens(State(c): State<Shared>) -> Json<Vec<TokenInfo>> {
    Json(c.tokens.infos())
}

/// Revoke one paired client by id (any token may revoke any other; its event sockets close).
#[utoipa::path(delete, path = "/auth/tokens/{id}", tag = "pairing", security(("bearer" = [])),
    params(("id" = String, Path, description = "Id from `GET /auth/tokens`")),
    responses((status = 204, description = "Token revoked"), (status = 401, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 500, body = ErrorBody)))]
pub async fn delete_token(
    State(c): State<Shared>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<StatusCode, ApiError> {
    let c2 = c.clone();
    match tokio::task::spawn_blocking(move || c2.tokens.revoke_id(&id)).await {
        Ok(Ok(true)) => {
            let _ = c.revoked.send(());
            Ok(StatusCode::NO_CONTENT)
        }
        Ok(Ok(false)) => Err(ApiError::Status(StatusCode::NOT_FOUND)),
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
pub async fn pair_start(
    State(c): State<Shared>,
    ConnectInfo(addr): ConnectInfo<LocalAddr>,
) -> Result<StatusCode, ApiError> {
    {
        let mut p = lock(&c.pairing.0);
        let now = Instant::now();
        p.trim(now);
        if p.exhausted(addr.1.ip()) {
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
        (status = 429, body = ErrorBody, description = "20 wrong codes from this address in the last hour; the current code is cancelled"),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn pair(
    State(c): State<Shared>,
    ConnectInfo(addr): ConnectInfo<LocalAddr>,
    Body(r): Body<PairRequest>,
) -> Result<Json<PairResponse>, ApiError> {
    let name = r.name.trim();
    if name.is_empty() || name.chars().count() > 64 {
        return Err(ApiError::Field(FieldError::new("name", "1-64 characters")));
    }
    c.pairing.consume(&c.state, &r.code, addr.1.ip())?;
    let (c2, name) = (c.clone(), name.to_string());
    match tokio::task::spawn_blocking(move || c2.tokens.issue(&name)).await {
        Ok(Ok(token)) => Ok(Json(PairResponse { token })),
        Ok(Err(e)) => Err(ApiError::Server(format!("cannot store token: {e}"))),
        Err(e) => Err(ApiError::Server(e.to_string())),
    }
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    let mut k = [0u8; 64];
    if key.len() > 64 {
        k[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        k[..key.len()].copy_from_slice(key);
    }
    let pad = |b: u8| k.map(|x| x ^ b);
    let mut inner = Sha256::new();
    inner.update(pad(0x36));
    inner.update(msg);
    let mut outer = Sha256::new();
    outer.update(pad(0x5c));
    outer.update(inner.finalize());
    outer.finalize().to_vec()
}

/// Local address (what the client actually reached) and peer address of a connection.
#[derive(Clone, Copy, Debug)]
pub struct LocalAddr(pub std::net::SocketAddr, pub std::net::SocketAddr);

impl Connected<IncomingStream<'_, tokio::net::TcpListener>> for LocalAddr {
    fn connect_info(s: IncomingStream<'_, tokio::net::TcpListener>) -> Self {
        let any = || ([0, 0, 0, 0], 0).into();
        LocalAddr(
            s.io().local_addr().unwrap_or_else(|_| any()),
            s.io().peer_addr().unwrap_or_else(|_| any()),
        )
    }
}

#[derive(Serialize, ToSchema)]
pub struct ChallengeResponse {
    pub unit_id: String,
    /// One proof per stored token: hex HMAC-SHA256 over
    /// `pi-matrix-challenge:<nonce>|<addr>`, keyed with the ASCII hex SHA-256 of that token.
    /// A client that holds a token finds its proof in the list without the token ever leaving
    /// it. `addr` binds the proof to the socket address the request arrived on, so a relay
    /// that forwards the challenge gets proofs for a different address.
    pub proofs: Vec<String>,
    /// `ip:port` the request was received on (`[ip]:port` for IPv6). For debugging.
    pub addr: String,
}

impl Tokens {
    fn proofs(&self, nonce: &str, addr: &str) -> Vec<String> {
        let msg = format!("pi-matrix-challenge:{nonce}|{addr}");
        lock(&self.list)
            .iter()
            .map(|t| hex::encode(hmac_sha256(t.sha256_hex.as_bytes(), msg.as_bytes())))
            .collect()
    }
}

/// Prove which tokens this unit holds, without revealing them. Lets a client that already
/// has a token confirm it is talking to the same unit (e.g. before following a new address).
#[utoipa::path(get, path = "/auth/challenge", tag = "pairing",
    params(("nonce" = String, Query, description = "32-128 hex characters")),
    responses((status = 200, body = ChallengeResponse), (status = 422, body = FieldError),
        (status = 429, body = ErrorBody, description = "More than 30 challenges in a minute from this address")))]
pub async fn challenge(
    State(c): State<Shared>,
    ConnectInfo(LocalAddr(local, peer)): ConnectInfo<LocalAddr>,
    RawQuery(q): RawQuery,
) -> Result<Json<ChallengeResponse>, ApiError> {
    let nonce = q
        .as_deref()
        .unwrap_or("")
        .split('&')
        .find_map(|kv| kv.strip_prefix("nonce="))
        .unwrap_or("");
    if !(32..=128).contains(&nonce.len()) || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::Field(FieldError::new(
            "nonce",
            "32-128 hex characters",
        )));
    }
    {
        let mut p = lock(&c.pairing.0);
        let now = Instant::now();
        while p
            .challenges
            .front()
            .is_some_and(|t| now - *t >= START_WINDOW)
        {
            p.challenges.pop_front();
        }
        p.challenges_ip.retain(|_, q| {
            while q.front().is_some_and(|t| now - *t >= START_WINDOW) {
                q.pop_front();
            }
            !q.is_empty()
        });
        let ip = peer.ip();
        if p.challenges.len() >= MAX_CHALLENGES_ALL
            || p.challenges_ip
                .get(&ip)
                .is_some_and(|q| q.len() >= MAX_CHALLENGES)
        {
            return Err(ApiError::Status(StatusCode::TOO_MANY_REQUESTS));
        }
        p.challenges.push_back(now);
        p.challenges_ip.entry(ip).or_default().push_back(now);
    }
    let addr = local.to_string();
    Ok(Json(ChallengeResponse {
        unit_id: c.cfg.unit_id.clone(),
        proofs: c.tokens.proofs(nonce, &addr),
        addr,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_matches_rfc4231_case2() {
        let m = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex::encode(m),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    /// Same vector as `test_challenge_proof_vector` in the Home Assistant tests.
    #[test]
    fn challenge_proof_vector() {
        let key = sha_hex(&"a".repeat(64));
        let msg = format!("pi-matrix-challenge:{}|192.0.2.7:8080", "ab".repeat(16));
        assert_eq!(
            hex::encode(hmac_sha256(key.as_bytes(), msg.as_bytes())),
            "d76967d6a8cc18ab7badb008975f8f0ec9b4f2aac40afd42af8d527b07883a80"
        );
    }
}
