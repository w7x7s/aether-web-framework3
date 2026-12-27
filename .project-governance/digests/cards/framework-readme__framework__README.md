# Aether Web Framework

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/README.md`
- role: framework-readme / kind: markdown / status: live
- size: 40.5 KiB, 684 line(s), sha256 `c44cf92d19b2`
- modified: 2026-12-20

## Gist (first paragraph, verbatim)

- A production-oriented Rust web framework built on Tokio. It ships its own HTTP/1.1 connection engine, a segment radix router, security limits, and a small set of built-in middleware. - `framework/README.md:3`

## Headings

- ## Scoped state and sub-applications
- ## Request-scoped extensions
- ## Testing utilities
- ## Quick start
- ## Optional features (off by default)
- ## Configuration
- ## Static files
- ## WebSocket
- ## Security notes
- ## Build, test, run
- ### Build profiles
- ### Feature flags
- ## Documentation
- ## License

## Key lines (verbatim)

- [decision] RFC 9112 smuggling defenses: dual `Content-Length`, `Content-Length` + `Transfer-Encoding`, unsupported transfer codings, and HTTP/1.0 chunked requests are rejected. - `framework/README.md:18`
- [decision] Security limits: 8 KiB header budget, 100 header field lines, 2 MiB decoded body (HTTP/1.1 also refuses a request whose *wire* bytes pass the two budgets summed, which is what a chunked upload hits first — see `AETHER_MAX_BODY_BYTES` below), 10 000 connections, 5 s per-read idle timeout, a total receive deadline (default 30 s) that returns 408 to trickling clients, 10 s write timeout, 30 s handler timeout. - `framework/README.md:20`
- [decision] Typed extractors on the `*_async` route methods: `Path<T>`, `Query<T>`, `Json<T>`, `Form<T>`, and `State<T>` for zero to four handler arguments, with typed rejections (400/415/500). A handler taking the context directly must now annotate it: `|req: RequestContext| async { .. }`. - `framework/README.md:52`
- [decision] `read_body(max)` is the whole-body form; `body_stream()` gives the pull loop when a handler wants to act on each chunk (`while let Some(chunk) = req.body_stream()?.next_chunk().await {}`). On a streaming route `req.body` is empty and `Json<T>`/`Form<T>` do not work, because both read that buffered copy. The body is bounded by `max_stream_body_bytes` — a declared `Content-Length` over it is `413` before the handler runs — and by `max_receive_time` counted from the head. A handler that answers without consuming the body makes the server close the connection after the response, since the unread tail cannot be framed as another request; a body that finished arriving keeps keep-alive. Both frontends stream: on HTTP/2 the pump releases flow-control capacity per DATA frame, so a body larger than the 65,535-byte default window still arrives whole, and an unread body costs only its own stream — the connection keeps serving. - `framework/README.md:112`
- [number] The Windows watcher uses .NET filesystem enumeration for its polling snapshot. On the same checkout, scanning 150 candidate source/config files took a five-run median of **377 ms**, down from **834 ms** with the previous PowerShell object traversal (about 55% lower). This measures snapshot overhead only; it does not shorten Rust compilation or change Cargo's build decisions. - `framework/README.md:589`

## Decision coverage (verbatim)

### Aether Web Framework - `framework/README.md:1`

A production-oriented Rust web framework built on Tokio. It ships its own HTTP/1.1
connection engine, a segment radix router, security limits, and a small set of built-in
middleware. - `framework/README.md:3`

**Status:** HTTP/1.1 over plaintext and over TLS on one port, HTTP/2 over TLS when ALPN
negotiates `h2` and over plaintext on a listener that opts into `AetherApp::enable_h2c`, and
RFC 6455 WebSocket over both plaintext and TLS. HTTP/3 and the `Upgrade: h2c` exchange are **not**
implemented. WebSocket is an HTTP/1.1 mechanism: a WebSocket route reached over HTTP/2 answers 400. See
[docs/FEATURE_COMPLETENESS_MATRIX.md](docs/FEATURE_COMPLETENESS_MATRIX.md) for a row-by-row
audit against Axum and Actix Web, including everything that is missing. - `framework/README.md:7`

### What is verified today - `framework/README.md:14`

- HTTP/1.1 parsing and framing: Content-Length and chunked request bodies, pipelining,
  keep-alive, exact consumed-byte accounting. - `framework/README.md:16`

- RFC 9112 smuggling defenses: dual `Content-Length`, `Content-Length` + `Transfer-Encoding`,
  unsupported transfer codings, and HTTP/1.0 chunked requests are rejected. - `framework/README.md:18`

- Security limits: 8 KiB header budget, 100 header field lines, 2 MiB decoded body (HTTP/1.1 also
  refuses a request whose *wire* bytes pass the two budgets summed, which is what a chunked upload
  hits first — see `AETHER_MAX_BODY_BYTES` below), 10 000 connections,
  5 s per-read idle timeout, a total receive deadline (default 30 s) that returns 408 to
  trickling clients, 10 s write timeout, 30 s handler timeout. - `framework/README.md:20`

- Radix routing with static > parameter > catch-all precedence, percent-decoded parameters,
  correct 404, and 405 with a complete `Allow` header. - `framework/README.md:25`

- Per-request panic isolation: a panicking handler returns 500 and the server keeps running
  (release profile uses `panic = "unwind"`). A panicking `BodySource` is user code polled
  after dispatch, outside that guard: on HTTP/1.1 its connection ends with the chunked body
  unterminated and on HTTP/2 its stream is reset, while the server serves its next connection
  and its other streams as usual (`a_panicking_body_source_ends_the_connection_and_not_the_server`
  and `a_panicking_body_source_resets_one_stream_and_not_the_connection`). - `framework/README.md:27`

- CORS (allow-list, credentials, preflight, `Vary: Origin`), security headers, and
  gzip/Brotli compression with q-value negotiation. `enable_compression()` is gzip-only by
  default; Brotli needs `enable_compression_with(...)` with `enable_brotli: true` (as in
  `compression_demo`). - `framework/README.md:33`

- Duplicate request header fields are preserved (`header_values`); `header()` still answers with
  the first line, and `headers()` enumerates one lowercase `(name, first line)` pair per field. - `framework/README.md:37`

- Multipart/form-data parsing (RFC 7578) with borrowed parts and strict size/boundary limits. - `framework/README.md:39`

- Dynamic static-file serving (`static_dir`) with strong ETags, conditional GET, byte ranges
  (`206`/`416`, strong `If-Range`), Cache-Control, async disk I/O, and traversal/Windows
  device-name protection. - `framework/README.md:40`

- Graceful shutdown on Ctrl+C and Unix SIGTERM, plus a programmatic
  `AetherServer::serve_with_shutdown` API for tests and embedders. - `framework/README.md:43`

- JWT (HS256) validation with algorithm pinning, `exp`/`nbf`/`iat`/`iss`/`aud` checks, and
  constant-time signature verification. - `framework/README.md:45`

- WebSocket RFC 6455: validated opening handshake, subprotocol negotiation
  (`app.ws_subprotocols(path, &["chat.v2"], ..)`, RFC 6455 §4.2.2 selection echoed in the `101`),
  fragmented message assembly, ping/pong,
  close handshake, bounded frame/message sizes, and `app.ws()` routing. Compression
  (permessage-deflate) is not implemented. - `framework/README.md:47`

- Typed extractors on the `*_async` route methods: `Path<T>`, `Query<T>`, `Json<T>`,
  `Form<T>`, and `State<T>` for zero to four handler arguments, with typed rejections
  (400/415/500). A handler taking the context directly must now annotate it:
  `|req: RequestContext| async { .. }`. - `framework/README.md:52`

- Streamed request bodies over both frontends: `app.route_stream(...)` dispatches before the body
  arrives, and the handler reads it with `RequestContext::read_body` or pulls chunks from
  `body_stream()`, bounded by `max_stream_body_bytes` and `max_receive_time`. See
  *Streaming request bodies* below. - `framework/README.md:56`

- User-defined middleware: `app.use_middleware(...)` app-wide and
  `RouteGroup::use_middleware(...)` per group, composed around the handler with a `Next`
  continuation; middleware runs in registration order and may short-circuit. - `framework/README.md:60`

- Scoped state and mountable sub-apps: `RouteGroup::manage(...)` registers a value that answers
  for that group's routes before the app-wide container, `Router` collects routes, guards and
  state without knowing a prefix, and `app.mount("/api", router)` (or `group.mount`, or
  `router.mount`) replays it under one. A scope shadows only the types it registers: everything
  else keeps resolving app-wide. - `framework/README.md:63`

- An ergonomic `TestClient` for integration tests: starts the app on an ephemeral loopback
  port, sends real HTTP/1.1 requests, and offers request-builder, JSON/form, and graceful
  shutdown helpers. - `framework/README.md:68`

The regression suite includes 109 checked-in raw-socket end-to-end tests
(`tests/tests/http_e2e.rs`), 15 TLS wire tests (`tests/tests/tls_e2e.rs`), 8 request-extension wire
tests (`tests/tests/extensions_e2e.rs`) and 90 HTTP/2 wire tests
(`tests/tests/http2_e2e.rs`, counted from the test attributes — `grep -c '#\[\(tokio::\)\?test'`
re-run on 2026-11-13), which cover
TLS with ALPN `h2`, cleartext h2c through the `h2` client, and connections written as raw frames for
the input a well-behaved client will not produce: the advertised concurrency cap, and a head that
stops at the preface. Some of them hand-frame HEADERS/DATA/SETTINGS at the byte level, some also send
a plaintext HTTP/1.1 request on the same port to prove that framing did not steal it, and one holds
four streams on one connection with three of them inside the middleware's hold at once, to prove
per-request state is per stream — so these behaviors are exercised by `cargo test --workspace`
rather than only by an external harness. - `framework/README.md:72`

### Not implemented (selected) - `framework/README.md:85`

HTTP/3, HTTP/2 server push, the `Upgrade: h2c` exchange (deprecated by RFC 9113 §3.1; cleartext
HTTP/2 is served by prior knowledge through `enable_h2c` instead), literal
`sendfile(2)`, and WebSocket permessage-deflate. Fetching certificate revocation from a CA is not
implemented — revocation is enforced offline from a CRL or OCSP response the operator supplies.
This list is not exhaustive; the matrix is. - `framework/README.md:87`

### Streaming request bodies - `framework/README.md:93`

`route_stream` registers a route whose handler runs as soon as the head has been parsed, before
the body has arrived. The handler pulls the body itself, so an upload costs one chunk of memory
rather than its whole length: - `framework/README.md:95`

`read_body(max)` is the whole-body form; `body_stream()` gives the pull loop when a handler wants
to act on each chunk (`while let Some(chunk) = req.body_stream()?.next_chunk().await {}`). On a
streaming route `req.body` is empty and `Json<T>`/`Form<T>` do not work, because both read that
buffered copy. The body is bounded by `max_stream_body_bytes` — a declared `Content-Length` over
it is `413` before the handler runs — and by `max_receive_time` counted from the head. A handler
that answers without consuming the body makes the server close the connection after the response,
since the unread tail cannot be framed as another request; a body that finished arriving keeps
keep-alive. Both frontends stream: on HTTP/2 the pump releases flow-control capacity per DATA
frame, so a body larger than the 65,535-byte default window still arrives whole, and an unread
body costs only its own stream — the connection keeps serving. - `framework/README.md:112`

### Typed extractors - `framework/README.md:123`

Extraction failures return a typed rejection (400 for malformed input, 415 for a wrong
`Content-Type`, 500 for missing state or a missing extension) and the handler never runs. - `framework/README.md:137`

### User middleware - `framework/README.md:140`

Middleware applies to routes registered after the `use_middleware` call. Group-scoped
middleware composes with the app-wide stack (app-wide runs first on the request path). - `framework/README.md:151`

### Scoped state and sub-applications - `framework/README.md:154`

Mounting consumes the router: `mount` takes it by value and `Router` is not `Clone`, so a
feature that has to answer at two prefixes builds two routers, or nests one inside the
other with `Router::mount`. - `framework/README.md:190`

### Request-scoped extensions - `framework/README.md:194`

A middleware that decides something the handler needs to know — who the caller is, which tenant,
which feature flag — has a place to put it that is neither process-wide state nor a header: - `framework/README.md:196`

```rust
use aether::prelude::*;

