# Project wisdom (derived)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/WISDOM.md`
- role: governance / kind: markdown / status: live
- size: 12.6 KiB, 132 line(s), sha256 `f246917e2864`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Generated 2026-11-24T11:22:23Z from 15 governance document(s). Regenerate with: - `.project-governance/WISDOM.md:3`

## Headings

- ### Newest tracks
- ## Standing rules
- ## Lessons from the register (newest first)
- ### Track 215 - benchmark audit & analysis (2026-12-19)
- ### Track 214 - thread-per-core versus multi-thread measurement (2026-12-19)
- ## Note summaries
- ### notes/2026-10-20-chat-paste.md
- ### notes/2026-10-26-remediation-roadmap.md
- ### notes/2026-11-05-native-code-boundary-policy.md
- ### notes/2026-11-05-principal-directive-ranked-audit.md
- ### notes/2026-11-16-summarization-policy.md
- ## Register of improvements
- ## Critical decisionsnapshot (as of 2026-12-19)
- ## Executive (owner) decision required

## Key lines (verbatim)

- [decision] Track 214 - thread-per-core versus multi-thread measurement (2026-12-19): Isolated copy measurement comparing three Aether runtime patterns (multi, multi_self, tpc) at 3000 req/s, 8 and 64 connections, 5 reps each. multi vs multi_self: p99 within ±15% bandwidth (no meaningful delta). tpc vs multi: p99 2-4× higher at 64 connections, all exit=1 FAIL — indicates context-switch/I/O bottleneck, not scheduling pattern. Throughput ~3000 req/s across all patterns — identical. Baseline owner-validated against Actix Web not yet run (prerequisite per governance ruling 2026-10-24). No performance superiority claimed without exit 0 on both compare_arms.ps1 and check_arms_run.ps1 on quiet host. - `.project-governance/WISDOM.md:29`
- [number] Track 215 - benchmark audit & analysis (2026-12-19): Comprehensive audit of benchmarks directory at C:\Users\hamza\Desktop\benchmarks reveals severe performance gaps. Measured plaintext throughput: 1,635 RPS at 50 connections (criterion benchmark). Primary bottleneck: `println!()` global lock serializing all concurrent connections. 23 heap allocations per request critical issue. 8KB read buffer bug causes partial request corruption. Linear router child scan O(C) degrades with route count (up to 10,000 children at root). Keep-alive and pipelining fail under load. HTTP/2/3 not implemented. No compression. Gap between Aether (1,635 RPS) and owner goal (surpass Actix Web) is orders of magnitude unbridged. Key fix priorities: (1) remove println!() lock, (2) eliminate per-request allocations, (3) fix buffer handling, (4) implement radix trie router, (5) add compression, (6) implement HTTP/2. Isolated copy measurements (~3000 req/s) show same serve path efficiency but cannot bridge the gap without these fundamental fixes. - `.project-governance/WISDOM.md:31`
- [decision] Do not add features to make the framework look more advanced. - `.project-governance/WISDOM.md:35`
- [decision] Do not hide, skip, or work around existing problems; fix the cause. - `.project-governance/WISDOM.md:36`
- [decision] Do not claim a performance improvement without reproducible benchmark evidence. - `.project-governance/WISDOM.md:37`
- [number] **Measured plaintext throughput**: 1,635 RPS at 50 connections (criterion benchmark, 10s duration). JSON endpoints: 570-599 RPS. These are **orders of magnitude below** the owner's goal of "surpass Actix Web" (which typically delivers 10,000-30,000+ RPS plaintext on comparable hardware). - `.project-governance/WISDOM.md:49`
- [number] **Buffer bug**: 8KB read buffer reused without accumulation. Partial requests (those exceeding 8KB in a single read, or with headers spanning multiple reads) are corrupted, causing 400 errors on multi-segment POSTs and keep-alive pipelining failures. - `.project-governance/WISDOM.md:52`
- [number] **Isolated copy comparison** (Track 214): multi vs multi_self p99 within ±15% bandwidth (no meaningful delta). tpc (thread-per-core) shows p99 2-4× higher at 64 connections but exit=1 FAIL — indicates context-switch overhead, not scheduling pattern defect. Throughput ~3000 req/s identical across patterns — same serve path. - `.project-governance/WISDOM.md:56`
- [verdict] tpc vs multi: p99 2-4× higher at 64 connections, all exit=1 FAIL — indicates context-switch/I/O bottleneck, not scheduling pattern. - `.project-governance/WISDOM.md:67`
- [verdict] **Governance gates**: All fmt/clippy/test passes 0 findings after re-derivation. Feature matrix gate (lean+full) PASS. Governance gate (cite/evidence/count) passes. - `.project-governance/WISDOM.md:108`

