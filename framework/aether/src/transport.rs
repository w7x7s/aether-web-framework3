//! The connection transport layer: one socket, several possible framings.
//!
//! A server that speaks HTTP/1.1, HTTP/2 and TLS on the same port cannot decide what a
//! connection *is* at accept time — the first bytes say so. This module owns the two things
//! that follow from that: a type-erased byte stream the serving loop can be written once
//! over, and the peek-based classifier that picks a protocol without consuming anything.

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::TcpStream;

/// A connection's byte stream, whichever framing the transport put around it.
///
/// An enum rather than a generic parameter because this type reaches the public API: a
/// WebSocket handler is `WebSocket<Stream>`, so one signature serves plaintext, TLS, and
/// (later) any other framing, instead of pinning the framework to `TcpStream` or pushing a
/// box onto every connection.
pub enum Stream {
    Plain(TcpStream),
    Tls(tokio_rustls::server::TlsStream<TcpStream>),
}

impl Stream {
    /// The address of the peer that opened the TCP connection.
    ///
    /// Always the transport peer, never anything the client asserted in a header: behind a
    /// TLS-terminating proxy this is still the proxy, which is why rate limiting documented
    /// the same caveat before TLS existed here.
    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        match self {
            Stream::Plain(s) => s.peer_addr(),
            Stream::Tls(s) => s.get_ref().0.peer_addr(),
        }
    }

    /// The protocol ALPN selected for this connection, when it is a TLS one.
    ///
    /// This is the only trustworthy answer to "what may I speak on this connection": a
    /// `Connection: close` header on a TLS connection negotiated as `h2` is a framing error,
    /// not a hint, so the HTTP/2 frontend must key its close semantics here instead.
    pub fn negotiated_alpn(&self) -> Option<&[u8]> {
        match self {
            Stream::Plain(_) => None,
            Stream::Tls(s) => s.get_ref().1.alpn_protocol(),
        }
    }
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => Pin::new(s).poll_read(cx, buf),
            Stream::Tls(s) => Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match &mut *self {
            Stream::Plain(s) => Pin::new(s).poll_write(cx, buf),
            Stream::Tls(s) => Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => Pin::new(s).poll_flush(cx),
            Stream::Tls(s) => Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut *self {
            Stream::Plain(s) => Pin::new(s).poll_shutdown(cx),
            Stream::Tls(s) => Pin::new(s).poll_shutdown(cx),
        }
    }
}

/// Why a connection was closed before any request was served.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    /// The peer opened the connection and sent nothing.
    Empty,
    /// The first byte arrived, then nothing, inside `read_timeout`.
    TimedOut,
    /// The socket failed while being inspected.
    Io,
    /// A TLS record arrived but the server has no certificate configured.
    NoTlsConfigured,
    /// Plaintext arrived on a server configured to require TLS.
    PlaintextRefused,
    /// The handshake did not complete or was rejected.
    Handshake,
    /// The connection opened with the HTTP/2 preface on a server that has not opted into
    /// serving HTTP/2 over cleartext ([`crate::app::AetherApp::enable_h2c`]).
    ///
    /// Answering a h2c preface with an HTTP/1 status line would be a lie the client cannot
    /// parse, so the honest response is a closed connection until the operator asks for h2c.
    Http2NotSupported,
}

/// Which framing loop an established connection belongs to.
///
/// One decision, made by the layer that actually looked at the bytes: ALPN for a TLS connection,
/// the preface plus the operator's h2c opt-in for a plaintext one. Producing it here rather than
/// re-deriving it from the stream is what keeps the transport and the serving loop from
/// disagreeing about the same socket — a plaintext HTTP/2 connection has no ALPN to read, so any
/// "is this h2?" question asked of the stream afterwards can only answer *no*.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Frontend {
    Http1,
    Http2,
}

/// Decide what a freshly accepted connection is, and put the right transport around it.
///
/// Both phases are bounded: the first byte by `first_byte_timeout`, the handshake by
/// `handshake_timeout`. Without them a client that completes the TCP handshake and then
/// trickles bytes holds a task, a connection permit and a socket buffer forever — the same
/// slowloris class the header read path already defends against, moved one layer earlier.
///
/// `allow_h2c` is the operator's opt-in to serve the HTTP/2 preface on a plaintext socket. It is
/// off by default because cleartext HTTP/2 has no negotiation step at all: the first 24 bytes
/// *are* the protocol choice, so a proxy in front that rewrites or buffers them, or a client that
/// means `Upgrade: h2c` and gets a live HTTP/2 session it did not ask for, has no handshake to
/// catch the mistake.
pub async fn establish(
    tcp: TcpStream,
    tls: Option<&crate::tls::TlsAcceptor>,
    first_byte_timeout: Duration,
    handshake_timeout: Duration,
    allow_h2c: bool,
) -> Result<(Stream, Frontend), Refused> {
    let greeting = match tokio::time::timeout(first_byte_timeout, classify(&tcp)).await {
        Ok(Ok(g)) => g,
        Ok(Err(_)) => return refuse(tcp, Refused::Io).await,
        Err(_) => return refuse(tcp, Refused::TimedOut).await,
    };
    // The `requires_tls` gate is about *plaintext*, not about HTTP/1: whichever framing a
    // cleartext connection wants, an operator who required TLS refused to terminate it at all.
    let plaintext_forbidden = tls.is_some_and(|acceptor| acceptor.requires_tls());
    match greeting {
        Greeting::Empty => refuse(tcp, Refused::Empty).await,
        Greeting::Http1 => {
            if plaintext_forbidden {
                return refuse(tcp, Refused::PlaintextRefused).await;
            }
            Ok((Stream::Plain(tcp), Frontend::Http1))
        }
        Greeting::Tls => {
            let Some(acceptor) = tls else {
                return refuse(tcp, Refused::NoTlsConfigured).await;
            };
            match tokio::time::timeout(handshake_timeout, acceptor.accept(tcp)).await {
                Ok(Ok(stream)) => {
                    let stream = Stream::Tls(stream);
                    let frontend = if stream.negotiated_alpn() == Some(b"h2".as_slice()) {
                        Frontend::Http2
                    } else {
                        Frontend::Http1
                    };
                    Ok((stream, frontend))
                }
                // The socket went with the handshake attempt; there is nothing left to shut down.
                Ok(Err(_)) => Err(Refused::Handshake),
                Err(_) => Err(Refused::TimedOut),
            }
        }
        Greeting::H2Preface => {
            if plaintext_forbidden {
                return refuse(tcp, Refused::PlaintextRefused).await;
            }
            if !allow_h2c {
                return refuse(tcp, Refused::Http2NotSupported).await;
            }
            Ok((Stream::Plain(tcp), Frontend::Http2))
        }
    }
}

