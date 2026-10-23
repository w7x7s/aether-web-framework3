//! The HTTP/2 frontend: `h2`'s stream machinery wired onto the same [`ServiceCore`] that
//! answers HTTP/1.
//!
//! Scope, stated exactly: HTTP/2 is reachable **over TLS with ALPN `h2`**, and over plaintext
//! only when the operator opts in with [`crate::app::AetherApp::enable_h2c`] (RFC 9113 §3.3
//! *prior knowledge* — cleartext HTTP/2 has no negotiation, so nothing but that flag tells this
//! server the client meant it). A WebSocket upgrade cannot arrive here on either path.
//!
//! Two facts about `h2` shape the whole design:
//!
//! * `server::Connection` is neither `Clone` nor a `Future`. `accept()` *is* the driver:
//!   operating on a `SendStream` or `RecvStream` while nobody polls the connection makes no
//!   progress at all. So this loop must never await a handler — every stream goes to its own
//!   task and the loop returns to `accept()` immediately.
//! * The connection must keep being polled until it reports closed, and only then be dropped.
//!   Shutdown therefore starts with `graceful_shutdown()` (a GOAWAY), keeps accepting and
//!   polling while in-flight streams finish, and releases the connection afterwards.
//!
//! What is deliberately left to `h2`: the stream state machine, HPACK, framing, flow-control
//! accounting, PING and SETTINGS. What is ours: the translation. The pseudo-header view `h2`
//! hands over becomes the same `RequestParts` HTTP/1 produces, connection-specific fields never
//! reach the wire, and both frontends answer one request identically because they call one
//! implementation.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::{Bytes, BytesMut};
use h2::server::SendResponse;
use h2::RecvStream;
use http::{HeaderName, HeaderValue, StatusCode};

use aether_http::limits::ServerLimits;
use aether_http::method::Method;
use aether_http::response::{http_date_now, sanitize_field_value, status_forbids_body};
use aether_http::response::Response as AetherResponse;
use aether_scheduler::JobId;

use crate::app::{HeaderLines, RequestParts};
use crate::serve::{Head, ServeOutcome, ServiceCore, Version};
use crate::transport::Stream;

/// What one live HTTP/2 stream reserves against the scheduler's memory budget before it has
/// buffered anything: the `h2` stream record, its flow-control accounting, and the cost of a
/// request head and a response head.
///
/// Deliberately not the largest body the stream could reach. Body bytes are charged as they
/// arrive ([`StreamCharge::buffer_set`]), which is the rule HTTP/1 already applies to an idle
/// keep-alive socket: a connection pays for what it holds, not for what it might be asked to
/// hold.
const STREAM_BASE_MEMORY: u64 = 16 * 1024;

/// Field names HTTP/2 does not allow on the wire. RFC 9113 §8.2.2 forbids connection-specific
/// fields in both directions, and the two directions are enforced by different code.
///
/// Outbound: this list drops them, because `h2` answers one with a `malformed headers` user error
/// that resets the stream — an HTTP/1 handler that legitimately put `Connection: close` on a 504
/// must not destroy the same response over h2 by doing it again.
///
/// Inbound needs no check here: `h2` rejects the field before the handler ever sees the head.
/// Proven with a HEADERS block serialised by hpack and framed by hand, which is the only way to
/// get it onto the wire at all (python-h2 silently drops these names even with outbound validation
/// off, so a client library reports a false 200). `connection`, `keep-alive`, `transfer-encoding`,
/// `upgrade` and a non-`trailers` `te` each came back as RST_STREAM with no HEADERS frame, while
/// `te: trailers` reached the handler untouched.
const FORBIDDEN_FIELDS: [&str; 6] = [
    "connection",
    "keep-alive",
    "proxy-connection",
    "te",
    "transfer-encoding",
    "upgrade",
];

