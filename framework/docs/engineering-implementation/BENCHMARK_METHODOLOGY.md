# Benchmark Methodology (Aether)

Date: 2026-12-20. Host: owner's Windows x64 machine.

This document defines how Aether benchmarks are run, what counts as a valid
measurement, and when a number may (or may not) be claimed. It exists because
the host is not pinned, not quiet, and not dedicated — timing results vary by
~2x between runs of identical code (see BENCHMARKS.md runs 1–3). No performance
claim is made from any single run.

## Benchmarks that exist

| Benchmark | Type | What it measures | File |
|---|---|---|---|
| `http1_parse_small_get` | Criterion timing | HTTP/1 parse of a 5-header keep-alive GET, no body | `benchmarks/benches/http_hotpath_bench.rs` |
| `http1_write_json_response` | Criterion timing | JSON head+body serialization into pre-sized `BytesMut` | `benchmarks/benches/http_hotpath_bench.rs` |
| `router_lookup_static` | Criterion timing | Radix trie static-route lookup (5 routes) | `benchmarks/benches/router_bench.rs` |
| `router_lookup_two_params` | Criterion timing | Radix trie two-param lookup (5 routes) | `benchmarks/benches/router_bench.rs` |
| `alloc_bench` | Allocation count | Heap allocs/op for parse + write (process-wide counting allocator) | `benchmarks/benches/alloc_bench.rs` |
| `parts_bench` | Allocation count | Heap allocs/op for `parts_from_view`, broken into raw_uri/path/header_store/request_id | `aether/benches/parts_bench.rs` |

Run all Criterion benchmarks:

```powershell
cd framework
cargo bench -p aether-benchmarks
```

Run allocation benchmarks separately:

```powershell
cargo bench -p aether-benchmarks --bench alloc_bench
cargo bench -p aether --bench parts_bench
```

## How to read a Criterion result

Criterion prints `[lower estimate upper]`. The estimate is the point estimate;
lower and upper bound the confidence interval. A later change is only "faster"
or "slower" if a rerun on a quiet host shows the estimate shift outside these
intervals *and* the change is the only thing that differed. A difference inside
them is noise.

Example of noise from three consecutive runs of identical code on this host:

| Benchmark | Run 1 estimate | Run 2 estimate | Run 3 estimate | Max swing |
|---|---|---|---|---|
| `http1_parse_small_get` | 1.1118 µs | 862.37 ns | 838.97 ns | ~24% |
| `http1_write_json_response` | 224.12 ns | 248.43 ns | 416.08 ns | ~86% |
| `router_lookup_static` | 178.01 ns | 211.31 ns | 216.96 ns | ~22% |
| `router_lookup_two_params` | 275.99 ns | 264.56 ns | 421.23 ns | ~53% |

Same binary, same code, three runs back to back. The deltas are larger than
any micro-optimization we could attribute. **Timing benchmarks on this host are
directional at best until a pinned, quiet host is available.**

Allocation counts (`alloc_bench`, `parts_bench`) are deterministic: 0.00 for
parse/write into pre-sized `BytesMut`, 4.00 for `parts_from_view` every run.

## What counts as a valid measurement

A number may be recorded as "measured" only if all of the following hold:

1. **Same binary, same code** for baseline and comparison — no unrelated changes
   between runs.
2. **Multiple runs** — at least 3 runs on a quiet host, reporting min/median/max
   across runs, not just one estimate.
3. **In-process alternating A/B** — the baseline and the changed code run in the
   same process, alternating iterations, so host noise affects both equally.
   Criterion alone does not do this across code changes; a custom harness or
   `black_box`-wrapped alternation is needed.
4. **No claim of superiority** — per governance ruling 2026-10-24, no performance
   superiority claim may be made without exit 0 on both `compare_arms.ps1` and
   `check_arms_run.ps1` on a quiet host.
5. **No throughput claims without measurement** — end-to-end RPS/latency vs
   competing frameworks is not measured; no such number exists in the record.

A number that does not meet these criteria is recorded as "not measured" or
"indicative" and is never used to justify a change.

## Allocation counting vs timing

Allocation counting is cheap, deterministic, and useful: it tells you *how many*
heap allocations happen per operation, independent of host load. Timing tells
you *how long*, which on this host is dominated by frequency scaling, background
load, and scheduler noise. Prefer allocation counts for attributing code changes;
use timing only for broad direction, never for precise delta claims.

## Cross-framework comparison

The comparator harness (`tools/compare_arms.ps1`) exists but was not executed
under conditions that support a claim. Before any cross-framework number is
recorded:

- Run with `-SelfArm` (same binary measured against itself) to establish the
  harness's own noise band.
- Run at least 3 reps per arm.
- Record p50/p99 latency, CPU per request, peak MB.
- If the self-arm delta is larger than every framework delta, no framework
  conclusion may be drawn (this is what happened in the calibrated run).

## Reproducing the baseline

```powershell
cd framework
# Criterion timing benchmarks (noisy on this host)
cargo bench -p aether-benchmarks
# Allocation benchmarks (deterministic)
cargo bench -p aether-benchmarks --bench alloc_bench
cargo bench -p aether --bench parts_bench
```

Results belong in `BENCHMARKS.md` with the run count, host condition, and
explicit "measured / indicative / not measured" label for every number.

## When to re-run

Re-run the full benchmark set after any change to:
- `aether/src/http2.rs` (response head/body path)
- `aether/src/http1.rs` or `http/src/parser.rs` (request parse path)
- `router/src/trie.rs` (lookup path)
- `aether/src/serve/dispatch.rs` (handler dispatch)
- `aether/src/request.rs` or `aether/src/extract.rs` (parameter access)
- `middleware/src/rate_limit.rs` (per-request middleware)

Re-run with `--all-features` and with no features; record both if they differ.
