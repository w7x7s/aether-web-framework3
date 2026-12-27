# hamza-findings-confirmed-issues — Confirmed Issues

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-confirmed-issues.md`
- role: framework-docs / kind: markdown / status: live
- size: 22.6 KiB, 527 line(s), sha256 `837dae2c011c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (source-confirmed) **Source:** All inspected Aether source files - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:3`

## Headings

- ## PERF-004 / ROUTER-002 — Router params cloned into HashMap on match
- ## CONC-002 — Mutex<SchedulerEngine> single lock for all admission
- ## CONC-003 — No worker-local state sharding
- ## CONC-004 — Handler inline on connection task blocks keep-alive
- ## MEM-001 — Extension pricing best-effort by design
- ## HTTP-001 — Allow header unconditional push / possible duplication
- ## NET-001 — classify() uses 25ms sleep granularity
- ## ARCH-001 — Large app/serve files
- ## ARCH-002 — Runtime crate legacy prototype
- ## WS-001 — WebSocket upgrade sentinel indirection
- ## WS-002 — WsHandlerFn returns () — no post-upgrade response
- ## WS-003 — Separate ws_handlers from HTTP handlers
- ## SEC-001 — Parser/limits smuggling/budget posture (STRENGTH)
- ## HTTP-002 — Streamed one-slot lane + repricing (STRENGTH)

## Key lines (verbatim)

- [decision] **Weakness:** Handlers with 5+ arguments cannot use the typed extractor system; users must fall back to `RequestContext` and manual extraction. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:41`
- [decision] **Engineering decision:** Fail-open policy on poison (`lock().unwrap_or_else(|poisoned| poisoned.into_inner())`) — a panic while locked doesn't brick the server. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:115`
- [decision] **Current behavior:** Extensions can declare heap bytes via `insert_extension_sized(value, owned_heap)`. Without declaration, budget sees only container + inline size (24 bytes for a `String`). `EXTENSION_ENTRY_MEMORY = 160` per entry covers map overhead. Pricing is best-effort — callers must declare correctly. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:221`
- [decision] **Drawbacks:** More API surface; callers must declare heap sizes. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:233`
- [number] **Weakness:** 25ms sleep granularity adds latency to connection classification. A client sending the first byte slowly pays up to 100ms before classification. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:295`

## Decision coverage (verbatim)

### hamza-findings-confirmed-issues — Confirmed Issues - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source-confirmed)
**Source:** All inspected Aether source files - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:3`

### Issue template - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:8`

Each confirmed issue includes: - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:10`

- Finding ID, title, category, subsystem, severity - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:11`

- Evidence class and exact source paths - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:12`

- Current behavior and engineering decision - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:13`

- Comparison with reference implementations - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:14`

- Weakness/opportunity - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:15`

- Proposed solution (adopt/adapt/redesign/combine) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:16`

- Expected benefits, drawbacks, risks - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:17`

- Confidence level, required validation - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:18`

- Related findings - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:19`

### DX-001 — Handler/extractor arity limited to 4 arguments - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:23`

**Category:** Developer Experience
**Subsystem:** middleware / request-lifecycle
**Severity:** High
**Evidence class:** VERIFIED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:25`

**Aether source:** `framework/aether/src/handler.rs:79-173`
**Reference source:** Axum `axum-0.8.9/src/handler/` (supports up to 16 via macros); Rocket `rocket-src/core/` (proc macros, no practical limit) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:30`

**Current behavior:** `Handler` trait is implemented manually for tuples up to 4 arguments: - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:33`

- `()`, `(E1,)`, `(P1, E2)`, `(P1, P2, E3)`, `(P1, P2, P3, E4)` - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:34`

- Parts-before-last implement `FromRequestParts`; last implements `FromRequest` - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:35`

**Engineering decision:** Handwritten impls keep the trait auditable (per module docs), but limit arity to 4. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:37`