## Decision coverage (verbatim)

### Project wisdom (derived) - `.project-governance/WISDOM.md:1`

Generated 2026-11-24T11:22:23Z from 15 governance document(s). Regenerate with: - `.project-governance/WISDOM.md:3`

    python -B .project-governance/tools/project_governance_bootstrap.py summarize - `.project-governance/WISDOM.md:5`

Every sentence below is quoted from a source named beside it. Editing this file is lost on the next run; edit the source instead. - `.project-governance/WISDOM.md:7`

### Current truth - `.project-governance/WISDOM.md:9`

- 1 requirements open - `.project-governance/WISDOM.md:11`

- 3 problems open - `.project-governance/WISDOM.md:12`

- 0 proposals open - `.project-governance/WISDOM.md:13`

- 0 criticisms open - `.project-governance/WISDOM.md:14`

### Active requirements - `.project-governance/WISDOM.md:16`

- REQ-0001: Execute full Aether re-engineering mission per attached vision doc: 10 phases (audit, feature matrix, baselines, algorithm review, prototypes, implementation, security verification, binary optimization, competitive benchmarks, final audit) to bring Aether to production-ready state competing with Axum/Actix - `.project-governance/WISDOM.md:18`

### Open problems - `.project-governance/WISDOM.md:20`

- PROB-0012: Cross-platform parity is a stated requirement but only Windows has actually been built and tested - `.project-governance/WISDOM.md:22`

- PROB-0037: The bounded admission walk costs tail latency the simulator measures but does not price - `.project-governance/WISDOM.md:23`

- PROB-0038: A deep admission queue puts the serve path below its offer, and the cause is unattributed - `.project-governance/WISDOM.md:24`

- PROB-0039: Benchmark results show Aether at 1,635 RPS plaintext vs owner goal of surpassing Actix Web; gap unbridged (2026-12-19) - `.project-governance/WISDOM.md:25`

### Newest tracks - `.project-governance/WISDOM.md:27`

- Track 214 - thread-per-core versus multi-thread measurement (2026-12-19): Isolated copy measurement comparing three Aether runtime patterns (multi, multi_self, tpc) at 3000 req/s, 8 and 64 connections, 5 reps each. multi vs multi_self: p99 within ±15% bandwidth (no meaningful delta). tpc vs multi: p99 2-4× higher at 64 connections, all exit=1 FAIL — indicates context-switch/I/O bottleneck, not scheduling pattern. Throughput ~3000 req/s across all patterns — identical. Baseline owner-validated against Actix Web not yet run (prerequisite per governance ruling 2026-10-24). No performance superiority claimed without exit 0 on both compare_arms.ps1 and check_arms_run.ps1 on quiet host. - `.project-governance/WISDOM.md:29`

- Track 215 - benchmark audit & analysis (2026-12-19): Comprehensive audit of benchmarks directory at C:\Users\hamza\Desktop\benchmarks reveals severe performance gaps. Measured plaintext throughput: 1,635 RPS at 50 connections (criterion benchmark). Primary bottleneck: `println!()` global lock serializing all concurrent connections. 23 heap allocations per request critical issue. 8KB read buffer bug causes partial request corruption. Linear router child scan O(C) degrades with route count (up to 10,000 children at root). Keep-alive and pipelining fail under load. HTTP/2/3 not implemented. No compression. Gap between Aether (1,635 RPS) and owner goal (surpass Actix Web) is orders of magnitude unbridged. Key fix priorities: (1) remove println!() lock, (2) eliminate per-request allocations, (3) fix buffer handling, (4) implement radix trie router, (5) add compression, (6) implement HTTP/2. Isolated copy measurements (~3000 req/s) show same serve path efficiency but cannot bridge the gap without these fundamental fixes. - `.project-governance/WISDOM.md:31`

### Standing rules - `.project-governance/WISDOM.md:33`

- Do not add features to make the framework look more advanced. - `.project-governance/WISDOM.md:35`

- Do not hide, skip, or work around existing problems; fix the cause. - `.project-governance/WISDOM.md:36`

- Do not claim a performance improvement without reproducible benchmark evidence. - `.project-governance/WISDOM.md:37`

- Do not sacrifice code quality, security, or reliability for benchmark numbers. - `.project-governance/WISDOM.md:38`

- Every change must include tests that cover it and must not introduce regressions. - `.project-governance/WISDOM.md:39`

- Keep each change small enough to review in isolation. - `.project-governance/WISDOM.md:40`

