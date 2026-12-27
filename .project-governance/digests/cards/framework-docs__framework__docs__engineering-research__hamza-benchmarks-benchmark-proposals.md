# hamza-benchmarks-benchmark-proposals — Benchmark Proposals

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.6 KiB, 239 line(s), sha256 `32b15876e663`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS (proposals, not measurements) **Source:** hamza-findings-potential-issues.md, hamza-recommendations-validation-strategy.md - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:3`

## Headings

- ## BP-003 — Param extraction: owned vs borrowed
- ## BP-004 — State lookup contention
- ## BP-005 — Scheduler: on vs off under overload
- ## BP-006 — Mutex<SchedulerEngine> contention
- ## BP-007 — Keep-alive head-of-line blocking
- ## BP-008 — Extension memory budget accuracy
- ## BP-009 — ChunkedBodyDecoder capacity overhead
- ## BP-010 — Connection classification latency
- ## BP-011 — Middleware chain performance
- ## BP-012 — Compile time (DX-001 macro impact)
- ## Benchmark execution commands
- ## Benchmark environment
- ## Result storage
- ## Related documents

## Key lines (verbatim)

- [decision] **Measure:** Allocations per extraction, ns per extraction. **Pass/fail:** Borrowed view must be zero-allocation and measurably faster for read-only access. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:88`
- [decision] **Measure:** req/sec under contention, ns per `state<T>()` call. **Pass/fail:** Worker-local overlays (R-CONC-002) must reduce contention by >20%. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:99`
- [decision] **Measure:** p99 latency, 503 rate, CPU usage, req/sec. **Pass/fail:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:110`
- [decision] **Measure:** Lock wait time (via `perf` lock profiling or custom instrumentation). **Pass/fail:** Sharded scheduler (R-CONC-001) must reduce lock wait time by >20%. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:121`
- [number] **Purpose:** Measure whether slow handler blocks next keep-alive request. **Finding:** CONC-004 **Code:** Send fast request, then slow request (500ms), then fast request on same keep-alive connection; measure time between fast requests. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:128`
- [number] **Purpose:** Measure `classify()` latency with slow clients. **Finding:** NET-001 **Code:** Connect with TCP, delay first byte by 100ms, 250ms, 500ms; measure time from connect to classification complete. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:161`

## Decision coverage (verbatim)

### hamza-benchmarks-benchmark-proposals — Benchmark Proposals - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (proposals, not measurements)
**Source:** hamza-findings-potential-issues.md, hamza-recommendations-validation-strategy.md - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:3`

### Benchmark harness setup (prerequisite) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:8`

Before any benchmark can run, add to `framework/aether/Cargo.toml`: - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:10`

Create `framework/aether/benches/` directory with the benchmark files below. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:38`

### BP-001 — Handler throughput (baseline) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:42`

**Purpose:** Establish baseline requests/second for a trivial handler.
**Finding:** PERF-001, PERF-002
**Code:** - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:44`

**Measure:** req/sec, p50/p95/p99 latency, allocations per request.
**Pass/fail:** Baseline established; used as comparison for all later changes. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:66`

### BP-002 — Request-id allocation - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:71`

**Purpose:** Measure per-request allocation from request ID generation.
**Finding:** PERF-002
**Code:** Benchmark with `x_request_id: true` vs `false`, measure allocations with `tikv-allocator`. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:73`

**Measure:** Bytes allocated per request, allocation count.
**Pass/fail:** If >1 allocation per request attributable to request ID, lazy formatting (R-PERF-002) is justified. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:77`

### BP-003 — Param extraction: owned vs borrowed - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:82`

**Purpose:** Compare `HashMap<String,String>` (current) vs borrowed `Params<'req>` (proposed).
**Finding:** PERF-004 / ROUTER-002
**Code:** Benchmark read-only param access with 1, 3, 5 params; compare owned vs borrowed. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:84`

**Measure:** Allocations per extraction, ns per extraction.
**Pass/fail:** Borrowed view must be zero-allocation and measurably faster for read-only access. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:88`

### BP-004 — State lookup contention - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:93`

**Purpose:** Measure `state<T>()` contention under concurrent connections.
**Finding:** CONC-003
**Code:** Run N concurrent connections, each accessing `state<DbPool>()`; measure throughput with 1, 3, 5, 10 concurrent state accesses per request. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:95`

**Measure:** req/sec under contention, ns per `state<T>()` call.
**Pass/fail:** Worker-local overlays (R-CONC-002) must reduce contention by >20%. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:99`

### BP-005 — Scheduler: on vs off under overload - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:104`

**Purpose:** Measure `SchedulingLayer` benefit under overload.
**Finding:** CONC-001
**Code:** Benchmark with scheduler off (current default), then on. Overload with 2x-5x concurrent connections vs. server capacity. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:106`

**Measure:** p99 latency, 503 rate, CPU usage, req/sec.
**Pass/fail:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:110`

### BP-006 — Mutex<SchedulerEngine> contention - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:115`

