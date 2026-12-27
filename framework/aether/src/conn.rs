//! Connection-level helpers shared by the server loop and the service core:
//! buffer charging, HTTP/1 response writing, close/drain handling and listen-address
//! parsing.
//!
//! Split out of `app.rs` as part of ARCH-001; `app` re-exports the crate-visible names,
//! so existing `crate::app::...` paths are unchanged.

use aether_http::limits::ServerLimits;
use aether_http::method::Method;
use aether_http::response::Response;
use bytes::{Bytes, BytesMut};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::signal;

use crate::app::{HeaderStore, RequestParts};
use crate::config::AetherConfig;
use crate::header_store::intern_field_name;
use crate::scheduling::{CONN_BASE_MEMORY, CONN_BUF_INITIAL_CAPACITY, WRITE_BUF_INITIAL_CAPACITY};

/// The one header store the core reads, built once for both request paths.
///
/// A field value holding a non-UTF-8 byte must stay visible: `httparse` accepts it, and discarding
/// the whole line would also discard a `close` directive or the `Origin` the CORS decision is made
/// on. The lossy `Cow` is copied into the store's single value buffer, which is reserved for the
/// head's exact value bytes first, so the whole store is one allocation whatever the line count.
///
/// Repeated field lines share one lowercase key and keep wire order inside it, so `Cookie` and
/// `cookie` are correctly merged and `header()` resolves a duplicated field to its first line
/// (RFC 9110 §5.2). The name is normalised rather than kept in wire casing: a store keyed by two
pub(crate) fn header_store(headers: &[aether_http::header::HeaderView<'_>]) -> HeaderStore {
    let _scope = crate::fn_profile::enter(crate::fn_profile::Site::HeaderStore);
    let mut multi = HeaderStore::with_value_capacity(headers.iter().map(|h| h.value.len()).sum());
    for h in headers {
        let value = String::from_utf8_lossy(h.value);
        multi.push_line(intern_field_name(h.name), &value);
    }
    multi
}

/// Own everything a parsed head borrows from the connection buffer.
///
/// The streamed path hands that buffer to the body pump and advances it while the handler runs, so
/// nothing the head borrowed can outlive this call. `body_stream: Some` means the body arrives as
/// the handler reads it; the `body` copy is then empty by contract.
#[doc(hidden)]
pub fn parts_from_view(
    view: &aether_http::parser::RequestView<'_>,
    body: Bytes,
    body_stream: Option<crate::request_body::RequestBody>,
    peer: std::net::SocketAddr,
) -> (RequestParts, u8) {
    let header_multi = header_store(&view.headers);
    let (request_serial, request_id) = crate::app::next_request_id(true);
    (
        RequestParts {
            raw_uri: Arc::from(view.raw_uri),
            path: Arc::from(view.path),
            query_str: view.query_str.map(str::to_string),
            method: view.method,
            param_map: Vec::new(),
            header_multi,
            body,
            body_stream,
            request_id: request_id.into(),
            request_serial,
            peer_addr: Some(peer),
            extensions: crate::extensions::Extensions::new(),
        },
        view.version_minor,
    )
}

/// First field-line value for `name`, in wire order. Keys of the multi map are stored
/// ASCII-lowercase, so `name` must be given lowercase.
pub(crate) fn header_first(headers: &HeaderStore, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|values| values.first().map(str::to_string))
}

/// Every field line for `name`, joined into the single value RFC 9110 §5.2 says the repeated
/// lines mean.
///
/// The forwarding fields are list-valued and append-only along a proxy chain, so the last
/// element of the joined value is the hop nearest this server. Reading only the first line
/// instead would let a client that plants its own `X-Forwarded-For` line decide the answer
/// before the proxy's appended line is ever looked at.
pub(crate) fn header_joined(headers: &HeaderStore, name: &str) -> Option<String> {
    headers.get(name).map(|lines| lines.join(", "))
}

