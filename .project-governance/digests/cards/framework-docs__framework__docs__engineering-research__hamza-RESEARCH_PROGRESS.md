# hamza-RESEARCH_PROGRESS — Checkpoint Tracking

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md`
- role: framework-docs / kind: markdown / status: live
- size: 8.5 KiB, 145 line(s), sha256 `b0d1084e96e2`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Mission:** Aether engineering research (read-only, documentation only) **Last updated:** 2026-12-19 - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:3`

## Headings

- # hamza-RESEARCH_PROGRESS — Checkpoint Tracking
- ## Mission constraints (active)
- ## Phase status (final)
- ## Inspected (this project)
- ### Governance
- ### Aether manifests
- ### Aether source deep-read
- ## Reference projects inspected
- ## Findings register (final)
- ## Recommendations (final)
- ## Benchmark status
- ## Last completed research checkpoint
- ## Next recommended action
- ## Documentation tree (45 files)

## Key lines (verbatim)

- [decision] 2026-12-19: All 47 hamza-*.md documentation files complete across 8 categories plus hamza-common-architectures-across-frameworks.md and hamza-strategic-redesign-roadmap.md (strategic redesign plan with cross-language policy, 21 proposals across 6 phases, evaluation framework, and verification requirements). - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:118`
- [decision] Present findings to owner for review. Owner must approve before any implementation: - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:122`
- [decision] hamza-strategic-redesign-roadmap.md (strategic redesign plan: cross-language policy, 21 proposals across 6 phases, evaluation framework, verification requirements) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:145`

## Decision coverage (verbatim)

### hamza-RESEARCH_PROGRESS — Checkpoint Tracking - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:1`

**Author:** hamza awad
**Mission:** Aether engineering research (read-only, documentation only)
**Last updated:** 2026-12-19 - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:3`

## Mission constraints (active) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:7`

