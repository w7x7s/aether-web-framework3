# hamza-benchmarks-benchmark-audit — Benchmark Audit

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source inspection, no measurements run)
**Source:** Aether source files, reference project Cargo.tomls, source inspection

## Executive summary

**No benchmarks have been run.** All performance claims in this research are INFERRED or HYPOTHESIS only, based on source-code inspection of Aether and reference frameworks. No `criterion` benchmarks, no `wrk`/`hey` load tests, no allocation profiling, and no hardware measurements exist in the Aether codebase or the research directory.

## Existing benchmark infrastructure in Aether

### Cargo.toml (framework/aether/Cargo.toml)

No `[dev-dependencies]` with `criterion`, `tokio-bench`, or similar benchmark crates were observed. No `benches/` directory was found in the Aether source tree.

### No `criterion` groups

No `criterion_group!` / `criterion_main!` invocations found in any Aether source file.

### No `benches/` directory

No `benches/` directory exists under `framework/aether/`.

### No CI benchmark config

No GitHub Actions or CI workflow files were found that run benchmarks.

## Benchmark infrastructure in reference frameworks

| Framework | Benchmark crate | Benches dir | CI benchmark |
|---|---|---|---|
| Axum 0.8.9 | `criterion` (dev-dep) | `benches/` | Yes (actions) |
| Actix Web 4.17.0 | `criterion` | `benches/` | Yes |
| ntex | `criterion` | `benches/` | Yes |
| xitca-web | `criterion` | `benches/` | Yes |
| Rocket | `criterion` | `benches/` | Yes |
| Drogon (C++) | None observed | N/A | N/A |
| Cinatra (C++) | None observed | N/A | N/A |
| uWebSockets (C++) | None observed | N/A | N/A |
| facil.io (C) | None observed | N/A | N/A |

## What Aether is missing for benchmarking

1. **`criterion` dev-dependency** — needed for microbenchmarks (throughput, latency, allocation).
2. **`benches/` directory** — needed for integration-style benchmarks.
3. **`tikv-allocator` or `jemalloc`** — needed for allocation profiling.
4. **`cargo-flamegraph` or `perf`** — needed for hot-path profiling.
5. **CI workflow** — needed to run benchmarks on PRs.
6. **Baseline results** — needed to compare against after changes.

## Benchmark gaps by finding

| Finding | Benchmark needed | Tool | Status |
|---|---|---|---|
| PERF-001 (handler clone) | `Arc::clone` hot-path profile | `perf` / `cargo flamegraph` | Missing |
| PERF-002 (request-id alloc) | Allocation count per request | `tikv-allocator` | Missing |
| PERF-004 (params clone) | Param extraction throughput | `criterion` | Missing |
| CONC-001 (scheduler gain) | Overload test (on/off) | `wrk` + `criterion` | Missing |
| CONC-002 (Mutex contention) | Lock wait time | `criterion` concurrent | Missing |
| CONC-003 (state sharding) | State lookup throughput | `criterion` | Missing |
| CONC-004 (inline handler) | Keep-alive HOL blocking | `wrk` keep-alive | Missing |
| MEM-001 (extension pricing) | Budget accuracy test | Unit test + `heaptrack` | Missing |
| MEM-002 (Vec doubling) | Capacity vs length | Unit test | Missing |
| NET-001 (classify sleep) | Classification latency | Custom slow-client test | Missing |
| NET-002 (TLS shutdown) | Code audit | Code review | Missing (can do without benchmark) |

## Conclusion

A benchmark harness must be built before any performance-affecting recommendation can be validated. The validation strategy (`hamza-recommendations-validation-strategy.md`) defines the specific benchmarks needed.

## Related documents

- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md)
- [hamza-findings-potential-issues.md](hamza-findings-potential-issues.md)
- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md)