/// The connection's buffers are charged for the blocks they reserve as they grow (see
/// `reprice_conn_memory` and `conn_buffered_charge`), so the socket's base charge is only its
/// Outcome of re-pricing a connection's memory registration.
pub(crate) enum Reprice {
    /// Nothing to do, or scheduling is off and no registration exists to change.
    Unchanged,
    /// Registration now equals this many bytes.
    Updated(u64),
    /// The budget refused the growth: the caller must shed these bytes.
    OverBudget,
}

/// The buffered part of a connection's charge: what its read buffer reserves beyond the
/// block that [`CONN_BASE_MEMORY`] already pays for.
pub(crate) fn conn_buffer_charge(buf: &BytesMut) -> u64 {
    (buf.capacity().saturating_sub(CONN_BUF_INITIAL_CAPACITY)) as u64
}

/// The write-side half of a connection's buffered charge: the block its response buffer
/// reserves beyond the [`WRITE_BUF_INITIAL_CAPACITY`] every connection starts with.
///
/// A 5 MiB response is serialized into this buffer before `write_all` hands it to the socket,
/// and `clear()` afterwards reclaims the bytes, not the block — so without this the same
/// connection is priced for the body it *read* and free for the one it *wrote*.
pub(crate) fn write_buffer_charge(buf: &BytesMut) -> u64 {
    (buf.capacity().saturating_sub(WRITE_BUF_INITIAL_CAPACITY)) as u64
}

/// Everything currently buffered on this side of the socket: the read block and the response
/// block. Both are real RSS for as long as the connection lives, so both are what the memory
/// budget has to cover.
pub(crate) fn conn_buffered_charge(read: &BytesMut, write: &BytesMut) -> u64 {
    conn_buffer_charge(read).saturating_add(write_buffer_charge(write))
}

/// Hand back a response buffer that a large answer made grow. `clear()` reclaims the length,
/// never the block, so without this a socket that once served a 5 MiB body keeps that
/// reservation — and its charge — for the rest of its keep-alive life. The headroom up to
/// twice [`WRITE_BUF_INITIAL_CAPACITY`] stays, so a connection that answers many small
/// requests does not reallocate per response.
pub(crate) fn release_oversized_write_buf(buf: &mut BytesMut) {
    if buf.capacity() > 2 * WRITE_BUF_INITIAL_CAPACITY {
        buf.clear();
        *buf = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
    }
}

/// The write-buffer block a streaming body keeps between chunks.
///
/// Releasing down to [`WRITE_BUF_INITIAL_CAPACITY`] after every chunk would trade one allocation
/// and one copy per chunk for a charge that flips; holding a block up to this size makes the
/// second chunk onwards allocation-free at the framework's 64 KiB chunk size, and the block is
/// exactly what the budget is told while it is held. A chunk larger than this still shrinks the
/// buffer back once it is on the wire, so one oversized chunk does not reserve its block for the
/// rest of the stream.
pub(crate) const STREAM_BUF_KEEP: usize = 128 * 1024;

/// A chunk that produced no byte, this many times in a row, is a source that is spinning rather
/// than pausing: nothing has been written, so there is no I/O to yield the task back to the
/// reactor. The limit ends such a body instead of letting it occupy a worker forever. Shared with
/// the HTTP/2 writer, which faces the same source.
pub(crate) const MAX_EMPTY_CHUNKS: u32 = 1024;

/// Release the write block after a streamed chunk, keeping a chunk-sized one for the next.
pub(crate) fn release_stream_write_buf(buf: &mut BytesMut) {
    buf.clear();
    if buf.capacity() > STREAM_BUF_KEEP {
        *buf = BytesMut::with_capacity(WRITE_BUF_INITIAL_CAPACITY);
    }
}

/// Write one buffer to the socket under the connection's write deadline.
///
/// `false` means the client did not take the bytes: no timeout-free path exists here, because a
/// peer that stops reading must not pin a task for the rest of its life.
async fn write_buf_to_socket(
    stream: &mut crate::transport::Stream,
    buf: &BytesMut,
    write_timeout: Duration,
) -> bool {
    tokio::time::timeout(write_timeout, async {
        let _scope = crate::fn_profile::enter(crate::fn_profile::Site::ResponseSocketWrite);
        stream.write_all(buf).await?;
        stream.flush().await
    })
    .await
    .is_ok_and(|result| result.is_ok())
}

