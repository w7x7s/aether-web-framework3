# hamza-benchmarks-benchmark-proposals — Benchmark Proposals

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (proposals, not measurements)
**Source:** hamza-findings-potential-issues.md, hamza-recommendations-validation-strategy.md

## Benchmark harness setup (prerequisite)

Before any benchmark can run, add to `framework/aether/Cargo.toml`:

```toml
[dev-dependencies]
criterion = "0.5"
tikv-allocator = { version = "4", features = ["jemalloc"] }

[[bench]]
name = "handler_throughput"
harness = false

[[bench]]
name = "param_extraction"
harness = false

[[bench]]
name = "state_lookup"
harness = false

[[bench]]
name = "scheduler_contention"
harness = false

[[bench]]
name = "classify_latency"
harness = false
```

Create `framework/aether/benches/` directory with the benchmark files below.

---

## BP-001 — Handler throughput (baseline)

**Purpose:** Establish baseline requests/second for a trivial handler.
**Finding:** PERF-001, PERF-002
**Code:**

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use aether::*;

fn trivial_handler(req: Request) -> Result<Response, Infallible> {
    Ok(Response::new(Body::from("hello")))
}

fn bench_trivial(c: &mut Criterion) {
    let app = AetherApp::new().route("/", trivial_handler);
    // ... bind, serve, send N requests, measure req/sec
    c.bench_function("trivial_handler", |b| b.iter(|| black_box(/* one request */)));
}

criterion_group!(benches, bench_trivial);
criterion_main!(benches);
```

**Measure:** req/sec, p50/p95/p99 latency, allocations per request.
**Pass/fail:** Baseline established; used as comparison for all later changes.

---

## BP-002 — Request-id allocation

**Purpose:** Measure per-request allocation from request ID generation.
**Finding:** PERF-002
**Code:** Benchmark with `x_request_id: true` vs `false`, measure allocations with `tikv-allocator`.

**Measure:** Bytes allocated per request, allocation count.
**Pass/fail:** If >1 allocation per request attributable to request ID, lazy formatting (R-PERF-002) is justified.

---

## BP-003 — Param extraction: owned vs borrowed

**Purpose:** Compare `HashMap<String,String>` (current) vs borrowed `Params<'req>` (proposed).
**Finding:** PERF-004 / ROUTER-002
**Code:** Benchmark read-only param access with 1, 3, 5 params; compare owned vs borrowed.

**Measure:** Allocations per extraction, ns per extraction.
**Pass/fail:** Borrowed view must be zero-allocation and measurably faster for read-only access.

---

## BP-004 — State lookup contention

**Purpose:** Measure `state<T>()` contention under concurrent connections.
**Finding:** CONC-003
**Code:** Run N concurrent connections, each accessing `state<DbPool>()`; measure throughput with 1, 3, 5, 10 concurrent state accesses per request.

**Measure:** req/sec under contention, ns per `state<T>()` call.
**Pass/fail:** Worker-local overlays (R-CONC-002) must reduce contention by >20%.

---

## BP-005 — Scheduler: on vs off under overload

**Purpose:** Measure `SchedulingLayer` benefit under overload.
**Finding:** CONC-001
**Code:** Benchmark with scheduler off (current default), then on. Overload with 2x-5x concurrent connections vs. server capacity.

**Measure:** p99 latency, 503 rate, CPU usage, req/sec.
**Pass/fail:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load.

---

## BP-006 — Mutex<SchedulerEngine> contention

**Purpose:** Measure lock wait time for scheduler admission.
**Finding:** CONC-002
**Code:** Benchmark admission rate with many concurrent connections; measure time spent in `Mutex::lock()`.

**Measure:** Lock wait time (via `perf` lock profiling or custom instrumentation).
**Pass/fail:** Sharded scheduler (R-CONC-001) must reduce lock wait time by >20%.

---

## BP-007 — Keep-alive head-of-line blocking

