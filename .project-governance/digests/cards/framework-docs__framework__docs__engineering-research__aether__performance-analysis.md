# Aether Performance Analysis (Baseline, evidence-limited)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/performance-analysis.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.3 KiB, 22 line(s), sha256 `cb213ebf5ffd`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Release profile favors throughput (`lto=fat`, `codegen-units=1`, `panic=unwind`). - `framework/docs/engineering-research/aether/performance-analysis.md:4`

## Headings

- # Aether Performance Analysis (Baseline, evidence-limited)
- ## What is verified
- ## Existing measured claims (from prior context/docs, not re-run)
- ## Current bottleneck hypotheses (need measurement)
- ## Required next measurements

## Decision coverage (verbatim)

### What is verified - `framework/docs/engineering-research/aether/performance-analysis.md:3`

- Release profile favors throughput (`lto=fat`, `codegen-units=1`, `panic=unwind`). - `framework/docs/engineering-research/aether/performance-analysis.md:4`

- Hot-path code has explicit allocation/ownership concerns (request-id formatting, clones, SmallVec headers, zero-copy/streaming paths). - `framework/docs/engineering-research/aether/performance-analysis.md:5`

- Scheduler includes memory-aware admission/repricing and queue diagnostics. - `framework/docs/engineering-research/aether/performance-analysis.md:6`

- Benchmarks and comparator arms exist under `framework/benchmarks/` and `framework/tools/compare_arms.ps1`. - `framework/docs/engineering-research/aether/performance-analysis.md:7`

### Existing measured claims (from prior context/docs, not re-run) - `framework/docs/engineering-research/aether/performance-analysis.md:9`

- Prior compare_arms baseline (`compare-arms-2026-12-19-parity`) was reported in conversation context; not revalidated in this session. - `framework/docs/engineering-research/aether/performance-analysis.md:10`

- Scheduler pump micro-optimization and PGO/noise observations are recorded in WORKING_CONTEXT/bench docs; treat as historical unless reproduced. - `framework/docs/engineering-research/aether/performance-analysis.md:11`

### Current bottleneck hypotheses (need measurement) - `framework/docs/engineering-research/aether/performance-analysis.md:13`

- PERF-001/002/003/004 copy/allocation points. - `framework/docs/engineering-research/aether/performance-analysis.md:14`

- Router scaling (HYP-001). - `framework/docs/engineering-research/aether/performance-analysis.md:15`

- Syscall/write coalescing and header parsing costs (HYP-003/004). - `framework/docs/engineering-research/aether/performance-analysis.md:16`

- Scheduler overhead vs benefit under real load (HYP-002). - `framework/docs/engineering-research/aether/performance-analysis.md:17`

## Required next measurements - `framework/docs/engineering-research/aether/performance-analysis.md:19`

- Allocation profile per request (before/after candidates) using existing bench harness. - `framework/docs/engineering-research/aether/performance-analysis.md:20`

- compare_arms A/B for any candidate with fixed config/reps. - `framework/docs/engineering-research/aether/performance-analysis.md:21`

- Flamegraph/CPU profile on HTTP/1 keep-alive and HTTP/2 workloads. - `framework/docs/engineering-research/aether/performance-analysis.md:22`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Performance Analysis (Baseline, evidence-limited) | 1 | 0 |
| What is verified | 3 | 4 |
| Existing measured claims (from prior context/docs, not re-run) | 9 | 2 |
| Current bottleneck hypotheses (need measurement) | 13 | 4 |
| Required next measurements | 19 | 3 |

per-file cap: 577 quoted decision lines

