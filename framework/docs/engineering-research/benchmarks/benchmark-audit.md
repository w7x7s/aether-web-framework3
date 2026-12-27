# Benchmark Audit (source-based, no measurements run)

## Scope
- Audited benchmark source/config only. No benchmark execution (user constraint).

## Evidence

### Comparator arms (`framework/benchmarks/comparators/*`)
- `aether_arm`: single static JSON `/health` route on `AetherApp::run`; uses `Response::json(Bytes::from_static(...))` (`aether_arm/src/main.rs`). Measures shipped path for one narrow case.
- `actix_arm` / `axum_arm`: equivalent `/health` JSON handlers; worker count from `AETHER_WORKERS` (`actix_arm/src/main.rs`, `axum_arm/src/main.rs`).
- `null_arm`: blocking accept + thread-per-connection floor; explicitly not comparable for memory to event-loop servers (`null_arm/src/main.rs`).
- `aether_norm_arm`: 2x2 header-cell arm (`base/nid/nct/norm`) and optional global allocation counter (`__alloc`) behind `alloc_count` feature. Source states: dropping `X-Request-ID` via config stops emission only but id is still generated/cloned; shortening content-type still allocates header string (`aether_norm_arm/src/main.rs`). This supports PERF-002/003.

### Criterion microbenches (`framework/benchmarks/benches/*`)
- `http_hotpath_bench.rs`: measures only HTTP/1 parse of a small GET and `Response::write_http1_to` for a JSON response. Good for isolated regressions; not end-to-end throughput.
- `router_bench.rs`: measures radix router lookup static and two-param path.

### Scheduler compare (`framework/benchmarks/src/bin/sched_compare.rs`)
- Deterministic simulator-based policy comparison (FIFO/RR/Deficit/AdaptiveTree) over seeded workloads. Useful for policy behavior; not real HTTP runtime evidence.

## Audit conclusions (VERIFIED from source)
- Benchmarks are narrow and mostly synthetic/micro/simulator; they do not prove whole-framework superiority.
- Allocation-count methodology has explicit instrumentation cost caveat (`aether_norm_arm`).
- Comparator claims must be scoped to route shape, config, and enabled features (`README` notes feature parity intent).
- No new measurements were run in this study.

## Gaps
- No evidence in this pass of full benchmark run logs/artifacts for current HEAD.
- Need to cross-check `framework/docs/BENCHMARKS.md` claims against these harnesses and recorded raw outputs.
