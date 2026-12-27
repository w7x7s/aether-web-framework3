# hamza-rust-frameworks-axum — Axum (0.8.9) + axum-core (0.5.6)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-axum.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.9 KiB, 98 line(s), sha256 `b934b7352de2`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED (direct source inspection of registry source) **Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\`, `...axum-core-0.5.6\` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:3`

## Headings

- ## 1. Architecture philosophy
- ## 2. Core types
- ### Router<S>
- ### Handler
- ### Extractors (`axum-core`)
- ### Response
- ## 3. Middleware
- ## 4. Routing
- ## 5. State
- ## 6. Server
- ## 7. Comparison with Aether
- ## 8. Lessons for Aether
- ## 9. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-axum — Axum (0.8.9) + axum-core (0.5.6) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection of registry source)
**Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\`, `...axum-core-0.5.6\` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:8`

Axum is an HTTP routing and request-handling library focused on ergonomics and modularity. Its defining characteristic: **it does not have its own middleware system** — it uses `tower::Service` instead. This means axum gets timeouts, tracing, compression, authorization, etc. from the tower/tower-http ecosystem, and can share middleware with hyper/tonic applications. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:10`

Designed to work with Tokio and hyper. Runtime/transport independence is not a goal. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:12`

### Router<S> - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:16`

- `Router<S>` is generic over missing state `S`; only `Router<()>` can be served - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:28`

- `Arc<RouterInner>` — cheap clone (refcount bump) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:29`

- `PathRouter<S, false>` for regular routes, `PathRouter<S, true>` for fallback routes - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:30`

- Route registration via `route(path, MethodRouter)` — `MethodRouter` handles method dispatch - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:31`

### Handler - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:33`

Axum's `Handler` trait is implemented for closures/tuples up to 16 arguments (via macros). Every argument before the last implements `FromRequestParts`; the last implements `FromRequest`. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:34`

### Extractors (`axum-core`) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:36`

- `FromRequestParts<S>` — cannot consume body, can run in any order: `from_request_parts(&mut Parts, &S) -> Future` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:37`

- `FromRequest<S, M>` — can consume body, runs once: `from_request(Request, &S) -> Future` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:38`

- Each extractor has an associated `Rejection: IntoResponse` type - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:39`

- `Request<T = Body>` = `http::Request<Body>` (axum's body type) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:40`

- `FromRef<S>` — extract state from a parent state type - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:41`

### Response - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:43`

- `IntoResponse` trait — `into_response(self) -> Response` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:44`

- `Response<T = Body>` = `http::Response<Body>` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:45`

- `Result<T, E>` type alias — combines multiple error types via `IntoResponse` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:46`

### 3. Middleware - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:48`

- `Service` impl is `poll_ready`/`call` — async, backpressure-aware - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:51`

- `Layer` transforms one service into another - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:52`

- `tower-http` provides trace, compression, timeout, cors, etc. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:53`

This means axum's middleware stack is composed at the `Service` level, not via a framework-specific `MiddlewareEntry` type like Aether. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:55`

### 4. Routing - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:57`

`Router::route(path, MethodRouter)` registers routes in a `PathRouter`. `PathRouter` uses a radix tree internally (need to verify implementation). Method routing via `MethodRouter<S>` which holds `MethodFilter` bitmask per method. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:59`

### 5. State - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:61`

State `S` is generic on `Router<S>`. Extractors access state via `FromRequestParts::from_request_parts(&mut Parts, &S)`. State is passed down through the service chain. No `HashMap<TypeId, Arc<dyn Any>>` — state is statically typed. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:63`

### 6. Server - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:65`

`axum::serve(listener, app)` — takes a `TcpListener` and `Router<()>`, uses hyper internally to serve HTTP. Connection handling delegated to hyper. - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:67`

### 8. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:82`

- **Adopt**: Composable service architecture via `tower::Service` — Aether could adopt tower-compatible middleware instead of its custom `MiddlewareEntry` - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:84`

- **Adapt**: Typed extractor rejections (`Rejection: IntoResponse`) — Aether's `IntoResponseError` is similar but could be more granular - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:85`

- **Adapt**: Static state generics instead of `TypeId` downcast — could reduce runtime overhead - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:86`

- **Handler arity**: Axum supports up to 16 via macros; Aether limited to 4 — DX improvement opportunity - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:87`

### 9. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:89`

- Axum's `PathRouter` implementation details (radix vs other trie) not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:91`

- How axum handles body streaming vs buffering - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:92`

- Connection-level backpressure (delegated to hyper) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:93`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:95`

- DX-001: handler/extractor arity limited (Aether) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:97`

- Reference for composable service architecture (Axum + ntex combination direction) - `framework/docs/engineering-research/hamza-rust-frameworks-axum.md:98`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-axum — Axum (0.8.9) + axum-core (0.5.6) | 1 | 4 |
| 1. Architecture philosophy | 8 | 2 |
| 2. Core types | 14 | 0 |
| Router<S> | 16 | 4 |
| Handler | 33 | 1 |
| Extractors (`axum-core`) | 36 | 5 |
| Response | 43 | 3 |
| 3. Middleware | 48 | 4 |
| 4. Routing | 57 | 1 |
| 5. State | 61 | 1 |
| 6. Server | 65 | 1 |
| 7. Comparison with Aether | 69 | 0 |
| 8. Lessons for Aether | 82 | 4 |
| 9. Open questions | 89 | 3 |
| Related findings | 95 | 2 |

per-file cap: 577 quoted decision lines

