# hamza-recommendations-improvement-roadmap — Improvement Roadmap

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (recommendations, not measurements)
**Source:** hamza-findings-* docs

## Roadmap structure

Each recommendation: ID | Source finding(s) | Priority | Effort | Risk | Solution | Decision (adapt/adopt/combine)

---

## Phase 1 — Developer Experience (immediate, additive)

### R-DX-001 — Add macro-generated Handler impls for arity > 4

**Source:** DX-001 (High severity, VERIFIED)
**Priority:** High
**Effort:** Medium
**Risk:** Low
**Solution:** Add macro-generated `Handler` impls for tuples up to 16 arguments, following Axum's pattern. Keep handwritten impls for 1-4 as auditable base.
**Decision:** Adapt

**Rationale:** DX-001 blocks handlers with 5+ arguments from using typed extractors. Macro generation is well-understood (Axum precedent), low risk, high DX value.

**Implementation sketch:**
```rust
// Macro generates impls for (P1,...,Pn, E) up to n=15
macro_rules! impl_handler_n {
    // ... generates Handler for n parts + last extractor
}
```

**Expected benefits:** DX parity with Axum/Rocket; fewer manual `RequestContext` extractions.
**Drawbacks:** More generated code; compile time increase.
**Risks:** Compile time increase from monomorphization (mitigated by only generating up to 8-10 by default).

---

### R-DX-002 — Add derive macros for custom extractors

**Source:** DX-002 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Medium
**Risk:** Low
**Solution:** Add `#[derive(FromRequestParts)]` and `#[derive(FromRequest)]` macros.
**Decision:** Adapt

**Rationale:** Manual extractor impls are boilerplate-heavy. Derive macros follow Axum's precedent and reduce DX friction.

**Validation required:** Confirm `extract.rs` has no derive macros (pending deep-read).

---

### R-DX-003 — Unify ws_handlers with HTTP handlers

**Source:** WS-003 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Medium
**Solution:** Unify handler storage with a `HandlerType` enum (Http | WebSocket) in a single map.
**Decision:** Combine

**Rationale:** Duplicate routing logic between `handlers` and `ws_handlers` maps. WebSocket upgrade path is delicate — changes need thorough testing.

**Risks:** Medium — WebSocket upgrade path could break; requires WebSocket upgrade tests after change.

---

## Phase 2 — Performance & Concurrency (short term, may change behavior)

### R-PERF-001 — Zero-copy param view alongside owned HashMap

**Source:** PERF-004 / ROUTER-002 (Medium severity, INFERRED)
**Priority:** High
**Effort:** Medium
**Risk:** Low
**Solution:** Add borrowed `Params<'req>` view with `&str` references for read-only handlers; keep owned `HashMap<String,String>` for handlers needing ownership.
**Decision:** Combine

**Rationale:** Xitca-web's `PathRef` proves zero-copy params work. Per-request HashMap allocation is avoidable for read-only handlers.

**Expected benefits:** Zero-allocation param access for read-only handlers.
**Drawbacks:** Two param APIs; borrow lifetime complexity.
**Risks:** Lifetime mismatches if params outlive request (mitigated by tying lifetime to `RequestParts`).

---

### R-PERF-002 — Lazy request-id formatting

**Source:** PERF-002 (Low severity, INFERRED)
**Priority:** Medium
**Effort:** Low
**Risk:** Low
**Solution:** Generate request ID as `u64` internally; format to string lazily only when needed (response header, logging).
**Decision:** Adapt

**Rationale:** Every request currently pays one `String` allocation + one clone for the request ID. Lazy formatting avoids allocation when ID is unused.

**Expected benefits:** Avoid per-request `String` allocation for request ID.
**Drawbacks:** Minor API change (request_id type changes from `String` to internal `u64`).
**Risks:** Low — internal change, no external API impact.

---

### R-CONC-001 — Shard scheduler lock or adopt poll_ready backpressure

**Source:** CONC-002 (Medium severity, INFERRED), CONC-001 (Medium severity, HYPOTHESIS)
**Priority:** Medium
**Effort:** High
**Risk:** Medium
**Solution:** Shard `Mutex<SchedulerEngine>` by connection hash, or adopt tower's `poll_ready` backpressure model for handler admission.
**Decision:** Adapt

**Rationale:** Single `Mutex<SchedulerEngine>` serializes all admission under high concurrency. Tower's `poll_ready` provides per-service backpressure without a global lock.

**Validation required:** Contention benchmark with many concurrent connections before/after sharding.

**Risks:** Medium — sharding may cause uneven load distribution; backpressure model change affects scheduler semantics.

---

### R-CONC-002 — Worker-local state overlays

**Source:** CONC-003 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** High
**Risk:** Medium
**Solution:** Support worker-local `AppStateContainer` overlays (one per Tokio worker), checked before global container.
**Decision:** Adapt

**Rationale:** Actix Web's factory-per-worker pattern (`HttpServer::new(|| App::new())`) enables worker-local state without cross-worker contention. Aether's single global `HashMap` is a contention point.

**Expected benefits:** Reduced contention for worker-local state; better cache locality.
**Drawbacks:** More complex state resolution (worker-local first, then global).
**Risks:** Inconsistent state if worker-local and global diverge.

---

### R-CONC-003 — Spawn slow handlers off connection task

