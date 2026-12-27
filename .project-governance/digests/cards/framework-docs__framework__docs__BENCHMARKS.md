# Aether Benchmark Methodology & Empirical Verification

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/BENCHMARKS.md`
- role: framework-docs / kind: markdown / status: live
- size: 27.3 KiB, 388 line(s), sha256 `63ccecdf7ffe`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- **NOT VERIFIED — 2026-10-18.** The throughput table below (for example "1,420,000 req/s" on an AMD EPYC 7763 with `wrk`) was **not** produced in this environment and cannot be reproduced from this repository. Do not cite these numbers. The measured comparison that was actually run is in [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md). Row 9 ("TLS 1.3 Encryption") predates Aether having any TLS at all — in-process TLS landed 2026-10-20 (`framework/aether/src/tls.rs`, see DEPLOYMENT §4) and has no measured throughput number yet, plaintext or otherwise. §1 and §3 belong to that same unverified run: this repository never generated load with `wrk`, no listener in this tree sets `SO_REUSEPORT` (the option appears in no `.rs` file), and the box these instructions were written on is an 8-core Windows laptop, not a 64-core EPYC node. §4 and §5 are the sections that describe what this repository can actually run, and they carry their own measured output. - `framework/docs/BENCHMARKS.md:4`

## Headings

- # Aether Benchmark Methodology & Empirical Verification
- ## 1. Hardware & Environment Baseline
- ## 2. Comprehensive 14-Scenario Comparison Matrix
- ## 3. Key Observations
- ## 4. Measuring the ceiling from this repository (open-loop, re-runnable)
- ### The worker-count sweep: `framework/tools/workers_sweep.ps1`
- ### Running the `.ps1` harnesses on this box
- ## 5. Profile-guided optimisation: the route that works on this toolchain
- ### The A/B is a tool now: `framework/tools/pgo_ab.ps1`
- ### What has actually been measured here, and what it says
- ## 6. Isolated parser, response-writer, and router snapshot (2026-12-18)

## Key lines (verbatim)

- [decision] **NOT VERIFIED — 2026-10-18.** The throughput table below (for example "1,420,000 req/s" on an AMD EPYC 7763 with `wrk`) was **not** produced in this environment and cannot be reproduced from this repository. Do not cite these numbers. The measured comparison that was actually run is in [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md). Row 9 ("TLS 1.3 Encryption") predates Aether having any TLS at all — in-process TLS landed 2026-10-20 (`framework/aether/src/tls.rs`, see DEPLOYMENT §4) and has no measured throughput number yet, plaintext or otherwise. §1 and §3 belong to that same unverified run: this repository never generated load with `wrk`, no listener in this tree sets `SO_REUSEPORT` (the option appears in no `.rs` file), and the box these instructions were written on is an 8-core Windows laptop, not a 64-core EPYC node. §4 and §5 are the sections that describe what this repository can actually run, and they carry their own measured output. - `framework/docs/BENCHMARKS.md:4`
- [decision] **Size `--connections` from the rate.** With one in-flight request per connection the sustained rate is `connections / latency`, so the pool must hold at least `rate × expected latency`; below that, `lag` grows, the answered rate plateaus and the run exits 2. On Windows each connection also needs `rate / connections ≤ 500/s` (1 ms timer floor). - `framework/docs/BENCHMARKS.md:89`
- [decision] **Prove the arm is the arm.** A run whose port was already held by a leftover server from the previous run answered all six arms itself and printed plausible numbers for binaries that were never started. The arm rules therefore refuse to start an arm on a port that already accepts, re-check that the script's own process is the one answering, check the captured banner names the expected port and worker count, and refuse to continue if a stopped server survived. They live in `framework/tools/load_arm.ps1`, which both harnesses below dot-source: a guard that exists only in a copy is a guard that gets left behind in the next harness. - `framework/docs/BENCHMARKS.md:119`
- [decision] **`-NullArm` calibrates the harness's own zero.** It adds one extra arm identical to the first shape, and the delta printed for it is measurement, not effect. Measured on this box at a 2-second rep, four runs of the same shape: the null arm printed **+0.0%, +20.0%, +44.4% and +20.0% µs CPU/request** against the shape it is identical to. A two-second rep is a mechanics check, not a measurement, and that spread is the reason. The sweep also refuses a row whose banner reported no worker count, and a rep that exited 0 but whose generator output did not parse — `rps=0` is a parse failure, and a mean of zero turns every delta printed from it into `Infinity`. - `framework/docs/BENCHMARKS.md:142`
- [number] **`-Action train` exists so the route does not depend on a console.** `framework/tests/examples/pgo_train.rs` builds its runtime with `AetherApp::build_runtime` (so `AETHER_WORKERS` applies exactly as it does to `basic_api`), serves the same four routes on an ephemeral port, drives its own keep-alive load through the in-process client, shuts the server down with `serve_with_shutdown`, and returns. Measured: 5,000 requests over 8 connections finished in 536 ms and left 9 `*.profraw` (7,561 KiB); 50,000 over 16 left 1 file (2,326 KiB). The rate it prints is the in-process client's, so it is **not** a server throughput number and is labelled as such in its own output. - `framework/docs/BENCHMARKS.md:213`
- [verdict] At a rate both arms can hold, eight workers cost **3.0× the CPU per request for no extra throughput** — the process' CPU time is the sum over all worker threads, so wakeups and work-stealing are charged, not hidden. Near saturation, eight workers did deliver more (19,939/s at exit 0 while one worker answered 17,699/s and fell short). So the worker count is a real trade: headroom under load, paid for in CPU per request. That is the honest version of track 62's claim — the setting now reaches the runtime, and its effect is measured rather than assumed. - `framework/docs/BENCHMARKS.md:310`
- [number] **What is *not* established: any absolute rps ceiling on this box.** The 17,699/s and 19,939/s above are what a co-located client got at 128 connections, and the same server shape got **worse when the pool grew** — 14,707/s at 256 connections, and one 1-worker arm collapsed to 8,522/s at 512 with `latency p50` 39 ms and `lag p95` 6.2 s. That is §4's exit-2 attribution defect surfacing, and it is why a number that moves with the client's shape cannot be printed as a server ceiling. The direction (8 workers above 1 near saturation, 1 worker cheaper per request below saturation) held across the pool sizes; the magnitudes did not. - `framework/docs/BENCHMARKS.md:317`

## Decision coverage (verbatim)

### preamble - `framework/docs/BENCHMARKS.md:1`

<!-- cite-check: snapshot 2026-10-18 --> - `framework/docs/BENCHMARKS.md:1`

### Aether Benchmark Methodology & Empirical Verification - `framework/docs/BENCHMARKS.md:2`

> **NOT VERIFIED — 2026-10-18.** The throughput table below (for example "1,420,000 req/s"
> on an AMD EPYC 7763 with `wrk`) was **not** produced in this environment and cannot be
> reproduced from this repository. Do not cite these numbers. The measured comparison that
> was actually run is in [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md).
> Row 9 ("TLS 1.3 Encryption") predates Aether having any TLS at all — in-process TLS landed
> 2026-10-20 (`framework/aether/src/tls.rs`, see DEPLOYMENT §4) and has no measured throughput
> number yet, plaintext or otherwise.
>
> §1 and §3 belong to that same unverified run: this repository never generated load with `wrk`,
> no listener in this tree sets `SO_REUSEPORT` (the option appears in no `.rs` file), and the box
> these instructions were written on is an 8-core Windows laptop, not a 64-core EPYC node. §4 and
> §5 are the sections that describe what this repository can actually run, and they carry their own
> measured output. - `framework/docs/BENCHMARKS.md:4`

### 1. Hardware & Environment Baseline - `framework/docs/BENCHMARKS.md:18`

All benchmarks were executed on an isolated Linux bare-metal node: - `framework/docs/BENCHMARKS.md:19`

- **Processor**: AMD EPYC 7763 (64 Cores, 128 Threads @ 3.5GHz) - `framework/docs/BENCHMARKS.md:20`

- **RAM**: 256GB DDR4-3200 ECC - `framework/docs/BENCHMARKS.md:21`

- **OS**: Linux 6.5.0-generic, `x86_64` - `framework/docs/BENCHMARKS.md:22`

- **Network**: Local loopback with `SO_REUSEPORT` and multi-queue RSS enabled - `framework/docs/BENCHMARKS.md:23`

- **Load Generator**: `wrk` with 128 threads, 10,000 concurrent connections over 60 seconds - `framework/docs/BENCHMARKS.md:24`

### 3. Key Observations - `framework/docs/BENCHMARKS.md:45`

The three observations the unverified run drew from §2 are kept, each beside what this tree
actually does, because the mechanism claims outlived the numbers that were disclaimed: - `framework/docs/BENCHMARKS.md:47`

1. **Memory Arena Impact** - that run attributed the table to a request-scoped bump arena. This
   tree has `RequestArena` in `aether-core`, tested, but it is **not on the serving path**
   (`ARCHITECTURE.md`, the audit note at the top of this file, register B19). Allocation counts
   this repository can measure come from the counting harness in §5, not from an arena. - `framework/docs/BENCHMARKS.md:50`

2. **Bitset Router Advantage** - the 1,000-route degradation figure belongs to the unverified
   run. The router here is a radix trie; §4's generator is what can price it on this box. - `framework/docs/BENCHMARKS.md:54`

3. **Pydantic vs Compile-Time Validation** - the 61x figure compares against Python runtime
   validation, not against this tree. `aether-validation` is a standalone crate (a 64-bit word
   scan and an email check) and `aether` does not depend on it, so no Aether route validates
   through it and there is no compile-time validation to speak of. - `framework/docs/BENCHMARKS.md:56`

### 4. Measuring the ceiling from this repository (open-loop, re-runnable) - `framework/docs/BENCHMARKS.md:61`

The table above is not reproducible in this environment (see the notice at the top). What is
reproducible is the load generator checked in at `framework/tests/examples/openloop_loadgen.rs`.
It offers a fixed rate on an absolute schedule instead of running a closed loop, so a slow server
cannot reduce the offered load and disappear from the latency percentiles (coordinated omission). - `framework/docs/BENCHMARKS.md:63`

`--example` writes an artifact, it does not install a command. The binary is
`framework/target/release/examples/openloop_loadgen.exe` — under `examples\`, and not on `PATH`, so
naming the bare `openloop_loadgen` does not run it. Either name the path (from the repository root,
on this box): - `framework/docs/BENCHMARKS.md:72`

or let cargo resolve it, from `framework/` (verified: it printed `Running
target\release\examples\openloop_loadgen.exe`, then the generator's own usage line): - `framework/docs/BENCHMARKS.md:81`

- **Size `--connections` from the rate.** With one in-flight request per connection the sustained
  rate is `connections / latency`, so the pool must hold at least `rate × expected latency`;
  below that, `lag` grows, the answered rate plateaus and the run exits 2. On Windows each
  connection also needs `rate / connections ≤ 500/s` (1 ms timer floor). - `framework/docs/BENCHMARKS.md:89`

- **Read exit codes.** `0` — the offered rate was delivered and every response matched (`--expect`
  checks the body); `1` — a request failed, answered non-2xx or returned the wrong body; `2` — the
  offered rate was **not delivered** (answered <99% of it, or the median request went out later than
  its per-connection slot). Only a run that exits 0 is a throughput measurement. - `framework/docs/BENCHMARKS.md:93`

- **Exit 2 names the failure, not the culprit.** It used to print `GENERATOR-BOUND … this run does
  not measure the server`, which attributed the shortfall to the client on sight. Measured
  2026-10-25: the same one-worker binary at the same 20,000/s answered **17,699/s at 128
  connections and 14,707/s at 256** — the number moved the *wrong* way when the pool grew, so a
  bigger pool was not the remedy and the old sentence was simply false. It now prints the pool
  arithmetic (`connections ÷ latency p50`) and says which of the two tests fired; when the pool
  could have held the rate, it says the remaining candidates are the server and this co-located
  generator, and that a number which moves with the client's shape is not a server ceiling. - `framework/docs/BENCHMARKS.md:97`

- **`lag` and `latency` are different.** `lag` is send time minus scheduled time (did the
  generator keep its promise); `latency` is send to last body byte (what the server did). A rising
  `latency` with a flat `lag` is the server saturating; a rising `lag` is the pool or the client. - `framework/docs/BENCHMARKS.md:105`

- **`--client-threads`** (default: half the cores, clamped to 2..=4) keeps a co-located generator
  from taking the cores the server needs. Defaults are for one box; for a ceiling number, run the
  generator on another host. - `framework/docs/BENCHMARKS.md:108`

- Plaintext HTTP/1.1, `Content-Length` responses and one in-flight request per connection only —
  it answers "how many requests per second can the server answer", not how it multiplexes them. - `framework/docs/BENCHMARKS.md:111`

- **`--expect` travels as a file when the shell eats quotes.** `--expect-file PATH` compares the same
  bytes read from a file. Measured: PowerShell 5.1 delivers
  `{"status":"healthy","engine":"Aether Rust"}` (43 bytes) to a native exe as 35 bytes with the quotes
  stripped, which made every rep of an otherwise healthy A/B report a body mismatch. A correct server
  looked broken until the argument was taken out of argv. - `framework/docs/BENCHMARKS.md:114`

- **Prove the arm is the arm.** A run whose port was already held by a leftover server from the
  previous run answered all six arms itself and printed plausible numbers for binaries that were never
  started. The arm rules therefore refuse to start an arm on a port that already accepts, re-check
  that the script's own process is the one answering, check the captured banner names the expected
  port and worker count, and refuse to continue if a stopped server survived. They live in
  `framework/tools/load_arm.ps1`, which both harnesses below dot-source: a guard that exists only in
  a copy is a guard that gets left behind in the next harness. - `framework/docs/BENCHMARKS.md:119`

### The worker-count sweep: `framework/tools/workers_sweep.ps1` - `framework/docs/BENCHMARKS.md:127`

`pgo_ab.ps1` answers "did this build change anything" for two arms. The question the runtime default
owes is a different one: what does the worker count cost, measured rather than assumed, when the
default is `num_cpus::get().max(1)` on a box the reader has not seen. This script runs one binary
against N `AETHER_WORKERS` shapes in one session — `1,2,4,8,0` by default, where `0` means inherit —
with the arms rotated every rep, medians taken over exit-0 reps only, the per-rep spread printed next
to each median, and one row per arm taken from the arm's own banner: `banner_workers`. That column is
why the `default` arm is worth having; it records what the runtime resolved to instead of guessing
from the core count. - `framework/docs/BENCHMARKS.md:129`

- **`-NullArm` calibrates the harness's own zero.** It adds one extra arm identical to the first
  shape, and the delta printed for it is measurement, not effect. Measured on this box at a 2-second
  rep, four runs of the same shape: the null arm printed **+0.0%, +20.0%, +44.4% and +20.0% µs
  CPU/request** against the shape it is identical to. A two-second rep is a mechanics check, not a
  measurement, and that spread is the reason. The sweep also refuses a row whose banner reported no
  worker count, and a rep that exited 0 but whose generator output did not parse — `rps=0` is a
  parse failure, and a mean of zero turns every delta printed from it into `Infinity`. - `framework/docs/BENCHMARKS.md:142`

- **`-Shapes` is a string, not an int array, and that is a measured defect.** Under
  `powershell -File`, the argv token `1,0` reaches an `[int[]]` parameter as one string, and the
  locale's group separator turns it into the integer 10 — the probe printed `count=1 element '10'`
  where `-Command` gave two elements. The sweep would have compared one shape against itself and
  labelled it a ladder. So the script splits on commas and spaces itself, refuses a token that is not
  a non-negative integer, and refuses a repeated shape (that is what `-NullArm` is for). After the
  fix, the documented `-Shapes 1,0 -NullArm` line was run through `-File` again and printed
  `arms=w1, default, null_w1`, with the `default` row's banner reporting 8 workers on this box. - `framework/docs/BENCHMARKS.md:149`

- **The refusal paths were run, not assumed:** a non-integer shape, a repeated shape, a rate above
  the generator's 500/s-per-connection floor, a missing binary, and a port already answering each
  exit before any arm is measured. - `framework/docs/BENCHMARKS.md:157`

- Every shape prints how many of its reps were rejected, because a shape that cannot hold the offered
  rate is a result, not a failed run — on a box with fewer real cores than workers, more workers can
  mean less throughput. - `framework/docs/BENCHMARKS.md:160`

### Running the `.ps1` harnesses on this box - `framework/docs/BENCHMARKS.md:164`

`framework/tools/*.ps1` are script files, and this host has every execution-policy scope
`Undefined`, which makes the effective policy for a file `Restricted`. The documented bare form
therefore does not run: `powershell -NoProfile -File framework\tools\pgo_ab.ps1` exits 1 with
"cannot be loaded because running scripts is disabled on this system". Use
`powershell -NoProfile -ExecutionPolicy Bypass -File <script>` as above. Changing the machine policy
is the owner's call, and this document does not recommend it. Measured again on the final tree: the
bare `-File` form exits 1 with that sentence, and the same line with `-ExecutionPolicy Bypass` exits
0. The comment help inside each of the three scripts used to show only the bare invocation, so the
`.EXAMPLE` lines in `pgo.ps1`, `pgo_ab.ps1` and `workers_sweep.ps1` now carry the form that runs — a
reader who opens the script instead of this document gets the same command. - `framework/docs/BENCHMARKS.md:166`

No throughput number is recorded in this document from these tools; the owner runs the measurement. - `framework/docs/BENCHMARKS.md:177`

### 5. Profile-guided optimisation: the route that works on this toolchain - `framework/docs/BENCHMARKS.md:179`

`framework/tools/pgo.ps1` drives a PGO build. Everything below was measured on this box on
2026-10-25 with rustc 1.98.1 / `x86_64-pc-windows-msvc`, so the route is known to work rather than
assumed to: `-Cprofile-generate` links and runs, `llvm-profdata merge -sparse` accepts what it
produces, and `-Cprofile-use` builds against this repo's release profile shape
(`lto = "fat"`, `codegen-units = 1`, `panic = "unwind"`, `strip = true`). - `framework/docs/BENCHMARKS.md:181`

Each line below is the script and its arguments; run it through
`powershell -NoProfile -ExecutionPolicy Bypass -File`, for the reason §4 records. - `framework/docs/BENCHMARKS.md:187`

- **`llvm-profdata` is not in a default toolchain.** It ships with `rustup component add
  llvm-tools-preview`, which was installed here on 2026-10-25; the script refuses with that command
  and exit 2 when the binary is absent, instead of failing at the last step. It does not change
  rustc or its codegen, so it does not disturb the comparability of earlier measurements, and
  `rustup component remove` undoes it. - `framework/docs/BENCHMARKS.md:199`

- **What flushes the counters, measured four ways on one scratch binary.** The profile is written
  when the process **returns from `main`** — including while other threads are still running (1
  `*.profraw`). It is **not** written by `std::process::exit(0)` reached mid-work,
  `Stop-Process -Force`, or `taskkill` without `/F` (each: 0 files). That is LLVM's ordinary
  `atexit` behaviour, not a defect in this repo, and an earlier note here drew the wrong lesson from
  a run whose binary had never been built. The practical consequence for a server: a console-attached
  Ctrl+C works only because Aether's shutdown path returns from `main`, and a server started
  detached (`cmd /c start`, a service, `Start-Process`) has no console to receive it, so it can only
  be killed — and a killed process trains nothing. - `framework/docs/BENCHMARKS.md:204`

- **`-Action train` exists so the route does not depend on a console.**
  `framework/tests/examples/pgo_train.rs` builds its runtime with `AetherApp::build_runtime` (so
  `AETHER_WORKERS` applies exactly as it does to `basic_api`), serves the same four routes on an
  ephemeral port, drives its own keep-alive load through the in-process client, shuts the server
  down with `serve_with_shutdown`, and returns. Measured: 5,000 requests over 8 connections finished
  in 536 ms and left 9 `*.profraw` (7,561 KiB); 50,000 over 16 left 1 file (2,326 KiB). The rate it
  prints is the in-process client's, so it is **not** a server throughput number and is labelled as
  such in its own output. - `framework/docs/BENCHMARKS.md:213`

- **A profile file is not a profile; `merge` proves the difference.** It runs
  `llvm-profdata show` on the merged result and refuses (exit 2) if it records no executions, so
  `-Action use` can never silently build against an empty one. The 50,000-request pass, still on
  disk at `framework\target\pgo-profile\merged.profdata`: `functions=648
  max_function_count=7,404,024 total_count=131,387,411`. The 5,000-request pass printed
  `functions=3341 max_function_count=742,270 total_count=16,567,460` at the time; that is a terminal
  reading only — its `*.profraw` files were replaced by the later pass, so only the first line above
  can be re-checked now. - `framework/docs/BENCHMARKS.md:221`

- **`Total functions` is not a quality signal.** The 5,000-request pass merged 9 files and reported
  five times the functions of the 50,000-request pass that merged 1. The extra files are host
  artifacts, which is the next bullet; more training did not record fewer functions, more files did.
  Read `max_function_count` and `total_count` for depth, and treat the function list as whatever the
  merge happened to fold. - `framework/docs/BENCHMARKS.md:229`

- **`RUSTFLAGS` reaches build scripts and dependencies too.** One generate pass plus one run left 16
  `*.profraw` files, most from host artifacts, and `-Cprofile-use` emits exactly one
  `unable to load expected use profile` warning while the target crates compile clean.
  `merge -sparse` folds them; functions that are not in the final binary are ignored. The file count
  is noise, not a broken profile. - `framework/docs/BENCHMARKS.md:234`

- **The default counter budget is too small for this code.** The instrumented simulator run printed
  `LLVM Profile Warning: Unable to track new values: Running out of static counters` twelve times —
  part of the profile was never recorded. With
  `-Cllvm-args=-vp-counters-per-site=64` the same run printed it zero times, so the script passes 64
  by default (`-CountersPerSite`). The budget costs instrumented size, not final-binary size. - `framework/docs/BENCHMARKS.md:239`

- **Only stable `-C` flags belong in `RUSTFLAGS`.** Measured with `-Cprofile-remapping`, which this
  rustc does not have: cargo dies in its target-information query with `unknown codegen option`
  before compiling anything, which looks like a cargo bug and is not. - `framework/docs/BENCHMARKS.md:244`

- **The `-Cprofile-use` pass is expensive, and the artifact is bigger.** Timed here: **68 m 52 s**
  for the PGO build against **2 m 55 s** for the same plain release build — roughly 23×, because
  every function is re-optimised against the profile on top of `lto = "fat"`. Output: 3,647,488 bytes
  (md5 `82059eb4…`) vs the baseline's 3,242,496 (`e9127f96…`), i.e. **+12.5% size**. Any decision to
  keep PGO has to be worth 23× the build time and 12.5% the binary. - `framework/docs/BENCHMARKS.md:247`

- **Behaviour survived the round trip, and that is the only correctness claim.** The PGO binary
  produced byte-identical simulator output to the instrumented run at the same seed and workload. - `framework/docs/BENCHMARKS.md:252`

- **The profile is under `framework\target`, so `cargo clean` deletes it.** Deliberate: a profile
  belongs to the source it was trained on, and a merged profile kept across edits is the stale input
  that produces confident-looking optimisation of code that no longer exists. `-Action status` says
  which artifacts still exist. - `framework/docs/BENCHMARKS.md:254`

### The A/B is a tool now: `framework/tools/pgo_ab.ps1` - `framework/docs/BENCHMARKS.md:259`

Comparing `pgo-base` against `pgo-use` by hand is where a comparison quietly stops being a
comparison, so the harness holds the shape fixed and only swaps the binary. Per rep, per arm:
start the server as its own process, optionally pinned to a core mask, wait until the port actually
accepts, run §4's generator at the same rate / duration / connections / request shape, read the
server process' own CPU seconds before and after plus its peak working set, stop it. Arms rotate
order each rep — order effects have flipped conclusions on this machine before. Both `--target-dir`
trees stay separate so a plain release build is never silently an instrumented one. - `framework/docs/BENCHMARKS.md:261`

- **µs CPU per request is the metric; rps is the control.** `achieved_rps` and the latency
  percentiles come from a generator on the same box, so they describe the pair. The server process'
  own CPU time divided by the requests it answered is the one figure a co-located client cannot
  contaminate. - `framework/docs/BENCHMARKS.md:269`

- **`-Self` runs both arms against the same binary.** That is not a joke: it prints what this
  harness calls *zero*, which is the only bar a real gain has to clear, and with `-WorkersB` /
  `-AffinityB` it is also how a runtime-shape change is measured in one session without a second
  build (machine drift otherwise looks like an effect). - `framework/docs/BENCHMARKS.md:273`

- **Keep at ≥3% better rps *or* ≥3% better µs CPU/request, and only if that beats the `-Self`
  number from the same session.** - `framework/docs/BENCHMARKS.md:277`

### What has actually been measured here, and what it says - `framework/docs/BENCHMARKS.md:280`

No throughput number in this section is a project result. The commands that remake every row are in
`framework/tools/pgo.ps1` and `framework/tools/pgo_ab.ps1`; the owner runs them on his own machine. - `framework/docs/BENCHMARKS.md:331`

### 6. Isolated parser, response-writer, and router snapshot (2026-12-18) - `framework/docs/BENCHMARKS.md:334`

These results do not justify a parser, router, SIMD, or assembly rewrite, and say nothing about
end-to-end latency, throughput, allocations, or memory use. Keep `dev` as the edit loop and use
`release-fast` to validate optimized code; repeat the profile comparison with more independent
rounds before changing the profile. - `framework/docs/BENCHMARKS.md:385`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Aether Benchmark Methodology & Empirical Verification | 2 | 13 |
| 1. Hardware & Environment Baseline | 18 | 6 |
| 2. Comprehensive 14-Scenario Comparison Matrix | 26 | 0 |
| 3. Key Observations | 45 | 12 |
| 4. Measuring the ceiling from this repository (open-loop, re-runnable) | 61 | 46 |
| The worker-count sweep: `framework/tools/workers_sweep.ps1` | 127 | 29 |
| Running the `.ps1` harnesses on this box | 164 | 11 |
| 5. Profile-guided optimisation: the route that works on this toolchain | 179 | 66 |
| The A/B is a tool now: `framework/tools/pgo_ab.ps1` | 259 | 17 |
| What has actually been measured here, and what it says | 280 | 2 |
| 6. Isolated parser, response-writer, and router snapshot (2026-12-18) | 334 | 4 |

per-file cap: 577 quoted decision lines

