# hamza-aether-architecture — Aether Application Architecture

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection)
**Source:** `framework/aether/src/lib.rs`, `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/config.rs`

## 1. Crate layout

Aether is a workspace with multiple crates:

| Crate | Path | Role |
|---|---|---|
| aether | `framework/aether/` | Top-level framework facade, app/server, routing, serving |
| aether-http | `framework/http/` | HTTP parser, response, limits, headers, method, URL, multipart, static files |
| aether-middleware | `framework/middleware/` | CORS, compression, security headers, logger, rate limit, host validation, forwarded |
| aether-core | `framework/core/` | Error types, diagnostics, arena, bitset, CCB (compact connection control block) |
| aether-scheduler | `framework/runtime/` (scheduler) | Adaptive scheduling engine, resource config, admission |
| aether-security | `framework/security/` | JWT, bearer, CSRF, cookies, signatures |
| aether-websocket | `framework/websocket/` | WebSocket connection, handshake, limits |
| aether-openapi | `framework/openapi/` | OpenAPI export (feature-gated) |
| aether-fuzz | `framework/fuzz/` | Fuzz corpus for HTTP parsing |

## 2. AetherApp — the application object

`AetherApp` (`app.rs:1143+`) owns:

- `router: RadixRouter` — route trie
- `handlers: HashMap<u32, HandlerEntry>` — route handlers by ID
- `ws_handlers: HashMap<u32, WsHandlerFn>` (websocket feature) — WebSocket handlers
- Middleware stack (CORS, security headers, logger, rate limit, host validation, trusted proxies, CSRF)
- `state: Arc<AppStateContainer>` — shared typed state via `TypeId` → `Arc<dyn Any + Send + Sync>`
- `AetherConfig` — host, port, body/header/stream limits, timeouts, workers, request-id flag

`AppStateContainer` (`app.rs:307`) is a `HashMap<TypeId, Arc<dyn Any + Send + Sync>>` with O(1) `TypeId` lookup and `Arc` downcast. It is `Clone` (cheap refcount bump) and `Default`.

## 3. AetherServer — serving

`AetherServer` (in `app.rs`) binds a `tokio::net::TcpListener` and, per accepted connection, calls `transport::establish()` to classify the protocol, then hands the stream to the appropriate frontend (HTTP/1 loop or HTTP/2 pump).

Key lifecycle constants:
- `SHED_CLASSIFY_GRACE = 250ms` — bound for refused/empty connections awaiting classification
- `WS_SHUTDOWN_GRACE = 1s` — WebSocket shutdown grace

`REQUEST_COUNTER: AtomicU64` is a global monotonic counter for request IDs (`app.rs:33`).

## 4. ServiceCore — protocol-independent serving core

`ServiceCore` (`serve.rs:55`) is shared across connections and holds the router, handlers, middleware, limits, CORS, security, compression, rate limiter, and scheduling layer. Its `serve()` method (`serve.rs:313`) is the single entry point for both HTTP/1.1 and HTTP/2 frontends:

1. Copy request ID + log path
2. Read headers by borrow (no clone)
3. Compute close-after-response semantics (HTTP/1.x only)
4. Route match via `RadixRouter::find()` (with HEAD→GET fallback)
5. Security rejections: host allow-list → rate limit → CSRF (ordered by cost)
6. OPTIONS `*` server-wide, CONNECT 501, CORS preflight, generic OPTIONS fallback
7. Route to handler or WebSocket upgrade; CSP nonce generated only for dispatched markup
8. `post_process()`: X-Request-ID, CORS, CSRF cookie, security headers, compression, connection-close inference, access log

## 5. Request flow (protocol-independent)

```
TcpListener::accept
  → transport::establish()  [peek-based protocol classifier, bounded by first_byte_timeout/handshake_timeout]
    → Frontend::Http1  → HTTP/1 read loop → ServiceCore::serve() → dispatch() → response write
    → Frontend::Http2  → HTTP/2 pump     → ServiceCore::serve() → dispatch() → response write
```

`dispatch()` (`serve.rs:953`) performs:
- Optional scheduling admission (`SchedulingLayer::admit`) → 503 on overflow
- Builds `RequestContext` from `RequestParts`
- Attaches extension charge to the scheduler job
- Runs handler inline on the connection task (not spawned) with `poll_catching_unwind`
- Selects on: handler completion, handler deadline (504), peer-gone, body progress/deadline

## 6. Key architectural decisions

| Decision | Rationale | Source |
|---|---|---|
| Handler runs inline on connection task, not spawned | Avoids per-request task-box allocation and scheduling hop | `serve.rs:991-996` |
| Single `ServiceCore` shared by both frontends | Guarantees identical request handling across HTTP/1.1 and HTTP/2 | `serve.rs` module docs |
| Headers stored by borrow in `HeaderStore` | Avoids per-field `String`/`HashMap` allocation | `app.rs:373-452` |
| Request ID generated once, copied for response | Same ID across protocols; avoids formatting on success path | `app.rs:73-90`, `serve.rs:327` |
| `IntoResponseError` requires explicit status | Prevents internal failures from being answered as 400 | `app.rs:159-202` |
| `AppStateContainer` via `TypeId` + `Arc<dyn Any>` | O(1) typed dependency injection | `app.rs:307-337` |

## 7. Structural notes

- `app.rs` and `serve.rs` are large files (1149+ and 1309 lines respectively) handling multiple concerns (app construction, request context, header store, route wrapping, serving core, dispatch, post-processing). See ARCH-001.
- `runtime/` crate exists but appears to be a legacy prototype; Tokio is used directly in `app.rs` (`tokio::net::TcpListener`, `tokio::signal`, `tokio::time`). See ARCH-002.
- HTTP/2 (`http2.rs`) and TLS (`tls.rs`) are feature-gated (`#[cfg(feature = "http2")]`, `#[cfg(feature = "tls")]`).

## 8. Open questions

- Is `runtime/` still used anywhere, or is it dead code?
- How is `AetherServer` started (graceful shutdown, signal handling)?
- What is the relationship between `aether-core` CCB and the connection task?

## Related findings

- ARCH-001: large app/serve files
- ARCH-002: runtime crate legacy prototype
- CONC-001: scheduler integration present, real-path gain unproven
- MEM-001: extension pricing best-effort by design
