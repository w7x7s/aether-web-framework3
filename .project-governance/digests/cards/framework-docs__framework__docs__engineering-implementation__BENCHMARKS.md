# Benchmark Baseline (Aether)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/BENCHMARKS.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.6 KiB, 114 line(s), sha256 `686ecad89c43`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19. Host: owner's Windows x64 machine. Profile: workspace `release` (fat LTO, one codegen unit). Tool: `cargo bench -p aether-benchmarks` (Criterion 0.5, default warmup/sample settings). Single run; not pinned; no server load involved. - `framework/docs/engineering-implementation/BENCHMARKS.md:3`

## Headings

- # Benchmark Baseline (Aether)
- ## How to read this
- ## Reproduce
- ## Later runs (same host, no pinning)
- ## Cross-framework comparator (first run, 2026-12-19)
- ## Cross-framework comparator (calibrated run, 2026-12-19)

## Key lines (verbatim)

- [decision] Aether sends two headers the others do not (`X-Request-ID` and the `charset` on content type), so it does strictly more response work in this row. - `framework/docs/engineering-implementation/BENCHMARKS.md:74`
- [number] Axum CPU 0.51x is outside it, but Axum's three reps were 371 / 148 / 461 us and the self arm's were 305 / 273 / 355 us - the per-rep spread is the whole story. - `framework/docs/engineering-implementation/BENCHMARKS.md:105`

## Decision coverage (verbatim)

### Benchmark Baseline (Aether) - `framework/docs/engineering-implementation/BENCHMARKS.md:1`

These are **baselines**, not improvements and not claims about throughput. - `framework/docs/engineering-implementation/BENCHMARKS.md:7`

### How to read this - `framework/docs/engineering-implementation/BENCHMARKS.md:16`

- The parse figure is for a 5-header keep-alive GET with no body; the write figure is a
  JSON head+body serialization. - `framework/docs/engineering-implementation/BENCHMARKS.md:18`

- Router lookups are in-process trie matches against a 5-route table. - `framework/docs/engineering-implementation/BENCHMARKS.md:20`

- A later change is only "faster" if a rerun on a quiet host shows a shift outside
  these intervals; a difference inside them is noise. - `framework/docs/engineering-implementation/BENCHMARKS.md:21`

- No A/B against another framework was run. The comparator arms
  (`benchmarks/comparators/*`) exist but were not executed here. - `framework/docs/engineering-implementation/BENCHMARKS.md:23`

### Later runs (same host, no pinning) - `framework/docs/engineering-implementation/BENCHMARKS.md:33`

**These runs cannot attribute anything.** The parse and write code did not change between
run 1 and run 2, yet both appear ~15% faster; the router code did change, yet appears
slower. Directions are inconsistent with the changes, so the differences are host noise
(frequency, background load, no pinning) until an in-process alternating A/B says
otherwise. No performance claim is made for any change in this log. - `framework/docs/engineering-implementation/BENCHMARKS.md:44`

### Cross-framework comparator (first run, 2026-12-19) - `framework/docs/engineering-implementation/BENCHMARKS.md:50`

- One rep, no `-SelfArm`, so nothing is calibrated against the harness's own zero
  (the script says so at the end of its own output). - `framework/docs/engineering-implementation/BENCHMARKS.md:72`

- Aether sends two headers the others do not (`X-Request-ID` and the `charset` on
  content type), so it does strictly more response work in this row. - `framework/docs/engineering-implementation/BENCHMARKS.md:74`

- Fixed-rate mode measures latency/CPU at equal load; it is not a ceiling. - `framework/docs/engineering-implementation/BENCHMARKS.md:76`

- This box is not pinned and the run is single-session. - `framework/docs/engineering-implementation/BENCHMARKS.md:77`

Conclusion: on this workload Aether is at parity with Actix and Axum within the
noise of one uncalibrated rep. No superiority claim; rerun with `-SelfArm` and more
reps before drawing a delta. - `framework/docs/engineering-implementation/BENCHMARKS.md:79`

### Cross-framework comparator (calibrated run, 2026-12-19) - `framework/docs/engineering-implementation/BENCHMARKS.md:83`

- Actix CPU 0.81x vs Aether is inside the 0.66x-1.00x self-noise band. - `framework/docs/engineering-implementation/BENCHMARKS.md:104`

- Axum CPU 0.51x is outside it, but Axum's three reps were 371 / 148 / 461 us and
  the self arm's were 305 / 273 / 355 us - the per-rep spread is the whole story. - `framework/docs/engineering-implementation/BENCHMARKS.md:105`

Conclusion: **no framework delta can be announced from this box's runs.** The
honest result is that the measurement environment (no pinning, frequency and
background variance) dominates. The next measurement step would be a pinned,
quiet host with many more reps, not a redesign based on these rows. - `framework/docs/engineering-implementation/BENCHMARKS.md:108`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Benchmark Baseline (Aether) | 1 | 1 |
| How to read this | 16 | 7 |
| Reproduce | 26 | 0 |
| Later runs (same host, no pinning) | 33 | 5 |
| Cross-framework comparator (first run, 2026-12-19) | 50 | 9 |
| Cross-framework comparator (calibrated run, 2026-12-19) | 83 | 7 |

per-file cap: 577 quoted decision lines