/// What a written HTTP/1 response leaves for the connection to do.
pub(crate) enum Answered {
    /// The message is complete and the socket may carry another request.
    KeepAlive,
    /// The response was the last thing this connection may carry.
    Close,
}

/// Serialise `response` for HTTP/1 and write it, body included.
///
/// One implementation for both request paths: a buffered request and a streamed one differ in
/// how the request body arrived, not in how the answer leaves. `None` means the socket failed
/// mid-write and the caller must end the connection task.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn write_http1_response(
    stream: &mut crate::transport::Stream,
    conn_buf: &BytesMut,
    write_buf: &mut BytesMut,
    conn_guard: &Option<crate::scheduling::AdmissionGuard>,
    conn_charged: &mut u64,
    limits_clone: &ServerLimits,
    version: crate::serve::Version,
    method_enum: Method,
    mut response: Response,
    close_after_response: bool,
) -> Option<Answered> {
    let _scope = crate::fn_profile::enter(crate::fn_profile::Site::ResponseWrite);
    // Framing is decided before the head is serialised: it is
    // what puts `Transfer-Encoding: chunked` on the wire, and
    // a stream of unknown length answered to HTTP/1.0 has no
    // framing field at all — the close *is* the end of the
    // message (RFC 9112 §6.3), so the socket cannot outlive
    // the body it carries.
    let framing = response.body_framing(version.minor());
    let mut close_after_response =
        close_after_response || framing == aether_http::response::BodyFraming::UntilClose;
    // HTTP/1 keeps the socket's fate in a header, so the
    // frontend — not the core — states it. A response that
    // already carries a `Connection` field (a 504 from the
    // handler timeout, the 1.0 rejection path) keeps its
    // own wording; the check is on the wire casing the
    // emitter used, matching what the client reads.
    if !response
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("connection"))
    {
        if close_after_response {
            response.add_static_header("Connection", "close");
        } else if version == crate::serve::Version::Http10 {
            // A persisted HTTP/1.0 connection must advertise it.
            response.add_static_header("Connection", "keep-alive");
        }
    }
    write_buf.clear();
    // HEAD carries the GET headers (including
    // Content-Length) but no payload, whether the route
    // was explicit or fell back. The status line echoes
    // the request version: a 1.0 client that read
    // `HTTP/1.1` would assume persistence the server has
    // already decided against (RFC 9110 §9.6 permits
    // either, so this is the interoperable choice, not a
    // legality fix).
    {
        let _scope = crate::fn_profile::enter(crate::fn_profile::Site::ResponseSerialize);
        response.write_http1_to_for_request_version(
            write_buf,
            version.minor(),
            method_enum != Method::Head,
        );
    }
    // The block this answer needs is priced before the
    // bytes go to the socket, because a client that stops
    // reading leaves the whole serialized response in
    // `write_buf` for as long as the write takes. A budget
    // that refuses is not a reason to withhold an answer
    // the handler already produced: the charge is
    // best-effort, the response is not.
    if write_buffer_charge(write_buf) > 0
        && let Reprice::Updated(value) = reprice_conn_memory(
            conn_guard,
            *conn_charged,
            conn_buffered_charge(conn_buf, write_buf),
            0,
        )
    {
        *conn_charged = value;
    }
    let write_future = async {
        let _scope = crate::fn_profile::enter(crate::fn_profile::Site::ResponseSocketWrite);
        {
            let _write = crate::fn_profile::enter(crate::fn_profile::Site::ResponseWriteAll);
            stream.write_all(write_buf).await?;
        }
        {
            let _flush = crate::fn_profile::enter(crate::fn_profile::Site::ResponseFlush);
            stream.flush().await
        }
    };
    // A mid-write IO error (client gone) must end the
    // keep-alive loop; continuing would silently swallow
    // later pipelined responses on a dead socket.
    if tokio::time::timeout(limits_clone.write_timeout, write_future)
        .await
        .map_or(true, |result| result.is_err())
    {
        return None;
    }
    // The bytes are on the wire, so the block that held
    // them is dead weight: hand it back and report the drop
    // before the next decision is priced.
    if write_buffer_charge(write_buf) > 0 {
        release_oversized_write_buf(write_buf);
        if let Reprice::Updated(value) = reprice_conn_memory(
            conn_guard,
            *conn_charged,
            conn_buffered_charge(conn_buf, write_buf),
            0,
        ) {
            *conn_charged = value;
        }
    }
    // The head is on the wire, so the body must follow it.
    // From here the framing is a promise the writer cannot
    // renegotiate: every way a body can fail — a source
    // error, a file that shrank, more bytes than the
    // declared length — ends the *connection* instead of the
    // message, because a client cannot be told mid-body that
    // the length it read is wrong. A `HEAD` and a status that
    // forbids a body never poll the source at all.
    let carries_body =
        method_enum != Method::Head && framing != aether_http::response::BodyFraming::None;
    if carries_body && let Some(mut body) = response.take_stream() {
        let declared = match framing {
            aether_http::response::BodyFraming::ContentLength(len) => Some(len),
            _ => None,
        };
        let chunked = framing == aether_http::response::BodyFraming::Chunked;
        let mut sent: u64 = 0;
        let mut empty_polls = 0u32;
        let mut source_completed = false;
        loop {
            let chunk = match body.next_chunk().await {
                None => {
                    source_completed = true;
                    break;
                }
                Some(Ok(chunk)) if chunk.is_empty() => {
                    // A zero-length *frame* is the chunked
                    // terminator, never data, so an empty
                    // chunk cannot be forwarded. A source that
                    // keeps answering empty without producing
                    // a byte is spinning, and this loop would
                    // spin with it.
                    empty_polls += 1;
                    if empty_polls > MAX_EMPTY_CHUNKS {
                        close_after_response = true;
                        break;
                    }
                    continue;
                }
                Some(Ok(chunk)) => {
                    empty_polls = 0;
                    chunk
                }
                Some(Err(_)) => {
                    close_after_response = true;
                    break;
                }
            };
            // Never one byte past a declared length: the head
            // already said how many follow, and the extra
            // would be read as the next response.
            let chunk = match declared {
                Some(len) => {
                    let room = len.saturating_sub(sent);
                    if room == 0 {
                        close_after_response = true;
                        break;
                    }
                    if chunk.len() as u64 > room {
                        close_after_response = true;
                        chunk.slice(..room as usize)
                    } else {
                        chunk
                    }
                }
                None => chunk,
            };
            sent += chunk.len() as u64;
            write_buf.clear();
            if chunked {
                aether_http::response::encode_chunk(write_buf, &chunk);
            } else {
                write_buf.extend_from_slice(&chunk);
            }
            // Priced before it is written, exactly like the
            // head: a chunk the budget cannot cover is a body
            // this connection may not hold, and after the
            // head the only honest answer is to close.
            match reprice_conn_memory(
                conn_guard,
                *conn_charged,
                conn_buffered_charge(conn_buf, write_buf),
                0,
            ) {
                Reprice::OverBudget => {
                    close_after_response = true;
                    break;
                }
                Reprice::Updated(value) => *conn_charged = value,
                Reprice::Unchanged => {}
            }
            if !write_buf_to_socket(stream, write_buf, limits_clone.write_timeout).await {
                return None;
            }
            release_stream_write_buf(write_buf);
            if let Reprice::Updated(value) = reprice_conn_memory(
                conn_guard,
                *conn_charged,
                conn_buffered_charge(conn_buf, write_buf),
                0,
            ) {
                *conn_charged = value;
            }
            if declared.is_some_and(|len| sent >= len) {
                break;
            }
        }
        // The terminator is sent only for a body that ended
        // on its own terms. A truncated chunked body stays
        // unterminated on purpose: that is how the client is
        // told the payload is incomplete.
        if chunked && source_completed {
            write_buf.clear();
            aether_http::response::encode_last_chunk(write_buf);
            if !write_buf_to_socket(stream, write_buf, limits_clone.write_timeout).await {
                return None;
            }
        }
        // A source that ended before its declared length
        // leaves the head's promise unmet; closing is what
        // keeps the next response from being read as the rest
        // of this body.
        if declared.is_some_and(|len| sent < len) {
            close_after_response = true;
        }
        release_stream_write_buf(write_buf);
        if let Reprice::Updated(value) = reprice_conn_memory(
            conn_guard,
            *conn_charged,
            conn_buffered_charge(conn_buf, write_buf),
            0,
        ) {
            *conn_charged = value;
        }
    }
    // The connection finished its negotiated life. The caller reports the completion and sends the
    // FIN: pipelined bytes may still sit unread in the receive buffer, and a bare close would make
    // Windows reset and discard the response just written.
    if close_after_response {
        return Some(Answered::Close);
    }
    Some(Answered::KeepAlive)
}

