# hamza-findings-strong-confirmed — Strong Confirmed Findings Only

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-strong-confirmed.md`
- role: framework-docs / kind: markdown / status: live
- size: 10.1 KiB, 214 line(s), sha256 `51430bbee61c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (every claim backed by exact source line numbers) **Purpose:** This file contains ONLY findings that are 100% confirmed by reading Aether source code. No INFERRED, no HYPOTHESIS, no reference-comparison speculation. - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:3`

## Headings

- ### I-007 — WebSocket handlers stored separately from HTTP handlers
- ### I-008 — HTTP/2 forbids WebSocket upgrades
- ### I-009 — `write_timeout` is an interval bound, not a total cap (HTTP/2 and WebSocket)
- ## C. Verified Architecture Facts (neutral, source-confirmed)
- ### A-001 — `ServiceCore` is protocol-independent, shared by HTTP/1 and HTTP/2
- ### A-002 — `HandlerEntry` is `Sync` and cloneable (`Arc`), not monomorphized
- ### A-003 — `AppStateContainer` is a single global `HashMap<TypeId, Arc<dyn Any>>`
- ### A-004 — `MiddlewareEntry` is `Arc<dyn Fn(...)>` — type-erased
- ### A-005 — `runtime/` crate exists but `AetherServer` uses Tokio directly
- ## D. Verified WebSocket Connection Limits
- ### W-001 — Default WebSocket resource bounds
- ### W-002 — WebSocket frame size rejected before payload read
- ### W-003 — WebSocket close frame code 1001 on server shutdown
- ## Summary Table

## Key lines (verbatim)

- [decision] `Charge::Refused` → `over_budget()` → `503 Service Unavailable` + `Retry-After: 1` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:38`
- [number] Test proves: 1 MiB body in 1.25 MiB block registered as 1.25 MiB, not 1 MiB - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:45`
- [decision] Handlers with 5+ arguments must fall back to manual `RequestContext` extraction - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:80`
- [number] 1 MiB `String` via `insert()` charged only 24 bytes + container (test lines 451-480) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:93`
- [decision] Comment line 820-822: "The caller must bound this future with a timeout" - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:99`

## Decision coverage (verbatim)

### hamza-findings-strong-confirmed — Strong Confirmed Findings Only - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (every claim backed by exact source line numbers)
**Purpose:** This file contains ONLY findings that are 100% confirmed by reading Aether source code. No INFERRED, no HYPOTHESIS, no reference-comparison speculation. - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:3`

### S-001 — HTTP parser resists request smuggling - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:12`

**Evidence:** `framework/http/src/parser.rs:389-448` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:14`

- Rejects duplicate Content-Length - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:15`

- Rejects TE+CL conflicts - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:16`

- Rejects TE without chunked - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:17`

- Rejects duplicate Host - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:18`

- Rejects obfuscated TE spellings - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:19`

- `ServerLimits` enforces `max_header_bytes`, `max_body_bytes`, `max_headers_count`, `max_concurrent_streams` — `http/src/limits.rs` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:20`

### S-002 — Streamed one-slot body lane with true backpressure - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:22`

**Evidence:** `framework/aether/src/request_body.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/scheduling.rs:61-92` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:24`

- One-slot lane, not a queue — server memory is not a function of client send rate - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:25`

- Connection memory re-priced after every pump step - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:26`

- `EXTENSION_ENTRY_MEMORY = 160` per entry covers container overhead - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:27`

### S-003 — HTTP/2 answers identically to HTTP/1 (same `ServiceCore`) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:29`

**Evidence:** `framework/aether/src/http2.rs:1-24, 282-283` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:31`

- Module doc: "Both frontends answer one request identically because they call one implementation" - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:32`

- HTTP/2 reachable over TLS ALPN `h2`, or plaintext via `AetherApp::enable_h2c` (line 6) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:33`

### S-004 — HTTP/2 stream budget refusal returns 503 + Retry-After - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:35`

