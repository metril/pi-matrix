//! TLS listener for `axum::serve`: handshakes run in their own tasks so a slow client never
//! holds up the accept loop.

use crate::api::LocalAddr;
use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use rustls::server::ResolvesServerCert;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{server::TlsStream, TlsAcceptor};

const HANDSHAKE: Duration = Duration::from_secs(10);
const BACKLOG: usize = 64;

pub struct TlsListener {
    rx: tokio::sync::mpsc::Receiver<(TlsStream<TcpStream>, SocketAddr)>,
    local: SocketAddr,
}

/// rustls server config serving `resolver`'s certificate (HTTP/1.1 only).
pub fn server_config(resolver: Arc<dyn ResolvesServerCert>) -> io::Result<rustls::ServerConfig> {
    // `ring` is the only provider compiled in (see `lw::fetch::tls_connector`).
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut c = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .with_no_client_auth()
        .with_cert_resolver(resolver);
    c.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(c)
}

impl TlsListener {
    /// Must be called inside the tokio runtime.
    pub fn new(l: TcpListener, config: Arc<rustls::ServerConfig>) -> io::Result<Self> {
        let local = l.local_addr()?;
        let (tx, rx) = tokio::sync::mpsc::channel(BACKLOG);
        let acceptor = TlsAcceptor::from(config);
        tokio::spawn(async move {
            loop {
                let (tcp, peer) = match l.accept().await {
                    Ok(x) => x,
                    Err(_) => {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        continue;
                    }
                };
                let (acceptor, tx) = (acceptor.clone(), tx.clone());
                tokio::spawn(async move {
                    let _ = tcp.set_nodelay(true);
                    if let Ok(Ok(s)) = tokio::time::timeout(HANDSHAKE, acceptor.accept(tcp)).await {
                        let _ = tx.send((s, peer)).await;
                    }
                });
            }
        });
        Ok(TlsListener { rx, local })
    }
}

impl Listener for TlsListener {
    type Io = TlsStream<TcpStream>;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        match self.rx.recv().await {
            Some(x) => x,
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(self.local)
    }
}

impl Connected<IncomingStream<'_, TlsListener>> for LocalAddr {
    fn connect_info(s: IncomingStream<'_, TlsListener>) -> Self {
        let any = || ([0, 0, 0, 0], 0).into();
        LocalAddr(
            s.io().get_ref().0.local_addr().unwrap_or_else(|_| any()),
            *s.remote_addr(),
        )
    }
}
