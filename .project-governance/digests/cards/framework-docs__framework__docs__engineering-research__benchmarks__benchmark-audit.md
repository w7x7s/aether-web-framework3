# Scope

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/benchmarks/benchmark-audit.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.2 KiB, 29 line(s), sha256 `aa148dc0fd11`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Benchmark Audit (source-based, no measurements run) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:1`

## Headings

- ## Scope
- ## Evidence
- ### Comparator arms (`framework/benchmarks/comparators/*`)
- ### Criterion microbenches (`framework/benchmarks/benches/*`)
- ### Scheduler compare (`framework/benchmarks/src/bin/sched_compare.rs`)
- ## Audit conclusions (VERIFIED from source)
- ## Gaps

## Key lines (verbatim)

- [decision] Deterministic simulator-based policy comparison (FIFO/RR/Deficit/AdaptiveTree) over seeded workloads. Useful for policy behavior; not real HTTP runtime evidence. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:19`
- [decision] Benchmarks are narrow and mostly synthetic/micro/simulator; they do not prove whole-framework superiority. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:22`
- [decision] Comparator claims must be scoped to route shape, config, and enabled features (`README` notes feature parity intent). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:24`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:1`

﻿# Benchmark Audit (source-based, no measurements run) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:1`

### Scope - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:3`

- Audited benchmark source/config only. No benchmark execution (user constraint). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:4`

### Comparator arms (`framework/benchmarks/comparators/*`) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:8`

- `aether_arm`: single static JSON `/health` route on `AetherApp::run`; uses `Response::json(Bytes::from_static(...))` (`aether_arm/src/main.rs`). Measures shipped path for one narrow case. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:9`

- `actix_arm` / `axum_arm`: equivalent `/health` JSON handlers; worker count from `AETHER_WORKERS` (`actix_arm/src/main.rs`, `axum_arm/src/main.rs`). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:10`

- `null_arm`: blocking accept + thread-per-connection floor; explicitly not comparable for memory to event-loop servers (`null_arm/src/main.rs`). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:11`

- `aether_norm_arm`: 2x2 header-cell arm (`base/nid/nct/norm`) and optional global allocation counter (`__alloc`) behind `alloc_count` feature. Source states: dropping `X-Request-ID` via config stops emission only but id is still generated/cloned; shortening content-type still allocates header string (`aether_norm_arm/src/main.rs`). This supports PERF-002/003. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:12`

### Criterion microbenches (`framework/benchmarks/benches/*`) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:14`

- `http_hotpath_bench.rs`: measures only HTTP/1 parse of a small GET and `Response::write_http1_to` for a JSON response. Good for isolated regressions; not end-to-end throughput. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:15`

- `router_bench.rs`: measures radix router lookup static and two-param path. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:16`

### Scheduler compare (`framework/benchmarks/src/bin/sched_compare.rs`) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:18`

- Deterministic simulator-based policy comparison (FIFO/RR/Deficit/AdaptiveTree) over seeded workloads. Useful for policy behavior; not real HTTP runtime evidence. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:19`

### Audit conclusions (VERIFIED from source) - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:21`

- Benchmarks are narrow and mostly synthetic/micro/simulator; they do not prove whole-framework superiority. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:22`

- Allocation-count methodology has explicit instrumentation cost caveat (`aether_norm_arm`). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:23`

- Comparator claims must be scoped to route shape, config, and enabled features (`README` notes feature parity intent). - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:24`

- No new measurements were run in this study. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:25`

### Gaps - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:27`

- No evidence in this pass of full benchmark run logs/artifacts for current HEAD. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:28`

- Need to cross-check `framework/docs/BENCHMARKS.md` claims against these harnesses and recorded raw outputs. - `framework/docs/engineering-research/benchmarks/benchmark-audit.md:29`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Scope | 3 | 1 |
| Evidence | 6 | 0 |
| Comparator arms (`framework/benchmarks/comparators/*`) | 8 | 4 |
| Criterion microbenches (`framework/benchmarks/benches/*`) | 14 | 2 |
| Scheduler compare (`framework/benchmarks/src/bin/sched_compare.rs`) | 18 | 1 |
| Audit conclusions (VERIFIED from source) | 21 | 4 |
| Gaps | 27 | 2 |

per-file cap: 577 quoted decision lines

