# hamza-aether-routing — Aether Routing

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether-router/` (router crate), `framework/http/src/parser.rs`

## 1. Router type

`RadixRouter` from `aether_router::trie` (`app.rs:11` import). Route handlers stored in `AetherApp.handlers: HashMap<u32, HandlerEntry>` keyed by `HandlerId`.

Route matching: `router.find(method: Method, path: &str) -> MatchResult`:
- `Found { handler_id, params }` — route matched, params borrowed from path
- `MethodNotAllowed { allowed_bitmask }` — path exists, method not registered
- `NotFound`

## 2. Route registration

Methods on `AetherApp` (in `app.rs`, truncated at line 1149 — need to read rest):
- `get`, `post`, `put`, `delete`, `patch`, `head`, `options`, `trace` (presumably)
- `route_stream(path, handler)` — streaming body route
- `ws(path, handler)` — WebSocket route (websocket feature)
- `route_group` / `Router` / `RouteGroup` — grouping with scoped state
- `use_middleware` — app-wide middleware
- `static_dir` — static file serving

Static tree registration (`app.rs:589`): `StaticTree { root: Arc<PathBuf>, prefix: Arc<str>, options: StaticDirOptions }` shared by catch-all route and tree root route.

## 3. Parameter extraction

On match, `params` borrows the request path. `OwnedRoute::from_match()` (`serve.rs:1230`) copies captures into an owned `HashMap<String, String>`:
```rust
let mut param_map = HashMap::with_capacity(params.len());
for p in params {
    param_map.insert(p.key.to_string(), percent_decode(p.value));
}
```
Routing stays on the raw path (`%2F` cannot change segment boundaries); only the captured value is percent-decoded.

`RequestContext.param(key)` and `param_parse<T: FromStr>()` provide handler access.

## 4. HEAD handling

RFC 9110 §9.3.2: when no HEAD route is registered, serve the GET handler and let the frontend drop the payload (`serve.rs:384-389`):
```rust
if method_enum == Method::Head && !matches!(match_result, MatchResult::Found { .. }) {
    let get_result = self.router.find(Method::Get, &parts.path);
    if matches!(get_result, MatchResult::Found { .. }) {
        match_result = get_result;
    }
}
```

## 5. OPTIONS handling

Three OPTIONS paths (`serve.rs:519-604`):
1. `OPTIONS *` → 204 + `Allow: server_allow` (union of all route methods, computed once at build)
2. CORS preflight → CORS middleware `apply_preflight()`, only when no user OPTIONS route registered for the path
3. Generic OPTIONS fallback → 204 + `Allow` for a routable path whose method isn't registered (from `allowed_bitmask`)

`allow_header()` (`serve.rs:1095`) computes the `Allow` value, adding `HEAD` when `GET` is allowed (except on WebSocket routes).

## 6. WebSocket routing

`ws_handlers: HashMap<u32, WsHandlerFn>` — separate from HTTP handlers. A WebSocket route registers `GET` only; non-GET → 405 + `Allow: GET, OPTIONS`. The serving core re-checks `method_enum != Method::Get` before upgrade (`serve.rs:674`) as a defense-in-depth guard.

## 7. Route grouping and scoped state

`RouteGroup` / `Router` (`app.rs` exports) allow mounting sub-routers with `scoped_state: Option<Arc<AppStateContainer>>`. `RequestContext.state()` checks scoped container first, then app-wide container. `attach_scoped_state()` called by the scope's middleware entry before the scope's middleware run.

`attach_state_entry(overlay)` (`app.rs:1116`) wraps a scope's container as a middleware, so the container reaches both the scope's middleware and its handler.

## 8. Middleware wrapping

`wrap_with_middleware(handler, middleware)` (`app.rs:1125`) builds the dispatch chain by iterating middleware in reverse, nesting each `MiddlewareEntry` around the inner handler. The terminal is either the handler or a WebSocket 101 sentinel.

## 9. Allocation characteristics

- `params` borrowed from path, then copied into owned `HashMap<String,String>` on every match — one allocation for the map plus entries (ROUTER-004, PERF-004)
- `OwnedRoute` ends the borrow on `params` before `parts` moves into dispatch, avoiding a second path copy
- `server_allow: String` computed once at build, cloned per `OPTIONS *` response

## 10. Open questions / needs verification

- `RadixRouter` implementation (compressed vs uncompressed trie, segment splitting, wildcard support) — `aether-router/src/` not deep-read
- Route registration API surface and method list
- Static file matching priority vs. dynamic routes
- Whether routes can be registered after server start

## Related findings

- ROUTER-001: uncompressed segment trie by design
- PERF-004: router params clone on match
- ARCH-001: large app/serve files