/// Serve one HTTP/2 connection until peer or server is done with it.
///
/// `conn_job` is the scheduler registration of the *connection*. Each accepted stream re-prices
/// it with what that stream actually holds, the way the HTTP/1 loop re-prices its read buffer.
/// The connection's guard itself stays owned by the caller, which is the only thing that can
/// say whether the job completed or was cancelled.
pub(crate) async fn serve(
    stream: Stream,
    core: Arc<ServiceCore>,
    peer: SocketAddr,
    conn_job: Option<JobId>,
    mut shutdown: tokio::sync::watch::Receiver<bool>,
) {
    let limits = Arc::clone(&core.limits);
    // The handshake reads the 24-byte preface and the peer's first SETTINGS frame. Bounding it
    // with the same budget the HTTP/1 loop gives a connection that has not spoken yet is what
    // stops a client that finishes the transport setup — TLS and ALPN, or a plaintext preface on
    // an h2c port — and then says nothing from holding this task, its permit and its scheduler
    // registration forever. Dropping the future here is safe by construction: the stream goes
    // with it and the connection is over, so no half-consumed framing is reused.
    let mut conn = match tokio::time::timeout(
        limits.read_timeout,
        builder(&limits).handshake::<Stream, Bytes>(stream),
    )
    .await
    {
        Ok(Ok(conn)) => conn,
        // The preface never arrived, or the peer is not speaking HTTP/2. Nothing was served and
        // there is no framing left to answer; the socket goes with the handshake.
        Ok(Err(_)) | Err(_) => return,
    };

    let mut streams: tokio::task::JoinSet<()> = tokio::task::JoinSet::new();
    let mut served_any = false;
    let mut draining = false;

    loop {
        while streams.try_join_next().is_some() {}

        if !draining && *shutdown.borrow_and_update() {
            conn.graceful_shutdown();
            draining = true;
        }

        // Before the first request this connection is a slowloris candidate and `read_timeout`
        // bounds it; between keep-alive requests it is an idle socket on `keep_alive_timeout`;
        // while draining it gets the same budget the listener gives a draining socket.
        let wait = if draining {
            drain_budget(&limits)
        } else if served_any {
            limits.keep_alive_timeout
        } else {
            limits.read_timeout
        };

        let accepted = tokio::select! {
            biased;
            _ = shutdown.changed(), if !draining => {
                conn.graceful_shutdown();
                draining = true;
                continue;
            }
            got = tokio::time::timeout(wait, conn.accept()) => got,
        };

        match accepted {
            // Nobody answered in the whole window, the peer closed, or the connection faulted.
            // In all three cases there is nothing further to drive.
            Err(_) | Ok(None) | Ok(Some(Err(_))) => break,
            Ok(Some(Ok((request, mut response)))) => {
                served_any = true;
                let core = Arc::clone(&core);
                streams.spawn(async move {
                    let mut charge = Charge::acquire(&core, conn_job);
                    if let Charge::Refused = charge {
                        // The budget will not cover a stream. Refusing it with a protocol-valid
                        // 503 is the whole point of accounting: the connection, its already
                        // running streams, and the handler slots they hold stay untouched.
                        send(
                            &mut response,
                            Method::Get,
                            over_budget(),
                        );
                        return;
                    }
                    serve_request(core, peer, request, response, &mut charge).await;
                });
            }
        }
    }

    // In-flight streams get the drain budget; stragglers are aborted. Their `StreamCharge`
    // releases on drop either way, so the budget never keeps accounting for work that stopped
    // running.
    let budget = drain_budget(&limits);
    if tokio::time::timeout(budget, async { while streams.join_next().await.is_some() {} })
        .await
        .is_err()
    {
        streams.shutdown().await;
    }
}

/// How long a draining connection may take, mirroring the listener's own bound.
fn drain_budget(limits: &ServerLimits) -> Duration {
    limits.keep_alive_timeout.min(Duration::from_secs(30))
}

/// The settings this server advertises. Each maps a limit the framework already enforces on
/// HTTP/1 onto the protocol mechanism that enforces it for nothing over HTTP/2.
fn builder(limits: &ServerLimits) -> h2::server::Builder {
    let mut b = h2::server::Builder::new();
    // RFC 9113 §6.5.2: the peer must not open more streams than this, and `h2` resets the
    // overflow with REFUSED_STREAM before any task or buffer exists. The per-stream memory
    // re-pricing is the second bound, the one that reacts to what streams actually hold.
    b.max_concurrent_streams(limits.max_concurrent_streams);
    // The header byte budget, advertised *and* used as the decoder's cap: an oversized header
    // list earns a 431 from `h2` itself, before this module sees the request.
    b.max_header_list_size(limits.max_header_bytes as u32);
    b
}

