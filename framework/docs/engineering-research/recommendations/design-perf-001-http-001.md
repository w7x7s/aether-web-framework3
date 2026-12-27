# Design (No Code): PERF-001 + HTTP-001

## PERF-001 — Remove avoidable handler clone in dispatch
- Evidence: `aether/src/serve.rs` dispatch path clones `HandlerEntry` (finding PERF-001). Handler internals are Arc-backed (`aether/src/handler.rs`).
- Goal: eliminate unnecessary clone/refcount churn on hot path without changing behavior.

### Proposed design
- Pass `&HandlerEntry` (or owned reference already in scope) through dispatch call path.
- Ensure middleware/handler invocation uses borrow-compatible API; avoid moving out of stored route entry.
- Keep panic/timeout/disconnect semantics identical.

### Risks
- Borrow/lifetime friction around async handler invocation.
- Accidental API signature ripple into `serve.rs` helpers.

### Verification plan
- Existing tests: routing/dispatch/extractors/streaming/middleware suites.
- Add/confirm a test that handler is invoked once per request and behavior unchanged.
- No perf claim without before/after measurement (future phase).

## HTTP-001 — Allow header set-if-absent
- Evidence: `aether/src/serve.rs` post-process pushes Allow/related behavior unconditionally (finding HTTP-001).

### Proposed design
- Before inserting Allow on 405/OPTIONS responses, check if header already present (case-insensitive).
- Preserve existing behavior when absent.
- Keep multi-value headers unaffected.

### Risks
- Wrong case-insensitive check may miss duplicates or alter valid custom behavior.

### Verification plan
- Add e2e test: handler/middleware sets Allow -> framework does not duplicate.
- Existing 405/OPTIONS/CORS tests must pass.
