# hamza-recommendations-improvement-roadmap — Improvement Roadmap

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md`
- role: framework-docs / kind: markdown / status: live
- size: 11.0 KiB, 302 line(s), sha256 `e0de7f281152`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS (recommendations, not measurements) **Source:** hamza-findings-* docs - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:3`

## Headings

- ### R-CONC-003 — Spawn slow handlers off connection task
- ## Phase 3 — Memory & HTTP correctness (short term, low risk)
- ### R-MEM-001 — Mandatory heap declaration for large extensions
- ### R-HTTP-001 — Replace-not-push for Allow header
- ### R-MEM-002 — Audit ChunkedBodyDecoder Vec doubling
- ## Phase 4 — Architecture (medium term, refactoring)
- ### R-ARCH-001 — Split large app/serve files
- ### R-ARCH-002 — Decide fate of runtime/ crate
- ## Phase 5 — WebSocket & Networking (medium term)
- ### R-WS-001 — Remove sentinel indirection for WebSocket upgrade
- ### R-NET-001 — Use Tokio readiness for classify()
- ### R-NET-002 — Audit TLS shutdown drop paths
- ## Summary table
- ## Implementation order

## Key lines (verbatim)

- [number] **Rationale:** 25ms sleep granularity adds latency to connection classification. Event-driven (facil.io, uWebSockets precedent) avoids wasted sleep. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:255`

## Decision coverage (verbatim)

### hamza-recommendations-improvement-roadmap — Improvement Roadmap - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (recommendations, not measurements)
**Source:** hamza-findings-* docs - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:3`

### Roadmap structure - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:8`

Each recommendation: ID | Source finding(s) | Priority | Effort | Risk | Solution | Decision (adapt/adopt/combine) - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:10`

### R-DX-001 — Add macro-generated Handler impls for arity > 4 - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:16`

**Source:** DX-001 (High severity, VERIFIED)
**Priority:** High
**Effort:** Medium
**Risk:** Low
**Solution:** Add macro-generated `Handler` impls for tuples up to 16 arguments, following Axum's pattern. Keep handwritten impls for 1-4 as auditable base.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:18`

**Rationale:** DX-001 blocks handlers with 5+ arguments from using typed extractors. Macro generation is well-understood (Axum precedent), low risk, high DX value. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:25`

**Implementation sketch:** - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:27`

**Expected benefits:** DX parity with Axum/Rocket; fewer manual `RequestContext` extractions.
**Drawbacks:** More generated code; compile time increase.
**Risks:** Compile time increase from monomorphization (mitigated by only generating up to 8-10 by default). - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:35`

### R-DX-002 — Add derive macros for custom extractors - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:41`

**Source:** DX-002 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Medium
**Risk:** Low
**Solution:** Add `#[derive(FromRequestParts)]` and `#[derive(FromRequest)]` macros.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:43`

**Rationale:** Manual extractor impls are boilerplate-heavy. Derive macros follow Axum's precedent and reduce DX friction. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:50`

**Validation required:** Confirm `extract.rs` has no derive macros (pending deep-read). - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:52`

### R-DX-003 — Unify ws_handlers with HTTP handlers - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:56`

**Source:** WS-003 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Medium
**Solution:** Unify handler storage with a `HandlerType` enum (Http | WebSocket) in a single map.
**Decision:** Combine - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:58`

**Rationale:** Duplicate routing logic between `handlers` and `ws_handlers` maps. WebSocket upgrade path is delicate — changes need thorough testing. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:65`

**Risks:** Medium — WebSocket upgrade path could break; requires WebSocket upgrade tests after change. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:67`

### R-PERF-001 — Zero-copy param view alongside owned HashMap - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:73`

**Source:** PERF-004 / ROUTER-002 (Medium severity, INFERRED)
**Priority:** High
**Effort:** Medium
**Risk:** Low
**Solution:** Add borrowed `Params<'req>` view with `&str` references for read-only handlers; keep owned `HashMap<String,String>` for handlers needing ownership.
**Decision:** Combine - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:75`

**Rationale:** Xitca-web's `PathRef` proves zero-copy params work. Per-request HashMap allocation is avoidable for read-only handlers. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:82`

**Expected benefits:** Zero-allocation param access for read-only handlers.
**Drawbacks:** Two param APIs; borrow lifetime complexity.
**Risks:** Lifetime mismatches if params outlive request (mitigated by tying lifetime to `RequestParts`). - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:84`

### R-PERF-002 — Lazy request-id formatting - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:90`

**Source:** PERF-002 (Low severity, INFERRED)
**Priority:** Medium
**Effort:** Low
**Risk:** Low
**Solution:** Generate request ID as `u64` internally; format to string lazily only when needed (response header, logging).
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:92`

**Rationale:** Every request currently pays one `String` allocation + one clone for the request ID. Lazy formatting avoids allocation when ID is unused. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:99`

**Expected benefits:** Avoid per-request `String` allocation for request ID.
**Drawbacks:** Minor API change (request_id type changes from `String` to internal `u64`).
**Risks:** Low — internal change, no external API impact. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:101`

### R-CONC-001 — Shard scheduler lock or adopt poll_ready backpressure - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:107`

