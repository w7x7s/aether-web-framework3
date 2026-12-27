# hamza-findings-aether-confirmed — Aether Confirmed Findings (Source-Verified)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-aether-confirmed.md`
- role: framework-docs / kind: markdown / status: live
- size: 11.6 KiB, 270 line(s), sha256 `e1a73cebaba8`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (every claim backed by exact source line numbers) **Source:** `framework/aether/src/` and `framework/http/src/` — deep-read in this session - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:3`

## Headings

- ## TLS-001 — `TlsAcceptor::accept()` has no internal deadline (VERIFIED)
- ## TLS-002 — Certificate resolution uses one `Mutex` per acceptor (VERIFIED)
- ## WS-004 — permessage-deflate extension not implemented (VERIFIED)
- ## WS-005 — WebSocket frame parser validates minimal length encoding (VERIFIED)
- ## HTTP2-001 — HTTP/2 frontend is implemented and answers identically to HTTP/1 (VERIFIED)
- ## HTTP2-002 — HTTP/2 forbids WebSocket upgrades (VERIFIED)
- ## HTTP2-003 — HTTP/2 stream budget refusal returns 503 with Retry-After (VERIFIED)
- ## HTTP2-004 — HTTP/2 `write_timeout` is an interval bound, not a total cap (VERIFIED)
- ## HTTP2-005 — HTTP/2 does not send RST_STREAM after answering (VERIFIED)
- ## HTTP2-006 — HTTP/2 response body priced by allocation block, not length (VERIFIED)
- ## HTTP2-007 — HTTP/2 stream charge released on Drop (VERIFIED)
- ## MID-001 — Middleware crate has 8 modules, no compression by default (VERIFIED)
- ## AUTH-001 — Bearer auth middleware attaches Principal with declared heap (VERIFIED)
- ## Summary: upgraded findings

## Key lines (verbatim)

- [decision] **Source evidence:** The file defines two traits, `FromRequestParts` (line 46) and `FromRequest` (line 52), and implements them manually for `Path<T>` (line 476), `Query<T>` (line 488), `State<T>` (line 520), `Extension<T>` (line 532), `Json<T>` (line 544), `Form<T>` (line 576), and `RequestContext` (line 615). There is **no** `#[derive(FromRequestParts)]` or `#[derive(FromRequest)]` macro anywhere in the file. A custom extractor must be implemented by hand for each type. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:17`
- [number] `Extensions::insert_sized()` (line 136) computes `price = EXTENSION_ENTRY_MEMORY + size_of::<T>() + owned_heap` (line 141). A 1 MiB `String` inserted via `insert()` is charged only `size_of::<String>()` (24 bytes) plus the container constant — the megabyte behind it is invisible (test at lines 451-480 proves this: a 1 MiB string undeclared is charged as `string_price`, not `string_price + 1 MiB`). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:34`
- [decision] The comment at lines 820-822 explicitly states: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." There is no `tokio::time::timeout` wrapping inside `accept()`. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:59`
- [decision] **Source evidence:** `Charge::Refused` state (line 1390) triggers `over_budget()` (lines 1376-1380) which returns `503 Service Unavailable` with `Retry-After: 1`. The stream task is dropped before allocating a body buffer (lines 189-201). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:156`
- [number] **Source evidence:** `price_response_body()` (lines 1151-1161) uses `body.try_into_mut()` to recover the allocation block and registers `block.capacity()` — not `body.len()`. Test at lines 2059-2100 confirms: a 1 MiB body inside a 1.25 MiB block is registered as `CONN_BASE_MEMORY + STREAM_BASE_MEMORY + BLOCK` (1.25 MiB), not by length. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:195`

## Decision coverage (verbatim)

### hamza-findings-aether-confirmed — Aether Confirmed Findings (Source-Verified) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (every claim backed by exact source line numbers)
**Source:** `framework/aether/src/` and `framework/http/src/` — deep-read in this session - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:3`

### EX-001 — No derive macros for custom extractors (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:10`

**Category:** Developer Experience
**Subsystem:** middleware / extractors
**Severity:** High
**Evidence:** `framework/aether/src/extract.rs:46-628` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:12`

**Source evidence:** The file defines two traits, `FromRequestParts` (line 46) and `FromRequest` (line 52), and implements them manually for `Path<T>` (line 476), `Query<T>` (line 488), `State<T>` (line 520), `Extension<T>` (line 532), `Json<T>` (line 544), `Form<T>` (line 576), and `RequestContext` (line 615). There is **no** `#[derive(FromRequestParts)]` or `#[derive(FromRequest)]` macro anywhere in the file. A custom extractor must be implemented by hand for each type. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:17`

**Reference comparison:** Axum provides `#[derive(FromRequestParts)]` / `#[derive(FromRequest)]`. Rocket uses proc macros for arbitrary arity and extraction. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:19`

**Status:** Confirmed — DX-002 upgraded from INFERRED to VERIFIED. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:21`