**Comparison:** Axum supports 16 arguments via macro-generated impls. Rocket uses proc macros for arbitrary arity. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:39`

**Weakness:** Handlers with 5+ arguments cannot use the typed extractor system; users must fall back to `RequestContext` and manual extraction. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:41`

**Proposed solution:** Adapt — add macro-generated `Handler` impls for higher arity (up to 8-16), following Axum's pattern. Keep handwritten impls for 1-4 as the auditable base. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:43`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:45`

**Expected benefits:** Better DX, fewer manual extractions, parity with Axum/Rocket. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:47`

**Drawbacks:** More generated code, macro complexity. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:49`

**Risks:** Compile time increase from more monomorphization. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:51`

**Confidence:** High (direct source comparison) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:53`

**Required validation:** Compile check that new arity impls work; benchmark compile time. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:55`

**Related:** DX-002, DX-003, ROUTER-004 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:57`

### PERF-004 / ROUTER-002 — Router params cloned into HashMap on match - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:61`

**Category:** Performance
**Subsystem:** routing
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:63`

**Aether source:** `framework/aether/src/serve.rs:1230-1242` (`OwnedRoute::from_match`), `framework/aether/src/app.rs:553` (`RequestParts.param_map`)
**Reference source:** Xitca-web `xitca-src/web/src/` (`PathRef` borrows `&str` from path buffer, zero-copy) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:68`

**Current behavior:** On route match, captures are copied from the borrowed path into an owned `HashMap<String, String>`: - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:71`

**Engineering decision:** Copies end the borrow on `params` before `parts` moves into dispatch, avoiding a second path copy — but the HashMap allocation is still per-request. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:79`

**Comparison:** Xitca-web's `PathRef<'_>` borrows the path string directly with zero copy. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:81`

**Weakness:** Every routed request pays one `HashMap` allocation plus per-entry `String` allocations for params, even when the handler doesn't use params. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:83`

**Proposed solution:** Combine — offer both: (1) borrowed `&str` params via a `Params` view for handlers that don't need ownership, and (2) owned `HashMap` for handlers that need it. Follow Xitca's zero-copy pattern for the borrowed variant. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:85`

**Decision:** Combine - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:87`

**Expected benefits:** Zero-allocation param access for read-only handlers. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:89`

**Drawbacks:** Two param APIs to maintain; borrow lifetime complexity. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:91`

**Risks:** Lifetime mismatches if params outlive the request. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:93`

**Confidence:** Medium (source-verified for Aether; Xitca comparison inferred from module docs) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:95`

**Required validation:** Benchmark param extraction with/without HashMap; verify borrow lifetimes. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:97`

**Related:** PERF-001, DX-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:99`

### CONC-002 — Mutex<SchedulerEngine> single lock for all admission - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:103`

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:105`

**Aether source:** `framework/aether/src/scheduling.rs:112-117` (`engine: Mutex<SchedulerEngine>`), `scheduling.rs:187-193` (`lock()` method)
**Reference source:** Tower `Service::poll_ready` (distributed backpressure per-service); Actix `actix-service` (per-service `poll_ready`) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:110`

**Current behavior:** `SchedulingLayer` wraps `SchedulerEngine` in a `Mutex`. Every admission, release, re-price, and metrics call acquires this lock. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:113`

**Engineering decision:** Fail-open policy on poison (`lock().unwrap_or_else(|poisoned| poisoned.into_inner())`) — a panic while locked doesn't brick the server. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:115`

**Comparison:** Tower's `Service::poll_ready` provides backpressure per-service without a global lock. Actix's `actix-service` similar. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:117`

**Weakness:** Single lock is a contention point under high concurrent admission rates. All connection tasks serialize on this mutex for handler admission. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:119`

**Proposed solution:** Adapt — shard the scheduler by connection hash or use a lock-free admission queue. Or adopt tower's `poll_ready` backpressure model for handler admission. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:121`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:123`

**Expected benefits:** Reduced lock contention under high concurrency. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:125`

**Drawbacks:** More complex sharding logic; potential unfairness. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:127`

