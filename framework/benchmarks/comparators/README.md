# Framework comparison arms

Four small server binaries (plus the header-cell binary described below) that answer the **same 20-byte JSON body** on `GET /health`, so the
repository can offer one identical workload to Aether, Actix Web and Axum — and to a null floor
that has no framework in the path — through the same harness, in one session, on one box.

| arm | framework | workers |
| --- | --- | --- |
| `aether_arm` | this repository's `aether` crate, on `AetherApp::run` | `AETHER_WORKERS`, else the runtime default |
| `actix_arm` | `actix-web` 4.17, canonical `web::Json` handler | `AETHER_WORKERS`, else `available_parallelism()` |
| `axum_arm` | `axum` 0.8, canonical `Json` handler on a sized Tokio runtime | `AETHER_WORKERS`, else `available_parallelism()` |
| `null_arm` | none: blocking accept loops, one thread per connection | `AETHER_WORKERS` accept loops |

Every arm reads `AETHER_PORT` and `AETHER_WORKERS` and prints the two banner lines
`framework/tools/load_arm.ps1` checks an arm against: the bound address and the worker count it
actually runs with. An arm whose banner reports a different worker count than its label is
refused by the harness rather than recorded.

## Why this is its own workspace

`Cargo.toml` here declares `[workspace]`. The arms are measurement infrastructure, not part of the
product: the framework workspace does not list them, and this table makes cargo treat the directory
as its own workspace root instead of looking upward for one. The release profile is written out
(opt-level 3, fat LTO, one codegen unit) so the Aether arm is compiled with the same codegen
settings the framework ships with, and the other two get the same treatment.

`Cargo.lock` is committed: the comparison is between pinned versions, and a lock that floats with
the registry would make two runs on two days two different experiments.

## What is measured

One static `GET /health`, no body, keep-alive, one in-flight request per connection, plaintext
HTTP/1.1. That is the framework's request path cost — routing, header handling, response writing,
connection management — not a database or template workload.

The generator is `framework/tests/examples/openloop_loadgen.rs`. It puts request *k* on the wire at
`t0 + k/rate` whether or not the previous one returned, so the offered rate does not quietly drop
when a server slows down. It also compares every response body byte for byte, so a run only exits 0
when all requests answered 2xx with the expected body: **response correctness is part of every
row**, not a separate spot check. `rows.csv` carries the generator's own `failed` and `mismatch`
counts beside `exit` and `result`, so a rejected row can be read without opening the evidence text.

`framework/tools/compare_arms.ps1` drives the ladder and reads each server process' own CPU seconds
per completed request and its peak working set. Those two figures cannot be contaminated by the
co-located generator the way a latency figure can.

## Header asymmetry, and the decision that covers it

The frameworks do not emit identical headers for the same handler:

| header | Aether | Actix | Axum |
| --- | --- | --- | --- |
| `Content-Type` | `application/json; charset=utf-8` | `application/json` | `application/json` |
| `X-Request-ID` | emitted by default | not emitted | not emitted |

The owner's decision (2026-11-05) is **option (a): measure the product as it is.** These arms are
therefore left exactly as each framework ships them, and every difference in bytes, latency and CPU
includes the header difference. Changing Aether's defaults to match Actix's byte count would have
measured an Aether that does not exist.

The header effect is isolated by a declared 2x2, not by an edit to the arms above (owner ruling
2026-11-14). `aether_norm_arm` is a fifth binary built from the same service code and selected at
run time by `AETHER_ARM_CELL`; it is measured under four labels:

| label | `Content-Type` | `X-Request-ID` | bytes vs `base` |
| --- | --- | --- | --- |
| `aether_base` | `application/json; charset=utf-8` | emitted | 0 |
| `aether_nid` | `application/json; charset=utf-8` | not emitted | -32 |
| `aether_nct` | `application/json` | emitted | -15 |
| `aether_norm` | `application/json` | not emitted | -47 |

The gate is the response-header writer only (`serve.rs:1017`). The request id is still generated,
and still cloned into the response-side copy at `serve.rs:301`, before that gate is consulted; the
shortened `Content-Type` is still built as a `String`. So no cell removes a per-request allocation.
**Declared prediction: `AllocsPerReq` does not move across the four cells.** If it does move, the
prediction is falsified and the numbers that falsified it are the finding; the cells are not
re-specified after the round to explain them.

Three controls sit beside the cells:

