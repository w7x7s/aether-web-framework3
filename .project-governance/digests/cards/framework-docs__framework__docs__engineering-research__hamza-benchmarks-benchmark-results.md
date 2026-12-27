# hamza-benchmarks-benchmark-results — Benchmark Results

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.6 KiB, 59 line(s), sha256 `ff1f62ae0ebb`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** NONE (no benchmarks have been run) **Status:** EMPTY — awaiting benchmark execution - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:3`

## Headings

- # hamza-benchmarks-benchmark-results — Benchmark Results
- ## Status
- ## Result template (to be used when benchmarks run)
- ## Planned results (not yet filled)
- ## How to add a result

## Decision coverage (verbatim)

### hamza-benchmarks-benchmark-results — Benchmark Results - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** NONE (no benchmarks have been run)
**Status:** EMPTY — awaiting benchmark execution - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:3`

### Status - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:8`

See: - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:12`

- [hamza-benchmarks-benchmark-audit.md](hamza-benchmarks-benchmark-audit.md) — confirms no benchmark infrastructure exists - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:13`

- [hamza-benchmarks-benchmark-proposals.md](hamza-benchmarks-benchmark-proposals.md) — 12 proposed benchmarks (BP-001 to BP-012) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:14`

- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) — pass/fail gates per finding - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:15`

### Planned results (not yet filled) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:36`

| BP ID | Benchmark | Finding | Expected before | Expected after | Status | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:38`

|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:39`

| BP-001 | Handler throughput | PERF-001, PERF-002 | — | — | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:40`

| BP-002 | Request-id allocation | PERF-002 | >1 alloc/req | 0 allocs/req (lazy) | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:41`

| BP-003 | Param extraction | PERF-004 | HashMap allocs | Zero-alloc borrowed | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:42`

| BP-004 | State lookup | CONC-003 | Contended HashMap | Worker-local overlay | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:43`

| BP-005 | Scheduler on/off | CONC-001 | High 503 under overload | Low 503 | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:44`

| BP-006 | Mutex contention | CONC-002 | High lock wait | Sharded lower wait | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:45`

| BP-007 | Keep-alive HOL | CONC-004 | Blocked by slow handler | No HOL blocking | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:46`

| BP-008 | Extension budget | MEM-001 | Under-reported | Accurate within 2x | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:47`

| BP-009 | Chunked capacity | MEM-002 | >50% overhead | <50% overhead | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:48`

| BP-010 | Classify latency | NET-001 | Up to 100ms | <50ms | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:49`

| BP-011 | Middleware chain | DX-003 | Arc<dyn Fn> overhead | Tower >= current | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:50`

| BP-012 | Compile time | DX-001 | Baseline | <15% increase | Pending | - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:51`

### How to add a result - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:53`

1. Run the benchmark per `hamza-benchmarks-benchmark-proposals.md`. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:55`

2. Record hardware, OS, toolchain, profile. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:56`

3. Fill in the result template above. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:57`

4. Update this document's table with status and delta. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:58`

5. Cross-reference the finding ID in `hamza-findings-potential-issues.md`. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md:59`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-benchmarks-benchmark-results — Benchmark Results | 1 | 4 |
| Status | 8 | 4 |
| Result template (to be used when benchmarks run) | 17 | 0 |
| Planned results (not yet filled) | 36 | 14 |
| How to add a result | 53 | 5 |

per-file cap: 577 quoted decision lines

