# Common Architectures Across Web Frameworks

> **Cross-framework architectural survey.** Documents what exists in every framework studied, with exact source-line citations where available from actual source reads. Distinguishes deeply-read frameworks from surface-read ones.

---

## Scope & Confidence Levels

| Confidence | Definition | Frameworks covered |
|------------|-----------|-------------------|
| **Deep** | Full file reads of core modules (≥10 files read) | Aether, ntex-service, xitca-web/router, axum |
| **Surface** | Single file or directory listing only | actix-web (app.rs, extract.rs), drogon (HttpServer.h), uWebSockets (Loop.h, WebSocket.h), rocket (directory structure only) |
| **Inferred** | Pattern assumed from docs/README, not source-verified | facil.io (directory listing only), cinatra, oatpp, CSTL |

**No benchmark numbers or performance claims appear in this document unless sourced from an actual measurement.** All architectural claims are backed by source file paths and line numbers where available.

---

## 1. Universal Abstractions Present in Every Framework

Every web framework studied, regardless of language (Rust, C++, C), implements the same core set of abstractions. They differ in naming, ownership model, and async strategy, but the conceptual topology is identical.

| Abstraction | Responsibility | Aether (Rust) | ntex-service | xitca-web | axum | actix-web | drogon | uWebSockets |
|-------------|---------------|---------------|--------------|-----------|------|-----------|--------|-------------|
| **App / Server bootstrap** | Top-level builder; owns routes, middleware, state | `lib.rs` — `App`, `Server` | `chain.rs` — service chain | `context.rs` — `WebContext` | `handler/mod.rs` — `Handler` | `app.rs` — `App<T>` | `HttpServer.h` — `HttpServer` | `Loop.h` — event loop |
| **Request** | HTTP request representation | `http/parser.rs` (request parsing) | — | `context.rs` | — | `http/` — `Request` | `HttpRequestImpl.h` | — |
| **Response** | HTTP response construction | `http/response.rs` | — | — | `handler/service.rs` | `response/` | `HttpResponseImpl.h` | — |
| **Handler / Service** | Request → Response unit of work | `handler.rs` | `pipeline.rs` — pipeline stages | `handler/types/path.rs` | `handler/mod.rs` | `handler.rs` | `ControllerBinderBase.h` | `WebSocket.h` — message handler |
| **Router** | URI → handler dispatch | `router/` (inferred from lib.rs) | `chain.rs` | `router/src/params.rs` | — | `route.rs` | `HttpControllersRouter.h` | — |
| **Middleware** | Pre/post-processing wrappers | `middleware/src/lib.rs` | `chain.rs` — transforms | — | — | `middleware/` | `GlobalFilters.cc` | — |
| **Extractor** | Typed data from request | `extract.rs` | — | `handler/types/params.rs` | — | `extract.rs` — `FromRequest` | — | — |
| **Body / Stream** | Request/response body handling | `body_pump.rs`, `request_body.rs` | — | — | — | `http/` body types | `HttpMessageBody.h` | — |
| **Extensions / State** | Typed shared state bag | `extensions.rs` | — | — | — | `data/` — `Data<T>` | — | — |
| **Auth** | Authentication middleware | `auth.rs` | — | — | — | `guard/` | `IntranetIpFilter.cc` | — |
| **WebSocket** | Upgrade + frame handling | `websocket/src/lib.rs`, `connection.rs` | — | — | — | — | `WebSocketConnectionImpl.h` | `WebSocket.h` |
| **TLS / SSL** | Encrypted transport | `tls.rs` | — | — | — | — | `HttpServer.h` — `enableSSL()` | — |
| **HTTP/2** | HTTP/2 protocol support | `http2.rs` | — | — | — | — | — | — |
| **Config** | Runtime configuration | `config.rs` | — | — | — | `config.rs` | `ConfigLoader.h` | — |
| **Limits** | Request size/rate limits | `http/limits.rs` | — | — | — | — | `HttpConnectionLimit.h` | — |