* `aether` - the shipped binary as it ships. The round's reference.
* `aether_flat` - the same cell source rebuilt with the allocator counter compiled out (cell
  `base`). `flat - aether` is the rebuild's cost and `base - flat` is the counter's own cost;
  neither is part of a cell effect. The checker refuses a round in which the four counted labels do
  not share one binary hash, or in which `aether_flat` shares the counted build's hash, because
  then the counter was never compiled out and has no control.
* `aether_self` - the harness zero, unchanged.

Each effect is a difference of per-arm medians at the same connection count, over usable reps only:

| effect | formula |
| --- | --- |
| request id | `nid - base` |
| charset | `nct - base` |
| bundle | `norm - base` |
| interaction | `norm - nid - nct + base` |

The interaction term is the check that two headers cost what their sum costs; a non-zero
interaction is reported as such rather than folded into either header. Every effect is printed
beside the `aether`/`aether_self` band for that metric and shape and reads `not resolved` when it
does not clear its yardstick. That yardstick is the larger of the band (times sqrt(2) for the
four-term interaction, because an effect is the difference of two medians while the interaction is
a sum of four) and the range of the effect's own input arms across the round's reps. The second
floor exists because the band is a proxy for noise built from two medians: on 2026-11-14 a
rehearsal measured aether 800 us against aether_self 802 us, and the collapsed 2 us band called a
+101 us difference from *removing* a header "resolved" while the base arm's own reps ranged over
394 us. The checker prints the effects only when all four cells are usable in the shape
and the round is calibrated, and it refuses a round in which a cell label, the row's `Variant`
column and the arm's own `Variant:` banner line disagree.

`Allocs` is an allocator-level count, not a count of expected calls: `#[global_allocator]` wraps
every `alloc`, `alloc_zeroed` and `realloc`, `GET /__alloc` returns the running total, and each rep
reads it once before the load and once after the CPU and RSS readings. A reading is taken at handler
entry, so the response it returns is never inside its own value; what stays inside the delta is the
two `/__alloc` requests themselves, a handful of allocations against tens of thousands, below the
ratio's 0.001 resolution. They are also outside the generator's completed count, which is the
denominator. `AllocsPerReq` is that delta over `Completed`, and the record beside the row lets the
checker re-derive the count and the ratio instead of trusting the row.

`CtxSwitch` is read from the arm process' own thread counters over the same window and divided by
the same completed count. It is a **supporting indicator only**: it cannot distinguish an IOCP
completion handed to another thread from any other context switch, and proving that hop needs ETW
tracing. A gap that does not move between connection shapes is not evidence of waiting either - it
is equally consistent with a fixed per-request cost. The 20-50 ns per-allocation figure often
quoted for this trade-off is an estimate, not a measurement on this box.

## How to run it

The owner runs the measurement (ruling 2026-10-24); this directory only makes the arms buildable and
runnable, and the driver prints the commands it ran.

```powershell
# build everything once (also done automatically by the driver)
cd framework\benchmarks\comparators
cargo build --release
cd ..\..
cargo build --release -p aether-tests --example openloop_loadgen
```

```powershell
# the certified fixed matrix: the same offered load to all five labels, 8 and 64 connections,
# 5 rotated reps, with the harness's own zero (aether_self is the same Aether binary twice).
# Its own directory, so no earlier block can be confused with it.
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 -Reps 5 -SelfArm -OutDir framework\target\compare-arms-certified

# the declared header round: ten labels, both shapes, 5 rotated reps. The driver builds the counted
# cell arm and its counter-off control itself (two cargo builds, not shipped binaries) before the
# first rep, and the checker then prints the factorial, the instrument and the controls.
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 `
  -Arms aether,aether_self,aether_flat,aether_base,aether_nid,aether_nct,aether_norm,actix,axum,null `
  -Reps 5 -OutDir framework\target\compare-arms-headers

# a subset at a lower offered rate: a quick look, not the certified matrix, and a separate block
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 -Arms aether,actix -Rate 2000 -Connections 8,64 -Reps 3 -SelfArm -OutDir framework\target\compare-arms-subset

# the highest offered rate each arm delivers (an arm drops out where it misses a rung)
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 -Ceiling -CeilingStart 2000
```