/// Route, dispatch and answer one HTTP/2 stream.
///
/// Both frontends answer one request identically because they call one implementation.
async fn serve_request(
    core: Arc<ServiceCore>,
    peer: SocketAddr,
    request: http::Request<RecvStream>,
    mut response: SendResponse<Bytes>,
    charge: &mut Charge,
) {
    let limits = Arc::clone(&core.limits);
    let (parts, mut body) = request.into_parts();

    let Some(method) = Method::from_bytes(parts.method.as_ref().as_bytes()) else {
        // The HTTP/1 request line rejects an unknown method token the same way, and the router
        // cannot hold a route for a method the framework cannot name.
        send(&mut response, Method::Get, AetherResponse::status(400, "Bad Request"));
        return;
    };

    // A stream whose body never finishes is the h2 form of a trickling upload: bounded by the
    // same request timeout that bounds the HTTP/1 receive phase.
    let deadline = Instant::now() + limits.request_timeout;
    let stream_charge = match charge {
        Charge::Held(c) => Some(c),
        _ => None,
    };
    let body_bytes = match read_body(&mut body, &limits, deadline, stream_charge).await {
        Ok(bytes) => bytes,
        Err(refusal) => {
            send(&mut response, method, refusal.into_response());
            return;
        }
    };

    let Some((headers, header_multi)) = header_maps(&parts, &limits) else {
        // More field lines than `max_headers_count`. HTTP/1 answers this with 431, not 400.
        send(
            &mut response,
            method,
            AetherResponse::status(431, "Request Header Fields Too Large"),
        );
        return;
    };

    let path = parts.uri.path().to_string();
    let query_str = parts.uri.query().map(str::to_string);
    let raw_uri = match &query_str {
        Some(q) => format!("{path}?{q}"),
        None => path.clone(),
    };

    let outcome = core
        .serve(Head {
            parts: RequestParts {
                raw_uri,
                path,
                query_str,
                method,
                param_map: HashMap::new(),
                headers,
                header_multi,
                body: body_bytes,
                request_id: crate::app::next_request_id(),
                peer_addr: Some(peer),
                extensions: crate::extensions::Extensions::new(),
            },
            version: Version::Http2,
            peer,
            // RFC 9113 §8.1: HTTP/2 has no Upgrade mechanism, so the core answers a WebSocket
            // route with 400 instead of emitting a 101 that would mis-frame the stream.
            allows_upgrade: false,
        })
        .await;

    match outcome {
        ServeOutcome::Response { response: out, .. } => send(&mut response, method, out),
        ServeOutcome::WebSocketUpgrade { .. } => {
            // Unreachable by construction: `allows_upgrade: false` makes the core produce a 400
            // response. Landing here would mean the core changed underneath this frontend, and a
            // raw-stream handover onto a multiplexed stream is not something that can be
            // attempted half-heartedly.
            send(&mut response, method, AetherResponse::status(500, "Internal Server Error"));
        }
    }
}

/// Why a request body was not accepted.
enum Refusal {
    /// More body than `max_body_bytes`, or more than the memory budget would cover.
    TooLarge,
    /// The body stopped arriving inside `request_timeout`, or the peer reset the stream.
    Stalled,
}

impl Refusal {
    fn into_response(self) -> AetherResponse {
        match self {
            Refusal::TooLarge => AetherResponse::status(413, "Payload Too Large"),
            Refusal::Stalled => AetherResponse::status(408, "Request Timeout"),
        }
    }
}