**Risks:** Sharding may cause uneven load distribution. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:129`

**Confidence:** Medium (inferred from source; no contention measurements) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:131`

**Required validation:** Contention benchmark with many concurrent connections; compare sharded vs unsharded. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:133`

**Related:** CONC-001, CONC-003, MEM-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:135`

### CONC-003 — No worker-local state sharding - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:139`

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:141`

**Aether source:** `framework/aether/src/app.rs:307-337` (`AppStateContainer: HashMap<TypeId, Arc<dyn Any + Send + Sync>>`)
**Reference source:** Actix Web `actix-web-4.17.0/src/server.rs` (`HttpServer::new(|| App::new())` — one app per worker); Actix `data.rs` (`Data<T>`) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:146`

**Current behavior:** Single global `AppStateContainer` shared by all connections. All `state<T>()` lookups go through one `HashMap` with `TypeId` downcast. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:149`

**Engineering decision:** O(1) typed lookup via `TypeId`, simple and correct. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:151`

**Comparison:** Actix creates one `App` instance per worker via factory (`HttpServer::new(|| App::new())`), enabling worker-local state without cross-worker sharing. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:153`

**Weakness:** All state lookups contend on one `HashMap`. No worker-local caches or pools. Cross-worker state sharing requires `Arc` indirection even for worker-local data. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:155`

**Proposed solution:** Adapt — support worker-local state overlays (one `AppStateContainer` per worker, checked before global). Follow Actix's factory-per-worker pattern. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:157`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:159`

**Expected benefits:** Reduced contention for worker-local state; better cache locality. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:161`

**Drawbacks:** More complex state resolution (worker-local first, then global). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:163`

**Risks:** Inconsistent state if worker-local and global diverge. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:165`

**Confidence:** Medium (inferred from source; Actix comparison verified) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:167`

**Required validation:** Contention benchmark with state lookups under concurrent connections. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:169`

**Related:** CONC-002, MEM-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:171`

### CONC-004 — Handler inline on connection task blocks keep-alive - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:175`

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:177`

**Aether source:** `framework/aether/src/serve.rs:991-996` (handler runs inline on connection task)
**Reference source:** Axum (hyper spawns per-connection tasks); Actix (per-worker tasks) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:182`

**Current behavior:** Handler future is pinned and polled inline on the connection task. A long-running handler blocks the connection's ability to read the next keep-alive request. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:185`

**Engineering decision:** Avoids per-request task-box allocation and scheduling hop (per module docs). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:187`

**Comparison:** Axum/hyper spawns per-connection tasks; Actix uses per-worker task scheduling. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:189`

**Weakness:** Head-of-line blocking on keep-alive connections — a slow handler delays the next request on the same connection. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:191`

**Proposed solution:** Combine — keep inline execution for the fast path (most handlers complete on first poll), but offer an option to spawn long-running handlers onto a separate task pool. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:193`

**Decision:** Combine - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:195`

**Expected benefits:** No head-of-line blocking for slow handlers; fast path stays allocation-free. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:197`

**Drawbacks:** More complex dispatch; spawned task overhead for the slow path. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:199`

**Risks:** Task pool tuning; backpressure interaction with scheduler. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:201`

**Confidence:** Medium (inferred; no head-of-line blocking measurements) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:203`

**Required validation:** Benchmark keep-alive pipelining with mixed fast/slow handlers. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:205`

**Related:** CONC-001, PERF-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:207`

### MEM-001 — Extension pricing best-effort by design - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:211`

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:213`

**Aether source:** `framework/aether/src/scheduling.rs:76-92` (`EXTENSION_ENTRY_MEMORY = 160`, comment explains pricing), `framework/aether/src/app.rs:743-749` (`insert_extension_sized` with `owned_heap` parameter)
**Reference source:** None directly — Aether-specific design - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:218`

