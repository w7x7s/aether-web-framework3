# hamza-recommendations-alternative-designs — Alternative Designs

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS
**Source:** Cross-framework source inspection, hamza-findings-cross-framework-insights.md

## Alternative design 1: tower Service middleware (replace Arc<dyn Fn>)

**Source findings:** DX-003 (Medium), CONC-003 (Medium)
**Reference:** Axum `tower::Layer`, ntex service chains

### Current design

`MiddlewareEntry = Arc<dyn Fn(Service) -> Service + Send + Sync + 'static>`. Type-erased closure stored in `Vec<MiddlewareEntry>`. Applied in `AetherApp::wrap()` by iterating and composing.

### Alternative design

Make middleware tower `Service`-compatible:
```rust
pub trait Middleware<Req, Res>: Service<Req, Response = Res, Error = ...> + Send + Sync + 'static {}
impl<F, Req, Res> Middleware<Req, Res> for F where F: Service<Req, Response = Res> + Send + Sync + 'static {}
```

### Trade-offs

| Aspect | Current (Arc<dyn Fn>) | Alternative (tower Service) |
|---|---|---|
| Inlining | No (dyn dispatch) | Yes (monomorphized) |
| Ecosystem | Custom only | tower-http, tower-layer, etc. |
| Backpressure | None per-middleware | `poll_ready` per-middleware |
| Complexity | Low | Medium (tower integration) |
| Breaking change | N/A | Yes (middleware API changes) |

### Recommendation

**Adopt** tower Service for middleware in a future major version. Provides ecosystem interop and per-middleware backpressure. Breaking change — document migration path.

---

## Alternative design 2: Worker-local state (factory per worker)

**Source findings:** CONC-003 (Medium), MEM-003 (Low)
**Reference:** Actix Web `HttpServer::new(|| App::new())`

### Current design

Single global `AppStateContainer: HashMap<TypeId, Arc<dyn Any + Send + Sync>>`. All state lookups through one `HashMap` with `TypeId` downcast.

### Alternative design

One `AppStateContainer` per Tokio worker:
```rust
struct WorkerState {
    local: AppStateContainer,   // worker-local, checked first
    global: Arc<AppStateContainer>,  // shared fallback
}
```

### Trade-offs

| Aspect | Current (global) | Alternative (worker-local) |
|---|---|---|
| Contention | High (one HashMap) | Low (worker-local first) |
| Cache locality | Poor | Good (per-worker) |
| State sharing | Simple (all global) | Explicit (global fallback) |
| Complexity | Low | Medium (state resolution) |

### Recommendation

**Adopt** worker-local overlays. Additive — existing global API preserved. Follow Actix's factory-per-worker pattern.

---

## Alternative design 3: Zero-copy param view

**Source findings:** PERF-004 / ROUTER-002 (Medium)
**Reference:** Xitca-web `PathRef<'_>`

### Current design

Route match copies captures into `HashMap<String, String>` (owned). Every request pays one HashMap allocation + per-entry String allocations.

### Alternative design

Borrowed `Params<'req>`:
```rust
pub struct Params<'req> {
    captures: &'req [(Key, Value)],  // borrowed from path buffer
}
impl<'req> Params<'req> {
    pub fn get(&self, key: &str) -> Option<&'req str> { ... }
}
```

### Trade-offs

| Aspect | Current (owned HashMap) | Alternative (borrowed view) |
|---|---|---|
| Allocation | Per-request HashMap + Strings | Zero |
| Lifetime | 'static (owned) | Tied to request buffer |
| Flexibility | Handler can store params | Params must not outlive request |
| API complexity | Simple | Moderate (lifetimes) |

### Recommendation

**Combine** — offer both. Owned `HashMap` for handlers that need storage; borrowed `Params<'req>` for read-only access. Follow Xitca's zero-copy pattern.

---

## Alternative design 4: Pre-compressed WebSocket messages

**Source findings:** Cross-framework insight 5 (uWebSockets)
**Reference:** uWebSockets `PreparedMessage`

### Current design

Aether allocates `max_message_bytes + max_frame_bytes + 16KiB` per WebSocket session. No pre-compression observed.

### Alternative design

