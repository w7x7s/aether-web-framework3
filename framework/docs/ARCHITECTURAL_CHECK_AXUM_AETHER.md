# Architectural check: Aether vs Axum (2026-12-19 parity round)

Scope: one official `compare_arms` round (5 reps, connections 8 and 64, fixed load 3000/s x 8s). Run directory: `framework\target\compare-arms-2026-12-19-parity`.

## Method

- Aether arm built from `framework/benchmarks/comparators/aether_arm` with features `compression, http2, security, websocket` (to match the Actix/Axum default feature set).
- Axum arm built from `framework/benchmarks/comparators/axum_arm` with its default features.
- Null arm: harness floor (thread-per-connection, static response).
- Metrics read from `rows.csv` medians; only reps with `Exit=0` and `Failed=0` count.

## Architectural facts

| arm | exe size | direct top-level deps | median cpu/req (@64) | median peak RSS (@64) | median p50 (@64) | median p99 (@64) |
|---|---|---|---|---|---|---|
| aether | 2,816,512 B (2.7 MB) | aether + bytes | ~478 us/req | ~8.9 MB | ~793 us | ~1767 us |
| axum | 1,028,096 B (1.0 MB) | axum + serde_json + tokio | ~462 us/req | ~7.7 MB | ~865 us | ~1731 us |
| null | 172,544 B (0.17 MB) | none (thread-per-connection) | ~316 us/req | ~6.5 MB | ~713 us | ~1582 us |

- Aether's binary is ~1.8 MB larger than Axum's.
- Aether's direct dependency surface is one crate (`aether`) plus `bytes`; Axum's is `axum`, `serde_json`, `tokio`.
- Aether's median peak RSS is higher (~8.9 vs 7.7 MB), and its cpu/req is higher (~478 vs 462 us/req).
- Aether's p50 is lower (~793 vs 865 us), but p99 is higher (~1767 vs 1731 us).
- The null arm is the harness floor: ~316 us/req cpu/req and ~1582 us p99, so the deltas of the framework arms are mostly above the floor.

## Reading

- No throughput difference (all arms deliver the offered 3000/s).
- Axum wins on binary size, peak RSS, and cpu/req (all smaller).
- Aether wins on p50 (by ~9%), but its p99 is higher.
- These are median differences at the same connection count; within the harness's own zero (`aether_self`) and noise, most deltas are not statistically resolved. The only candidate (larger than the band in each shape, same sign) was none; the "candidate" flags printed by the checker were noise, not a declared effect.

## Conclusion

For the current official workload, Axum has the smaller and cheaper build (binary size, peak RSS, cpu/req). Aether's only apparent advantage is lower p50. There is no evidence that Aether is faster in throughput.

The next baseline should be run with `-Arms aether,axum` only, to compare Aether against its best observed competitor without Actix/null dilution.
