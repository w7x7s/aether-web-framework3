# Scheduling Policy Comparison — Measured Results

**Measured 2026-11-08.** Host: Windows 10 (10.0.26200), x64, release profile (`lto = "fat"`,
`codegen-units = 1`). Every table in the first five sections is the verbatim numeric output of
the command in "How to reproduce"; nothing is estimated, projected, or hand-picked. The
2026-10-18 measurement and its 2026-10-19 addendum are preserved, dated, at the end of this
page — they describe an earlier engine and are **not** comparable row-for-row with the tables
here ("Regime change" quantifies the difference and attributes it).

## How to reproduce

```text
cd framework
cargo run -p aether-benchmarks --bin sched_compare --release            # 400 jobs, 12 seeds
cargo run -p aether-benchmarks --bin sched_compare --release 400 12     # explicit arguments
cargo test  -p aether-scheduler                                        # 57 tests across 8 targets
cargo test  -p aether-tests --test scheduling                          # 18 wire tests
```

- The binary takes `[job_count] [seed_count]` and defaults to 400 and 12.
- The fixed-seed tables print the document's original seeds (7/5/3/9) for exact reproduction;
  the aggregate and head-to-head sections sweep seeds 1..=12, because one seed cannot separate
  a policy difference from arrival-pattern noise.
- Earlier revisions of this page printed `cargo test -p aether --test scheduling`. That
  command does not exist: the target lives in the `aether-tests` package, and the `aether`
  package answers `error: no test target named 'scheduling' in 'aether' package` (verified
  2026-11-08). The wire tests are real HTTP over a real socket; they bound concurrency and
  prove 503 overflow, cancellation and drain, but they produce no percentile table.
- Test counts re-derived 2026-11-08 from the per-target `test result:` lines:
  `aether-scheduler` = **57** (11 unit + `engine` 21 + `sim` 9 + `pump_head_of_line` 8 +
  `memory_reprice` 4 + `policy_extension` 2 + `stress` 2, plus one empty doc-test target);
  `aether-tests --test scheduling` = **18**. Re-derive either figure rather than quoting
  this paragraph: the counts move as tests are added.

## What is measured, and what is not

The simulator (`framework/scheduler/src/sim.rs`) is a discrete-event, virtual-clock model of
the **divisible** job class only:

- All policies see byte-for-byte identical seeded workloads (SplitMix64; verified by the
  `workload_is_reproducible_byte_for_byte` test).
- Identical fixed resources for every policy: 3 divisible execution slots, queue bound 64,
  starvation guard 1500 ms, adapt interval 100 ms, memory budget `Work::MAX / 2` (effectively
  unlimited, so the memory refusal path is not exercised here).
- Admission is deliberately not free: `pump` examines at most `ADMISSION_SCAN_WINDOW = 32`
  queued jobs per call (`framework/scheduler/src/engine.rs:204`), rotating
  `admission_cursor` so a deep pile of unfittable jobs cannot hide the rest of the queue
  forever (`framework/scheduler/src/engine.rs:410-411`). With a queue bound of 64 this cap is live, and the
  "Regime change" section measures what it costs in latency.
- Each job has a hidden execution rate (8–30 work/ms). The engine never sees the rate; it
  only receives measured `(work, elapsed)` slice reports, exactly like the real driver.