**Purpose:** Measure whether slow handler blocks next keep-alive request.
**Finding:** CONC-004
**Code:** Send fast request, then slow request (500ms), then fast request on same keep-alive connection; measure time between fast requests.

**Measure:** Time between consecutive fast requests with slow handler in between.
**Pass/fail:** Task-pool option (R-CONC-003) must eliminate head-of-line blocking for slow handlers.

---

## BP-008 — Extension memory budget accuracy

**Purpose:** Measure budget-reported size vs actual heap for undeclared extensions.
**Finding:** MEM-001
**Code:** Insert 1 MiB, 5 MiB, 10 MiB `String` without `owned_heap`; check budget reporting.

**Measure:** Budget-reported bytes vs actual heap bytes.
**Pass/fail:** Budget must report within 2x of actual, or `owned_heap` must be mandatory.

---

## BP-009 — ChunkedBodyDecoder capacity overhead

**Purpose:** Measure `body_capacity_bytes()` vs actual body length for chunked uploads.
**Finding:** MEM-002
**Code:** Upload chunked bodies of 1 MiB, 5 MiB, 10 MiB; compare capacity vs length.

**Measure:** Capacity overhead percentage.
**Pass/fail:** Overhead must be < 50% above actual length.

---

## BP-010 — Connection classification latency

**Purpose:** Measure `classify()` latency with slow clients.
**Finding:** NET-001
**Code:** Connect with TCP, delay first byte by 100ms, 250ms, 500ms; measure time from connect to classification complete.

**Measure:** Classification latency (ms).
**Pass/fail:** Readiness approach (R-NET-001) must reduce latency by >50% for slow clients.

---

## BP-011 — Middleware chain performance

**Purpose:** Measure `Arc<dyn Fn>` middleware chain overhead.
**Finding:** DX-003
**Code:** Benchmark with 1, 3, 5 middlewares in chain; compare with tower `Service` middleware prototype.

**Measure:** ns per request through middleware chain.
**Pass/fail:** Tower middleware must be >= current performance for same middleware count.

---

## BP-012 — Compile time (DX-001 macro impact)

**Purpose:** Measure compile time impact of macro-generated Handler impls.
**Finding:** DX-001
**Code:** `cargo check` / `cargo build` timing with current handwritten impls vs macro-generated up to 16 arity.

**Measure:** `cargo check` time (seconds).
**Pass/fail:** Compile time increase must be <15%.

---

## Benchmark execution commands

```bash
# Baseline throughput
cargo bench --bench handler_throughput

# Allocation profiling
RUSTFLAGS="-Z allocator" cargo bench --bench handler_throughput -- --allocator tikv

# Param extraction
cargo bench --bench param_extraction

# State lookup
cargo bench --bench state_lookup

# Scheduler contention
cargo bench --bench scheduler_contention

# Classification latency
cargo bench --bench classify_latency

# Overload test (external tool)
wrk -t12 -c400 -d30s http://localhost:3000/
```

## Benchmark environment

- **Hardware:** TBD (must be documented with each result)
- **OS:** Windows (win32 per environment)
- **Rust toolchain:** TBD (must be documented)
- **Release profile:** `cargo bench --release` (required for meaningful results)
- **Warmup:** Criterion default (100 warmup iterations)
- **Measurement:** Criterion default (100 measurement iterations, 5 samples)

## Result storage

Benchmark results should be stored in:
```
framework/docs/engineering-research/hamza-benchmarks-benchmark-results.md
```

Each result entry: benchmark ID, date, hardware, toolchain, baseline value, changed value, delta, pass/fail.

## Related documents

- [hamza-benchmarks-benchmark-audit.md](hamza-benchmarks-benchmark-audit.md) — confirms no benchmarks exist
- [hamza-benchmarks-benchmark-results.md](hamza-benchmarks-benchmark-results.md) — to be filled as benchmarks run
- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) — validation gates per finding
