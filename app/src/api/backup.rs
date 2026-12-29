use super::{ApiError, ErrorBody, Shared};
use crate::backup::BackupError;
use crate::models::FieldError;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use std::io::{self, Write};
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

/// Largest restore upload: media has no count limit, so this bounds the staging space instead.
/// Larger uploads are refused before they fill the disk.
pub const MAX_RESTORE: u64 = 128 << 20;
const CHUNK: usize = 64 << 10;
const SEND_WITHIN: std::time::Duration = std::time::Duration::from_secs(30);
/// Upload staging lives inside the data dir, the only place the app may write.
pub const TMP_DIR: &str = "restore-tmp";

/// Remove leftovers of an interrupted restore.
pub fn sweep(data_dir: &std::path::Path) {
    let _ = std::fs::remove_dir_all(data_dir.join(TMP_DIR));
}

#[utoipa::path(get, path = "/system/backup", tag = "system", security(("bearer" = [])),
    responses((status = 200, content_type = "application/x-tar", body = Vec<u8>,
            description = "Streamed tar: manifest.json (settings, library, media list), then media/<id>.<png|gif>. Never tokens, Wi-Fi or SSH keys."),
        (status = 401, body = ErrorBody),
        (status = 429, body = ErrorBody, description = "Another backup or restore is running")))]
pub async fn get_backup(State(c): State<Shared>) -> Result<Response, ApiError> {
    let guard = c.backup.clone().try_lock_owned().map_err(|_| busy())?;
    let snap = {
        let c = c.clone();
        tokio::task::spawn_blocking(move || crate::backup::snapshot(&c.state))
            .await
            .map_err(|e| ApiError::Server(e.to_string()))?
    };
    let (tx, rx) = mpsc::channel::<io::Result<Bytes>>(4);
    tokio::task::spawn_blocking(move || {
        let _g = guard;
        let mut w = ChanWriter {
            tx: tx.clone(),
            buf: Vec::with_capacity(CHUNK),
        };
        if let Err(e) = snap.write_to(&mut w).and_then(|()| w.flush()) {
            // Ends the response abnormally so the client cannot mistake it for a whole backup.
            let _ = tx.blocking_send(Err(e));
        }
    });
    let body = Body::from_stream(futures_util::stream::unfold(rx, |mut rx| async move {
        rx.recv().await.map(|i| (i, rx))
    }));
    Ok((
        [
            (header::CONTENT_TYPE, "application/x-tar"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"pi-matrix-backup.tar\"",
            ),
        ],
        body,
    )
        .into_response())
}

/// Feeds the tar writer into the response body in `CHUNK`-sized pieces; stops when the client goes.
struct ChanWriter {
    tx: mpsc::Sender<io::Result<Bytes>>,
    buf: Vec<u8>,
}

impl Write for ChanWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(data);
        if self.buf.len() >= CHUNK {
            self.flush()?;
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() {
            return Ok(());
        }
        let chunk = Bytes::from(std::mem::replace(&mut self.buf, Vec::with_capacity(CHUNK)));
        // A client that stopped reading must not hold the backup lock forever.
        let send = self.tx.send(Ok(chunk));
        match tokio::runtime::Handle::current().block_on(tokio::time::timeout(SEND_WITHIN, send)) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) => Err(io::ErrorKind::BrokenPipe.into()),
            Err(_) => Err(io::ErrorKind::TimedOut.into()),
        }
    }
}

/// Deletes the staged upload when the request ends, however it ends.
struct Staged(PathBuf);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[utoipa::path(post, path = "/system/restore", tag = "system", security(("bearer" = [])),
    request_body(content = Vec<u8>, content_type = "application/x-tar",
        description = "A tar from GET /system/backup, or a legacy (format 1) JSON backup; at most 128 MiB"),
    responses((status = 204, description = "Replaced settings, library and media"),
        (status = 401, body = ErrorBody), (status = 413, body = ErrorBody, description = "Over 128 MiB, or the restored media exceed the 128 MiB cap"),
        (status = 422, body = FieldError, description = "Nothing was changed"),
        (status = 429, body = ErrorBody, description = "Another backup or restore is running"),
        (status = 500, body = ErrorBody),
        (status = 507, body = ErrorBody, description = "Does not fit the quotas")))]
pub async fn restore(
    State(c): State<Shared>,
    headers: HeaderMap,
    body: Body,
) -> Result<StatusCode, ApiError> {
    let guard = c.backup.clone().try_lock_owned().map_err(|_| busy())?;
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    if declared.is_some_and(|n| n > MAX_RESTORE) {
        return Err(ApiError::TooLarge);
    }
    let reserve_ok = |n: u64| {
        crate::media::free_space(&c.cfg.data_dir)
            .is_none_or(|f| f >= n.saturating_add(crate::media::SPACE_RESERVE))
    };
    if !reserve_ok(declared.unwrap_or(0)) {
        return Err(ApiError::Full);
    }
    let dir = c.cfg.data_dir.join(TMP_DIR);
    // Holding the lock means nothing else is using the directory.
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| ApiError::Server(e.to_string()))?;
    let path = dir.join("upload");
    let staged = Staged(path.clone());
    let mut f = tokio::fs::File::create(&path)
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?;
    let mut total = 0u64;
    let mut stream = body.into_data_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| ApiError::Field(FieldError::new("body", &e.to_string())))?;
        total += chunk.len() as u64;
        if total > MAX_RESTORE {
            return Err(ApiError::TooLarge);
        }
        if !reserve_ok(chunk.len() as u64) {
            return Err(ApiError::Full);
        }
        f.write_all(&chunk)
            .await
            .map_err(|e| ApiError::Server(e.to_string()))?;
    }
    f.flush()
        .await
        .map_err(|e| ApiError::Server(e.to_string()))?;
    drop(f);
    let updater = c.cfg.updater.clone();
    tokio::task::spawn_blocking(move || {
        let _g = guard;
        let _s = staged;
        crate::backup::import_file(&c.state, &path).map_err(|e| match e {
            BackupError::Invalid(f) => ApiError::Field(f),
            BackupError::Full => ApiError::Full,
            BackupError::TooLarge => ApiError::TooLarge,
            BackupError::Io(m) => ApiError::Server(m),
        })
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))??;
    // The restored settings may switch automatic updates on.
    updater.wake();
    Ok(StatusCode::NO_CONTENT)
}

fn busy() -> ApiError {
    ApiError::Status(StatusCode::TOO_MANY_REQUESTS)
}
