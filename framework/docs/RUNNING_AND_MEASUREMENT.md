# Running the Example and Reproducing Baseline Measurements

This document covers steps 1–3: run the `basic_api` example, measure baseline performance,
and document how to reproduce both. It is written for the **Windows (MSVC)** environment in which
all measurements in this project were taken; Linux parity is tracked separately and not tested here.

## Prerequisites

- Rust toolchain: `rustc 1.98.1`, edition 2024
- Workspace root: `framework/` (this is `C:\Users\hamza\Desktop\nwfm\aether-web-framework\framework`)
- `curl.exe` (Windows System32) or any HTTP client
- PowerShell 5.1 (or any shell that can run a native `.exe`)

## Step 1 — Build and run the `basic_api` example

### Build

From the `framework/` directory:

```powershell
cargo build --release --package aether-examples --bin basic_api
```

This produces `target/release/basic_api.exe`. The build is the `release` profile (fat LTO,
`codegen-units = 1`, `panic = "unwind"`), which is the ship profile. Do not use `dev` for
measurement.

### Run

```powershell
.\target\release\basic_api.exe
```

Expected banner:

```
┌─────────────────────────────────────────────────────────────┐
│ ⚡ AETHER WEB FRAMEWORK (Rust Async HTTP/1.1 Engine)         │
├─────────────────────────────────────────────────────────────┤
│ Environment : development                                   │
│ Address     : http://127.0.0.1:3000                         │
│ Routes      : 5                                             │
│ Workers     : 8 (active; tokio work-stealing)               │
│ Allocator   : System allocator (per-request heap)           │
└─────────────────────────────────────────────────────────────┘
```

### Verify real HTTP responses

From another terminal:

```powershell
curl.exe -sS -i http://127.0.0.1:3000/
```

Expected: `HTTP/1.1 200 OK` with an HTML body.

All five routes:

| Route | Method | Expected |
|-------|--------|----------|
| `/` | GET | HTML welcome page, 200 |
| `/health` | GET | `{"status":"healthy","engine":"Aether Rust"}`, 200 |
| `/api/users` | GET | `[{"id":1,"name":"حمزة"},{"id":2,"name":"سارة"}]`, 200 |
| `/users/{id}` | GET | JSON with `user_id`, 200 (e.g. `/users/hamza`) |
| `/api/items` | POST | echoes body, 200 |

### Configure worker count

The default is `num_cpus::get()` workers. Override with `AETHER_WORKERS`:

```powershell
$env:AETHER_WORKERS=1; .\target\release\basic_api.exe
```

This matters for measurement: see the worker-count trade-off in §Step 2 results below.

### Stop

Press `Ctrl+C` in the server terminal, or kill the process. The server shuts down gracefully
(drain with deadline via `JoinSet`).

## Step 2 — Measure baseline performance

### Build the load generator

```powershell
cargo build --release --package aether-tests --example openloop_loadgen
```

This produces `target/release/examples/openloop_loadgen.exe`. It is an **open-loop** generator:
request *k* goes on the wire at `t0 + k / rate` regardless of whether the previous one returned,
so it measures the server's ceiling, not `concurrency / latency`.

### Prepare the expected-body file (PowerShell quote-stripping workaround)

PowerShell 5.1 strips double-quotes from JSON on the command line, turning a correct body into a
reported mismatch. Write the expected body to a file instead:

```
{"status":"healthy","engine":"Aether Rust"}
```

Save to `C:\Users\hamza\AppData\Local\Temp\kilo\expect_health.txt` (no trailing newline).

### Run a measurement

Syntax:

```powershell
.\target\release\examples\openloop_loadgen.exe `
  --url http://127.0.0.1:3000/health `
  --rate <rps> `
  --duration <seconds> `
  --connections <n> `
  --expect-file <path-to-expect-file> `
  --client-threads <n>
```

- `--rate`: offered requests per second (open loop; the generator paces, the server answers).
- `--duration`: seconds to run.
- `--connections`: one in-flight request per connection; must be at least `rate × expected latency`
  (in seconds). On Windows, `rate / connections ≤ 500/s` (1 ms timer resolution).
- `--client-threads`: default is `cores / 2` clamped to `2..=4`. Keep small (2) when generator and
  server share one machine, so the generator does not steal CPU from the server.
- `--expect-file`: compares the response body byte-for-byte. Omit to skip body validation.

### Baseline results (measured 2026-12-21, Windows, release profile)

Server: `basic_api` on `http://127.0.0.1:3000/health`, 2 client threads.

