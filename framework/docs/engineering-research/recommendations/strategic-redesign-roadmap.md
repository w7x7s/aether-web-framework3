# Strategic Redesign Roadmap (Cross-Framework / Cross-Language) — Research Only

## Mission boundary (current session)
- This roadmap is produced under research-only constraints: no source code/config/test/benchmark changes.
- Implementation requires explicit owner direction to lift write-scope/implementation constraints.

## Evidence base
- Aether inventory/findings: `../aether/file-inventory.md`, `../findings/findings-register.md`.
- Cross-framework comparison: `../comparisons/cross-framework-axis-comparison.md`, `../comparisons/hotpath-deep-dive-rust.md`.
- Framework notes: `../rust-frameworks/*`, `../cpp-frameworks/*`, `../c-libraries/*`.

## Design principles
- Do not copy architectures blindly; adopt/adapt/redesign/reject by evidence.
- Preserve Aether correctness/safety contracts (RFC behavior, limits, auth/CSRF/TLS guarantees).
- Prefer small measurable wins before invasive rewrites.
- Cross-language only when net value > FFI/build/debug/portability cost.

---

## Priority roadmap

### P0 — Contract-safe hot-path fixes (Rust-only, highest value / lowest risk)
1. **PERF-001: remove dispatch handler clone** (`aether/src/serve.rs`, `handler.rs`)
   - Source idea: common handler-service clone pattern seen in Actix; Aether can avoid it because handler state is Arc-backed.
   - Weakness: avoidable clone/refcount work per request.
   - Design: borrow handler entry through dispatch; keep panic/timeout/disconnect semantics.
   - Benefit: lower per-request overhead; no API break.
   - Risk: borrow/lifetime plumbing in async path.
   - Verify: existing e2e/router/extractor/middleware/streaming tests; add dispatch behavior regression test; later before/after benchmark.

2. **HTTP-001: Allow header set-if-absent**
   - Source idea: Axum-style guarded Allow insertion behavior (route post-processing).
   - Weakness: unconditional push may duplicate/conflict.
   - Design: case-insensitive presence check before insert on 405/OPTIONS paths.
   - Verify: new conformance test + existing 405/OPTIONS/CORS tests.

3. **ARCH-003: unify static-file semantics**
   - Source idea: Cinatra precompressed sidecar concept is useful, but Aether first needs one canonical path.
   - Weakness: `aether/src/static_dir.rs` (streaming) and `http/src/static_files.rs` (full-bytes) overlap and can drift.
   - Design: canonical runtime = streaming static_dir; keep http static_files as pure helpers or thin wrapper; document in-memory vs filesystem APIs.
   - Verify: range/etag/if-none-match/if-range/HEAD/traversal/content-type tests.

### P1 — Performance redesigns requiring contract decisions (Rust-first)
4. **PERF-002/003: request-id allocation/copy redesign**
   - Source idea: Axum-style cheap identity propagation patterns (extensions/state) but adapted to Aether contracts.
   - Weakness: mutable `String` request_id causes alloc/copy and blocks simple dedupe.
   - Design options: (A) dual-field compat model; (B) explicit override API with shared Arc id (recommended if compat acceptable).
   - Verify: middleware mutation compatibility, response/log/error-report id consistency, uniqueness tests.

5. **PERF-004: router params ownership**
   - Source idea: Xitca/matchit-family emphasis on low-copy matching.
   - Weakness: param map cloned on match.
   - Design: return/move accumulator; preserve precedence/backtracking.
   - Verify: router property tests, static/param/wildcard/backtrack cases.

6. **PERF-005: rate limiter contention control (only if proven)**
   - Source idea: sharded counters / stripped locks used in high-concurrency systems.
   - Weakness: global `Mutex<HashMap<IpAddr, Slot>>` may contend.
   - Design: shard by IP hash (N shards), keep bounded capacity per shard/global; preserve fail-open/closed semantics explicitly.
   - Risk: fairness/capacity accounting complexity.
   - Verify: concurrency tests, saturation behavior, before/after load benchmark.

### P2 — Architecture and capability evolution (Rust-first)
7. **ARCH-001: split `app.rs`/`serve.rs` by responsibility**
   - Source idea: Actix/Xitca module separation; Rocket lifecycle clarity (not macro model).
   - Weakness: large files raise maintenance/review risk.
   - Design: extract build/router table, request lifecycle, response post-process, protocol frontends, TLS wiring.
   - Verify: no behavior change; pure refactor with full test pass.

8. **ARCH-002: runtime crate consolidation decision**
   - Weakness: `aether-runtime` legacy prototype diverges from production path.
   - Design: mark experimental/deprecated or align interfaces; one documented production runtime.

9. **Precompressed static asset negotiation (adapt)**
   - Source: Cinatra `select_precompressed_file` (`coro_http_server.hpp`).
   - Weakness: Aether static path does not currently negotiate `.br/.gz` sidecars.
   - Design: opt-in resolver for sidecar variants after safe path resolution; set `Content-Encoding` and `Vary`.
   - Verify: traversal safety, negotiation correctness, content-type/encoding headers.

---

## Progress (implemented, verified by tests; no measurements)

