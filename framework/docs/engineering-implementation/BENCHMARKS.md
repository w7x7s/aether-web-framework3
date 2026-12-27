# Benchmark Baseline (Aether)

Date: 2026-12-19. Host: owner's Windows x64 machine. Profile: workspace `release`
(fat LTO, one codegen unit). Tool: `cargo bench -p aether-benchmarks` (Criterion 0.5,
default warmup/sample settings). Single run; not pinned; no server load involved.

These are **baselines**, not improvements and not claims about throughput.

| Benchmark | lower | estimate | upper |
|---|---:|---:|---:|
| `http1_parse_small_get` | 913.64 ns | 974.76 ns | 1.0340 us |
| `http1_write_json_response` | 161.43 ns | 174.99 ns | 192.79 ns |
| `router_lookup_static` | 140.41 ns | 146.35 ns | 153.39 ns |
| `router_lookup_two_params` | 177.31 ns | 195.61 ns | 215.65 ns |

## How to read this

- The parse figure is for a 5-header keep-alive GET with no body; the write figure is a
  JSON head+body serialization.
- Router lookups are in-process trie matches against a 5-route table.
- A later change is only "faster" if a rerun on a quiet host shows a shift outside
  these intervals; a difference inside them is noise.
- No A/B against another framework was run. The comparator arms
  (`benchmarks/comparators/*`) exist but were not executed here.

## Reproduce

```text
cd framework
cargo bench -p aether-benchmarks
```

## Later runs (same host, no pinning)

| Benchmark | run 1 (baseline) | run 2 | run 3 (router only) |
|---|---:|---:|---:|
| `http1_parse_small_get` | 974.76 ns | 819.83 ns | - |
| `http1_write_json_response` | 174.99 ns | 148.87 ns | - |
| `router_lookup_static` | 146.35 ns | 177.66 ns | 171.36 ns |
| `router_lookup_two_params` | 195.61 ns | 258.81 ns | 207.72 ns |

Estimates shown; the full Criterion intervals are in the command output.

**These runs cannot attribute anything.** The parse and write code did not change between
run 1 and run 2, yet both appear ~15% faster; the router code did change, yet appears
slower. Directions are inconsistent with the changes, so the differences are host noise
(frequency, background load, no pinning) until an in-process alternating A/B says
otherwise. No performance claim is made for any change in this log.

## Cross-framework comparator (first run, 2026-12-19)

Command (owner harness, not modified):

```text
powershell -File tools/compare_arms.ps1 -Arms aether,actix,axum,null -Connections 8 -Rate 1000 -Duration 4 -Reps 1
```

Fixed offered load 1000/s for 4 s on 8 connections, one rep per arm. All arms delivered
the offered rate (rps ~= 1000) and exited 0.

| arm | p50 us | p99 us | cpu us/req | peak MB |
|---|---:|---:|---:|---:|
| aether | 549 | 1231 | 355.5 | 6.5 |
| actix | 582 | 1201 | 386.7 | 7.0 |
| axum | 559 | 1280 | 371.1 | 6.0 |
| null (floor) | 359 | 1119 | 214.8 | 4.9 |

Ratios vs Aether: Actix p99 0.98x / cpu 1.09x; Axum p99 1.04x / cpu 1.04x.

Caveats that forbid quoting this as a win or a loss:

- One rep, no `-SelfArm`, so nothing is calibrated against the harness's own zero
  (the script says so at the end of its own output).
- Aether sends two headers the others do not (`X-Request-ID` and the `charset` on
  content type), so it does strictly more response work in this row.
- Fixed-rate mode measures latency/CPU at equal load; it is not a ceiling.
- This box is not pinned and the run is single-session.

Conclusion: on this workload Aether is at parity with Actix and Axum within the
noise of one uncalibrated rep. No superiority claim; rerun with `-SelfArm` and more
reps before drawing a delta.

## Cross-framework comparator (calibrated run, 2026-12-19)

Command:

```text
powershell -File tools/compare_arms.ps1 -Arms aether,actix,axum -SelfArm -Connections 8 -Rate 1000 -Duration 4 -Reps 3 -NoBuild -OutDir target\compare-arms-self
```

Medians over 3 passing reps:

| arm | p50 us | p99 us | cpu us/req | peak MB |
|---|---:|---:|---:|---:|
| aether | 553 | 1232 | 460.9 | 6.5 |
| aether_self (same binary, run again) | 495 | 1243 | 304.7 | 6.5 |
| actix | 572 | 1240 | 375.0 | 7.0 |
| axum | 411 | 1193 | 234.4 | 5.9 |

The harness's own zero is the `aether_self` row: for the *same binary* in the same
session, CPU per request differed by 0.66x (460.9 vs 304.7) and p50 by ~10%. That
self-delta is larger than every framework delta in this run:

- Actix CPU 0.81x vs Aether is inside the 0.66x-1.00x self-noise band.
- Axum CPU 0.51x is outside it, but Axum's three reps were 371 / 148 / 461 us and
  the self arm's were 305 / 273 / 355 us - the per-rep spread is the whole story.

Conclusion: **no framework delta can be announced from this box's runs.** The
honest result is that the measurement environment (no pinning, frequency and
background variance) dominates. The next measurement step would be a pinned,
quiet host with many more reps, not a redesign based on these rows.



