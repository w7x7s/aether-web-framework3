# Aether Request Lifecycle (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/request-lifecycle.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.2 KiB, 29 line(s), sha256 `e549ad4f1a73`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `transport.rs`: `Stream` enum (`Plain(TcpStream)`, optional `Tls(...)`) avoids boxing per connection. - `framework/docs/engineering-research/aether/request-lifecycle.md:4`

## Headings

- # Aether Request Lifecycle (Baseline)
- ## 1. Accept and transport classification (VERIFIED)
- ## 2. Frontend parsing
- ## 3. Protocol-independent serve (VERIFIED)
- ## 4. Response post-processing
- ## 5. HTTP/2/WebSocket specifics
- ## Observed lifecycle risks/opportunities

## Key lines (verbatim)

- [decision] `establish()` peeks first bytes with bounded timeouts; returns framing/frontend decision (`Frontend::Http1/Http2`) or refusal reason (`Refused`). - `framework/docs/engineering-research/aether/request-lifecycle.md:5`
- [decision] WebSocket upgrade is HTTP/1 mechanism; WS routes over HTTP/2 rejected (`400` per code/docs). WS middleware/handshake path is in serve/app modules (feature-gated). - `framework/docs/engineering-research/aether/request-lifecycle.md:25`

## Decision coverage (verbatim)

### 1. Accept and transport classification (VERIFIED) - `framework/docs/engineering-research/aether/request-lifecycle.md:3`

- `transport.rs`: `Stream` enum (`Plain(TcpStream)`, optional `Tls(...)`) avoids boxing per connection. - `framework/docs/engineering-research/aether/request-lifecycle.md:4`

- `establish()` peeks first bytes with bounded timeouts; returns framing/frontend decision (`Frontend::Http1/Http2`) or refusal reason (`Refused`). - `framework/docs/engineering-research/aether/request-lifecycle.md:5`

- ALPN is authoritative for TLS protocol; plaintext h2c requires explicit opt-in (`enable_h2c`). - `framework/docs/engineering-research/aether/request-lifecycle.md:6`

### 2. Frontend parsing - `framework/docs/engineering-research/aether/request-lifecycle.md:8`

- HTTP/1 path: connection loop reads into `BytesMut`, parses request head/body framing via `aether-http` parser/view (`http/src/parser.rs`, `RequestView::parse`). - `framework/docs/engineering-research/aether/request-lifecycle.md:9`

- `app.rs` builds `RequestParts` including method/path/headers/params/body/peer/extensions/body_stream. - `framework/docs/engineering-research/aether/request-lifecycle.md:10`

- Streamed routes (`route_stream`) use one-slot body lane (`request_body.rs`) pumped by `body_pump.rs`. - `framework/docs/engineering-research/aether/request-lifecycle.md:11`

### 3. Protocol-independent serve (VERIFIED) - `framework/docs/engineering-research/aether/request-lifecycle.md:13`

Source: `serve.rs`. - `framework/docs/engineering-research/aether/request-lifecycle.md:14`

- `ServiceCore::serve(Head, PeerWatch)` handles: host validation, rate limit, routing, method-not-allowed, OPTIONS/CORS preflight, security checks, handler dispatch, post-processing. - `framework/docs/engineering-research/aether/request-lifecycle.md:15`

- Request ID: copied from `parts.request_id` (`req_id_str`) for response/logging; `next_request_id` allocates formatted string (`app.rs`). - `framework/docs/engineering-research/aether/request-lifecycle.md:16`

- Dispatch (`dispatch`) takes handler/state/watch; currently clones handler (`PERF-001`), admits via scheduler (`NewJob::handler(body_mem)`) when enabled, attaches extension charge ticket, runs handler with timeout/disconnect/panic handling, returns `Response`. - `framework/docs/engineering-research/aether/request-lifecycle.md:17`

### 4. Response post-processing - `framework/docs/engineering-research/aether/request-lifecycle.md:19`

- Applies CORS/security headers/compression/content-type defaults and `X-Request-ID` behavior. - `framework/docs/engineering-research/aether/request-lifecycle.md:20`

- `http/src/response.rs` is framing authority for HTTP/1 writing (`write_http1_to`), sets/normalizes Content-Length/TE behavior. - `framework/docs/engineering-research/aether/request-lifecycle.md:21`

### 5. HTTP/2/WebSocket specifics - `framework/docs/engineering-research/aether/request-lifecycle.md:23`

- `http2.rs` (feature) maps h2 streams into same service core semantics. - `framework/docs/engineering-research/aether/request-lifecycle.md:24`

- WebSocket upgrade is HTTP/1 mechanism; WS routes over HTTP/2 rejected (`400` per code/docs). WS middleware/handshake path is in serve/app modules (feature-gated). - `framework/docs/engineering-research/aether/request-lifecycle.md:25`

### Observed lifecycle risks/opportunities - `framework/docs/engineering-research/aether/request-lifecycle.md:27`

- Hot-path clones: request id string clone/alloc (PERF-002/003), handler clone (PERF-001), router params clone (PERF-004). - `framework/docs/engineering-research/aether/request-lifecycle.md:28`

- Large control-plane functions in serve/app increase change risk (ARCH-001). - `framework/docs/engineering-research/aether/request-lifecycle.md:29`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Request Lifecycle (Baseline) | 1 | 0 |
| 1. Accept and transport classification (VERIFIED) | 3 | 3 |
| 2. Frontend parsing | 8 | 3 |
| 3. Protocol-independent serve (VERIFIED) | 13 | 4 |
| 4. Response post-processing | 19 | 2 |
| 5. HTTP/2/WebSocket specifics | 23 | 2 |
| Observed lifecycle risks/opportunities | 27 | 2 |

per-file cap: 577 quoted decision lines

