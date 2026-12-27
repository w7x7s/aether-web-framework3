# hamza-aether-routing — Aether Routing

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-routing.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.7 KiB, 94 line(s), sha256 `d3d1cbc79d9a`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether-router/` (router crate), `framework/http/src/parser.rs` - `framework/docs/engineering-research/hamza-aether-routing.md:3`

## Headings

- # hamza-aether-routing — Aether Routing
- ## 1. Router type
- ## 2. Route registration
- ## 3. Parameter extraction
- ## 4. HEAD handling
- ## 5. OPTIONS handling
- ## 6. WebSocket routing
- ## 7. Route grouping and scoped state
- ## 8. Middleware wrapping
- ## 9. Allocation characteristics
- ## 10. Open questions / needs verification
- ## Related findings

## Decision coverage (verbatim)

### hamza-aether-routing — Aether Routing - `framework/docs/engineering-research/hamza-aether-routing.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether-router/` (router crate), `framework/http/src/parser.rs` - `framework/docs/engineering-research/hamza-aether-routing.md:3`

### 1. Router type - `framework/docs/engineering-research/hamza-aether-routing.md:8`

Route matching: `router.find(method: Method, path: &str) -> MatchResult`: - `framework/docs/engineering-research/hamza-aether-routing.md:12`

- `Found { handler_id, params }` — route matched, params borrowed from path - `framework/docs/engineering-research/hamza-aether-routing.md:13`

- `MethodNotAllowed { allowed_bitmask }` — path exists, method not registered - `framework/docs/engineering-research/hamza-aether-routing.md:14`

- `NotFound` - `framework/docs/engineering-research/hamza-aether-routing.md:15`

### 2. Route registration - `framework/docs/engineering-research/hamza-aether-routing.md:17`

- `get`, `post`, `put`, `delete`, `patch`, `head`, `options`, `trace` (presumably) - `framework/docs/engineering-research/hamza-aether-routing.md:20`

- `route_stream(path, handler)` — streaming body route - `framework/docs/engineering-research/hamza-aether-routing.md:21`

- `ws(path, handler)` — WebSocket route (websocket feature) - `framework/docs/engineering-research/hamza-aether-routing.md:22`

- `route_group` / `Router` / `RouteGroup` — grouping with scoped state - `framework/docs/engineering-research/hamza-aether-routing.md:23`

- `use_middleware` — app-wide middleware - `framework/docs/engineering-research/hamza-aether-routing.md:24`

- `static_dir` — static file serving - `framework/docs/engineering-research/hamza-aether-routing.md:25`

Static tree registration (`app.rs:589`): `StaticTree { root: Arc<PathBuf>, prefix: Arc<str>, options: StaticDirOptions }` shared by catch-all route and tree root route. - `framework/docs/engineering-research/hamza-aether-routing.md:27`

### 3. Parameter extraction - `framework/docs/engineering-research/hamza-aether-routing.md:29`

`RequestContext.param(key)` and `param_parse<T: FromStr>()` provide handler access. - `framework/docs/engineering-research/hamza-aether-routing.md:40`

### 4. HEAD handling - `framework/docs/engineering-research/hamza-aether-routing.md:42`

RFC 9110 §9.3.2: when no HEAD route is registered, serve the GET handler and let the frontend drop the payload (`serve.rs:384-389`): - `framework/docs/engineering-research/hamza-aether-routing.md:44`

### 5. OPTIONS handling - `framework/docs/engineering-research/hamza-aether-routing.md:54`

1. `OPTIONS *` → 204 + `Allow: server_allow` (union of all route methods, computed once at build) - `framework/docs/engineering-research/hamza-aether-routing.md:57`

2. CORS preflight → CORS middleware `apply_preflight()`, only when no user OPTIONS route registered for the path - `framework/docs/engineering-research/hamza-aether-routing.md:58`

3. Generic OPTIONS fallback → 204 + `Allow` for a routable path whose method isn't registered (from `allowed_bitmask`) - `framework/docs/engineering-research/hamza-aether-routing.md:59`

`allow_header()` (`serve.rs:1095`) computes the `Allow` value, adding `HEAD` when `GET` is allowed (except on WebSocket routes). - `framework/docs/engineering-research/hamza-aether-routing.md:61`

### 6. WebSocket routing - `framework/docs/engineering-research/hamza-aether-routing.md:63`

`ws_handlers: HashMap<u32, WsHandlerFn>` — separate from HTTP handlers. A WebSocket route registers `GET` only; non-GET → 405 + `Allow: GET, OPTIONS`. The serving core re-checks `method_enum != Method::Get` before upgrade (`serve.rs:674`) as a defense-in-depth guard. - `framework/docs/engineering-research/hamza-aether-routing.md:65`

### 7. Route grouping and scoped state - `framework/docs/engineering-research/hamza-aether-routing.md:67`

`RouteGroup` / `Router` (`app.rs` exports) allow mounting sub-routers with `scoped_state: Option<Arc<AppStateContainer>>`. `RequestContext.state()` checks scoped container first, then app-wide container. `attach_scoped_state()` called by the scope's middleware entry before the scope's middleware run. - `framework/docs/engineering-research/hamza-aether-routing.md:69`

`attach_state_entry(overlay)` (`app.rs:1116`) wraps a scope's container as a middleware, so the container reaches both the scope's middleware and its handler. - `framework/docs/engineering-research/hamza-aether-routing.md:71`

### 8. Middleware wrapping - `framework/docs/engineering-research/hamza-aether-routing.md:73`

`wrap_with_middleware(handler, middleware)` (`app.rs:1125`) builds the dispatch chain by iterating middleware in reverse, nesting each `MiddlewareEntry` around the inner handler. The terminal is either the handler or a WebSocket 101 sentinel. - `framework/docs/engineering-research/hamza-aether-routing.md:75`

### 9. Allocation characteristics - `framework/docs/engineering-research/hamza-aether-routing.md:77`

- `params` borrowed from path, then copied into owned `HashMap<String,String>` on every match — one allocation for the map plus entries (ROUTER-004, PERF-004) - `framework/docs/engineering-research/hamza-aether-routing.md:79`

- `OwnedRoute` ends the borrow on `params` before `parts` moves into dispatch, avoiding a second path copy - `framework/docs/engineering-research/hamza-aether-routing.md:80`

- `server_allow: String` computed once at build, cloned per `OPTIONS *` response - `framework/docs/engineering-research/hamza-aether-routing.md:81`

### 10. Open questions / needs verification - `framework/docs/engineering-research/hamza-aether-routing.md:83`

- `RadixRouter` implementation (compressed vs uncompressed trie, segment splitting, wildcard support) — `aether-router/src/` not deep-read - `framework/docs/engineering-research/hamza-aether-routing.md:85`

- Route registration API surface and method list - `framework/docs/engineering-research/hamza-aether-routing.md:86`

- Static file matching priority vs. dynamic routes - `framework/docs/engineering-research/hamza-aether-routing.md:87`

- Whether routes can be registered after server start - `framework/docs/engineering-research/hamza-aether-routing.md:88`

### Related findings - `framework/docs/engineering-research/hamza-aether-routing.md:90`

- ROUTER-001: uncompressed segment trie by design - `framework/docs/engineering-research/hamza-aether-routing.md:92`

- PERF-004: router params clone on match - `framework/docs/engineering-research/hamza-aether-routing.md:93`

- ARCH-001: large app/serve files - `framework/docs/engineering-research/hamza-aether-routing.md:94`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-routing — Aether Routing | 1 | 4 |
| 1. Router type | 8 | 4 |
| 2. Route registration | 17 | 7 |
| 3. Parameter extraction | 29 | 1 |
| 4. HEAD handling | 42 | 1 |
| 5. OPTIONS handling | 54 | 4 |
| 6. WebSocket routing | 63 | 1 |
| 7. Route grouping and scoped state | 67 | 2 |
| 8. Middleware wrapping | 73 | 1 |
| 9. Allocation characteristics | 77 | 3 |
| 10. Open questions / needs verification | 83 | 4 |
| Related findings | 90 | 3 |

per-file cap: 577 quoted decision lines