#[derive(Clone)]
struct Principal(String); // any 'static + Send + Sync

app = app.use_middleware(|mut req: RequestContext, next: Next| async move {
    if let Some(token) = req.header("authorization") {
        req.insert_extension(Principal(token.to_string()));
    }
    next(req).await
});

// As a typed argument. This form requires `Clone`, because the map holds one owner and hands a
// copy onward — the same bound Axum's `Extension<T>` carries.
app = app.get_async("/whoami", |Extension(p): Extension<Principal>| async move {
    format!("hello {}", p.0)
});

// Or borrowed from the context, which also works for a value deliberately left non-`Clone`.
app = app.get_async("/whoami2", |req: RequestContext| async move {
    match req.extension::<Principal>() {
        Some(p) => Response::text_dynamic(p.0.clone()),
        None => Response::text_dynamic("anonymous".to_string()),
    }
});
```

- source: `framework/README.md:199`

The map travels with one request: it is per stream on HTTP/2 and per request on a keep-alive
HTTP/1.1 connection, and it is boxed only when something is inserted, so requests that never use it
allocate nothing. `Debug` prints a count and never the values. - `framework/README.md:227`

### Quick start - `framework/README.md:244`

The workspace is Rust 2024 edition; the verified toolchain is rustc 1.98.1. - `framework/README.md:276`

### Optional features (off by default) - `framework/README.md:278`

Regenerate the gate logs and run the documentation gates (cite/evidence/count). This keeps the
printed figures in the docs tied to a real run instead of a stale log: - `framework/README.md:314`

### Configuration - `framework/README.md:321`

`AetherConfig::from_env()` reads: - `framework/README.md:323`

| Variable | Default | Meaning | - `framework/README.md:325`

|---|---|---| - `framework/README.md:326`

| `AETHER_HOST` | `0.0.0.0` | Bind host (IPv6 literals are bracketed). The startup banner prints the loopback address (`127.0.0.1`/`[::1]`) for a wildcard bind, since it is the address a person can open; the socket still listens on every interface | - `framework/README.md:327`

| `AETHER_PORT` | `3000` | Bind port | - `framework/README.md:328`

| `AETHER_ENV` | `development` | Environment name | - `framework/README.md:329`

| `AETHER_MAX_BODY_BYTES` | `2097152` | Decoded request body budget. HTTP/1.1 refuses a request whose **wire** bytes pass `AETHER_MAX_HEADER_BYTES + this`, so a chunked upload — framing costs 6 wire bytes per payload byte at 1-byte chunks — meets that bound first: on the defaults it is served to 350 879 payload bytes and refused at 350 880. HTTP/2 counts DATA payloads, so there the number is the decoded cap | - `framework/README.md:330`

| `AETHER_MAX_HEADER_BYTES` | `8192` | Request head budget | - `framework/README.md:331`

| `AETHER_WORKERS` | CPU count | Tokio worker threads. Applied when the app builds its own runtime (`AetherApp::run`, as `basic_api` does); on `listen`/`serve` the caller's runtime decides the count and the banner says so | - `framework/README.md:332`

| `AETHER_MAX_REQUEST_TIME_SECS` | `30` | Per-handler timeout | - `framework/README.md:333`

| `AETHER_MAX_RECEIVE_TIME_SECS` | `30` | Total receive budget for one request, head and body, on both frontends. Independent of the handler timeout: a slow upload is admitted or refused by this number alone, and an over-budget request receives `408` | - `framework/README.md:334`

| `AETHER_MAX_RESPONSE_TIME_SECS` | `10` | Response write timeout | - `framework/README.md:335`

| `AETHER_KEEP_ALIVE_TIMEOUT_SECS` | `60` | Idle keep-alive bound before a connection is closed | - `framework/README.md:336`

| `AETHER_MAX_HEADERS_COUNT` | `100` | Header **field lines** per request; HTTP/1 answers an over-budget section with 431, the HTTP/2 frontend counts the same budget. `from_env` rejects `0` | - `framework/README.md:337`

| `AETHER_MAX_CONCURRENT_STREAMS` | `100` | Value advertised as `SETTINGS_MAX_CONCURRENT_STREAMS` and enforced against that advertisement (over-cap streams are reset with `REFUSED_STREAM`, no GOAWAY). `from_env` rejects `0` | - `framework/README.md:338`

Every row above needs two things to have any effect: the process must **read** the environment
(`AetherConfig::from_env()`, not `AetherConfig::default()` — `AetherApp::new()` uses the default),
and it must **act** on it. `basic_api` did the second without the first until the 2026-10-25 banner
check, when it was switched to `from_env()`; now `AETHER_WORKERS` and `AETHER_PORT` both reach it, so
a pinned one-core server is one environment variable away. - `framework/README.md:340`

`from_env` is the only guard against `0`: a directly constructed `AetherConfig { max_headers_count: 0, .. }`
reaches both frontends as 0 and every request that carries a header line is refused. The stream cap
is the protocol-level bound; the scheduler's per-stream memory budget is a second, independent one
that answers `503` on a stream it cannot cover. - `framework/README.md:346`

Every field above is also a field of `AetherConfig`, and one derivation (`AetherApp::limits_for`)
turns the config into the `ServerLimits` the frontends enforce — so the number an operator sets is
the number that bites. `max_connections`, `read_timeout` and `tls_handshake_timeout` stay on
`ServerLimits::default()` and are not reachable from `AetherConfig`. - `framework/README.md:351`

`AetherConfig::listen_addr()` formats IPv6 hosts correctly. - `framework/README.md:356`

### Static files - `framework/README.md:358`

Directories return 404 unless `StaticDirOptions::directory_listing` is on, and a
pre-compressed `.br`/`.gz` sibling is served when `precompressed` is set. Files are streamed from
disk in 64 KiB chunks rather than read into memory, so a `HEAD`, `304` or `416` never opens the
payload. Single and suffix byte ranges are supported with `206`, `416`, `Content-Range`, and
`If-Range` matching the published `Last-Modified` date (the ETag is a weak metadata validator and
does not satisfy `If-Range`). `.`/`..` traversal, percent-encoded
traversal, Windows alternate data streams, reserved device names, and trailing dots/spaces are
rejected. - `framework/README.md:365`

### WebSocket - `framework/README.md:374`

Requires the `websocket` feature (off by default). See [Optional features](#optional-features-off-by-default). - `framework/README.md:376`

The framework validates the opening handshake and writes `101 Switching Protocols` before the
handler runs; invalid handshakes receive 400, unsupported versions 426 (advertising 13), and
non-GET methods 405. `WebSocket` exposes `recv`, `send`/`send_text`/`send_binary`, `ping`, and
`close`, with default 16 MiB frame/message limits. When the server shuts down, a session that is
in `recv` is sent one close frame with status `1001` ("going away") and the handler's loop ends on
it; a handler that never returns to `recv` is aborted after a 1 s grace, so shutdown stays bounded. - `framework/README.md:390`

The upgrade request itself is an ordinary request: the middleware registered before the route
runs around it, so a guard can stamp [`Extensions`](#request-scoped-extensions) that the handler
reads, refuse the upgrade with its own response (401 for an auth chain), or panic and be mapped to
500 like any other handler. The refusal works whether the guard answers before calling `next` or
after awaiting it — the upgrade proceeds only if the chain returns the terminal's `101` untouched,
so a later 403, a 500 from a post-`next` panic, or a 504 from a guard that stalls on the way back
out is served instead and no socket is handed over. The same rule holds for a guard that runs the
chain in a separate task or races it with `select`: whichever response the guard returns is the
answer, so a forked chain that completes with `101` while the guard returns 202 gets 202 and no
handover. A guard cannot call `next` twice — `RequestContext` is not `Clone` and `next` consumes it.
What a guard cannot do is edit that `101` or revoke the upgrade by mutating headers:
`RequestContext` exposes no mutable header store (one store, read through
`header`/`header_values`/`headers`), and the handshake response is synthesized by the protocol
frontend. Neither does a refusal cancel work
the guard already started: dropping a spawned chain's `JoinHandle` does not abort it, so the client
is answered and the socket is not handed over while the forked middleware keeps running to
completion — handoff authorisation is a rule about the response, not a kill switch.
Two limits stay: the CORS/security-header/compression post-pass does not apply to the `101` the
frontend **synthesizes** on a granted upgrade, and nothing wraps the session after the socket is
handed over. The `101` a middleware returns *itself*, with the terminal never reached, is a different
thing — it claims a protocol transition that never happened, so the serving core refuses it with
`500 Internal Server Error` instead of sending it. Measured shape of the refusal
(`a_hand_built_101_from_a_middleware_is_refused_with_500`): the guard's `101` was given `Upgrade`,
`Connection`, `Sec-WebSocket-Accept` and a JSON body, and the client receives `HTTP/1.1 500` with
nothing but `X-Request-ID`, `Date` and `Content-Length: 0`, no body, no session started, and the same
socket still answering a following `GET` with `200`. The same test then upgrades through the same
middleware to prove the granted path is untouched (`101` with the RFC 6455 accept vector, session
started, frame echoed). `101` is what the framework emits when it hands a socket over, not a value a
middleware can claim — and the rule belongs to the status, not to the route or the author: the serving
core replaces **any** `101` it did not synthesize for a handoff, so a handler's claim on an ordinary
route is refused the same way (`a_101_without_a_handoff_is_never_served`), and over HTTP/2 the answer
is the same `500` instead of the protocol error `h2` raised for such a head
(`a_101_from_a_middleware_is_refused_over_h2`). The refusal is one status, not the informational
class, and that boundary is tested rather than asserted: a `103` or a `418` on a WS route still travel
the ordinary path, and widening the condition to the whole 1xx class makes the test fail
`left: 500, right: 103`.
Only two refusals skip the chain, and neither is a request decision: a non-`GET` method on a WS route
(`405`) and a WS route reached over HTTP/2 (`400`, RFC 7540 §8.1 forbids the mechanism there). A plain
`GET` with no handshake headers on a WS route does run the chain, and its `400` comes from the
validator afterwards. **Neither refusal had a wire test until the 2026-10-21 audit named the gap** —
the non-`GET` case had none at all, and the HTTP/2 tests asserted the status and connection survival
without proving the chain was skipped. Both now have one
(`a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain`, and the HTTP/2 test extended
with the same counter), and each was falsified: disabling the HTTP/2 transport gate makes that test
fail `left: 1, right: 0` while the status stays `400`, so the status assertion alone was blind to it.
One correction the falsification forced: the `405` is produced by the **router**, not by the serving
core — `app.ws` registers the path for `GET` only, so a non-`GET` never reaches the WebSocket branch
of `serve.rs`. That branch's own `405` is a second line of defence, normally unreachable through the
public API; when it was made reachable in a scratch build it did answer `405` before the chain, and
disabling it there let a `POST` be upgraded (`101` on the wire). So the guard is real, and the
attribution in the earlier draft was wrong. - `framework/README.md:397`

### Security notes - `framework/README.md:449`

- `enable_security_headers()` is **opt-in** and adds HSTS, `X-Frame-Options: DENY`,
  `X-Content-Type-Options: nosniff`, `Referrer-Policy`, and `X-XSS-Protection: 0`.
  CSP is configurable but off by default because a wrong policy breaks applications. - `framework/README.md:451`

- TLS is built in (`rustls`, pinned to the **ring** provider so Windows needs no external
  toolchain): `AetherApp::tls`, `tls_from_files`, `tls_from_pem`, optional `require_tls(true)`,
  SNI, and live certificate reload through `TlsAcceptor::replace_certificates`. Revocation is
  enforced offline from material the operator supplies: `TlsCertSet::with_crl` refuses a leaf a
  signed, current CRL lists, and `TlsCertSet::with_ocsp` staples only a successful, current,
  correctly signed OCSP response that names this chain. Nothing fetches from a CA, so revoked
  material is refused at load or reload time rather than discovered later. - `framework/README.md:454`

- The total receive deadline is its own setting (`AETHER_MAX_RECEIVE_TIME_SECS`), separate from the
  handler timeout (`AETHER_MAX_REQUEST_TIME_SECS`): a legitimately slow large upload no longer
  shares its budget with handler execution. Pinned in both directions by
  `slow_trickle_receives_408_within_the_total_receive_deadline` and
  `a_slow_upload_is_not_bounded_by_the_handler_timeout`. - `framework/README.md:461`

- Cookies are parsed but not signed or encrypted. - `framework/README.md:466`

- The server answers HTTP/1.1 requests as HTTP/1.1 — including HTTP/1.0 requests, which get a
  `HTTP/1.1` status line — and HTTP/2 only on a connection that asked for it: one whose ALPN
  negotiated `h2`, or, on a listener with `enable_h2c`, one that opened with the cleartext
  preface. `Frontend` is decided once, in `transport::establish`, and the serving loop dispatches
  on it rather than guessing from the stream afterwards. - `framework/README.md:467`

### Build profiles - `framework/README.md:486`

- `release` (shipped): fat LTO, one codegen unit, stripped - the production profile; it trades
  build time for whole-program optimization. - `framework/README.md:488`

- `release-fast`: inherits release settings but uses thin LTO, sixteen codegen units and
  incremental compilation:
  `cargo build --profile release-fast`. - `framework/README.md:490`

- `dev`/`test`: line tables only (`debug = 1`) - fast builds with readable backtraces; set
  `debug = 2` temporarily for full variable-level debugging. - `framework/README.md:493`

Keep `target/`: the first build compiles every dependency once, and later builds are
incremental. `cargo check` is the quickest feedback while iterating, and building only the
crate or binary you need is faster than the whole workspace. - `framework/README.md:496`

Local build-time smoke measurement (2026-12-18; Windows 11 Pro, 4 cores/8 logical processors,
Rust 1.98.1): after two comment-only edits to `aether/src/app.rs`, rebuilding
`aether-examples/basic_api` took **6.7–12.9 s** with `dev` and **44.2–69.6 s** with
`release-fast`. No-change builds took 0.4–1.2 s; those are not edit-build times. These are two
warm observations per profile, not a controlled benchmark, and say nothing about request
throughput. On this host, use `dev` for framework-code iteration; `release-fast` is a
release-shaped validation profile, not the fastest edit loop. One warm source-edit build with an
`LTO=false` override took 20.7 s, but its profile setup required rebuilding dependencies and was
not measured from a clean baseline; it is not a controlled comparison with thin LTO. The
microbenchmark comparison below found workload-dependent trade-offs, so the profile was left
unchanged. - `framework/README.md:500`

On the same host, three warm comment-only edits in `examples/basic_api.rs` rebuilt
`aether-examples/basic_api` in **5.1–6.4 s** (median **5.2 s**); three no-op Cargo invocations took
**0.75–1.58 s** (median **0.81 s**). This example-only smoke measurement is not a clean build or a
framework-crate edit benchmark. - `framework/README.md:512`

### Feature flags - `framework/README.md:517`

The library compiles only what a project asks for. HTTP/1.1, JSON, routing, the runtime and the
adaptive scheduler are always present; every heavier component is an opt-in Cargo feature: - `framework/README.md:519`

| Feature | Brings in | What it enables | - `framework/README.md:522`

|---|---|---| - `framework/README.md:523`

| `tls` | rustls, tokio-rustls, rustls-pemfile, x509-parser, ring | HTTPS, HTTP/2 over TLS (ALPN), certificate reload, CRL/OCSP checks | - `framework/README.md:524`

| `http2` | h2 | HTTP/2 framing, `h2c` (cleartext prior knowledge), ALPN `h2` | - `framework/README.md:525`

| `websocket` | aether-websocket | WebSocket upgrade, sessions, subprotocol negotiation | - `framework/README.md:526`

| `security` | aether-security | JWT/bearer auth, CSRF, signed cookies, CSP nonce generation | - `framework/README.md:527`

| `compression` | flate2, brotli | gzip/Brotli response compression (gzip default, Brotli via `enable_compression_with`), pre-compressed static files | - `framework/README.md:528`

| `openapi` | aether-openapi | OpenAPI 3.1 derivation from the route table | - `framework/README.md:529`

| `full` | all of the above | The complete surface, for examples, tests and benchmarks | - `framework/README.md:530`

The choices are independent: TLS does not require HTTP/2 (and HTTP/2 can run as `h2c` without
TLS), and an app that never registers a WebSocket route does not compile the WebSocket crate.
A connection asking for a protocol the build does not contain (a TLS ClientHello without `tls`,
ALPN `h2` without `http2`) is refused rather than served as the wrong protocol. - `framework/README.md:540`

`.\tools\build_features.ps1` prints what the resolved graph actually selected, per optional
component: its gate feature, whether it is built, and whether its own gate is what pulled it in
(no guessing from source text). `-Gate` exits non-zero when a component is built without its
gating feature or a selected gate fails to bring its component; `-Features full` explains the
full build. - `framework/README.md:545`

On Windows, `.\tools\dev.ps1` builds and runs `basic_api`, then watches Rust sources and Cargo
manifests. A change triggers an incremental build of that binary and restarts it automatically: - `framework/README.md:551`

Available options: - `framework/README.md:560`

| Option | Default | Purpose | - `framework/README.md:562`

|---|---|---| - `framework/README.md:563`

| `-BuildProfile` | `dev` | Build with `dev` or `release-fast` | - `framework/README.md:564`

| `-Package` | `aether-examples` | Cargo package to build | - `framework/README.md:565`

| `-Binary` | `basic_api` | Binary target within the package | - `framework/README.md:566`

| `-Port` | `3000` | Port passed to the development server | - `framework/README.md:567`

| `-PollMilliseconds` | `500` | Source polling interval (100–10000 ms) | - `framework/README.md:568`

| `-BuildOnly` | off | Build the selected binary and exit | - `framework/README.md:569`

| `-Open` | off | Open `http://127.0.0.1:<port>/` once when the server starts | - `framework/README.md:570`

