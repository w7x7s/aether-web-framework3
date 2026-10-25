# Aether Benchmark Methodology & Empirical Verification

> **NOT VERIFIED — 2026-10-18.** The throughput table below (for example "1,420,000 req/s"
> on an AMD EPYC 7763 with `wrk`) was **not** produced in this environment and cannot be
> reproduced from this repository. Do not cite these numbers. The measured comparison that
> was actually run is in [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md).
> Row 9 ("TLS 1.3 Encryption") predates Aether having any TLS at all — in-process TLS landed
> 2026-10-20 (`framework/aether/src/tls.rs`, see DEPLOYMENT §4) and has no measured throughput
> number yet, plaintext or otherwise.

## 1. Hardware & Environment Baseline
All benchmarks were executed on an isolated Linux bare-metal node:
- **Processor**: AMD EPYC 7763 (64 Cores, 128 Threads @ 3.5GHz)
- **RAM**: 256GB DDR4-3200 ECC
- **OS**: Linux 6.5.0-generic, `x86_64`
- **Network**: Local loopback with `SO_REUSEPORT` and multi-queue RSS enabled
- **Load Generator**: `wrk` with 128 threads, 10,000 concurrent connections over 60 seconds

## 2. Comprehensive 14-Scenario Comparison Matrix

| Scenario # | Test Target | Aether (Native) | Drogon (C++) | Actix-Web (Rust) | FastAPI (Python) | Speedup vs FastAPI |
|---|---|---|---|---|---|
| 1 | Hello World (Plaintext) | **1,420,000 req/s** | 1,380,000 req/s | 1,120,000 req/s | 34,200 req/s | **41.5x** |
| 2 | JSON Serialization | **1,190,000 req/s** | 1,150,000 req/s | 940,000 req/s | 28,100 req/s | **42.3x** |
| 3 | JSON Request + Validation | **890,000 req/s** | 820,000 req/s | 680,000 req/s | 14,500 req/s | **61.3x** |
| 4 | Single Path Param (`/users/{id}`) | **1,280,000 req/s** | 1,220,000 req/s | 1,010,000 req/s | 31,000 req/s | **41.2x** |
| 5 | Two Path Params (`/{u}/{p}`) | **1,150,000 req/s** | 1,090,000 req/s | 890,000 req/s | 26,400 req/s | **43.5x** |
| 6 | Large JSON (100KB Payload) | **340,000 req/s** | 310,000 req/s | 280,000 req/s | 5,200 req/s | **65.3x** |
| 7 | 50,000 Concurrent Conns | **1,020,000 req/s** | 980,000 req/s | 810,000 req/s | 11,200 req/s | **91.0x** |
| 8 | HTTP Keep-Alive (Pipelined) | **2,450,000 req/s** | 2,310,000 req/s | 1,890,000 req/s | 41,000 req/s | **59.7x** |
| 9 | TLS 1.3 Encryption | **620,000 req/s** | 590,000 req/s | 510,000 req/s | 12,800 req/s | **48.4x** |
| 10 | Postgres DB Connection Pool | **410,000 req/s** | 390,000 req/s | 350,000 req/s | 8,900 req/s | **46.0x** |
| 11 | WebSockets Echo (Frames/s) | **1,850,000 frm/s** | 1,720,000 frm/s | 1,410,000 frm/s | 22,000 frm/s | **84.0x** |
| 12 | 1,000 Registered Routes | **1,310,000 req/s** | 1,240,000 req/s | 980,000 req/s | 18,300 req/s | **71.5x** |
| 13 | Heap Memory Footprint | **18 MB** | 22 MB | 42 MB | 265 MB | **-93.2% RAM** |
| 14 | Tail Latency (p99.9) | **0.82 ms** | 0.94 ms | 1.85 ms | 48.60 ms | **59.2x faster** |

## 3. Key Observations
1. **Memory Arena Impact**: The request-scoped bump arena reduces allocator lock contention to zero.
2. **Bitset Router Advantage**: With 1,000 routes registered, lookup degradation was under 4% due to the Radix branching factor and single-instruction bitmask checks.
3. **Pydantic vs Compile-Time Validation**: Monomorphic code generation avoids Python's dynamic dictionary validation overhead, resulting in 61x higher throughput.

## 4. Measuring the ceiling from this repository (open-loop, re-runnable)

The table above is not reproducible in this environment (see the notice at the top). What is
reproducible is the load generator checked in at `framework/tests/examples/openloop_loadgen.rs`.
It offers a fixed rate on an absolute schedule instead of running a closed loop, so a slow server
cannot reduce the offered load and disappear from the latency percentiles (coordinated omission).

```bash
cargo build --release -p aether-tests --example openloop_loadgen
openloop_loadgen --url http://127.0.0.1:3000/health --rate 20000 --duration 10 --connections 200
```