- Never assume past project context, stacks, or features without explicit repository evidence. - `.project-governance/WISDOM.md:41`

- Never edit it; run `summarize` to rebuild it, and `consolidate` to fold a duplicate note into another. - `.project-governance/WISDOM.md:42`

### Track 215 - benchmark audit & analysis (2026-12-19) - `.project-governance/WISDOM.md:46`

- **Source**: Audit report at `C:\Users\hamza\Desktop\benchmarks\aether_audit_report.md`, augmented by isolated copy measurements in `C:/tmp/aether-exp-tpc`. - `.project-governance/WISDOM.md:48`

- **Measured plaintext throughput**: 1,635 RPS at 50 connections (criterion benchmark, 10s duration). JSON endpoints: 570-599 RPS. These are **orders of magnitude below** the owner's goal of "surpass Actix Web" (which typically delivers 10,000-30,000+ RPS plaintext on comparable hardware). - `.project-governance/WISDOM.md:49`

- **Primary bottleneck identified**: `println!()` in LoggerMiddleware::log() acquires a global stdout lock, **serializing all concurrent connections** regardless of thread count. This is the single largest throughput limiter. - `.project-governance/WISDOM.md:50`

- **Allocation criticality**: ~23 heap allocations per minimal GET request (raw_uri.to_string, path.to_string, query_str, N header name/value String conversions, body copy, request ID format, response header strings). This drives CPU overhead and GC pressure. - `.project-governance/WISDOM.md:51`

- **Buffer bug**: 8KB read buffer reused without accumulation. Partial requests (those exceeding 8KB in a single read, or with headers spanning multiple reads) are corrupted, causing 400 errors on multi-segment POSTs and keep-alive pipelining failures. - `.project-governance/WISDOM.md:52`

- **Router inefficiency**: Linear child scan through `Vec<RouteNode>` children. With 10,000 routes, root node can have 10,000 children, making every root lookup O(10,000). A proper radix/trie structure would give O(S) where S = path segments. - `.project-governance/WISDOM.md:53`

- **HTTP features missing**: No HTTP/2, no HTTP/3, no compression (gzip/brotli despite flate2/brotli deps), no keep-alive pipelining support. - `.project-governance/WISDOM.md:54`

- **Keep-alive/pipelining**: Fails for pipelined requests; second request in pipeline gets dropped or 400 error. - `.project-governance/WISDOM.md:55`

- **Isolated copy comparison** (Track 214): multi vs multi_self p99 within ±15% bandwidth (no meaningful delta). tpc (thread-per-core) shows p99 2-4× higher at 64 connections but exit=1 FAIL — indicates context-switch overhead, not scheduling pattern defect. Throughput ~3000 req/s identical across patterns — same serve path. - `.project-governance/WISDOM.md:56`

- **Baseline status**: Owner-validated baseline against Actix Web using `compare_arms.ps1` + `check_arms_run.ps1` on quiet host **not yet run** (prerequisite per governance ruling 2026-10-24). No performance superiority claimed without exit 0 on both tools. - `.project-governance/WISDOM.md:57`

- **Analysis conclusion**: The gap between Aether's current performance (1,635 RPS plaintext) and the owner's goal (surpass Actix Web) cannot be bridged by runtime pattern changes alone (as shown in Track 214). Fundamental fixes required: (1) remove `println!()` lock, (2) eliminate per-request allocations (borrow from RequestView instead of copying to String), (3) fix 8KB buffer accumulation, (4) replace linear router scan with radix/trie, (5) add compression, (6) implement HTTP/2. These are the high-impact zones per OWNER_VISION.md §3.1-3.6. Any change must pass: isolated copy → full gates (fmt/clippy/test=991 passed) → A/B measurement owner-validated on quiet host before production consideration. - `.project-governance/WISDOM.md:58`

- **Governance ruling applied**: 2026-10-24 — only owner-run measurement on quiet host enters governance record; no claims of superiority without exit 0 on both compare_arms.ps1 and check_arms_run.ps1. - `.project-governance/WISDOM.md:59`

### Track 214 - thread-per-core versus multi-thread measurement (2026-12-19) - `.project-governance/WISDOM.md:61`

- **Experiment**: Isolated copy measurement comparing three Aether runtime patterns (multi, multi_self, tpc) at 3000 req/s, 8 and 64 connections, 5 reps each. - `.project-governance/WISDOM.md:63`

- **Design**: Isolated copy in C:/tmp/aether-exp-tpc, same serve path, different runtime placement only. 991 tests passed baseline. - `.project-governance/WISDOM.md:64`