**Current behavior:** Extensions can declare heap bytes via `insert_extension_sized(value, owned_heap)`. Without declaration, budget sees only container + inline size (24 bytes for a `String`). `EXTENSION_ENTRY_MEMORY = 160` per entry covers map overhead. Pricing is best-effort — callers must declare correctly. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:221`

**Engineering decision:** Best-effort pricing avoids forcing all callers to declare heap sizes; the 160-byte constant covers container overhead. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:223`

**Weakness:** Extensions that don't declare heap bytes under-report memory, potentially allowing budget overruns. A 10 MiB `String` in an extension appears as 24 bytes to the budget. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:225`

**Proposed solution:** Adapt — make `owned_heap` declaration mandatory for values > inline size, or add a lint/warning for undeclared large values. Or automatically measure `size_of::<T>()` + known heap for common types (`String`, `Vec`, `Bytes`). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:227`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:229`

**Expected benefits:** Accurate memory budgeting; no silent overruns. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:231`

**Drawbacks:** More API surface; callers must declare heap sizes. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:233`

**Risks:** Breaking change to `insert_extension_sized` signature. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:235`

**Confidence:** Medium (inferred from source comments and scheduling.rs docs) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:237`

**Required validation:** Memory budget test with undeclared large extension values. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:239`

**Related:** MEM-001 (self), CONC-002 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:241`

### HTTP-001 — Allow header unconditional push / possible duplication - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:245`

**Category:** HTTP
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:247`

**Aether source:** `framework/aether/src/serve.rs:1095-1108` (`allow_header()`), `serve.rs:522` (`res.add_header("Allow", self.server_allow.clone())`)
**Reference source:** None — Aether-specific observation - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:252`

**Current behavior:** `allow_header()` builds the `Allow` value from the allowed bitmask. `OPTIONS *` response does `res.add_header("Allow", self.server_allow.clone())`. `OPTIONS` fallback does `res.add_header("Allow", self.allow_header(...))`. 405 responses do `res.add_header("Allow", allow_header)`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:255`

**Engineering decision:** Each response path independently adds the `Allow` header. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:257`

**Weakness:** If a handler or middleware already set `Allow`, `add_header` pushes a duplicate, resulting in two `Allow` headers on the response. RFC 9110 allows multiple `Allow` headers but clients may interpret them inconsistently. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:259`

**Proposed solution:** Adapt — check for existing `Allow` before pushing, or replace rather than push. Follow `Response`'s pattern of being the sole framing authority. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:261`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:263`

**Expected benefits:** No duplicate `Allow` headers. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:265`

**Drawbacks:** Minor complexity in header setting. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:267`

**Risks:** Low. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:269`

**Confidence:** Medium (inferred; not verified that duplication actually occurs) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:271`

**Required validation:** Code review of all `add_header("Allow", ...)` call sites; test for duplicate headers. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:273`

**Related:** HTTP-002 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:275`

### NET-001 — classify() uses 25ms sleep granularity - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:279`

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:281`

**Aether source:** `framework/aether/src/transport.rs:346-349` (`CLASSIFY_RETRY_LIMIT = 4`, `CLASSIFY_RETRY_SLACK = 25ms`)
**Reference source:** facil.io 0.7.x `fio.c` (compile-time engine selection, no sleep-based retry); uWebSockets `libusockets` (event-driven, no polling sleep) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:286`

**Current behavior:** `classify()` polls the socket with `peek()`, and if no new data arrives, sleeps 25ms and retries up to 4 times (max 100ms wait). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:289`

**Engineering decision:** Bound exists because a non-consuming `peek` is always ready — waiting without a bound would burn a worker. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:291`

**Comparison:** facil.io and uWebSockets use event-driven notification (epoll/kqueue/IOCP) rather than sleep-based polling. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:293`

**Weakness:** 25ms sleep granularity adds latency to connection classification. A client sending the first byte slowly pays up to 100ms before classification. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:295`

