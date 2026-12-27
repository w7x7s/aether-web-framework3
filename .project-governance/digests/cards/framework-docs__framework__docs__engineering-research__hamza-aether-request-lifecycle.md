# hamza-aether-request-lifecycle — Aether Request Lifecycle

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-request-lifecycle.md`
- role: framework-docs / kind: markdown / status: live
- size: 8.1 KiB, 165 line(s), sha256 `226aea9d5480`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:3`

## Headings

- # hamza-aether-request-lifecycle — Aether Request Lifecycle
- ## 1. End-to-end flow
- ## 2. Connection acceptance and classification
- ## 3. HTTP parsing
- ## 4. Request representation
- ## 5. Handler dispatch
- ## 6. Response construction and writing
- ## 7. Connection close semantics
- ## 8. Timeouts and cancellation
- ## 9. Error handling
- ## 10. Open questions / needs verification
- ## Related findings

## Key lines (verbatim)

- [decision] `Greeting::Empty` — EOF with no bytes → refused - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:47`
- [decision] Obfuscated TE spellings (extra spaces, mixed case, `identity, chunked`) → rejected - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:65`
- [decision] HTTP/2: never close-after-response (Connection header invalid on h2) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:124`

## Decision coverage (verbatim)

### hamza-aether-request-lifecycle — Aether Request Lifecycle - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:3`

### 1. End-to-end flow - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:8`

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

- source: `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:10`

### 2. Connection acceptance and classification - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:40`

`transport::establish()` (`transport.rs:179`) performs non-consuming `peek()` on the socket to classify the protocol without consuming bytes: - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:42`

- `Greeting::Tls` — first bytes `0x16 0x03 xx` → tokio-rustls handshake → ALPN decides h2 vs h1 - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:44`

- `Greeting::H2Preface` — 24-byte `PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n` → Frontend::Http2 (requires `enable_h2c`) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:45`

- `Greeting::Http1` — everything else → Frontend::Http1 - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:46`

- `Greeting::Empty` — EOF with no bytes → refused - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:47`

Classification waits up to `CLASSIFY_RETRY_LIMIT=4` retries of 25ms each (`transport.rs:346-349`), then decides from bytes in hand. This bounds slowloris at the classification layer. - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:49`

### 3. HTTP parsing - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:51`

- `RequestView::parse()` — Content-Length only, borrowed slices from socket buffer - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:55`

- `parse_request_head()` — streaming entry point, head-only, no body ceiling - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:56`

- `parse_request_incremental()` — connection-loop entry, resumable `ChunkedBodyDecoder` state - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:57`

- `parse_request()` — whole-buffer convenience - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:58`

- Duplicate `Content-Length` → `MalformedRequest` (CL.TE) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:61`

- `Transfer-Encoding` + `Content-Length` together → `MalformedRequest` (TE.CL) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:62`

- `Transfer-Encoding` without chunked → `MalformedRequest` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:63`

- Duplicate `Host` → `MalformedRequest` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:64`

- Obfuscated TE spellings (extra spaces, mixed case, `identity, chunked`) → rejected - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:65`

`ChunkedBodyDecoder` (`http/src/parser.rs:882`) maintains resumable decode state across reads so each wire byte is parsed exactly once — no O(n²) re-decoding. - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:67`

### 4. Request representation - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:69`

- `raw_uri: String`, `path: String`, `query_str: Option<String>` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:72`

- `method: Method` (bitmask representation in `http/method.rs`) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:73`

- `param_map: HashMap<String, String>` (percent-decoded captures) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:74`

- `header_multi: HeaderStore` (contiguous values + interned names) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:75`

- `body: Bytes` (owned copy for buffered requests) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:76`

- `body_stream: Option<RequestBody>` (lane for streamed requests) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:77`

- `request_id: String`, `request_serial: u64` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:78`

- `peer_addr: Option<SocketAddr>` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:79`

- `extensions: Extensions` (middleware-attached values) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:80`

`RequestContext` (`app.rs:632`) wraps `RequestParts` plus `state: Arc<AppStateContainer>` and optional `scoped_state`. Built via `RequestContext::from_parts()`. - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:82`

### 5. Handler dispatch - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:84`

1. Clones `HandlerEntry` (`Arc`) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:87`

2. Computes `body_mem = parts.body.len() + 16_384` for admission - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:88`

