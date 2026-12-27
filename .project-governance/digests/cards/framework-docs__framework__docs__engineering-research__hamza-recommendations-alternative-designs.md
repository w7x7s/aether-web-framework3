# hamza-recommendations-alternative-designs — Alternative Designs

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.8 KiB, 250 line(s), sha256 `edd3aaadd17f`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS **Source:** Cross-framework source inspection, hamza-findings-cross-framework-insights.md - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:3`

## Headings

- ### Alternative design
- ### Trade-offs
- ### Recommendation
- ## Alternative design 6: Tokio readiness for classify()
- ### Current design
- ### Alternative design
- ### Trade-offs
- ### Recommendation
- ## Alternative design 7: Remove runtime/ crate vs complete it
- ### Current design
- ### Alternative A: Remove runtime/ crate
- ### Alternative B: Complete runtime/ crate
- ### Recommendation
- ## Summary: adoption matrix

## Key lines (verbatim)

- [number] Aether allocates `max_message_bytes + max_frame_bytes + 16KiB` per WebSocket session. No pre-compression observed. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:118`

## Decision coverage (verbatim)

### hamza-recommendations-alternative-designs — Alternative Designs - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS
**Source:** Cross-framework source inspection, hamza-findings-cross-framework-insights.md - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:3`

### Alternative design 1: tower Service middleware (replace Arc<dyn Fn>) - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:8`

**Source findings:** DX-003 (Medium), CONC-003 (Medium)
**Reference:** Axum `tower::Layer`, ntex service chains - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:10`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:13`

`MiddlewareEntry = Arc<dyn Fn(Service) -> Service + Send + Sync + 'static>`. Type-erased closure stored in `Vec<MiddlewareEntry>`. Applied in `AetherApp::wrap()` by iterating and composing. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:15`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:17`

Make middleware tower `Service`-compatible: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:19`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:35`

**Adopt** tower Service for middleware in a future major version. Provides ecosystem interop and per-middleware backpressure. Breaking change — document migration path. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:37`

### Alternative design 2: Worker-local state (factory per worker) - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:41`

**Source findings:** CONC-003 (Medium), MEM-003 (Low)
**Reference:** Actix Web `HttpServer::new(|| App::new())` - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:43`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:46`

Single global `AppStateContainer: HashMap<TypeId, Arc<dyn Any + Send + Sync>>`. All state lookups through one `HashMap` with `TypeId` downcast. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:48`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:50`

One `AppStateContainer` per Tokio worker: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:52`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:69`

**Adopt** worker-local overlays. Additive — existing global API preserved. Follow Actix's factory-per-worker pattern. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:71`

### Alternative design 3: Zero-copy param view - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:75`

**Source findings:** PERF-004 / ROUTER-002 (Medium)
**Reference:** Xitca-web `PathRef<'_>` - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:77`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:80`

Route match copies captures into `HashMap<String, String>` (owned). Every request pays one HashMap allocation + per-entry String allocations. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:82`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:84`

Borrowed `Params<'req>`: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:86`

### Trade-offs - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:96`

| Aspect | Current (owned HashMap) | Alternative (borrowed view) | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:98`

|---|---|---| - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:99`

| Allocation | Per-request HashMap + Strings | Zero | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:100`

| Lifetime | 'static (owned) | Tied to request buffer | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:101`

| Flexibility | Handler can store params | Params must not outlive request | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:102`

| API complexity | Simple | Moderate (lifetimes) | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:103`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:105`

**Combine** — offer both. Owned `HashMap` for handlers that need storage; borrowed `Params<'req>` for read-only access. Follow Xitca's zero-copy pattern. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:107`

### Alternative design 4: Pre-compressed WebSocket messages - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:111`

**Source findings:** Cross-framework insight 5 (uWebSockets)
**Reference:** uWebSockets `PreparedMessage` - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:113`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:116`

Aether allocates `max_message_bytes + max_frame_bytes + 16KiB` per WebSocket session. No pre-compression observed. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:118`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:120`

Pre-compress WebSocket messages once, reuse for broadcast: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:122`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:139`

**Adopt** for broadcast scenarios only. Additive — existing path unchanged. Lower CPU for broadcast, higher memory. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:141`

### Alternative design 5: tower poll_ready backpressure (replace Mutex scheduler) - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:145`

**Source findings:** CONC-002 (Medium), CONC-001 (Medium)
**Reference:** Tower `Service::poll_ready` - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:147`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:150`

`Mutex<SchedulerEngine>` — single lock for all admission, release, re-price, metrics. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:152`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:154`