**Proposed solution:** Adapt — use Tokio's socket readiness notification (`TcpStream::readable()`) instead of sleep-based polling. Or reduce `CLASSIFY_RETRY_SLACK` and increase `CLASSIFY_RETRY_LIMIT`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:297`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:299`

**Expected benefits:** Lower classification latency; no wasted sleep time. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:301`

**Drawbacks:** More complex integration with Tokio's readiness API. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:303`

**Risks:** Readiness notification may not work with `peek` on all platforms. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:305`

**Confidence:** Medium (inferred; no latency measurements) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:307`

**Required validation:** Benchmark connection classification latency with slow clients. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:309`

**Related:** None - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:311`

### ARCH-001 — Large app/serve files - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:315`

**Category:** Architecture
**Subsystem:** architecture
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:317`

**Aether source:** `framework/aether/src/app.rs` (1149+ lines), `framework/aether/src/serve.rs` (1309 lines)
**Reference source:** Axum (`routing/mod.rs` 807 lines but split into `path_router.rs`, `method_routing.rs`, etc.); Actix (`app.rs` 718 lines split across `app_service.rs`, `resource.rs`, `route.rs`, `scope.rs`) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:322`

**Current behavior:** `app.rs` contains `AetherApp`, `RequestContext`, `RequestParts`, `HeaderStore`, `IntoResponse`, `IntoResponseError`, middleware entry, chain wrapping. `serve.rs` contains `ServiceCore`, `serve()`, `dispatch()`, `PeerWatch`, `post_process()`, `OwnedRoute`, `poll_catching_unwind`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:325`

**Engineering decision:** Keeping serving core in one place makes HTTP/1.1 and HTTP/2 answer identically (per `serve.rs` module docs). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:327`

**Comparison:** Axum splits routing into multiple modules (`path_router.rs`, `method_routing.rs`, `route.rs`, `not_found.rs`, `strip_prefix.rs`). Actix splits `app.rs` into `app_service.rs`, `resource.rs`, `route.rs`, `scope.rs`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:329`

**Weakness:** Large files are harder to navigate, review, and maintain. Multiple concerns in one file increase coupling. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:331`

**Proposed solution:** Adapt — split `app.rs` into `app.rs` (AetherApp), `request_context.rs`, `header_store.rs`, `middleware_chain.rs`. Split `serve.rs` into `serve_core.rs`, `dispatch.rs`, `post_process.rs`, `peer_watch.rs`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:333`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:335`

**Expected benefits:** Better maintainability, clearer ownership, easier review. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:337`

**Drawbacks:** More files to navigate; initial refactoring effort. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:339`

**Risks:** Low (pure reorganization, no behavior change). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:341`

**Confidence:** High (direct source measurement: line counts) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:343`

**Required validation:** Compile check after split; no behavior change. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:345`

**Related:** ARCH-002 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:347`

### ARCH-002 — Runtime crate legacy prototype - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:351`

**Category:** Architecture
**Subsystem:** architecture
**Severity:** Medium
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:353`

**Aether source:** `framework/runtime/` (exists but not on production serve path); `framework/aether/src/app.rs` uses Tokio directly (`tokio::net::TcpListener`, `tokio::signal`, `tokio::time`)
**Reference source:** None — Aether-specific - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:358`

**Current behavior:** `runtime/` crate exists but `AetherServer` uses Tokio directly. The runtime crate appears to be a legacy prototype. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:361`

**Engineering decision:** Unknown — the runtime crate may be abandoned or planned for future use. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:363`

**Weakness:** Dead code or incomplete abstraction creates maintenance confusion. New contributors may wonder which runtime to use. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:365`

**Proposed solution:** Adapt — either remove the runtime crate (if unused) or complete it and migrate `AetherServer` to use it. Document the decision. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:367`

**Decision:** Adapt - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:369`

**Expected benefits:** Cleaner architecture; no confusion about runtime choice. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:371`

**Drawbacks:** Refactoring effort; potential loss of runtime-specific features. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:373`

**Risks:** If runtime crate has unique features, removing them could reduce capability. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:375`

