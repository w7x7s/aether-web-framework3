# hamza-recommendations-prioritization — Prioritization

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-recommendations-prioritization.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.0 KiB, 102 line(s), sha256 `5ff0bc731eaf`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS (prioritization, not measurements) **Source:** hamza-findings-*, hamza-recommendations-improvement-roadmap.md - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:3`

## Headings

- # hamza-recommendations-prioritization — Prioritization
- ## Scoring method
- ## Scored recommendations
- ## Recommended execution order
- ### Immediate (this sprint, no benchmark needed)
- ### Short term (next sprint, benchmark before acting)
- ### Medium term (requires benchmark validation)
- ### Long term (high effort, validate first)
- ## Dependencies
- ## Quick wins (low effort, high impact)
- ## Items requiring benchmark before implementation
- ## Items requiring user/owner decision

## Decision coverage (verbatim)

### hamza-recommendations-prioritization — Prioritization - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (prioritization, not measurements)
**Source:** hamza-findings-*, hamza-recommendations-improvement-roadmap.md - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:3`

### Scoring method - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:8`

- **Impact** (user-visible benefit: DX, perf, correctness, maintainability) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:11`

- **Effort** (implementation complexity, inverse — lower effort = higher score) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:12`

- **Risk** (likelihood of regression or breaking change, inverse — lower risk = higher score) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:13`

- **Validation cost** (benchmarking needed before acting, inverse — lower = higher score) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:14`

Higher score = higher priority. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:18`

### Scored recommendations - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:22`

| ID | Impact (1-5) | Effort (1-5) | Risk (1-5) | ValCost (1-5) | Score | Tier | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:24`

|---|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:25`

| R-DX-001 | 5 | 3 | 2 | 3 | 5×3×4/3 = 20.0 | P0 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:26`

| R-PERF-001 | 4 | 3 | 2 | 4 | 4×3×4/4 = 12.0 | P0 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:27`

| R-PERF-002 | 3 | 2 | 2 | 2 | 3×4×4/2 = 24.0 | P0 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:28`

| R-HTTP-001 | 2 | 2 | 2 | 1 | 2×4×4/1 = 32.0 | P0 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:29`

| R-MEM-001 | 4 | 2 | 4 | 2 | 4×4×2/2 = 16.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:30`

| R-ARCH-001 | 3 | 3 | 1 | 1 | 3×3×5/1 = 45.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:31`

| R-ARCH-002 | 2 | 2 | 4 | 1 | 2×4×2/1 = 16.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:32`

| R-MEM-002 | 2 | 2 | 2 | 1 | 2×4×4/1 = 32.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:33`

| R-DX-002 | 4 | 3 | 2 | 3 | 4×3×4/3 = 16.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:34`

| R-DX-003 | 2 | 3 | 4 | 4 | 2×3×2/4 = 3.0 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:35`

| R-CONC-001 | 4 | 5 | 4 | 5 | 4×1×2/5 = 1.6 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:36`

| R-CONC-002 | 4 | 5 | 4 | 5 | 4×1×2/5 = 1.6 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:37`

| R-CONC-003 | 3 | 3 | 2 | 3 | 3×3×4/3 = 12.0 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:38`

| R-WS-001 | 2 | 3 | 2 | 2 | 2×3×4/2 = 12.0 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:39`

| R-NET-001 | 2 | 3 | 2 | 3 | 2×3×4/2 = 12.0 | P2 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:40`

| R-NET-002 | 3 | 2 | 2 | 1 | 3×4×4/1 = 48.0 | P1 | - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:41`

**Tier P0:** Do first — high impact, low effort, low risk
**Tier P1:** Do next — medium impact, low-medium effort
**Tier P2:** Defer — requires benchmark validation or high effort - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:43`

### Immediate (this sprint, no benchmark needed) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:49`

1. **R-HTTP-001** — Replace-not-push for Allow header (score 32.0). Correctness fix, trivial effort, no risk. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:51`

2. **R-PERF-002** — Lazy request-id formatting (score 24.0). Easy allocation win, trivial effort. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:52`

