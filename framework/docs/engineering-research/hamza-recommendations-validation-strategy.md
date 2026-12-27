# hamza-recommendations-validation-strategy — Validation Strategy

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (validation plan, not measurements)
**Source:** hamza-findings-potential-issues.md, hamza-recommendations-improvement-roadmap.md

## Validation principles

1. **No benchmark, no change** — Performance-affecting recommendations require measurement before implementation.
2. **Correctness first** — Correctness fixes (R-HTTP-001, R-NET-002) can proceed without benchmarks but need tests.
3. **Baseline first** — Establish baseline measurements before any change.
4. **One variable at a time** — Each benchmark isolates one change.
5. **Reproducible** — All benchmarks must be runnable with `cargo bench` or a documented script.

## Benchmark categories

| Category | Purpose | Tool | When |
|---|---|---|---|
| Throughput | Requests per second | `criterion` / `wrk` | Before/after perf changes |
| Latency | p50/p95/p99 response time | `criterion` / `wrk` | Before/after perf changes |
| Allocation | Bytes allocated per request | `tikv-allocator` / `jemalloc` | PERF-002, PERF-001 |
| Contention | Lock wait time | `criterion` with concurrent threads | CONC-001, CONC-002, CONC-003 |
| Memory | RSS, peak heap | `valgrind` / `dhats` / `heaptrack` | MEM-001, MEM-002 |
| Compile time | `cargo check` / `cargo build` time | `cargo-timing` | DX-001, DX-002 |
| Correctness | Unit/integration tests | `cargo test` | All changes |

## Validation plan per finding

### PERF-001 — Handler clone in dispatch

**Baseline:** Measure `Arc::clone` on `HandlerEntry` in hot path using `cargo flamegraph` or `perf`.

**Test:** Benchmark request throughput with a trivial handler, comparing current code vs. code without the clone.

**Pass criterion:** If `Arc::clone` appears in top 10 hot functions, removing it is justified. Otherwise, leave as-is.

**Required tools:** `perf`, `cargo flamegraph`, `criterion`

---

### PERF-002 — Request-id alloc/copy per request

**Baseline:** Measure allocation rate with `x_request_id: true` using `tikv-allocator` profiling.

**Test:** Compare allocation count with/without request ID generation.

**Pass criterion:** If >1 allocation per request attributable to request ID, lazy formatting is justified.

**Required tools:** `tikv-allocator`, `cargo bench`

---

### PERF-004 / ROUTER-002 — Router params clone

**Baseline:** Benchmark param extraction with current `HashMap<String,String>` approach.

**Test:** Implement borrowed `Params<'req>` view; benchmark read-only param access.

**Pass criterion:** Zero-allocation borrowed view must be measurably faster than HashMap for read-only access.

**Required tools:** `criterion`, `tikv-allocator`

---

### CONC-001 — Scheduler gain vs lock overhead

**Baseline:** Benchmark with scheduler off (current default), measure p99 latency under overload.

**Test:** Enable `SchedulingLayer`, repeat overload benchmark. Compare p99 latency, 503 rate, CPU usage.

**Pass criterion:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load.

**Required tools:** `criterion`, `wrk` (for overload), `cargo bench`

---

### CONC-002 — Mutex<SchedulerEngine> contention

**Baseline:** Benchmark admission rate with many concurrent connections, measure lock wait time.

**Test:** Implement sharded scheduler; repeat benchmark.

**Pass criterion:** Sharded scheduler must reduce lock wait time by >20% under high concurrency.

**Required tools:** `criterion` with concurrent threads, `perf` (lock profiling)

---

### CONC-003 — State lookup contention

**Baseline:** Benchmark `state<T>()` access rate with concurrent connections.

**Test:** Implement worker-local overlays; repeat benchmark.

**Pass criterion:** Worker-local state must reduce `HashMap` contention by >20% for worker-local state.

**Required tools:** `criterion`, `tikv-allocator`

---

### CONC-004 — Handler inline on connection task

**Baseline:** Benchmark keep-alive pipelining with mixed fast/slow handlers.

**Test:** Implement task-pool option for slow handlers; compare head-of-line blocking.

**Pass criterion:** Slow handler must not delay next request on same connection when using task pool.

**Required tools:** `wrk` (keep-alive), `criterion`

---

### MEM-001 — Extension pricing accuracy

**Baseline:** Measure budget-reported size vs. actual heap size for undeclared extensions.

**Test:** Insert 10 MiB `String` without `owned_heap` declaration; check budget reporting.

**Pass criterion:** Budget must report within 2x of actual heap size, or declaration must be mandatory.

**Required tools:** `dhats` / `heaptrack`, unit test

---

### MEM-002 — ChunkedBodyDecoder Vec doubling

**Baseline:** Measure `body_capacity_bytes()` vs. actual body length for chunked uploads.

**Test:** Upload bodies of 1 MiB, 5 MiB, 10 MiB chunked; compare capacity vs. length.

**Pass criterion:** Capacity overhead must be < 50% above actual length.

**Required tools:** Unit test, `dhats`

---

### MEM-003 — AppStateContainer downcast overhead

**Baseline:** Benchmark `state<T>()` access rate.

**Test:** Compare with direct `Arc<T>` access (bypassing downcast).

**Pass criterion:** If downcast adds >10% overhead for frequent state access, consider caching.

**Required tools:** `criterion`

---