Outputs land in `-OutDir` (default `framework/target/compare-arms/`): `rows.csv` plus, per arm, connection count,
offered rate and rep, its banner, stderr, its raw CPU/peak-RSS counters and the generator's own output (the load
shape is part of the filename, so the 64-connection rep 1 cannot overwrite the 8-connection rep 1). `rows.csv` is
rewritten after every rep, so a round interrupted at rep 45 keeps the rows it did measure; the
checker still refuses that file, because it is short of reps. `binaries.txt` records the SHA-256,
size and build time of every program the round ran - one line per arm label, which is how the
checker can see that the four counted cells carry one hash and `aether_flat` another - so a
certified row can be traced to a binary rather than to an arm label.

`compare_arms.ps1` refuses an `-OutDir` that already holds a `rows.csv`. A directory describes
exactly one round, and starting a second round in it would leave the earlier file in place until
the new run's first rep, so a failed start would leave an old run looking like this one. That is
also why a re-run of one block is a different directory with its own checker call (for example
`-OutDir ...\compare-arms-certified-c8-rerun`). The two directories are never merged, and the
checker never reads across them.

`framework/tools/check_arms_run.ps1` applies the acceptance rules below to a finished directory and
prints no medians or deltas until they pass. It also refuses a `rows.csv` that predates the `Utc`
or `BannerWorkers` column, because a run without timestamps cannot show its self pair sat close in
time, and one without the banner's worker count has a row figure nothing can be compared against; a row whose
evidence file is missing, torn, or disagrees with the row on its verdict, counts, achieved rate, or
its own rate/connection/duration header — a file that only *exists* is not proof, since an
overwritten one describes a rep that is gone; a row whose per-rep banner is missing, is not an arm
banner, or reports a worker count other than the row's `BannerWorkers`, because the worker count is
part of what the row claims was measured and is compared rather than trusted; a row whose arm wrote
anything to its stderr capture, because every arm here is silent and a line in that file is a
message the row would otherwise hide; a row whose raw counter record is missing, carries no
counters, or does not re-derive its `cpu/req` and `peak_MB`, because those two columns have no
generator output behind them; and a round without
`binaries.txt`, because an arm
label without a hash names no build, and `aether_self` counts as the harness's zero only when its
hash is `aether`'s.
`Usable` is re-derived from each row's `exit` and `result` rather than trusted as a column, and a row
whose exit code contradicts the generator's own verdict is refused: the contract is exit 0 ⇔
`result: PASS`, 1 for FAIL and 2 for NOT-DELIVERED, so exit 0 with a NOT-DELIVERED verdict is a row
that says two different things about the same rep:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\check_arms_run.ps1 `
  -RunDir framework\target\compare-arms-certified
```

