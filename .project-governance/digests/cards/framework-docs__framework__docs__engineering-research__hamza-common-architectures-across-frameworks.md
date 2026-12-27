# Common Architectures Across Web Frameworks

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md`
- role: framework-docs / kind: markdown / status: live
- size: 14.4 KiB, 221 line(s), sha256 `298872d111d0`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Cross-framework architectural survey.** Documents what exists in every framework studied, with exact source-line citations where available from actual source reads. Distinguishes deeply-read frameworks from surface-read ones. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:3`

## Headings

- ## 2. Framework-by-Framework Architectural Mapping
- ### Aether (Rust) — Deep Read
- ### ntex-service (Rust) — Deep Read
- ### xitca-web / xitca-router (Rust) — Deep Read
- ### axum (Rust) — Surface Read
- ### actix-web (Rust) — Surface Read
- ### drogon (C++) — Surface Read
- ### uWebSockets (C++) — Surface Read
- ### rocket (Rust) — Directory structure only (NOT read source)
- ### facil.io / facil-cstl (C) — Directory structure only (NOT read source)
- ## 3. What Is Truly Universal (Present in Every Framework)
- ## 4. What Differs (Framework Design Axes)
- ## 5. Patterns Worth Adopting (Cross-Framework Learning)
- ## 6. Source Verification Status

## Decision coverage (verbatim)

### Common Architectures Across Web Frameworks - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:1`

> **Cross-framework architectural survey.** Documents what exists in every framework studied, with exact source-line citations where available from actual source reads. Distinguishes deeply-read frameworks from surface-read ones. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:3`

### Scope & Confidence Levels - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:7`

**No benchmark numbers or performance claims appear in this document unless sourced from an actual measurement.** All architectural claims are backed by source file paths and line numbers where available. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:15`

### 1. Universal Abstractions Present in Every Framework - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:19`

Every web framework studied, regardless of language (Rust, C++, C), implements the same core set of abstractions. They differ in naming, ownership model, and async strategy, but the conceptual topology is identical. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:21`

### Aether (Rust) — Deep Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:45`

- `framework/aether/src/lib.rs` — crate root; defines `App`, `Server`, re-exports modules - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:48`

- `framework/aether/src/app.rs` — `App` builder; route registration, middleware stacking, `app_data()` - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:49`

- `framework/aether/src/serve.rs` — server lifecycle; bind, accept, graceful shutdown - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:50`

- `framework/aether/src/transport.rs` — TCP/TLS transport abstraction - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:51`

- `framework/aether/src/handler.rs` — `Handler` trait; request → response - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:52`

- `framework/aether/src/scheduling.rs` — task scheduling / executor selection - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:53`

- `framework/aether/src/body_pump.rs` — streaming body pump (backpressure) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:54`

- `framework/aether/src/request_body.rs` — request body consumption - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:55`

- `framework/aether/src/config.rs` — configuration struct - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:56`

- `framework/aether/src/http/parser.rs` — HTTP request/response parser - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:57`

- `framework/aether/src/http/response.rs` — HTTP response builder - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:58`

- `framework/aether/src/http/limits.rs` — request limits (body size, header count, etc.) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:59`

- `framework/aether/src/http2.rs` — HTTP/2 support - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:60`

- `framework/aether/src/tls.rs` — TLS configuration - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:61`

- `framework/aether/src/extract.rs` — request extractors (`FromRequest`-like trait) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:62`

- `framework/aether/src/extensions.rs` — typed extension map - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:63`

- `framework/aether/src/auth.rs` — authentication primitives - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:64`

- `framework/aether/src/websocket/src/lib.rs` — WebSocket upgrade + handler trait - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:65`

- `framework/aether/src/websocket/src/connection.rs` — WebSocket connection state machine - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:66`

- `framework/aether/src/middleware/src/lib.rs` — middleware layer combinators - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:67`

**Architecture notes:** Rust `async`/`.await` throughout; `tower`-style service traits; `Arc<Mutex<>>` or `RwLock` for shared state; `Pin<Box<dyn Future>>` for async handlers. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:69`

### ntex-service (Rust) — Deep Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:73`

- `C:\tmp\ntex-src\ntex-service\src\chain.rs` — service chain composition - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:76`

- `C:\tmp\ntex-src\ntex-service\src\pipeline.rs` — pipeline of middleware stages - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:77`

**Architecture notes:** Service chain where each stage wraps the next; pipeline applies transforms sequentially; `Service` trait from `tower`-like ecosystem. No direct HTTP types — this is a service-composition layer used by ntex-web. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:79`

### xitca-web / xitca-router (Rust) — Deep Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:83`

- `C:\tmp\xitca-src\web\src\context.rs` — `WebContext`; request context carrying state - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:86`

- `C:\tmp\xitca-src\web\src\handler/types/path.rs` — path parameter extraction - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:87`

- `C:\tmp\xitca-src\web\src\handler/types/params.rs` — params extraction from request - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:88`

- `C:\tmp\xitca-src\router\src\params.rs` — router parameter types - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:89`

**Architecture notes:** Context-first design; `WebContext` is passed through the handler chain; params extracted via typed traits; router separate from web crate. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:91`

### axum (Rust) — Surface Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:95`

- `C:\Users\hamza\.cargo\registry\src\...\axum-0.8.9\src\handler/mod.rs` — `Handler` trait; `IntoService` conversion - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:98`

- `C:\Users\hamza\.cargo\registry\src\...\axum-0.8.9\src\handler/service.rs` — handler-as-service adapter - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:99`