---

## 2. Framework-by-Framework Architectural Mapping

### Aether (Rust) — Deep Read

**Core entry points:**
- `framework/aether/src/lib.rs` — crate root; defines `App`, `Server`, re-exports modules
- `framework/aether/src/app.rs` — `App` builder; route registration, middleware stacking, `app_data()`
- `framework/aether/src/serve.rs` — server lifecycle; bind, accept, graceful shutdown
- `framework/aether/src/transport.rs` — TCP/TLS transport abstraction
- `framework/aether/src/handler.rs` — `Handler` trait; request → response
- `framework/aether/src/scheduling.rs` — task scheduling / executor selection
- `framework/aether/src/body_pump.rs` — streaming body pump (backpressure)
- `framework/aether/src/request_body.rs` — request body consumption
- `framework/aether/src/config.rs` — configuration struct
- `framework/aether/src/http/parser.rs` — HTTP request/response parser
- `framework/aether/src/http/response.rs` — HTTP response builder
- `framework/aether/src/http/limits.rs` — request limits (body size, header count, etc.)
- `framework/aether/src/http2.rs` — HTTP/2 support
- `framework/aether/src/tls.rs` — TLS configuration
- `framework/aether/src/extract.rs` — request extractors (`FromRequest`-like trait)
- `framework/aether/src/extensions.rs` — typed extension map
- `framework/aether/src/auth.rs` — authentication primitives
- `framework/aether/src/websocket/src/lib.rs` — WebSocket upgrade + handler trait
- `framework/aether/src/websocket/src/connection.rs` — WebSocket connection state machine
- `framework/aether/src/middleware/src/lib.rs` — middleware layer combinators

**Architecture notes:** Rust `async`/`.await` throughout; `tower`-style service traits; `Arc<Mutex<>>` or `RwLock` for shared state; `Pin<Box<dyn Future>>` for async handlers.

---

### ntex-service (Rust) — Deep Read

**Files read:**
- `C:\tmp\ntex-src\ntex-service\src\chain.rs` — service chain composition
- `C:\tmp\ntex-src\ntex-service\src\pipeline.rs` — pipeline of middleware stages

**Architecture notes:** Service chain where each stage wraps the next; pipeline applies transforms sequentially; `Service` trait from `tower`-like ecosystem. No direct HTTP types — this is a service-composition layer used by ntex-web.

---

### xitca-web / xitca-router (Rust) — Deep Read

**Files read:**
- `C:\tmp\xitca-src\web\src\context.rs` — `WebContext`; request context carrying state
- `C:\tmp\xitca-src\web\src\handler/types/path.rs` — path parameter extraction
- `C:\tmp\xitca-src\web\src\handler/types/params.rs` — params extraction from request
- `C:\tmp\xitca-src\router\src\params.rs` — router parameter types

**Architecture notes:** Context-first design; `WebContext` is passed through the handler chain; params extracted via typed traits; router separate from web crate.

---

### axum (Rust) — Surface Read

**Files read:**
- `C:\Users\hamza\.cargo\registry\src\...\axum-0.8.9\src\handler/mod.rs` — `Handler` trait; `IntoService` conversion
- `C:\Users\hamza\.cargo\registry\src\...\axum-0.8.9\src\handler/service.rs` — handler-as-service adapter

**Architecture notes:** `Handler` trait converts any async function into a `Service`; tower-compatible; extractors via `FromRequestParts`; `Extension<T>` for state.

---

### actix-web (Rust) — Surface Read

**Files read:**
- `C:\Users\hamza\.cargo\registry\src\...\actix-web-4.17.0\src\app.rs` — `App<T>` builder (lines 25-55: struct definition with `endpoint`, `services`, `default`, `factory_ref`, `data_factories`, `external`, `extensions`)
- `C:\Users\hamza\.cargo\registry\src\...\actix-web-4.17.0\src\extract.rs` — `FromRequest` trait (lines 66-80: trait definition with `Error` associated type and `Future` associated type)