| `-LiveReload` | off | Serve a dev-only live-reload script; browser reloads after each successful restart | - `framework/README.md:571`

| `-LiveReloadPort` | `35729` | Port for the live-reload helper | - `framework/README.md:572`

| `-Audit` | off | Print Cargo metadata/features and time one warm build | - `framework/README.md:573`

This is build-and-restart, not in-process hot reload: compilation still happens and application
state resets on restart. The first build may compile the dependency graph; no clean-build time is
claimed. `release-fast` is a development trade-off, not a substitute for measuring the shipped
`release` artifact. - `framework/README.md:575`

For browser auto-refresh during development, run with `-LiveReload` and add this to your dev HTML: - `framework/README.md:580`

The helper is dev-only (local polling endpoint, no production code path). It reloads the page
after a successful restart; it does not preserve in-process Rust state. - `framework/README.md:586`

The Windows watcher uses .NET filesystem enumeration for its polling snapshot. On the same
checkout, scanning 150 candidate source/config files took a five-run median of **377 ms**, down
from **834 ms** with the previous PowerShell object traversal (about 55% lower). This measures
snapshot overhead only; it does not shorten Rust compilation or change Cargo's build decisions. - `framework/README.md:589`

A capability audit can report the existing Cargo/Rust feature graph and one warm build for the
selected target without modifying project files: - `framework/README.md:594`

