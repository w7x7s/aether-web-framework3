# Owner A/B measurement runbook (Aether vs Actix Web)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.3 KiB, 107 line(s), sha256 `5df142d69ecf`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- This is a preparation packet, **not a result and not a performance claim**. The measurement must be run by the owner on a quiet host. Agents may prepare, execute permitted local checks and present evidence; they must not present these numbers as owner-accepted due to a rule of the project vision. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:3`

## Headings

- # Owner A/B measurement runbook (Aether vs Actix Web)
- ## 1. Preconditions (all must hold before a run)
- ## 2. Run (owner)
- ### Pre-declared lower-load fallback
- ## 3. Accept or reject the run
- ## 4. Reading rule (only after exit 0)
- ## 5. Decision tree
- ## 6. Limits

## Key lines (verbatim)

- [decision] This is a preparation packet, **not a result and not a performance claim**. The measurement must be run by the owner on a quiet host. Agents may prepare, execute permitted local checks and present evidence; they must not present these numbers as owner-accepted due to a rule of the project vision. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:3`
- [decision] Local correctness gates have passed on that tree: feature-matrix gate, `cargo fmt --all -- --check`, `cargo test --workspace`. A rejected build cannot be measured into a valid row. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:18`
- [decision] The comparators README under `framework/benchmarks/comparators/` holds the pre-declared reading bars. Do not change the bars after seeing the run. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:20`
- [decision] On Windows, `offered rate / connections` must stay at or below 500/s per connection; the chosen shapes below (3000/s over 8 and 64 connections) satisfy that bound. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:22`

## Decision coverage (verbatim)

### Owner A/B measurement runbook (Aether vs Actix Web) - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:1`

This is a preparation packet, **not a result and not a performance claim**. The measurement must be
run by the owner on a quiet host. Agents may prepare, execute permitted local checks and present
evidence; they must not present these numbers as owner-accepted due to a rule of the project vision. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:3`

## 1. Preconditions (all must hold before a run) - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:7`

- The host is quiet: no other builds, fuzzing, browsers under load, or benchmarking concurrently.
  The load generator runs on the same box, so generator/CPU contention contaminates the row. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:9`

- The working tree is the exact tree to be judged. Record it before measuring: - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:11`

- Local correctness gates have passed on that tree: feature-matrix gate, `cargo fmt --all -- --check`,
  `cargo test --workspace`. A rejected build cannot be measured into a valid row. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:18`

- The comparators README under `framework/benchmarks/comparators/` holds the pre-declared reading
  bars. Do not change the bars after seeing the run. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:20`

- On Windows, `offered rate / connections` must stay at or below 500/s per connection; the chosen
  shapes below (3000/s over 8 and 64 connections) satisfy that bound. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:22`

### 2. Run (owner) - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:25`

From the repository root: - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:27`

`-SelfArm` measures Aether a second time under the `aether_self` label in the same session. That
delta is the harness's own zero: a framework delta smaller than it is not an effect. Without it the
script says the run is uncalibrated, and no conclusion may be drawn. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:40`

`-NoBuild` must **not** be used unless both binaries were built from the exact tree recorded in
step 1. A stale arm is a row describing a different program. The script writes `binaries.txt` with
SHA-256 hashes; keep it with the run. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:44`

### Pre-declared lower-load fallback - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:48`

On a modest host, generator work is itself part of the machine's load. If a round is rejected for
jitter, re-run at **2550/s** (15% below 3000/s) with the *same* arms, shapes, duration and reps, and
declare that choice **before** reading any medians or deltas. Change only the offered rate; do not
drop a shape, a rep, or an arm to make a row pass. This is a workload change, so figures from the
two rates are not interchangeable and the round that is reported must name its rate. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:50`

A rate reduction is not a substitute for the harness's own zero: `aether_self` is the same binary
measured twice in the same round, and its band stays the yardstick for whether a framework delta
is an effect. The checker prints `HostCpu` as context for a rejected row; it does **not** reject a
run merely because the host was busy. A "keep the host quiet" line in this runbook is a
precondition for the person starting the run, never a verdict about the owner's machine. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:56`

### 3. Accept or reject the run - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:62`

- Exit **0**: certifiable. Only then may medians and deltas be read. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:71`

- Exit **1**: rejected. Printed reasons name the broken bars. Do not read any table from it; re-run
  the whole round on a quieter host rather than deleting failing rows. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:72`

- Exit **2**: input missing or malformed. Fix the invocation, not the data. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:74`

The checker re-derives usability, CPU, peak memory, worker counts, verdicts and per-row evidence
files from the run's own raw records. Existence of a file proves nothing; the checker compares its
contents to the row. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:76`

### 4. Reading rule (only after exit 0) - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:80`

Candidate is not the same as accepted. Record: - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:87`

- the exact command, `binaries.txt`, `rows.csv`, checker output and host conditions; - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:89`

- which metrics cleared the band and which did not; - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:90`

- whether the result is limited to this workload (fixed-rate JSON responses) or not. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:91`

## 5. Decision tree - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:93`

- **Certified + candidate:** document the measured figures with the run directory and the advisory
  caveat. Only then may a performance statement be made, scoped to the measured workload. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:95`

- **Certified + no candidate:** record `INCONCLUSIVE`; no superiority claim. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:97`

- **Rejected:** record `BLOCKED` with the exact failing bar; do not edit criteria or rows. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:98`

- Any outcome: do not change the scheduler or runtime on this evidence alone. PROB-0037/0038
  require their own pre-registered real-serve-path criteria. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:99`

### 6. Limits - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:102`

- Windows/MSVC only in this record; Linux parity (PROB-0012) is deferred to phase 2. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:104`

- The generator's 1 ms timer floor caps offered rate per connection on Windows; the script labels
  that as generator-capped, not as a server property. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:105`

- This runbook does not authorize commit, push, merge or history changes. - `framework/docs/OWNER_AB_MEASUREMENT_RUNBOOK.md:107`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Owner A/B measurement runbook (Aether vs Actix Web) | 1 | 3 |
| 1. Preconditions (all must hold before a run) | 7 | 9 |
| 2. Run (owner) | 25 | 7 |
| Pre-declared lower-load fallback | 48 | 10 |
| 3. Accept or reject the run | 62 | 7 |
| 4. Reading rule (only after exit 0) | 80 | 4 |
| 5. Decision tree | 93 | 6 |
| 6. Limits | 102 | 4 |

per-file cap: 577 quoted decision lines