**Purpose:** Measure lock wait time for scheduler admission.
**Finding:** CONC-002
**Code:** Benchmark admission rate with many concurrent connections; measure time spent in `Mutex::lock()`. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:117`

**Measure:** Lock wait time (via `perf` lock profiling or custom instrumentation).
**Pass/fail:** Sharded scheduler (R-CONC-001) must reduce lock wait time by >20%. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:121`

### BP-007 — Keep-alive head-of-line blocking - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:126`

**Purpose:** Measure whether slow handler blocks next keep-alive request.
**Finding:** CONC-004
**Code:** Send fast request, then slow request (500ms), then fast request on same keep-alive connection; measure time between fast requests. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:128`

**Measure:** Time between consecutive fast requests with slow handler in between.
**Pass/fail:** Task-pool option (R-CONC-003) must eliminate head-of-line blocking for slow handlers. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:132`

### BP-008 — Extension memory budget accuracy - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:137`

**Purpose:** Measure budget-reported size vs actual heap for undeclared extensions.
**Finding:** MEM-001
**Code:** Insert 1 MiB, 5 MiB, 10 MiB `String` without `owned_heap`; check budget reporting. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:139`

**Measure:** Budget-reported bytes vs actual heap bytes.
**Pass/fail:** Budget must report within 2x of actual, or `owned_heap` must be mandatory. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:143`

### BP-009 — ChunkedBodyDecoder capacity overhead - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:148`

**Purpose:** Measure `body_capacity_bytes()` vs actual body length for chunked uploads.
**Finding:** MEM-002
**Code:** Upload chunked bodies of 1 MiB, 5 MiB, 10 MiB; compare capacity vs length. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:150`

**Measure:** Capacity overhead percentage.
**Pass/fail:** Overhead must be < 50% above actual length. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:154`

### BP-010 — Connection classification latency - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:159`

**Purpose:** Measure `classify()` latency with slow clients.
**Finding:** NET-001
**Code:** Connect with TCP, delay first byte by 100ms, 250ms, 500ms; measure time from connect to classification complete. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:161`

**Measure:** Classification latency (ms).
**Pass/fail:** Readiness approach (R-NET-001) must reduce latency by >50% for slow clients. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:165`

### BP-011 — Middleware chain performance - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:170`

**Purpose:** Measure `Arc<dyn Fn>` middleware chain overhead.
**Finding:** DX-003
**Code:** Benchmark with 1, 3, 5 middlewares in chain; compare with tower `Service` middleware prototype. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:172`

**Measure:** ns per request through middleware chain.
**Pass/fail:** Tower middleware must be >= current performance for same middleware count. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:176`

### BP-012 — Compile time (DX-001 macro impact) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:181`

**Purpose:** Measure compile time impact of macro-generated Handler impls.
**Finding:** DX-001
**Code:** `cargo check` / `cargo build` timing with current handwritten impls vs macro-generated up to 16 arity. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:183`

**Measure:** `cargo check` time (seconds).
**Pass/fail:** Compile time increase must be <15%. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:187`

### Benchmark environment - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:217`

- **Hardware:** TBD (must be documented with each result) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:219`

- **OS:** Windows (win32 per environment) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:220`

- **Rust toolchain:** TBD (must be documented) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:221`

- **Release profile:** `cargo bench --release` (required for meaningful results) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:222`

- **Warmup:** Criterion default (100 warmup iterations) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:223`

- **Measurement:** Criterion default (100 measurement iterations, 5 samples) - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:224`

### Result storage - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:226`

Benchmark results should be stored in: - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:228`

Each result entry: benchmark ID, date, hardware, toolchain, baseline value, changed value, delta, pass/fail. - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:233`

### Related documents - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:235`

- [hamza-benchmarks-benchmark-audit.md](hamza-benchmarks-benchmark-audit.md) — confirms no benchmarks exist - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:237`

- [hamza-benchmarks-benchmark-results.md](hamza-benchmarks-benchmark-results.md) — to be filled as benchmarks run - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:238`

- [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) — validation gates per finding - `framework/docs/engineering-research/hamza-benchmarks-benchmark-proposals.md:239`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-benchmarks-benchmark-proposals — Benchmark Proposals | 1 | 4 |
| Benchmark harness setup (prerequisite) | 8 | 2 |
| BP-001 — Handler throughput (baseline) | 42 | 5 |
| BP-002 — Request-id allocation | 71 | 5 |
| BP-003 — Param extraction: owned vs borrowed | 82 | 5 |
| BP-004 — State lookup contention | 93 | 5 |
| BP-005 — Scheduler: on vs off under overload | 104 | 5 |
| BP-006 — Mutex<SchedulerEngine> contention | 115 | 5 |
| BP-007 — Keep-alive head-of-line blocking | 126 | 5 |
| BP-008 — Extension memory budget accuracy | 137 | 5 |
| BP-009 — ChunkedBodyDecoder capacity overhead | 148 | 5 |
| BP-010 — Connection classification latency | 159 | 5 |
| BP-011 — Middleware chain performance | 170 | 5 |
| BP-012 — Compile time (DX-001 macro impact) | 181 | 5 |
| Benchmark execution commands | 192 | 0 |
| Benchmark environment | 217 | 6 |
| Result storage | 226 | 2 |
| Related documents | 235 | 3 |

per-file cap: 577 quoted decision lines

