# hamza-aether-request-lifecycle — Aether Request Lifecycle

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`

## 1. End-to-end flow

```
1. TcpListener::accept()                          app.rs / transport.rs
2. transport::establish()                         transport.rs:179
   - peek first bytes (bounded by first_byte_timeout)
   - classify(): TLS record / h2 preface / HTTP/1 fallback
   - optional TLS handshake (tokio-rustls, bounded by handshake_timeout)
   - optional h2c preface (only if enable_h2c)
   → returns (Stream, Frontend::Http1 | Frontend::Http2)
3. Frontend-specific loop reads socket bytes
4. HTTP parser (httparse) parses request head      http/parser.rs
5. ServiceCore::serve()                           serve.rs:313
   - request id, log path copy
   - close-after-response semantics (HTTP/1.x only)
   - RadixRouter::find(method, path)               aether-router trie
   - HEAD→GET fallback
   - host allow-list → rate limit → CSRF (cost-ordered)
   - OPTIONS *, CONNECT 501, CORS preflight, generic OPTIONS
   - route to handler / WebSocket upgrade / 404/405
   - CSP nonce generated only for dispatched markup
   - post_process(): X-Request-ID, CORS, CSRF cookie, security headers,
                     compression, connection-close inference, access log
6. dispatch()                                     serve.rs:953
   - optional scheduling admission (503 on overflow)
   - RequestContext built from RequestParts
   - handler run inline with poll_catching_unwind (panic → 500)
   - select on: handler done, deadline (504), peer-gone, body progress
7. Frontend writes response bytes to socket
8. Connection returns to keep-alive or closes
```

## 2. Connection acceptance and classification

`transport::establish()` (`transport.rs:179`) performs non-consuming `peek()` on the socket to classify the protocol without consuming bytes:

- `Greeting::Tls` — first bytes `0x16 0x03 xx` → tokio-rustls handshake → ALPN decides h2 vs h1
- `Greeting::H2Preface` — 24-byte `PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n` → Frontend::Http2 (requires `enable_h2c`)
- `Greeting::Http1` — everything else → Frontend::Http1
- `Greeting::Empty` — EOF with no bytes → refused

Classification waits up to `CLASSIFY_RETRY_LIMIT=4` retries of 25ms each (`transport.rs:346-349`), then decides from bytes in hand. This bounds slowloris at the classification layer.

## 3. HTTP parsing

Parser (`http/src/parser.rs`) is built on `httparse` with strict RFC 9112 framing:

- `RequestView::parse()` — Content-Length only, borrowed slices from socket buffer
- `parse_request_head()` — streaming entry point, head-only, no body ceiling
- `parse_request_incremental()` — connection-loop entry, resumable `ChunkedBodyDecoder` state
- `parse_request()` — whole-buffer convenience

Smuggling protections (VERIFIED):
- Duplicate `Content-Length` → `MalformedRequest` (CL.TE)
- `Transfer-Encoding` + `Content-Length` together → `MalformedRequest` (TE.CL)
- `Transfer-Encoding` without chunked → `MalformedRequest`
- Duplicate `Host` → `MalformedRequest`
- Obfuscated TE spellings (extra spaces, mixed case, `identity, chunked`) → rejected

`ChunkedBodyDecoder` (`http/src/parser.rs:882`) maintains resumable decode state across reads so each wire byte is parsed exactly once — no O(n²) re-decoding.

## 4. Request representation

`RequestParts` (`app.rs:553`) is the protocol-independent head:
- `raw_uri: String`, `path: String`, `query_str: Option<String>`
- `method: Method` (bitmask representation in `http/method.rs`)
- `param_map: HashMap<String, String>` (percent-decoded captures)
- `header_multi: HeaderStore` (contiguous values + interned names)
- `body: Bytes` (owned copy for buffered requests)
- `body_stream: Option<RequestBody>` (lane for streamed requests)
- `request_id: String`, `request_serial: u64`
- `peer_addr: Option<SocketAddr>`
- `extensions: Extensions` (middleware-attached values)

`RequestContext` (`app.rs:632`) wraps `RequestParts` plus `state: Arc<AppStateContainer>` and optional `scoped_state`. Built via `RequestContext::from_parts()`.

## 5. Handler dispatch

`dispatch()` (`serve.rs:953`):
1. Clones `HandlerEntry` (`Arc`)
2. Computes `body_mem = parts.body.len() + 16_384` for admission
3. Optional `SchedulingLayer::admit(NewJob::handler(body_mem))` → 503 on queue/memory overflow
4. Builds `RequestContext`, attaches extension charge
5. Optionally inserts CSP nonce into extensions
6. Pins `handler.run(ctx)` and polls once (fast path)
7. If pending, arms handler deadline (`request_timeout`) + peer-watch + body select loop
8. On completion: maps Ok→response, Err→500, deadline→504, peer-gone→None (ClientGone)

Handler entry types (`handler.rs`):
- `HandlerEntry::Sync(SyncHandlerFn)` — sync closure, invoked directly
- `HandlerEntry::Async(AsyncHandlerFn)` — boxed async `Fn(RequestContext) -> BoxFutureResponse`

`Handler` trait (`handler.rs:63`) implemented for tuples up to 4 args:
- `()`, `(E1,)`, `(P1, E2)`, `(P1, P2, E3)`, `(P1, P2, P3, E4)`
- Parts-before-last implement `FromRequestParts`; last implements `FromRequest`
- Short-circuits with rejection response on first extraction failure

## 6. Response construction and writing

`Response` (`http/src/response.rs`):
- `status: u16`, `status_text: &'static str`
- `headers: ResponseHeaders` (`SmallVec<[(&'static str, Cow<'static, str>); 2]>`)
- `body: Bytes`, `stream: Option<BodyStream>`

