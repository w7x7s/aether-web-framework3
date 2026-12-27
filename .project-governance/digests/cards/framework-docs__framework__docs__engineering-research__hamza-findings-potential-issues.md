# hamza-findings-potential-issues — Potential / Hypothesis Issues

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-potential-issues.md`
- role: framework-docs / kind: markdown / status: live
- size: 8.8 KiB, 206 line(s), sha256 `decabe1f9144`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** HYPOTHESIS / INFERRED / UNVERIFIED **Source:** Source inspection, comparison with references - `framework/docs/engineering-research/hamza-findings-potential-issues.md:3`

## Headings

- # hamza-findings-potential-issues — Potential / Hypothesis Issues
- ## Potential issues requiring validation
- ## PERF-001 — Handler clone in dispatch
- ## PERF-002 — Request-id alloc/copy per request
- ## PERF-003 — Request-id dedupe blocked by mutable contract
- ## CONC-001 — Scheduler integration present, real-path gain unproven
- ## MEM-002 — ChunkedBodyDecoder Vec doubling
- ## MEM-003 — AppStateContainer HashMap downcast overhead
- ## NET-002 — TLS shutdown without deadline pins connection task
- ## DX-002 — No derive macro for custom extractors
- ## DX-003 — Middleware type-erased (Arc<dyn Fn>)
- ## Summary: validation priority

## Key lines (verbatim)

- [decision] **Current behavior:** The request ID is generated in `serve()` and must reach both the `RequestContext` (for the handler) and the response header. It's copied, not moved, because `parts` carries the original into `RequestContext`. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:65`
- [number] **Current behavior:** `ChunkedBodyDecoder` accumulates decoded body in a `Vec<u8>` that grows by doubling. `body_capacity_bytes()` reports allocated capacity (2 MiB block for 1.5 MiB body). - `framework/docs/engineering-research/hamza-findings-potential-issues.md:106`

## Decision coverage (verbatim)

### hamza-findings-potential-issues — Potential / Hypothesis Issues - `framework/docs/engineering-research/hamza-findings-potential-issues.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** HYPOTHESIS / INFERRED / UNVERIFIED
**Source:** Source inspection, comparison with references - `framework/docs/engineering-research/hamza-findings-potential-issues.md:3`

### Potential issues requiring validation - `framework/docs/engineering-research/hamza-findings-potential-issues.md:8`

These issues are inferred from source inspection or comparison with reference implementations but have NOT been confirmed by measurement. They require validation before acting on. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:10`

### PERF-001 — Handler clone in dispatch - `framework/docs/engineering-research/hamza-findings-potential-issues.md:14`

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:16`

**Aether source:** `framework/aether/src/serve.rs:961` (`let handler = handler.clone();`) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:21`

**Current behavior:** `dispatch()` clones `HandlerEntry` (`Arc`) before running the handler. The clone is a refcount bump. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:23`

**Hypothesis:** The clone is cheap (atomic refcount), but indicates the handler is not moved directly. Under extreme throughput, the atomic refcount operations on `HandlerEntry` and `MiddlewareEntry` `Arc`s could be measurable. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:25`

**Reference comparison:** Axum's tower `Service` clones `Service` similarly (refcount). Xitca's `enclosed_fn` avoids boxing entirely. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:27`

**Validation required:** Benchmark request throughput with/without the `Arc` clone. Use `perf` or `cargo flamegraph` to check if `Arc::clone` on handler appears in hot path. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:29`

**Related:** PERF-002, CONC-001 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:31`

### PERF-002 — Request-id alloc/copy per request - `framework/docs/engineering-research/hamza-findings-potential-issues.md:35`

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:37`

**Aether source:** `framework/aether/src/app.rs:73-90` (`next_request_id`), `framework/aether/src/serve.rs:327` (`let req_id_str = parts.request_id.clone();`) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:42`

**Current behavior:** `next_request_id()` formats a `String` ("req_" + 16 hex digits) via manual hex encoding (one allocation). `serve()` clones `parts.request_id` for the response header. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:44`

**Hypothesis:** Every request pays one allocation for the ID string plus one clone. Under high request rates, this is a per-request allocation that could be avoided. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:46`

