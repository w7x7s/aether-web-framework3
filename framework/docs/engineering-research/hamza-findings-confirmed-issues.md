# hamza-findings-confirmed-issues — Confirmed Issues

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source-confirmed)
**Source:** All inspected Aether source files

## Issue template

Each confirmed issue includes:
- Finding ID, title, category, subsystem, severity
- Evidence class and exact source paths
- Current behavior and engineering decision
- Comparison with reference implementations
- Weakness/opportunity
- Proposed solution (adopt/adapt/redesign/combine)
- Expected benefits, drawbacks, risks
- Confidence level, required validation
- Related findings

---

## DX-001 — Handler/extractor arity limited to 4 arguments

**Category:** Developer Experience
**Subsystem:** middleware / request-lifecycle
**Severity:** High
**Evidence class:** VERIFIED

**Aether source:** `framework/aether/src/handler.rs:79-173`
**Reference source:** Axum `axum-0.8.9/src/handler/` (supports up to 16 via macros); Rocket `rocket-src/core/` (proc macros, no practical limit)

**Current behavior:** `Handler` trait is implemented manually for tuples up to 4 arguments:
- `()`, `(E1,)`, `(P1, E2)`, `(P1, P2, E3)`, `(P1, P2, P3, E4)`
- Parts-before-last implement `FromRequestParts`; last implements `FromRequest`

**Engineering decision:** Handwritten impls keep the trait auditable (per module docs), but limit arity to 4.

**Comparison:** Axum supports 16 arguments via macro-generated impls. Rocket uses proc macros for arbitrary arity.

**Weakness:** Handlers with 5+ arguments cannot use the typed extractor system; users must fall back to `RequestContext` and manual extraction.

**Proposed solution:** Adapt — add macro-generated `Handler` impls for higher arity (up to 8-16), following Axum's pattern. Keep handwritten impls for 1-4 as the auditable base.

**Decision:** Adapt

**Expected benefits:** Better DX, fewer manual extractions, parity with Axum/Rocket.

**Drawbacks:** More generated code, macro complexity.

**Risks:** Compile time increase from more monomorphization.

**Confidence:** High (direct source comparison)

**Required validation:** Compile check that new arity impls work; benchmark compile time.

**Related:** DX-002, DX-003, ROUTER-004

---

## PERF-004 / ROUTER-002 — Router params cloned into HashMap on match

**Category:** Performance
**Subsystem:** routing
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/serve.rs:1230-1242` (`OwnedRoute::from_match`), `framework/aether/src/app.rs:553` (`RequestParts.param_map`)
**Reference source:** Xitca-web `xitca-src/web/src/` (`PathRef` borrows `&str` from path buffer, zero-copy)

**Current behavior:** On route match, captures are copied from the borrowed path into an owned `HashMap<String, String>`:
```rust
let mut param_map = HashMap::with_capacity(params.len());
for p in params {
    param_map.insert(p.key.to_string(), percent_decode(p.value));
}
```

**Engineering decision:** Copies end the borrow on `params` before `parts` moves into dispatch, avoiding a second path copy — but the HashMap allocation is still per-request.

**Comparison:** Xitca-web's `PathRef<'_>` borrows the path string directly with zero copy.

**Weakness:** Every routed request pays one `HashMap` allocation plus per-entry `String` allocations for params, even when the handler doesn't use params.

**Proposed solution:** Combine — offer both: (1) borrowed `&str` params via a `Params` view for handlers that don't need ownership, and (2) owned `HashMap` for handlers that need it. Follow Xitca's zero-copy pattern for the borrowed variant.

**Decision:** Combine

**Expected benefits:** Zero-allocation param access for read-only handlers.

**Drawbacks:** Two param APIs to maintain; borrow lifetime complexity.

**Risks:** Lifetime mismatches if params outlive the request.

**Confidence:** Medium (source-verified for Aether; Xitca comparison inferred from module docs)

**Required validation:** Benchmark param extraction with/without HashMap; verify borrow lifetimes.

**Related:** PERF-001, DX-001

---

