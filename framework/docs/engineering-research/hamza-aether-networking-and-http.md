# hamza-aether-networking-and-http — Aether Networking and HTTP

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / DOCUMENTED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/http/src/limits.rs`, `framework/http/src/header.rs`, `framework/http/src/method.rs`

## 1. Transport layer (`transport.rs`)

`Stream` enum — type-erased byte stream:
- `Plain(TcpStream)` — plaintext TCP
- `Tls(tokio_rustls::server::TlsStream<TcpStream>)` — TLS (feature-gated)

Implements `AsyncRead`, `AsyncWrite`, `poll_shutdown`. `peer_addr()` returns transport peer. `negotiated_alpn()` returns ALPN for TLS.

`establish()` (`transport.rs:179`) — accepts `TcpStream`, classifies protocol, wraps transport:
- Bounded by `first_byte_timeout` (first byte) and `handshake_timeout` (TLS)
- Returns `(Stream, Frontend)` or `Refused`
- `Refused` variants: `Empty`, `TimedOut`, `Io`, `NoTlsConfigured`, `PlaintextRefused`, `Handshake`, `Http2NotSupported`

`classify()` (`transport.rs:304`) — non-consuming `peek()`-based classifier:
- 3 bytes separates TLS (`0x16 0x03 xx`) from method token; 24 bytes for h2 preface
- `CLASSIFY_RETRY_LIMIT = 4` retries, 25ms each → max 100ms wait
- Does not consume bytes — HTTP/1 parser and rustls see the original bytes
- `decide_final()` / `decide()` — final verdict from prefix

`Frontend` enum: `Http1`, `Http2` (feature-gated).

## 2. HTTP parser (`http/src/parser.rs`)

Built on `httparse` with strict RFC 9112 framing.

`RequestView<'req>` — zero-copy borrowed view:
- `method: Method`, `raw_uri: &'req str`, `path: &'req str`, `query_str: Option<&'req str>`
- `version: u8`, `version_minor: u8`
- `headers: HeaderMap<'req>`, `body: &'req [u8]`

Entry points:
- `RequestView::parse()` — Content-Length only
- `parse_request_head()` — streaming, head-only, no body ceiling
- `parse_request_incremental()` — resumable, connection-loop entry
- `parse_request()` — whole-buffer convenience

`ChunkedBodyDecoder` — resumable chunked decode state across reads:
- `pos`, `body: Vec<u8>`, `chunk_remaining`, `in_chunk`, `in_trailers`, `trailer_bytes`, `trailer_count`, `complete`
- `stream_feed()` — decode and hand out immediately, clear buffer — resident memory = one wire window + one decoded window
- `body_capacity_bytes()` — Vec allocated capacity (doubling), used for memory pricing

Smuggling protections (VERIFIED):
- Duplicate `Content-Length` → `MalformedRequest` (CL.TE)
- `Transfer-Encoding` + `Content-Length` → `MalformedRequest` (TE.CL)
- TE without chunked → `MalformedRequest`
- Duplicate `Host` → `MalformedRequest`
- Obfuscated TE spellings → rejected
- Trailer fields cannot carry `content-length`, `transfer-encoding`, `host`

`BodyFraming` enum: `None`, `ContentLength(usize)`, `Chunked`.

## 3. Limits (`http/src/limits.rs`)

`ServerLimits` defaults:
| Field | Default | Role |
|---|---|---|
| `max_header_bytes` | 8 KiB | Head budget |
| `max_body_bytes` | 2 MiB | Buffered body ceiling (decoded) |
| `max_stream_body_bytes` | 64 MiB | Streamed body transfer ceiling |
| `max_headers_count` | 100 | Field line count |
| `max_concurrent_streams` | 100 | HTTP/2 streams per connection |
| `max_connections` | 10,000 | Concurrent connections |
| `read_timeout` | 5s | Slowloris mitigation |
| `write_timeout` | 10s | Response write |
| `keep_alive_timeout` | 60s | Idle keep-alive |
| `request_timeout` | 30s | Handler execution |
| `receive_timeout` | 30s | Request arrival |
| `tls_handshake_timeout` | 10s | TLS handshake |

Wire budget: `max_header_bytes + max_body_bytes` = 2,105,344 bytes. Chunked uploads hit this first (350,879 payload bytes with one-byte chunks).

## 4. Response (`http/src/response.rs`)

`Response`:
- `status: u16`, `status_text: &'static str`
- `headers: ResponseHeaders` (`SmallVec<[(&'static str, Cow<'static, str>); 2]>`)
- `body: Bytes`, `stream: Option<BodyStream>`

`write_http1_to()` — sole framing authority:
- Derives `Content-Length` from `body.len()`, ignores caller-set `Content-Length`
- Suppresses caller-set `Transfer-Encoding` (response-splitting prevention)
- Sanitizes header values (CR/LF/NUL stripped)
- Thread-local `Date` cache (one format per second per thread)

`BodySource` trait — pull-based chunk source. `BodyStream` wraps it. `from_chunks()` collects into `Vec` then iterates.

`canonical_reason(status)` — IANA reason phrases.

## 5. Header map (`http/src/header.rs`)

Not deep-read. Exports `HeaderMap`, `HeaderView`, `standard_headers::HOST`. Referenced by parser.

## 6. Method (`http/src/method.rs`)

Not deep-read. `Method` uses bitmask representation for O(1) method checks. Referenced by parser and serve.

## 7. Weaknesses (inferred)

| ID | Issue | Evidence class |
|---|---|---|
| HTTP-001 | `Allow` header unconditional push / possible duplication | INFERRED |
| NET-001 | `classify()` uses `tokio::time::sleep` between peeks — 25ms granularity | INFERRED |
| NET-002 | TLS handshake uses `tokio_rustls` — migration path to rustls-ephemeral or other TLS not evaluated | INFERRED |

## 8. Open questions

- `header.rs`, `method.rs`, `url.rs`, `multipart.rs`, `static_files.rs` not deep-read
- HTTP/2 frontend (`http2.rs`) not deep-read — how HEADERS/DATA frames map to `ServiceCore::serve()`
- Exact `write_timeout` enforcement point (response writer, not just config field)

## Related findings

- SEC-001: parser/limits smuggling/budget posture
- HTTP-002: streamed one-slot lane + repricing
- MEM-001: extension pricing best-effort by design