- Latency is time-in-system (arrival → completion) in virtual milliseconds.
- `small` = total work < 800, `large` = ≥ 800 (generator's large-band floor).

**Not covered by these numbers** (see Limitations): indivisible HTTP handler/connection
traffic, real CPU/RAM usage, and network effects. The wire tests cover the serve path's
correctness, not its percentile latency.

## Definitions

- **done / rej** — jobs completed / rejected at admission. `done + rej` always equals the
  workload size (asserted by `every_job_is_accounted_for_exactly_once`).
- **TAT** — turnaround (time in system) percentiles across all completed jobs.
- **max start wait** — worst-case time from arrival to a job's first granted slice.
- **starv. promos** — admissions forced early by the starvation guard.
- **work served** — abstract work units actually finished: slice reports plus the unreported
  remainder of completed jobs. A rejected job bills nothing, which is the difference between
  this column and the pre-2026-10-20 `thr.` column that billed generated work.
- **thr. work/s** — `work served ÷ makespan`. It is a goodput of finished work, **not** a
  request rate, and it is not comparable to the `thr. work/s` printed by the dated tables at
  the bottom of this page, which used the old generated-work formula.
- **cap. changes** — resource-capacity adaptations performed during the run. Always 0 here:
  the divisible-slot pool is a static budget in this simulation (see Limitations).
- **class promos** — jobs whose classification changed (Unknown→Large, Large→…) as the
  baseline and per-job estimates converged.
- **slices/large** — average number of preemption slices a large job required. FIFO runs a
  job to completion and therefore reads 1.0 by construction; a high value is not a cost in
  itself, it is what buys the completion advantage over FIFO.

## 1. Fixed seeds (400 jobs) — verbatim

One seed per scenario. These rows reproduce a specific draw and are **not** evidence about
which policy is better — the 12-seed aggregate in §2 is. They are kept because they are
exactly reproducible and because earlier published readings used these seeds.

### mixed-steady (seed 7)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | work served | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 334 | 66 | 439.8 | 337 | 1241 | 1703 | 1703 | 1433 | 1807 | 7 | 3236 | 131573 | 40659 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 348 | 52 | 359.9 | 253 | 1028 | 1457 | 1457 | 1142 | 1749 | 2 | 3117 | 145607 | 46714 | 0 | 0 | 64 | 30.5 |
| DeficitRR | 348 | 52 | 359.9 | 253 | 1028 | 1457 | 1457 | 1142 | 1749 | 2 | 3117 | 145607 | 46714 | 0 | 0 | 64 | 30.5 |
| AdaptiveTree | 364 | 36 | 345.7 | 227 | 1135 | 1533 | 1636 | 1179 | 1780 | 6 | 3148 | 150665 | 47861 | 0 | 102 | 64 | 17.6 |

At this seed AdaptiveTree completes the most jobs (364 vs 348) with the best mean (345.7 vs
359.9) and p50 (227 vs 253), and RoundRobin has the better tail (p95 1028 vs 1135, p99 1457 vs
1533, small p99 1457 vs 1636) and the shorter makespan (3117 vs 3148). The two are close; the
seed decides the tail.

### burst (seed 5)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | work served | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 255 | 145 | 591.8 | 504 | 1660 | 2026 | 2023 | 2217 | 2022 | 17 | 3001 | 119274 | 39745 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 299 | 101 | 479.0 | 331 | 1473 | 2295 | 1987 | 2750 | 2561 | 14 | 3282 | 142970 | 43562 | 0 | 0 | 64 | 30.5 |
| DeficitRR | 299 | 101 | 479.0 | 331 | 1473 | 2295 | 1987 | 2750 | 2561 | 14 | 3282 | 142970 | 43562 | 0 | 0 | 64 | 30.5 |
| AdaptiveTree | 304 | 96 | 494.4 | 351 | 1565 | 2382 | 2133 | 2555 | 2379 | 15 | 3309 | 148609 | 44911 | 0 | 84 | 64 | 19.3 |

Under saturation the queue is pinned at 64 for every policy and rejections are unavoidable.
AdaptiveTree sheds the fewest jobs (304 done vs 299) and has the better large-job p99 (2555 vs
2750) and max start wait (2379 vs 2561); RoundRobin wins the mean (479.0 vs 494.4) and p99
(2295 vs 2382).

### large-heavy (seed 3, 30% large)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | work served | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 193 | 207 | 933.1 | 611 | 2601 | 3104 | 3104 | 2889 | 3236 | 46 | 3647 | 164002 | 44969 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 188 | 212 | 1026.7 | 839 | 2705 | 3622 | 3632 | 2485 | 3714 | 49 | 4035 | 176623 | 43773 | 0 | 0 | 64 | 28.6 |
| DeficitRR | 188 | 212 | 1026.7 | 839 | 2705 | 3622 | 3632 | 2485 | 3714 | 49 | 4035 | 176623 | 43773 | 0 | 0 | 64 | 28.6 |
| AdaptiveTree | 199 | 201 | 899.8 | 709 | 2448 | 2721 | 2982 | 2497 | 3268 | 35 | 3356 | 160555 | 47841 | 0 | 79 | 64 | 17.2 |

At this seed AdaptiveTree has the most completions (199 vs 188), the best mean (899.8 vs
1026.7), p95, p99 and small p99, and the fewest starvation promotions (35 vs 49). FIFO has a
slightly shorter max start wait (3236 vs 3268) and RoundRobin the marginally better large-job
p99 (2485 vs 2497).

### unknown-heavy (seed 9, 60% of jobs hide their size)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | work served | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 278 | 122 | 514.9 | 291 | 1560 | 2023 | 2023 | 2407 | 2196 | 16 | 3201 | 101081 | 31578 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 389 | 11 | 263.3 | 177 | 781 | 1058 | 1106 | 1058 | 2192 | 1 | 3195 | 138632 | 43390 | 0 | 0 | 64 | 27.2 |
| DeficitRR | 389 | 11 | 263.3 | 177 | 781 | 1058 | 1106 | 1058 | 2192 | 1 | 3195 | 138632 | 43390 | 0 | 0 | 64 | 27.2 |
| AdaptiveTree | 374 | 26 | 361.3 | 239 | 1129 | 1576 | 1643 | 1244 | 1921 | 7 | 3345 | 145469 | 43488 | 0 | 115 | 64 | 20.9 |

At this seed RoundRobin is clearly better on completions (389 vs 374), mean and every
percentile; AdaptiveTree has the shorter max start wait (1921 vs 2192). FIFO collapses because
an unknown-size large job head-blocks the queue (278 done vs 389).

## 2. Aggregate over seeds 1..=12 (400 jobs per scenario)

The group separator lines the binary prints between scenarios are dropped here so the table
renders as one; every number is verbatim.

| scenario | policy | done mean | done min..max | TAT mean avg ms | p99 avg ms | small p99 avg ms | large p99 avg ms | served work avg | slices/large avg |
|---|---|---|---|---|---|---|---|---|---|
| mixed-steady | FIFO | 344.8 | 286..400 | 346.1 | 1517 | 1454 | 1646 | 122228 | 1.0 |
| mixed-steady | RoundRobin | 354.7 | 303..400 | 311.3 | 1434 | 1452 | 1209 | 126884 | 29.0 |
| mixed-steady | DeficitRR | 354.7 | 303..400 | 311.3 | 1434 | 1452 | 1209 | 126884 | 29.0 |
| mixed-steady | AdaptiveTree | 352.3 | 301..400 | 310.7 | 1429 | 1444 | 1315 | 127315 | 19.8 |
| burst | FIFO | 302.1 | 250..400 | 478.8 | 1887 | 1856 | 1921 | 128821 | 1.0 |
| burst | RoundRobin | 329.4 | 269..400 | 407.1 | 1774 | 1706 | 1949 | 143006 | 28.6 |
| burst | DeficitRR | 329.4 | 269..400 | 407.1 | 1774 | 1706 | 1949 | 143006 | 28.6 |
| burst | AdaptiveTree | 323.3 | 276..400 | 412.4 | 1790 | 1737 | 1833 | 139626 | 19.1 |
| large-heavy | FIFO | 181.6 | 137..226 | 1045.1 | 3188 | 3160 | 3168 | 163981 | 1.0 |
| large-heavy | RoundRobin | 183.8 | 160..207 | 999.5 | 3149 | 3132 | 2957 | 166376 | 28.2 |
| large-heavy | DeficitRR | 183.8 | 160..207 | 999.5 | 3149 | 3132 | 2957 | 166376 | 28.2 |
| large-heavy | AdaptiveTree | 187.7 | 164..215 | 979.3 | 3141 | 3118 | 3073 | 173073 | 19.1 |
| unknown-heavy | FIFO | 232.8 | 163..323 | 759.9 | 2643 | 2637 | 2470 | 93168 | 1.0 |
| unknown-heavy | RoundRobin | 338.2 | 278..391 | 388.6 | 1717 | 1691 | 1676 | 140840 | 28.7 |
| unknown-heavy | DeficitRR | 338.2 | 278..391 | 388.6 | 1717 | 1691 | 1676 | 140840 | 28.7 |
| unknown-heavy | AdaptiveTree | 334.4 | 266..400 | 398.7 | 1694 | 1638 | 1817 | 140178 | 20.5 |

## 3. Head-to-head: AdaptiveTree against each baseline, seeds 1..=12

W/T/L = AdaptiveTree better / equal / worse than the baseline on that metric, over the 12
seeds. The group separators are dropped for rendering; every count is verbatim.

| scenario | baseline | done W/T/L | TAT mean W/T/L | p99 W/T/L |
|---|---|---|---|---|
| mixed-steady | FIFO | 7/1/4 | 8/0/4 | 9/0/3 |
| mixed-steady | RoundRobin | 4/1/7 | 5/0/7 | 5/0/7 |
| mixed-steady | DeficitRR | 4/1/7 | 5/0/7 | 5/0/7 |
| burst | FIFO | 8/1/3 | 8/0/4 | 6/0/6 |
| burst | RoundRobin | 4/2/6 | 4/0/8 | 5/0/7 |
| burst | DeficitRR | 4/2/6 | 4/0/8 | 5/0/7 |
| large-heavy | FIFO | 9/0/3 | 9/0/3 | 6/0/6 |
| large-heavy | RoundRobin | 7/0/5 | 7/0/5 | 4/0/8 |
| large-heavy | DeficitRR | 7/0/5 | 7/0/5 | 4/0/8 |
| unknown-heavy | FIFO | 12/0/0 | 12/0/0 | 12/0/0 |
| unknown-heavy | RoundRobin | 5/0/7 | 6/0/6 | 5/0/7 |
| unknown-heavy | DeficitRR | 5/0/7 | 6/0/6 | 5/0/7 |

Totals over the 48 seed pairs:

- **AdaptiveTree vs FIFO** — done 36/2/10, TAT mean 37/0/11, p99 33/0/15. FIFO is beaten on
  completions in three scenarios out of four and swept in unknown-heavy.
- **AdaptiveTree vs RoundRobin** (and identically vs DeficitRR) — done 20/3/25, TAT mean
  22/0/26, p99 19/0/29. AdaptiveTree wins fewer seeds than it loses on all three metrics.

## 4. What the data actually shows

1. **FIFO remains the policy the design exists to replace.** It loses completions in every
   scenario (e.g. unknown-heavy 232.8 vs 338.2 done) and its p99 is the worst or near-worst
   everywhere. Its one structural property — run-to-completion, `slices/large = 1.0` — is
   exactly what head-blocks a large job behind small ones.
2. **AdaptiveTree does not reliably beat RoundRobin on the current engine.** Across the 12-seed
   means the differences are small and change sign by scenario: AdaptiveTree better on
   large-heavy (done +3.9, mean −20.2 ms, p99 −8 ms) and mixed-steady p99 (1429 vs 1434),
   RoundRobin better on burst (done +6.1, mean −5.3 ms) and unknown-heavy (done +3.8, mean
   −10.1 ms). The seed-level tally (§3) is the honest summary: 20 wins vs 25 losses on
   completions, 22 vs 26 on mean, 19 vs 29 on p99. This page previously claimed AdaptiveTree
   "wins clearly on steady mixed load"; that was true of the pre-window engine, not of this
   one.
3. **The one consistent structural difference is dispatch efficiency.** AdaptiveTree needs
   19.1–20.5 slices per large job where RoundRobin and DeficitRR need 28.2–29.0 — 29–33 %
   fewer dispatches in every scenario and on every seed set. In the real driver each avoided
   slice also avoids an engine wake-up, grant bookkeeping and a per-slice report.
4. **DeficitRR is numerically identical to RoundRobin in all 48 seeds and all metrics, and
   that is structural, not a harness accident.** The simulator grants
   `work = quota.min(remaining)` (`framework/scheduler/src/sim.rs`), so a grant is
   under-consumed only on the completing slice, and `on_complete` clears the bank. A generator
   that always consumes its grant cannot distinguish the two policies. This says nothing
   about their behaviour under a driver that stops mid-quantum.
5. **`work served` is not a quality score.** RoundRobin and AdaptiveTree serve more work than
   FIFO mainly because they complete more jobs; a policy that rejects or starves jobs cannot
   serve their work. Read `done` first and treat the column as an accounting check (it is
   pinned by `throughput_reports_finished_work_not_generated_work`).

## 5. Regime change: why these numbers differ from the 2026-10-18/19 tables

The difference is not noise and not the 2026-10-20 defect fixes. It is the **bounded admission
walk** (`ADMISSION_SCAN_WINDOW = 32`, `framework/scheduler/src/engine.rs:204`).

Evidence, all on exported trees with the comparison binary:

- Every fixed-seed row of the 2026-10-18 tables, and every AdaptiveTree "after" row of the
  2026-10-19 addendum, reproduces **exactly** on a tree whose only difference is
  `ADMISSION_SCAN_WINDOW = usize::MAX / 2` (i.e. examine the whole queue).
- The repository's first commit `1116e1a` and that unbounded tree agree in all 12 aggregated
  rows (AdaptiveTree and RoundRobin × done/mean/p99 × 4 scenarios).
- `51bba9b`, `462472d`, `0d7a371`, `f909c78` and HEAD agree with each other — so the four
  defect fixes, the rotation-index fix and every later scheduler change move none of these
  rows.
- Therefore the published October numbers are what the engine measures when admission is
  unbounded at these queue depths, and the current numbers are what it measures with the
  32-of-64 window.

Before → after, 12-seed means (unbounded → bounded). DeficitRR mirrors RoundRobin exactly.

| scenario | policy | done mean | TAT mean avg ms | p99 avg ms |
|---|---|---|---|---|
| mixed-steady | FIFO | 337.8 → 344.8 | 362.5 → 346.1 | 818 → 1517 |
| mixed-steady | RoundRobin | 361.5 → 354.7 | 309.9 → 311.3 | 735 → 1434 |
| mixed-steady | AdaptiveTree | 366.8 → 352.3 | 294.2 → 310.7 | 706 → 1429 |
| burst | FIFO | 294.4 → 302.1 | 495.2 → 478.8 | 986 → 1887 |
| burst | RoundRobin | 317.0 → 329.4 | 432.3 → 407.1 | 938 → 1774 |
| burst | AdaptiveTree | 318.8 → 323.3 | 416.1 → 412.4 | 903 → 1790 |
| large-heavy | FIFO | 178.5 → 181.6 | 1044.9 → 1045.1 | 1751 → 3188 |
| large-heavy | RoundRobin | 191.2 → 183.8 | 993.4 → 999.5 | 1697 → 3149 |
| large-heavy | AdaptiveTree | 194.1 → 187.7 | 964.7 → 979.3 | 1647 → 3141 |
| unknown-heavy | FIFO | 235.4 → 232.8 | 788.0 → 759.9 | 1590 → 2643 |
| unknown-heavy | RoundRobin | 335.2 → 338.2 | 394.5 → 388.6 | 902 → 1717 |
| unknown-heavy | AdaptiveTree | 337.3 → 334.4 | 406.1 → 398.7 | 943 → 1694 |

The window trades tail latency for bounded pump work: mean turnaround is essentially unchanged
(between −17 ms and +3 ms), completions move by a few percent, and **p99 roughly doubles in
every scenario for every policy** — small-job p99 suffers most (mixed-steady RoundRobin 652 →
1452). AdaptiveTree's seed-level record against RoundRobin collapses with it:

| scenario | done W/T/L | TAT mean W/T/L | p99 W/T/L |
|---|---|---|---|
| mixed-steady | 10/1/1 → 4/1/7 | 11/0/1 → 5/0/7 | 8/0/4 → 5/0/7 |
| burst | 7/2/3 → 4/2/6 | 10/0/2 → 4/0/8 | 9/0/3 → 5/0/7 |
| large-heavy | 8/1/3 → 7/0/5 | 8/0/4 → 7/0/5 | 7/0/5 → 4/0/8 |
| unknown-heavy | 9/0/3 → 5/0/7 | 4/0/8 → 6/0/6 | 5/0/7 → 5/0/7 |

(unbounded → bounded, AdaptiveTree vs RoundRobin, seeds 1..=12.)

This page does **not** change the constant. The window's benefit — policy work per `pump` is
bounded — is a real-time property this virtual-clock simulator does not measure, so the
trade-off is registered as an open problem with pre-declared confirm/refute criteria rather
than "fixed" on the strength of a tail-latency number alone (owner policy: a performance
change needs an owner-run measurement). If it is confirmed and the window changes, the tables
above are regenerated with the command in "How to reproduce".

### The serve-path A/B for PROB-0037

The measurement the ruling waits for is `framework/tools/admission_ab.ps1`. It exports the
workspace twice to the directory given as `-ExportDir` (outside the repository, per the isolation
rule), replaces `ADMISSION_SCAN_WINDOW` with `usize::MAX / 2` in the second copy only, refuses to
continue unless the trees hash equal everywhere except that one file and the two binaries then
report the constants they were built with, and runs both arms under one open-loop load with the
arm order rotated per rep. The serving binary is
`framework/tests/examples/sched_serve.rs` — the shipped serve path plus `/ping`, `/tail` and
`/sched-stats`, with `PolicyKind::AdaptiveTree` and a fixed handler-slot count on both arms — and
`load_arm.ps1` records host CPU and the server's RSS around each rep. The run is refused unless
each bounded rep records a scan-window halt with its own peak queue above the window, and the
unbounded arm records no halt: on a queue that never reaches the window the two arms are the same
schedule, and their percentiles answer nothing.
The probe also carries the walk's own work count: a live position the walk examines makes one
`try_admit`, a refusal is `skipped_unfit`, so `(skipped_unfit + admitted) / admitted` is the
admission work per admitted request — the quantity the constant bounds, counted rather than
sampled, and printed beside the cpu/req the harness samples. A stale index entry (the order
snapshot names a job that is gone) is examined without an attempt and counted in neither, so this
is attempts per admission, a lower bound on examinations per admission. The count is exact inside
one rep but not across two: the queue depth and the arrival phase differ between runs, so it is
read against the `-Self` work column exactly as the percentiles are read against theirs.

Two load shapes are supported. At `-HeavyMs 0` (the default) the stall is the only source of
handler cost, so every queued request costs the same once it starts. `-HeavyMs 30 -HeavyEvery 20`
adds a heavier class as a property of the *request*: the generator is handed twenty URLs per cycle,
nineteen `/tail` and one `/tail?slow=1`, and the slow one holds its slot for 30 ms whenever it runs,
at `max` against any stall already in effect. The class is carried by the URL rather than decided at
the handler's start instant, because a cost that depends on when a job starts cannot be compared
across admission orders: every job queued at one moment would receive the same hold, leaving the
queue one cost to permute, and the same request would cost differently in the two arms, so the
schedule itself — not only its order — would depend on the scheduler under test. With the class in
the URL both arms are served the same work in the same order, and only admission order varies.
`/sched-stats` reports how many heavy requests each arm served; a per-rep gate refuses a rep whose
count falls more than `ceil(connections / HeavyEvery)` requests plus 1% of the schedule below its
own `scheduled=` line divided by `-HeavyEvery` — one request per connection may still be in flight
when the server stops, and 1% of sends may fail under the generator's delivery bar — and a per-rep
gate refuses a pair whose two arms differ by more than 3% of the larger; otherwise the delta would
price the mix rather than the admission order.

The frequency and the size of the heavy class are not free: both raise the mean hold a request
costs its slot, and the tool refuses a shape whose modelled occupancy exceeds 0.6. A request holds
its slot for the handler's own service time — 0.31 ms, bracketed on 2026-11-09 by a stall-free run
at 2000/s over 128 connections, arm p50 328-401 µs with 213-272 µs of server CPU per request — plus
the stall it lands in, plus its share of the heavy class. On the defaults that puts one in twenty at
30 ms at 0.51 of the eight slots busy at 1200/s, with the stall-only queue depth unchanged, and one
in ten at 0.73; an agent pilot at that mix lost delivery on one unbounded rep on 2026-11-09. The
handler term was absent until the same day, and its absence let a 3000/s two-slot shape through at a
modelled 0.60 when the corrected model holds 1.07 — that shape then lost one rep of four to a
saturated queue (PROB-0038). The bar was lowered from 0.8 rather than moved to the edge of the model,
and the walk's own per-pump work is still outside it: a shape above the bar is refused before two
release builds are spent on a block that would be a saturation experiment.

```powershell
# noise floor at the heavy shape: nothing is patched, one binary serves both arms
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Self -Reps 3 -HeavyMs 30 -HeavyEvery 20
# the A/B itself at the shape whose queue holds work of differing cost
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Reps 5 -HeavyMs 30 -HeavyEvery 20 -ExportDir $env:TEMP\admission-ab-heavy-1 -OutDir framework\target\admission-ab-heavy-2026-11-09
# the stall-only control: uniform handler cost, and the run that should print a null
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Reps 5 -ExportDir $env:TEMP\admission-ab-control-1 -OutDir framework\target\admission-ab-control-2026-11-09
```

What that experiment can show is decided by the code, not by the run. The serving path admits
handler jobs, indivisible by contract (`framework/aether/src/serve.rs:990-1001`,
`framework/scheduler/src/job.rs:12`), and on the stall-only shape every one of them costs the
same — so the bounded and unbounded walks differ only in which of several identical jobs a pump
admits first, and the queue they share is blocked by the handler slots rather than by admission
order. The sweep above is the opposite case: it admits divisible jobs only
(`framework/scheduler/src/sim.rs:210`), with cost spanning roughly 0.2 ms to 600 ms across three
slots and a 64-job queue (`framework/scheduler/src/sim.rs:100`,
`framework/scheduler/src/sim.rs:165`), so a job the rotating cursor skips waits behind hundreds of
milliseconds of other work. A null on the stall-only shape therefore says the served shape never
reached the regime the table above prices; it is not a refutation of that table, and it is not a
confirmation of the window either.

The heavy shape reaches the queue's regime but not the simulator's scale, and that bound is also
in the code. The walk examines `ADMISSION_SCAN_WINDOW` positions from a rotating cursor and
advances the cursor by exactly the positions it examined
(`framework/scheduler/src/engine.rs:410-411`, `framework/scheduler/src/engine.rs:457`), so a
queued job is examined again within
`ceil(n / 32)` pumps for a queue of depth `n`. The generator keeps one request in flight per
connection, which caps `n` at `connections - slots` — 120 at the defaults — so no served request
can be deferred by more than three pumps' admissions. The simulator's cost comes from a 64-job
queue behind three divisible slots, where a skipped job waits for a whole pass of jobs. Reaching
that many passes on the serve path would need far more admissions per pump than the eight slots or
a queue far deeper than 128 connections can hold; lengthening the stall to deepen the queue costs
occupancy quadratically and the tool refuses a shape whose mean occupancy exceeds 0.6. The heavy
class therefore prices the mechanism — one queued job in twenty costs 30 ms while the rest cost only
the handler's own service time, so a turn is worth waiting for — without claiming to reproduce the
simulator's magnitude.
Its own gate is the same one the regime needs: a rep whose `peak_queue` never exceeded 32 and whose
walk never halted at the bound is refused, because connection admission walks the same queue and a
halt it produced alone would say nothing about the load this shape builds.

No serve-path result is recorded on this page: the confirm/refute criteria were declared before
the run and the ruling is the owner's. Once an owner-run result exists it is recorded in the
governance track records, and this section is corrected to point at it.

## Limitations (read before drawing conclusions)

- **Virtual, divisible-only simulation.** These numbers characterize scheduling logic, not the
  HTTP serve path. Real wall-clock latency, TCP behaviour, handler panic isolation and
  timeouts are verified separately by `framework/tests/tests/scheduling.rs` (18 wire tests on
  2026-11-08, all passing); those tests bound concurrency and prove 503 overflow,
  cancellation and drain, but they produce no percentile tables.
- **CPU and memory usage were not measured by the simulator.** The engine reports
  `peak_queue`, grants and slice counts; OS-level CPU/RSS comparison would require running the
  real server under load per policy. The serve path is measured for the admission-window A/B
  (`framework/tools/admission_ab.ps1` records host CPU and the server's RSS around each rep),
  but per-policy CPU/RSS under live load is still not measured.
- **`cap. changes` is 0 everywhere by design**: the divisible-slot pool is a static budget
  (design §6 trade-off) and the simulated handler floor equals the pool, so the adaptive
  resource manager never acts. Its shrink/grow hysteresis is instead verified by the
  deterministic unit test `resources_shrink_slowly_and_recover_additively`.
- **Baseline contamination in large-heavy loads:** excluding large jobs from the baseline (a
  deliberate design rule) makes the baseline — and thus the first quota — conservative when a
  third of the load is large. A second, large-class-relative reference is a possible
  improvement; it is not implemented.
- **One generator, 12 seeds.** The sweep is wide enough to show that AdaptiveTree's advantage
  over RoundRobin is not robust, but it is still one arrival model per scenario. A different
  generator could order the two policies differently.
- **The simulator cannot exercise a driver that stops mid-quantum**, which is exactly the case
  where DeficitRR differs from RoundRobin (§4 item 4).

## Dated record — the 2026-10-18 measurement and the 2026-10-19 addendum

Everything below is preserved as written on its dates and is **superseded** by the sections
above. It describes a pre-window engine with the older generated-work throughput formula; it is
kept because it is what was published, and because its fixed-seed rows are the reproduction
check that attributes the regime change in §5. Do not compare these rows with the tables above
except through that §5 table.

### 2026-10-18: the original tables

Header as published: date measured 2026-10-18, default run 400 jobs per scenario, `thr.
work/s` computed as generated-work ÷ makespan (later shown to inflate the column).

#### mixed-steady (seed 7, 400 jobs)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 322 | 78 | 461.5 | 472 | 804 | 876 | 819 | 1038 | 817 | 0 | 3169 | 49142 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 367 | 33 | 334.8 | 283 | 717 | 785 | 727 | 976 | 724 | 0 | 3217 | 48409 | 0 | 0 | 64 | 28.9 |
| DeficitRR | 367 | 33 | 334.8 | 283 | 717 | 785 | 727 | 976 | 724 | 0 | 3217 | 48409 | 0 | 0 | 64 | 28.9 |
| **AdaptiveTree** | **371** | **29** | **311.0** | **253** | **678** | **748** | **685** | **922** | **680** | 0 | **3061** | **50876** | 0 | 101 | 64 | 17.4 |

As written: "AdaptiveTree wins every latency column, completes the most jobs (371 vs 367/322),
and does it with 40% fewer large-job slices than RoundRobin (17.4 vs 28.9) — the adaptive
quota grows toward a job's true rate instead of paying a fixed quantum."

#### burst (seed 5, 400 jobs — 20× arrival spike during 10.0–10.3 s)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 290 | 110 | 483.5 | 442 | 857 | 944 | 938 | 1166 | 941 | 0 | 3134 | 58805 | 0 | 0 | 64 | 1.0 |
| RoundRobin | 303 | 97 | 477.9 | 539 | 822 | 1042 | 838 | 1109 | 872 | 0 | 3431 | 53714 | 0 | 0 | 64 | 29.9 |
| DeficitRR | 303 | 97 | 477.9 | 539 | 822 | 1042 | 838 | 1109 | 872 | 0 | 3431 | 53714 | 0 | 0 | 64 | 29.9 |
| **AdaptiveTree** | **306** | **94** | **455.7** | **503** | **819** | **1013** | 846 | **1076** | 853 | 0 | 3402 | **54172** | 0 | 82 | 64 | 19.9 |

As written: "Under saturation the queue is pinned at 64 for every policy and rejections are
unavoidable; AdaptiveTree still sheds slightly fewer jobs and keeps the best mean/p99.
RoundRobin's p99 (1042) is its worst showing — fixed 100-unit quanta waste slots on small jobs
while large jobs re-queue repeatedly."

#### large-heavy (seed 3, 400 jobs, 30% large)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 192 | 208 | 993.3 | 956 | 1640 | 1794 | 1648 | 1905 | 1646 | 13 | 4054 | 90759 | 0 | 0 | 64 | 1.0 |
| **RoundRobin** | **208** | 192 | **954.8** | **1029** | **1446** | **1579** | **1442** | 1694 | **1440** | 0 | 4149 | 88681 | 0 | 0 | 64 | 27.9 |
| DeficitRR | 208 | 192 | 954.8 | 1029 | 1446 | 1579 | 1442 | 1694 | 1440 | 0 | 4149 | 88681 | 0 | 0 | 64 | 27.9 |
| AdaptiveTree | 195 | 205 | 964.0 | 1006 | 1540 | 1653 | 1560 | **1682** | 1557 | 10 | **3660** | **100530** | 0 | 81 | 64 | 17.9 |

As written: "**Reported honestly: RoundRobin beats AdaptiveTree here** on completed jobs (208
vs 195) and overall TAT percentiles (p95 1446 vs 1540). AdaptiveTree finishes slightly earlier
(best makespan/throughput) and has the best large-job p99 (1682 vs 1694), but its quota ramp-up
costs it completions when 30% of the load is large … This is a real trade-off of 'exclude large
jobs from the baseline', not a simulator artifact."

#### unknown-heavy (seed 9, 400 jobs, 60% of jobs hide their size)

| policy | done | rej | TAT mean ms | p50 | p95 | p99 | small p99 | large p99 | max start wait ms | starv. promos | makespan ms | thr. work/s | cap. changes | class promos | peak queue | slices/large |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FIFO | 246 | 154 | 728.2 | 596 | 1500 | 1755 | 1753 | 1759 | 1746 | 8 | 3797 | 38946 | 0 | 0 | 64 | 1.0 |
| **RoundRobin** | 384 | 16 | **332.6** | **303** | **652** | 728 | **667** | 885 | **668** | 0 | 3369 | 43894 | 0 | 0 | 64 | 27.4 |
| DeficitRR | 384 | 16 | 332.6 | 303 | 652 | 728 | 667 | 885 | 668 | 0 | 3369 | 43894 | 0 | 0 | 64 | 27.4 |
| **AdaptiveTree** | **385** | **15** | 339.2 | 304 | 668 | **722** | 687 | **877** | 686 | 0 | **3361** | **43998** | 0 | 114 | 64 | 19.9 |

As written: "When size hints are mostly missing, FIFO collapses (a single unknown-size large
job head-blocks: 246 done vs 384). AdaptiveTree matches RoundRobin's completion count with
fewer context switches (19.9 vs 27.4 slices/large) and a marginally better tail (p99 722 vs
728, large p99 877 vs 885); RoundRobin keeps a marginally better mean."

