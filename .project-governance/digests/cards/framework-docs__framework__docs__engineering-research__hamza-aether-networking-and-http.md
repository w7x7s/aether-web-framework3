# hamza-aether-networking-and-http — Aether Networking and HTTP

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-networking-and-http.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.5 KiB, 122 line(s), sha256 `2e3d4bf6bfd2`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / DOCUMENTED / INFERRED (direct source inspection) **Source:** `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/http/src/limits.rs`, `framework/http/src/header.rs`, `framework/http/src/method.rs` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:3`

## Headings

- # hamza-aether-networking-and-http — Aether Networking and HTTP
- ## 1. Transport layer (`transport.rs`)
- ## 2. HTTP parser (`http/src/parser.rs`)
- ## 3. Limits (`http/src/limits.rs`)
- ## 4. Response (`http/src/response.rs`)
- ## 5. Header map (`http/src/header.rs`)
- ## 6. Method (`http/src/method.rs`)
- ## 7. Weaknesses (inferred)
- ## 8. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] Returns `(Stream, Frontend)` or `Refused` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:18`
- [decision] `Refused` variants: `Empty`, `TimedOut`, `Io`, `NoTlsConfigured`, `PlaintextRefused`, `Handshake`, `Http2NotSupported` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:19`
- [decision] Obfuscated TE spellings → rejected - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:54`

## Decision coverage (verbatim)

### hamza-aether-networking-and-http — Aether Networking and HTTP - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / DOCUMENTED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/transport.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/http/src/limits.rs`, `framework/http/src/header.rs`, `framework/http/src/method.rs` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:3`

### 1. Transport layer (`transport.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:8`

`Stream` enum — type-erased byte stream: - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:10`

- `Plain(TcpStream)` — plaintext TCP - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:11`

- `Tls(tokio_rustls::server::TlsStream<TcpStream>)` — TLS (feature-gated) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:12`

Implements `AsyncRead`, `AsyncWrite`, `poll_shutdown`. `peer_addr()` returns transport peer. `negotiated_alpn()` returns ALPN for TLS. - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:14`

`establish()` (`transport.rs:179`) — accepts `TcpStream`, classifies protocol, wraps transport: - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:16`

- Bounded by `first_byte_timeout` (first byte) and `handshake_timeout` (TLS) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:17`

- Returns `(Stream, Frontend)` or `Refused` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:18`

- `Refused` variants: `Empty`, `TimedOut`, `Io`, `NoTlsConfigured`, `PlaintextRefused`, `Handshake`, `Http2NotSupported` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:19`

`classify()` (`transport.rs:304`) — non-consuming `peek()`-based classifier: - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:21`

- 3 bytes separates TLS (`0x16 0x03 xx`) from method token; 24 bytes for h2 preface - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:22`

- `CLASSIFY_RETRY_LIMIT = 4` retries, 25ms each → max 100ms wait - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:23`

- Does not consume bytes — HTTP/1 parser and rustls see the original bytes - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:24`

- `decide_final()` / `decide()` — final verdict from prefix - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:25`

`Frontend` enum: `Http1`, `Http2` (feature-gated). - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:27`

### 2. HTTP parser (`http/src/parser.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:29`

- `method: Method`, `raw_uri: &'req str`, `path: &'req str`, `query_str: Option<&'req str>` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:34`

- `version: u8`, `version_minor: u8` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:35`

- `headers: HeaderMap<'req>`, `body: &'req [u8]` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:36`

- `RequestView::parse()` — Content-Length only - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:39`

- `parse_request_head()` — streaming, head-only, no body ceiling - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:40`

- `parse_request_incremental()` — resumable, connection-loop entry - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:41`

- `parse_request()` — whole-buffer convenience - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:42`

- `pos`, `body: Vec<u8>`, `chunk_remaining`, `in_chunk`, `in_trailers`, `trailer_bytes`, `trailer_count`, `complete` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:45`

- `stream_feed()` — decode and hand out immediately, clear buffer — resident memory = one wire window + one decoded window - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:46`

- `body_capacity_bytes()` — Vec allocated capacity (doubling), used for memory pricing - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:47`

- Duplicate `Content-Length` → `MalformedRequest` (CL.TE) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:50`

- `Transfer-Encoding` + `Content-Length` → `MalformedRequest` (TE.CL) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:51`

- TE without chunked → `MalformedRequest` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:52`

- Duplicate `Host` → `MalformedRequest` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:53`

- Obfuscated TE spellings → rejected - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:54`

- Trailer fields cannot carry `content-length`, `transfer-encoding`, `host` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:55`

`BodyFraming` enum: `None`, `ContentLength(usize)`, `Chunked`. - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:57`

### 3. Limits (`http/src/limits.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:59`

Wire budget: `max_header_bytes + max_body_bytes` = 2,105,344 bytes. Chunked uploads hit this first (350,879 payload bytes with one-byte chunks). - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:77`

### 4. Response (`http/src/response.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:79`

- `status: u16`, `status_text: &'static str` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:82`

- `headers: ResponseHeaders` (`SmallVec<[(&'static str, Cow<'static, str>); 2]>`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:83`

- `body: Bytes`, `stream: Option<BodyStream>` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:84`

- Derives `Content-Length` from `body.len()`, ignores caller-set `Content-Length` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:87`

- Suppresses caller-set `Transfer-Encoding` (response-splitting prevention) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:88`

- Sanitizes header values (CR/LF/NUL stripped) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:89`

- Thread-local `Date` cache (one format per second per thread) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:90`

`canonical_reason(status)` — IANA reason phrases. - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:94`

### 5. Header map (`http/src/header.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:96`

Not deep-read. Exports `HeaderMap`, `HeaderView`, `standard_headers::HOST`. Referenced by parser. - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:98`

### 6. Method (`http/src/method.rs`) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:100`

Not deep-read. `Method` uses bitmask representation for O(1) method checks. Referenced by parser and serve. - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:102`

### 8. Open questions - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:112`

- `header.rs`, `method.rs`, `url.rs`, `multipart.rs`, `static_files.rs` not deep-read - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:114`

- HTTP/2 frontend (`http2.rs`) not deep-read — how HEADERS/DATA frames map to `ServiceCore::serve()` - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:115`

- Exact `write_timeout` enforcement point (response writer, not just config field) - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:116`

### Related findings - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:118`

- SEC-001: parser/limits smuggling/budget posture - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:120`

- HTTP-002: streamed one-slot lane + repricing - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:121`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-aether-networking-and-http.md:122`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-networking-and-http — Aether Networking and HTTP | 1 | 4 |
| 1. Transport layer (`transport.rs`) | 8 | 14 |
| 2. HTTP parser (`http/src/parser.rs`) | 29 | 17 |
| 3. Limits (`http/src/limits.rs`) | 59 | 1 |
| 4. Response (`http/src/response.rs`) | 79 | 8 |
| 5. Header map (`http/src/header.rs`) | 96 | 1 |
| 6. Method (`http/src/method.rs`) | 100 | 1 |
| 7. Weaknesses (inferred) | 104 | 0 |
| 8. Open questions | 112 | 3 |
| Related findings | 118 | 3 |

per-file cap: 577 quoted decision lines