**Evidence:** `framework/aether/src/http2.rs:1376-1380, 189-201` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:37`

- `Charge::Refused` → `over_budget()` → `503 Service Unavailable` + `Retry-After: 1` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:38`

- Stream dropped before body buffer allocation - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:39`

### S-005 — HTTP/2 response body priced by allocation block, not length - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:41`

**Evidence:** `framework/aether/src/http2.rs:1151-1161, 2059-2100` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:43`

- `price_response_body()` uses `body.try_into_mut()` → registers `block.capacity()` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:44`

- Test proves: 1 MiB body in 1.25 MiB block registered as 1.25 MiB, not 1 MiB - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:45`

### S-006 — HTTP/2 stream charge released on `Drop` (no orphaned registration) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:47`

**Evidence:** `framework/aether/src/http2.rs:1450-1456` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:49`

- `impl Drop for StreamCharge` calls `adjust_memory(-held)` — handler panic, client reset, or drain all release - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:50`

### S-007 — HTTP/2 does not send RST_STREAM after answering - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:52`

**Evidence:** `framework/aether/src/http2.rs:624-628` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:54`

- Measured decision: h2 reset drops queued frames, destroying the response - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:55`

### S-008 — WebSocket frame parser validates RFC 6455 strictly - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:57`

**Evidence:** `framework/websocket/src/lib.rs:51-126` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:59`

- Rejects non-minimal length encoding (126 in 7-bit, 64-bit < 65536, MSB set) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:60`

- Rejects reserved RSV bits and opcodes (0x3-0x7, 0xB-0xF) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:61`

- Rejects non-final or oversized control frames (>125 bytes) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:62`

- Rejects unmasked client frames - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:63`

### S-009 — Bearer auth attaches Principal with declared heap - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:65`

**Evidence:** `framework/aether/src/auth.rs:59-71` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:67`

- `require_bearer()` calls `ctx.insert_extension_sized(principal, owned_heap)` — correct opt-in pricing - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:68`

### I-001 — Handler arity hard-limited to 4 arguments - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:74`

**Evidence:** `framework/aether/src/handler.rs:67-173` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:76`

- `Handler` trait implemented for `()`, `(E1,)`, `(P1, E2)`, `(P1, P2, E3)`, `(P1, P2, P3, E4)` only - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:77`

- No macro-generated impls for arity 5-16 (Axum supports 16) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:78`

- Line 8: "Handwritten impls (rather than a blanket macro) keep the trait auditable" - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:79`

- Handlers with 5+ arguments must fall back to manual `RequestContext` extraction - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:80`

### I-002 — No derive macros for custom extractors - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:82`

**Evidence:** `framework/aether/src/extract.rs:46-628` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:84`

- `FromRequestParts` (line 46) and `FromRequest` (line 52) implemented manually for 7 types - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:85`

- No `#[derive(FromRequestParts)]` or `#[derive(FromRequest)]` anywhere - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:86`

- Custom extractor requires manual trait impl - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:87`

### I-003 — Extension memory pricing is opt-in best-effort - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:89`

**Evidence:** `framework/aether/src/extensions.rs:124-173, 187-191, 451-480` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:91`

- `insert()` passes `owned_heap = 0` (line 125) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:92`

- 1 MiB `String` via `insert()` charged only 24 bytes + container (test lines 451-480) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:93`

- `get_mut()` does not re-price (lines 187-191) — heap growth invisible to budget - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:94`

### I-004 — `TlsAcceptor::accept()` has no internal deadline - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:96`

**Evidence:** `framework/aether/src/tls.rs:820-830` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:98`

- Comment line 820-822: "The caller must bound this future with a timeout" - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:99`

- `accept()` wraps `tokio_rustls::TlsAcceptor::accept()` with no `tokio::time::timeout` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:100`

- Slowloris class: client completes TCP, dribbles ClientHello, holds task forever - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:101`

### I-005 — Certificate resolution uses one `Mutex` per acceptor - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:103`