/// How long the post-response discard waits for a silent peer before closing the socket.
///
/// The discard exists to consume bytes that were already in flight when the FIN went out, so a
/// later close cannot reset the connection and destroy the answer the client is still reading.
/// A peer that has stopped sending has nothing left to discard, yet waiting the whole
/// `read_timeout` - 5 s by default, and the knob a deployment raises for slow uploads - holds
/// that peer's task and its fixed 8 KiB read buffer for the session deadline after the
/// connection was already counted complete, so the connection limit no longer caps the class.
/// One second is RFC 6298's initial RTO: a tail still in flight is read long before it expires,
/// while a segment lost after the FIN is retransmitted no sooner than that second - at the
/// window's edge - and a peer silent for longer is closed instead of held.
pub(crate) const CLOSE_DRAIN_QUIET: Duration = Duration::from_secs(1);

/// Discard what the peer already sent, after the answer and the FIN have gone out.
///
/// A response written before the request body was read leaves bytes in the socket's receive queue.
/// Dropping the socket over them makes Windows reset it and destroy the answer the client is still
/// reading, so the frontend half-closes first and only then throws the leftovers away. The wait is
/// bounded twice: one pass waits at most `CLOSE_DRAIN_QUIET` for the peer to send something, and
/// the whole discard at most `budget`. Every answer path passes the same `read_timeout` bound a
/// request that has not finished arriving already gets, except the admission refusal, whose tasks
/// are uncapped and pass the shed grace instead. The discard allocates nothing: every pass reads
/// into the caller's fixed buffer, and the generic reader lets the raw `TcpStream` of the admission
/// path share it with the established transport.
pub(crate) async fn discard_after_close<S: tokio::io::AsyncRead + Unpin>(
    stream: &mut S,
    temp_buf: &mut [u8],
    budget: Duration,
) {
    let quiet = CLOSE_DRAIN_QUIET.min(budget);
    let _ = tokio::time::timeout(budget, async {
        loop {
            match tokio::time::timeout(quiet, stream.read(temp_buf)).await {
                Ok(Ok(0)) | Ok(Err(_)) | Err(_) => break,
                Ok(Ok(_)) => {}
            }
        }
    })
    .await;
}

