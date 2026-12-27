# hamza-benchmarks-benchmark-results — Benchmark Results

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** NONE (no benchmarks have been run)
**Status:** EMPTY — awaiting benchmark execution

## Status

**No benchmarks have been run.** This document is a placeholder for results as they are produced. All performance-related findings in this research remain INFERRED / HYPOTHESIS until benchmarks are executed.

See:
- [hamza-benchmarks-benchmark-audit.md](hamza-benchmarks-benchmark-audit.md) — confirms no benchmark infrastructure exists
- [hamza-benchmarks-benchmark-proposals.md](hamza-benchmarks-benchmark-proposals.md) — 12 proposed benchmarks (BP-001 to BP-012)
- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) — pass/fail gates per finding

## Result template (to be used when benchmarks run)

```
## BP-### — <name>

**Date:** YYYY-MM-DD
**Hardware:** <CPU, RAM, etc.>
**OS:** <Windows version>
**Rust toolchain:** <rustc version>
**Profile:** release

**Baseline:** <value> <units>
**After change:** <value> <units>
**Delta:** <percent>%

**Pass/fail:** PASS / FAIL / INCONCLUSIVE
**Notes:** <observations>
```

## Planned results (not yet filled)

| BP ID | Benchmark | Finding | Expected before | Expected after | Status |
|---|---|---|---|---|---|
| BP-001 | Handler throughput | PERF-001, PERF-002 | — | — | Pending |
| BP-002 | Request-id allocation | PERF-002 | >1 alloc/req | 0 allocs/req (lazy) | Pending |
| BP-003 | Param extraction | PERF-004 | HashMap allocs | Zero-alloc borrowed | Pending |
| BP-004 | State lookup | CONC-003 | Contended HashMap | Worker-local overlay | Pending |
| BP-005 | Scheduler on/off | CONC-001 | High 503 under overload | Low 503 | Pending |
| BP-006 | Mutex contention | CONC-002 | High lock wait | Sharded lower wait | Pending |
| BP-007 | Keep-alive HOL | CONC-004 | Blocked by slow handler | No HOL blocking | Pending |
| BP-008 | Extension budget | MEM-001 | Under-reported | Accurate within 2x | Pending |
| BP-009 | Chunked capacity | MEM-002 | >50% overhead | <50% overhead | Pending |
| BP-010 | Classify latency | NET-001 | Up to 100ms | <50ms | Pending |
| BP-011 | Middleware chain | DX-003 | Arc<dyn Fn> overhead | Tower >= current | Pending |
| BP-012 | Compile time | DX-001 | Baseline | <15% increase | Pending |

## How to add a result

1. Run the benchmark per `hamza-benchmarks-benchmark-proposals.md`.
2. Record hardware, OS, toolchain, profile.
3. Fill in the result template above.
4. Update this document's table with status and delta.
5. Cross-reference the finding ID in `hamza-findings-potential-issues.md`.