## CONC-002 — Mutex<SchedulerEngine> single lock for all admission

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/scheduling.rs:112-117` (`engine: Mutex<SchedulerEngine>`), `scheduling.rs:187-193` (`lock()` method)
**Reference source:** Tower `Service::poll_ready` (distributed backpressure per-service); Actix `actix-service` (per-service `poll_ready`)

**Current behavior:** `SchedulingLayer` wraps `SchedulerEngine` in a `Mutex`. Every admission, release, re-price, and metrics call acquires this lock.

**Engineering decision:** Fail-open policy on poison (`lock().unwrap_or_else(|poisoned| poisoned.into_inner())`) — a panic while locked doesn't brick the server.

**Comparison:** Tower's `Service::poll_ready` provides backpressure per-service without a global lock. Actix's `actix-service` similar.

**Weakness:** Single lock is a contention point under high concurrent admission rates. All connection tasks serialize on this mutex for handler admission.

**Proposed solution:** Adapt — shard the scheduler by connection hash or use a lock-free admission queue. Or adopt tower's `poll_ready` backpressure model for handler admission.

**Decision:** Adapt

**Expected benefits:** Reduced lock contention under high concurrency.

**Drawbacks:** More complex sharding logic; potential unfairness.

**Risks:** Sharding may cause uneven load distribution.

**Confidence:** Medium (inferred from source; no contention measurements)

**Required validation:** Contention benchmark with many concurrent connections; compare sharded vs unsharded.

**Related:** CONC-001, CONC-003, MEM-001

---

## CONC-003 — No worker-local state sharding

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:307-337` (`AppStateContainer: HashMap<TypeId, Arc<dyn Any + Send + Sync>>`)
**Reference source:** Actix Web `actix-web-4.17.0/src/server.rs` (`HttpServer::new(|| App::new())` — one app per worker); Actix `data.rs` (`Data<T>`)

**Current behavior:** Single global `AppStateContainer` shared by all connections. All `state<T>()` lookups go through one `HashMap` with `TypeId` downcast.

**Engineering decision:** O(1) typed lookup via `TypeId`, simple and correct.

**Comparison:** Actix creates one `App` instance per worker via factory (`HttpServer::new(|| App::new())`), enabling worker-local state without cross-worker sharing.

**Weakness:** All state lookups contend on one `HashMap`. No worker-local caches or pools. Cross-worker state sharing requires `Arc` indirection even for worker-local data.

**Proposed solution:** Adapt — support worker-local state overlays (one `AppStateContainer` per worker, checked before global). Follow Actix's factory-per-worker pattern.

**Decision:** Adapt

**Expected benefits:** Reduced contention for worker-local state; better cache locality.

**Drawbacks:** More complex state resolution (worker-local first, then global).

**Risks:** Inconsistent state if worker-local and global diverge.

**Confidence:** Medium (inferred from source; Actix comparison verified)

**Required validation:** Contention benchmark with state lookups under concurrent connections.

**Related:** CONC-002, MEM-001

---

## CONC-004 — Handler inline on connection task blocks keep-alive

**Category:** Concurrency
**Subsystem:** concurrency-and-scheduling
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/serve.rs:991-996` (handler runs inline on connection task)
**Reference source:** Axum (hyper spawns per-connection tasks); Actix (per-worker tasks)

**Current behavior:** Handler future is pinned and polled inline on the connection task. A long-running handler blocks the connection's ability to read the next keep-alive request.

**Engineering decision:** Avoids per-request task-box allocation and scheduling hop (per module docs).

**Comparison:** Axum/hyper spawns per-connection tasks; Actix uses per-worker task scheduling.

**Weakness:** Head-of-line blocking on keep-alive connections — a slow handler delays the next request on the same connection.

**Proposed solution:** Combine — keep inline execution for the fast path (most handlers complete on first poll), but offer an option to spawn long-running handlers onto a separate task pool.

**Decision:** Combine

**Expected benefits:** No head-of-line blocking for slow handlers; fast path stays allocation-free.

**Drawbacks:** More complex dispatch; spawned task overhead for the slow path.

**Risks:** Task pool tuning; backpressure interaction with scheduler.

**Confidence:** Medium (inferred; no head-of-line blocking measurements)

**Required validation:** Benchmark keep-alive pipelining with mixed fast/slow handlers.

**Related:** CONC-001, PERF-001

---

## MEM-001 — Extension pricing best-effort by design

**Category:** Memory
**Subsystem:** memory-management
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/scheduling.rs:76-92` (`EXTENSION_ENTRY_MEMORY = 160`, comment explains pricing), `framework/aether/src/app.rs:743-749` (`insert_extension_sized` with `owned_heap` parameter)
**Reference source:** None directly — Aether-specific design

