# Aether Request Lifecycle (Baseline)

## 1. Accept and transport classification (VERIFIED)
- `transport.rs`: `Stream` enum (`Plain(TcpStream)`, optional `Tls(...)`) avoids boxing per connection.
- `establish()` peeks first bytes with bounded timeouts; returns framing/frontend decision (`Frontend::Http1/Http2`) or refusal reason (`Refused`).
- ALPN is authoritative for TLS protocol; plaintext h2c requires explicit opt-in (`enable_h2c`).

## 2. Frontend parsing
- HTTP/1 path: connection loop reads into `BytesMut`, parses request head/body framing via `aether-http` parser/view (`http/src/parser.rs`, `RequestView::parse`).
- `app.rs` builds `RequestParts` including method/path/headers/params/body/peer/extensions/body_stream.
- Streamed routes (`route_stream`) use one-slot body lane (`request_body.rs`) pumped by `body_pump.rs`.

## 3. Protocol-independent serve (VERIFIED)
Source: `serve.rs`.
- `ServiceCore::serve(Head, PeerWatch)` handles: host validation, rate limit, routing, method-not-allowed, OPTIONS/CORS preflight, security checks, handler dispatch, post-processing.
- Request ID: copied from `parts.request_id` (`req_id_str`) for response/logging; `next_request_id` allocates formatted string (`app.rs`).
- Dispatch (`dispatch`) takes handler/state/watch; currently clones handler (`PERF-001`), admits via scheduler (`NewJob::handler(body_mem)`) when enabled, attaches extension charge ticket, runs handler with timeout/disconnect/panic handling, returns `Response`.

## 4. Response post-processing
- Applies CORS/security headers/compression/content-type defaults and `X-Request-ID` behavior.
- `http/src/response.rs` is framing authority for HTTP/1 writing (`write_http1_to`), sets/normalizes Content-Length/TE behavior.

## 5. HTTP/2/WebSocket specifics
- `http2.rs` (feature) maps h2 streams into same service core semantics.
- WebSocket upgrade is HTTP/1 mechanism; WS routes over HTTP/2 rejected (`400` per code/docs). WS middleware/handshake path is in serve/app modules (feature-gated).

## Observed lifecycle risks/opportunities
- Hot-path clones: request id string clone/alloc (PERF-002/003), handler clone (PERF-001), router params clone (PERF-004).
- Large control-plane functions in serve/app increase change risk (ARCH-001).