**Confidence:** Medium (inferred; runtime crate not deep-read) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:377`

**Required validation:** Grep for `runtime::` usage across codebase; confirm no production path uses it. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:379`

**Related:** ARCH-001, CONC-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:381`

### WS-001 — WebSocket upgrade sentinel indirection - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:385`

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:387`

**Aether source:** `framework/aether/src/serve.rs:689-698` (`Arc<Mutex<Option<RequestContext>>>` sentinel, terminal handler returns 101)
**Reference source:** uWebSockets `src/App.h` (direct event loop integration, no sentinel) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:392`

**Current behavior:** WebSocket upgrade uses an `Arc<Mutex<Option<RequestContext>>>` as a sentinel — the terminal handler stores the context in the mutex and returns 101, then `serve()` reads it back. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:395`

**Engineering decision:** The terminal cannot answer (101 is synthesized by frontend), so it takes the request out of the response path and returns the 101 status. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:397`

**Comparison:** uWebSockets handles WebSocket upgrades directly in the event loop without a sentinel pattern. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:399`

**Weakness:** Mutex indirection for a simple state transfer adds overhead and complexity. The filter `chain_response.status == 101` is a fragile identity check. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:401`

**Proposed solution:** Combine — return a dedicated `ServeOutcome::WebSocketUpgrade` variant directly from dispatch with the context, avoiding the sentinel pattern. Or use a simpler `Option<RequestContext>` return. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:403`

**Decision:** Combine - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:405`

**Expected benefits:** Simpler upgrade path, no mutex indirection. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:407`

**Drawbacks:** Changes `ServeOutcome` enum and dispatch signature. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:409`

**Risks:** Low (localized to WebSocket upgrade path). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:411`

**Confidence:** Medium (inferred; not benchmarked) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:413`

**Required validation:** WebSocket upgrade correctness test after refactor. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:415`

**Related:** WS-002, WS-003 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:417`

### WS-002 — WsHandlerFn returns () — no post-upgrade response - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:421`

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:423`

**Aether source:** `framework/aether/src/app.rs:1076-1085` (`WsHandlerFn` returns `Pin<Box<dyn Future<Output = ()> + Send + 'static>>`)
**Reference source:** uWebSockets (WebSocket callbacks return void; message handling is event-driven); Actix Web (`actix-web-actors` returns `Actor`/`Stream`) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:428`

**Current behavior:** `WsHandlerFn` receives `RequestContext` and `WebSocket<Stream>`, returns `()`. The handler owns the full duplex session via the WebSocket stream. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:431`

**Engineering decision:** After upgrade, HTTP response is done; WebSocket handler takes over the socket. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:433`

**Weakness:** No way to send an initial HTTP response before upgrading (e.g., for auth-based rejection with body). All communication after upgrade goes through the WebSocket stream. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:435`

