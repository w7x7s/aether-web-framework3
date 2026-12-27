# Aether Performance Analysis (Baseline, evidence-limited)

## What is verified
- Release profile favors throughput (`lto=fat`, `codegen-units=1`, `panic=unwind`).
- Hot-path code has explicit allocation/ownership concerns (request-id formatting, clones, SmallVec headers, zero-copy/streaming paths).
- Scheduler includes memory-aware admission/repricing and queue diagnostics.
- Benchmarks and comparator arms exist under `framework/benchmarks/` and `framework/tools/compare_arms.ps1`.

## Existing measured claims (from prior context/docs, not re-run)
- Prior compare_arms baseline (`compare-arms-2026-12-19-parity`) was reported in conversation context; not revalidated in this session.
- Scheduler pump micro-optimization and PGO/noise observations are recorded in WORKING_CONTEXT/bench docs; treat as historical unless reproduced.

## Current bottleneck hypotheses (need measurement)
- PERF-001/002/003/004 copy/allocation points.
- Router scaling (HYP-001).
- Syscall/write coalescing and header parsing costs (HYP-003/004).
- Scheduler overhead vs benefit under real load (HYP-002).

## Required next measurements
- Allocation profile per request (before/after candidates) using existing bench harness.
- compare_arms A/B for any candidate with fixed config/reps.
- Flamegraph/CPU profile on HTTP/1 keep-alive and HTTP/2 workloads.