/// Close cleanly rather than letting the socket drop with unread bytes in the receive buffer:
/// on Windows that turns into an RST, which discards anything the client may still be reading.
async fn refuse(mut tcp: TcpStream, reason: Refused) -> Result<(Stream, Frontend), Refused> {
    let _ = tcp.shutdown().await;
    Err(reason)
}

/// What the first bytes of a connection say about the protocol it wants.
#[derive(Debug, PartialEq, Eq)]
pub enum Greeting {
    /// HTTP/1.1 or HTTP/1.0: anything that is not a TLS record or the HTTP/2 preface.
    ///
    /// HTTP/1 is the *fallback* rather than a method-name match, because the parser is what
    /// decides whether a head is well-formed and it answers a bad one with a 400. A server
    /// that classified by method name would silently hang up on clients that deserve a real
    /// HTTP status (and any future method token), which is a worse failure than a 400.
    Http1,
    /// The client is speaking TLS.
    Tls,
    /// The client asked for HTTP/2 directly, without TLS and without an upgrade request.
    H2Preface,
    /// Fewer bytes than the shortest discriminator arrived, and then EOF.
    Empty,
}

/// The HTTP/2 client magic (RFC 9113 §3.4) that a h2c connection must open with.
pub const H2_PREFACE: &[u8; 24] = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n";

/// Classify a connection from its leading bytes *without consuming them*.
///
/// `peek` is deliberate: the bytes are still in the kernel receive buffer afterwards, so the
/// HTTP/1 parser sees the request exactly as it would have without sniffing, and a TLS
/// handshake starts from the ClientHello rather than a stream with its head eaten.
pub async fn classify(stream: &TcpStream) -> io::Result<Greeting> {
    // 3 bytes is the minimum that separates a TLS record (0x16 0x03 xx) from a method token,
    // and 24 is what the HTTP/2 preface needs. One buffer covers both.
    let mut probe = [0u8; 24];
    let mut filled = 0usize;
    loop {
        // `peek`, not `read`: a TLS ClientHello must still be in the socket for rustls, and an
        // HTTP/1 request head must still be there for the parser.
        let got = stream.peek(&mut probe[filled..]).await?;
        if got == 0 {
            // EOF, or a client that opened the socket and said nothing. Whatever arrived
            // (if anything) is still classified from the bytes we do have.
            return Ok(decide(&probe[..filled]));
        }
        filled += got;
        if let Some(g) = decide_final(&probe[..filled]) {
            return Ok(g);
        }
        if filled == probe.len() {
            return Ok(decide(&probe[..filled]));
        }
    }
}

/// The earliest answer that cannot be revised by more bytes.
fn decide_final(buf: &[u8]) -> Option<Greeting> {
    if buf.len() >= 3 && buf[0] == 0x16 && buf[1] == 0x03 {
        return Some(Greeting::Tls);
    }
    if buf.len() >= 24 {
        return Some(if buf[..24] == *H2_PREFACE {
            Greeting::H2Preface
        } else {
            decide(buf)
        });
    }
    // A first byte that cannot start a TLS record and is not `P` (the only preface start) is
    // already known not to be h2 or TLS.
    if !buf.is_empty() && buf[0] != 0x16 && buf[0] != b'P' {
        return Some(decide(buf));
    }
    None
}

/// The final verdict for a byte prefix. A prefix shorter than the discriminators can only be
/// HTTP/1: the alternatives need 3 and 24 bytes respectively to tell apart at all.
fn decide(buf: &[u8]) -> Greeting {
    if buf.is_empty() {
        return Greeting::Empty;
    }
    if buf.len() >= 3 && buf[0] == 0x16 && buf[1] == 0x03 {
        return Greeting::Tls;
    }
    if buf.len() >= H2_PREFACE.len() {
        return if buf[..H2_PREFACE.len()] == *H2_PREFACE {
            Greeting::H2Preface
        } else {
            Greeting::Http1
        };
    }
    Greeting::Http1
}
