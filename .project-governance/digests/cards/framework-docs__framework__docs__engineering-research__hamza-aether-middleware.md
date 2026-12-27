# hamza-aether-middleware — Aether Middleware and Extractors

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-middleware.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.5 KiB, 107 line(s), sha256 `b4bbf0b6ac03`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/middleware/src/` - `framework/docs/engineering-research/hamza-aether-middleware.md:3`

## Headings

- # hamza-aether-middleware — Aether Middleware and Extractors
- ## 1. Middleware types
- ## 2. Chain construction
- ## 3. Handler trait and extractors
- ## 4. Extractors
- ## 5. State management
- ## 6. Middleware in the crate
- ## 7. Error handling
- ## 8. Weaknesses (inferred)
- ## 9. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-aether-middleware — Aether Middleware and Extractors - `framework/docs/engineering-research/hamza-aether-middleware.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/middleware/src/` - `framework/docs/engineering-research/hamza-aether-middleware.md:3`

### 1. Middleware types - `framework/docs/engineering-research/hamza-aether-middleware.md:8`

`MiddlewareEntry` is type-erased: receives request + continuation, produces response by calling `next`, short-circuiting, or both. - `framework/docs/engineering-research/hamza-aether-middleware.md:17`

`middleware_entry()` (`app.rs:1098`) type-erases a user closure into a `MiddlewareEntry`, mapping the return into `Response` via `IntoResponse`. - `framework/docs/engineering-research/hamza-aether-middleware.md:19`

### 2. Chain construction - `framework/docs/engineering-research/hamza-aether-middleware.md:21`

`wrap_with_middleware(handler, middleware)` (`app.rs:1125`): - `framework/docs/engineering-research/hamza-aether-middleware.md:23`

- Iterates middleware in reverse order - `framework/docs/engineering-research/hamza-aether-middleware.md:24`

- Each `MiddlewareEntry` wraps the inner `HandlerEntry` - `framework/docs/engineering-research/hamza-aether-middleware.md:25`

- First middleware in list runs first on the request path - `framework/docs/engineering-research/hamza-aether-middleware.md:26`

- Terminal can be a handler or WebSocket 101 sentinel - `framework/docs/engineering-research/hamza-aether-middleware.md:27`

### 3. Handler trait and extractors - `framework/docs/engineering-research/hamza-aether-middleware.md:29`

- `()` — no args - `framework/docs/engineering-research/hamza-aether-middleware.md:39`

- `(E1,)` — one `FromRequest` - `framework/docs/engineering-research/hamza-aether-middleware.md:40`

- `(P1, E2)` — one `FromRequestParts` + one `FromRequest` - `framework/docs/engineering-research/hamza-aether-middleware.md:41`

- `(P1, P2, E3)` — two parts + one request - `framework/docs/engineering-research/hamza-aether-middleware.md:42`

- `(P1, P2, P3, E4)` — three parts + one request - `framework/docs/engineering-research/hamza-aether-middleware.md:43`

- Every argument before the last implements `FromRequestParts` (borrows `&RequestContext`) - `framework/docs/engineering-research/hamza-aether-middleware.md:46`

- The last implements `FromRequest` (consumes `RequestContext`) - `framework/docs/engineering-research/hamza-aether-middleware.md:47`

- Short-circuits with rejection response on first extraction failure - `framework/docs/engineering-research/hamza-aether-middleware.md:48`

- `HandlerEntry::run()` invokes sync closure directly or awaits async handler - `framework/docs/engineering-research/hamza-aether-middleware.md:49`

`erase()` (`handler.rs:177`) type-erases a `Handler` into `AsyncHandlerFn`. - `framework/docs/engineering-research/hamza-aether-middleware.md:51`

### 4. Extractors - `framework/docs/engineering-research/hamza-aether-middleware.md:53`

`RequestContext` accessors: - `framework/docs/engineering-research/hamza-aether-middleware.md:57`

- `param(key)`, `param_parse<T>()` - `framework/docs/engineering-research/hamza-aether-middleware.md:58`

- `query(key)`, `query_decoded(key)`, `queries()`, `queries_decoded()` - `framework/docs/engineering-research/hamza-aether-middleware.md:59`

- `header(name)`, `header_values(name)`, `headers()` - `framework/docs/engineering-research/hamza-aether-middleware.md:60`

- `cookie(name)`, `signed_cookie` (security feature) - `framework/docs/engineering-research/hamza-aether-middleware.md:61`

- `body_str()`, `json<T>()`, `read_body(max)`, `form_data()` - `framework/docs/engineering-research/hamza-aether-middleware.md:62`

- `state<T>()`, `extension<T>()`, `insert_extension()`, `insert_extension_sized()` - `framework/docs/engineering-research/hamza-aether-middleware.md:63`

- `client_addr()`, `peer_addr()` - `framework/docs/engineering-research/hamza-aether-middleware.md:64`

- `request_id()`, `request_serial()` - `framework/docs/engineering-research/hamza-aether-middleware.md:65`

### 5. State management - `framework/docs/engineering-research/hamza-aether-middleware.md:67`

`AppStateContainer` (`app.rs:307`): `HashMap<TypeId, Arc<dyn Any + Send + Sync>>` - `framework/docs/engineering-research/hamza-aether-middleware.md:69`

- `insert<T>()` — register with `Arc` - `framework/docs/engineering-research/hamza-aether-middleware.md:70`

- `get<T>()` — downcast, O(1) - `framework/docs/engineering-research/hamza-aether-middleware.md:71`

- Scoped state: `scoped_state: Option<Arc<AppStateContainer>>` checked before app-wide state - `framework/docs/engineering-research/hamza-aether-middleware.md:72`

- `attach_scoped_state()` — called by scope's middleware entry - `framework/docs/engineering-research/hamza-aether-middleware.md:73`

### 6. Middleware in the crate - `framework/docs/engineering-research/hamza-aether-middleware.md:75`

`framework/middleware/src/`: - `framework/docs/engineering-research/hamza-aether-middleware.md:77`

- `lib.rs` — exports - `framework/docs/engineering-research/hamza-aether-middleware.md:78`

- `compression.rs` — `CompressionMiddleware`, `CompressionConfig` - `framework/docs/engineering-research/hamza-aether-middleware.md:79`

- `cors.rs` — `CorsMiddleware`, `CorsConfig` (deny-by-default allow-list, Vary handling, credentials/wildcard rule) - `framework/docs/engineering-research/hamza-aether-middleware.md:80`

- `forwarded.rs` — `Forwarded` handling - `framework/docs/engineering-research/hamza-aether-middleware.md:81`

- `host_validation.rs` — `HostValidation` - `framework/docs/engineering-research/hamza-aether-middleware.md:82`

- `lib.rs` — `LoggerMiddleware`, `RateLimiter`, `RateLimitConfig`, `SecurityHeadersMiddleware`, `TrustedProxies`, `ClientAddr` - `framework/docs/engineering-research/hamza-aether-middleware.md:83`

- `security.rs` — CSP, security headers - `framework/docs/engineering-research/hamza-aether-middleware.md:84`

### 7. Error handling - `framework/docs/engineering-research/hamza-aether-middleware.md:86`

`IntoResponseError` (`app.rs:159`) — error types declare their own HTTP status. Prevents internal failures from being misreported as 400. Blanket `Result<T, E>: IntoResponse` impl maps errors to JSON body with `code` and `error` fields. - `framework/docs/engineering-research/hamza-aether-middleware.md:88`

### 9. Open questions - `framework/docs/engineering-research/hamza-aether-middleware.md:98`

- `extract.rs` not deep-read — exact `FromRequest`/`FromRequestParts` trait definitions unknown - `framework/docs/engineering-research/hamza-aether-middleware.md:100`

- `middleware/src/lib.rs` not deep-read — exact middleware implementations unknown - `framework/docs/engineering-research/hamza-aether-middleware.md:101`

- No middleware ordering guarantees documented beyond reverse-iteration wrapping - `framework/docs/engineering-research/hamza-aether-middleware.md:102`

### Related findings - `framework/docs/engineering-research/hamza-aether-middleware.md:104`

- DX-001: handler/extractor arity limited - `framework/docs/engineering-research/hamza-aether-middleware.md:106`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-aether-middleware.md:107`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-middleware — Aether Middleware and Extractors | 1 | 4 |
| 1. Middleware types | 8 | 2 |
| 2. Chain construction | 21 | 5 |
| 3. Handler trait and extractors | 29 | 10 |
| 4. Extractors | 53 | 9 |
| 5. State management | 67 | 5 |
| 6. Middleware in the crate | 75 | 8 |
| 7. Error handling | 86 | 1 |
| 8. Weaknesses (inferred) | 90 | 0 |
| 9. Open questions | 98 | 3 |
| Related findings | 104 | 2 |

per-file cap: 577 quoted decision lines

