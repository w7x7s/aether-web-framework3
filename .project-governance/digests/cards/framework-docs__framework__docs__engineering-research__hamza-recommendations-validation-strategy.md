# hamza-recommendations-validation-strategy — Validation Strategy

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md`
- role: framework-docs / kind: markdown / status: live
- size: 10.3 KiB, 330 line(s), sha256 `1b47bba83483`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS (validation plan, not measurements) **Source:** hamza-findings-potential-issues.md, hamza-recommendations-improvement-roadmap.md - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:3`

## Headings

- ### DX-001 — Handler arity
- ### DX-002 — Derive macros for extractors
- ### DX-003 — Middleware type erasure
- ### WS-001 — WebSocket sentinel removal
- ### WS-003 — Unify ws_handlers
- ### ARCH-001 — File split
- ### ARCH-002 — runtime/ crate fate
- ## Benchmark infrastructure
- ### Criterion setup
- ### Allocation profiling
- ### Overload testing
- ### Pass/fail gates
- ## Validation timeline
- ## Owner approval required before

## Key lines (verbatim)

- [decision] **Reproducible** — All benchmarks must be runnable with `cargo bench` or a documented script. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:14`
- [decision] **Pass criterion:** Zero-allocation borrowed view must be measurably faster than HashMap for read-only access. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:60`
- [decision] **Pass criterion:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:72`
- [decision] **Pass criterion:** Sharded scheduler must reduce lock wait time by >20% under high concurrency. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:84`
- [number] **Test:** Insert 10 MiB `String` without `owned_heap` declaration; check budget reporting. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:118`
- [number] **Test:** Upload bodies of 1 MiB, 5 MiB, 10 MiB chunked; compare capacity vs. length. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:130`

## Decision coverage (verbatim)

### hamza-recommendations-validation-strategy — Validation Strategy - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (validation plan, not measurements)
**Source:** hamza-findings-potential-issues.md, hamza-recommendations-improvement-roadmap.md - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:3`

### Validation principles - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:8`

1. **No benchmark, no change** — Performance-affecting recommendations require measurement before implementation. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:10`

2. **Correctness first** — Correctness fixes (R-HTTP-001, R-NET-002) can proceed without benchmarks but need tests. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:11`

3. **Baseline first** — Establish baseline measurements before any change. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:12`

4. **One variable at a time** — Each benchmark isolates one change. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:13`

5. **Reproducible** — All benchmarks must be runnable with `cargo bench` or a documented script. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:14`

### PERF-001 — Handler clone in dispatch - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:30`

**Baseline:** Measure `Arc::clone` on `HandlerEntry` in hot path using `cargo flamegraph` or `perf`. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:32`

**Test:** Benchmark request throughput with a trivial handler, comparing current code vs. code without the clone. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:34`

**Pass criterion:** If `Arc::clone` appears in top 10 hot functions, removing it is justified. Otherwise, leave as-is. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:36`

**Required tools:** `perf`, `cargo flamegraph`, `criterion` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:38`

### PERF-002 — Request-id alloc/copy per request - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:42`

**Baseline:** Measure allocation rate with `x_request_id: true` using `tikv-allocator` profiling. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:44`

**Test:** Compare allocation count with/without request ID generation. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:46`

**Pass criterion:** If >1 allocation per request attributable to request ID, lazy formatting is justified. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:48`

**Required tools:** `tikv-allocator`, `cargo bench` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:50`

### PERF-004 / ROUTER-002 — Router params clone - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:54`

**Baseline:** Benchmark param extraction with current `HashMap<String,String>` approach. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:56`

**Test:** Implement borrowed `Params<'req>` view; benchmark read-only param access. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:58`

**Pass criterion:** Zero-allocation borrowed view must be measurably faster than HashMap for read-only access. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:60`

**Required tools:** `criterion`, `tikv-allocator` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:62`

### CONC-001 — Scheduler gain vs lock overhead - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:66`

**Baseline:** Benchmark with scheduler off (current default), measure p99 latency under overload. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:68`

**Test:** Enable `SchedulingLayer`, repeat overload benchmark. Compare p99 latency, 503 rate, CPU usage. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:70`

**Pass criterion:** Scheduler must reduce 503 rate under overload without increasing p99 latency under normal load. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:72`

**Required tools:** `criterion`, `wrk` (for overload), `cargo bench` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:74`

### CONC-002 — Mutex<SchedulerEngine> contention - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:78`

