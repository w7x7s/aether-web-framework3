//! Peer-liveness watch trait and its read-ahead implementation.
//!
//! Extracted from `serve/mod.rs` as part of ARCH-001 (split large files, no behavior change).

use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Instant;

use bytes::BytesMut;
use tokio::io::{AsyncRead, ReadBuf};

use crate::transport::Stream;

/// A frontend's answer to "has the peer gone?", polled while a handler runs.
///
/// Dispatch parks the connection task inside the handler deadline, so the frontend cannot keep
/// reading the socket it owns. It hands over this arm instead. An implementation that sees the
/// peer still sending settles into `Pending` for good: a peer with more bytes to send is not
/// gone, and the request deadline remains the bound for it.
pub(crate) trait PeerWatch: Send {
    fn poll_gone(&mut self, cx: &mut Context<'_>) -> Poll<()>;

    /// Advance a streamed request body. `Ready` means the body reached its terminal state — a
    /// clean end or a failure — so dispatch stops polling this arm and waits for the handler.
    ///
    /// The default is "this frontend has no body to pump", which every frontend without one
    /// keeps: `body_pending` answers `false`, so this is never polled.
    fn poll_body(&mut self, _cx: &mut Context<'_>) -> Poll<()> {
        Poll::Ready(())
    }

    /// Whether a streamed body is still owed to the handler.
    fn body_pending(&self) -> bool {
        false
    }

    /// The instant the body must have finished arriving by, measured from its head.
    fn body_deadline(&self) -> Option<Instant> {
        None
    }

    /// The body's own deadline fired: fail the lane so the handler can answer, and stop pumping.
    fn expire_body(&mut self) {}
}

/// Watches a peer by reading ahead into the connection's own buffer.
///
/// Peeking the socket cannot answer for TLS: an abrupt close surfaces inside rustls as an EOF
/// while a record is expected, and a clean `close_notify` is an encrypted record whose outer type
/// is application data — neither is visible on the socket. A read through the transport is the
/// only observation that separates them, and it is safe here because the bytes are not dropped:
/// they are appended to the frontend's buffer, where the next request is parsed from.
///
/// Only a read **error** means the peer is gone. End of stream means the peer will send no more
/// requests, which is exactly what a client that shuts down its write half and waits for the
/// response looks like — the framework answers such a client, so cancelling on EOF would drop a
/// response that has a reader. A connection that ends cleanly is still detected at write time, as
/// it always was; this watch is what catches the abrupt case earlier.
pub(crate) struct ReadAheadWatch<'a> {
    stream: Option<(&'a mut Stream, &'a mut BytesMut)>,
    /// Kept small: this only has to tell "some bytes" from "none", and the loop reads the rest.
    /// Uninitialised on purpose: `poll_read` writes into it through [`ReadBuf::uninit`], so a
    /// request that never polls the socket pays no 1 KiB zeroing for it.
    scratch: [std::mem::MaybeUninit<u8>; 1024],
    settled: bool,
}

impl<'a> ReadAheadWatch<'a> {
    pub(crate) fn on(stream: &'a mut Stream, pending: &'a mut BytesMut) -> Self {
        Self {
            stream: Some((stream, pending)),
            scratch: [std::mem::MaybeUninit::uninit(); 1024],
            settled: false,
        }
    }

    /// Stop watching: more of the client's bytes were already buffered behind this request.
    pub(crate) fn disarmed() -> Self {
        Self {
            stream: None,
            scratch: [std::mem::MaybeUninit::uninit(); 1024],
            settled: true,
        }
    }

    /// Whether this watch has reached its final state (an error, or EOF with nothing behind it).
    /// A caller that re-creates one per poll uses this to stop asking the socket.
    pub(crate) fn is_settled(&self) -> bool {
        self.settled
    }
}

impl PeerWatch for ReadAheadWatch<'_> {
    fn poll_gone(&mut self, cx: &mut Context<'_>) -> Poll<()> {
        if self.settled {
            return Poll::Pending;
        }
        let Some((stream, pending)) = self.stream.as_mut() else {
            self.settled = true;
            return Poll::Pending;
        };
        // `uninit` is the intended constructor for a read destination: `poll_read` only ever
        // exposes the bytes it actually wrote through `filled()`.
        let mut buf = ReadBuf::uninit(&mut self.scratch);
        match Pin::new(&mut **stream).poll_read(cx, &mut buf) {
            Poll::Pending => Poll::Pending,
            // A failed read is a socket the peer can neither read from nor write to: an RST on a
            // plaintext connection, or rustls finding the stream ended without a `close_notify`.
            Poll::Ready(Err(_)) => {
                self.settled = true;
                Poll::Ready(())
            }
            // End of stream is a peer that will send no more requests, not one that cannot read:
            // a client may shut down its write half and still wait for the response. The write
            // path remains the detector for that connection, exactly as it was before this watch.
            Poll::Ready(Ok(())) => {
                self.settled = true;
                if !buf.filled().is_empty() {
                    // A live client with more to send — a pipelined request — is not gone, and
                    // its bytes must survive for the next parse.
                    pending.extend_from_slice(buf.filled());
                }
                Poll::Pending
            }
        }
    }
}
