//! `/system/tls`: read, replace and reset the HTTPS certificate.

use super::{host, ApiError, Body, ErrorBody, Shared};
use crate::models::FieldError;
use crate::tls::{TlsError, TlsInfo};
use axum::extract::State;
use axum::http::header;
use axum::Json;
use serde::Deserialize;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
pub struct TlsUpload {
    /// Leaf certificate first, then intermediates (PEM).
    pub fullchain: String,
    /// Private key of the leaf (PEM, PKCS#8, PKCS#1 or SEC1).
    pub key: String,
}

impl From<TlsError> for ApiError {
    fn from(e: TlsError) -> Self {
        match e {
            TlsError::Invalid(f, m) => ApiError::Field(FieldError::new(f, &m)),
            TlsError::Io(m) => ApiError::Server(format!("cannot store certificate: {m}")),
        }
    }
}

/// The certificate the unit serves on HTTPS.
#[utoipa::path(get, path = "/system/tls", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = TlsInfo), (status = 401, body = ErrorBody)))]
pub async fn get_tls(State(c): State<Shared>) -> Json<TlsInfo> {
    Json(c.tls.info())
}

/// The public certificate chain in use, PEM (for a client that must trust a self-signed unit).
#[utoipa::path(get, path = "/system/tls/certificate", tag = "system", security(("bearer" = [])),
    responses((status = 200, content_type = "application/x-pem-file", body = String),
        (status = 401, body = ErrorBody), (status = 403, body = ErrorBody)))]
pub async fn get_tls_certificate(
    State(c): State<Shared>,
) -> ([(header::HeaderName, &'static str); 1], String) {
    (
        [(header::CONTENT_TYPE, "application/x-pem-file")],
        c.tls.chain_pem(),
    )
}

/// Replace the certificate. Takes effect for new connections at once. The certificate must be
/// valid now, match the key and cover at least one name the unit answers to (its hostname,
/// `<hostname>.local`, `<hostname>.<search domain>`, `network.allowed_hosts`, its IPs). On any
/// failure the old certificate stays.
#[utoipa::path(put, path = "/system/tls", tag = "system", security(("bearer" = [])),
    request_body = TlsUpload,
    responses((status = 200, body = TlsInfo), (status = 401, body = ErrorBody),
        (status = 413, body = ErrorBody, description = "More than 64 KiB"),
        (status = 422, body = FieldError), (status = 500, body = ErrorBody)))]
pub async fn put_tls(
    State(c): State<Shared>,
    Body(r): Body<TlsUpload>,
) -> Result<Json<TlsInfo>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let names = host::candidates(&c);
        c.tls.install(&r.fullchain, &r.key, &names)
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))?
    .map(Json)
    .map_err(Into::into)
}

/// Go back to a freshly generated self-signed certificate.
#[utoipa::path(delete, path = "/system/tls", tag = "system", security(("bearer" = [])),
    responses((status = 200, body = TlsInfo), (status = 401, body = ErrorBody),
        (status = 500, body = ErrorBody)))]
pub async fn delete_tls(State(c): State<Shared>) -> Result<Json<TlsInfo>, ApiError> {
    tokio::task::spawn_blocking(move || {
        let (name, ips) = host::self_names(&c);
        c.tls.reset_self_signed(&name, &ips)
    })
    .await
    .map_err(|e| ApiError::Server(e.to_string()))?
    .map(Json)
    .map_err(|e| ApiError::Server(format!("cannot store certificate: {e}")))
}