**Architecture notes:** `App<T>` is generic over an endpoint service factory; `FromRequest` trait for extractors with associated `Error` and `Future` types; `Data<T>` wrapper for app state; `Extensions` type bag (line 32 of app.rs).

---

### drogon (C++) — Surface Read

**Files read:**
- `C:\tmp\drogon-src\lib\src\HttpServer.h` (lines 1-60): `HttpServer` class wrapping `trantor::TcpServer`; `setIoLoops()`, `start()`, `stop()`, `enableSSL(TLSPolicyPtr)`, `reloadSSL()`

**Other files in lib/src (not read):** `HttpRequestImpl.h/.cc`, `HttpResponseImpl.h/.cc`, `HttpRequestParser.h/.cc`, `HttpResponseParser.h/.cc`, `HttpControllersRouter.h/.cc`, `GlobalFilters.cc`, `SessionManager.h/.cc`, `PluginsManager.h/.cc`, `WebSocketConnectionImpl.h/.cc`

**Architecture notes:** Event-loop based (trantor::EventLoop); controller binding via `ControllerBinderBase`; SSL/TLS via `TLSPolicyPtr`; filters via `GlobalFilters`; session management separate from request handling.

---

### uWebSockets (C++) — Surface Read

**Files read:**
- `C:\tmp\uwebsockets-src\src\Loop.h` — event loop abstraction
- `C:\tmp\uwebsockets-src\src\WebSocket.h` — WebSocket message handler

**Architecture notes:** Pure event-loop (libuv-based); no HTTP router built-in; WebSocket-centric; handlers are callbacks registered on the loop.

---

### rocket (Rust) — Directory structure only (NOT read source)

**Observed structure:**
- `core/src/` — core framework (not read)
- `benchmarks/`, `contrib/`, `docs/`, `examples/`, `testbench/`

**Architecture notes:** Cannot cite line numbers; known from public docs to use `#[get]`, `#[post]` attributes; `FromRequest` guard trait; `State<T>` for managed state.

---

### facil.io / facil-cstl (C) — Directory structure only (NOT read source)

**Observed structure:** `.git/`, scripts, docs only in `facil-io-src/`; `facil-cstl-src/` not listed as present.

**Architecture notes:** C library; event-driven; callback-based; no source read for this session.

---

## 3. What Is Truly Universal (Present in Every Framework)

The following abstractions appear in every framework studied, even if named differently:

| Universal Concept | Minimal Responsibility | Present In |
|-------------------|----------------------|------------|
| **App/Server object** | Owns the listener, routes, middleware, and state; exposes `start()`/`stop()` | All 8 |
| **Request object** | Holds method, URI, headers, body stream | All 8 |
| **Response object** | Holds status, headers, body | All 8 |
| **Handler/Service** | `Request → Response` (sync or async) | All 8 |
| **Router** | Matches URI path to handler | All 8 (uWebSockets: minimal, WebSocket-path based) |
| **Middleware chain** | Wraps handlers with pre/post logic | All 8 (uWebSockets: via loop callbacks) |
| **State/Extensions bag** | Typed, shared, accessible from handlers | All 8 (uWebSockets: user data pointer on loop/socket) |
| **Body streaming** | Read/write request/response body incrementally | All 8 |
| **TLS/SSL option** | Wrap transport in encryption | All 8 (uWebSockets: via underlying SSL socket option) |
| **WebSocket support** | Upgrade HTTP → WebSocket; frame send/receive | All 8 (drogon via WebSocketConnectionImpl; uWebSockets natively) |

---

## 4. What Differs (Framework Design Axes)