/// Read the request body, bounded by the framework's body budget.
///
/// A refusal abandons the stream instead of draining what is left of it: `h2` ends the stream on
/// its side, and the response the caller sends next belongs to that same stream only. That the
/// connection keeps serving afterwards is not assumed here — it is asserted, by
/// `a_body_over_the_budget_is_413_and_the_connection_still_works` and
/// `a_body_over_the_limit_is_413_when_the_limit_is_crossed_mid_stream`.
async fn read_body(
    body: &mut RecvStream,
    limits: &ServerLimits,
    deadline: Instant,
    charge: Option<&mut StreamCharge>,
) -> Result<Bytes, Refusal> {
    let mut buf = BytesMut::new();
    let mut charge = charge;
    loop {
        let chunk = match deadline.checked_duration_since(Instant::now()) {
            None => return Err(Refusal::Stalled),
            Some(remaining) => match tokio::time::timeout(remaining, body.data()).await {
                Err(_elapsed) => return Err(Refusal::Stalled),
                Ok(None) => break,
                // The peer reset the stream, or a frame of theirs was invalid. The response is
                // already unwatchable, but the body it sent is complete as far as we can tell.
                Ok(Some(Err(_))) => return Err(Refusal::Stalled),
                Ok(Some(Ok(bytes))) => bytes,
            },
        };
        if buf.len() + chunk.len() > limits.max_body_bytes {
            return Err(Refusal::TooLarge);
        }
        let taken = chunk.len();
        buf.extend_from_slice(&chunk);
        drop(chunk);
        // Releasing receive capacity is the application's job: `RecvStream::drop` clears the
        // buffer, it does not credit the peer. A server that never calls this reads exactly one
        // receive window (64 KiB by default) and then waits forever for bytes the client is no
        // longer allowed to send — which is why an upload larger than the window used to arrive as
        // a 408 at `request_timeout` instead of being served or refused on its size.
        if body.flow_control().release_capacity(taken).is_err() {
            return Err(Refusal::Stalled);
        }
        // Charge the block this stream now reserves, the way the HTTP/1 loop re-prices its
        // socket buffer. A budget that cannot cover it sheds this stream, never the server.
        if let Some(c) = charge.as_mut() {
            if !c.buffer_set(buf.capacity() as u64) {
                return Err(Refusal::TooLarge);
            }
        }
    }
    Ok(buf.freeze())
}

/// Build the two header stores the core reads, from the header block `h2` decoded.
///
/// The rules are copied from the HTTP/1 path on purpose: ASCII-lowercase keys in the multi
/// store, first line wins in the single store, so a handler and a security decision cannot see
/// different header sets depending on which protocol arrived on the wire.
///
/// One job happens here that HTTP/1 does not need: HTTP/2 carries the target in the `:authority`
/// pseudo-header, which `http` folds into the URI rather than the header map. A server that left
/// `host` unset would fail its own `HostValidation` and hand every legitimate h2 client a 421 for
/// a request that was perfectly formed.
///
/// `None` means more field lines than `max_headers_count`.
fn header_maps(
    parts: &http::request::Parts,
    limits: &ServerLimits,
) -> Option<(HashMap<String, String>, HashMap<String, HeaderLines>)> {
    let mut headers: HashMap<String, String> = HashMap::with_capacity(parts.headers.len());
    let mut header_multi: HashMap<String, HeaderLines> = HashMap::with_capacity(parts.headers.len());

    let mut lines = 0usize;
    // `HeaderMap::iter` yields one item per value, so repeated lines are counted individually —
    // the per-line work bound `max_headers_count` is meant to be.
    for (name, value) in parts.headers.iter() {
        lines += 1;
        if lines > limits.max_headers_count {
            return None;
        }
        let key = name.as_str().to_ascii_lowercase();
        let value = String::from_utf8_lossy(value.as_bytes()).into_owned();
        let first = !header_multi.contains_key(&key);
        header_multi.entry(key.clone()).or_default().push(value.clone());
        if first {
            headers.insert(key, value);
        }
    }

    if !header_multi.contains_key("host") {
        if let Some(authority) = parts.uri.authority() {
            let authority = authority.as_str().to_string();
            headers.insert("host".to_string(), authority.clone());
            let mut lines: HeaderLines = Default::default();
            lines.push(authority);
            header_multi.insert("host".to_string(), lines);
        }
    }

    Some((headers, header_multi))
}

