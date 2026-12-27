# hamza-aether-middleware — Aether Middleware and Extractors

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/middleware/src/`

## 1. Middleware types

```rust
pub type Next = Arc<dyn Fn(RequestContext) -> BoxFutureResponse + Send + Sync + 'static>;
pub type MiddlewareEntry = Arc<dyn Fn(RequestContext, Next) -> BoxFutureResponse + Send + Sync + 'static>;
pub type BoxFutureResponse = Pin<Box<dyn Future<Output = Response> + Send + 'static>>;
pub type AsyncHandlerFn = Arc<dyn Fn(RequestContext) -> BoxFutureResponse + Send + Sync + 'static>;
```

`MiddlewareEntry` is type-erased: receives request + continuation, produces response by calling `next`, short-circuiting, or both.

`middleware_entry()` (`app.rs:1098`) type-erases a user closure into a `MiddlewareEntry`, mapping the return into `Response` via `IntoResponse`.

## 2. Chain construction

`wrap_with_middleware(handler, middleware)` (`app.rs:1125`):
- Iterates middleware in reverse order
- Each `MiddlewareEntry` wraps the inner `HandlerEntry`
- First middleware in list runs first on the request path
- Terminal can be a handler or WebSocket 101 sentinel

## 3. Handler trait and extractors

`Handler` trait (`handler.rs:63`):
```rust
pub trait Handler<Args>: Send + Sync + 'static {
    fn call(&self, ctx: RequestContext) -> BoxFutureResponse;
}
```

Implemented for tuples up to 4 arguments:
- `()` — no args
- `(E1,)` — one `FromRequest`
- `(P1, E2)` — one `FromRequestParts` + one `FromRequest`
- `(P1, P2, E3)` — two parts + one request
- `(P1, P2, P3, E4)` — three parts + one request

Rules:
- Every argument before the last implements `FromRequestParts` (borrows `&RequestContext`)
- The last implements `FromRequest` (consumes `RequestContext`)
- Short-circuits with rejection response on first extraction failure
- `HandlerEntry::run()` invokes sync closure directly or awaits async handler

`erase()` (`handler.rs:177`) type-erases a `Handler` into `AsyncHandlerFn`.

## 4. Extractors

`extract.rs` exports: `Extension`, `Form`, `FromRequest`, `FromRequestParts`, `Json`, `Path`, `Query`, `State` (`lib.rs:84`).

`RequestContext` accessors:
- `param(key)`, `param_parse<T>()`
- `query(key)`, `query_decoded(key)`, `queries()`, `queries_decoded()`
- `header(name)`, `header_values(name)`, `headers()`
- `cookie(name)`, `signed_cookie` (security feature)
- `body_str()`, `json<T>()`, `read_body(max)`, `form_data()`
- `state<T>()`, `extension<T>()`, `insert_extension()`, `insert_extension_sized()`
- `client_addr()`, `peer_addr()`
- `request_id()`, `request_serial()`

## 5. State management

`AppStateContainer` (`app.rs:307`): `HashMap<TypeId, Arc<dyn Any + Send + Sync>>`
- `insert<T>()` — register with `Arc`
- `get<T>()` — downcast, O(1)
- Scoped state: `scoped_state: Option<Arc<AppStateContainer>>` checked before app-wide state
- `attach_scoped_state()` — called by scope's middleware entry

## 6. Middleware in the crate

`framework/middleware/src/`:
- `lib.rs` — exports
- `compression.rs` — `CompressionMiddleware`, `CompressionConfig`
- `cors.rs` — `CorsMiddleware`, `CorsConfig` (deny-by-default allow-list, Vary handling, credentials/wildcard rule)
- `forwarded.rs` — `Forwarded` handling
- `host_validation.rs` — `HostValidation`
- `lib.rs` — `LoggerMiddleware`, `RateLimiter`, `RateLimitConfig`, `SecurityHeadersMiddleware`, `TrustedProxies`, `ClientAddr`
- `security.rs` — CSP, security headers

## 7. Error handling

`IntoResponseError` (`app.rs:159`) — error types declare their own HTTP status. Prevents internal failures from being misreported as 400. Blanket `Result<T, E>: IntoResponse` impl maps errors to JSON body with `code` and `error` fields.

## 8. Weaknesses (inferred)

| ID | Issue | Evidence class |
|---|---|---|
| DX-001 | Handler arity limited to 4 arguments (manual impls, no variadic macro) | VERIFIED |
| DX-002 | Extractors require manual trait impls; no derive macro for custom extractors | INFERRED |
| DX-003 | Middleware is type-erased (`Arc<dyn Fn>`) — no compile-time chain composition | INFERRED |

## 9. Open questions

- `extract.rs` not deep-read — exact `FromRequest`/`FromRequestParts` trait definitions unknown
- `middleware/src/lib.rs` not deep-read — exact middleware implementations unknown
- No middleware ordering guarantees documented beyond reverse-iteration wrapping

## Related findings

- DX-001: handler/extractor arity limited
- MEM-001: extension pricing best-effort by design