3. **R-MEM-002** — Audit ChunkedBodyDecoder Vec doubling (score 32.0). Measurement only, no code change needed yet. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:53`

4. **R-ARCH-001** — Split app.rs / serve.rs (score 45.0). Pure reorganization, no behavior change. High effort but zero risk. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:54`

5. **R-NET-002** — Audit TLS shutdown drop paths (score 48.0). Code review only, confirms existing safety. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:55`

### Short term (next sprint, benchmark before acting) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:57`

6. **R-DX-001** — Macro-generated Handler impls (score 20.0). High DX value, low risk. Compile-time check needed. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:59`

7. **R-MEM-001** — Mandatory heap declaration (score 16.0). Memory correctness, but breaking change to `insert_extension_sized`. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:60`

8. **R-ARCH-002** — Decide runtime/ crate fate (score 16.0). Grep to confirm unused, then remove or complete. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:61`

9. **R-DX-002** — Derive macros for extractors (score 16.0). DX improvement, medium effort. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:62`

### Medium term (requires benchmark validation) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:64`

10. **R-PERF-001** — Zero-copy param view (score 12.0). Benchmark param extraction before/after. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:66`

11. **R-CONC-003** — Spawn slow handlers off connection task (score 12.0). Benchmark keep-alive with mixed fast/slow handlers. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:67`

12. **R-WS-001** — Remove WebSocket sentinel (score 12.0). WebSocket upgrade tests needed. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:68`

13. **R-NET-001** — Tokio readiness for classify() (score 12.0). Benchmark classification latency. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:69`

### Long term (high effort, validate first) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:71`

14. **R-DX-003** — Unify ws_handlers (score 3.0). Medium risk, low impact. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:73`

15. **R-CONC-001** — Shard scheduler lock (score 1.6). High effort, high risk, requires contention benchmark. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:74`

16. **R-CONC-002** — Worker-local state (score 1.6). High effort, high risk, requires state lookup benchmark. - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:75`

### Dependencies - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:77`

- R-PERF-001 depends on R-DX-001 (param view needs handler arity flexibility for owned vs borrowed) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:79`

- R-CONC-001 depends on benchmark validation (CONC-001 finding) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:80`

- R-CONC-002 depends on R-CONC-001 (sharding informs state resolution) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:81`

- R-MEM-001 depends on MEM-001 validation (measurement of undeclared extension sizes) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:82`

### Quick wins (low effort, high impact) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:84`

- R-HTTP-001 (Allow header dedupe) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:86`

- R-PERF-002 (lazy request-id) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:87`

- R-ARCH-001 (file split — high effort but zero risk, do during refactoring sprint) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:88`

- R-NET-002 (TLS audit — code review only) - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:89`

### Items requiring benchmark before implementation - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:91`

- R-CONC-001 (scheduler sharding) — contention benchmark - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:93`

- R-CONC-002 (worker-local state) — state lookup benchmark - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:94`

- R-PERF-001 (zero-copy params) — param extraction benchmark - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:95`

- R-NET-001 (readiness classify) — classification latency benchmark - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:96`

## Items requiring user/owner decision - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:98`

- R-MEM-001 (breaking change to `insert_extension_sized`) — owner approval needed - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:100`

- R-ARCH-002 (remove vs complete runtime/) — owner decision - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:101`

- R-DX-001 / R-DX-002 (public API changes) — owner review - `framework/docs/engineering-research/hamza-recommendations-prioritization.md:102`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-recommendations-prioritization — Prioritization | 1 | 4 |
| Scoring method | 8 | 5 |
| Scored recommendations | 22 | 21 |
| Recommended execution order | 47 | 0 |
| Immediate (this sprint, no benchmark needed) | 49 | 5 |
| Short term (next sprint, benchmark before acting) | 57 | 4 |
| Medium term (requires benchmark validation) | 64 | 4 |
| Long term (high effort, validate first) | 71 | 3 |
| Dependencies | 77 | 4 |
| Quick wins (low effort, high impact) | 84 | 4 |
| Items requiring benchmark before implementation | 91 | 4 |
| Items requiring user/owner decision | 98 | 3 |

per-file cap: 577 quoted decision lines