**Source:** CONC-002 (Medium severity, INFERRED), CONC-001 (Medium severity, HYPOTHESIS)
**Priority:** Medium
**Effort:** High
**Risk:** Medium
**Solution:** Shard `Mutex<SchedulerEngine>` by connection hash, or adopt tower's `poll_ready` backpressure model for handler admission.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:109`

**Rationale:** Single `Mutex<SchedulerEngine>` serializes all admission under high concurrency. Tower's `poll_ready` provides per-service backpressure without a global lock. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:116`

**Validation required:** Contention benchmark with many concurrent connections before/after sharding. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:118`

**Risks:** Medium — sharding may cause uneven load distribution; backpressure model change affects scheduler semantics. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:120`

### R-CONC-002 — Worker-local state overlays - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:124`

**Source:** CONC-003 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** High
**Risk:** Medium
**Solution:** Support worker-local `AppStateContainer` overlays (one per Tokio worker), checked before global container.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:126`

**Rationale:** Actix Web's factory-per-worker pattern (`HttpServer::new(|| App::new())`) enables worker-local state without cross-worker contention. Aether's single global `HashMap` is a contention point. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:133`

**Expected benefits:** Reduced contention for worker-local state; better cache locality.
**Drawbacks:** More complex state resolution (worker-local first, then global).
**Risks:** Inconsistent state if worker-local and global diverge. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:135`

### R-CONC-003 — Spawn slow handlers off connection task - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:141`