### EX-002 — Extension pricing is opt-in and best-effort (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:25`

- `Extensions::insert()` (line 124) calls `insert_sized(value, 0)` — declares zero heap bytes. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:33`

- `Extensions::insert_sized()` (line 136) computes `price = EXTENSION_ENTRY_MEMORY + size_of::<T>() + owned_heap` (line 141). A 1 MiB `String` inserted via `insert()` is charged only `size_of::<String>()` (24 bytes) plus the container constant — the megabyte behind it is invisible (test at lines 451-480 proves this: a 1 MiB string undeclared is charged as `string_price`, not `string_price + 1 MiB`). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:34`

- `Extensions::get_mut()` (lines 187-191) mutates the value **without re-pricing** — heap growth via `get_mut` is invisible to the budget. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:35`

**Status:** Confirmed — MEM-001 upgraded from INFERRED to VERIFIED. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:37`

### TLS-001 — `TlsAcceptor::accept()` has no internal deadline (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:41`

**Category:** Networking / Security
**Subsystem:** networking-and-http
**Severity:** Medium
**Evidence:** `framework/aether/src/tls.rs:823-830`, `tls.rs:820-822` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:43`

**Source evidence:** - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:48`

The comment at lines 820-822 explicitly states: "The caller must bound this future with a timeout: a client that completes a TCP handshake and then dribbles ClientHello bytes holds a task and a buffer otherwise." There is no `tokio::time::timeout` wrapping inside `accept()`. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:59`

**Status:** Confirmed — NET-002 upgraded from DOCUMENTED to VERIFIED. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:61`

### TLS-002 — Certificate resolution uses one `Mutex` per acceptor (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:65`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:86`

### WS-004 — permessage-deflate extension not implemented (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:90`

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence:** `framework/websocket/src/lib.rs:7-8` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:92`

**Source evidence:** The module doc states: "Extensions (permessage-deflate) are not implemented." - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:97`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:99`

### WS-005 — WebSocket frame parser validates minimal length encoding (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:103`

- Non-minimal 16-bit length (126 encoded in 7-bit form) — test at line 242-249 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:111`

- Non-minimal 64-bit length (value < 65536 encoded as 127) — test at line 251-255 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:112`

- MSB set in 64-bit length — test at line 257-260 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:113`

- Reserved RSV bits (0x40, 0x20, 0x10) — line 58-60 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:114`

- Reserved opcodes (0x3-0x7, 0xB-0xF) — line 70-72 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:115`

- Control frames that are not final or exceed 125 bytes — line 100-103 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:116`

- Unmasked client frames — line 137-139 - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:117`

**Status:** New confirmed finding (strength). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:119`

### HTTP2-001 — HTTP/2 frontend is implemented and answers identically to HTTP/1 (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:123`

**Category:** Architecture
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence:** `framework/aether/src/http2.rs:1-24`, `http2.rs:282-283` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:125`

**Source evidence:** Module doc (lines 1-24): "The HTTP/2 frontend: `h2`'s stream machinery wired onto the same [`ServiceCore`] that answers HTTP/1." Line 283: "Both frontends answer one request identically because they call one implementation." HTTP/2 is reachable over TLS with ALPN `h2`, and over plaintext via `AetherApp::enable_h2c` (line 6). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:130`

**Status:** New confirmed finding (strength). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:132`

### HTTP2-002 — HTTP/2 forbids WebSocket upgrades (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:136`

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:462-464`, `http2.rs:600-601` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:138`

**Source evidence:** Both `serve_request` (line 464) and `serve_streamed` (line 600) set `allows_upgrade: false`. Line 462-463: "RFC 9113 §8.1: HTTP/2 has no Upgrade mechanism, so the core answers a WebSocket route with 400 instead of emitting a 101 that would mis-frame the stream." - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:143`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:145`

### HTTP2-003 — HTTP/2 stream budget refusal returns 503 with Retry-After (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:149`

**Category:** Concurrency / Memory
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence:** `framework/aether/src/http2.rs:1376-1380`, `http2.rs:189-201` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:151`

**Source evidence:** `Charge::Refused` state (line 1390) triggers `over_budget()` (lines 1376-1380) which returns `503 Service Unavailable` with `Retry-After: 1`. The stream task is dropped before allocating a body buffer (lines 189-201). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:156`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:158`

### HTTP2-004 — HTTP/2 `write_timeout` is an interval bound, not a total cap (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:162`

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:982-998`, `http2.rs:1201-1272` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:164`

**Source evidence:** Lines 982-998 explain: "HTTP/2 multiplexes responses on one connection, so a total per-response cap would cut the wrong unit. Here `write_timeout` is the longest interval the peer may leave this stream with no send progress." `MIN_PROGRESS_FOR_RENEWAL = 1024` (line 980) — the deadline renews only after 1024 bytes are earned per interval. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:169`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:171`

