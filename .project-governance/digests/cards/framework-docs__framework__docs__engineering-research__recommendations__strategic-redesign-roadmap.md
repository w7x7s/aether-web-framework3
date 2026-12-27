# Mission boundary (current session)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md`
- role: framework-docs / kind: markdown / status: live
- size: 10.4 KiB, 150 line(s), sha256 `cf8d2a269624`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Strategic Redesign Roadmap (Cross-Framework / Cross-Language) — Research Only - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:1`

## Headings

- ## Design principles
- ## Priority roadmap
- ### P0 — Contract-safe hot-path fixes (Rust-only, highest value / lowest risk)
- ### P1 — Performance redesigns requiring contract decisions (Rust-first)
- ### P2 — Architecture and capability evolution (Rust-first)
- ## Progress (implemented, verified by tests; no measurements)
- ## Cross-language opportunities (evaluate, do not assume)
- ### Rust + C (candidate, narrow scope)
- ### Rust + C++ (candidate, very selective)
- ### Python (approved for tooling only)
- ### Rejected cross-language paths
- ## "Best combination" target architecture (Aether-specific)
- ## Implementation sequence (when approved)
- ## Exit criteria for each implemented item

## Key lines (verbatim)

- [decision] Do not copy architectures blindly; adopt/adapt/redesign/reject by evidence. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:13`
- [decision] **Do not use for**: runtime hot path. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:121`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:1`

﻿# Strategic Redesign Roadmap (Cross-Framework / Cross-Language) — Research Only - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:1`

### Mission boundary (current session) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:3`

- This roadmap is produced under research-only constraints: no source code/config/test/benchmark changes. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:4`

- Implementation requires explicit owner direction to lift write-scope/implementation constraints. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:5`

### Evidence base - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:7`

- Aether inventory/findings: `../aether/file-inventory.md`, `../findings/findings-register.md`. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:8`

- Cross-framework comparison: `../comparisons/cross-framework-axis-comparison.md`, `../comparisons/hotpath-deep-dive-rust.md`. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:9`

- Framework notes: `../rust-frameworks/*`, `../cpp-frameworks/*`, `../c-libraries/*`. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:10`

### Design principles - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:12`

- Do not copy architectures blindly; adopt/adapt/redesign/reject by evidence. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:13`

- Preserve Aether correctness/safety contracts (RFC behavior, limits, auth/CSRF/TLS guarantees). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:14`

- Prefer small measurable wins before invasive rewrites. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:15`

- Cross-language only when net value > FFI/build/debug/portability cost. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:16`

### P0 — Contract-safe hot-path fixes (Rust-only, highest value / lowest risk) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:22`

1. **PERF-001: remove dispatch handler clone** (`aether/src/serve.rs`, `handler.rs`) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:23`

   - Source idea: common handler-service clone pattern seen in Actix; Aether can avoid it because handler state is Arc-backed. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:24`

   - Weakness: avoidable clone/refcount work per request. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:25`

   - Design: borrow handler entry through dispatch; keep panic/timeout/disconnect semantics. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:26`

   - Benefit: lower per-request overhead; no API break. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:27`

   - Risk: borrow/lifetime plumbing in async path. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:28`

   - Verify: existing e2e/router/extractor/middleware/streaming tests; add dispatch behavior regression test; later before/after benchmark. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:29`

2. **HTTP-001: Allow header set-if-absent** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:31`

   - Source idea: Axum-style guarded Allow insertion behavior (route post-processing). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:32`

   - Weakness: unconditional push may duplicate/conflict. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:33`

   - Design: case-insensitive presence check before insert on 405/OPTIONS paths. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:34`

   - Verify: new conformance test + existing 405/OPTIONS/CORS tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:35`

3. **ARCH-003: unify static-file semantics** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:37`

   - Source idea: Cinatra precompressed sidecar concept is useful, but Aether first needs one canonical path. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:38`

   - Weakness: `aether/src/static_dir.rs` (streaming) and `http/src/static_files.rs` (full-bytes) overlap and can drift. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:39`

   - Design: canonical runtime = streaming static_dir; keep http static_files as pure helpers or thin wrapper; document in-memory vs filesystem APIs. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:40`

   - Verify: range/etag/if-none-match/if-range/HEAD/traversal/content-type tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:41`

### P1 — Performance redesigns requiring contract decisions (Rust-first) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:43`

4. **PERF-002/003: request-id allocation/copy redesign** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:44`

   - Source idea: Axum-style cheap identity propagation patterns (extensions/state) but adapted to Aether contracts. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:45`

   - Weakness: mutable `String` request_id causes alloc/copy and blocks simple dedupe. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:46`

   - Design options: (A) dual-field compat model; (B) explicit override API with shared Arc id (recommended if compat acceptable). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:47`

   - Verify: middleware mutation compatibility, response/log/error-report id consistency, uniqueness tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:48`

5. **PERF-004: router params ownership** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:50`

   - Source idea: Xitca/matchit-family emphasis on low-copy matching. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:51`

   - Weakness: param map cloned on match. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:52`

   - Design: return/move accumulator; preserve precedence/backtracking. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:53`

   - Verify: router property tests, static/param/wildcard/backtrack cases. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:54`

6. **PERF-005: rate limiter contention control (only if proven)** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:56`

   - Source idea: sharded counters / stripped locks used in high-concurrency systems. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:57`

   - Weakness: global `Mutex<HashMap<IpAddr, Slot>>` may contend. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:58`

   - Design: shard by IP hash (N shards), keep bounded capacity per shard/global; preserve fail-open/closed semantics explicitly. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:59`

   - Risk: fairness/capacity accounting complexity. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:60`

   - Verify: concurrency tests, saturation behavior, before/after load benchmark. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:61`