### 2026-10-18: the original summary (as written)

1. **vs FIFO:** AdaptiveTree is better in every scenario and essentially every fairness metric
   — e.g. unknown-heavy completions 385 vs 246 (+56%), burst max-start-wait 853 vs 941 ms.
2. **vs RoundRobin/Deficit:** AdaptiveTree wins clearly on steady mixed load (every percentile
   better, +4 jobs done) and ties or trades blows elsewhere; it loses on the large-heavy
   scenario for completed jobs and mid-range percentiles. Claiming uniform superiority would be
   false.
3. **AdaptiveTree's consistent structural win is slice efficiency:** 17–20 slices per large job
   vs 28–30 for RoundRobin — roughly 35% fewer dispatches for the same or better tail latency.
4. DeficitRR produced identical numbers to RoundRobin in all four scenarios, because this
   generator's jobs always consume their full grant.

### 2026-10-19 addendum: four defects fixed (kept verbatim)

Four real defects in the scheduler core were found by source audit and fixed (each covered by a
regression test in `framework/scheduler/tests/engine.rs`):

1. **Hint-overrun stall (all four policies).** Grants were clamped to `remaining_work`, which is
   `hint − executed`; a `Divisible` job that executed *more* than its declared hint reached
   `remaining == 0` and every subsequent grant became 0 — the driver stalled forever inside
   `run_slices`. Grants now treat a zeroed remainder as "no longer a bound"
   (`JobRecord::grantable_remaining`); the driver stays the authority on completion.
