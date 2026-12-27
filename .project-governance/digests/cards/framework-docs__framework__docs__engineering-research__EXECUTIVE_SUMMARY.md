# Status

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.8 KiB, 43 line(s), sha256 `521222034ff9`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Executive Summary (Source Study, No Measurements) - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:1`

## Headings

- ## Status
- ## Confirmed strengths (evidence)
- ## Main risks / improvement candidates
- ## Reference frameworks (evidence-based)
- ## Final recommendation posture
- ## Deliverables

## Key lines (verbatim)

- [decision] Do not copy external architectures blindly; adapt only proven patterns after tests/bench plan. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:36`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:1`

﻿# Executive Summary (Source Study, No Measurements) - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:1`

### Status - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:3`

- Research-only study completed as a documented pass. No code/config/test/benchmark changes. **No benchmarks run** (explicit constraint). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:4`

- Evidence base: direct source reads from Aether workspace and local reference repos (`C:\Users\hamza\.cargo\registry\...` and `C:\tmp\*`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:5`

- Aether coverage: **191/191 deep** (`aether/file-inventory.md`), including `http2.rs`/`tls.rs` tail audit. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:6`

### Confirmed strengths (evidence) - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:8`

- Explicit custom runtime/serving path over Tokio (`aether/src/{app,serve,transport}.rs`) with protocol-aware handling. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:9`

- Strict HTTP/1 parsing and limits (`http/src/parser.rs`, `http/src/limits.rs`, smuggling checks). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:10`

- Split extractor model (`FromRequestParts`/`FromRequest`) enforces body-consumption boundary (`aether/src/extract.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:11`

- Security posture: host validation, trusted forwarded handling, CORS hardening, bearer/JWT/CSRF/signed-cookie/CSP primitives, TLS config/reload/revocation checks (`middleware/*`, `security/*`, `aether/src/tls.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:12`

- Bounded WebSocket driver with timeouts/close handling (`websocket/src/connection.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:13`

- Deterministic scheduler engine/simulator with explicit clock model (`scheduler/*`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:14`

### Main risks / improvement candidates - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:16`

- **PERF-001**: avoidable handler clone in dispatch (`aether/src/serve.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:17`

- **PERF-002/003**: request-id alloc/copy per request; blocked by mutable `RequestContext.request_id` contract. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:18`

- **PERF-004**: router param clone on match (`router/src/trie.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:19`

- **HTTP-001**: unconditional Allow header push can duplicate. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:20`

- **PERF-005 (HYPOTHESIS)**: rate limiter global mutex contention under load. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:21`

- **ARCH-001**: large `app.rs`/`serve.rs`. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:22`

- **ARCH-003**: duplicate static-file implementations (`aether/src/static_dir.rs` vs `http/src/static_files.rs`). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:23`

- **TEST-001**: fuzz is outcome-guided, not coverage-guided. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:24`

- **BENCH-001**: existing benchmark evidence is narrow/synthetic; no new measurements. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:25`

### Reference frameworks (evidence-based) - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:27`

- Rust: Axum, Actix-web, ntex, Xitca-web, Rocket, Hyper/Tokio/Tower. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:28`

- C/C++: Drogon, Cinatra, Oat++, uWebSockets, facil.io. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:29`

- facil.io treated as **separate lines**: 0.7.x vs CSTL/0.8.x (not conflated). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:30`

### Final recommendation posture - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:32`

- Keep Aether's explicit runtime and safety boundaries. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:33`

- Apply small contract-safe fixes first (clone/Allow/duplication/docs naming). - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:34`

- Redesign request-id ownership before claiming allocation wins. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:35`

- Do not copy external architectures blindly; adapt only proven patterns after tests/bench plan. - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:36`

### Deliverables - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:38`

- Inventory/progress: `aether/file-inventory.md`, `RESEARCH_PROGRESS.md` - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:39`

- Findings: `findings/findings-register.md`, `benchmarks/benchmark-audit.md` - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:40`

- Comparisons: `comparisons/cross-framework-axis-comparison.md`, `rust-frameworks/*`, `cpp-frameworks/*`, `c-libraries/*` - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:41`

- Roadmap: `recommendations/roadmap.md` - `framework/docs/engineering-research/EXECUTIVE_SUMMARY.md:42`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Status | 3 | 3 |
| Confirmed strengths (evidence) | 8 | 6 |
| Main risks / improvement candidates | 16 | 9 |
| Reference frameworks (evidence-based) | 27 | 3 |
| Final recommendation posture | 32 | 4 |
| Deliverables | 38 | 4 |

per-file cap: 577 quoted decision lines