### P2 — Architecture and capability evolution (Rust-first) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:63`

7. **ARCH-001: split `app.rs`/`serve.rs` by responsibility** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:64`

   - Source idea: Actix/Xitca module separation; Rocket lifecycle clarity (not macro model). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:65`

   - Weakness: large files raise maintenance/review risk. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:66`

   - Design: extract build/router table, request lifecycle, response post-process, protocol frontends, TLS wiring. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:67`

   - Verify: no behavior change; pure refactor with full test pass. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:68`

8. **ARCH-002: runtime crate consolidation decision** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:70`

   - Weakness: `aether-runtime` legacy prototype diverges from production path. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:71`

   - Design: mark experimental/deprecated or align interfaces; one documented production runtime. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:72`

9. **Precompressed static asset negotiation (adapt)** - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:74`

   - Source: Cinatra `select_precompressed_file` (`coro_http_server.hpp`). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:75`

   - Weakness: Aether static path does not currently negotiate `.br/.gz` sidecars. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:76`

   - Design: opt-in resolver for sidecar variants after safe path resolution; set `Content-Encoding` and `Vary`. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:77`

   - Verify: traversal safety, negotiation correctness, content-type/encoding headers. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:78`

### Rust + C (candidate, narrow scope) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:107`

- **Candidate**: C-only SIMD/byte-scan micro-kernels for HTTP token/header scanning or multipart boundary scanning, behind safe Rust API. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:108`

- **Evidence context**: Aether `validation/src/simd.rs` is word-scan (not SIMD). C/C++ frameworks often use tuned native loops. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:109`

- **Use only if**: benchmark proves >10-15% hot-path gain and FFI overhead is negligible. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:110`

- **Costs/risks**: FFI unsafe boundary, ABI/build toolchain complexity, Windows/Linux parity, fuzzing required. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:111`

- **Decision now**: **RESEARCH CANDIDATE / NO IMPLEMENTATION** until Rust-only wins (P0/P1) are exhausted. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:112`

### Rust + C++ (candidate, very selective) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:114`

- **Candidate**: isolated HTTP/QUIC or compression experiment bindings; or reuse battle-tested C++ parser library only as prototype reference. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:115`

- **Not recommended now**: importing Drogon/uWS architecture/components directly. Integration and ownership mismatch is high. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:116`

- **Decision now**: **DEFER**. Prefer Rust ecosystem (hyper/h2/quinn/rustls) unless measured gap remains. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:117`

### Python (approved for tooling only) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:119`

- **Use for**: benchmark harness orchestration, report generation, codegen checks, conformance matrix tooling, fuzz corpus management. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:120`

- **Do not use for**: runtime hot path. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:121`

- **Benefit**: faster iteration; low runtime risk. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:122`

### Rejected cross-language paths - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:124`

- Rewriting core request lifecycle in C/C++. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:125`

- Embedding Python in server runtime. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:126`

- Mixed-language ownership of request/response buffers across FFI boundaries. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:127`

### "Best combination" target architecture (Aether-specific) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:131`

- **Rust core**: HTTP parse/route/dispatch/response/state/scheduler/security. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:132`

- **Rust optional adapters**: Tower/Hyper compatibility layer at edge (not core hot path). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:133`

- **C micro-kernel (optional later)**: only for proven byte-scan hotspot behind safe API + fuzz/property tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:134`

- **Python tools**: benchmark/CI/reporting only. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:135`

This preserves Rust safety and keeps Aether identity while allowing selective native acceleration. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:137`

## Implementation sequence (when approved) - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:139`

1. P0 Rust fixes (PERF-001, HTTP-001, ARCH-003) + tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:140`

2. Measure baseline/after on same machine (owner-run or controlled harness). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:141`

3. P1 request-id redesign (contract decision) + router params. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:142`

4. Re-measure. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:143`

5. Only then evaluate Rust+C micro-kernel prototype behind feature flag. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:144`

### Exit criteria for each implemented item - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:146`

- Correctness: all existing relevant tests pass + new regression tests. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:147`

- Safety: no new unsafe in hot path unless justified and fuzzed. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:148`

- Performance: reproducible before/after benchmark artifacts (same config/host/load). - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:149`

- Maintainability: docs updated, complexity justified. - `framework/docs/engineering-research/recommendations/strategic-redesign-roadmap.md:150`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Mission boundary (current session) | 3 | 2 |
| Evidence base | 7 | 3 |
| Design principles | 12 | 4 |
| Priority roadmap | 20 | 0 |
| P0 — Contract-safe hot-path fixes (Rust-only, highest value / lowest risk) | 22 | 17 |
| P1 — Performance redesigns requiring contract decisions (Rust-first) | 43 | 16 |
| P2 — Architecture and capability evolution (Rust-first) | 63 | 13 |
| Progress (implemented, verified by tests; no measurements) | 82 | 0 |
| Cross-language opportunities (evaluate, do not assume) | 105 | 0 |
| Rust + C (candidate, narrow scope) | 107 | 5 |
| Rust + C++ (candidate, very selective) | 114 | 3 |
| Python (approved for tooling only) | 119 | 3 |
| Rejected cross-language paths | 124 | 3 |
| "Best combination" target architecture (Aether-specific) | 131 | 5 |
| Implementation sequence (when approved) | 139 | 5 |
| Exit criteria for each implemented item | 146 | 4 |

per-file cap: 577 quoted decision lines