**Source:** CONC-004 (Medium severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Keep inline execution for fast path; offer option to spawn long-running handlers onto a separate task pool.
**Decision:** Combine

**Rationale:** Handler runs inline on connection task — a slow handler blocks keep-alive. Fast path stays allocation-free; slow path gets task-pool option.

---

## Phase 3 — Memory & HTTP correctness (short term, low risk)

### R-MEM-001 — Mandatory heap declaration for large extensions

**Source:** MEM-001 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Low
**Risk:** Medium
**Solution:** Make `owned_heap` declaration mandatory for values > inline size; or auto-measure for common types (`String`, `Vec`, `Bytes`).
**Decision:** Adapt

**Rationale:** Extensions that don't declare heap bytes under-report memory (160-byte constant vs. actual heap). A 10 MiB `String` appears as 24 bytes to the budget.

**Risks:** Medium — breaking change to `insert_extension_sized` signature.

---

### R-HTTP-001 — Replace-not-push for Allow header

**Source:** HTTP-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Low
**Solution:** Check for existing `Allow` header before pushing; replace rather than push.
**Decision:** Adapt

**Rationale:** Multiple `add_header("Allow", ...)` call sites can produce duplicate `Allow` headers on one response.

---

### R-MEM-002 — Audit ChunkedBodyDecoder Vec doubling

**Source:** MEM-002 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Low
**Solution:** Measure capacity vs. actual length for chunked body uploads; consider `with_capacity` hints.
**Decision:** Adapt

---

## Phase 4 — Architecture (medium term, refactoring)

### R-ARCH-001 — Split large app/serve files

**Source:** ARCH-001 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Medium
**Risk:** Low
**Solution:** Split `app.rs` into `app.rs`, `request_context.rs`, `header_store.rs`, `middleware_chain.rs`. Split `serve.rs` into `serve_core.rs`, `dispatch.rs`, `post_process.rs`, `peer_watch.rs`.
**Decision:** Adapt

**Rationale:** `app.rs` (1149+ lines) and `serve.rs` (1309 lines) are hard to navigate. Pure reorganization, no behavior change.

**Risks:** Low — internal reorganization only.

---

### R-ARCH-002 — Decide fate of runtime/ crate

**Source:** ARCH-002 (Medium severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Medium
**Solution:** Either remove `runtime/` crate (if unused) or complete it and migrate `AetherServer` to use it.
**Decision:** Adapt

**Rationale:** `runtime/` exists but `AetherServer` uses Tokio directly. Dead/incomplete code creates confusion.

**Validation required:** Grep for `runtime::` usage across codebase to confirm no production path uses it.

**Risks:** Medium — if runtime crate has unique features, removing them could reduce capability.

---

## Phase 5 — WebSocket & Networking (medium term)

### R-WS-001 — Remove sentinel indirection for WebSocket upgrade

**Source:** WS-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Return dedicated `ServeOutcome::WebSocketUpgrade` variant directly from dispatch with context.
**Decision:** Combine

**Rationale:** `Arc<Mutex<Option<RequestContext>>>` sentinel adds overhead for simple state transfer.

**Risks:** Low — localized to WebSocket upgrade path.

---

### R-NET-001 — Use Tokio readiness for classify()

**Source:** NET-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Replace sleep-based `peek` retry with `TcpStream::readable()` readiness notification.
**Decision:** Adapt

**Rationale:** 25ms sleep granularity adds latency to connection classification. Event-driven (facil.io, uWebSockets precedent) avoids wasted sleep.

**Risks:** Low — `peek` with readiness may not work on all platforms.

---

### R-NET-002 — Audit TLS shutdown drop paths

**Source:** NET-002 (Medium severity, DOCUMENTED)
**Priority:** Medium
**Effort:** Low
**Risk:** Low
**Solution:** Confirm `shutdown_within()` is used on all TLS stream drop paths.
**Decision:** Adapt

---

## Summary table

| Phase | ID | Finding(s) | Priority | Effort | Risk | Decision |
|---|---|---|---|---|---|---|
| 1 | R-DX-001 | DX-001 | High | Medium | Low | Adapt |
| 1 | R-DX-002 | DX-002 | Medium | Medium | Low | Adapt |
| 1 | R-DX-003 | WS-003 | Low | Medium | Medium | Combine |
| 2 | R-PERF-001 | PERF-004/ROUTER-002 | High | Medium | Low | Combine |
| 2 | R-PERF-002 | PERF-002 | Medium | Low | Low | Adapt |
| 2 | R-CONC-001 | CONC-002/CONC-001 | Medium | High | Medium | Adapt |
| 2 | R-CONC-002 | CONC-003 | Medium | High | Medium | Adapt |
| 2 | R-CONC-003 | CONC-004 | Low | Medium | Low | Combine |
| 3 | R-MEM-001 | MEM-001 | Medium | Low | Medium | Adapt |
| 3 | R-HTTP-001 | HTTP-001 | Low | Low | Low | Adapt |
| 3 | R-MEM-002 | MEM-002 | Low | Low | Low | Adapt |
| 4 | R-ARCH-001 | ARCH-001 | Medium | Medium | Low | Adapt |
| 4 | R-ARCH-002 | ARCH-002 | Low | Low | Medium | Adapt |
| 5 | R-WS-001 | WS-001 | Low | Medium | Low | Combine |
| 5 | R-NET-001 | NET-001 | Low | Medium | Low | Adapt |
| 5 | R-NET-002 | NET-002 | Medium | Low | Low | Adapt |

## Implementation order

1. **R-DX-001** — Highest DX impact, low risk
2. **R-PERF-001** — High perf impact for read-only handlers, low risk
3. **R-PERF-002** — Easy win, low risk
4. **R-HTTP-001** — Correctness fix, low risk
5. **R-MEM-001** — Memory correctness, medium risk (breaking change)
6. **R-ARCH-001** — Maintainability, low risk
7. **R-CONC-001 / R-CONC-002** — High effort, validate with benchmarks first
8. **R-WS-001 / R-NET-001** — WebSocket/networking, medium effort