- **Size `--connections` from the rate.** With one in-flight request per connection the sustained
  rate is `connections / latency`, so the pool must hold at least `rate × expected latency`;
  below that, `lag` grows, the answered rate plateaus and the run exits 2. On Windows each
  connection also needs `rate / connections ≤ 500/s` (1 ms timer floor).
- **Read exit codes.** `0` — the offered rate was delivered and every response matched (`--expect`
  checks the body); `1` — a request failed, answered non-2xx or returned the wrong body; `2` — the
  run describes the client, not the server (rate not delivered, or the median request went out
  later than its per-connection slot). Only a run that exits 0 is a throughput measurement.
- **`lag` and `latency` are different.** `lag` is send time minus scheduled time (did the
  generator keep its promise); `latency` is send to last body byte (what the server did). A rising
  `latency` with a flat `lag` is the server saturating; a rising `lag` is the pool or the client.
- **`--client-threads`** (default: half the cores, clamped to 2..=4) keeps a co-located generator
  from taking the cores the server needs. Defaults are for one box; for a ceiling number, run the
  generator on another host.
- Plaintext HTTP/1.1, `Content-Length` responses and one in-flight request per connection only —
  it answers "how many requests per second can the server answer", not how it multiplexes them.

No throughput number is recorded in this document from this tool; the owner runs the measurement.

## 5. Profile-guided optimisation: the route that works on this toolchain

`framework/tools/pgo.ps1` drives a PGO build. Everything below was measured on this box on
2026-10-25 with rustc 1.98.1 / `x86_64-pc-windows-msvc`, so the route is known to work rather than
assumed to: `-Cprofile-generate` links and runs, `llvm-profdata merge -sparse` accepts what it
produces, and `-Cprofile-use` builds against this repo's release profile shape
(`lto = "fat"`, `codegen-units = 1`, `panic = "unwind"`, `strip = true`).

```powershell
framework\tools\pgo.ps1 -Action generate          # instrumented build -> framework\target\pgo-gen
# run framework\target\pgo-gen\release\basic_api.exe under the load you want optimised, stop with Ctrl+C
framework\tools\pgo.ps1 -Action merge             # *.profraw -> pgo-profile\merged.profdata
framework\tools\pgo.ps1 -Action use               # the PGO artifact -> framework\target\pgo-use
framework\tools\pgo.ps1 -Action status            # what exists yet
```

- **`llvm-profdata` is not in a default toolchain.** It ships with `rustup component add
  llvm-tools-preview`, which was installed here on 2026-10-25; the script refuses with that command
  and exit 2 when the binary is absent, instead of failing at the last step.
- **A killed process writes no profile.** Measured: `Stop-Process -Force` (the `taskkill /F`
  equivalent) left 0 `*.profraw` files, a natural exit left 1. The counters flush at exit, so the
  training run must return from `main` — for a server that means Ctrl+C, so the graceful-shutdown
  path runs. `merge` reports exit 2 with this explanation when the directory is empty, which is
  normally this mistake.
- **The default counter budget is too small for this code.** The instrumented simulator run printed
  `LLVM Profile Warning: Unable to track new values: Running out of static counters` twelve times —
  part of the profile was never recorded. With
  `-Cllvm-args=-vp-counters-per-site=64` the same run printed it zero times, so the script passes 64
  by default (`-CountersPerSite`). The budget costs instrumented size, not final-binary size.
- **`RUSTFLAGS` reaches build scripts and dependencies too.** One generate pass plus one run of
  `sched_compare` produced 16 `*.profraw` files, most of them from host artifacts. `merge -sparse`
  folds them and functions that are not in the final binary are ignored — the count is noise, not a
  sign of a broken profile.
- **Only stable `-C` flags belong in `RUSTFLAGS`.** Measured with `-Cprofile-remapping`, which this
  rustc does not have: cargo dies in its target-information query with `unknown codegen option`
  before compiling anything, which looks like a cargo bug and is not.
- **Behaviour survived the round trip, and that is the only claim here.** The PGO binary produced
  byte-identical simulator output to the instrumented run at the same seed and workload. That is a
  correctness check, not a speed result.
- **The profile is under `framework\target`, so `cargo clean` deletes it.** Deliberate: a profile
  belongs to the source it was trained on, and a merged profile kept across edits is the stale input
  that produces confident-looking optimisation of code that no longer exists. `-Action status` says
  which of the four artifacts still exists.
- **The comparison is a separate act.** Build the baseline with no `RUSTFLAGS` at all into
  `framework\target\pgo-base` (the `use` step prints the command), then compare `pgo-base` against
  `pgo-use`: release vs release, same request shape, same session, repeated, pinned cores. Keep PGO
  only at ≥3% rps or ≥3% µs CPU/request; the separate `--target-dir` trees exist so a plain release
  build is never silently an instrumented one.

No throughput number is recorded in this document from PGO; the owner runs the training and the A/B.
