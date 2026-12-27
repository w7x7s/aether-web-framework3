# hamza-benchmarks-benchmark-audit — Benchmark Audit

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.7 KiB, 77 line(s), sha256 `ff744c061033`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source inspection, no measurements run) **Source:** Aether source files, reference project Cargo.tomls, source inspection - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:3`

## Headings

- # hamza-benchmarks-benchmark-audit — Benchmark Audit
- ## Executive summary
- ## Existing benchmark infrastructure in Aether
- ### Cargo.toml (framework/aether/Cargo.toml)
- ### No `criterion` groups
- ### No `benches/` directory
- ### No CI benchmark config
- ## Benchmark infrastructure in reference frameworks
- ## What Aether is missing for benchmarking
- ## Benchmark gaps by finding
- ## Conclusion
- ## Related documents

## Key lines (verbatim)

- [decision] A benchmark harness must be built before any performance-affecting recommendation can be validated. The validation strategy (`hamza-recommendations-validation-strategy.md`) defines the specific benchmarks needed. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:71`

## Decision coverage (verbatim)

### hamza-benchmarks-benchmark-audit — Benchmark Audit - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source inspection, no measurements run)
**Source:** Aether source files, reference project Cargo.tomls, source inspection - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:3`

### Executive summary - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:8`

**No benchmarks have been run.** All performance claims in this research are INFERRED or HYPOTHESIS only, based on source-code inspection of Aether and reference frameworks. No `criterion` benchmarks, no `wrk`/`hey` load tests, no allocation profiling, and no hardware measurements exist in the Aether codebase or the research directory. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:10`

### Cargo.toml (framework/aether/Cargo.toml) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:14`

No `[dev-dependencies]` with `criterion`, `tokio-bench`, or similar benchmark crates were observed. No `benches/` directory was found in the Aether source tree. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:16`

### No `criterion` groups - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:18`

No `criterion_group!` / `criterion_main!` invocations found in any Aether source file. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:20`

### No `benches/` directory - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:22`

No `benches/` directory exists under `framework/aether/`. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:24`

### No CI benchmark config - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:26`

No GitHub Actions or CI workflow files were found that run benchmarks. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:28`

### What Aether is missing for benchmarking - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:44`

1. **`criterion` dev-dependency** — needed for microbenchmarks (throughput, latency, allocation). - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:46`

2. **`benches/` directory** — needed for integration-style benchmarks. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:47`

3. **`tikv-allocator` or `jemalloc`** — needed for allocation profiling. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:48`

4. **`cargo-flamegraph` or `perf`** — needed for hot-path profiling. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:49`

5. **CI workflow** — needed to run benchmarks on PRs. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:50`

6. **Baseline results** — needed to compare against after changes. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:51`

### Conclusion - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:69`

A benchmark harness must be built before any performance-affecting recommendation can be validated. The validation strategy (`hamza-recommendations-validation-strategy.md`) defines the specific benchmarks needed. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:71`

### Related documents - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:73`

- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:75`

- [hamza-findings-potential-issues.md](hamza-findings-potential-issues.md) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:76`

- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-audit.md:77`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-benchmarks-benchmark-audit — Benchmark Audit | 1 | 4 |
| Executive summary | 8 | 1 |
| Existing benchmark infrastructure in Aether | 12 | 0 |
| Cargo.toml (framework/aether/Cargo.toml) | 14 | 1 |
| No `criterion` groups | 18 | 1 |
| No `benches/` directory | 22 | 1 |
| No CI benchmark config | 26 | 1 |
| Benchmark infrastructure in reference frameworks | 30 | 0 |
| What Aether is missing for benchmarking | 44 | 6 |
| Benchmark gaps by finding | 53 | 0 |
| Conclusion | 69 | 1 |
| Related documents | 73 | 3 |

per-file cap: 577 quoted decision lines