**Source:** CONC-004 (Medium severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Keep inline execution for fast path; offer option to spawn long-running handlers onto a separate task pool.
**Decision:** Combine - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:143`

**Rationale:** Handler runs inline on connection task — a slow handler blocks keep-alive. Fast path stays allocation-free; slow path gets task-pool option. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:150`

### R-MEM-001 — Mandatory heap declaration for large extensions - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:156`

**Source:** MEM-001 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Low
**Risk:** Medium
**Solution:** Make `owned_heap` declaration mandatory for values > inline size; or auto-measure for common types (`String`, `Vec`, `Bytes`).
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:158`

**Rationale:** Extensions that don't declare heap bytes under-report memory (160-byte constant vs. actual heap). A 10 MiB `String` appears as 24 bytes to the budget. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:165`

**Risks:** Medium — breaking change to `insert_extension_sized` signature. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:167`

### R-HTTP-001 — Replace-not-push for Allow header - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:171`

**Source:** HTTP-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Low
**Solution:** Check for existing `Allow` header before pushing; replace rather than push.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:173`

**Rationale:** Multiple `add_header("Allow", ...)` call sites can produce duplicate `Allow` headers on one response. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:180`

### R-MEM-002 — Audit ChunkedBodyDecoder Vec doubling - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:184`

**Source:** MEM-002 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Low
**Solution:** Measure capacity vs. actual length for chunked body uploads; consider `with_capacity` hints.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:186`

### R-ARCH-001 — Split large app/serve files - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:197`

**Source:** ARCH-001 (Medium severity, INFERRED)
**Priority:** Medium
**Effort:** Medium
**Risk:** Low
**Solution:** Split `app.rs` into `app.rs`, `request_context.rs`, `header_store.rs`, `middleware_chain.rs`. Split `serve.rs` into `serve_core.rs`, `dispatch.rs`, `post_process.rs`, `peer_watch.rs`.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:199`

**Rationale:** `app.rs` (1149+ lines) and `serve.rs` (1309 lines) are hard to navigate. Pure reorganization, no behavior change. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:206`

**Risks:** Low — internal reorganization only. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:208`

### R-ARCH-002 — Decide fate of runtime/ crate - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:212`

**Source:** ARCH-002 (Medium severity, INFERRED)
**Priority:** Low
**Effort:** Low
**Risk:** Medium
**Solution:** Either remove `runtime/` crate (if unused) or complete it and migrate `AetherServer` to use it.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:214`

**Rationale:** `runtime/` exists but `AetherServer` uses Tokio directly. Dead/incomplete code creates confusion. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:221`

**Validation required:** Grep for `runtime::` usage across codebase to confirm no production path uses it. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:223`

**Risks:** Medium — if runtime crate has unique features, removing them could reduce capability. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:225`

### R-WS-001 — Remove sentinel indirection for WebSocket upgrade - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:231`

**Source:** WS-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Return dedicated `ServeOutcome::WebSocketUpgrade` variant directly from dispatch with context.
**Decision:** Combine - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:233`

**Rationale:** `Arc<Mutex<Option<RequestContext>>>` sentinel adds overhead for simple state transfer. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:240`

**Risks:** Low — localized to WebSocket upgrade path. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:242`

### R-NET-001 — Use Tokio readiness for classify() - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:246`

**Source:** NET-001 (Low severity, INFERRED)
**Priority:** Low
**Effort:** Medium
**Risk:** Low
**Solution:** Replace sleep-based `peek` retry with `TcpStream::readable()` readiness notification.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:248`

**Rationale:** 25ms sleep granularity adds latency to connection classification. Event-driven (facil.io, uWebSockets precedent) avoids wasted sleep. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:255`

**Risks:** Low — `peek` with readiness may not work on all platforms. - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:257`

### R-NET-002 — Audit TLS shutdown drop paths - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:261`

**Source:** NET-002 (Medium severity, DOCUMENTED)
**Priority:** Medium
**Effort:** Low
**Risk:** Low
**Solution:** Confirm `shutdown_within()` is used on all TLS stream drop paths.
**Decision:** Adapt - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:263`

### Summary table - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:272`

| Phase | ID | Finding(s) | Priority | Effort | Risk | Decision | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:274`

|---|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:275`

| 1 | R-DX-001 | DX-001 | High | Medium | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:276`

| 1 | R-DX-002 | DX-002 | Medium | Medium | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:277`

| 1 | R-DX-003 | WS-003 | Low | Medium | Medium | Combine | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:278`

| 2 | R-PERF-001 | PERF-004/ROUTER-002 | High | Medium | Low | Combine | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:279`

| 2 | R-PERF-002 | PERF-002 | Medium | Low | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:280`

| 2 | R-CONC-001 | CONC-002/CONC-001 | Medium | High | Medium | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:281`

| 2 | R-CONC-002 | CONC-003 | Medium | High | Medium | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:282`

| 2 | R-CONC-003 | CONC-004 | Low | Medium | Low | Combine | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:283`

| 3 | R-MEM-001 | MEM-001 | Medium | Low | Medium | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:284`

| 3 | R-HTTP-001 | HTTP-001 | Low | Low | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:285`

| 3 | R-MEM-002 | MEM-002 | Low | Low | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:286`

| 4 | R-ARCH-001 | ARCH-001 | Medium | Medium | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:287`

| 4 | R-ARCH-002 | ARCH-002 | Low | Low | Medium | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:288`

| 5 | R-WS-001 | WS-001 | Low | Medium | Low | Combine | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:289`

| 5 | R-NET-001 | NET-001 | Low | Medium | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:290`

| 5 | R-NET-002 | NET-002 | Medium | Low | Low | Adapt | - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:291`

### Implementation order - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:293`

1. **R-DX-001** — Highest DX impact, low risk - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:295`

2. **R-PERF-001** — High perf impact for read-only handlers, low risk - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:296`

3. **R-PERF-002** — Easy win, low risk - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:297`

4. **R-HTTP-001** — Correctness fix, low risk - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:298`

5. **R-MEM-001** — Memory correctness, medium risk (breaking change) - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:299`

6. **R-ARCH-001** — Maintainability, low risk - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:300`

7. **R-CONC-001 / R-CONC-002** — High effort, validate with benchmarks first - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:301`

8. **R-WS-001 / R-NET-001** — WebSocket/networking, medium effort - `framework/docs/engineering-research/hamza-recommendations-improvement-roadmap.md:302`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-recommendations-improvement-roadmap — Improvement Roadmap | 1 | 4 |
| Roadmap structure | 8 | 1 |
| Phase 1 — Developer Experience (immediate, additive) | 14 | 0 |
| R-DX-001 — Add macro-generated Handler impls for arity > 4 | 16 | 11 |
| R-DX-002 — Add derive macros for custom extractors | 41 | 8 |
| R-DX-003 — Unify ws_handlers with HTTP handlers | 56 | 8 |
| Phase 2 — Performance & Concurrency (short term, may change behavior) | 71 | 0 |
| R-PERF-001 — Zero-copy param view alongside owned HashMap | 73 | 10 |
| R-PERF-002 — Lazy request-id formatting | 90 | 10 |
| R-CONC-001 — Shard scheduler lock or adopt poll_ready backpressure | 107 | 9 |
| R-CONC-002 — Worker-local state overlays | 124 | 10 |
| R-CONC-003 — Spawn slow handlers off connection task | 141 | 7 |
| Phase 3 — Memory & HTTP correctness (short term, low risk) | 154 | 0 |
| R-MEM-001 — Mandatory heap declaration for large extensions | 156 | 8 |
| R-HTTP-001 — Replace-not-push for Allow header | 171 | 7 |
| R-MEM-002 — Audit ChunkedBodyDecoder Vec doubling | 184 | 6 |
| Phase 4 — Architecture (medium term, refactoring) | 195 | 0 |
| R-ARCH-001 — Split large app/serve files | 197 | 8 |
| R-ARCH-002 — Decide fate of runtime/ crate | 212 | 9 |
| Phase 5 — WebSocket & Networking (medium term) | 229 | 0 |
| R-WS-001 — Remove sentinel indirection for WebSocket upgrade | 231 | 8 |
| R-NET-001 — Use Tokio readiness for classify() | 246 | 8 |
| R-NET-002 — Audit TLS shutdown drop paths | 261 | 6 |
| Summary table | 272 | 18 |
| Implementation order | 293 | 8 |

per-file cap: 577 quoted decision lines

