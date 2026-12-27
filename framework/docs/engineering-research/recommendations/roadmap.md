# Recommendations / Roadmap (evidence-based, no measurements)

## Priority 0 (safety/correctness-preserving, low risk)
1. **PERF-001 dispatch handler clone**: remove avoidable `HandlerEntry` clone in `aether/src/serve.rs` dispatch hot path. Verify with existing tests.
2. **HTTP-001 Allow header duplication**: only set `Allow` when absent in `serve.rs` (keep handler-set Allow precedence). Add conformance test.
3. **Single-source static file semantics**: reconcile `http/src/static_files.rs` and `aether/src/static_dir.rs` (ARCH-003) to avoid behavior drift.
4. **Naming/doc accuracy**: rename or clearly document `validation/src/simd.rs` as word-scan (DX-005); avoid SIMD capability claims.

## Priority 1 (performance, needs contract-safe design)
1. **PERF-002/003 request-id allocation/copy**: redesign `RequestContext.request_id` ownership (e.g. shared immutable id + explicit override API) so response/header/logging reuse one id without breaking middleware tests.
2. **PERF-004 router param clone**: avoid param-map clone on match by moving/borrowing params; preserve semantics.
3. **PERF-005 rate-limit contention**: evaluate sharded counters or lock-free/atomic token buckets (keep bounded memory + fail-open/closed policy explicit).
4. **Precompressed static assets**: adapt Cinatra-style `.br/.gz` sidecar selection with safe fallback (candidate; requires correctness tests).

## Priority 2 (architecture/maintainability)
1. **ARCH-001 split large files**: decompose `aether/src/app.rs` and `aether/src/serve.rs` by responsibility (routing table/build, request lifecycle, response post-process, HTTP/2/TLS wiring).
2. **ARCH-002 runtime crate decision**: mark `aether-runtime` as experimental or align with production path; avoid two divergent runtimes.
3. **Public lifecycle clarity**: document build/serve/shutdown phases explicitly (Rocket-inspired clarity, not macro model).

## Priority 3 (research/prototypes before adoption)
- Tower/Hyper interop adapter only as optional boundary (do not replace core hot path blindly).
- Borrowed extractor GAT model (Xitca-inspired) only for proven hot borrowed cases.
- HTTP/3/QUIC: only after HTTP/1/2 hot path and correctness debt is controlled.

## Reject / do not copy
- Do not copy framework architectures blindly.
- Do not adopt Actix/ntex service-stack complexity without measured need.
- Do not adopt Rocket macro-heavy model.
- Do not adopt Oat++ thread-per-connection model.
- Do not adopt uWS low-level unsafe patterns into Rust core.
- Do not claim benchmark wins without reproducible raw evidence.

## Verification plan (when implementation is approved later)
- Unit/integration/e2e tests for each changed contract.
- No-new-measurement rule was for this research phase only; future perf changes require before/after benchmarks on same machine with raw artifacts.
- For security-sensitive changes: fuzz/parser tests, malformed input tests, regression tests.