/// Answer a receive phase that ran out, and close.
///
/// Two clocks expire while a request is arriving: the parser noticing that the receive budget has
/// passed after a read returned, and the read itself timing out — the per-read idle bound, or
/// what is left of the receive budget when that is shorter. Both are one event to the peer, a
/// request it started and never finished, and RFC 9110 §15.5.9 gives it one answer. The write is
/// bounded by `write_timeout` and the close is a FIN, for the same reasons as the other early
/// refusals. The client this refusal exists for is still uploading: a bare close over the body
/// bytes already in the receive queue makes Windows reset the connection and the client never
/// reads its 408 (measured 2026-11-13, os error 10053 after 1.3 MB of a paced 16 MB upload), so
/// the answer and the FIN go out first and the leftovers are discarded under the same
/// `read_timeout` every other answer path uses. The response carries no body (the h2 body goes to
/// the h2 crate), so this cannot grow `write_buf` past its initial block and nothing here is
/// charged or released.
pub(crate) async fn answer_receive_timeout(
    stream: &mut crate::transport::Stream,
    write_buf: &mut BytesMut,
    temp_buf: &mut [u8],
    limits: &ServerLimits,
) {
    let mut err_res = Response::status(408, "Request Timeout");
    err_res.headers.push(("Connection", "close".into()));
    write_buf.clear();
    err_res.write_http1_to(write_buf);
    let _ = tokio::time::timeout(limits.write_timeout, stream.write_all(&write_buf[..])).await;
    let _ = stream.shutdown_within(limits.write_timeout).await;
    discard_after_close(stream, temp_buf, limits.read_timeout).await;
}

