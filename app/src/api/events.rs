use super::{ErrorBody, Shared};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const POLL: Duration = Duration::from_millis(500);

/// WebSocket stream of state changes. Each text frame is one `Event`
/// (see the `Event` schema); the first is always `full`. Authenticate with the
/// bearer header or, for browsers, a `token` query parameter.
#[utoipa::path(get, path = "/events", tag = "events", security(("bearer" = [])),
    responses((status = 101, description = "Switching protocols; text frames carry the Event schema (#/components/schemas/Event)"),
        (status = 401, body = ErrorBody)))]
pub async fn events(State(c): State<Shared>, ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(move |socket| run(socket, c))
}

async fn run(mut socket: WebSocket, c: Shared) {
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
                    if tx.blocking_send(json).is_err() {
                        break;
                    }
                }
                // Returning early means the subscription closed (fell behind).
                None if t.elapsed() < POLL / 2 => break,
                None => {}
            }
        }
    });
    loop {
        tokio::select! {
            out = rx.recv() => match out {
                Some(s) => if socket.send(Message::text(s)).await.is_err() { break },
                None => break,
            },
            inc = socket.recv() => match inc {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => break,
                Some(Ok(_)) => {}
            },
        }
    }
    stop.store(true, Relaxed);
    drop(rx);
    let _ = pump.await;
}
