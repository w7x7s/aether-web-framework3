# hamza-findings-potential-issues — Potential / Hypothesis Issues

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** HYPOTHESIS / INFERRED / UNVERIFIED
**Source:** Source inspection, comparison with references

## Potential issues requiring validation

These issues are inferred from source inspection or comparison with reference implementations but have NOT been confirmed by measurement. They require validation before acting on.

---

## PERF-001 — Handler clone in dispatch

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/serve.rs:961` (`let handler = handler.clone();`)

**Current behavior:** `dispatch()` clones `HandlerEntry` (`Arc`) before running the handler. The clone is a refcount bump.

**Hypothesis:** The clone is cheap (atomic refcount), but indicates the handler is not moved directly. Under extreme throughput, the atomic refcount operations on `HandlerEntry` and `MiddlewareEntry` `Arc`s could be measurable.

**Reference comparison:** Axum's tower `Service` clones `Service` similarly (refcount). Xitca's `enclosed_fn` avoids boxing entirely.

**Validation required:** Benchmark request throughput with/without the `Arc` clone. Use `perf` or `cargo flamegraph` to check if `Arc::clone` on handler appears in hot path.

**Related:** PERF-002, CONC-001

---

## PERF-002 — Request-id alloc/copy per request

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:73-90` (`next_request_id`), `framework/aether/src/serve.rs:327` (`let req_id_str = parts.request_id.clone();`)

**Current behavior:** `next_request_id()` formats a `String` ("req_" + 16 hex digits) via manual hex encoding (one allocation). `serve()` clones `parts.request_id` for the response header.

**Hypothesis:** Every request pays one allocation for the ID string plus one clone. Under high request rates, this is a per-request allocation that could be avoided.

**Proposed solution:** Generate the ID as a `u64` and format lazily only when needed (for the response header and logging). Or use a thread-local buffer for formatting.

**Validation required:** Benchmark with `x_request_id: true` vs `false`; measure allocation rate with `jemalloc` or `tikv-allocator` profiling.

**Related:** PERF-001, PERF-003

---

## PERF-003 — Request-id dedupe blocked by mutable contract

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** HYPOTHESIS

**Aether source:** `framework/aether/src/serve.rs:313-327`, `app.rs:553` (`RequestParts.request_id: String`)

**Current behavior:** The request ID is generated in `serve()` and must reach both the `RequestContext` (for the handler) and the response header. It's copied, not moved, because `parts` carries the original into `RequestContext`.

**Hypothesis:** Deduplication (generating once, borrowing for response) would require the response to borrow from `parts`, which moves into dispatch. Not clearly feasible without restructuring.

**Validation required:** Determine if request-id formatting is actually a bottleneck before investing in dedupe.

**Related:** PERF-002

---

## CONC-001 — Scheduler integration present, real-path gain unproven

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** HYPOTHESIS

**Aether source:** `framework/aether/src/scheduling.rs` (entire file), `framework/aether/src/serve.rs:965-975` (admission in `dispatch()`)

**Current behavior:** `SchedulingLayer` provides bounded queue + memory budget + 503 on overflow. Opt-in — not enabled by default (no `scheduling` field set unless configured).

**Hypothesis:** The scheduler provides admission control benefits under overload, but no measurements confirm the gain vs. the `Mutex<SchedulerEngine>` lock overhead under normal load.

**Reference comparison:** Tower's `poll_ready` provides backpressure without admission queues. Actix uses worker limits.

**Validation required:** Benchmark under overload (many concurrent connections) with scheduler on vs off. Measure p99 latency, 503 rate, and CPU usage.

**Related:** CONC-002, MEM-001

---