/// Refuse the request this connection can no longer hold, and make sure the client reads the
/// refusal.
///
/// A client that trips a byte budget is usually still *sending*. Measured 2026-10-26 with the
/// default limits: a chunked upload of 400 000 payload bytes in one-byte chunks is 2,400,000 wire
/// bytes against a connection budget of `max_header_bytes + max_body_bytes` = 2,105,344, so
/// hundreds of kilobytes are still queued in this socket's receive queue when the `413` is
/// written. Closing over unread received bytes makes Windows reset the connection, and the client
/// then reads **nothing** for a request this server had already decided about (`os error 10053`
/// after ~140 ms, where a smaller overshoot that finished sending before the refusal did read its
/// `413`). So the answer goes out first, then the FIN — a client holding its answer knows the
/// exchange is over and stops queueing more — and only then does the socket discard whatever the
/// peer already sent.
///
/// Draining is bounded three ways so it cannot become the attack the budget exists to prevent: the
/// refused blocks are handed back *before* the wait, so those megabytes stop being resident
/// immediately (the guard's registration is released a moment later, at the loop tail, when the
/// task returns); the discard allocates nothing, because every pass reads into the caller's fixed
/// 8 KiB read buffer and throws it away; and the wait is bounded by the same `read_timeout` the
/// receive loop already applies to a request that has not finished arriving - so a client that
/// keeps sending junk pins a task for no longer than one that trickles a legitimate request - with
/// each pass waiting only the discard's quiet window, so a client that has stopped sending is
/// released long before the session deadline.
///
/// Three tests, one per claim. `an_over_budget_chunked_upload_is_still_answered_with_413` reads
/// the status line of a 2.4 MB-wire upload refused by the static bound, and fails with `os error
/// 10053` (or reads an empty response) without the drain.
/// `a_buffer_limit_refusal_finishes_the_exchange_without_waiting_for_the_client` holds its half of
/// the socket open after the refusal and must still see the FIN inside 2 s, which is what pins the
/// FIN-before-drain order. `a_memory_budget_refusal_reaches_a_client_that_is_still_sending` pins
/// the same refusal at the re-price site — its status line, `Connection: close`, that the handler
/// never ran, and the completed-not-cancelled tallying; measured on this tree it also caught the
/// missing drain in 3 of 4 repeats, so it is the weaker of the two delivery tests and is not the
/// one the drain is claimed on. That no bytes are resident during the drain is argued from dropping
/// a `BytesMut`, not measured: no test samples RSS.
pub(crate) async fn refuse_over_budget(
    stream: &mut crate::transport::Stream,
    conn_buf: &mut BytesMut,
    chunked_body: &mut aether_http::parser::ChunkedBodyDecoder,
    write_buf: &mut BytesMut,
    temp_buf: &mut [u8],
    limits: &ServerLimits,
) {
    let mut err_res = Response::status(413, aether_http::response::canonical_reason(413));
    err_res.headers.push(("Connection", "close".into()));
    write_buf.clear();
    err_res.write_http1_to(write_buf);
    // The refusal makes these bytes worthless, so drop them before waiting rather than holding a
    // full request buffer through the drain.
    *conn_buf = BytesMut::new();
    *chunked_body = aether_http::parser::ChunkedBodyDecoder::new();
    let _ = tokio::time::timeout(limits.write_timeout, stream.write_all(&write_buf[..])).await;
    let _ = stream.shutdown_within(limits.write_timeout).await;
    discard_after_close(stream, temp_buf, limits.read_timeout).await;
}