**Proposed solution:** Generate the ID as a `u64` and format lazily only when needed (for the response header and logging). Or use a thread-local buffer for formatting. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:48`

**Validation required:** Benchmark with `x_request_id: true` vs `false`; measure allocation rate with `jemalloc` or `tikv-allocator` profiling. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:50`

**Related:** PERF-001, PERF-003 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:52`

## PERF-003 — Request-id dedupe blocked by mutable contract - `framework/docs/engineering-research/hamza-findings-potential-issues.md:56`

**Category:** Performance
**Subsystem:** request-lifecycle
**Severity:** Low
**Evidence class:** HYPOTHESIS - `framework/docs/engineering-research/hamza-findings-potential-issues.md:58`

**Aether source:** `framework/aether/src/serve.rs:313-327`, `app.rs:553` (`RequestParts.request_id: String`) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:63`

**Current behavior:** The request ID is generated in `serve()` and must reach both the `RequestContext` (for the handler) and the response header. It's copied, not moved, because `parts` carries the original into `RequestContext`. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:65`

**Hypothesis:** Deduplication (generating once, borrowing for response) would require the response to borrow from `parts`, which moves into dispatch. Not clearly feasible without restructuring. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:67`

**Validation required:** Determine if request-id formatting is actually a bottleneck before investing in dedupe. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:69`

**Related:** PERF-002 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:71`

### CONC-001 — Scheduler integration present, real-path gain unproven - `framework/docs/engineering-research/hamza-findings-potential-issues.md:75`

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** HYPOTHESIS - `framework/docs/engineering-research/hamza-findings-potential-issues.md:77`

**Aether source:** `framework/aether/src/scheduling.rs` (entire file), `framework/aether/src/serve.rs:965-975` (admission in `dispatch()`) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:82`

**Current behavior:** `SchedulingLayer` provides bounded queue + memory budget + 503 on overflow. Opt-in — not enabled by default (no `scheduling` field set unless configured). - `framework/docs/engineering-research/hamza-findings-potential-issues.md:84`

**Hypothesis:** The scheduler provides admission control benefits under overload, but no measurements confirm the gain vs. the `Mutex<SchedulerEngine>` lock overhead under normal load. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:86`

**Reference comparison:** Tower's `poll_ready` provides backpressure without admission queues. Actix uses worker limits. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:88`

**Validation required:** Benchmark under overload (many concurrent connections) with scheduler on vs off. Measure p99 latency, 503 rate, and CPU usage. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:90`

**Related:** CONC-002, MEM-001 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:92`

### MEM-002 — ChunkedBodyDecoder Vec doubling - `framework/docs/engineering-research/hamza-findings-potential-issues.md:96`

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:98`

**Aether source:** `framework/http/src/parser.rs:907-932` (`ChunkedBodyDecoder.body: Vec<u8>`, `body_capacity_bytes()`)
**Reference source:** Xitca-web zero-copy extractors (borrow instead of accumulate) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:103`

**Current behavior:** `ChunkedBodyDecoder` accumulates decoded body in a `Vec<u8>` that grows by doubling. `body_capacity_bytes()` reports allocated capacity (2 MiB block for 1.5 MiB body). - `framework/docs/engineering-research/hamza-findings-potential-issues.md:106`

**Hypothesis:** For chunked bodies, the decoder's `Vec` doubling can overallocate by up to 2x. For streamed bodies, `stream_feed()` clears after each feed, but for buffered chunked bodies (`parse_request_incremental`), the whole body is held. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:108`

**Validation required:** Measure memory usage of chunked body uploads at various sizes; compare capacity vs. actual length. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:110`

**Related:** MEM-001, HTTP-002 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:112`

### MEM-003 — AppStateContainer HashMap downcast overhead - `framework/docs/engineering-research/hamza-findings-potential-issues.md:116`

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:118`

**Aether source:** `framework/aether/src/app.rs:307-337`
**Reference source:** Actix `Data<T>` (`Arc<T>`, no downcast); Axum static generic `S` (no downcast) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:123`