**Proposed solution:** Adapt — keep current model (it's correct for WebSocket); document that rejection must happen before upgrade (already enforced by middleware). - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:437`

**Decision:** Adopt (no change needed — current design is correct) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:439`

**Expected benefits:** N/A - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:441`

**Drawbacks:** N/A - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:443`

**Risks:** N/A - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:445`

**Confidence:** High (design is sound for WebSocket) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:447`

**Required validation:** None. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:449`

**Related:** WS-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:451`

### WS-003 — Separate ws_handlers from HTTP handlers - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:455`

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:457`

**Aether source:** `framework/aether/src/app.rs:1146-1147` (`ws_handlers: HashMap<u32, WsHandlerFn>`), `framework/aether/src/serve.rs:666` (`self.ws_handlers.get(&handler_id)`)
**Reference source:** Axum (single handler type for HTTP and WebSocket via tower); Actix Web (separate `actix-web-actors`) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:462`

**Current behavior:** WebSocket handlers are stored in a separate `ws_handlers` map from `handlers`. The router returns a `handler_id` that may be in either map. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:465`

**Engineering decision:** WebSocket routes have different middleware and lifecycle, so separate storage keeps concerns apart. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:467`

**Comparison:** Axum uses a single handler type (tower `Service`) for both HTTP and WebSocket. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:469`

**Weakness:** Duplicate routing logic — the router must check both maps. WebSocket-specific middleware (`ws_middleware`) is also separate. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:471`

**Proposed solution:** Combine — unify handler storage with a `HandlerType` enum (Http | WebSocket), or use tower-compatible services for both. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:473`

**Decision:** Combine - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:475`

**Expected benefits:** Single routing path, less code duplication. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:477`

**Drawbacks:** Larger `HandlerEntry` enum; WebSocket and HTTP have different lifecycles. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:479`

**Risks:** Medium — WebSocket upgrade path is delicate; changes could break it. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:481`

**Confidence:** Medium (inferred) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:483`

**Required validation:** WebSocket upgrade tests after any unification. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:485`

**Related:** WS-001, WS-002 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:487`

### SEC-001 — Parser/limits smuggling/budget posture (STRENGTH) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:491`

**Category:** Security
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence class:** VERIFIED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:493`

**Aether source:** `framework/http/src/parser.rs:389-448`, `framework/http/src/limits.rs` - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:498`

**Current behavior:** Parser rejects duplicate Content-Length, TE+CL conflicts, TE without chunked, duplicate Host, obfuscated TE spellings. `ServerLimits` enforces `max_header_bytes`, `max_body_bytes`, `max_headers_count`, `max_concurrent_streams`. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:500`

**Engineering decision:** Smuggling protections are placed in `parse_head_into` so all frontends pass through them. Limits are enforced at parse time. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:502`

**Confidence:** High - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:504`

**Related:** HTTP-002, MEM-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:506`

### HTTP-002 — Streamed one-slot lane + repricing (STRENGTH) - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:510`

**Category:** Performance/Architecture
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence class:** VERIFIED - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:512`

**Aether source:** `framework/aether/src/request_body.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/scheduling.rs:61-92` - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:517`

**Current behavior:** `RequestBody`/`BodyWriter` form a one-slot lane; `Http1Body` pump reads socket → lane slot; handler takes slot → pump reads next. Connection memory re-priced after every pump step. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:519`

**Engineering decision:** The lane is deliberately not a queue — prevents server memory from being a function of client send rate. - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:521`

**Confidence:** High - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:523`

**Related:** MEM-001, CONC-001 - `framework/docs/engineering-research/hamza-findings-confirmed-issues.md:525`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-confirmed-issues — Confirmed Issues | 1 | 4 |
| Issue template | 8 | 10 |
| DX-001 — Handler/extractor arity limited to 4 arguments | 23 | 20 |
| PERF-004 / ROUTER-002 — Router params cloned into HashMap on match | 61 | 18 |
| CONC-002 — Mutex<SchedulerEngine> single lock for all admission | 103 | 18 |
| CONC-003 — No worker-local state sharding | 139 | 18 |
| CONC-004 — Handler inline on connection task blocks keep-alive | 175 | 18 |
| MEM-001 — Extension pricing best-effort by design | 211 | 17 |
| HTTP-001 — Allow header unconditional push / possible duplication | 245 | 17 |
| NET-001 — classify() uses 25ms sleep granularity | 279 | 18 |
| ARCH-001 — Large app/serve files | 315 | 18 |
| ARCH-002 — Runtime crate legacy prototype | 351 | 17 |
| WS-001 — WebSocket upgrade sentinel indirection | 385 | 18 |
| WS-002 — WsHandlerFn returns () — no post-upgrade response | 421 | 17 |
| WS-003 — Separate ws_handlers from HTTP handlers | 455 | 18 |
| SEC-001 — Parser/limits smuggling/budget posture (STRENGTH) | 491 | 9 |
| HTTP-002 — Streamed one-slot lane + repricing (STRENGTH) | 510 | 9 |

per-file cap: 577 quoted decision lines