| Item | Status | Evidence |
|---|---|---|
| P0-1 PERF-001 dispatch handler clone | DONE | `aether/src/serve.rs` no longer clones the entry; `HandlerEntry::run(&self)` in `aether/src/handler.rs`. |
| P0-2 HTTP-001 Allow set-if-absent | DONE | `set_header_if_absent` used on the 405/OPTIONS/asterisk paths in `aether/src/serve.rs`; `http_e2e` 109 passed. |
| P1-5 PERF-004 router param clone | DONE | `router/src/trie.rs` restamps names in place and hands the buffer over with `mem::take`; `cargo test -p aether-router` 5 passed. |
| P1-4 PERF-002/003 request-id | DECIDED (keep contract) | `request_id` stays mutable; `X-Request-ID` stays canonical. Pinned by `tests/tests/request_id_contract.rs`. |
| P2-DX-001 handler arity | DONE (5-8) | `impl_handler_parts!` in `aether/src/handler.rs`; 5-arg and 8-arg tests in `tests/tests/extractors.rs` pass (23 total). |
| P0-3 ARCH-003 static files | PARTIAL | Canonical roles documented in `http/src/static_files.rs`; planner/in-memory agreement test added; `cargo test -p aether-http` 118 passed. |
| P2-DX-002 derive macros | DONE | `framework/derive` (`aether-derive`) with `FromRequestParts`/`FromRequest`; 25 extractor tests passed. |
| Rust+C byte scan | REJECTED (measured) | SSE2 vs word scan within 0.6 ns at 16-256 B while a non-inlined call costs ~0.8 ns; see `engineering-implementation/CROSS-LANGUAGE-EVALUATION.md`. || PERF-005 rate limiter sharding | DONE | 16 shards + global `max_clients`; prototype measured 3.99x at 8 threads; 58 middleware + 109 e2e tests passed. |
| DX-002 derive macros | DONE | `aether-derive` proc-macro crate; 25 extractor tests passed. |
| HTTP/2 header lowercase alloc | DONE | `http2.rs` compares forbidden field names in place; 112 unit + targeted h2 e2e passed. |
| Static-file MIME alloc | DONE | static table + `eq_ignore_ascii_case`; 119 http tests passed. |
| ARCH-001 header store split | DONE (slice) | `aether/src/header_store.rs`; 112 unit + 109 e2e passed. |
| ARCH-001 serve post-process split | DONE (slice) | `aether/src/serve/{mod,post_process}.rs`; 112 unit + 109 e2e passed. |
| NET-002 TLS shutdown audit | AUDITED (no defect) | all TLS close paths use `shutdown_within`; the one bare shutdown is a raw TcpStream. |
| R9 Tower `Service` adapter | DONE | `AetherApp::route_service(_with)`; 2 adapter tests + 112 unit passed. |
| WS-004 permessage-deflate | DONE | negotiation + bounded inflate + 101 wiring; 45 WS tests + 15 e2e passed. |
| ARCH-001 slices | DONE (partial) | `header_store.rs`, `serve/post_process.rs`, `serve/route.rs`; tests pass each slice. |
| Benchmark baseline | RECORDED | `engineering-implementation/BENCHMARKS.md` (Criterion intervals, no cross-framework run). |
| Per-function timing harness | DONE | `fn-profile` feature + `fn_profile.rs`; report table via a test or `AETHER_FN_PROFILE_SECS`; documented in `engineering-implementation/FN-PROFILE.md`. |
## Cross-language opportunities (evaluate, do not assume)

### Rust + C (candidate, narrow scope)
- **Candidate**: C-only SIMD/byte-scan micro-kernels for HTTP token/header scanning or multipart boundary scanning, behind safe Rust API.
- **Evidence context**: Aether `validation/src/simd.rs` is word-scan (not SIMD). C/C++ frameworks often use tuned native loops.
- **Use only if**: benchmark proves >10-15% hot-path gain and FFI overhead is negligible.
- **Costs/risks**: FFI unsafe boundary, ABI/build toolchain complexity, Windows/Linux parity, fuzzing required.
- **Decision now**: **RESEARCH CANDIDATE / NO IMPLEMENTATION** until Rust-only wins (P0/P1) are exhausted.

### Rust + C++ (candidate, very selective)
- **Candidate**: isolated HTTP/QUIC or compression experiment bindings; or reuse battle-tested C++ parser library only as prototype reference.
- **Not recommended now**: importing Drogon/uWS architecture/components directly. Integration and ownership mismatch is high.
- **Decision now**: **DEFER**. Prefer Rust ecosystem (hyper/h2/quinn/rustls) unless measured gap remains.

### Python (approved for tooling only)
- **Use for**: benchmark harness orchestration, report generation, codegen checks, conformance matrix tooling, fuzz corpus management.
- **Do not use for**: runtime hot path.
- **Benefit**: faster iteration; low runtime risk.

### Rejected cross-language paths
- Rewriting core request lifecycle in C/C++.
- Embedding Python in server runtime.
- Mixed-language ownership of request/response buffers across FFI boundaries.

---

## "Best combination" target architecture (Aether-specific)
- **Rust core**: HTTP parse/route/dispatch/response/state/scheduler/security.
- **Rust optional adapters**: Tower/Hyper compatibility layer at edge (not core hot path).
- **C micro-kernel (optional later)**: only for proven byte-scan hotspot behind safe API + fuzz/property tests.
- **Python tools**: benchmark/CI/reporting only.

This preserves Rust safety and keeps Aether identity while allowing selective native acceleration.

## Implementation sequence (when approved)
1. P0 Rust fixes (PERF-001, HTTP-001, ARCH-003) + tests.
2. Measure baseline/after on same machine (owner-run or controlled harness).
3. P1 request-id redesign (contract decision) + router params.
4. Re-measure.
5. Only then evaluate Rust+C micro-kernel prototype behind feature flag.

## Exit criteria for each implemented item
- Correctness: all existing relevant tests pass + new regression tests.
- Safety: no new unsafe in hot path unless justified and fuzzed.
- Performance: reproducible before/after benchmark artifacts (same config/host/load).
- Maintainability: docs updated, complexity justified.