| Workers | Rate | Result | Latency p50 | Latency p99 | Achieved RPS |
|---------|------|--------|-------------|-------------|-------------|
| 8 | 5 000/s | PASS | 609 µs | 7 858 µs | 4 997 |
| 1 | 5 000/s | PASS | 765 µs | 15 068 µs | 4 987 |
| 8 | 8 500/s | PASS | 2 128 µs | 35 799 µs | 8 466 |
| 8 | 9 000/s | NOT-DELIVERED | 31 773 µs | 94 525 µs | 8 350 |
| 1 | 8 500/s | NOT-DELIVERED | 64 509 µs | 175 524 µs | 4 408 |

**Interpretation:**

- **Throughput ceiling:** ~8 500–8 700 rps with 8 workers; ~4 400–4 500 rps with 1 worker on this box.
- **Worker trade-off:** at 5 000/s both configurations pass with sub-millisecond p50 latency. At
  8 500/s, 1 worker saturates (~4 400 rps achieved, 64 ms p50 latency) while 8 workers pass cleanly.
  Fewer workers = lower per-request CPU at low rates; more workers = higher ceiling at high rates.
- **Exit code 0 = PASS** (all scheduled requests answered 2xx with expected body, rate delivered).
- **Exit code 2 = NOT-DELIVERED** (offered rate not delivered; the shortfall is the server's own
  rate or the co-located generator, not necessarily a bug in either). Do not publish a number from
  an exit-2 run as a server ceiling.

### Reproduce the full sweep

```powershell
# Start server (one terminal)
$env:AETHER_WORKERS=8; .\target\release\basic_api.exe

# In another terminal, run each rate (wait for each to finish before the next)
.\target\release\examples\openloop_loadgen.exe --url http://127.0.0.1:3000/health --rate 5000 --duration 10 --connections 200 --expect-file C:\Users\hamza\AppData\Local\Temp\kilo\expect_health.txt --client-threads 2
.\target\release\examples\openloop_loadgen.exe --url http://127.0.0.1:3000/health --rate 8500 --duration 10 --connections 300 --expect-file C:\Users\hamza\AppData\Local\Temp\kilo\expect_health.txt --client-threads 2
.\target\release\examples\openloop_loadgen.exe --url http://127.0.0.1:3000/health --rate 9000 --duration 10 --connections 300 --expect-file C:\Users\hamza\AppData\Local\Temp\kilo\expect_health.txt --client-threads 2
```

Then repeat with `$env:AETHER_WORKERS=1` for the 1-worker arm.

### Notes on what these numbers are / are not

- Measured on Windows (MSVC), release profile, co-located generator + server. Linux/WSL not tested.
- Plaintext HTTP/1.1 only, one in-flight request per connection, `Content-Length` responses only.
- Not compared against Axum, Actix, or any other framework in this run. Earlier cross-framework
  comparisons in this repo are marked inconclusive (33–59 % run-to-run noise); no framework is
  claimed universally faster. See `docs/BENCHMARKS.md` (§1–2: `NOT VERIFIED`, do not cite).
- These numbers belong to this machine and this workload (`/health` returns a 43-byte JSON body).
  A heavier handler (JSON serialization, DB query) will lower the ceiling proportionally.

## Step 3 — How to run (summary for a new developer)

1. `cd framework`
2. `cargo build --release --package aether-examples --bin basic_api`
3. `.\target\release\basic_api.exe` (or `$env:AETHER_WORKERS=1; .\target\release\basic_api.exe`)
4. `curl.exe http://127.0.0.1:3000/health` → should return `{"status":"healthy","engine":"Aether Rust"}`
5. To measure: build `openloop_loadgen`, write the expected body to a file, run against `/health`
   at your target rate, and read the `achieved_rps` and `result:` lines.

## Related

- `docs/DEPLOYMENT.md` — production deployment (compiler flags, Linux sysctl, Dockerfile, TLS).
- `docs/BENCHMARKS.md` — benchmark methodology and the `NOT VERIFIED` cross-framework matrix.
- `framework/aether/src/config.rs` — `AetherConfig`, `AETHER_WORKERS` parsing.
- `framework/tests/examples/openloop_loadgen.rs` — load generator source (read before trusting any number).