**Current behavior:** Extensions can declare heap bytes via `insert_extension_sized(value, owned_heap)`. Without declaration, budget sees only container + inline size (24 bytes for a `String`). `EXTENSION_ENTRY_MEMORY = 160` per entry covers map overhead. Pricing is best-effort — callers must declare correctly.

**Engineering decision:** Best-effort pricing avoids forcing all callers to declare heap sizes; the 160-byte constant covers container overhead.

**Weakness:** Extensions that don't declare heap bytes under-report memory, potentially allowing budget overruns. A 10 MiB `String` in an extension appears as 24 bytes to the budget.

**Proposed solution:** Adapt — make `owned_heap` declaration mandatory for values > inline size, or add a lint/warning for undeclared large values. Or automatically measure `size_of::<T>()` + known heap for common types (`String`, `Vec`, `Bytes`).

**Decision:** Adapt

**Expected benefits:** Accurate memory budgeting; no silent overruns.

**Drawbacks:** More API surface; callers must declare heap sizes.

**Risks:** Breaking change to `insert_extension_sized` signature.

**Confidence:** Medium (inferred from source comments and scheduling.rs docs)

**Required validation:** Memory budget test with undeclared large extension values.

**Related:** MEM-001 (self), CONC-002

---

## HTTP-001 — Allow header unconditional push / possible duplication

**Category:** HTTP
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/serve.rs:1095-1108` (`allow_header()`), `serve.rs:522` (`res.add_header("Allow", self.server_allow.clone())`)
**Reference source:** None — Aether-specific observation

**Current behavior:** `allow_header()` builds the `Allow` value from the allowed bitmask. `OPTIONS *` response does `res.add_header("Allow", self.server_allow.clone())`. `OPTIONS` fallback does `res.add_header("Allow", self.allow_header(...))`. 405 responses do `res.add_header("Allow", allow_header)`.

**Engineering decision:** Each response path independently adds the `Allow` header.

**Weakness:** If a handler or middleware already set `Allow`, `add_header` pushes a duplicate, resulting in two `Allow` headers on the response. RFC 9110 allows multiple `Allow` headers but clients may interpret them inconsistently.

**Proposed solution:** Adapt — check for existing `Allow` before pushing, or replace rather than push. Follow `Response`'s pattern of being the sole framing authority.

**Decision:** Adapt

**Expected benefits:** No duplicate `Allow` headers.

**Drawbacks:** Minor complexity in header setting.

**Risks:** Low.

**Confidence:** Medium (inferred; not verified that duplication actually occurs)

**Required validation:** Code review of all `add_header("Allow", ...)` call sites; test for duplicate headers.

**Related:** HTTP-002

---

## NET-001 — classify() uses 25ms sleep granularity

**Category:** Networking
**Subsystem:** networking-and-http
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/transport.rs:346-349` (`CLASSIFY_RETRY_LIMIT = 4`, `CLASSIFY_RETRY_SLACK = 25ms`)
**Reference source:** facil.io 0.7.x `fio.c` (compile-time engine selection, no sleep-based retry); uWebSockets `libusockets` (event-driven, no polling sleep)

**Current behavior:** `classify()` polls the socket with `peek()`, and if no new data arrives, sleeps 25ms and retries up to 4 times (max 100ms wait).

**Engineering decision:** Bound exists because a non-consuming `peek` is always ready — waiting without a bound would burn a worker.

**Comparison:** facil.io and uWebSockets use event-driven notification (epoll/kqueue/IOCP) rather than sleep-based polling.

**Weakness:** 25ms sleep granularity adds latency to connection classification. A client sending the first byte slowly pays up to 100ms before classification.

**Proposed solution:** Adapt — use Tokio's socket readiness notification (`TcpStream::readable()`) instead of sleep-based polling. Or reduce `CLASSIFY_RETRY_SLACK` and increase `CLASSIFY_RETRY_LIMIT`.

**Decision:** Adapt

**Expected benefits:** Lower classification latency; no wasted sleep time.

**Drawbacks:** More complex integration with Tokio's readiness API.

**Risks:** Readiness notification may not work with `peek` on all platforms.

**Confidence:** Medium (inferred; no latency measurements)

**Required validation:** Benchmark connection classification latency with slow clients.

**Related:** None

---

## ARCH-001 — Large app/serve files

