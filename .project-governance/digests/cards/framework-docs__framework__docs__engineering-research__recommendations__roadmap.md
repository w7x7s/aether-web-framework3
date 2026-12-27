# Priority 0 (safety/correctness-preserving, low risk)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/roadmap.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 36 line(s), sha256 `12a64c1ed259`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Recommendations / Roadmap (evidence-based, no measurements) - `framework/docs/engineering-research/recommendations/roadmap.md:1`

## Headings

- ## Priority 0 (safety/correctness-preserving, low risk)
- ## Priority 1 (performance, needs contract-safe design)
- ## Priority 2 (architecture/maintainability)
- ## Priority 3 (research/prototypes before adoption)
- ## Reject / do not copy
- ## Verification plan (when implementation is approved later)

## Key lines (verbatim)

- [decision] **PERF-005 rate-limit contention**: evaluate sharded counters or lock-free/atomic token buckets (keep bounded memory + fail-open/closed policy explicit). - `framework/docs/engineering-research/recommendations/roadmap.md:12`
- [decision] Tower/Hyper interop adapter only as optional boundary (do not replace core hot path blindly). - `framework/docs/engineering-research/recommendations/roadmap.md:21`
- [decision] Do not copy framework architectures blindly. - `framework/docs/engineering-research/recommendations/roadmap.md:26`
- [decision] Do not adopt Actix/ntex service-stack complexity without measured need. - `framework/docs/engineering-research/recommendations/roadmap.md:27`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/recommendations/roadmap.md:1`

﻿# Recommendations / Roadmap (evidence-based, no measurements) - `framework/docs/engineering-research/recommendations/roadmap.md:1`

### Priority 0 (safety/correctness-preserving, low risk) - `framework/docs/engineering-research/recommendations/roadmap.md:3`

1. **PERF-001 dispatch handler clone**: remove avoidable `HandlerEntry` clone in `aether/src/serve.rs` dispatch hot path. Verify with existing tests. - `framework/docs/engineering-research/recommendations/roadmap.md:4`

2. **HTTP-001 Allow header duplication**: only set `Allow` when absent in `serve.rs` (keep handler-set Allow precedence). Add conformance test. - `framework/docs/engineering-research/recommendations/roadmap.md:5`

3. **Single-source static file semantics**: reconcile `http/src/static_files.rs` and `aether/src/static_dir.rs` (ARCH-003) to avoid behavior drift. - `framework/docs/engineering-research/recommendations/roadmap.md:6`

4. **Naming/doc accuracy**: rename or clearly document `validation/src/simd.rs` as word-scan (DX-005); avoid SIMD capability claims. - `framework/docs/engineering-research/recommendations/roadmap.md:7`

### Priority 1 (performance, needs contract-safe design) - `framework/docs/engineering-research/recommendations/roadmap.md:9`

1. **PERF-002/003 request-id allocation/copy**: redesign `RequestContext.request_id` ownership (e.g. shared immutable id + explicit override API) so response/header/logging reuse one id without breaking middleware tests. - `framework/docs/engineering-research/recommendations/roadmap.md:10`

2. **PERF-004 router param clone**: avoid param-map clone on match by moving/borrowing params; preserve semantics. - `framework/docs/engineering-research/recommendations/roadmap.md:11`

3. **PERF-005 rate-limit contention**: evaluate sharded counters or lock-free/atomic token buckets (keep bounded memory + fail-open/closed policy explicit). - `framework/docs/engineering-research/recommendations/roadmap.md:12`

4. **Precompressed static assets**: adapt Cinatra-style `.br/.gz` sidecar selection with safe fallback (candidate; requires correctness tests). - `framework/docs/engineering-research/recommendations/roadmap.md:13`

### Priority 2 (architecture/maintainability) - `framework/docs/engineering-research/recommendations/roadmap.md:15`

1. **ARCH-001 split large files**: decompose `aether/src/app.rs` and `aether/src/serve.rs` by responsibility (routing table/build, request lifecycle, response post-process, HTTP/2/TLS wiring). - `framework/docs/engineering-research/recommendations/roadmap.md:16`

2. **ARCH-002 runtime crate decision**: mark `aether-runtime` as experimental or align with production path; avoid two divergent runtimes. - `framework/docs/engineering-research/recommendations/roadmap.md:17`

3. **Public lifecycle clarity**: document build/serve/shutdown phases explicitly (Rocket-inspired clarity, not macro model). - `framework/docs/engineering-research/recommendations/roadmap.md:18`

### Priority 3 (research/prototypes before adoption) - `framework/docs/engineering-research/recommendations/roadmap.md:20`

- Tower/Hyper interop adapter only as optional boundary (do not replace core hot path blindly). - `framework/docs/engineering-research/recommendations/roadmap.md:21`

- Borrowed extractor GAT model (Xitca-inspired) only for proven hot borrowed cases. - `framework/docs/engineering-research/recommendations/roadmap.md:22`

- HTTP/3/QUIC: only after HTTP/1/2 hot path and correctness debt is controlled. - `framework/docs/engineering-research/recommendations/roadmap.md:23`

### Reject / do not copy - `framework/docs/engineering-research/recommendations/roadmap.md:25`

- Do not copy framework architectures blindly. - `framework/docs/engineering-research/recommendations/roadmap.md:26`

- Do not adopt Actix/ntex service-stack complexity without measured need. - `framework/docs/engineering-research/recommendations/roadmap.md:27`

- Do not adopt Rocket macro-heavy model. - `framework/docs/engineering-research/recommendations/roadmap.md:28`

- Do not adopt Oat++ thread-per-connection model. - `framework/docs/engineering-research/recommendations/roadmap.md:29`

- Do not adopt uWS low-level unsafe patterns into Rust core. - `framework/docs/engineering-research/recommendations/roadmap.md:30`

- Do not claim benchmark wins without reproducible raw evidence. - `framework/docs/engineering-research/recommendations/roadmap.md:31`

## Verification plan (when implementation is approved later) - `framework/docs/engineering-research/recommendations/roadmap.md:33`

- Unit/integration/e2e tests for each changed contract. - `framework/docs/engineering-research/recommendations/roadmap.md:34`

- No-new-measurement rule was for this research phase only; future perf changes require before/after benchmarks on same machine with raw artifacts. - `framework/docs/engineering-research/recommendations/roadmap.md:35`

- For security-sensitive changes: fuzz/parser tests, malformed input tests, regression tests. - `framework/docs/engineering-research/recommendations/roadmap.md:36`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Priority 0 (safety/correctness-preserving, low risk) | 3 | 4 |
| Priority 1 (performance, needs contract-safe design) | 9 | 4 |
| Priority 2 (architecture/maintainability) | 15 | 3 |
| Priority 3 (research/prototypes before adoption) | 20 | 3 |
| Reject / do not copy | 25 | 6 |
| Verification plan (when implementation is approved later) | 33 | 3 |

per-file cap: 577 quoted decision lines

