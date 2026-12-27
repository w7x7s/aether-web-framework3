# Owner A/B measurement runbook (Aether vs Actix Web)

This is a preparation packet, **not a result and not a performance claim**. The measurement must be
run by the owner on a quiet host. Agents may prepare, execute permitted local checks and present
evidence; they must not present these numbers as owner-accepted due to a rule of the project vision.

## 1. Preconditions (all must hold before a run)

- The host is quiet: no other builds, fuzzing, browsers under load, or benchmarking concurrently.
  The load generator runs on the same box, so generator/CPU contention contaminates the row.
- The working tree is the exact tree to be judged. Record it before measuring:

```powershell
git rev-parse HEAD > framework\target\owner-ab-head.txt
git status --short > framework\target\owner-ab-status.txt
```

- Local correctness gates have passed on that tree: feature-matrix gate, `cargo fmt --all -- --check`,
  `cargo test --workspace`. A rejected build cannot be measured into a valid row.
- The comparators README under `framework/benchmarks/comparators/` holds the pre-declared reading
  bars. Do not change the bars after seeing the run.
- On Windows, `offered rate / connections` must stay at or below 500/s per connection; the chosen
  shapes below (3000/s over 8 and 64 connections) satisfy that bound.

## 2. Run (owner)

From the repository root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 `
  -Arms aether,aether_self,actix `
  -Connections 8,64 `
  -Rate 3000 `
  -Duration 8 `
  -Reps 5 `
  -SelfArm `
  -OutDir framework\target\compare-arms-owner-2026-12-19
```

`-SelfArm` measures Aether a second time under the `aether_self` label in the same session. That
delta is the harness's own zero: a framework delta smaller than it is not an effect. Without it the
script says the run is uncalibrated, and no conclusion may be drawn.

`-NoBuild` must **not** be used unless both binaries were built from the exact tree recorded in
step 1. A stale arm is a row describing a different program. The script writes `binaries.txt` with
SHA-256 hashes; keep it with the run.

### Pre-declared lower-load fallback

On a modest host, generator work is itself part of the machine's load. If a round is rejected for
jitter, re-run at **2550/s** (15% below 3000/s) with the *same* arms, shapes, duration and reps, and
declare that choice **before** reading any medians or deltas. Change only the offered rate; do not
drop a shape, a rep, or an arm to make a row pass. This is a workload change, so figures from the
two rates are not interchangeable and the round that is reported must name its rate.

A rate reduction is not a substitute for the harness's own zero: `aether_self` is the same binary
measured twice in the same round, and its band stays the yardstick for whether a framework delta
is an effect. The checker prints `HostCpu` as context for a rejected row; it does **not** reject a
run merely because the host was busy. A "keep the host quiet" line in this runbook is a
precondition for the person starting the run, never a verdict about the owner's machine.

## 3. Accept or reject the run

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\check_arms_run.ps1 `
  -RunDir framework\target\compare-arms-owner-2026-12-19 `
  -Reps 5 `
  -Arms aether,aether_self,actix
```

- Exit **0**: certifiable. Only then may medians and deltas be read.
- Exit **1**: rejected. Printed reasons name the broken bars. Do not read any table from it; re-run
  the whole round on a quieter host rather than deleting failing rows.
- Exit **2**: input missing or malformed. Fix the invocation, not the data.

The checker re-derives usability, CPU, peak memory, worker counts, verdicts and per-row evidence
files from the run's own raw records. Existence of a file proves nothing; the checker compares its
contents to the row.

## 4. Reading rule (only after exit 0)

The band is `|aether_self - aether| / aether` at the same shape, per metric. A competitor delta is
a **candidate** only when it is larger than that band in **each** shape (8 and 64 connections) and
has the same sign in both. This is an advisory yardstick from the comparators README, not a
statistical test; report it as such.

Candidate is not the same as accepted. Record:

- the exact command, `binaries.txt`, `rows.csv`, checker output and host conditions;
- which metrics cleared the band and which did not;
- whether the result is limited to this workload (fixed-rate JSON responses) or not.

## 5. Decision tree

- **Certified + candidate:** document the measured figures with the run directory and the advisory
  caveat. Only then may a performance statement be made, scoped to the measured workload.
- **Certified + no candidate:** record `INCONCLUSIVE`; no superiority claim.
- **Rejected:** record `BLOCKED` with the exact failing bar; do not edit criteria or rows.
- Any outcome: do not change the scheduler or runtime on this evidence alone. PROB-0037/0038
  require their own pre-registered real-serve-path criteria.

## 6. Limits

- Windows/MSVC only in this record; Linux parity (PROB-0012) is deferred to phase 2.
- The generator's 1 ms timer floor caps offered rate per connection on Windows; the script labels
  that as generator-capped, not as a server property.
- This runbook does not authorize commit, push, merge or history changes.