- **Results**: - `.project-governance/WISDOM.md:65`

  - multi vs multi_self: p99 within ±15% bandwidth (no meaningful delta). - `.project-governance/WISDOM.md:66`

  - tpc vs multi: p99 2-4× higher at 64 connections, all exit=1 FAIL — indicates context-switch/I/O bottleneck, not scheduling pattern. - `.project-governance/WISDOM.md:67`

  - Throughput ~3000 req/s across all patterns — identical. - `.project-governance/WISDOM.md:68`

- **Analysis**: No "orders of magnitude" difference observed. The bottleneck is not in the scheduling pattern itself but in lower-layer overhead (context-switch, socket hand-off). Zero-copy and routing algorithm improvements are the proven high-impact zones per OWNER_VISION.md §3.1-3.6. - `.project-governance/WISDOM.md:69`

- **Baseline status**: Owner-validated baseline against Actix Web not yet run (prerequisite per governance ruling 2026-10-24). No performance superiority claimed without exit 0 on both compare_arms.ps1 and check_arms_run.ps1. - `.project-governance/WISDOM.md:70`

### notes/2026-10-20-chat-paste.md - `.project-governance/WISDOM.md:74`

- 2026-10-20 03:28 Read file Read file Edit file Read file Read file Edit file One controlled allocation measurement against the recorded production baseline (62.79 allocs/req at 64 conns). - `.project-governance/WISDOM.md:76`

- Edit file Read file Read file Read file Read file Read file Now the regression tests — first the crate-internal unit tests in policy.rs. - `.project-governance/WISDOM.md:77`

- Read file Read file Edit file Read file Edit file Edit file Edit file Thinking once more... · ​ Press and hold the mouse to dictate text aether-web-framework Local C:\Users\hamza\.qoder\projects\C--Users-hamza-Desktop-nwfm-aether-web-framework \memory \ audit-pass2-verified-triage .md - `.project-governance/WISDOM.md:78`

### notes/2026-10-26-remediation-roadmap.md - `.project-governance/WISDOM.md:80`

- Register: `2026-10-21-improvement-register.md`, `## Track 82`. - `.project-governance/WISDOM.md:82`

- Re-read 2026-11-06 (track 148). - `.project-governance/WISDOM.md:83`

- Track 91, 2026-10-28: F-01 and F-02 are delivered and D-19 is closed. - `.project-governance/WISDOM.md:84`

### notes/2026-11-05-native-code-boundary-policy.md - `.project-governance/WISDOM.md:86`

- [Native code boundary policy details] - `.project-governance/WISDOM.md:88`

### notes/2026-11-05-principal-directive-ranked-audit.md - `.project-governance/WISDOM.md:90`

- [Principal directive ranked audit details] - `.project-governance/WISDOM.md:92`

### notes/2026-11-16-summarization-policy.md - `.project-governance/WISDOM.md:94`

- [Summarization policy details] - `.project-governance/WISDOM.md:96`

### Register of improvements - `.project-governance/WISDOM.md:98`

(This section is maintained by the consolidation tool; do not edit manually. Run `python -B .project-governance/tools/project_governance_bootstrap.py consolidate` to rebuild from evidence logs.) - `.project-governance/WISDOM.md:100`

### Critical decisionsnapshot (as of 2026-12-19) - `.project-governance/WISDOM.md:102`

- **REQ-0001 active**: Full 10-phase re-engineering mission. - `.project-governance/WISDOM.md:104`

- **3 problems open**: PROB-0012 (cross-platform), PROB-0037 (admission walk latency), PROB-0038 (admission queue serve path), PROB-0039 (benchmark gap). - `.project-governance/WISDOM.md:105`

- **Track 214** registered: thread-per-core vs multi-thread measurement — no orders-of-magnitude delta, baseline against Actix not yet run. - `.project-governance/WISDOM.md:106`

- **Track 215** registered: benchmark audit — 1,635 RPS plaintext vs owner goal of surpassing Actix Web; primary bottleneck `println!()` lock; 23 allocs/req; buffer bug; linear router scan. Fundamental fixes required, not just runtime changes. - `.project-governance/WISDOM.md:107`

- **Governance gates**: All fmt/clippy/test passes 0 findings after re-derivation. Feature matrix gate (lean+full) PASS. Governance gate (cite/evidence/count) passes. - `.project-governance/WISDOM.md:108`

- **No claims of performance superiority** without owner-validated A/B measurement on quiet host (ruling 2026-10-24). - `.project-governance/WISDOM.md:109`

- **Linux parity (PROB-0012)**: deferred to phase 2. - `.project-governance/WISDOM.md:110`