**Architecture notes:** `Handler` trait converts any async function into a `Service`; tower-compatible; extractors via `FromRequestParts`; `Extension<T>` for state. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:101`

### actix-web (Rust) — Surface Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:105`

- `C:\Users\hamza\.cargo\registry\src\...\actix-web-4.17.0\src\app.rs` — `App<T>` builder (lines 25-55: struct definition with `endpoint`, `services`, `default`, `factory_ref`, `data_factories`, `external`, `extensions`) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:108`

- `C:\Users\hamza\.cargo\registry\src\...\actix-web-4.17.0\src\extract.rs` — `FromRequest` trait (lines 66-80: trait definition with `Error` associated type and `Future` associated type) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:109`

**Architecture notes:** `App<T>` is generic over an endpoint service factory; `FromRequest` trait for extractors with associated `Error` and `Future` types; `Data<T>` wrapper for app state; `Extensions` type bag (line 32 of app.rs). - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:111`

### drogon (C++) — Surface Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:115`

- `C:\tmp\drogon-src\lib\src\HttpServer.h` (lines 1-60): `HttpServer` class wrapping `trantor::TcpServer`; `setIoLoops()`, `start()`, `stop()`, `enableSSL(TLSPolicyPtr)`, `reloadSSL()` - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:118`

**Architecture notes:** Event-loop based (trantor::EventLoop); controller binding via `ControllerBinderBase`; SSL/TLS via `TLSPolicyPtr`; filters via `GlobalFilters`; session management separate from request handling. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:122`

### uWebSockets (C++) — Surface Read - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:126`

- `C:\tmp\uwebsockets-src\src\Loop.h` — event loop abstraction - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:129`

- `C:\tmp\uwebsockets-src\src\WebSocket.h` — WebSocket message handler - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:130`

**Architecture notes:** Pure event-loop (libuv-based); no HTTP router built-in; WebSocket-centric; handlers are callbacks registered on the loop. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:132`

### rocket (Rust) — Directory structure only (NOT read source) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:136`

- `core/src/` — core framework (not read) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:139`

- `benchmarks/`, `contrib/`, `docs/`, `examples/`, `testbench/` - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:140`

**Architecture notes:** Cannot cite line numbers; known from public docs to use `#[get]`, `#[post]` attributes; `FromRequest` guard trait; `State<T>` for managed state. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:142`

### facil.io / facil-cstl (C) — Directory structure only (NOT read source) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:146`

**Observed structure:** `.git/`, scripts, docs only in `facil-io-src/`; `facil-cstl-src/` not listed as present. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:148`

**Architecture notes:** C library; event-driven; callback-based; no source read for this session. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:150`

### 3. What Is Truly Universal (Present in Every Framework) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:154`

The following abstractions appear in every framework studied, even if named differently: - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:156`

### 5. Patterns Worth Adopting (Cross-Framework Learning) - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:189`

See `hamza-learning-cross-framework.md` for exact line numbers and code patterns. Summary: - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:191`

1. **Service chain composition** (ntex `chain.rs`, `pipeline.rs`): middleware as sequential transforms wrapping the next service. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:193`

2. **Context-first handler design** (xitca `context.rs`): pass a `WebContext` through the chain instead of threading individual extractors. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:194`

3. **Handler → Service adapter** (axum `handler/service.rs`): convert any async `Fn(Request) → Response` into a tower-compatible `Service`. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:195`

4. **Generic App builder** (actix-web `app.rs` `App<T>`): `T` is the endpoint service factory; `App` is generic over it. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:196`

5. **Event-loop + SSL wrapping** (drogon `HttpServer.h`): `enableSSL(TLSPolicyPtr)` on the server object, not per-connection. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:197`

6. **Backpressure body pump** (Aether `body_pump.rs`): streaming body with flow control — unique strength among Rust frameworks read. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:198`

### 6. Source Verification Status - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:202`

**End of document.** This is a reference document, not an implementation plan. No code changes to Aether or any reference repository are implied or authorized by this document. - `framework/docs/engineering-research/hamza-common-architectures-across-frameworks.md:221`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Common Architectures Across Web Frameworks | 1 | 1 |
| Scope & Confidence Levels | 7 | 1 |
| 1. Universal Abstractions Present in Every Framework | 19 | 1 |
| 2. Framework-by-Framework Architectural Mapping | 43 | 0 |
| Aether (Rust) — Deep Read | 45 | 21 |
| ntex-service (Rust) — Deep Read | 73 | 3 |
| xitca-web / xitca-router (Rust) — Deep Read | 83 | 5 |
| axum (Rust) — Surface Read | 95 | 3 |
| actix-web (Rust) — Surface Read | 105 | 3 |
| drogon (C++) — Surface Read | 115 | 2 |
| uWebSockets (C++) — Surface Read | 126 | 3 |
| rocket (Rust) — Directory structure only (NOT read source) | 136 | 3 |
| facil.io / facil-cstl (C) — Directory structure only (NOT read source) | 146 | 2 |
| 3. What Is Truly Universal (Present in Every Framework) | 154 | 1 |
| 4. What Differs (Framework Design Axes) | 173 | 0 |
| 5. Patterns Worth Adopting (Cross-Framework Learning) | 189 | 7 |
| 6. Source Verification Status | 202 | 1 |

per-file cap: 577 quoted decision lines