Pre-compress WebSocket messages once, reuse for broadcast:
```rust
struct PreparedMessage {
    compressed: Vec<u8>,  // pre-compressed
    uncompressed: Vec<u8>,
    opcode: OpCode,
}
```

### Trade-offs

| Aspect | Current | Alternative (pre-compressed) |
|---|---|---|
| CPU per message | Compress every send | Compress once, reuse |
| Memory per session | Single buffer | Multiple compressed copies |
| Broadcast efficiency | Low (re-compress per recipient) | High (pre-compressed copy per recipient) |

### Recommendation

**Adopt** for broadcast scenarios only. Additive — existing path unchanged. Lower CPU for broadcast, higher memory.

---

## Alternative design 5: tower poll_ready backpressure (replace Mutex scheduler)

**Source findings:** CONC-002 (Medium), CONC-001 (Medium)
**Reference:** Tower `Service::poll_ready`

### Current design

`Mutex<SchedulerEngine>` — single lock for all admission, release, re-price, metrics.

### Alternative design

Tower `poll_ready` per-service:
```rust
impl Service<Request> for HandlerService {
    type Response = Response;
    type Error = Error;
    fn poll_ready(&mut self, cx: &mut Context) -> Poll<Result<(), Self::Error>> {
        // Check scheduler budget, return Pending if at capacity
    }
}
```

### Trade-offs

| Aspect | Current (Mutex scheduler) | Alternative (poll_ready) |
|---|---|---|
| Lock contention | High (single lock) | None (per-service) |
| Backpressure | Admission queue + 503 | `Pending` until ready |
| Complexity | Medium | Medium (tower integration) |
| Breaking change | N/A | Yes (scheduler API changes) |

### Recommendation

**Adopt** in a future major version. Provides per-service backpressure without global lock. Breaking change — validate with contention benchmarks first.

---

## Alternative design 6: Tokio readiness for classify()

**Source findings:** NET-001 (Low)
**Reference:** facil.io event loop, uWebSockets libusockets

### Current design

`classify()` polls socket with `peek()`, sleeps 25ms, retries up to 4 times (max 100ms).

### Alternative design

`TcpStream::readable()` readiness:
```rust
stream.readable().await?;  // wait for data without sleep
let n = stream.peek(&mut buf)?;  // non-consuming peek
```

### Trade-offs

| Aspect | Current (sleep-based) | Alternative (readiness) |
|---|---|---|
| Latency | Up to 100ms wait | Minimal (wake on data) |
| CPU | Wasted sleep cycles | No wasted cycles |
| Complexity | Low | Medium (Tokio readiness API) |
| Portability | Works everywhere | `peek` + readiness may vary by platform |

### Recommendation

**Adopt** — lower classification latency, no wasted sleep. Test on all target platforms.

---

## Alternative design 7: Remove runtime/ crate vs complete it

**Source findings:** ARCH-002 (Medium)

### Current design

`runtime/` crate exists but `AetherServer` uses Tokio directly. Appears to be a legacy prototype.

### Alternative A: Remove runtime/ crate

- Delete `runtime/` crate
- `AetherServer` continues using Tokio directly
- Cleaner, no confusion

### Alternative B: Complete runtime/ crate

- Finish `runtime/` abstraction over Tokio
- Migrate `AetherServer` to use `runtime::TcpListener`, `runtime::signal`, etc.
- Single runtime abstraction point

### Recommendation

**Adopt A (remove)** if `runtime::` is unused anywhere — grep to confirm. Otherwise **adopt B** (complete and migrate). Document the decision.

---

## Summary: adoption matrix

| Alternative | Source findings | Decision | Breaking? | Effort |
|---|---|---|---|---|
| tower Service middleware | DX-003 | Adopt (future major) | Yes | Medium |
| Worker-local state | CONC-003 | Adopt (additive) | No | High |
| Zero-copy param view | PERF-004 | Combine (additive) | No | Medium |
| Pre-compressed WS messages | Cross-insight 5 | Adopt (broadcast only) | No | Medium |
| tower poll_ready backpressure | CONC-002 | Adopt (future major) | Yes | Medium |
| Tokio readiness classify | NET-001 | Adopt | No | Medium |
| Remove runtime/ crate | ARCH-002 | Adopt A or B | No | Low |
