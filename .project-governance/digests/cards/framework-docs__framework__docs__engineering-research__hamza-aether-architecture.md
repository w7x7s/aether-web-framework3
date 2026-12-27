# hamza-aether-architecture — Aether Application Architecture

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-architecture.md`
- role: framework-docs / kind: markdown / status: live
- size: 6.0 KiB, 104 line(s), sha256 `ddc5e4b992d9`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (direct source inspection) **Source:** `framework/aether/src/lib.rs`, `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/config.rs` - `framework/docs/engineering-research/hamza-aether-architecture.md:3`

## Headings

- # hamza-aether-architecture — Aether Application Architecture
- ## 1. Crate layout
- ## 2. AetherApp — the application object
- ## 3. AetherServer — serving
- ## 4. ServiceCore — protocol-independent serving core
- ## 5. Request flow (protocol-independent)
- ## 6. Key architectural decisions
- ## 7. Structural notes
- ## 8. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] `SHED_CLASSIFY_GRACE = 250ms` — bound for refused/empty connections awaiting classification - `framework/docs/engineering-research/hamza-aether-architecture.md:42`

## Decision coverage (verbatim)

### hamza-aether-architecture — Aether Application Architecture - `framework/docs/engineering-research/hamza-aether-architecture.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection)
**Source:** `framework/aether/src/lib.rs`, `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/config.rs` - `framework/docs/engineering-research/hamza-aether-architecture.md:3`

### 1. Crate layout - `framework/docs/engineering-research/hamza-aether-architecture.md:8`

Aether is a workspace with multiple crates: - `framework/docs/engineering-research/hamza-aether-architecture.md:10`

### 2. AetherApp — the application object - `framework/docs/engineering-research/hamza-aether-architecture.md:24`

- `router: RadixRouter` — route trie - `framework/docs/engineering-research/hamza-aether-architecture.md:28`

- `handlers: HashMap<u32, HandlerEntry>` — route handlers by ID - `framework/docs/engineering-research/hamza-aether-architecture.md:29`

- `ws_handlers: HashMap<u32, WsHandlerFn>` (websocket feature) — WebSocket handlers - `framework/docs/engineering-research/hamza-aether-architecture.md:30`

- Middleware stack (CORS, security headers, logger, rate limit, host validation, trusted proxies, CSRF) - `framework/docs/engineering-research/hamza-aether-architecture.md:31`

- `state: Arc<AppStateContainer>` — shared typed state via `TypeId` → `Arc<dyn Any + Send + Sync>` - `framework/docs/engineering-research/hamza-aether-architecture.md:32`

- `AetherConfig` — host, port, body/header/stream limits, timeouts, workers, request-id flag - `framework/docs/engineering-research/hamza-aether-architecture.md:33`

`AppStateContainer` (`app.rs:307`) is a `HashMap<TypeId, Arc<dyn Any + Send + Sync>>` with O(1) `TypeId` lookup and `Arc` downcast. It is `Clone` (cheap refcount bump) and `Default`. - `framework/docs/engineering-research/hamza-aether-architecture.md:35`

### 3. AetherServer — serving - `framework/docs/engineering-research/hamza-aether-architecture.md:37`

`AetherServer` (in `app.rs`) binds a `tokio::net::TcpListener` and, per accepted connection, calls `transport::establish()` to classify the protocol, then hands the stream to the appropriate frontend (HTTP/1 loop or HTTP/2 pump). - `framework/docs/engineering-research/hamza-aether-architecture.md:39`

Key lifecycle constants: - `framework/docs/engineering-research/hamza-aether-architecture.md:41`

- `SHED_CLASSIFY_GRACE = 250ms` — bound for refused/empty connections awaiting classification - `framework/docs/engineering-research/hamza-aether-architecture.md:42`

- `WS_SHUTDOWN_GRACE = 1s` — WebSocket shutdown grace - `framework/docs/engineering-research/hamza-aether-architecture.md:43`

`REQUEST_COUNTER: AtomicU64` is a global monotonic counter for request IDs (`app.rs:33`). - `framework/docs/engineering-research/hamza-aether-architecture.md:45`

### 4. ServiceCore — protocol-independent serving core - `framework/docs/engineering-research/hamza-aether-architecture.md:47`

`ServiceCore` (`serve.rs:55`) is shared across connections and holds the router, handlers, middleware, limits, CORS, security, compression, rate limiter, and scheduling layer. Its `serve()` method (`serve.rs:313`) is the single entry point for both HTTP/1.1 and HTTP/2 frontends: - `framework/docs/engineering-research/hamza-aether-architecture.md:49`

1. Copy request ID + log path - `framework/docs/engineering-research/hamza-aether-architecture.md:51`

2. Read headers by borrow (no clone) - `framework/docs/engineering-research/hamza-aether-architecture.md:52`

3. Compute close-after-response semantics (HTTP/1.x only) - `framework/docs/engineering-research/hamza-aether-architecture.md:53`

4. Route match via `RadixRouter::find()` (with HEAD→GET fallback) - `framework/docs/engineering-research/hamza-aether-architecture.md:54`

5. Security rejections: host allow-list → rate limit → CSRF (ordered by cost) - `framework/docs/engineering-research/hamza-aether-architecture.md:55`

6. OPTIONS `*` server-wide, CONNECT 501, CORS preflight, generic OPTIONS fallback - `framework/docs/engineering-research/hamza-aether-architecture.md:56`

