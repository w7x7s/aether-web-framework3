# Next Implementation Design (from study learnings) — No code

## What we learned (applied already)
- **Actix handler pattern** (`actix-web handler.rs`): handler clone per request is common in service factories. Aether could avoid it because `HandlerEntry` is Arc-backed -> implemented as PERF-001.
- **Axum header discipline**: avoid unconditional header insertion conflicts -> implemented HTTP-001 as set-if-absent.
- **Xitca/matchit-family routing lesson**: keep hot path copy-light and explicit -> implemented PERF-004 by removing explicit param clone on match.
- **Cinatra static sidecar**: precompressed variant negotiation exists in ecosystem; Aether already has `static_dir` precompressed option and shared helpers -> ARCH-003 is smaller than expected.

## Next design targets

### 1) PERF-002/003 Request ID (compat-safe redesign)
**Problem (evidence):** `next_request_id()` returns `String`; `RequestParts.request_id`/`RequestContext.request_id` are owned `String`; `serve.rs` clones for response header. Middleware tests mutate `RequestContext.request_id`.

**Design (learned from Axum-style cheap propagation + Aether compat constraint):**
- Introduce internal canonical id as `Arc<str>` (or `SmolStr`-like owned compact) generated once.
- `RequestParts` stores canonical id cheaply cloneable.
- `RequestContext` keeps mutable `request_id: String` for compatibility, but also tracks `request_id_dirty` or compares override.
- Response/log/error reporter use: if context id unchanged -> canonical Arc (no extra alloc/copy); if changed -> overridden String.
- Keep `set_request_id(String)` API; optionally add `set_request_id_str(&str)` later.

**Verification:** existing middleware mutation tests, request-id header/log correlation tests, no duplicate IDs.

### 2) ARCH-003 Static files consolidation
**Problem:** `http::static_files` is full-buffer bytes API; `aether::static_dir` is streaming filesystem API and already uses shared helpers. Drift risk is in semantics, not two runtime engines.

**Design:**
- Canonical runtime path: `static_dir` (streaming).
- `http::static_files` remains as low-level helper module (MIME/etag/range/plan/safe_resolve) + explicit small-bytes serving helper.
- Add docs/comments: "for large/static filesystem serving use `AetherApp::static_dir`".
- Optional later: precompressed support for in-memory `static_asset` path (only if requested).

**Verification:** static_dir e2e tests, http static_files unit tests, path traversal/range/etag tests.

### 3) ARCH-002 Runtime crate
**Problem:** `aether-runtime` is legacy prototype (already documented).

**Design options:**
- A (safe): keep crate but mark deprecated in Cargo.toml/readme/docs; exclude from default marketing/examples.
- B (owner decision): remove from workspace after confirming no external users.

**Verification:** workspace build/test unaffected (for A).

## Decision needed from owner
Pick 1 (request-id compat redesign), 2 (static files consolidation), or 3 (runtime deprecation/removal).