2. **Stale hints never reclassified.** `measured_work()` returned the declared hint for
   known-size jobs, so the documented "re-classify from executed work after every slice" never
   happened. It is now `max(hint, executed)` — a job that declared 100 and ran to 500 is
   promoted to Large (regression: `overshooting_a_declared_hint_keeps_granting_and_reclassifies`).
3. **Wait-boost rewarded age, not starvation.** The Large-quota boost was computed from
   `admitted_at`, so any long-running active job carried a permanent +50% quota once it passed
   the guard, while the jobs it should have outrun (starved, not executing) got the same boost.
   It now measures time since the job's last executed slice (`JobRecord::grant_wait`;
   regression: `wait_boost_rewards_staleness_not_age`).
4. **Double-counted remainder on completion.** `finish()` computed implicit work as
   `remaining − executed`, but `report_slice` already decrements `remaining` per slice — every
   partially-reported completion under-counted its total (metrics `work_executed` and baseline
   samples). Implicit work is now exactly the unreported remainder (regression:
   `completion_accounts_the_whole_declared_total`).

AdaptiveTree, before → after those four fixes (as published):

| scenario | done | TAT mean ms | p99 ms | small p99 | large p99 | starv. promos | thr. work/s |
|---|---|---|---|---|---|---|---|
| mixed-steady | 371 → **373** | 311.0 → **308.7** | 748 → **738** | 685 → **681** | 922 → **914** | 0 → 0 | 50876 → 50026 |
| burst | 306 → 306 | 455.7 → **450.3** | 1013 → **965** | 846 → **843** | 1076 → **1065** | 0 → 0 | 54172 → **58861** |
| large-heavy | 195 → 196 | 964.0 → **947.1** | 1653 → **1633** | 1560 → **1531** | 1682 → **1646** | 10 → **4** | 100530 → 96954 |
| unknown-heavy | 385 → **386** | 339.2 → **331.8** | 722 → **715** | 687 → 687 | 877 → **858** | 0 → 0 | 43998 → **44248** |

That table's "after" column is the pre-window engine: it reproduces exactly on the unbounded
tree used for §5. Its `thr. work/s` column still used the generated-work formula and is not
comparable to the live column.
