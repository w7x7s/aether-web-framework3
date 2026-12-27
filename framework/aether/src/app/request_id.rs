//! Request-ID generation and connection/time constants used by `AetherApp`.
//!
//! Extracted from `app.rs` as part of ARCH-001 (split large files, no behavior change).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Monotonically increasing request serial, shared by HTTP/1 and HTTP/2 frontends so a request
/// is numbered the same whichever protocol it arrived on.
static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

/// How long a live WebSocket session is given to end on its own after shutdown is requested.
///
/// The socket holds the same shutdown flag and writes a 1001 close frame on its next `recv`, so
/// a handler sitting in its receive loop — where a WebSocket handler spends almost all of its
/// life — returns within a frame write. The bound exists for the other shape: a handler that
/// never comes back to `recv` would otherwise hold the drain for its own duration, so after this
/// the session is aborted exactly as it was before the frame existed. It is deliberately not
/// `write_timeout`: a peer that cannot take a close frame is gone, and shutdown should not wait
/// a whole write budget to learn that.
#[cfg(feature = "websocket")]
pub(crate) const WS_SHUTDOWN_GRACE: Duration = Duration::from_secs(1);

/// How long a *refused* connection may hold its task waiting to learn what it is.
///
/// The shed path peeks at the peer's first bytes to answer only a connection that is really
/// HTTP/1 — a TLS ClientHello written in plaintext would be garbage to the client — and closes
/// everything else. That peek used to wait `read_timeout` (5 s), so a socket that opened and
/// said nothing pinned a task for the whole session deadline. Unlike the default path, these
/// sockets are bounded by neither the connection semaphore (under scheduling it is `1 << 30`;
/// the scheduler is the ceiling) nor admission, which just refused them, so the class had no
/// cap at all. A quarter second is more than twice the classifier's own 100 ms bound for a
/// split discriminator and covers one retransmitted first segment; a client slower than that
/// is closed instead of held, which is what shedding is for.
pub(crate) const SHED_CLASSIFY_GRACE: Duration = Duration::from_millis(250);

/// Four characters of prefix (`req_`) plus the sixteen hex digits of a `u64`.
pub(crate) const REQUEST_ID_CAPACITY: usize = 20;

/// The identifier `X-Request-ID` and the logger both carry for one request, plus its numeric
/// half.
///
/// Shared by the frontends so a request is numbered the same whichever protocol it arrived on —
/// an HTTP/2 request that consumed a number would otherwise make the HTTP/1 log look like it
/// skipped ids. The number travels with the request so a redacted error can name the same id
/// without formatting a string on the success path.
///
/// The capacity is the longest id this format can produce — four characters of `req_` plus the
/// sixteen hex digits of a `u64` — so the write never grows the buffer. `format!` starts from an
/// empty `String` and grows twice for this shape (8 then 16 bytes), which cost a second
/// allocation on every request; measured on the shipped 0.2 tree as one allocation per request
/// (`aether-bench-compare`, `layer_ladder.py` L3, 2026-11-06).
pub(crate) fn next_request_id(format_id: bool) -> (u64, String) {
    let serial = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    if !format_id {
        return (serial, String::new());
    }
    // Manual hex: "req_" + 12 lowercase hex digits (matches existing format), one alloc.
    let mut buf = [0u8; REQUEST_ID_CAPACITY];
    buf[0..4].copy_from_slice(b"req_");
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut n = serial;
    for i in (4..16).rev() {
        buf[i] = HEX[(n & 0x0f) as usize];
        n >>= 4;
    }
    // buf[..16] is only ASCII hex digits, so the slice is valid UTF-8 by construction.
    let id = String::from(std::str::from_utf8(&buf[..16]).expect("hex id is ASCII"));
    (serial, id)
}
