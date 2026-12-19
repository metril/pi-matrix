use super::{ApiError, ErrorBody, Shared};
use axum::extract::ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::Response;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};
use tokio::sync::broadcast::error::RecvError;

const MAX_SOCKETS: usize = 8;
/// Slots kept for clients that send the bearer header (Home Assistant, scripts); browsers
/// pass the token in the URL and may not take the last one.
const RESERVED: usize = 1;
const SEND_WITHIN: Duration = Duration::from_secs(10);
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
    let api_client = super::auth::bearer_in(&headers).is_some();
    let cap = if api_client {
        MAX_SOCKETS
    } else {
        MAX_SOCKETS - RESERVED
    };
    if c.ws_open.fetch_add(1, SeqCst) >= cap {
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
    let (first, mut rx) = c.state.subscribe_bus();
    if send(&mut socket, first.json()).await.is_err() {
        return;
    }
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
            out = rx.recv() => {
                let json = match out {
                    Ok(m) => m.json(),
                    // Fell behind: drop the stale backlog and start over from the full state.
                    Err(RecvError::Lagged(_)) => {
                        let (full, fresh) = c.state.subscribe_bus();
                        rx = fresh;
                        full.json()
                    }
                    Err(RecvError::Closed) => break,
                };
                if send(&mut socket, json).await.is_err() {
                    break;
                }
            }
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
}

/// A client that stops reading is dropped rather than waited for.
async fn send(socket: &mut WebSocket, json: Utf8Bytes) -> Result<(), ()> {
    match tokio::time::timeout(SEND_WITHIN, socket.send(Message::Text(json))).await {
        Ok(Ok(())) => Ok(()),
        _ => Err(()),
    }
}
