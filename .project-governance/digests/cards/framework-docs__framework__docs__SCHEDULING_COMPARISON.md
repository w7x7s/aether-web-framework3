# Scheduling Policy Comparison — Measured Results

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/SCHEDULING_COMPARISON.md`
- role: framework-docs / kind: markdown / status: dated
- size: 37.7 KiB, 520 line(s), sha256 `a63918f07286`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- **Measured 2026-11-08.** Host: Windows 10 (10.0.26200), x64, release profile (`lto = "fat"`, `codegen-units = 1`). Every table in the first five sections is the verbatim numeric output of the command in "How to reproduce"; nothing is estimated, projected, or hand-picked. The 2026-10-18 measurement and its 2026-10-19 addendum are preserved, dated, at the end of this page — they describe an earlier engine and are **not** comparable row-for-row with the tables here ("Regime change" quantifies the difference and attributes it). - `framework/docs/SCHEDULING_COMPARISON.md:3`

## Headings

- ## 2. Aggregate over seeds 1..=12 (400 jobs per scenario)
- ## 3. Head-to-head: AdaptiveTree against each baseline, seeds 1..=12
- ## 4. What the data actually shows
- ## 5. Regime change: why these numbers differ from the 2026-10-18/19 tables
- ### The serve-path A/B for PROB-0037
- ## Limitations (read before drawing conclusions)
- ## Dated record — the 2026-10-18 measurement and the 2026-10-19 addendum
- ### 2026-10-18: the original tables
- ### mixed-steady (seed 7, 400 jobs)
- ### burst (seed 5, 400 jobs — 20× arrival spike during 10.0–10.3 s)
- ### large-heavy (seed 3, 400 jobs, 30% large)
- ### unknown-heavy (seed 9, 400 jobs, 60% of jobs hide their size)
- ### 2026-10-18: the original summary (as written)
- ### 2026-10-19 addendum: four defects fixed (kept verbatim)

## Key lines (verbatim)

- [decision] The fixed-seed tables print the document's original seeds (7/5/3/9) for exact reproduction; the aggregate and head-to-head sections sweep seeds 1..=12, because one seed cannot separate a policy difference from arrival-pattern noise. - `framework/docs/SCHEDULING_COMPARISON.md:21`
- [decision] Identical fixed resources for every policy: 3 divisible execution slots, queue bound 64, starvation guard 1500 ms, adapt interval 100 ms, memory budget `Work::MAX / 2` (effectively unlimited, so the memory refusal path is not exercised here). - `framework/docs/SCHEDULING_COMPARISON.md:42`
- [decision] Each job has a hidden execution rate (8–30 work/ms). The engine never sees the rate; it only receives measured `(work, elapsed)` slice reports, exactly like the real driver. - `framework/docs/SCHEDULING_COMPARISON.md:50`
- [decision] **done / rej** — jobs completed / rejected at admission. `done + rej` always equals the workload size (asserted by `every_job_is_accounted_for_exactly_once`). - `framework/docs/SCHEDULING_COMPARISON.md:61`
- [number] **AdaptiveTree does not reliably beat RoundRobin on the current engine.** Across the 12-seed means the differences are small and change sign by scenario: AdaptiveTree better on large-heavy (done +3.9, mean −20.2 ms, p99 −8 ms) and mixed-steady p99 (1429 vs 1434), RoundRobin better on burst (done +6.1, mean −5.3 ms) and unknown-heavy (done +3.8, mean −10.1 ms). The seed-level tally (§3) is the honest summary: 20 wins vs 25 losses on completions, 22 vs 26 on mean, 19 vs 29 on p99. This page previously claimed AdaptiveTree "wins clearly on steady mixed load"; that was true of the pre-window engine, not of this one. - `framework/docs/SCHEDULING_COMPARISON.md:198`

## Decision coverage (verbatim)

### Scheduling Policy Comparison — Measured Results - `framework/docs/SCHEDULING_COMPARISON.md:1`

**Measured 2026-11-08.** Host: Windows 10 (10.0.26200), x64, release profile (`lto = "fat"`,
`codegen-units = 1`). Every table in the first five sections is the verbatim numeric output of
the command in "How to reproduce"; nothing is estimated, projected, or hand-picked. The
2026-10-18 measurement and its 2026-10-19 addendum are preserved, dated, at the end of this
page — they describe an earlier engine and are **not** comparable row-for-row with the tables
here ("Regime change" quantifies the difference and attributes it). - `framework/docs/SCHEDULING_COMPARISON.md:3`

### How to reproduce - `framework/docs/SCHEDULING_COMPARISON.md:10`

- The binary takes `[job_count] [seed_count]` and defaults to 400 and 12. - `framework/docs/SCHEDULING_COMPARISON.md:20`

- The fixed-seed tables print the document's original seeds (7/5/3/9) for exact reproduction;
  the aggregate and head-to-head sections sweep seeds 1..=12, because one seed cannot separate
  a policy difference from arrival-pattern noise. - `framework/docs/SCHEDULING_COMPARISON.md:21`

- Earlier revisions of this page printed `cargo test -p aether --test scheduling`. That
  command does not exist: the target lives in the `aether-tests` package, and the `aether`
  package answers `error: no test target named 'scheduling' in 'aether' package` (verified
  2026-11-08). The wire tests are real HTTP over a real socket; they bound concurrency and
  prove 503 overflow, cancellation and drain, but they produce no percentile table. - `framework/docs/SCHEDULING_COMPARISON.md:24`

- Test counts re-derived 2026-11-08 from the per-target `test result:` lines:
  `aether-scheduler` = **57** (11 unit + `engine` 21 + `sim` 9 + `pump_head_of_line` 8 +
  `memory_reprice` 4 + `policy_extension` 2 + `stress` 2, plus one empty doc-test target);
  `aether-tests --test scheduling` = **18**. Re-derive either figure rather than quoting
  this paragraph: the counts move as tests are added. - `framework/docs/SCHEDULING_COMPARISON.md:29`

### What is measured, and what is not - `framework/docs/SCHEDULING_COMPARISON.md:35`

- All policies see byte-for-byte identical seeded workloads (SplitMix64; verified by the
  `workload_is_reproducible_byte_for_byte` test). - `framework/docs/SCHEDULING_COMPARISON.md:40`

- Identical fixed resources for every policy: 3 divisible execution slots, queue bound 64,
  starvation guard 1500 ms, adapt interval 100 ms, memory budget `Work::MAX / 2` (effectively
  unlimited, so the memory refusal path is not exercised here). - `framework/docs/SCHEDULING_COMPARISON.md:42`

- Admission is deliberately not free: `pump` examines at most `ADMISSION_SCAN_WINDOW = 32`
  queued jobs per call (`framework/scheduler/src/engine.rs:204`), rotating
  `admission_cursor` so a deep pile of unfittable jobs cannot hide the rest of the queue
  forever (`framework/scheduler/src/engine.rs:410-411`). With a queue bound of 64 this cap is live, and the
  "Regime change" section measures what it costs in latency. - `framework/docs/SCHEDULING_COMPARISON.md:45`

- Each job has a hidden execution rate (8–30 work/ms). The engine never sees the rate; it
  only receives measured `(work, elapsed)` slice reports, exactly like the real driver. - `framework/docs/SCHEDULING_COMPARISON.md:50`

- Latency is time-in-system (arrival → completion) in virtual milliseconds. - `framework/docs/SCHEDULING_COMPARISON.md:52`

- `small` = total work < 800, `large` = ≥ 800 (generator's large-band floor). - `framework/docs/SCHEDULING_COMPARISON.md:53`

**Not covered by these numbers** (see Limitations): indivisible HTTP handler/connection
traffic, real CPU/RAM usage, and network effects. The wire tests cover the serve path's
correctness, not its percentile latency. - `framework/docs/SCHEDULING_COMPARISON.md:55`

### Definitions - `framework/docs/SCHEDULING_COMPARISON.md:59`

- **done / rej** — jobs completed / rejected at admission. `done + rej` always equals the
  workload size (asserted by `every_job_is_accounted_for_exactly_once`). - `framework/docs/SCHEDULING_COMPARISON.md:61`

- **TAT** — turnaround (time in system) percentiles across all completed jobs. - `framework/docs/SCHEDULING_COMPARISON.md:63`

- **max start wait** — worst-case time from arrival to a job's first granted slice. - `framework/docs/SCHEDULING_COMPARISON.md:64`

- **starv. promos** — admissions forced early by the starvation guard. - `framework/docs/SCHEDULING_COMPARISON.md:65`

- **work served** — abstract work units actually finished: slice reports plus the unreported
  remainder of completed jobs. A rejected job bills nothing, which is the difference between
  this column and the pre-2026-10-20 `thr.` column that billed generated work. - `framework/docs/SCHEDULING_COMPARISON.md:66`

- **thr. work/s** — `work served ÷ makespan`. It is a goodput of finished work, **not** a
  request rate, and it is not comparable to the `thr. work/s` printed by the dated tables at
  the bottom of this page, which used the old generated-work formula. - `framework/docs/SCHEDULING_COMPARISON.md:69`

- **cap. changes** — resource-capacity adaptations performed during the run. Always 0 here:
  the divisible-slot pool is a static budget in this simulation (see Limitations). - `framework/docs/SCHEDULING_COMPARISON.md:72`

- **class promos** — jobs whose classification changed (Unknown→Large, Large→…) as the
  baseline and per-job estimates converged. - `framework/docs/SCHEDULING_COMPARISON.md:74`

- **slices/large** — average number of preemption slices a large job required. FIFO runs a
  job to completion and therefore reads 1.0 by construction; a high value is not a cost in
  itself, it is what buys the completion advantage over FIFO. - `framework/docs/SCHEDULING_COMPARISON.md:76`

### 1. Fixed seeds (400 jobs) — verbatim - `framework/docs/SCHEDULING_COMPARISON.md:80`

One seed per scenario. These rows reproduce a specific draw and are **not** evidence about
which policy is better — the 12-seed aggregate in §2 is. They are kept because they are
exactly reproducible and because earlier published readings used these seeds. - `framework/docs/SCHEDULING_COMPARISON.md:82`

### mixed-steady (seed 7) - `framework/docs/SCHEDULING_COMPARISON.md:86`

At this seed AdaptiveTree completes the most jobs (364 vs 348) with the best mean (345.7 vs
359.9) and p50 (227 vs 253), and RoundRobin has the better tail (p95 1028 vs 1135, p99 1457 vs
1533, small p99 1457 vs 1636) and the shorter makespan (3117 vs 3148). The two are close; the
seed decides the tail. - `framework/docs/SCHEDULING_COMPARISON.md:95`

### burst (seed 5) - `framework/docs/SCHEDULING_COMPARISON.md:100`

Under saturation the queue is pinned at 64 for every policy and rejections are unavoidable.
AdaptiveTree sheds the fewest jobs (304 done vs 299) and has the better large-job p99 (2555 vs
2750) and max start wait (2379 vs 2561); RoundRobin wins the mean (479.0 vs 494.4) and p99
(2295 vs 2382). - `framework/docs/SCHEDULING_COMPARISON.md:109`

### large-heavy (seed 3, 30% large) - `framework/docs/SCHEDULING_COMPARISON.md:114`

At this seed AdaptiveTree has the most completions (199 vs 188), the best mean (899.8 vs
1026.7), p95, p99 and small p99, and the fewest starvation promotions (35 vs 49). FIFO has a
slightly shorter max start wait (3236 vs 3268) and RoundRobin the marginally better large-job
p99 (2485 vs 2497). - `framework/docs/SCHEDULING_COMPARISON.md:123`

### unknown-heavy (seed 9, 60% of jobs hide their size) - `framework/docs/SCHEDULING_COMPARISON.md:128`

At this seed RoundRobin is clearly better on completions (389 vs 374), mean and every
percentile; AdaptiveTree has the shorter max start wait (1921 vs 2192). FIFO collapses because
an unknown-size large job head-blocks the queue (278 done vs 389). - `framework/docs/SCHEDULING_COMPARISON.md:137`

### 2. Aggregate over seeds 1..=12 (400 jobs per scenario) - `framework/docs/SCHEDULING_COMPARISON.md:141`

The group separator lines the binary prints between scenarios are dropped here so the table
renders as one; every number is verbatim. - `framework/docs/SCHEDULING_COMPARISON.md:143`

### 3. Head-to-head: AdaptiveTree against each baseline, seeds 1..=12 - `framework/docs/SCHEDULING_COMPARISON.md:165`

Totals over the 48 seed pairs: - `framework/docs/SCHEDULING_COMPARISON.md:185`

- **AdaptiveTree vs FIFO** — done 36/2/10, TAT mean 37/0/11, p99 33/0/15. FIFO is beaten on
  completions in three scenarios out of four and swept in unknown-heavy. - `framework/docs/SCHEDULING_COMPARISON.md:187`

- **AdaptiveTree vs RoundRobin** (and identically vs DeficitRR) — done 20/3/25, TAT mean
  22/0/26, p99 19/0/29. AdaptiveTree wins fewer seeds than it loses on all three metrics. - `framework/docs/SCHEDULING_COMPARISON.md:189`

### 4. What the data actually shows - `framework/docs/SCHEDULING_COMPARISON.md:192`

1. **FIFO remains the policy the design exists to replace.** It loses completions in every
   scenario (e.g. unknown-heavy 232.8 vs 338.2 done) and its p99 is the worst or near-worst
   everywhere. Its one structural property — run-to-completion, `slices/large = 1.0` — is
   exactly what head-blocks a large job behind small ones. - `framework/docs/SCHEDULING_COMPARISON.md:194`

2. **AdaptiveTree does not reliably beat RoundRobin on the current engine.** Across the 12-seed
   means the differences are small and change sign by scenario: AdaptiveTree better on
   large-heavy (done +3.9, mean −20.2 ms, p99 −8 ms) and mixed-steady p99 (1429 vs 1434),
   RoundRobin better on burst (done +6.1, mean −5.3 ms) and unknown-heavy (done +3.8, mean
   −10.1 ms). The seed-level tally (§3) is the honest summary: 20 wins vs 25 losses on
   completions, 22 vs 26 on mean, 19 vs 29 on p99. This page previously claimed AdaptiveTree
   "wins clearly on steady mixed load"; that was true of the pre-window engine, not of this
   one. - `framework/docs/SCHEDULING_COMPARISON.md:198`

3. **The one consistent structural difference is dispatch efficiency.** AdaptiveTree needs
   19.1–20.5 slices per large job where RoundRobin and DeficitRR need 28.2–29.0 — 29–33 %
   fewer dispatches in every scenario and on every seed set. In the real driver each avoided
   slice also avoids an engine wake-up, grant bookkeeping and a per-slice report. - `framework/docs/SCHEDULING_COMPARISON.md:206`

4. **DeficitRR is numerically identical to RoundRobin in all 48 seeds and all metrics, and
   that is structural, not a harness accident.** The simulator grants
   `work = quota.min(remaining)` (`framework/scheduler/src/sim.rs`), so a grant is
   under-consumed only on the completing slice, and `on_complete` clears the bank. A generator
   that always consumes its grant cannot distinguish the two policies. This says nothing
   about their behaviour under a driver that stops mid-quantum. - `framework/docs/SCHEDULING_COMPARISON.md:210`

5. **`work served` is not a quality score.** RoundRobin and AdaptiveTree serve more work than
   FIFO mainly because they complete more jobs; a policy that rejects or starves jobs cannot
   serve their work. Read `done` first and treat the column as an accounting check (it is
   pinned by `throughput_reports_finished_work_not_generated_work`). - `framework/docs/SCHEDULING_COMPARISON.md:216`

### 5. Regime change: why these numbers differ from the 2026-10-18/19 tables - `framework/docs/SCHEDULING_COMPARISON.md:221`

- Every fixed-seed row of the 2026-10-18 tables, and every AdaptiveTree "after" row of the
  2026-10-19 addendum, reproduces **exactly** on a tree whose only difference is
  `ADMISSION_SCAN_WINDOW = usize::MAX / 2` (i.e. examine the whole queue). - `framework/docs/SCHEDULING_COMPARISON.md:228`

- The repository's first commit `1116e1a` and that unbounded tree agree in all 12 aggregated
  rows (AdaptiveTree and RoundRobin × done/mean/p99 × 4 scenarios). - `framework/docs/SCHEDULING_COMPARISON.md:231`

- `51bba9b`, `462472d`, `0d7a371`, `f909c78` and HEAD agree with each other — so the four
  defect fixes, the rotation-index fix and every later scheduler change move none of these
  rows. - `framework/docs/SCHEDULING_COMPARISON.md:233`

- Therefore the published October numbers are what the engine measures when admission is
  unbounded at these queue depths, and the current numbers are what it measures with the
  32-of-64 window. - `framework/docs/SCHEDULING_COMPARISON.md:236`

This page does **not** change the constant. The window's benefit — policy work per `pump` is
bounded — is a real-time property this virtual-clock simulator does not measure, so the
trade-off is registered as an open problem with pre-declared confirm/refute criteria rather
than "fixed" on the strength of a tail-latency number alone (owner policy: a performance
change needs an owner-run measurement). If it is confirmed and the window changes, the tables
above are regenerated with the command in "How to reproduce". - `framework/docs/SCHEDULING_COMPARISON.md:271`

### The serve-path A/B for PROB-0037 - `framework/docs/SCHEDULING_COMPARISON.md:278`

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
read against the `-Self` work column exactly as the percentiles are read against theirs. - `framework/docs/SCHEDULING_COMPARISON.md:280`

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
price the mix rather than the admission order. - `framework/docs/SCHEDULING_COMPARISON.md:301`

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
release builds are spent on a block that would be a saturation experiment. - `framework/docs/SCHEDULING_COMPARISON.md:318`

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
confirmation of the window either. - `framework/docs/SCHEDULING_COMPARISON.md:340`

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
halt it produced alone would say nothing about the load this shape builds. - `framework/docs/SCHEDULING_COMPARISON.md:353`

No serve-path result is recorded on this page: the confirm/refute criteria were declared before
the run and the ruling is the owner's. Once an owner-run result exists it is recorded in the
governance track records, and this section is corrected to point at it. - `framework/docs/SCHEDULING_COMPARISON.md:372`

### Limitations (read before drawing conclusions) - `framework/docs/SCHEDULING_COMPARISON.md:376`

- **Virtual, divisible-only simulation.** These numbers characterize scheduling logic, not the
  HTTP serve path. Real wall-clock latency, TCP behaviour, handler panic isolation and
  timeouts are verified separately by `framework/tests/tests/scheduling.rs` (18 wire tests on
  2026-11-08, all passing); those tests bound concurrency and prove 503 overflow,
  cancellation and drain, but they produce no percentile tables. - `framework/docs/SCHEDULING_COMPARISON.md:378`

- **CPU and memory usage were not measured by the simulator.** The engine reports
  `peak_queue`, grants and slice counts; OS-level CPU/RSS comparison would require running the
  real server under load per policy. The serve path is measured for the admission-window A/B
  (`framework/tools/admission_ab.ps1` records host CPU and the server's RSS around each rep),
  but per-policy CPU/RSS under live load is still not measured. - `framework/docs/SCHEDULING_COMPARISON.md:383`

- **`cap. changes` is 0 everywhere by design**: the divisible-slot pool is a static budget
  (design §6 trade-off) and the simulated handler floor equals the pool, so the adaptive
  resource manager never acts. Its shrink/grow hysteresis is instead verified by the
  deterministic unit test `resources_shrink_slowly_and_recover_additively`. - `framework/docs/SCHEDULING_COMPARISON.md:388`

- **Baseline contamination in large-heavy loads:** excluding large jobs from the baseline (a
  deliberate design rule) makes the baseline — and thus the first quota — conservative when a
  third of the load is large. A second, large-class-relative reference is a possible
  improvement; it is not implemented. - `framework/docs/SCHEDULING_COMPARISON.md:392`

- **One generator, 12 seeds.** The sweep is wide enough to show that AdaptiveTree's advantage
  over RoundRobin is not robust, but it is still one arrival model per scenario. A different
  generator could order the two policies differently. - `framework/docs/SCHEDULING_COMPARISON.md:396`

- **The simulator cannot exercise a driver that stops mid-quantum**, which is exactly the case
  where DeficitRR differs from RoundRobin (§4 item 4). - `framework/docs/SCHEDULING_COMPARISON.md:399`

### Dated record — the 2026-10-18 measurement and the 2026-10-19 addendum - `framework/docs/SCHEDULING_COMPARISON.md:402`

Everything below is preserved as written on its dates and is **superseded** by the sections
above. It describes a pre-window engine with the older generated-work throughput formula; it is
kept because it is what was published, and because its fixed-seed rows are the reproduction
check that attributes the regime change in §5. Do not compare these rows with the tables above
except through that §5 table. - `framework/docs/SCHEDULING_COMPARISON.md:404`

### 2026-10-18: the original tables - `framework/docs/SCHEDULING_COMPARISON.md:410`

Header as published: date measured 2026-10-18, default run 400 jobs per scenario, `thr.
work/s` computed as generated-work ÷ makespan (later shown to inflate the column). - `framework/docs/SCHEDULING_COMPARISON.md:412`

### mixed-steady (seed 7, 400 jobs) - `framework/docs/SCHEDULING_COMPARISON.md:415`

As written: "AdaptiveTree wins every latency column, completes the most jobs (371 vs 367/322),
and does it with 40% fewer large-job slices than RoundRobin (17.4 vs 28.9) — the adaptive
quota grows toward a job's true rate instead of paying a fixed quantum." - `framework/docs/SCHEDULING_COMPARISON.md:424`

### burst (seed 5, 400 jobs — 20× arrival spike during 10.0–10.3 s) - `framework/docs/SCHEDULING_COMPARISON.md:428`

As written: "Under saturation the queue is pinned at 64 for every policy and rejections are
unavoidable; AdaptiveTree still sheds slightly fewer jobs and keeps the best mean/p99.
RoundRobin's p99 (1042) is its worst showing — fixed 100-unit quanta waste slots on small jobs
while large jobs re-queue repeatedly." - `framework/docs/SCHEDULING_COMPARISON.md:437`

### large-heavy (seed 3, 400 jobs, 30% large) - `framework/docs/SCHEDULING_COMPARISON.md:442`

As written: "**Reported honestly: RoundRobin beats AdaptiveTree here** on completed jobs (208
vs 195) and overall TAT percentiles (p95 1446 vs 1540). AdaptiveTree finishes slightly earlier
(best makespan/throughput) and has the best large-job p99 (1682 vs 1694), but its quota ramp-up
costs it completions when 30% of the load is large … This is a real trade-off of 'exclude large
jobs from the baseline', not a simulator artifact." - `framework/docs/SCHEDULING_COMPARISON.md:451`

### unknown-heavy (seed 9, 400 jobs, 60% of jobs hide their size) - `framework/docs/SCHEDULING_COMPARISON.md:457`

As written: "When size hints are mostly missing, FIFO collapses (a single unknown-size large
job head-blocks: 246 done vs 384). AdaptiveTree matches RoundRobin's completion count with
fewer context switches (19.9 vs 27.4 slices/large) and a marginally better tail (p99 722 vs
728, large p99 877 vs 885); RoundRobin keeps a marginally better mean." - `framework/docs/SCHEDULING_COMPARISON.md:466`

### 2026-10-18: the original summary (as written) - `framework/docs/SCHEDULING_COMPARISON.md:471`

1. **vs FIFO:** AdaptiveTree is better in every scenario and essentially every fairness metric
   — e.g. unknown-heavy completions 385 vs 246 (+56%), burst max-start-wait 853 vs 941 ms. - `framework/docs/SCHEDULING_COMPARISON.md:473`

2. **vs RoundRobin/Deficit:** AdaptiveTree wins clearly on steady mixed load (every percentile
   better, +4 jobs done) and ties or trades blows elsewhere; it loses on the large-heavy
   scenario for completed jobs and mid-range percentiles. Claiming uniform superiority would be
   false. - `framework/docs/SCHEDULING_COMPARISON.md:475`

3. **AdaptiveTree's consistent structural win is slice efficiency:** 17–20 slices per large job
   vs 28–30 for RoundRobin — roughly 35% fewer dispatches for the same or better tail latency. - `framework/docs/SCHEDULING_COMPARISON.md:479`

4. DeficitRR produced identical numbers to RoundRobin in all four scenarios, because this
   generator's jobs always consume their full grant. - `framework/docs/SCHEDULING_COMPARISON.md:481`

### 2026-10-19 addendum: four defects fixed (kept verbatim) - `framework/docs/SCHEDULING_COMPARISON.md:484`

1. **Hint-overrun stall (all four policies).** Grants were clamped to `remaining_work`, which is
   `hint − executed`; a `Divisible` job that executed *more* than its declared hint reached
   `remaining == 0` and every subsequent grant became 0 — the driver stalled forever inside
   `run_slices`. Grants now treat a zeroed remainder as "no longer a bound"
   (`JobRecord::grantable_remaining`); the driver stays the authority on completion. - `framework/docs/SCHEDULING_COMPARISON.md:489`

2. **Stale hints never reclassified.** `measured_work()` returned the declared hint for
   known-size jobs, so the documented "re-classify from executed work after every slice" never
   happened. It is now `max(hint, executed)` — a job that declared 100 and ran to 500 is
   promoted to Large (regression: `overshooting_a_declared_hint_keeps_granting_and_reclassifies`). - `framework/docs/SCHEDULING_COMPARISON.md:494`

3. **Wait-boost rewarded age, not starvation.** The Large-quota boost was computed from
   `admitted_at`, so any long-running active job carried a permanent +50% quota once it passed
   the guard, while the jobs it should have outrun (starved, not executing) got the same boost.
   It now measures time since the job's last executed slice (`JobRecord::grant_wait`;
   regression: `wait_boost_rewards_staleness_not_age`). - `framework/docs/SCHEDULING_COMPARISON.md:498`

4. **Double-counted remainder on completion.** `finish()` computed implicit work as
   `remaining − executed`, but `report_slice` already decrements `remaining` per slice — every
   partially-reported completion under-counted its total (metrics `work_executed` and baseline
   samples). Implicit work is now exactly the unreported remainder (regression:
   `completion_accounts_the_whole_declared_total`). - `framework/docs/SCHEDULING_COMPARISON.md:503`

That table's "after" column is the pre-window engine: it reproduces exactly on the unbounded
tree used for §5. Its `thr. work/s` column still used the generated-work formula and is not
comparable to the live column. - `framework/docs/SCHEDULING_COMPARISON.md:518`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Scheduling Policy Comparison — Measured Results | 1 | 6 |
| How to reproduce | 10 | 14 |
| What is measured, and what is not | 35 | 17 |
| Definitions | 59 | 18 |
| 1. Fixed seeds (400 jobs) — verbatim | 80 | 3 |
| mixed-steady (seed 7) | 86 | 4 |
| burst (seed 5) | 100 | 4 |
| large-heavy (seed 3, 30% large) | 114 | 4 |
| unknown-heavy (seed 9, 60% of jobs hide their size) | 128 | 3 |
| 2. Aggregate over seeds 1..=12 (400 jobs per scenario) | 141 | 2 |
| 3. Head-to-head: AdaptiveTree against each baseline, seeds 1..=12 | 165 | 5 |
| 4. What the data actually shows | 192 | 26 |
| 5. Regime change: why these numbers differ from the 2026-10-18/19 tables | 221 | 17 |
| The serve-path A/B for PROB-0037 | 278 | 81 |
| Limitations (read before drawing conclusions) | 376 | 23 |
| Dated record — the 2026-10-18 measurement and the 2026-10-19 addendum | 402 | 5 |
| 2026-10-18: the original tables | 410 | 2 |
| mixed-steady (seed 7, 400 jobs) | 415 | 3 |
| burst (seed 5, 400 jobs — 20× arrival spike during 10.0–10.3 s) | 428 | 4 |
| large-heavy (seed 3, 400 jobs, 30% large) | 442 | 5 |
| unknown-heavy (seed 9, 400 jobs, 60% of jobs hide their size) | 457 | 4 |
| 2026-10-18: the original summary (as written) | 471 | 10 |
| 2026-10-19 addendum: four defects fixed (kept verbatim) | 484 | 22 |

per-file cap: 577 quoted decision lines

