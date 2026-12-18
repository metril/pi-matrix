use super::{ApiError, ErrorBody, Shared};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const POLL: Duration = Duration::from_millis(500);
const MAX_SOCKETS: usize = 8;
const PING_EVERY: Duration = Duration::from_secs(30);
const PONG_WITHIN: Duration = Duration::from_secs(60);

/// WebSocket stream of state changes. Each text frame is one `Event`
/// (see the `Event` schema); the first is always `full`. Authenticate with the
/// bearer header or, for browsers, a `token` query parameter.
#[utoipa::path(get, path = "/events", tag = "events", security(("bearer" = [])),
    responses((status = 101, description = "Switching protocols; text frames carry the Event schema (#/components/schemas/Event)"),
        (status = 401, body = ErrorBody),
        (status = 503, body = ErrorBody, description = "Already 8 event sockets open")))]
pub async fn events(
    State(c): State<Shared>,
    headers: HeaderMap,
    uri: Uri,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    if c.ws_open.fetch_add(1, SeqCst) >= MAX_SOCKETS {
        c.ws_open.fetch_sub(1, SeqCst);
        return Err(ApiError::Status(StatusCode::SERVICE_UNAVAILABLE));
    }
    let slot = Slot(c.clone());
    let token = super::auth::token_of(&headers, &uri).unwrap_or_default();
    Ok(ws.on_upgrade(move |socket| run(socket, c, slot, token)))
}

/// Holds one of the `MAX_SOCKETS` slots until dropped.
struct Slot(Shared);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.ws_open.fetch_sub(1, SeqCst);
    }
}

async fn run(mut socket: WebSocket, c: Shared, _slot: Slot, token: String) {
    let mut revoked = c.revoked.subscribe();
    // A revoke between the auth check and the subscription above would be missed.
    if !c.tokens.valid(&token) {
        return;
    }
    let sub = c.state.subscribe();
    let (tx, mut rx) = mpsc::channel::<String>(16);
    let stop = Arc::new(AtomicBool::new(false));
    let stop2 = stop.clone();
    let pump = tokio::task::spawn_blocking(move || {
        while !stop2.load(Relaxed) && !tx.is_closed() {
            let t = Instant::now();
            match sub.recv_timeout(POLL) {
                Some(e) => {
                    let Ok(json) = serde_json::to_string(&e) else {
                        continue;
                    };
                    // A client that cannot keep up is dropped rather than waited for.
                    if tx.try_send(json).is_err() {
                        break;
                    }
                }
                // Returning early means the subscription closed (fell behind).
                None if t.elapsed() < POLL / 2 => break,
                None => {}
            }
        }
    });
    let mut ping = tokio::time::interval_at(tokio::time::Instant::now() + PING_EVERY, PING_EVERY);
    let mut last_pong = Instant::now();
    loop {
        tokio::select! {
            _ = ping.tick() => {
                if last_pong.elapsed() >= PONG_WITHIN
                    || socket.send(Message::Ping(Vec::new().into())).await.is_err()
                {
                    break;
                }
            }
            out = rx.recv() => match out {
                Some(s) => if socket.send(Message::text(s)).await.is_err() { break },
                None => break,
            },
            _ = revoked.recv() => {
                if !c.tokens.valid(&token) {
                    break;
                }
            }
            inc = socket.recv() => match inc {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                Some(Ok(Message::Pong(_))) => last_pong = Instant::now(),
                Some(Ok(_)) => {}
            },
        }
    }
    stop.store(true, Relaxed);
    drop(rx);
    let _ = pump.await;
}
