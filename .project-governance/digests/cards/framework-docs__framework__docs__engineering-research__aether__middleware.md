# Aether Middleware (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/middleware.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.0 KiB, 15 line(s), sha256 `fbeee03d0d25`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `aether/src/app.rs` stores middleware entries (`MiddlewareEntry`) and wraps handlers (`wrap_with_middleware`, app+group ordering). - `framework/docs/engineering-research/aether/middleware.md:4`

## Headings

- # Aether Middleware (Baseline)
- ## Composition model (VERIFIED)
- ## Built-in middleware crate
- ## Observations

## Decision coverage (verbatim)

### Composition model (VERIFIED) - `framework/docs/engineering-research/aether/middleware.md:3`

- `aether/src/app.rs` stores middleware entries (`MiddlewareEntry`) and wraps handlers (`wrap_with_middleware`, app+group ordering). - `framework/docs/engineering-research/aether/middleware.md:4`

- `serve.rs` applies host validation, trusted proxy/client addr, rate limit, CORS preflight, security checks, and middleware chain around handler dispatch. - `framework/docs/engineering-research/aether/middleware.md:5`

- WebSocket routes keep route-specific middleware metadata (`ws_middleware`) so upgrade requests pass through middleware chain. - `framework/docs/engineering-research/aether/middleware.md:6`

### Built-in middleware crate - `framework/docs/engineering-research/aether/middleware.md:8`

Source: `framework/middleware/src/lib.rs`. - `framework/docs/engineering-research/aether/middleware.md:9`

- `cors`, `compression` (feature), `forwarded`/trusted proxies/client addr, `host_validation`, `logger`, `rate_limit`, `security` headers. - `framework/docs/engineering-research/aether/middleware.md:10`

### Observations - `framework/docs/engineering-research/aether/middleware.md:12`

- Security behavior is integrated into serve path (not only user middleware). - `framework/docs/engineering-research/aether/middleware.md:13`

- Middleware mutation of request context is supported (request_id mutation test exists) - constrains optimization. - `framework/docs/engineering-research/aether/middleware.md:14`

- Need deeper per-file audit of middleware implementations for allocation/copy behavior. - `framework/docs/engineering-research/aether/middleware.md:15`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Middleware (Baseline) | 1 | 0 |
| Composition model (VERIFIED) | 3 | 3 |
| Built-in middleware crate | 8 | 2 |
| Observations | 12 | 3 |

per-file cap: 577 quoted decision lines

