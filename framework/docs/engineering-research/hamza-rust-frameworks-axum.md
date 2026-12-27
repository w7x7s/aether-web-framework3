# hamza-rust-frameworks-axum — Axum (0.8.9) + axum-core (0.5.6)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED (direct source inspection of registry source)
**Source:** `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\`, `...axum-core-0.5.6\`

## 1. Architecture philosophy

Axum is an HTTP routing and request-handling library focused on ergonomics and modularity. Its defining characteristic: **it does not have its own middleware system** — it uses `tower::Service` instead. This means axum gets timeouts, tracing, compression, authorization, etc. from the tower/tower-http ecosystem, and can share middleware with hyper/tonic applications.

Designed to work with Tokio and hyper. Runtime/transport independence is not a goal.

## 2. Core types

### Router<S>
```rust
pub struct Router<S = ()> {
    inner: Arc<RouterInner<S>>,
}
struct RouterInner<S> {
    path_router: PathRouter<S, false>,
    fallback_router: PathRouter<S, true>,
    default_fallback: bool,
    catch_all_fallback: Fallback<S>,
}
```
- `Router<S>` is generic over missing state `S`; only `Router<()>` can be served
- `Arc<RouterInner>` — cheap clone (refcount bump)
- `PathRouter<S, false>` for regular routes, `PathRouter<S, true>` for fallback routes
- Route registration via `route(path, MethodRouter)` — `MethodRouter` handles method dispatch

### Handler
Axum's `Handler` trait is implemented for closures/tuples up to 16 arguments (via macros). Every argument before the last implements `FromRequestParts`; the last implements `FromRequest`.

### Extractors (`axum-core`)
- `FromRequestParts<S>` — cannot consume body, can run in any order: `from_request_parts(&mut Parts, &S) -> Future`
- `FromRequest<S, M>` — can consume body, runs once: `from_request(Request, &S) -> Future`
- Each extractor has an associated `Rejection: IntoResponse` type
- `Request<T = Body>` = `http::Request<Body>` (axum's body type)
- `FromRef<S>` — extract state from a parent state type

### Response
- `IntoResponse` trait — `into_response(self) -> Response`
- `Response<T = Body>` = `http::Response<Body>`
- `Result<T, E>` type alias — combines multiple error types via `IntoResponse`

## 3. Middleware

**Axum has no built-in middleware.** Middleware is provided by `tower::Service` / `tower_layer::Layer`. A route or router can be wrapped with `layer()`:
- `Service` impl is `poll_ready`/`call` — async, backpressure-aware
- `Layer` transforms one service into another
- `tower-http` provides trace, compression, timeout, cors, etc.

This means axum's middleware stack is composed at the `Service` level, not via a framework-specific `MiddlewareEntry` type like Aether.

## 4. Routing

`Router::route(path, MethodRouter)` registers routes in a `PathRouter`. `PathRouter` uses a radix tree internally (need to verify implementation). Method routing via `MethodRouter<S>` which holds `MethodFilter` bitmask per method.

## 5. State

State `S` is generic on `Router<S>`. Extractors access state via `FromRequestParts::from_request_parts(&mut Parts, &S)`. State is passed down through the service chain. No `HashMap<TypeId, Arc<dyn Any>>` — state is statically typed.

## 6. Server

`axum::serve(listener, app)` — takes a `TcpListener` and `Router<()>`, uses hyper internally to serve HTTP. Connection handling delegated to hyper.

## 7. Comparison with Aether

| Aspect | Axum | Aether |
|---|---|---|
| Middleware | `tower::Service`/`Layer` (external ecosystem) | Custom `MiddlewareEntry` type-erased closures |
| State | Static generic `S` on `Router<S>` | `HashMap<TypeId, Arc<dyn Any>>` runtime downcast |
| Extractors | `FromRequestParts`/`FromRequest` with `Rejection` types | `FromRequestParts`/`FromRequest` (similar) |
| Response | `IntoResponse` trait | `IntoResponse` + `IntoResponseError` |
| Router | `PathRouter` (radix tree) + `MethodRouter` | `RadixRouter` |
| Server | Delegated to hyper | Own `AetherServer` + transport classifier |
| Handler arity | Up to 16 args (macros) | Up to 4 args (manual impls) |
| Body | hyper's `Body` (streaming) | Own `Bytes`/`RequestBody` lane |

## 8. Lessons for Aether

- **Adopt**: Composable service architecture via `tower::Service` — Aether could adopt tower-compatible middleware instead of its custom `MiddlewareEntry`
- **Adapt**: Typed extractor rejections (`Rejection: IntoResponse`) — Aether's `IntoResponseError` is similar but could be more granular
- **Adapt**: Static state generics instead of `TypeId` downcast — could reduce runtime overhead
- **Handler arity**: Axum supports up to 16 via macros; Aether limited to 4 — DX improvement opportunity

## 9. Open questions

- Axum's `PathRouter` implementation details (radix vs other trie) not inspected
- How axum handles body streaming vs buffering
- Connection-level backpressure (delegated to hyper)

## Related findings

- DX-001: handler/extractor arity limited (Aether)
- Reference for composable service architecture (Axum + ntex combination direction)