**Category:** Architecture
**Subsystem:** architecture
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs` (1149+ lines), `framework/aether/src/serve.rs` (1309 lines)
**Reference source:** Axum (`routing/mod.rs` 807 lines but split into `path_router.rs`, `method_routing.rs`, etc.); Actix (`app.rs` 718 lines split across `app_service.rs`, `resource.rs`, `route.rs`, `scope.rs`)

**Current behavior:** `app.rs` contains `AetherApp`, `RequestContext`, `RequestParts`, `HeaderStore`, `IntoResponse`, `IntoResponseError`, middleware entry, chain wrapping. `serve.rs` contains `ServiceCore`, `serve()`, `dispatch()`, `PeerWatch`, `post_process()`, `OwnedRoute`, `poll_catching_unwind`.

**Engineering decision:** Keeping serving core in one place makes HTTP/1.1 and HTTP/2 answer identically (per `serve.rs` module docs).

**Comparison:** Axum splits routing into multiple modules (`path_router.rs`, `method_routing.rs`, `route.rs`, `not_found.rs`, `strip_prefix.rs`). Actix splits `app.rs` into `app_service.rs`, `resource.rs`, `route.rs`, `scope.rs`.

**Weakness:** Large files are harder to navigate, review, and maintain. Multiple concerns in one file increase coupling.

**Proposed solution:** Adapt — split `app.rs` into `app.rs` (AetherApp), `request_context.rs`, `header_store.rs`, `middleware_chain.rs`. Split `serve.rs` into `serve_core.rs`, `dispatch.rs`, `post_process.rs`, `peer_watch.rs`.

**Decision:** Adapt

**Expected benefits:** Better maintainability, clearer ownership, easier review.

**Drawbacks:** More files to navigate; initial refactoring effort.

**Risks:** Low (pure reorganization, no behavior change).

**Confidence:** High (direct source measurement: line counts)

**Required validation:** Compile check after split; no behavior change.

**Related:** ARCH-002

---

## ARCH-002 — Runtime crate legacy prototype

**Category:** Architecture
**Subsystem:** architecture
**Severity:** Medium
**Evidence class:** INFERRED

**Aether source:** `framework/runtime/` (exists but not on production serve path); `framework/aether/src/app.rs` uses Tokio directly (`tokio::net::TcpListener`, `tokio::signal`, `tokio::time`)
**Reference source:** None — Aether-specific

**Current behavior:** `runtime/` crate exists but `AetherServer` uses Tokio directly. The runtime crate appears to be a legacy prototype.

**Engineering decision:** Unknown — the runtime crate may be abandoned or planned for future use.

**Weakness:** Dead code or incomplete abstraction creates maintenance confusion. New contributors may wonder which runtime to use.

**Proposed solution:** Adapt — either remove the runtime crate (if unused) or complete it and migrate `AetherServer` to use it. Document the decision.

**Decision:** Adapt

**Expected benefits:** Cleaner architecture; no confusion about runtime choice.

**Drawbacks:** Refactoring effort; potential loss of runtime-specific features.

**Risks:** If runtime crate has unique features, removing them could reduce capability.

**Confidence:** Medium (inferred; runtime crate not deep-read)

**Required validation:** Grep for `runtime::` usage across codebase; confirm no production path uses it.

**Related:** ARCH-001, CONC-001

---

## WS-001 — WebSocket upgrade sentinel indirection

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/serve.rs:689-698` (`Arc<Mutex<Option<RequestContext>>>` sentinel, terminal handler returns 101)
**Reference source:** uWebSockets `src/App.h` (direct event loop integration, no sentinel)

**Current behavior:** WebSocket upgrade uses an `Arc<Mutex<Option<RequestContext>>>` as a sentinel — the terminal handler stores the context in the mutex and returns 101, then `serve()` reads it back.

**Engineering decision:** The terminal cannot answer (101 is synthesized by frontend), so it takes the request out of the response path and returns the 101 status.

**Comparison:** uWebSockets handles WebSocket upgrades directly in the event loop without a sentinel pattern.

**Weakness:** Mutex indirection for a simple state transfer adds overhead and complexity. The filter `chain_response.status == 101` is a fragile identity check.

**Proposed solution:** Combine — return a dedicated `ServeOutcome::WebSocketUpgrade` variant directly from dispatch with the context, avoiding the sentinel pattern. Or use a simpler `Option<RequestContext>` return.

**Decision:** Combine

**Expected benefits:** Simpler upgrade path, no mutex indirection.

**Drawbacks:** Changes `ServeOutcome` enum and dispatch signature.