/// Write the core's response onto the stream.
///
/// Returns quietly on any `h2` error: a stream the peer reset, or a connection already closed, is
/// a response nobody is waiting for.
fn send(response: &mut SendResponse<Bytes>, method: Method, out: AetherResponse) {
    let status = StatusCode::from_u16(out.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut builder = http::Response::builder().status(status);

    for (name, value) in &out.headers {
        let lower = name.to_ascii_lowercase();
        // `content-length` is recomputed from the payload below; a connection-specific field
        // would make `h2` reset the whole stream instead of dropping the one header.
        if FORBIDDEN_FIELDS.contains(&lower.as_str()) || lower == "content-length" {
            continue;
        }
        let Some(name) = HeaderName::from_bytes(name.as_bytes()).ok() else {
            // A field name that is not a valid token cannot go on an HTTP/2 wire at all. The
            // HTTP/1 emitter would have written it raw and desynchronised the socket, so
            // dropping it is the strictly safer half of a divergence worth knowing about.
            continue;
        };
        // RFC 9110 §5.5 forbids CR, LF and NUL inside a field value. The HTTP/1 emitter strips
        // them on the way out; `HeaderValue` would reject the entire field for one byte.
        let sanitized = sanitize_field_value(value);
        let Ok(value) = HeaderValue::from_bytes(sanitized.as_bytes()) else {
            continue;
        };
        builder = builder.header(name, value);
    }

    let body_len = out.body.len();
    // A status that forbids a body must drop the payload, not only its length — the same rule
    // the HTTP/1 emitter applies, and the reason `status_forbids_body` is shared.
    let forbids_body = status_forbids_body(out.status);
    // HEAD earns the GET's framing, Content-Length included, and no payload (RFC 9110 §9.3.2).
    let carries_payload = !forbids_body && method != Method::Head && body_len > 0;

    let supplied_date = out
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("date"));
    let (mut head, _) = match builder.body(()) {
        Ok(res) => res.into_parts(),
        Err(_) => return,
    };
    if !supplied_date {
        if let Ok(value) = HeaderValue::from_bytes(http_date_now().as_bytes()) {
            head.headers.insert("date", value);
        }
    }
    if !forbids_body {
        head.headers.insert("content-length", HeaderValue::from(body_len));
    }

    let mut sender = match response.send_response(http::Response::from_parts(head, ()), !carries_payload) {
        Ok(sender) => sender,
        Err(_) => return,
    };
    if carries_payload {
        let _ = sender.send_data(out.body, true);
    }
}

/// A response the frontend produces when the scheduler refuses to size a new stream.
fn over_budget() -> AetherResponse {
    let mut response = AetherResponse::status(503, "Service Unavailable");
    response.add_header("Retry-After", "1");
    response
}

/// One live stream's registration against the scheduler's memory budget, and the three states
/// acquiring it can end in.
pub(crate) enum Charge {
    /// Scheduling is not configured for this server: nothing to re-price, nothing to shed on.
    Untracked,
    Held(StreamCharge),
    /// The budget would not cover the stream's reservation. The caller answers 503 and drops the
    /// stream before it can allocate a body buffer.
    Refused,
}

impl Charge {
    fn acquire(core: &Arc<ServiceCore>, conn_job: Option<JobId>) -> Charge {
        let Some(layer) = core.scheduling.as_ref() else {
            return Charge::Untracked;
        };
        // Without a connection job there is no registration to grow: the connection was accepted
        // on the unscheduled path, so a stream on it is accounted like one there.
        let Some(conn_job) = conn_job else {
            return Charge::Untracked;
        };
        if layer.adjust_memory(conn_job, STREAM_BASE_MEMORY as i64) {
            Charge::Held(StreamCharge {
                layer: Arc::clone(layer),
                conn_job,
                held: STREAM_BASE_MEMORY,
            })
        } else {
            Charge::Refused
        }
    }
}

/// Held by the stream task, so a handler panic, a client reset, or the drain timeout all release
/// the registration through `Drop` — the no-orphan rule the connection and handler guards follow.
pub(crate) struct StreamCharge {
    layer: Arc<crate::scheduling::SchedulingLayer>,
    conn_job: JobId,
    held: u64,
}

