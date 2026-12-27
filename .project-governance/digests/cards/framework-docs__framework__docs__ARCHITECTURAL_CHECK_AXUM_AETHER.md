# Architectural check: Aether vs Axum (2026-12-19 parity round)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.5 KiB, 37 line(s), sha256 `65de2fe83115`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Scope: one official `compare_arms` round (5 reps, connections 8 and 64, fixed load 3000/s x 8s). Run directory: `framework\target\compare-arms-2026-12-19-parity`. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:3`

## Headings

- # Architectural check: Aether vs Axum (2026-12-19 parity round)
- ## Method
- ## Architectural facts
- ## Reading
- ## Conclusion

## Key lines (verbatim)

- [number] Aether's median peak RSS is higher (~8.9 vs 7.7 MB), and its cpu/req is higher (~478 vs 462 us/req). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:22`
- [number] Aether's p50 is lower (~793 vs 865 us), but p99 is higher (~1767 vs 1731 us). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:23`
- [number] The null arm is the harness floor: ~316 us/req cpu/req and ~1582 us p99, so the deltas of the framework arms are mostly above the floor. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:24`

## Decision coverage (verbatim)

### Architectural check: Aether vs Axum (2026-12-19 parity round) - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:1`

Scope: one official `compare_arms` round (5 reps, connections 8 and 64, fixed load 3000/s x 8s). Run directory: `framework\target\compare-arms-2026-12-19-parity`. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:3`

### Method - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:5`

- Aether arm built from `framework/benchmarks/comparators/aether_arm` with features `compression, http2, security, websocket` (to match the Actix/Axum default feature set). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:7`

- Axum arm built from `framework/benchmarks/comparators/axum_arm` with its default features. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:8`

- Null arm: harness floor (thread-per-connection, static response). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:9`

- Metrics read from `rows.csv` medians; only reps with `Exit=0` and `Failed=0` count. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:10`

### Architectural facts - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:12`

- Aether's binary is ~1.8 MB larger than Axum's. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:20`

- Aether's direct dependency surface is one crate (`aether`) plus `bytes`; Axum's is `axum`, `serde_json`, `tokio`. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:21`

- Aether's median peak RSS is higher (~8.9 vs 7.7 MB), and its cpu/req is higher (~478 vs 462 us/req). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:22`

- Aether's p50 is lower (~793 vs 865 us), but p99 is higher (~1767 vs 1731 us). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:23`

- The null arm is the harness floor: ~316 us/req cpu/req and ~1582 us p99, so the deltas of the framework arms are mostly above the floor. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:24`

### Reading - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:26`

- No throughput difference (all arms deliver the offered 3000/s). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:28`

- Axum wins on binary size, peak RSS, and cpu/req (all smaller). - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:29`

- Aether wins on p50 (by ~9%), but its p99 is higher. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:30`

- These are median differences at the same connection count; within the harness's own zero (`aether_self`) and noise, most deltas are not statistically resolved. The only candidate (larger than the band in each shape, same sign) was none; the "candidate" flags printed by the checker were noise, not a declared effect. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:31`

### Conclusion - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:33`

For the current official workload, Axum has the smaller and cheaper build (binary size, peak RSS, cpu/req). Aether's only apparent advantage is lower p50. There is no evidence that Aether is faster in throughput. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:35`

The next baseline should be run with `-Arms aether,axum` only, to compare Aether against its best observed competitor without Actix/null dilution. - `framework/docs/ARCHITECTURAL_CHECK_AXUM_AETHER.md:37`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Architectural check: Aether vs Axum (2026-12-19 parity round) | 1 | 1 |
| Method | 5 | 4 |
| Architectural facts | 12 | 5 |
| Reading | 26 | 4 |
| Conclusion | 33 | 2 |

per-file cap: 577 quoted decision lines