`framework/tools/tests/check_arms_run_fixtures.ps1` keeps those bars honest. It writes synthetic run
directories — rows plus evidence files, no server and no generator — and asserts that the checker
still refuses what it claims to: a `Usable` column that contradicts its row, an edited rate, a block
that is not one comparison, a round that names no build, an uncalibrated round that must say so. One
line per rule; exit 1 means the checker and its declared rules have drifted apart. `bash gates.sh`
runs it as its `harness` stage wherever Windows PowerShell exists (the suite launches that host for
each case, so a host with only `pwsh` prints `SKIP`, not `PASS`), and it should also be run directly
after any change to the checker and before a certified round:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\tests\check_arms_run_fixtures.ps1
```

## Reading rules, declared before the certified run

These are fixed in advance so the certified round cannot be read after the fact to fit a
conclusion.

* **When the fixed round is certifiable.** Every arm at every connection count needs at least 4 of
  5 usable reps, and no row may carry `failed` or `mismatch` above zero. A block that misses either
  bar is re-run, never averaged into the table; if it keeps missing on an idle host, that is a
  finding about the host or the generator, not a framework result.
* **One median, defined once.** The table's median is the middle value when the usable reps are odd
  in number and the mean of the two middle values when they are even — the 4-of-5 bar makes an even
  count reachable. The driver's summary and the checker's table both report that definition at the
  same precision, so the same rows cannot print two different medians.
* **One block is one comparison, across arms as well as within one.** Every arm in a connection
  block is offered the same rate for the same duration; the checker reads both out of each evidence
  file's own generator header and refuses a block whose arms disagree, because two arms offered
  different loads were never measured against each other. The row's rate and the row's evidence must
  agree as well, so a block cannot be made to look uniform by editing `rows.csv` alone.
* **The harness zero is the `aether`/`aether_self` spread in the same shape.** A framework delta is
  called a candidate only when it is larger than that spread and has the same sign in both
  connection shapes. Anything smaller is "no difference measurable in this round". A single-shape
  directory therefore yields no candidate at all — the rule needs both shapes, and the checker
  says so instead of reading one shape as if it were the pair. This band is an
  advisory yardstick, not a statistical test: a candidate only slightly above it needs more reps
  before it can be called a difference, and a difference smaller than it is not a finding at all.
* Every row carries a `Utc` timestamp. The `aether_self` row is rotated like every other arm, so
  its distance from `aether` varies by rep; the timestamps are what show whether a pair sat close
  enough in time to read as the same machine state, instead of assuming it did. A row whose `Utc`
  does not parse is refused by the checker, because the proximity evidence would otherwise vanish
  silently while the band still printed.
* **Peak RSS is read per shape** against the `aether`/`aether_self` agreement (they differ by about
  0.1 MB), and never against the null arm, whose threads dominate its footprint.
* **The fixed round says nothing about throughput.** Every arm is offered the same rate; a
  delivered run is a correctness check, not a placement. Only the ceiling round can rank delivery,
  and only after the fixed round passes its bars.
* **`HostCpu` is context, not a result.** It is the box's total utilization across the rep, read
  from the raw Windows counters on both sides of the run, so the arm under test and the generator
  are inside that number. It is not an external-load counter, and it is never compared between
  arms: two arms at the same offered load can move it simply by needing different amounts of CPU.

Operational note for the 8-connection shape: at 3000/s its per-connection slot is 2.67 ms, and the
generator rejects a rep whose schedule lag p50 exceeds that slot (exit 2, `NOT-DELIVERED`). A
rejected rep did not deliver the offered load, so its latency and CPU figures describe a load that
was never offered; a low p50 alongside it does not make the rep usable. Each row also carries
`HostCpu`, the box's own utilization across that rep, so a rejection can be read instead of
guessed: high box CPU while a rep was rejected says the machine was busy, low box CPU says the
stall was not CPU contention. The checker prints it per block and on every rejected row, and says
so when a file predates the column. It is context, never a result, and it never rescues a row.

A single rejected row in a block is absorbed by the 4-of-5 bar, so that block stays certifiable at
its own rate. If **more than one** row in an 8-connection block is rejected, the block is re-run
whole — same shape, same rate, separately labelled — and never partially averaged. Lowering the
rate to 2000/s is a separate labelled block, not a response to a single rejection, and the two are
never merged. `check_arms_run.ps1` enforces the more-than-one bar (`-MaxRejectedPerBlock`), so it
cannot be applied only when convenient.

## What the numbers can and cannot say

* **Fixed mode ranks latency/CPU/memory at equal load, not throughput.** Every arm is offered the
  same rate; if all deliver it, an achieved-rate difference is a delivery failure, not a win.
* **Ceiling mode measures "highest delivered offered rate", not a server ceiling.** The generator
  shares the box with the server, and on Windows its 1 ms timer floor caps the offered rate at
  500/s per connection — 4 000/s over 8 connections. The driver says `generator-capped` when that
  is what stopped the ladder, and that row is not a ceiling.
* **The checker certifies the fixed round, not the ladder.** A ceiling round legitimately holds one
  row per rep per rung, so its connection blocks are larger than `-Reps` and carry several offered
  rates; the checker refuses that by design, naming the extra rows and the several rates. Read a
  ceiling round from the driver's own summary, and do not loosen those bars to make a ladder pass
  them. The fixture suite carries one ladder-shaped directory, so that refusal is pinned rather
  than assumed.
* **The null arm is a floor, not a competitor.** It is blocking, thread-per-connection, and its
  peak working set is dominated by thread stacks; read it as "what this box costs before any
  framework work", and do not compare its memory to an event-loop server's.
* **`-SelfArm` measures the harness's own zero, not a fifth program.** It runs the identical Aether
  binary a second time under another label in the same session; the delta between those two rows is
  measurement noise, and a framework delta no larger than it is not an effect. Without that switch
  the driver says the table is uncalibrated rather than letting it be read as calibrated — and so
  does the checker, in place of the delta table, because a certified run with no zero has no deltas
  to print and a blank table must not be read as "no difference measurable".
* **One laptop, one session.** Same-session A/B with rotated arm order is what makes the comparison
  worth reading at all; a number from a different day or a different machine is a different
  experiment.
* This is not a published result. The owner re-runs the ladder on his own machine, and only that
  run enters a governance record.