Tower `poll_ready` per-service: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:156`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:176`

**Adopt** in a future major version. Provides per-service backpressure without global lock. Breaking change — validate with contention benchmarks first. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:178`

### Alternative design 6: Tokio readiness for classify() - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:182`

**Source findings:** NET-001 (Low)
**Reference:** facil.io event loop, uWebSockets libusockets - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:184`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:187`

`classify()` polls socket with `peek()`, sleeps 25ms, retries up to 4 times (max 100ms). - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:189`

### Alternative design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:191`

`TcpStream::readable()` readiness: - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:193`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:208`

**Adopt** — lower classification latency, no wasted sleep. Test on all target platforms. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:210`

### Alternative design 7: Remove runtime/ crate vs complete it - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:214`

**Source findings:** ARCH-002 (Medium) - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:216`

### Current design - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:218`

`runtime/` crate exists but `AetherServer` uses Tokio directly. Appears to be a legacy prototype. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:220`

### Alternative A: Remove runtime/ crate - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:222`

- Delete `runtime/` crate - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:224`

- `AetherServer` continues using Tokio directly - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:225`

- Cleaner, no confusion - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:226`

### Alternative B: Complete runtime/ crate - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:228`

- Finish `runtime/` abstraction over Tokio - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:230`

- Migrate `AetherServer` to use `runtime::TcpListener`, `runtime::signal`, etc. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:231`

- Single runtime abstraction point - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:232`

### Recommendation - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:234`

**Adopt A (remove)** if `runtime::` is unused anywhere — grep to confirm. Otherwise **adopt B** (complete and migrate). Document the decision. - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:236`

### Summary: adoption matrix - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:240`

| Alternative | Source findings | Decision | Breaking? | Effort | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:242`

|---|---|---|---|---| - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:243`

| tower Service middleware | DX-003 | Adopt (future major) | Yes | Medium | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:244`

| Worker-local state | CONC-003 | Adopt (additive) | No | High | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:245`

| Zero-copy param view | PERF-004 | Combine (additive) | No | Medium | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:246`

| Pre-compressed WS messages | Cross-insight 5 | Adopt (broadcast only) | No | Medium | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:247`

| tower poll_ready backpressure | CONC-002 | Adopt (future major) | Yes | Medium | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:248`

| Tokio readiness classify | NET-001 | Adopt | No | Medium | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:249`

| Remove runtime/ crate | ARCH-002 | Adopt A or B | No | Low | - `framework/docs/engineering-research/hamza-recommendations-alternative-designs.md:250`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-recommendations-alternative-designs — Alternative Designs | 1 | 4 |
| Alternative design 1: tower Service middleware (replace Arc<dyn Fn>) | 8 | 2 |
| Current design | 13 | 1 |
| Alternative design | 17 | 1 |
| Trade-offs | 25 | 0 |
| Recommendation | 35 | 1 |
| Alternative design 2: Worker-local state (factory per worker) | 41 | 2 |
| Current design | 46 | 1 |
| Alternative design | 50 | 1 |
| Trade-offs | 60 | 0 |
| Recommendation | 69 | 1 |
| Alternative design 3: Zero-copy param view | 75 | 2 |
| Current design | 80 | 1 |
| Alternative design | 84 | 1 |
| Trade-offs | 96 | 6 |
| Recommendation | 105 | 1 |
| Alternative design 4: Pre-compressed WebSocket messages | 111 | 2 |
| Current design | 116 | 1 |
| Alternative design | 120 | 1 |
| Trade-offs | 131 | 0 |
| Recommendation | 139 | 1 |
| Alternative design 5: tower poll_ready backpressure (replace Mutex scheduler) | 145 | 2 |
| Current design | 150 | 1 |
| Alternative design | 154 | 1 |
| Trade-offs | 167 | 0 |
| Recommendation | 176 | 1 |
| Alternative design 6: Tokio readiness for classify() | 182 | 2 |
| Current design | 187 | 1 |
| Alternative design | 191 | 1 |
| Trade-offs | 199 | 0 |
| Recommendation | 208 | 1 |
| Alternative design 7: Remove runtime/ crate vs complete it | 214 | 1 |
| Current design | 218 | 1 |
| Alternative A: Remove runtime/ crate | 222 | 3 |
| Alternative B: Complete runtime/ crate | 228 | 3 |
| Recommendation | 234 | 1 |
| Summary: adoption matrix | 240 | 9 |

per-file cap: 577 quoted decision lines