**Current behavior:** `state<T>()` calls `any.clone().downcast::<T>()` on every access. `Arc<dyn Any + Send + Sync>` downcast requires `TypeId` comparison. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:126`

**Hypothesis:** The `downcast` on every state access adds overhead. For frequently accessed state (e.g., database pool), this is per-request. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:128`

**Validation required:** Benchmark `state<T>()` access vs. direct `Arc<T>`; measure downcast cost. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:130`

**Related:** CONC-003 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:132`

### NET-002 — TLS shutdown without deadline pins connection task - `framework/docs/engineering-research/hamza-findings-potential-issues.md:136`

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Medium
**Evidence class:** DOCUMENTED (in source test comments) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:138`

**Aether source:** `framework/aether/src/transport.rs:624-636` (test documents that `shutdown()` can pend for 2s+ with full send buffer); `transport.rs:72-83` (`shutdown_within` bounds TLS arm)
**Reference source:** None — Aether-specific - `framework/docs/engineering-research/hamza-findings-potential-issues.md:143`

**Current behavior:** `shutdown_within()` bounds TLS shutdown with a deadline. The plaintext arm is a single `shutdown(Write)` syscall (no deadline needed). The TLS arm uses `tokio::time::timeout(deadline, s.shutdown())`. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:146`

**Hypothesis:** If `shutdown_within` is not called everywhere a TLS stream is dropped, a non-reading peer can pin the connection task during shutdown. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:148`

**Validation required:** Audit all TLS stream drop paths to confirm `shutdown_within` is used. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:150`

**Related:** None - `framework/docs/engineering-research/hamza-findings-potential-issues.md:152`

### DX-002 — No derive macro for custom extractors - `framework/docs/engineering-research/hamza-findings-potential-issues.md:156`

**Category:** Developer Experience
**Subsystem:** middleware
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:158`

**Aether source:** `framework/aether/src/extract.rs` (not deep-read; exports listed in `lib.rs:84`)
**Reference source:** Axum (derive macros for extractors); Rocket (proc macros) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:163`

**Hypothesis:** Aether's extractor system requires manual `FromRequest`/`FromRequestParts` impls. No derive macro was observed in the exports. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:166`

**Validation required:** Read `extract.rs` fully to confirm no derive macros exist. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:168`

**Related:** DX-001 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:170`

### DX-003 — Middleware type-erased (Arc<dyn Fn>) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:174`

**Category:** Developer Experience
**Subsystem:** middleware
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-potential-issues.md:176`

**Aether source:** `framework/aether/src/app.rs:1093-1094` (`MiddlewareEntry = Arc<dyn Fn(...)>`)
**Reference source:** Xitca-web `enclosed_fn`/`enclosed` (unboxed, inlined); Axum `tower::Layer` (monomorphized) - `framework/docs/engineering-research/hamza-findings-potential-issues.md:181`

**Hypothesis:** `Arc<dyn Fn>` prevents inlining and adds indirection per middleware call. Middleware chain is less efficient than monomorphized or unboxed alternatives. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:184`

**Validation required:** Benchmark middleware chain with 1, 3, 5 middlewares; compare with monomorphized alternative. - `framework/docs/engineering-research/hamza-findings-potential-issues.md:186`

**Related:** DX-001 - `framework/docs/engineering-research/hamza-findings-potential-issues.md:188`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-potential-issues — Potential / Hypothesis Issues | 1 | 4 |
| Potential issues requiring validation | 8 | 1 |
| PERF-001 — Handler clone in dispatch | 14 | 10 |
| PERF-002 — Request-id alloc/copy per request | 35 | 10 |
| PERF-003 — Request-id dedupe blocked by mutable contract | 56 | 9 |
| CONC-001 — Scheduler integration present, real-path gain unproven | 75 | 10 |
| MEM-002 — ChunkedBodyDecoder Vec doubling | 96 | 10 |
| MEM-003 — AppStateContainer HashMap downcast overhead | 116 | 10 |
| NET-002 — TLS shutdown without deadline pins connection task | 136 | 10 |
| DX-002 — No derive macro for custom extractors | 156 | 9 |
| DX-003 — Middleware type-erased (Arc<dyn Fn>) | 174 | 9 |
| Summary: validation priority | 192 | 0 |

per-file cap: 577 quoted decision lines