The suite (re-measured 2026-11-13 on the track-207 tree) is **991 tests, 0 failures, 1 ignored** — 518 unit +
452 integration + 21 doc tests over 64 `test result:` lines — with
the integration half spread over 30 checked-in targets: 109 raw-socket end-to-end tests in
`tests/tests/http_e2e.rs`, 90 HTTP/2 wire tests in `tests/tests/http2_e2e.rs`, 14 nested-state and
mounted-sub-app wire tests in `tests/tests/nested_routers.rs`, 15 TLS wire tests in
`tests/tests/tls_e2e.rs`, 8 request-extension wire tests in `tests/tests/extensions_e2e.rs`, 8 wire
tests in `tests/tests/openapi_derivation.rs` (the document an `AetherApp` derives from its own route
table, tracked by track 108), 11 signed-cookie wire tests in `tests/tests/signed_cookies.rs` (what the
client sent is not what this server issued, and five of the same classifications re-asked over HTTP/2 in
`tests/tests/http2_e2e.rs`, where the request's fields are built into the request's one header store: the value the
peer sent has to arrive untouched — a separator written `%2E` is refused rather than decoded — and a name
carried twice has to stay refused whichever field shape it came in), and
1 error-reporting wire test in `tests/tests/error_reporting.rs` (a redacted 5xx detail reaches an
installed `aether::set_error_reporter` under the response's own `X-Request-ID`), 2 credential-rendering
tests in `security/tests/secret_rendering.rs` (the CSRF token's `Debug` is redacted and a refusal echoes
no credential; `JwtValidator`, `BearerAuth` and `CsrfTokens` have no `Debug`, which three `compile_fail`
doc tests enforce),
19 extractor tests; 50 integration tests put at least one middleware in the chain (15 in
`http_e2e.rs`, 13 in `user_middleware.rs`, 8 in `http2_e2e.rs`, 8 in `extensions_e2e.rs`, 3 in
`nested_routers.rs`, 3 in `bearer_auth.rs` — counted by a rule rather than by eye: a `#[test]` or
`#[tokio::test]` function counts when its own body, or a same-file function it calls transitively,
registers a chain through `use_middleware`, `route_sync_with`, `route_async_with` or `ws_with`, which
is how a chain written in the test or in that file's own `ext_app` / `marked_app` / `extractor_app`
builder both get counted; earlier lines
here said "20 (8 + 12)", then "27", then 32 with 5 in `http2_e2e.rs`, then 34 with 7, none of which
survived a re-run — re-run the count per file rather than re-copy it. This re-run moved
`http2_e2e.rs`'s 7 to 8 by the same checkable route — the 3 WebSocket/`101` transport tests plus the 4
extension tests, plus track 107's `a_mounted_router_answers_with_its_own_state_over_h2c`, which is the
8th — and it is *not* `a_peer_that_vanishes_mid_body_leaves_no_registration_behind`, whose
app comes from `build_app(None)`, which installs no middleware. The 13 this paragraph carried for
`http_e2e.rs` is 15 under the rule: `per_route_middleware_wraps_the_upgrade_request_of_its_websocket_route`
and `a_per_route_guard_refuses_a_websocket_upgrade_before_the_handover` register through `ws_with`
rather than `use_middleware`, which is the call an eye-count looks for); 57 tests for the protocol-independent
`aether-scheduler` crate (11 unit + 46 in `scheduler/tests/`), and 24 scheduling wire tests in
`tests/tests/scheduling.rs`; no external harness is required to reproduce the server-level checks.
Track 102 added the two property suites (`http/tests/parser_properties.rs` 4,
`router/tests/router_properties.rs` 4 when it landed and 5 on this tree — track 108 put the listing
property there) and four `aether-fuzz` unit tests, and ran the in-repo fuzz
runner (deterministic mutation over the committed corpus, crash artifacts on disk) for
**15 843 328 executions in 120.011 s** at seed 20261030 with 0 crashes — a runner that was proved
to fire by catching a deliberately injected chunk-boundary panic at execution 6 507. Track 106 re-ran
it over its own parser change: **16 089 088 executions in 120.006 s** (134 069/s), corpus 12 → 711,
709 outcome buckets, 0 crashes. Track 207 gave the same runner the multipart body parser: both of
its entry points run on every input, with the boundary recovered from the body's own opening
delimiter line so a mutated form keeps reaching the part loop, from 17 committed seeds. A
2026-11-13 run at seed 20261113 made **6 000 640 executions in 120.042 s** with 0 crashes (a second
run at seed 9001 made 3 391 488 in 60.062 s, also 0), and the
extension was proved load-bearing: removing the track-130 clamp makes the committed
adjacent-delimiter seed panic at seed replay, and relaxing the empty-name guard makes the oracle's
own assert fire.
Earlier versions of this paragraph carried 468 / 45 / 29, then 513 / 50 / 34 from the 2026-10-26
track-72/73 recount, then 540 from the 2026-10-27 track-86 tree, then the 736 / 63 / 26 reading of the
track-103 tree — which six later tracks had already moved to 750, then 756, then 776, then 795, then
814 (track 108's 19 = 4 `route_listing` unit + 6 `aether-openapi` unit + 1 router property + 8 derivation
wire tests; track 109 moved none, its work being a documentation gate; track 110's 19 = 11 `http2_e2e` - `framework/README.md:601`

+ 5 `http_e2e` + 2 `streaming_request` wire tests + 1 `parser.rs` unit test, all of them pinning the
request declared-length contract) while this paragraph still said 736; track 114's 29 = 15
`security/src/cookie.rs` unit + 11 `tests/signed_cookies.rs` wire + 2 `aether/src/cookie.rs` doctests +
1 `compile_fail` took it to 843; track 115's 5 = five wire tests that read a signed cookie through the
HTTP/2 frontend's own header store, appended to `tests/http2_e2e.rs`, took it to 848; tracks 116-118
added the 44 that `Expect`, the receive budget and the diagnostic work brought — recounted per
track in the improvement register — and track 123's 19 = 15 `aether-middleware` unit tests + 4 `http_e2e` wire tests took it to 911 on this tree; the counts above are re-derived
from the current tree's per-target `test result:` lines. The middleware-chain count was re-read
per app on 2026-10-30: it moved with `user_middleware.rs` (8 → 13 when track 94 added the
per-route cases, two of which install their chain through the per-route API rather than
`use_middleware`), and `extensions_e2e.rs`'s eighth arrives through its `extractor_app` builder. Track
107 re-read the whole set through the rule above, which is what added `nested_routers.rs` (3) and
`bearer_auth.rs` (3, each installing its layer through the per-route API) and moved `http_e2e.rs` to 15. - `framework/README.md:656`

### Documentation - `framework/README.md:670`

- [Feature-completeness matrix](docs/FEATURE_COMPLETENESS_MATRIX.md) - `framework/README.md:672`

- [Adaptive Tree Scheduling design](docs/ADAPTIVE_TREE_SCHEDULING_DESIGN.md) and
  [measured policy comparison](docs/SCHEDULING_COMPARISON.md) — opt-in admission control,
  baseline-derived work quotas, and per-kind capacity via `AetherApp::with_scheduling` - `framework/README.md:673`

- [Production-readiness report](docs/PRODUCTION_READINESS_REPORT.md) - `framework/README.md:676`

- [Architecture](docs/ARCHITECTURE.md) - `framework/README.md:677`

- [Deployment](docs/DEPLOYMENT.md) - `framework/README.md:678`

- Older reports (`FINAL_REPORT.md`, `CONSOLIDATED_FINAL_REPORT.md`) predate the current audit
  and may contain stale claims. - `framework/README.md:679`

### License - `framework/README.md:682`

MIT OR Apache-2.0. - `framework/README.md:684`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Web Framework | 1 | 9 |
| What is verified today | 14 | 67 |
| Not implemented (selected) | 85 | 5 |
| Streaming request bodies | 93 | 13 |
| Typed extractors | 123 | 2 |
| User middleware | 140 | 2 |
| Scoped state and sub-applications | 154 | 3 |
| Request-scoped extensions | 194 | 32 |
| Testing utilities | 231 | 0 |
| Quick start | 244 | 1 |
| Optional features (off by default) | 278 | 2 |
| Configuration | 321 | 29 |
| Static files | 358 | 8 |
| WebSocket | 374 | 58 |
| Security notes | 449 | 21 |
| Build, test, run | 473 | 0 |
| Build profiles | 486 | 25 |
| Feature flags | 517 | 116 |
| Documentation | 670 | 9 |
| License | 682 | 1 |

per-file cap: 577 quoted decision lines

