# Aether Middleware (Baseline)

## Composition model (VERIFIED)
- `aether/src/app.rs` stores middleware entries (`MiddlewareEntry`) and wraps handlers (`wrap_with_middleware`, app+group ordering).
- `serve.rs` applies host validation, trusted proxy/client addr, rate limit, CORS preflight, security checks, and middleware chain around handler dispatch.
- WebSocket routes keep route-specific middleware metadata (`ws_middleware`) so upgrade requests pass through middleware chain.

## Built-in middleware crate
Source: `framework/middleware/src/lib.rs`.
- `cors`, `compression` (feature), `forwarded`/trusted proxies/client addr, `host_validation`, `logger`, `rate_limit`, `security` headers.

## Observations
- Security behavior is integrated into serve path (not only user middleware).
- Middleware mutation of request context is supported (request_id mutation test exists) - constrains optimization.
- Need deeper per-file audit of middleware implementations for allocation/copy behavior.