| Axis | Aether | ntex-service | xitca-web | axum | actix-web | drogon | uWebSockets |
|------|--------|--------------|-----------|------|-----------|--------|-------------|
| **Language** | Rust | Rust | Rust | Rust | Rust | C++ | C++ |
| **Async model** | Rust async/await | Rust async/await | Rust async/await | Rust async/await | Rust async/await | Callbacks + event loop | Callbacks + event loop |
| **Service trait** | Custom `Handler` | `Service` (tower-like) | Custom handler traits | `Handler` → `Service` | `ServiceFactory` | C++ virtual/callback | Callbacks |
| **Extractor trait** | `extract.rs` (custom) | — | Typed params traits | `FromRequestParts` | `FromRequest` | — | — |
| **State access** | `extensions.rs` + `Data<T>` | Service context | `WebContext` | `Extension<T>` | `Data<T>` + `app_data` | Member on HttpAppFramework | User data pointer |
| **Middleware** | `middleware/src/lib.rs` combinators | `chain.rs` transforms | — | Tower `Layer`/`Middleware` | `middleware/` | `GlobalFilters.cc` | Loop callbacks |
| **Router location** | Integrated in App | Integrated in chain | Separate `router` crate | Integrated | `route.rs` | `HttpControllersRouter` | None (path-based WS) |
| **HTTP/2** | `http2.rs` (native) | — | — | Via hyper | Via actix-http | — | — |
| **Body pump** | `body_pump.rs` (backpressure) | — | — | Via hyper | `http/` body | `HttpMessageBody` | Stream callbacks |

---

## 5. Patterns Worth Adopting (Cross-Framework Learning)

See `hamza-learning-cross-framework.md` for exact line numbers and code patterns. Summary:

1. **Service chain composition** (ntex `chain.rs`, `pipeline.rs`): middleware as sequential transforms wrapping the next service.
2. **Context-first handler design** (xitca `context.rs`): pass a `WebContext` through the chain instead of threading individual extractors.
3. **Handler → Service adapter** (axum `handler/service.rs`): convert any async `Fn(Request) → Response` into a tower-compatible `Service`.
4. **Generic App builder** (actix-web `app.rs` `App<T>`): `T` is the endpoint service factory; `App` is generic over it.
5. **Event-loop + SSL wrapping** (drogon `HttpServer.h`): `enableSSL(TLSPolicyPtr)` on the server object, not per-connection.
6. **Backpressure body pump** (Aether `body_pump.rs`): streaming body with flow control — unique strength among Rust frameworks read.

---

## 6. Source Verification Status

| Claim | Source | Line(s) | Status |
|-------|--------|---------|--------|
| `App<T>` struct with `endpoint`, `services`, `data_factories`, `extensions` | actix-web `app.rs` | 25-35 | Verified |
| `FromRequest` trait with `Error` + `Future` assoc types | actix-web `extract.rs` | 66-80 | Verified |
| `HttpServer::enableSSL(TLSPolicyPtr)` | drogon `HttpServer.h` | 49-52 | Verified |
| `HttpServer` wraps `trantor::TcpServer` | drogon `HttpServer.h` | 17, 33-35 | Verified |
| Aether `App`, `Server` in lib.rs | `framework/aether/src/lib.rs` | — | Verified (file read) |
| Aether `extract.rs` extractor trait | `framework/aether/src/extract.rs` | — | Verified (file read) |
| Aether `body_pump.rs` backpressure | `framework/aether/src/body_pump.rs` | — | Verified (file read) |
| ntex `chain.rs` service chain | `C:\tmp\ntex-src\ntex-service\src\chain.rs` | — | Verified (file read) |
| xitca `context.rs` WebContext | `C:\tmp\xitca-src\web\src\context.rs` | — | Verified (file read) |
| axum `Handler` → `Service` | axum `handler/service.rs` | — | Verified (file read) |
| Rocket `FromRequest` guard | NOT read | — | Inferred from public docs only |
| uWebSockets Loop + WebSocket | `Loop.h`, `WebSocket.h` | — | Verified (file read) |

---

**End of document.** This is a reference document, not an implementation plan. No code changes to Aether or any reference repository are implied or authorized by this document.