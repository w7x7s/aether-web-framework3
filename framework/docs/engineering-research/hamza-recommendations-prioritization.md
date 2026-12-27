# hamza-recommendations-prioritization — Prioritization

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (prioritization, not measurements)
**Source:** hamza-findings-*, hamza-recommendations-improvement-roadmap.md

## Scoring method

Each recommendation scored 1-5 on:
- **Impact** (user-visible benefit: DX, perf, correctness, maintainability)
- **Effort** (implementation complexity, inverse — lower effort = higher score)
- **Risk** (likelihood of regression or breaking change, inverse — lower risk = higher score)
- **Validation cost** (benchmarking needed before acting, inverse — lower = higher score)

**Priority score = Impact × (6 − Effort) × (6 − Risk) / ValidationCost**

Higher score = higher priority.

---

## Scored recommendations

| ID | Impact (1-5) | Effort (1-5) | Risk (1-5) | ValCost (1-5) | Score | Tier |
|---|---|---|---|---|---|---|
| R-DX-001 | 5 | 3 | 2 | 3 | 5×3×4/3 = 20.0 | P0 |
| R-PERF-001 | 4 | 3 | 2 | 4 | 4×3×4/4 = 12.0 | P0 |
| R-PERF-002 | 3 | 2 | 2 | 2 | 3×4×4/2 = 24.0 | P0 |
| R-HTTP-001 | 2 | 2 | 2 | 1 | 2×4×4/1 = 32.0 | P0 |
| R-MEM-001 | 4 | 2 | 4 | 2 | 4×4×2/2 = 16.0 | P1 |
| R-ARCH-001 | 3 | 3 | 1 | 1 | 3×3×5/1 = 45.0 | P1 |
| R-ARCH-002 | 2 | 2 | 4 | 1 | 2×4×2/1 = 16.0 | P1 |
| R-MEM-002 | 2 | 2 | 2 | 1 | 2×4×4/1 = 32.0 | P1 |
| R-DX-002 | 4 | 3 | 2 | 3 | 4×3×4/3 = 16.0 | P1 |
| R-DX-003 | 2 | 3 | 4 | 4 | 2×3×2/4 = 3.0 | P2 |
| R-CONC-001 | 4 | 5 | 4 | 5 | 4×1×2/5 = 1.6 | P2 |
| R-CONC-002 | 4 | 5 | 4 | 5 | 4×1×2/5 = 1.6 | P2 |
| R-CONC-003 | 3 | 3 | 2 | 3 | 3×3×4/3 = 12.0 | P2 |
| R-WS-001 | 2 | 3 | 2 | 2 | 2×3×4/2 = 12.0 | P2 |
| R-NET-001 | 2 | 3 | 2 | 3 | 2×3×4/2 = 12.0 | P2 |
| R-NET-002 | 3 | 2 | 2 | 1 | 3×4×4/1 = 48.0 | P1 |

**Tier P0:** Do first — high impact, low effort, low risk
**Tier P1:** Do next — medium impact, low-medium effort
**Tier P2:** Defer — requires benchmark validation or high effort

## Recommended execution order

### Immediate (this sprint, no benchmark needed)

1. **R-HTTP-001** — Replace-not-push for Allow header (score 32.0). Correctness fix, trivial effort, no risk.
2. **R-PERF-002** — Lazy request-id formatting (score 24.0). Easy allocation win, trivial effort.
3. **R-MEM-002** — Audit ChunkedBodyDecoder Vec doubling (score 32.0). Measurement only, no code change needed yet.
4. **R-ARCH-001** — Split app.rs / serve.rs (score 45.0). Pure reorganization, no behavior change. High effort but zero risk.
5. **R-NET-002** — Audit TLS shutdown drop paths (score 48.0). Code review only, confirms existing safety.

### Short term (next sprint, benchmark before acting)

6. **R-DX-001** — Macro-generated Handler impls (score 20.0). High DX value, low risk. Compile-time check needed.
7. **R-MEM-001** — Mandatory heap declaration (score 16.0). Memory correctness, but breaking change to `insert_extension_sized`.
8. **R-ARCH-002** — Decide runtime/ crate fate (score 16.0). Grep to confirm unused, then remove or complete.
9. **R-DX-002** — Derive macros for extractors (score 16.0). DX improvement, medium effort.

### Medium term (requires benchmark validation)

10. **R-PERF-001** — Zero-copy param view (score 12.0). Benchmark param extraction before/after.
11. **R-CONC-003** — Spawn slow handlers off connection task (score 12.0). Benchmark keep-alive with mixed fast/slow handlers.
12. **R-WS-001** — Remove WebSocket sentinel (score 12.0). WebSocket upgrade tests needed.
13. **R-NET-001** — Tokio readiness for classify() (score 12.0). Benchmark classification latency.

### Long term (high effort, validate first)

14. **R-DX-003** — Unify ws_handlers (score 3.0). Medium risk, low impact.
15. **R-CONC-001** — Shard scheduler lock (score 1.6). High effort, high risk, requires contention benchmark.
16. **R-CONC-002** — Worker-local state (score 1.6). High effort, high risk, requires state lookup benchmark.

## Dependencies

- R-PERF-001 depends on R-DX-001 (param view needs handler arity flexibility for owned vs borrowed)
- R-CONC-001 depends on benchmark validation (CONC-001 finding)
- R-CONC-002 depends on R-CONC-001 (sharding informs state resolution)
- R-MEM-001 depends on MEM-001 validation (measurement of undeclared extension sizes)

## Quick wins (low effort, high impact)

- R-HTTP-001 (Allow header dedupe)
- R-PERF-002 (lazy request-id)
- R-ARCH-001 (file split — high effort but zero risk, do during refactoring sprint)
- R-NET-002 (TLS audit — code review only)

## Items requiring benchmark before implementation

- R-CONC-001 (scheduler sharding) — contention benchmark
- R-CONC-002 (worker-local state) — state lookup benchmark
- R-PERF-001 (zero-copy params) — param extraction benchmark
- R-NET-001 (readiness classify) — classification latency benchmark

## Items requiring user/owner decision

- R-MEM-001 (breaking change to `insert_extension_sized`) — owner approval needed
- R-ARCH-002 (remove vs complete runtime/) — owner decision
- R-DX-001 / R-DX-002 (public API changes) — owner review