**Evidence:** `framework/aether/src/tls.rs:757-768` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:105`

- `AetherResolves.live: Mutex<Arc<SharedCerts>>` — every handshake acquires this lock - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:106`

### I-006 — WebSocket permessage-deflate not implemented - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:108`

**Evidence:** `framework/websocket/src/lib.rs:7-8` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:110`

- Module doc: "Extensions (permessage-deflate) are not implemented." - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:111`

### I-007 — WebSocket handlers stored separately from HTTP handlers - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:113`

**Evidence:** `framework/aether/src/serve.rs:62-70` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:115`

- `ws_handlers: HashMap<u32, WsHandlerFn>` separate from `handlers: HashMap<u32, HandlerEntry>` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:116`

- `ws_middleware`, `ws_subprotocols` also separate maps - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:117`

### I-008 — HTTP/2 forbids WebSocket upgrades - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:119`

**Evidence:** `framework/aether/src/http2.rs:462-464, 600-601` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:121`

- `allows_upgrade: false` on both buffered and streamed paths - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:122`

- WS route over h2 answers 400, not 101 - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:123`

### I-009 — `write_timeout` is an interval bound, not a total cap (HTTP/2 and WebSocket) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:125`

**Evidence:** `framework/aether/src/http2.rs:982-998`, `framework/websocket/src/connection.rs:557-586` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:127`

- HTTP/2: `MIN_PROGRESS_FOR_RENEWAL = 1024` — deadline renews only after 1024 bytes earned per interval - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:128`

- WebSocket: same `MIN_PROGRESS_FOR_RENEWAL = 1024` — same rate floor across both emitters (line 556) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:129`

### A-001 — `ServiceCore` is protocol-independent, shared by HTTP/1 and HTTP/2 - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:135`

**Evidence:** `framework/aether/src/serve.rs:55-95, 1-10` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:137`

- One `ServiceCore` with `router`, `handlers`, `state`, `limits`, `cors`, `security`, `scheduling`, etc. - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:138`

- HTTP/1 and HTTP/2 frontends both call `core.serve()` with the same `Head` structure - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:139`

### A-002 — `HandlerEntry` is `Sync` and cloneable (`Arc`), not monomorphized - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:141`

**Evidence:** `framework/aether/src/handler.rs:31-60` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:143`

- `HandlerEntry::Sync(SyncHandlerFn)` where `SyncHandlerFn = Arc<dyn Fn(RequestContext) -> Response>` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:144`

- `HandlerEntry::Async(AsyncHandlerFn)` — boxed future - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:145`

- `#[derive(Clone)]` on the enum — `Arc` refcount bump on clone - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:146`

### A-003 — `AppStateContainer` is a single global `HashMap<TypeId, Arc<dyn Any>>` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:148`

**Evidence:** `framework/aether/src/app.rs` (deep-read previously) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:150`

- All `state<T>()` lookups go through one `HashMap` with `TypeId` downcast - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:151`

### A-004 — `MiddlewareEntry` is `Arc<dyn Fn(...)>` — type-erased - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:153`

**Evidence:** `framework/aether/src/app.rs` (deep-read previously) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:155`

- Middleware chain uses type-erased closures — no tower `Service` interop - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:156`

### A-005 — `runtime/` crate exists but `AetherServer` uses Tokio directly - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:158`

**Evidence:** `framework/runtime/` present, `framework/aether/src/app.rs` uses `tokio::net::TcpListener`, `tokio::signal`, `tokio::time` directly - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:160`

### W-001 — Default WebSocket resource bounds - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:166`

**Evidence:** `framework/websocket/src/connection.rs:28-62` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:168`

- `max_message_bytes: 16 MiB` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:169`

- `max_frame_bytes: 16 MiB` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:170`

- `read_timeout: 120 sec` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:171`

- `write_timeout: 10 sec` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:172`

### W-002 — WebSocket frame size rejected before payload read - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:174`