Constructors: `ok()`, `json()`, `text()`, `html()`, `bytes()`, `status()`, `redirect()`, `stream()`, `stream_with_length()`, `file()` (blocking `std::fs::read`).

`write_http1_to()` (`response.rs:413`) is the sole framing authority:
- Derives `Content-Length` from `body.len()` (ignores caller-set `Content-Length`)
- Suppresses caller-set `Transfer-Encoding` (response-splitting prevention)
- Sanitizes header values (CR/LF/NUL stripped)
- Writes `Date` via thread-local cache (one format per second per thread)
- HTTP/1.0 vs 1.1 version echo per request version

## 7. Connection close semantics

Computed in `serve()` (`serve.rs:364-376`):
- HTTP/2: never close-after-response (Connection header invalid on h2)
- HTTP/1.0: close unless `keep-alive` requested
- HTTP/1.1: persist unless `Connection: close` requested

A response can upgrade close to true if it carries `Connection: close` (`post_process`, `serve.rs:1171-1181`).

## 8. Timeouts and cancellation

| Timeout | Role | Source |
|---|---|---|
| `first_byte_timeout` | First byte of connection | `transport::establish()` |
| `handshake_timeout` | TLS handshake | `transport::establish()` |
| `read_timeout` (5s) | Header/body read idle | `ServerLimits::read_timeout` |
| `receive_timeout` (30s) | Whole request arrival | `ServerLimits::receive_timeout` |
| `request_timeout` (30s) | Handler execution | `ServerLimits::request_timeout` |
| `response_time` (10s) | Response write | `AetherConfig::max_response_time` |
| `keep_alive_timeout` (60s) | Idle keep-alive | `AetherConfig::keep_alive_timeout` |

Handler deadline is a `tokio::time::sleep(request_timeout)` polled in the same select as peer-gone and body progress. Deadline expiry → 504 Gateway Timeout.

## 9. Error handling

`IntoResponseError` (`app.rs:159`) requires `error_status() -> u16`. The blanket `Result<T, E>: IntoResponse` impl:
- `Ok` → value's response
- `Err` → declared status if in 400..=599, else 500 with `E5002`
- 5xx with no detail → redacted, sent to error reporter

Panic handling via `poll_catching_unwind` → 500.

## 10. Open questions / needs verification

- Exact `AetherServer::serve_with_shutdown` signal-handling path (referenced in mission but not yet located in inspected files)
- HTTP/2 frontend request path (h2.rs not deep-read)
- TLS handshake integration with `ServiceCore`
- WebSocket upgrade handoff from `serve()` to frontend raw stream

## Related findings

- SEC-001: parser/limits smuggling/budget posture
- HTTP-002: streamed one-slot lane + repricing
- PERF-004: router params clone on match
- DX-001: handler/extractor arity limited