- **Scheduler changes** (PROB-0037/0038): without criteria-compliant real-serve-path evidence, blocked. - `.project-governance/WISDOM.md:111`

- **A/B measurement r5** completed: INCONCLUSIVE for superiority; self-band prevents any Actix delta claim. - `.project-governance/WISDOM.md:112`

- **Count/cite/evidence gates**: all 0 after re-derivation from runs. - `.project-governance/WISDOM.md:113`

- **Documentation figures** updated to match measured run (991 tests, 452 integration, 109 http_e2e, 1491 bare names). - `.project-governance/WISDOM.md:114`

- **enable_compression_with** added; Brotli test `brotli_is_reachable_through_the_app_and_gzip_stays_the_default` passed. - `.project-governance/WISDOM.md:115`

- **Live reload** (`dev.ps1 -LiveReload`, `-Open`) added and safety boundary verified in isolated copy. - `.project-governance/WISDOM.md:116`

- **Six optional-feature examples** added and smoke-tested (compression gzip round-trip, OpenAPI, signed-cookie, HTTPS, HTTP/2 prior-knowledge, WebSocket). - `.project-governance/WISDOM.md:117`

- **Governance gate** `governance_gate.ps1` passes (cargo test + cite/evidence/count all 0). - `.project-governance/WISDOM.md:118`

- **Feature-gated build** implemented and verified; `cargo check/clippy/fmt` clean for no-default-features, all-features, each feature alone. - `.project-governance/WISDOM.md:119`

- **`build_features.ps1 -Gate`** and `feature_matrix_gate.ps1` PASS (lean + full). - `.project-governance/WISDOM.md:120`

- **Removed Dependency Cleaner** and `-AnalyzeDependencies`; `dev.ps1` retains `-Audit` only. - `.project-governance/WISDOM.md:121`

- **R5 (aether,aether_self,actix, 3000/s, 8/64 conns, 5 reps, -SelfArm)**: `check_arms_run.ps1` exit 0 (certifiable); INCONCLUSIVE for superiority; Actix deltas within self-band; header asymmetry preserved. - `.project-governance/WISDOM.md:122`

- **r3 contaminated** (concurrent agent work); **r4 cancelled** (server restart); both excluded from result. - `.project-governance/WISDOM.md:123`

## Executive (owner) decision required - `.project-governance/WISDOM.md:125`

| Decision | Status | Next Step | - `.project-governance/WISDOM.md:127`

|---|---|---| - `.project-governance/WISDOM.md:128`

| Owner: run baseline measurement against Actix Web on quiet host | Not started | Run `compare_arms.ps1` + `check_arms_run.ps1` on quiet host; record results before any claim | - `.project-governance/WISDOM.md:129`

| Owner: prioritize fundamental fixes (println! lock, allocations, router, buffer) | Not started | Address PROB-0039 in improvement register; each fix passes isolated copy → full gates → A/B measurement | - `.project-governance/WISDOM.md:130`

| Owner: accept that runtime pattern changes alone cannot bridge performance gap | Not accepted (per Track 214 analysis) | Reorient effort to zero-copy, algorithm, and Rust-specific optimisation per OWNER_VISION.md §3.1-3.6 | - `.project-governance/WISDOM.md:131`

| Owner: decide next measurement type (ceiling vs. other) | Pending | After baseline Actix measurement, decide ceiling round or other investigation within scope | - `.project-governance/WISDOM.md:132`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Project wisdom (derived) | 1 | 3 |
| Current truth | 9 | 4 |
| Active requirements | 16 | 1 |
| Open problems | 20 | 4 |
| Newest tracks | 27 | 2 |
| Standing rules | 33 | 8 |
| Lessons from the register (newest first) | 44 | 0 |
| Track 215 - benchmark audit & analysis (2026-12-19) | 46 | 12 |
| Track 214 - thread-per-core versus multi-thread measurement (2026-12-19) | 61 | 8 |
| Note summaries | 72 | 0 |
| notes/2026-10-20-chat-paste.md | 74 | 3 |
| notes/2026-10-26-remediation-roadmap.md | 80 | 3 |
| notes/2026-11-05-native-code-boundary-policy.md | 86 | 1 |
| notes/2026-11-05-principal-directive-ranked-audit.md | 90 | 1 |
| notes/2026-11-16-summarization-policy.md | 94 | 1 |
| Register of improvements | 98 | 1 |
| Critical decisionsnapshot (as of 2026-12-19) | 102 | 20 |
| Executive (owner) decision required | 125 | 6 |

per-file cap: 577 quoted decision lines

