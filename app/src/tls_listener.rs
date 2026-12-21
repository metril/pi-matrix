//! TLS listener for `axum::serve`: handshakes run in their own tasks so a slow client never
//! holds up the accept loop.

use crate::api::LocalAddr;
use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use rustls::server::ResolvesServerCert;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::{server::TlsStream, TlsAcceptor};

const HANDSHAKE: Duration = Duration::from_secs(10);
const BACKLOG: usize = 64;
/// Connections (handshaking or open) at once; further ones wait in the kernel backlog.
pub const MAX_CONNS: usize = 128;

pub struct TlsListener {
    rx: tokio::sync::mpsc::Receiver<(PermitStream, SocketAddr)>,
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

/// A TLS connection that holds one of the `MAX_CONNS` slots until it is dropped.
pub struct PermitStream {
    inner: TlsStream<TcpStream>,
    _permit: tokio::sync::OwnedSemaphorePermit,
}

impl AsyncRead for PermitStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl AsyncWrite for PermitStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }
    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }
    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write_vectored(cx, bufs)
    }
    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }
}

impl TlsListener {
    /// Must be called inside the tokio runtime.
    pub fn new(l: TcpListener, config: Arc<rustls::ServerConfig>) -> io::Result<Self> {
        Self::with_limit(l, config, MAX_CONNS)
    }

    pub fn with_limit(
        l: TcpListener,
        config: Arc<rustls::ServerConfig>,
        max: usize,
    ) -> io::Result<Self> {
        let local = l.local_addr()?;
        let (tx, rx) = tokio::sync::mpsc::channel(BACKLOG);
        let acceptor = TlsAcceptor::from(config);
        let slots = Arc::new(tokio::sync::Semaphore::new(max));
        tokio::spawn(async move {
            loop {
                // A slot first, so a flood of idle sockets cannot exhaust file descriptors.
                // Dropping the listener (graceful shutdown) closes `tx` and ends this loop.
                let permit = tokio::select! {
                    () = tx.closed() => break,
                    p = slots.clone().acquire_owned() => match p {
                        Ok(p) => p,
                        Err(_) => break,
                    },
                };
                let (tcp, peer) = tokio::select! {
                    () = tx.closed() => break,
                    r = l.accept() => match r {
                        Ok(x) => x,
                        Err(_) => {
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            continue;
                        }
                    },
                };
                let (acceptor, tx) = (acceptor.clone(), tx.clone());
                tokio::spawn(async move {
                    let _ = tcp.set_nodelay(true);
                    if let Ok(Ok(inner)) =
                        tokio::time::timeout(HANDSHAKE, acceptor.accept(tcp)).await
                    {
                        let _ = tx
                            .send((
                                PermitStream {
                                    inner,
                                    _permit: permit,
                                },
                                peer,
                            ))
                            .await;
                    }
                });
            }
        });
        Ok(TlsListener { rx, local })
    }
}

impl Listener for TlsListener {
    type Io = PermitStream;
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
            s.io()
                .inner
                .get_ref()
                .0
                .local_addr()
                .unwrap_or_else(|_| any()),
            *s.remote_addr(),
        )
    }
}