### HTTP-001 — Allow header duplication

**Baseline:** Code review of all `add_header("Allow", ...)` call sites.

**Test:** Integration test sending OPTIONS and 405 responses; check for duplicate `Allow` headers.

**Pass criterion:** No duplicate `Allow` headers on any response.

**Required tools:** `cargo test`, integration test

---

### NET-001 — classify() sleep granularity

**Baseline:** Measure connection classification latency with slow clients (first byte delayed).

**Test:** Implement `TcpStream::readable()` readiness; repeat benchmark.

**Pass criterion:** Readiness approach must reduce classification latency by >50% for slow clients.

**Required tools:** `criterion`, custom slow-client test

---

### NET-002 — TLS shutdown drop paths

**Baseline:** Code audit of all TLS stream drop paths.

**Test:** Verify `shutdown_within()` is called on every TLS drop path; add test that hangs if not.

**Pass criterion:** All TLS drop paths use `shutdown_within()` with a deadline.

**Required tools:** Code review, unit test with timeout

---

### DX-001 — Handler arity

**Baseline:** Confirm current max arity (4) via compile test.

**Test:** Add macro-generated impls up to 16; compile test with 5, 8, 16 argument handlers.

**Pass criterion:** Handlers with 5-16 arguments compile and run correctly.

**Required tools:** `cargo check`, compile test

---

### DX-002 — Derive macros for extractors

**Baseline:** Read `extract.rs` to confirm no derive macros exist.

**Test:** Implement `#[derive(FromRequestParts)]`; derive a custom extractor; compile test.

**Pass criterion:** Custom extractor with derive macro compiles and extracts correctly.

**Required tools:** `cargo check`, `proc-macro2`, `quote`, `syn`

---

### DX-003 — Middleware type erasure

**Baseline:** Benchmark middleware chain with 1, 3, 5 middlewares.

**Test:** Implement tower `Service` middleware; benchmark same configurations.

**Pass criterion:** Tower middleware must be >= current performance for same middleware count.

**Required tools:** `criterion`

---

### WS-001 — WebSocket sentinel removal

**Baseline:** WebSocket upgrade correctness test (current).

**Test:** Implement `ServeOutcome::WebSocketUpgrade`; repeat all WebSocket tests.

**Pass criterion:** All existing WebSocket tests pass with new upgrade path.

**Required tools:** `cargo test`, WebSocket integration tests

---

### WS-003 — Unify ws_handlers

**Baseline:** WebSocket routing tests.

**Test:** Implement unified `HandlerType` enum; repeat WebSocket routing tests.

**Pass criterion:** All WebSocket routes still route correctly; no regression.

**Required tools:** `cargo test`, WebSocket integration tests

---

### ARCH-001 — File split

**Baseline:** Current `cargo test` passes.

**Test:** Split `app.rs` and `serve.rs`; run full `cargo test`.

**Pass criterion:** All tests pass; no behavior change (line count reduction only).

**Required tools:** `cargo test`

---

### ARCH-002 — runtime/ crate fate

**Baseline:** `grep -r "runtime::" --include="*.rs" .` to find usages.

**Test:** If no production usages, remove `runtime/` crate. If usages exist, complete and migrate.

**Pass criterion:** Codebase compiles without `runtime/` crate (if removed) or with migrated usage (if completed).

**Required tools:** `grep`, `cargo build`

---

## Benchmark infrastructure

### Criterion setup

Add to `framework/aether/benches/`:
```rust
// benches/handler_throughput.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn handler_throughput(c: &mut Criterion) {
    // ... setup AetherApp, send N requests, measure req/sec
}

criterion_group!(benches, handler_throughput);
criterion_main!(benches);
```

### Allocation profiling

Add `tikv-allocator` to dev-dependencies:
```toml
[dev-dependencies]
tikv-allocator = { version = "4", features = ["jemalloc"] }
```

### Overload testing

Use `wrk` or `hey` for concurrent connection testing:
```
wrk -t12 -c400 -d30s http://localhost:3000/
```

### Pass/fail gates

| Gate | Threshold |
|---|---|
| No new allocations per request (PERF-002) | 0 new allocs for trivial handler |
| Lock wait time reduction (CONC-002) | >20% reduction |
| State lookup contention (CONC-003) | >20% reduction |
| Classification latency (NET-001) | >50% reduction |
| Compile time increase (DX-001) | <15% increase |
| Memory budget accuracy (MEM-001) | Within 2x of actual |

## Validation timeline

| Week | Activity |
|---|---|
| 1 | Baseline benchmarks (throughput, latency, allocation) |
| 2 | Implement R-HTTP-001, R-PERF-002, R-MEM-002 (quick wins) |
| 3 | Implement R-ARCH-001 (file split), R-NET-002 (TLS audit) |
| 4 | Benchmark CONC-001, CONC-002, PERF-004 (validation before change) |
| 5 | Implement R-DX-001, R-MEM-001 (validated changes) |
| 6 | Implement R-CONC-003, R-WS-001, R-NET-001 |
| 7 | Implement R-CONC-001, R-CONC-002 (high effort, post-validation) |

## Owner approval required before

- R-MEM-001 (breaking API change to `insert_extension_sized`)
- R-ARCH-002 (remove vs complete runtime/)
- R-DX-001 / R-DX-002 (public API changes)
- R-CONC-001 / R-CONC-002 (architecture changes)