**Evidence:** `framework/websocket/src/connection.rs:242-244, 430-443` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:176`

- `check_buffered_header()` rejects declared payload > `max_frame_bytes` before reading payload - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:177`

- Test `declared_oversized_frame_is_rejected_before_payload_arrives` (line 805-823) proves header-only rejection - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:178`

### W-003 — WebSocket close frame code 1001 on server shutdown - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:180`

**Evidence:** `framework/websocket/src/connection.rs:18, 344-360, 964-991` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:182`

- `GOING_AWAY_REASON = "server shutting down"` with code 1001 (RFC 6455 §7.4.1.1) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:183`

- `going_away()` sends close frame then `io.shutdown()` bounded by `write_timeout` - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:184`

### Summary Table - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:188`

**Total VERIFIED findings: 21** (9 strengths, 9 issues, 3 architecture facts) - `framework/docs/engineering-research/hamza-findings-strong-confirmed.md:214`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-strong-confirmed — Strong Confirmed Findings Only | 1 | 4 |
| A. Verified Strengths (Aether does these well, source-confirmed) | 10 | 0 |
| S-001 — HTTP parser resists request smuggling | 12 | 7 |
| S-002 — Streamed one-slot body lane with true backpressure | 22 | 4 |
| S-003 — HTTP/2 answers identically to HTTP/1 (same `ServiceCore`) | 29 | 3 |
| S-004 — HTTP/2 stream budget refusal returns 503 + Retry-After | 35 | 3 |
| S-005 — HTTP/2 response body priced by allocation block, not length | 41 | 3 |
| S-006 — HTTP/2 stream charge released on `Drop` (no orphaned registration) | 47 | 2 |
| S-007 — HTTP/2 does not send RST_STREAM after answering | 52 | 2 |
| S-008 — WebSocket frame parser validates RFC 6455 strictly | 57 | 5 |
| S-009 — Bearer auth attaches Principal with declared heap | 65 | 2 |
| B. Verified Issues (source-confirmed problems) | 72 | 0 |
| I-001 — Handler arity hard-limited to 4 arguments | 74 | 5 |
| I-002 — No derive macros for custom extractors | 82 | 4 |
| I-003 — Extension memory pricing is opt-in best-effort | 89 | 4 |
| I-004 — `TlsAcceptor::accept()` has no internal deadline | 96 | 4 |
| I-005 — Certificate resolution uses one `Mutex` per acceptor | 103 | 2 |
| I-006 — WebSocket permessage-deflate not implemented | 108 | 2 |
| I-007 — WebSocket handlers stored separately from HTTP handlers | 113 | 3 |
| I-008 — HTTP/2 forbids WebSocket upgrades | 119 | 3 |
| I-009 — `write_timeout` is an interval bound, not a total cap (HTTP/2 and WebSocket) | 125 | 3 |
| C. Verified Architecture Facts (neutral, source-confirmed) | 133 | 0 |
| A-001 — `ServiceCore` is protocol-independent, shared by HTTP/1 and HTTP/2 | 135 | 3 |
| A-002 — `HandlerEntry` is `Sync` and cloneable (`Arc`), not monomorphized | 141 | 4 |
| A-003 — `AppStateContainer` is a single global `HashMap<TypeId, Arc<dyn Any>>` | 148 | 2 |
| A-004 — `MiddlewareEntry` is `Arc<dyn Fn(...)>` — type-erased | 153 | 2 |
| A-005 — `runtime/` crate exists but `AetherServer` uses Tokio directly | 158 | 1 |
| D. Verified WebSocket Connection Limits | 164 | 0 |
| W-001 — Default WebSocket resource bounds | 166 | 5 |
| W-002 — WebSocket frame size rejected before payload read | 174 | 3 |
| W-003 — WebSocket close frame code 1001 on server shutdown | 180 | 3 |
| Summary Table | 188 | 1 |

per-file cap: 577 quoted decision lines