- Research/analysis only. No implementation. - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:9`

- Only allowed writes: `framework/docs/engineering-research/**`. - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:10`

- No source/config/test/benchmark/git-history changes. - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:11`

### Governance - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:28`

- AGENTS.md, `.project-governance/SYSTEM_PROMPT.md`, OWNER_VISION.md, OWNER_PROFILE.md, WORKING_CONTEXT.md, WISDOM.md, notes/skills-recurring.md, CHECKLISTS.md - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:29`

### Aether manifests - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:31`

- `framework/Cargo.toml`, `aether/Cargo.toml`, `http/Cargo.toml` - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:32`

### Aether source deep-read - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:34`

- `aether/src/lib.rs` — public surface, RequestParts, HeaderStore, RequestContext, IntoResponse/IntoResponseError - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:35`

- `aether/src/app.rs` — AetherApp, request-id generation, INTERNED_FIELD_NAMES, middleware entry, chain wrapping - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:36`

- `aether/src/serve.rs` — ServiceCore, serve(), dispatch(), PeerWatch, ReadAheadWatch, post_process(), OwnedRoute - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:37`

- `aether/src/transport.rs` — Stream enum, establish(), classify(), Greeting, peek-based classifier - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:38`

- `aether/src/handler.rs` — Handler trait, HandlerEntry Sync/Async, arity up to 4 args - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:39`

- `aether/src/scheduling.rs` — SchedulingLayer, AdmissionGuard, QueueToken, run_slices(), memory budget - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:40`

- `aether/src/body_pump.rs` — Http1Body pump, one-slot lane backpressure, re-pricing - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:41`

- `aether/src/request_body.rs` — RequestBody, BodyWriter, Lane (one-slot), BodyError - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:42`

- `aether/src/config.rs` — AetherConfig, env loading, defaults - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:43`

- `http/src/parser.rs` — httparse-based RequestView, ChunkedBodyDecoder, CL/TE smuggling guards - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:44`

- `http/src/response.rs` — Response, BodyStream, write_http1_to, canonical_reason, thread-local date cache - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:45`

- `http/src/limits.rs` — ServerLimits defaults, wire budget - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:46`

### Findings register (final) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:66`

| ID | Title | Subsystem | Severity | Evidence | Status | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:68`

|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:69`

| ARCH-001 | Large app/serve files | architecture | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:70`

| ARCH-002 | Runtime crate legacy prototype | architecture | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:71`

| PERF-001 | Handler clone in dispatch | request-lifecycle | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:72`

| PERF-002 | Request-id alloc/copy per request | request-lifecycle | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:73`

| PERF-003 | Request-id dedupe blocked | request-lifecycle | Low | HYPOTHESIS | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:74`

| PERF-004 | Router params clone on match | routing | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:75`

| HTTP-001 | Allow header duplication | networking-and-http | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:76`

| HTTP-002 | Streamed one-slot lane | networking-and-http | — | VERIFIED | Confirmed (strength) | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:77`

| MEM-001 | Extension pricing best-effort | memory-management | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:78`

| CONC-001 | Scheduler gain unproven | concurrency-and-scheduling | Medium | HYPOTHESIS | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:79`

| CONC-002 | Mutex<SchedulerEngine> single lock | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:80`

| CONC-003 | No worker-local state sharding | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:81`

| CONC-004 | Handler inline blocks keep-alive | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:82`

| ROUTER-001 | Uncompressed segment trie | routing | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:83`

| ROUTER-002 | Router params clone (dup of PERF-004) | routing | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:84`

| WS-001 | WebSocket upgrade sentinel | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:85`

| WS-002 | WsHandlerFn returns () | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:86`

| WS-003 | Separate ws_handlers map | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:87`

| DX-001 | Handler arity limited to 4 | middleware | High | VERIFIED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:88`

| DX-002 | No derive macros for extractors | middleware | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:89`

| DX-003 | Middleware type-erased Arc<dyn Fn> | middleware | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:90`

| SEC-001 | Parser smuggling resistance | networking-and-http | — | VERIFIED | Confirmed (strength) | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:91`

| NET-001 | classify() 25ms sleep | networking-and-http | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:92`

**Strength findings confirmed:** SEC-001, HTTP-002 - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:94`

### Recommendations (final) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:96`

**16 recommendations across 5 phases:** - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:98`

- **Phase 1 (DX):** R-DX-001 (Handler arity macros), R-DX-002 (derive macros), R-DX-003 (unify ws_handlers) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:100`

- **Phase 2 (Perf/Concurrency):** R-PERF-001 (zero-copy params), R-PERF-002 (lazy request-id), R-CONC-001 (shard scheduler), R-CONC-002 (worker-local state), R-CONC-003 (spawn slow handlers) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:101`

- **Phase 3 (Memory/HTTP):** R-MEM-001 (mandatory heap declaration), R-HTTP-001 (Allow dedupe), R-MEM-002 (Vec doubling audit) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:102`

- **Phase 4 (Architecture):** R-ARCH-001 (split app/serve files), R-ARCH-002 (runtime/ crate fate) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:103`

- **Phase 5 (WS/Networking):** R-WS-001 (remove sentinel), R-NET-001 (readiness classify), R-NET-002 (TLS shutdown audit) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:104`

**Top priority:** R-HTTP-001, R-PERF-002, R-MEM-002, R-ARCH-001, R-NET-002 (quick wins, low risk) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:106`

### Benchmark status - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:108`

**No benchmarks have been run.** All performance claims are INFERRED/HYPOTHESIS. - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:110`

- `hamza-benchmarks-benchmark-audit.md` — confirms no benchmark infrastructure exists - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:112`

- `hamza-benchmarks-benchmark-proposals.md` — 12 proposed benchmarks (BP-001 to BP-012) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:113`

- `hamza-benchmarks-benchmark-results.md` — empty placeholder awaiting execution - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:114`

### Last completed research checkpoint - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:116`

2026-12-19: All 47 hamza-*.md documentation files complete across 8 categories plus hamza-common-architectures-across-frameworks.md and hamza-strategic-redesign-roadmap.md (strategic redesign plan with cross-language policy, 21 proposals across 6 phases, evaluation framework, and verification requirements). - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:118`

### Next recommended action - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:120`

Present findings to owner for review. Owner must approve before any implementation: - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:122`

- R-MEM-001 (breaking API change to `insert_extension_sized`) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:123`

- R-ARCH-002 (remove vs complete runtime/) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:124`

- R-DX-001 / R-DX-002 (public API changes) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:125`

- R-CONC-001 / R-CONC-002 (architecture changes, require benchmark validation first) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:126`

### Documentation tree (45 files) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:128`

Root: `framework/docs/engineering-research/` - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:130`

- hamza-README.md - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:132`

- hamza-RESEARCH_INDEX.md - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:133`

- hamza-RESEARCH_PROGRESS.md - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:134`

- hamza-EXECUTIVE_SUMMARY.md - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:135`

- hamza-aether-*.md (9 subsystem docs) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:136`

- hamza-rust-frameworks-*.md (6 framework docs) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:137`

- hamza-cpp-frameworks-*.md (4 framework docs) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:138`

- hamza-c-libraries-*.md (3 library docs) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:139`

- hamza-comparisons-*.md (8 comparison docs) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:140`

- hamza-findings-*.md (4 docs: register, confirmed, potential, cross-framework) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:141`

- hamza-recommendations-*.md (4 docs: roadmap, alternatives, prioritization, validation) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:142`

- hamza-benchmarks-*.md (3 docs: audit, proposals, results) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:143`

- hamza-common-architectures-across-frameworks.md (universal abstractions present in every framework) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:144`

- hamza-strategic-redesign-roadmap.md (strategic redesign plan: cross-language policy, 21 proposals across 6 phases, evaluation framework, verification requirements) - `framework/docs/engineering-research/hamza-RESEARCH_PROGRESS.md:145`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-RESEARCH_PROGRESS — Checkpoint Tracking | 1 | 3 |
| Mission constraints (active) | 7 | 3 |
| Phase status (final) | 13 | 0 |
| Inspected (this project) | 26 | 0 |
| Governance | 28 | 1 |
| Aether manifests | 31 | 1 |
| Aether source deep-read | 34 | 12 |
| Reference projects inspected | 48 | 0 |
| Findings register (final) | 66 | 26 |
| Recommendations (final) | 96 | 7 |
| Benchmark status | 108 | 4 |
| Last completed research checkpoint | 116 | 1 |
| Next recommended action | 120 | 5 |
| Documentation tree (45 files) | 128 | 15 |

per-file cap: 577 quoted decision lines