7. Route to handler or WebSocket upgrade; CSP nonce generated only for dispatched markup - `framework/docs/engineering-research/hamza-aether-architecture.md:57`

8. `post_process()`: X-Request-ID, CORS, CSRF cookie, security headers, compression, connection-close inference, access log - `framework/docs/engineering-research/hamza-aether-architecture.md:58`

### 5. Request flow (protocol-independent) - `framework/docs/engineering-research/hamza-aether-architecture.md:60`

`dispatch()` (`serve.rs:953`) performs: - `framework/docs/engineering-research/hamza-aether-architecture.md:69`

- Optional scheduling admission (`SchedulingLayer::admit`) → 503 on overflow - `framework/docs/engineering-research/hamza-aether-architecture.md:70`

- Builds `RequestContext` from `RequestParts` - `framework/docs/engineering-research/hamza-aether-architecture.md:71`

- Attaches extension charge to the scheduler job - `framework/docs/engineering-research/hamza-aether-architecture.md:72`

- Runs handler inline on the connection task (not spawned) with `poll_catching_unwind` - `framework/docs/engineering-research/hamza-aether-architecture.md:73`

- Selects on: handler completion, handler deadline (504), peer-gone, body progress/deadline - `framework/docs/engineering-research/hamza-aether-architecture.md:74`

## 6. Key architectural decisions - `framework/docs/engineering-research/hamza-aether-architecture.md:76`

| Decision | Rationale | Source | - `framework/docs/engineering-research/hamza-aether-architecture.md:78`

|---|---|---| - `framework/docs/engineering-research/hamza-aether-architecture.md:79`

| Handler runs inline on connection task, not spawned | Avoids per-request task-box allocation and scheduling hop | `serve.rs:991-996` | - `framework/docs/engineering-research/hamza-aether-architecture.md:80`

| Single `ServiceCore` shared by both frontends | Guarantees identical request handling across HTTP/1.1 and HTTP/2 | `serve.rs` module docs | - `framework/docs/engineering-research/hamza-aether-architecture.md:81`

| Headers stored by borrow in `HeaderStore` | Avoids per-field `String`/`HashMap` allocation | `app.rs:373-452` | - `framework/docs/engineering-research/hamza-aether-architecture.md:82`

| Request ID generated once, copied for response | Same ID across protocols; avoids formatting on success path | `app.rs:73-90`, `serve.rs:327` | - `framework/docs/engineering-research/hamza-aether-architecture.md:83`

| `IntoResponseError` requires explicit status | Prevents internal failures from being answered as 400 | `app.rs:159-202` | - `framework/docs/engineering-research/hamza-aether-architecture.md:84`

| `AppStateContainer` via `TypeId` + `Arc<dyn Any>` | O(1) typed dependency injection | `app.rs:307-337` | - `framework/docs/engineering-research/hamza-aether-architecture.md:85`

### 7. Structural notes - `framework/docs/engineering-research/hamza-aether-architecture.md:87`

- `app.rs` and `serve.rs` are large files (1149+ and 1309 lines respectively) handling multiple concerns (app construction, request context, header store, route wrapping, serving core, dispatch, post-processing). See ARCH-001. - `framework/docs/engineering-research/hamza-aether-architecture.md:89`

- `runtime/` crate exists but appears to be a legacy prototype; Tokio is used directly in `app.rs` (`tokio::net::TcpListener`, `tokio::signal`, `tokio::time`). See ARCH-002. - `framework/docs/engineering-research/hamza-aether-architecture.md:90`

- HTTP/2 (`http2.rs`) and TLS (`tls.rs`) are feature-gated (`#[cfg(feature = "http2")]`, `#[cfg(feature = "tls")]`). - `framework/docs/engineering-research/hamza-aether-architecture.md:91`

### 8. Open questions - `framework/docs/engineering-research/hamza-aether-architecture.md:93`

- Is `runtime/` still used anywhere, or is it dead code? - `framework/docs/engineering-research/hamza-aether-architecture.md:95`

- How is `AetherServer` started (graceful shutdown, signal handling)? - `framework/docs/engineering-research/hamza-aether-architecture.md:96`

- What is the relationship between `aether-core` CCB and the connection task? - `framework/docs/engineering-research/hamza-aether-architecture.md:97`

### Related findings - `framework/docs/engineering-research/hamza-aether-architecture.md:99`

- ARCH-001: large app/serve files - `framework/docs/engineering-research/hamza-aether-architecture.md:101`

- ARCH-002: runtime crate legacy prototype - `framework/docs/engineering-research/hamza-aether-architecture.md:102`

- CONC-001: scheduler integration present, real-path gain unproven - `framework/docs/engineering-research/hamza-aether-architecture.md:103`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-aether-architecture.md:104`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-architecture — Aether Application Architecture | 1 | 4 |
| 1. Crate layout | 8 | 1 |
| 2. AetherApp — the application object | 24 | 7 |
| 3. AetherServer — serving | 37 | 5 |
| 4. ServiceCore — protocol-independent serving core | 47 | 9 |
| 5. Request flow (protocol-independent) | 60 | 6 |
| 6. Key architectural decisions | 76 | 8 |
| 7. Structural notes | 87 | 3 |
| 8. Open questions | 93 | 3 |
| Related findings | 99 | 4 |

per-file cap: 577 quoted decision lines

