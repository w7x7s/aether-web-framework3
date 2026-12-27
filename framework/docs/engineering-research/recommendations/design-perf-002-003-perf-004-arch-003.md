# Design (No Code): PERF-002/003, PERF-004, ARCH-003

## PERF-002/003 — Request-id allocation/copy (contract-safe redesign)
- Evidence: request id generated/stored as mutable `String` in `RequestContext` (`aether/src/app.rs`, `serve.rs`); middleware test mutates request_id.
- Constraint: cannot just make immutable without contract redesign.

### Proposed design options
1. **Dual-field model**: keep mutable `request_id` for middleware compatibility, add internal immutable `request_id_original: Arc<str>` (or generated once) and response/log use selected canonical source.
2. **Explicit override API**: freeze default id as shared `Arc<str>`; provide `set_request_id_override()` method that marks override; response/log use override when present.
3. **Minimal now**: keep behavior but avoid extra clones by borrowing where possible (limited gain).

### Recommendation
- Choose option 2 (explicit) for clarity, but implement behind compatibility tests. If API break risk is high, option 1 first.

### Verification plan
- Preserve middleware mutation test behavior (or provide migration).
- Assert same request id appears in response header and error reporting path.
- Concurrency tests around request-id uniqueness.

## PERF-004 — Router param clone
- Evidence: `router/src/trie.rs` clones param map during match (`PERF-004`).
- Goal: move params out instead of cloning.

### Proposed design
- Refactor match traversal to own/return param accumulator without clone at match success.
- Keep `SmallVec`/fixed-size map behavior and precedence unchanged.

### Risks
- Subtle behavior change in backtracking/wildcard cases.

### Verification plan
- Existing router tests + add regression tests for static-vs-param, wildcard, multi-param backtracking.

## ARCH-003 — Static files dual implementation
- Evidence: `aether/src/static_dir.rs` (streaming fs) and `http/src/static_files.rs` (Bytes full-body) overlap.

### Proposed design
- Define one canonical static-file service path (prefer streaming `static_dir` for runtime).
- Keep `http::static_files` as low-level helpers only (MIME/etag/range parsing) or re-export thin wrappers.
- Document which API is for in-memory small assets vs filesystem streaming.

### Verification plan
- Tests for range/etag/if-none-match/if-range/path traversal/content-type/head behavior across both entry points.
- Ensure no behavior drift for existing public API.