**Baseline:** Benchmark admission rate with many concurrent connections, measure lock wait time. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:80`

**Test:** Implement sharded scheduler; repeat benchmark. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:82`

**Pass criterion:** Sharded scheduler must reduce lock wait time by >20% under high concurrency. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:84`

**Required tools:** `criterion` with concurrent threads, `perf` (lock profiling) - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:86`

### CONC-003 — State lookup contention - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:90`

**Baseline:** Benchmark `state<T>()` access rate with concurrent connections. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:92`

**Test:** Implement worker-local overlays; repeat benchmark. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:94`

**Pass criterion:** Worker-local state must reduce `HashMap` contention by >20% for worker-local state. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:96`

**Required tools:** `criterion`, `tikv-allocator` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:98`

### CONC-004 — Handler inline on connection task - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:102`

**Baseline:** Benchmark keep-alive pipelining with mixed fast/slow handlers. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:104`

**Test:** Implement task-pool option for slow handlers; compare head-of-line blocking. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:106`

**Pass criterion:** Slow handler must not delay next request on same connection when using task pool. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:108`

**Required tools:** `wrk` (keep-alive), `criterion` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:110`

### MEM-001 — Extension pricing accuracy - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:114`

**Baseline:** Measure budget-reported size vs. actual heap size for undeclared extensions. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:116`

**Test:** Insert 10 MiB `String` without `owned_heap` declaration; check budget reporting. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:118`

**Pass criterion:** Budget must report within 2x of actual heap size, or declaration must be mandatory. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:120`

**Required tools:** `dhats` / `heaptrack`, unit test - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:122`

### MEM-002 — ChunkedBodyDecoder Vec doubling - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:126`

**Baseline:** Measure `body_capacity_bytes()` vs. actual body length for chunked uploads. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:128`

**Test:** Upload bodies of 1 MiB, 5 MiB, 10 MiB chunked; compare capacity vs. length. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:130`

**Pass criterion:** Capacity overhead must be < 50% above actual length. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:132`

**Required tools:** Unit test, `dhats` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:134`

### MEM-003 — AppStateContainer downcast overhead - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:138`

**Baseline:** Benchmark `state<T>()` access rate. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:140`

**Test:** Compare with direct `Arc<T>` access (bypassing downcast). - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:142`

**Pass criterion:** If downcast adds >10% overhead for frequent state access, consider caching. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:144`

**Required tools:** `criterion` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:146`

### HTTP-001 — Allow header duplication - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:150`

**Baseline:** Code review of all `add_header("Allow", ...)` call sites. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:152`

**Test:** Integration test sending OPTIONS and 405 responses; check for duplicate `Allow` headers. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:154`

**Pass criterion:** No duplicate `Allow` headers on any response. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:156`

**Required tools:** `cargo test`, integration test - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:158`

### NET-001 — classify() sleep granularity - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:162`

**Baseline:** Measure connection classification latency with slow clients (first byte delayed). - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:164`

**Test:** Implement `TcpStream::readable()` readiness; repeat benchmark. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:166`

**Pass criterion:** Readiness approach must reduce classification latency by >50% for slow clients. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:168`

**Required tools:** `criterion`, custom slow-client test - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:170`

### NET-002 — TLS shutdown drop paths - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:174`

**Baseline:** Code audit of all TLS stream drop paths. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:176`

**Test:** Verify `shutdown_within()` is called on every TLS drop path; add test that hangs if not. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:178`

**Pass criterion:** All TLS drop paths use `shutdown_within()` with a deadline. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:180`

**Required tools:** Code review, unit test with timeout - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:182`

### DX-001 — Handler arity - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:186`

**Baseline:** Confirm current max arity (4) via compile test. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:188`

**Test:** Add macro-generated impls up to 16; compile test with 5, 8, 16 argument handlers. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:190`

**Pass criterion:** Handlers with 5-16 arguments compile and run correctly. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:192`

**Required tools:** `cargo check`, compile test - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:194`

### DX-002 — Derive macros for extractors - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:198`

**Baseline:** Read `extract.rs` to confirm no derive macros exist. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:200`

**Test:** Implement `#[derive(FromRequestParts)]`; derive a custom extractor; compile test. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:202`

**Pass criterion:** Custom extractor with derive macro compiles and extracts correctly. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:204`

**Required tools:** `cargo check`, `proc-macro2`, `quote`, `syn` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:206`

### DX-003 — Middleware type erasure - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:210`