/// Keep a live connection's memory registration equal to `CONN_BASE_MEMORY` plus the bytes
/// it currently holds, plus `extra` — per-request headroom the socket does not hold yet but
/// the next phase (e.g. a WebSocket session's reassembly buffers) will.
/// Reserving `max_header_bytes + max_body_bytes` for the whole life of
/// every socket made the memory budget the real connection ceiling — a 256 MiB budget
/// admitted 126 sockets while `max_connections` said 10 000, and 99 % of them were idle
/// keep-alive sockets holding a few hundred bytes.
///
/// Callers pass what the buffer *reserves*, not what it has written: `BytesMut` grows by
/// doubling, so a 1.5 MiB body sits in a 2 MiB block and only the block is real RSS. The
/// socket's base charge is therefore only its task and buffer overhead.
pub(crate) fn reprice_conn_memory(
    guard: &Option<crate::scheduling::AdmissionGuard>,
    charged: u64,
    buffered: u64,
    extra: u64,
) -> Reprice {
    let Some(g) = guard else {
        return Reprice::Unchanged;
    };
    let want = CONN_BASE_MEMORY
        .saturating_add(buffered)
        .saturating_add(extra);
    if want == charged {
        return Reprice::Updated(charged);
    }
    let delta = if want > charged {
        (want - charged) as i64
    } else {
        -((charged - want) as i64)
    };
    if g.adjust_memory(delta) {
        Reprice::Updated(want)
    } else {
        Reprice::OverBudget
    }
}

/// Combine repeated field lines for a list-valued header (RFC 9110 §5.3).
#[cfg(any(feature = "compression", test))]
pub(crate) fn header_value_multi<'a>(
    headers: &'a HeaderStore,
    name: &str,
) -> Option<std::borrow::Cow<'a, str>> {
    // `header_multi` is keyed by the lowercased field name, so a caller that already passes a
    // lowercase literal - every framework caller does - needs no temporary to look it up.
    let hit = match headers.get(name) {
        Some(values) => values,
        None => headers.get(&name.to_ascii_lowercase())?,
    };
    // One field line is the common case and is already contiguous in the store's value buffer;
    // joining it would copy it for nothing.
    match hit.len() {
        1 => Some(std::borrow::Cow::Borrowed(hit.first().unwrap_or_default())),
        _ => Some(std::borrow::Cow::Owned(hit.join(", "))),
    }
}

/// True when the comma-separated `Connection` header lists `token` (RFC 9110 §5.3, §7.3.1).
/// The whole field value must NOT be compared atomically: clients legitimately send
/// `Connection: keep-alive, close` or `Connection: close, TE`, and an atom check would
/// silently miss the `close` directive, wrongly keeping the socket alive. The token match is
/// case-insensitive with surrounding OWS trimmed, exactly as the ABNF `connection = #token`
/// grammar requires.
pub(crate) fn connection_has_token(headers_multi: &HeaderStore, token: &str) -> bool {
    let Some(values) = headers_multi.get("connection") else {
        return false;
    };
    values.iter().any(|v| {
        v.split(',')
            .map(|t| t.trim_matches(|c| c == ' ' || c == '\t'))
            .any(|t| t.eq_ignore_ascii_case(token))
    })
}

/// The first `Try:` line of an E1001 bind failure: move to a free port instead.
///
/// The alternative port is derived from the one that failed, so the advice is about the
/// configuration the process actually used.
pub(crate) fn port_change_advice(port: u16) -> String {
    format!(
        "Change port via AETHER_PORT environment variable (e.g. AETHER_PORT={})",
        port.saturating_add(1)
    )
}