impl StreamCharge {
    /// Re-price this stream so its registration equals [`STREAM_BASE_MEMORY`] plus `buffered`
    /// — the block the body buffer currently *reserves*, not the bytes written into it.
    /// `false` means the budget refused, and the caller sheds the stream.
    ///
    /// A per-frame delta of the written length under-priced exactly the way HTTP/1 did before
    /// `conn_buffer_charge`: `Vec` growth is `max(2 * capacity, needed)`, so 1.5 MiB of body
    /// lives in a 2 MiB block and only the block is RSS.
    fn buffer_set(&mut self, buffered: u64) -> bool {
        let want = STREAM_BASE_MEMORY.saturating_add(buffered);
        if want == self.held {
            return true;
        }
        let delta = if want > self.held {
            (want - self.held) as i64
        } else {
            -((self.held - want) as i64)
        };
        if self.layer.adjust_memory(self.conn_job, delta) {
            self.held = want;
            true
        } else {
            false
        }
    }
}

impl Drop for StreamCharge {
    fn drop(&mut self) {
        if self.held != 0 {
            self.layer
                .adjust_memory(self.conn_job, -(self.held as i64));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(headers: &[(&str, &str)], uri: &str) -> http::request::Parts {
        let mut builder = http::Request::builder().uri(uri);
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        builder.body(()).expect("request head").into_parts().0
    }

    /// Every repeated line is retained, and the single store keeps the first — the same rule the
    /// HTTP/1 parser applies, which is what stops a handler and a security decision from seeing
    /// different header sets depending on the protocol.
    #[test]
    fn header_keys_are_lowercased_and_the_first_line_wins() {
        let (single, multi) = header_maps(
            &parts(
                &[("X-Marker", "first"), ("x-marker", "second"), ("Accept", "text/html")],
                "https://aether-h2.test/p",
            ),
            &ServerLimits::default(),
        )
        .expect("inside the line budget");

        assert_eq!(single.get("x-marker").map(String::as_str), Some("first"));
        assert_eq!(
            multi["x-marker"]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec!["first", "second"],
            "a repeated field line must not be silently merged or dropped"
        );
        assert_eq!(
            multi["accept"].iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["text/html"]
        );
        assert!(
            !single.contains_key("X-Marker"),
            "keys are stored lowercase, so a handler cannot miss on case"
        );
    }

    /// HTTP/2 carries the target in `:authority`, which the `http` crate folds into the URI and
    /// not into the header map. Without this fold, `HostValidation` would answer 421 to a
    /// perfectly valid h2 request.
    #[test]
    fn authority_becomes_the_host_the_policy_reads() {
        let (single, multi) = header_maps(
            &parts(&[], "https://aether-h2.test:8443/p"),
            &ServerLimits::default(),
        )
        .expect("inside the line budget");

        assert_eq!(
            single.get("host").map(String::as_str),
            Some("aether-h2.test:8443")
        );
        assert_eq!(
            multi["host"].iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["aether-h2.test:8443"]
        );
    }

    /// A client that sent both — which a conformant h2 client must not — gets the explicit field,
    /// the same one the HTTP/1 path would have honoured.
    #[test]
    fn an_explicit_host_beats_the_authority() {
        let (single, _) = header_maps(
            &parts(&[("host", "explicit.test")], "https://aether-h2.test/p"),
            &ServerLimits::default(),
        )
        .expect("inside the line budget");
        assert_eq!(single.get("host").map(String::as_str), Some("explicit.test"));
    }

    #[test]
    fn a_request_head_over_the_line_budget_is_refused() {
        let mut limits = ServerLimits::default();
        limits.max_headers_count = 2;
        assert!(
            header_maps(
                &parts(
                    &[("a", "1"), ("b", "2"), ("c", "3")],
                    "https://aether-h2.test/p"
                ),
                &limits
            )
            .is_none(),
            "the per-line bound has to bite on repeated lines too, not only on distinct names"
        );
    }

    /// A request with no authority and no `Host` gets neither: inventing one would let the host
    /// policy pass a request that names no server at all.
    #[test]
    fn a_head_with_no_host_and_no_authority_invents_neither() {
        let (single, _) = header_maps(
            &parts(&[("x", "1")], "/relative-only"),
            &ServerLimits::default(),
        )
        .expect("inside the line budget");
        assert!(
            !single.contains_key("host"),
            "got {:?}",
            single.get("host")
        );
    }
}