**Baseline:** Benchmark middleware chain with 1, 3, 5 middlewares. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:212`

**Test:** Implement tower `Service` middleware; benchmark same configurations. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:214`

**Pass criterion:** Tower middleware must be >= current performance for same middleware count. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:216`

**Required tools:** `criterion` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:218`

### WS-001 — WebSocket sentinel removal - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:222`

**Baseline:** WebSocket upgrade correctness test (current). - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:224`

**Test:** Implement `ServeOutcome::WebSocketUpgrade`; repeat all WebSocket tests. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:226`

**Pass criterion:** All existing WebSocket tests pass with new upgrade path. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:228`

**Required tools:** `cargo test`, WebSocket integration tests - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:230`

### WS-003 — Unify ws_handlers - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:234`

**Baseline:** WebSocket routing tests. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:236`

**Test:** Implement unified `HandlerType` enum; repeat WebSocket routing tests. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:238`

**Pass criterion:** All WebSocket routes still route correctly; no regression. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:240`

**Required tools:** `cargo test`, WebSocket integration tests - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:242`

### ARCH-001 — File split - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:246`

**Baseline:** Current `cargo test` passes. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:248`

**Test:** Split `app.rs` and `serve.rs`; run full `cargo test`. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:250`

**Pass criterion:** All tests pass; no behavior change (line count reduction only). - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:252`

**Required tools:** `cargo test` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:254`

### ARCH-002 — runtime/ crate fate - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:258`

**Baseline:** `grep -r "runtime::" --include="*.rs" .` to find usages. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:260`

**Test:** If no production usages, remove `runtime/` crate. If usages exist, complete and migrate. - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:262`

**Pass criterion:** Codebase compiles without `runtime/` crate (if removed) or with migrated usage (if completed). - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:264`

**Required tools:** `grep`, `cargo build` - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:266`

### Criterion setup - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:272`

Add to `framework/aether/benches/`: - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:274`

### Allocation profiling - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:287`

Add `tikv-allocator` to dev-dependencies: - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:289`

### Overload testing - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:295`

Use `wrk` or `hey` for concurrent connection testing: - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:297`

## Owner approval required before - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:325`

- R-MEM-001 (breaking API change to `insert_extension_sized`) - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:327`

- R-ARCH-002 (remove vs complete runtime/) - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:328`

- R-DX-001 / R-DX-002 (public API changes) - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:329`

- R-CONC-001 / R-CONC-002 (architecture changes) - `framework/docs/engineering-research/hamza-recommendations-validation-strategy.md:330`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-recommendations-validation-strategy — Validation Strategy | 1 | 4 |
| Validation principles | 8 | 5 |
| Benchmark categories | 16 | 0 |
| Validation plan per finding | 28 | 0 |
| PERF-001 — Handler clone in dispatch | 30 | 4 |
| PERF-002 — Request-id alloc/copy per request | 42 | 4 |
| PERF-004 / ROUTER-002 — Router params clone | 54 | 4 |
| CONC-001 — Scheduler gain vs lock overhead | 66 | 4 |
| CONC-002 — Mutex<SchedulerEngine> contention | 78 | 4 |
| CONC-003 — State lookup contention | 90 | 4 |
| CONC-004 — Handler inline on connection task | 102 | 4 |
| MEM-001 — Extension pricing accuracy | 114 | 4 |
| MEM-002 — ChunkedBodyDecoder Vec doubling | 126 | 4 |
| MEM-003 — AppStateContainer downcast overhead | 138 | 4 |
| HTTP-001 — Allow header duplication | 150 | 4 |
| NET-001 — classify() sleep granularity | 162 | 4 |
| NET-002 — TLS shutdown drop paths | 174 | 4 |
| DX-001 — Handler arity | 186 | 4 |
| DX-002 — Derive macros for extractors | 198 | 4 |
| DX-003 — Middleware type erasure | 210 | 4 |
| WS-001 — WebSocket sentinel removal | 222 | 4 |
| WS-003 — Unify ws_handlers | 234 | 4 |
| ARCH-001 — File split | 246 | 4 |
| ARCH-002 — runtime/ crate fate | 258 | 4 |
| Benchmark infrastructure | 270 | 0 |
| Criterion setup | 272 | 1 |
| Allocation profiling | 287 | 1 |
| Overload testing | 295 | 1 |
| Pass/fail gates | 302 | 0 |
| Validation timeline | 313 | 0 |
| Owner approval required before | 325 | 4 |

per-file cap: 577 quoted decision lines