/// The `Try:` lines that find and stop whatever holds this port.
///
/// Both halves of the old line were wrong in different ways. It named `lsof` and `xargs kill`,
/// commands that do not exist on Windows, which is the only platform this tree builds and runs on,
/// and it named port 3000 even when a different port failed — so the one instruction a reader could
/// not ignore was one that reader's shell cannot execute, about a port they never configured.
///
/// The Windows pair filters `netstat` to `LISTENING` rows because that is what makes it a holder:
/// the first version of this advice printed `netstat -ano | findstr :<port>`, and against a server
/// that had just been probed it returned two rows — the listener plus a `TIME_WAIT` client
/// connection to that port whose PID column is 0. A reader following that output would have been
/// told to kill PID 0, which is the System process.
pub(crate) fn port_holder_advice(port: u16) -> Vec<String> {
    if cfg!(windows) {
        vec![
            format!("Find what holds it: netstat -ano | findstr LISTENING | findstr :{port}"),
            "Stop it: taskkill /PID <pid> /F, the PID being the last column above".into(),
        ]
    } else {
        vec![format!(
            "Kill conflicting process: lsof -ti:{port} | xargs kill -9"
        )]
    }
}

/// Parse a `listen` address into the configuration's host and port.
///
/// Splitting on the first `:` broke every IPv6 literal (`[::1]:3000` became host `[` and
/// port ``). Parse the bracketed form explicitly and otherwise take the last colon, which
/// is the port in both `host:port` and bare `::1:3000`.
///
/// A non-empty but unparseable port is a configuration mistake and must surface, not
/// silently fall back to the default port — the server would otherwise start listening
/// somewhere the caller never asked for.
pub(crate) fn apply_listen_addr(config: &mut AetherConfig, addr: &str) -> Result<(), String> {
    let (host, port) = if let Some(rest) = addr.strip_prefix('[') {
        match rest.split_once("]:") {
            Some((h, p)) => (Some(h), p),
            None => (Some(rest.trim_end_matches(']')), ""),
        }
    } else if addr.matches(':').count() > 1 {
        // An unbracketed address holding more than one colon is an IPv6 literal and its
        // port is unrecoverable: `::1:3000` is itself a valid address, so splitting on the
        // last colon would bind `::` on port 1 — somewhere the caller never asked for.
        // A port with an IPv6 literal must use the bracketed form handled above.
        (Some(addr), "")
    } else {
        match addr.rsplit_once(':') {
            Some((h, p)) => (Some(h), p),
            // A colon-less address is all digits only in the conventional bare-port
            // form (`"3000"`); otherwise it is a host and the port stays default.
            None if !addr.is_empty() && addr.bytes().all(|b| b.is_ascii_digit()) => (None, addr),
            None => (Some(addr), ""),
        }
    };

    if let Some(h) = host
        && !h.is_empty()
    {
        config.host = h.to_string();
    }
    if !port.is_empty() {
        let p: u16 = port.parse().map_err(|_| {
            format!(
                "Aether: invalid port '{port}' in listen address '{addr}'; expected a number in 0..=65535"
            )
        })?;
        config.port = p;
    }
    Ok(())
}

/// Wait for the platform shutdown signal: `Ctrl+C` everywhere, plus `SIGTERM` on Unix.
pub(crate) async fn wait_for_shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        let mut sigterm = match signal(SignalKind::terminate()) {
            Ok(sig) => sig,
            Err(e) => {
                eprintln!("Failed to install SIGTERM handler: {}", e);
                match signal::ctrl_c().await {
                    Ok(_) => eprintln!("\n⚡ Received Ctrl+C, initiating graceful shutdown..."),
                    Err(e) => eprintln!("Failed to listen for Ctrl+C: {}", e),
                }
                return;
            }
        };

        tokio::select! {
            result = signal::ctrl_c() => {
                match result {
                    Ok(_) => eprintln!("\n⚡ Received Ctrl+C, initiating graceful shutdown..."),
                    Err(e) => eprintln!("Failed to listen for Ctrl+C: {}", e),
                }
            }
            _ = sigterm.recv() => {
                eprintln!("\n⚡ Received SIGTERM, initiating graceful shutdown...");
            }
        }
    }

    #[cfg(not(unix))]
    {
        match signal::ctrl_c().await {
            Ok(_) => eprintln!("\n⚡ Received Ctrl+C, initiating graceful shutdown..."),
            Err(e) => eprintln!("Failed to listen for Ctrl+C: {}", e),
        }
    }
}
