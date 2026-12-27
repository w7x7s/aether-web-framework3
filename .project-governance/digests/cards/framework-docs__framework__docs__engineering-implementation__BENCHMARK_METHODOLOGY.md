# Benchmark Methodology (Aether)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.7 KiB, 126 line(s), sha256 `d5b45c4e6060`
- modified: 2026-12-20

## Gist (first paragraph, verbatim)

- Date: 2026-12-20. Host: owner's Windows x64 machine. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:3`

## Headings

- # Benchmark Methodology (Aether)
- ## Benchmarks that exist
- ## How to read a Criterion result
- ## What counts as a valid measurement
- ## Allocation counting vs timing
- ## Cross-framework comparison
- ## Reproducing the baseline
- ## When to re-run

## Key lines (verbatim)

- [decision] **No claim of superiority** — per governance ruling 2026-10-24, no performance superiority claim may be made without exit 0 on both `compare_arms.ps1` and `check_arms_run.ps1` on a quiet host. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:72`
- [decision] A number that does not meet these criteria is recorded as "not measured" or "indicative" and is never used to justify a change. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:78`
- [decision] Allocation counting is cheap, deterministic, and useful: it tells you *how many* heap allocations happen per operation, independent of host load. Timing tells you *how long*, which on this host is dominated by frequency scaling, background load, and scheduler noise. Prefer allocation counts for attributing code changes; use timing only for broad direction, never for precise delta claims. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:83`

## Decision coverage (verbatim)

### Benchmark Methodology (Aether) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:1`

Date: 2026-12-20. Host: owner's Windows x64 machine. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:3`

This document defines how Aether benchmarks are run, what counts as a valid
measurement, and when a number may (or may not) be claimed. It exists because
the host is not pinned, not quiet, and not dedicated — timing results vary by
~2x between runs of identical code (see BENCHMARKS.md runs 1–3). No performance
claim is made from any single run. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:5`

### Benchmarks that exist - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:11`

Run allocation benchmarks separately: - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:29`

### How to read a Criterion result - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:36`

Allocation counts (`alloc_bench`, `parts_bench`) are deterministic: 0.00 for
parse/write into pre-sized `BytesMut`, 4.00 for `parts_from_view` every run. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:57`

### What counts as a valid measurement - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:60`

A number may be recorded as "measured" only if all of the following hold: - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:62`

1. **Same binary, same code** for baseline and comparison — no unrelated changes
   between runs. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:64`

2. **Multiple runs** — at least 3 runs on a quiet host, reporting min/median/max
   across runs, not just one estimate. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:66`

3. **In-process alternating A/B** — the baseline and the changed code run in the
   same process, alternating iterations, so host noise affects both equally.
   Criterion alone does not do this across code changes; a custom harness or
   `black_box`-wrapped alternation is needed. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:68`

4. **No claim of superiority** — per governance ruling 2026-10-24, no performance
   superiority claim may be made without exit 0 on both `compare_arms.ps1` and
   `check_arms_run.ps1` on a quiet host. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:72`

5. **No throughput claims without measurement** — end-to-end RPS/latency vs
   competing frameworks is not measured; no such number exists in the record. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:75`

A number that does not meet these criteria is recorded as "not measured" or
"indicative" and is never used to justify a change. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:78`

### Allocation counting vs timing - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:81`

Allocation counting is cheap, deterministic, and useful: it tells you *how many*
heap allocations happen per operation, independent of host load. Timing tells
you *how long*, which on this host is dominated by frequency scaling, background
load, and scheduler noise. Prefer allocation counts for attributing code changes;
use timing only for broad direction, never for precise delta claims. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:83`

### Cross-framework comparison - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:89`

The comparator harness (`tools/compare_arms.ps1`) exists but was not executed
under conditions that support a claim. Before any cross-framework number is
recorded: - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:91`

- Run with `-SelfArm` (same binary measured against itself) to establish the
  harness's own noise band. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:95`

- Run at least 3 reps per arm. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:97`

- Record p50/p99 latency, CPU per request, peak MB. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:98`

- If the self-arm delta is larger than every framework delta, no framework
  conclusion may be drawn (this is what happened in the calibrated run). - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:99`

### Reproducing the baseline - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:102`

Results belong in `BENCHMARKS.md` with the run count, host condition, and
explicit "measured / indicative / not measured" label for every number. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:113`

### When to re-run - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:116`

- `aether/src/http2.rs` (response head/body path) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:119`

- `aether/src/http1.rs` or `http/src/parser.rs` (request parse path) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:120`

- `router/src/trie.rs` (lookup path) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:121`

- `aether/src/serve/dispatch.rs` (handler dispatch) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:122`

- `aether/src/request.rs` or `aether/src/extract.rs` (parameter access) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:123`

- `middleware/src/rate_limit.rs` (per-request middleware) - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:124`

Re-run with `--all-features` and with no features; record both if they differ. - `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md:126`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Benchmark Methodology (Aether) | 1 | 6 |
| Benchmarks that exist | 11 | 1 |
| How to read a Criterion result | 36 | 2 |
| What counts as a valid measurement | 60 | 16 |
| Allocation counting vs timing | 81 | 5 |
| Cross-framework comparison | 89 | 9 |
| Reproducing the baseline | 102 | 2 |
| When to re-run | 116 | 7 |

per-file cap: 577 quoted decision lines