**Risks:** Low (localized to WebSocket upgrade path).

**Confidence:** Medium (inferred; not benchmarked)

**Required validation:** WebSocket upgrade correctness test after refactor.

**Related:** WS-002, WS-003

---

## WS-002 — WsHandlerFn returns () — no post-upgrade response

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:1076-1085` (`WsHandlerFn` returns `Pin<Box<dyn Future<Output = ()> + Send + 'static>>`)
**Reference source:** uWebSockets (WebSocket callbacks return void; message handling is event-driven); Actix Web (`actix-web-actors` returns `Actor`/`Stream`)

**Current behavior:** `WsHandlerFn` receives `RequestContext` and `WebSocket<Stream>`, returns `()`. The handler owns the full duplex session via the WebSocket stream.

**Engineering decision:** After upgrade, HTTP response is done; WebSocket handler takes over the socket.

**Weakness:** No way to send an initial HTTP response before upgrading (e.g., for auth-based rejection with body). All communication after upgrade goes through the WebSocket stream.

**Proposed solution:** Adapt — keep current model (it's correct for WebSocket); document that rejection must happen before upgrade (already enforced by middleware).

**Decision:** Adopt (no change needed — current design is correct)

**Expected benefits:** N/A

**Drawbacks:** N/A

**Risks:** N/A

**Confidence:** High (design is sound for WebSocket)

**Required validation:** None.

**Related:** WS-001

---

## WS-003 — Separate ws_handlers from HTTP handlers

**Category:** WebSocket
**Subsystem:** websocket
**Severity:** Low
**Evidence class:** INFERRED

**Aether source:** `framework/aether/src/app.rs:1146-1147` (`ws_handlers: HashMap<u32, WsHandlerFn>`), `framework/aether/src/serve.rs:666` (`self.ws_handlers.get(&handler_id)`)
**Reference source:** Axum (single handler type for HTTP and WebSocket via tower); Actix Web (separate `actix-web-actors`)

**Current behavior:** WebSocket handlers are stored in a separate `ws_handlers` map from `handlers`. The router returns a `handler_id` that may be in either map.

**Engineering decision:** WebSocket routes have different middleware and lifecycle, so separate storage keeps concerns apart.

**Comparison:** Axum uses a single handler type (tower `Service`) for both HTTP and WebSocket.

**Weakness:** Duplicate routing logic — the router must check both maps. WebSocket-specific middleware (`ws_middleware`) is also separate.

**Proposed solution:** Combine — unify handler storage with a `HandlerType` enum (Http | WebSocket), or use tower-compatible services for both.

**Decision:** Combine

**Expected benefits:** Single routing path, less code duplication.

**Drawbacks:** Larger `HandlerEntry` enum; WebSocket and HTTP have different lifecycles.

**Risks:** Medium — WebSocket upgrade path is delicate; changes could break it.

**Confidence:** Medium (inferred)

**Required validation:** WebSocket upgrade tests after any unification.

**Related:** WS-001, WS-002

---

## SEC-001 — Parser/limits smuggling/budget posture (STRENGTH)

**Category:** Security
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence class:** VERIFIED

**Aether source:** `framework/http/src/parser.rs:389-448`, `framework/http/src/limits.rs`

**Current behavior:** Parser rejects duplicate Content-Length, TE+CL conflicts, TE without chunked, duplicate Host, obfuscated TE spellings. `ServerLimits` enforces `max_header_bytes`, `max_body_bytes`, `max_headers_count`, `max_concurrent_streams`.

**Engineering decision:** Smuggling protections are placed in `parse_head_into` so all frontends pass through them. Limits are enforced at parse time.

**Confidence:** High

**Related:** HTTP-002, MEM-001

---

## HTTP-002 — Streamed one-slot lane + repricing (STRENGTH)

**Category:** Performance/Architecture
**Subsystem:** networking-and-http
**Severity:** — (strength)
**Evidence class:** VERIFIED

**Aether source:** `framework/aether/src/request_body.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/scheduling.rs:61-92`

**Current behavior:** `RequestBody`/`BodyWriter` form a one-slot lane; `Http1Body` pump reads socket → lane slot; handler takes slot → pump reads next. Connection memory re-priced after every pump step.

**Engineering decision:** The lane is deliberately not a queue — prevents server memory from being a function of client send rate.

**Confidence:** High

**Related:** MEM-001, CONC-001

---