## MEM-002 — ChunkedBodyDecoder Vec doubling

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/http/src/parser.rs:907-932` (`ChunkedBodyDecoder.body: Vec<u8>`, `body_capacity_bytes()`)
**Reference source:** Xitca-web zero-copy extractors (borrow instead of accumulate)

**Current behavior:** `ChunkedBodyDecoder` accumulates decoded body in a `Vec<u8>` that grows by doubling. `body_capacity_bytes()` reports allocated capacity (2 MiB block for 1.5 MiB body).

**Hypothesis:** For chunked bodies, the decoder's `Vec` doubling can overallocate by up to 2x. For streamed bodies, `stream_feed()` clears after each feed, but for buffered chunked bodies (`parse_request_incremental`), the whole body is held.

**Validation required:** Measure memory usage of chunked body uploads at various sizes; compare capacity vs. actual length.

**Related:** MEM-001, HTTP-002

---

## MEM-003 — AppStateContainer HashMap downcast overhead

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:307-337`
**Reference source:** Actix `Data<T>` (`Arc<T>`, no downcast); Axum static generic `S` (no downcast)

**Current behavior:** `state<T>()` calls `any.clone().downcast::<T>()` on every access. `Arc<dyn Any + Send + Sync>` downcast requires `TypeId` comparison.

**Hypothesis:** The `downcast` on every state access adds overhead. For frequently accessed state (e.g., database pool), this is per-request.

**Validation required:** Benchmark `state<T>()` access vs. direct `Arc<T>`; measure downcast cost.

**Related:** CONC-003

---

## NET-002 — TLS shutdown without deadline pins connection task

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Medium
**Evidence class:** DOCUMENTED (in source test comments)

**Aether source:** `framework/aether/src/transport.rs:624-636` (test documents that `shutdown()` can pend for 2s+ with full send buffer); `transport.rs:72-83` (`shutdown_within` bounds TLS arm)
**Reference source:** None — Aether-specific

**Current behavior:** `shutdown_within()` bounds TLS shutdown with a deadline. The plaintext arm is a single `shutdown(Write)` syscall (no deadline needed). The TLS arm uses `tokio::time::timeout(deadline, s.shutdown())`.

**Hypothesis:** If `shutdown_within` is not called everywhere a TLS stream is dropped, a non-reading peer can pin the connection task during shutdown.

**Validation required:** Audit all TLS stream drop paths to confirm `shutdown_within` is used.

**Related:** None

---

## DX-002 — No derive macro for custom extractors

**Category:** Developer Experience
**Subsystem:** middleware
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/extract.rs` (not deep-read; exports listed in `lib.rs:84`)
**Reference source:** Axum (derive macros for extractors); Rocket (proc macros)

**Hypothesis:** Aether's extractor system requires manual `FromRequest`/`FromRequestParts` impls. No derive macro was observed in the exports.

**Validation required:** Read `extract.rs` fully to confirm no derive macros exist.

**Related:** DX-001

---

## DX-003 — Middleware type-erased (Arc<dyn Fn>)

**Category:** Developer Experience
**Subsystem:** middleware
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:1093-1094` (`MiddlewareEntry = Arc<dyn Fn(...)>`)
**Reference source:** Xitca-web `enclosed_fn`/`enclosed` (unboxed, inlined); Axum `tower::Layer` (monomorphized)

**Hypothesis:** `Arc<dyn Fn>` prevents inlining and adds indirection per middleware call. Middleware chain is less efficient than monomorphized or unboxed alternatives.

**Validation required:** Benchmark middleware chain with 1, 3, 5 middlewares; compare with monomorphized alternative.

**Related:** DX-001

---

## Summary: validation priority

| Priority | Finding | Validation method |
|---|---|---|
| High | DX-001 (arity) | Compile check + DX feedback |
| High | PERF-004 (params clone) | Benchmark param extraction |
| Medium | CONC-002 (Mutex contention) | Contention benchmark |
| Medium | CONC-003 (state sharding) | State lookup benchmark |
| Medium | CONC-001 (scheduler gain) | Overload benchmark on/off |
| Low | PERF-001 (handler clone) | Profile `Arc::clone` in hot path |
| Low | PERF-002 (request-id alloc) | Allocation profiling |
| Low | MEM-002 (Vec doubling) | Memory measurement |
| Low | MEM-003 (downcast overhead) | Benchmark `state<T>()` |
| Low | NET-001 (classify sleep) | Latency benchmark |
| Low | NET-002 (TLS shutdown) | Audit drop paths |