### HTTP2-005 — HTTP/2 does not send RST_STREAM after answering (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:175`

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence:** `framework/aether/src/http2.rs:624-628` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:177`

**Source evidence:** Lines 624-628: "RST_STREAM(NO_ERROR) — RFC 9113 §8.1's own way to end an answered request — is not sent, and that is a measured decision: h2 implements a reset by dropping the stream's queued frames, so a reset issued just after the response is queued destroys the response it was meant to follow." - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:182`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:184`

### HTTP2-006 — HTTP/2 response body priced by allocation block, not length (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:188`

**Category:** Memory
**Subsystem:** memory-management
**Severity:** — (strength)
**Evidence:** `framework/aether/src/http2.rs:1151-1161`, `http2.rs:2059-2100` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:190`

**Source evidence:** `price_response_body()` (lines 1151-1161) uses `body.try_into_mut()` to recover the allocation block and registers `block.capacity()` — not `body.len()`. Test at lines 2059-2100 confirms: a 1 MiB body inside a 1.25 MiB block is registered as `CONN_BASE_MEMORY + STREAM_BASE_MEMORY + BLOCK` (1.25 MiB), not by length. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:195`

**Status:** New confirmed finding (strength). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:197`

### HTTP2-007 — HTTP/2 stream charge released on Drop (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:201`

**Status:** New confirmed finding (strength). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:220`

### MID-001 — Middleware crate has 8 modules, no compression by default (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:224`

**Category:** Developer Experience / Architecture
**Subsystem:** middleware
**Severity:** Low
**Evidence:** `framework/middleware/src/lib.rs:1-19` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:226`

**Source evidence:** Modules: `compression` (behind `cfg(feature = "compression")`), `cors`, `forwarded`, `host_validation`, `logger`, `rate_limit`, `security`. Compression is opt-in via feature flag; all others are unconditional. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:231`

**Status:** New confirmed finding. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:233`

### AUTH-001 — Bearer auth middleware attaches Principal with declared heap (VERIFIED) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:237`

**Category:** Security
**Subsystem:** security
**Severity:** — (strength)
**Evidence:** `framework/aether/src/auth.rs:59-71` - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:239`

**Source evidence:** `require_bearer()` (lines 59-71) calls `ctx.insert_extension_sized(principal, owned_heap)` (line 66) — using the opt-in sized declaration so the Principal's heap is actually priced against the memory budget. This is the correct usage pattern for `insert_sized`. - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:244`

**Status:** New confirmed finding (strength). - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:246`

### Summary: upgraded findings - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:250`

**Total confirmed VERIFIED findings:** 15 (including the 2 previous: SEC-001, HTTP-002) - `framework/docs/engineering-research/hamza-findings-aether-confirmed.md:270`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-aether-confirmed — Aether Confirmed Findings (Source-Verified) | 1 | 4 |
| EX-001 — No derive macros for custom extractors (VERIFIED) | 10 | 7 |
| EX-002 — Extension pricing is opt-in and best-effort (VERIFIED) | 25 | 4 |
| TLS-001 — `TlsAcceptor::accept()` has no internal deadline (VERIFIED) | 41 | 7 |
| TLS-002 — Certificate resolution uses one `Mutex` per acceptor (VERIFIED) | 65 | 1 |
| WS-004 — permessage-deflate extension not implemented (VERIFIED) | 90 | 6 |
| WS-005 — WebSocket frame parser validates minimal length encoding (VERIFIED) | 103 | 8 |
| HTTP2-001 — HTTP/2 frontend is implemented and answers identically to HTTP/1 (VERIFIED) | 123 | 6 |
| HTTP2-002 — HTTP/2 forbids WebSocket upgrades (VERIFIED) | 136 | 6 |
| HTTP2-003 — HTTP/2 stream budget refusal returns 503 with Retry-After (VERIFIED) | 149 | 6 |
| HTTP2-004 — HTTP/2 `write_timeout` is an interval bound, not a total cap (VERIFIED) | 162 | 6 |
| HTTP2-005 — HTTP/2 does not send RST_STREAM after answering (VERIFIED) | 175 | 6 |
| HTTP2-006 — HTTP/2 response body priced by allocation block, not length (VERIFIED) | 188 | 6 |
| HTTP2-007 — HTTP/2 stream charge released on Drop (VERIFIED) | 201 | 1 |
| MID-001 — Middleware crate has 8 modules, no compression by default (VERIFIED) | 224 | 6 |
| AUTH-001 — Bearer auth middleware attaches Principal with declared heap (VERIFIED) | 237 | 6 |
| Summary: upgraded findings | 250 | 1 |

per-file cap: 577 quoted decision lines