3. Optional `SchedulingLayer::admit(NewJob::handler(body_mem))` → 503 on queue/memory overflow - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:89`

4. Builds `RequestContext`, attaches extension charge - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:90`

5. Optionally inserts CSP nonce into extensions - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:91`

6. Pins `handler.run(ctx)` and polls once (fast path) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:92`

7. If pending, arms handler deadline (`request_timeout`) + peer-watch + body select loop - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:93`

8. On completion: maps Ok→response, Err→500, deadline→504, peer-gone→None (ClientGone) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:94`

- `HandlerEntry::Sync(SyncHandlerFn)` — sync closure, invoked directly - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:97`

- `HandlerEntry::Async(AsyncHandlerFn)` — boxed async `Fn(RequestContext) -> BoxFutureResponse` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:98`

`Handler` trait (`handler.rs:63`) implemented for tuples up to 4 args: - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:100`

- `()`, `(E1,)`, `(P1, E2)`, `(P1, P2, E3)`, `(P1, P2, P3, E4)` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:101`

- Parts-before-last implement `FromRequestParts`; last implements `FromRequest` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:102`

- Short-circuits with rejection response on first extraction failure - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:103`

### 6. Response construction and writing - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:105`

- `status: u16`, `status_text: &'static str` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:108`

- `headers: ResponseHeaders` (`SmallVec<[(&'static str, Cow<'static, str>); 2]>`) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:109`

- `body: Bytes`, `stream: Option<BodyStream>` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:110`

`write_http1_to()` (`response.rs:413`) is the sole framing authority: - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:114`

- Derives `Content-Length` from `body.len()` (ignores caller-set `Content-Length`) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:115`

- Suppresses caller-set `Transfer-Encoding` (response-splitting prevention) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:116`

- Sanitizes header values (CR/LF/NUL stripped) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:117`

- Writes `Date` via thread-local cache (one format per second per thread) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:118`

- HTTP/1.0 vs 1.1 version echo per request version - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:119`

### 7. Connection close semantics - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:121`

- HTTP/2: never close-after-response (Connection header invalid on h2) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:124`

- HTTP/1.0: close unless `keep-alive` requested - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:125`

- HTTP/1.1: persist unless `Connection: close` requested - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:126`

A response can upgrade close to true if it carries `Connection: close` (`post_process`, `serve.rs:1171-1181`). - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:128`

### 8. Timeouts and cancellation - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:130`

Handler deadline is a `tokio::time::sleep(request_timeout)` polled in the same select as peer-gone and body progress. Deadline expiry → 504 Gateway Timeout. - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:142`

### 9. Error handling - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:144`

`IntoResponseError` (`app.rs:159`) requires `error_status() -> u16`. The blanket `Result<T, E>: IntoResponse` impl: - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:146`

- `Ok` → value's response - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:147`

- `Err` → declared status if in 400..=599, else 500 with `E5002` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:148`

- 5xx with no detail → redacted, sent to error reporter - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:149`

Panic handling via `poll_catching_unwind` → 500. - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:151`

### 10. Open questions / needs verification - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:153`

- Exact `AetherServer::serve_with_shutdown` signal-handling path (referenced in mission but not yet located in inspected files) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:155`

- HTTP/2 frontend request path (h2.rs not deep-read) - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:156`

- TLS handshake integration with `ServiceCore` - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:157`

- WebSocket upgrade handoff from `serve()` to frontend raw stream - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:158`

### Related findings - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:160`

- SEC-001: parser/limits smuggling/budget posture - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:162`

- HTTP-002: streamed one-slot lane + repricing - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:163`

- PERF-004: router params clone on match - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:164`

- DX-001: handler/extractor arity limited - `framework/docs/engineering-research/hamza-aether-request-lifecycle.md:165`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-request-lifecycle — Aether Request Lifecycle | 1 | 4 |
| 1. End-to-end flow | 8 | 29 |
| 2. Connection acceptance and classification | 40 | 6 |
| 3. HTTP parsing | 51 | 10 |
| 4. Request representation | 69 | 10 |
| 5. Handler dispatch | 84 | 14 |
| 6. Response construction and writing | 105 | 9 |
| 7. Connection close semantics | 121 | 4 |
| 8. Timeouts and cancellation | 130 | 1 |
| 9. Error handling | 144 | 5 |
| 10. Open questions / needs verification | 153 | 4 |
| Related findings | 160 | 4 |

per-file cap: 577 quoted decision lines

