# Rust Framework Comparative Study (Aether-focused)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md`
- role: framework-docs / kind: markdown / status: live
- size: 12.2 KiB, 135 line(s), sha256 `3f35cbd4da59`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research notes (no code changes applied from this study) Scope: Rust web frameworks selected by owner (Axum, Actix Web, ntex, Xitca-web, Rocket) compared against Aether source. C/C++ references are phase 2. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:3`

## Headings

- # Rust Framework Comparative Study (Aether-focused)
- ## Method (required)
- ## Sources read (local)
- ## Aether baseline (what Aether already does)
- ## Comparative findings (Rust)
- ### 1. Axum
- ### 2. Actix Web
- ### 3. ntex
- ### 4. Xitca-web
- ### 5. Rocket
- ## Aether opportunities (evidence-ranked)
- ## What not to do
- ## Next study step

## Key lines (verbatim)

- [decision] Aether already matches the important extractor split and clone contract for extensions. This is good; do not regress to Actix-style single extractor trait. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:54`
- [decision] **Action:** adopt/adapt Axum principles only where Aether has a concrete gap (Allow duplicate avoidance, avoid avoidable clones). Do not copy tower/hyper architecture into Aether core. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:58`
- [decision] **Action:** reject copying Rocket internals. Adapt only DX lessons (clear errors, explicit lifecycle hooks/docs) where they do not add hot-path cost. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:112`
- [decision] Do not copy Rocket macro/fairing architecture. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:128`

## Decision coverage (verbatim)

### Rust Framework Comparative Study (Aether-focused) - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:1`

Date: 2026-12-19
Status: research notes (no code changes applied from this study)
Scope: Rust web frameworks selected by owner (Axum, Actix Web, ntex, Xitca-web, Rocket) compared against Aether source. C/C++ references are phase 2. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:3`

## Method (required) - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:7`

For every component studied: - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:9`

1. Read Aether implementation first (actual file/line behavior). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:11`

2. Read the same component in the other framework (same axis: transport/runtime, parsing, routing, dispatch/extractors, response, middleware, lifecycle). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:12`

3. Compare by mechanism, not reputation: copies/allocations, ownership, state transitions, failure modes, safety boundaries, complexity. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:13`

4. Explain why the other design is stronger or weaker *for that axis*. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:14`

5. Return to Aether: is Aether actually weaker here? does it matter for Aether's workload/identity? would a change break correctness/API? - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:15`

6. Decision: adopt / adapt / redesign / reject. Only MVP-apply after control-vs-variant measurement. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:16`

No superiority claims without reproducible evidence. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:18`

### Sources read (local) - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:20`

- Aether: `framework/aether/src/serve.rs`, `app.rs`, `extract.rs`, `handler.rs`, `transport.rs`; `framework/http/src/parser.rs`, `response.rs`; `framework/router/src/trie.rs`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:22`

- Axum 0.8.9 / axum-core 0.5.6: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\...`, `...\axum-core-0.5.6\src\...` (serve, routing/path_router/method_routing/route, handler/mod/service, extract, middleware, response/into_response, ext_traits/request). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:23`

- Actix Web 4.17.0 / actix-http 3.19.0: `...\actix-web-4.17.0\src\handler.rs`, `extract.rs`, `service.rs`, `app_service.rs`; `...\actix-http-3.19.0\src\h1\dispatcher.rs`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:24`

- ntex (clone): `C:\tmp\ntex-src\ntex\src\web\handler.rs`, `ntex\src\http\h1\dispatcher.rs`, `ntex-router\src\router.rs`, `ntex-server\src\server.rs`, `ntex-server\src\manager.rs`, `ntex-http\src\body.rs`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:25`

- Xitca-web (clone): `C:\tmp\xitca-src\http\src\service.rs`, `http\src\h1\dispatcher.rs`, `router\src\lib.rs`, `http\src\http.rs`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:26`

- Rocket (clone): `C:\tmp\rocket-src\core\lib\src\lib.rs`, `route/handler.rs`, `fairing/mod.rs`, `router/mod.rs`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:27`

### 1. Axum - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:45`

**Why strong (mechanism):** - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:47`

- Composable runtime boundary: hyper auto conn + tower `Service` means ecosystem middleware/layers are reusable (`axum/src/serve/mod.rs`, tower `Layer` usage across routing/handler). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:48`

- Extractor safety boundary: body-consuming extractor is last (`FromRequest`), others borrow parts (`FromRequestParts`) (`axum-core/src/extract/mod.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:49`

- Low-copy extraction plumbing: `extract_parts_with_state` uses `mem::take` (`axum-core/src/ext_traits/request.rs:289-314`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:50`

- Response post-processing is conservative: set Allow only if missing; set Content-Length only for exact size hint; clear body for HEAD/successful CONNECT (`axum/src/routing/route.rs:163-208`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:51`

**Aether comparison:** - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:53`

- Aether already matches the important extractor split and clone contract for extensions. This is good; do not regress to Actix-style single extractor trait. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:54`

- Aether deliberately differs on transport (owns classify) and routing implementation (custom RadixRouter, not matchit). Difference is identity/ownership tradeoff, not automatic weakness. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:55`

- Aether has a similar "writer owns framing" rule in response writer; keep it. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:56`

**Action:** adopt/adapt Axum principles only where Aether has a concrete gap (Allow duplicate avoidance, avoid avoidable clones). Do not copy tower/hyper architecture into Aether core. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:58`

### 2. Actix Web - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:60`

- Mature HTTP/1 dispatcher state machine: explicit flags (`STARTED/KEEP_ALIVE/SHUTDOWN/READ_DISCONNECT/WRITE_DISCONNECT/LINGER/DRAINING`), timer states, payload sender, pipelined queue, drain-vs-linger behavior (`actix-http/src/h1/dispatcher.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:63`

- Mature service composition and app initialization (`app_service.rs`, `service.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:64`

- Handler extraction is ergonomic but single-trait tuple extraction (`FromRequest` for all args; `handler.rs` clones handler per request and extracts tuple). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:65`

- Aether is weaker in lifecycle explicitness/documentation compared to Actix dispatcher (Actix names more states). Aether is not obviously weaker in correctness for covered cases; it has targeted fixes (shed, drain, smuggling guards) but less formalized state matrix. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:68`

- Aether is stronger/cleaner than Actix for extractor body-safety model because it separates parts/body (Axum-like) rather than all-args `FromRequest`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:69`

- Actix clones handler per request (`handler.rs`); Aether also clones handler (`serve.rs:961`) but can avoid this safely because `HandlerEntry::run` only needs `&self`. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:70`

**Action:** adapt Actix lifecycle discipline as an audit checklist/state-matrix for Aether; reject copying Actix dispatcher/service stack. Consider safe Aether-only clone removal. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:72`

### 3. ntex - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:74`

- Handler wrapper stores type-erased handler and fills inline future slot (`InlineFuture`, `SLOT_WORDS=32`) with `fut.set_with(...)`, reducing per-request boxing when future fits (`ntex/src/web/handler.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:77`

- Request is split before async block so dead request state is not retained across await states (commented in handler wrapper). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:78`

- Server has explicit control plane: `ServerShared` atomic status + event + metrics; manager handles worker updates/balancing (`ntex-server/src/server.rs`, `manager.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:79`

- Router is tree/resource based with `recognize` and registration-order semantics (`ntex-router/src/router.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:80`

- Aether avoids boxed future for sync handlers (`handler.rs` says sync route is not erased into boxed future at registration) — good. But async dispatch still constructs futures normally; ntex inline-slot optimization is more specialized. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:83`

- Aether has no equivalent lightweight server status/metrics control-plane object in serve path; observability is less explicit. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:84`

- Aether router has richer built-in method/405 semantics than a simple "first match wins" description, but algorithmic complexity is declared O(segments x siblings). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:85`

**Action:** reject direct inline-future transplant for now (complex/risky). Adapt idea as future experiment only with profiling. Consider low-risk metrics/status counters pattern. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:87`

### 4. Xitca-web - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:89`

- Explicit low-level HTTP/service composition and const-generic limits (`HEADER_LIMIT`, `READ_BUF_LIMIT`, `WRITE_BUF_LIMIT`) in service type (`xitca-http/src/service.rs`), reducing runtime config surface in hot path. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:92`

- H1 dispatcher uses explicit shared IO/timer/context/buffer lifecycle (`xitca-http/src/h1/dispatcher.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:93`

- Router is dedicated radix crate with explicit conflict rules (`xitca-router/src/lib.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:94`

- Aether already shares the key zero-copy direction: borrowed request view and zero-copy body slice (MVP10). This is aligned. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:97`

- Aether uses runtime config (`AetherConfig`) not const-generic config. Runtime config is more ergonomic/flexible; const generics would be a breaking API/design shift. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:98`

- Aether router is custom and uncompressed by design; Xitca/matchit style routers suggest possible lookup-shape improvements, but Aether has method-bitmask/405 behavior integrated. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:99`

**Action:** keep Aether runtime-config ergonomics; borrow Xitca's "buffer ownership is explicit" discipline (already present). Router compression only as profile-driven redesign. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:101`

### 5. Rocket - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:103`

- Developer experience: macro-based routes/guards, clear lifecycle fairings (`ignite/liftoff/request/response/shutdown`), typed handler outcome model (`core/lib/src/fairing/mod.rs`, `route/handler.rs`). - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:106`

- Rocket is not a hot-path reference for Aether's performance goals. Its handler/fairing abstractions prioritize DX and extensibility. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:109`

- Aether's identity is explicit runtime/router/HTTP control with low-overhead handlers; importing Rocket macro/fairing model would be high-cost and identity-breaking. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:110`

**Action:** reject copying Rocket internals. Adapt only DX lessons (clear errors, explicit lifecycle hooks/docs) where they do not add hot-path cost. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:112`

### Aether opportunities (evidence-ranked) - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:114`

| ID | Aether evidence | External reference | Why stronger mechanism | Risk | Decision | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:116`

|---|---|---|---|---|---| - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:117`

| C1 | `aether/src/serve.rs:961` clones `HandlerEntry`; `handler.rs:55-60` takes `self` | Actix clones handler too; Axum avoids unnecessary owned call patterns in some paths | Removing clone avoids refcount bumps and clarifies ownership; no semantic need for owned handler | Low | Adapt (MVP candidate, measure no regression) | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:118`

| C2 | `router/src/trie.rs:428,499` clones params then returns | Axum/other routers avoid extra copies; Aether can `mem::take` after restamp | Removes stack memcpy on match path (small) | Low | Adapt (MVP candidate) | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:119`

| C3 | `serve.rs:327` clones request id string; `app.rs:73-99` allocates id string | Xitca/Axum style favors avoiding avoidable per-request copies | One fewer allocation/copy per request on normal path | Medium (behavior contract) | Blocked by `tests/tests/user_middleware.rs:139-153` (middleware mutates `request_id`); redesign needed before MVP | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:120`

| C4 | `serve.rs:522,600,680,891` always adds Allow | Axum route sets Allow only if absent (`route.rs`) | Prevents duplicate/overridden Allow semantics | Low | Adapt (defensive consistency) | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:121`

| C5 | `extract.rs` Query builds `HashMap<String,String>` and decodes into map | Axum uses serde_urlencoded deserializer over query | Can avoid intermediate HashMap/String map for some targets | Medium (deps/behavior parity) | Defer; needs MVP | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:122`

| C6 | No lightweight request counters in serve hot path; ntex has explicit server metrics/status | ntex `ServerShared` atomic status/metrics | Better observability for perf/debug | Low | Adapt as opt-in counters | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:123`

| C7 | Router declared O(segments x siblings), uncompressed (`trie.rs:1-8`) | Xitca/matchit compressed radix/tree model | Better asymptotic lookup for large route sets | High | Defer/profile-driven redesign | - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:124`

### What not to do - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:126`

- Do not copy Rocket macro/fairing architecture. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:128`

- Do not replace Aether extractor split with Actix-style single FromRequest model. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:129`

- Do not rewrite router/transport around Xitca/Actix internals without measured bottleneck. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:130`

- Do not apply C3 by making `request_id` immutable without redesigning the mutable-request-id contract. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:131`

### Next study step - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:133`

Phase 2 (per owner plan): C/C++ references (Drogon, Cinatra, Oat++, uWebSockets, facil.io) + Hyper/Tokio/Tower infrastructure notes, using the same method: read Aether component first, read other implementation, explain mechanism, then decide adapt/redesign/reject. - `framework/docs/FRAMEWORK_COMPARATIVE_STUDY_RUST.md:135`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Rust Framework Comparative Study (Aether-focused) | 1 | 3 |
| Method (required) | 7 | 8 |
| Sources read (local) | 20 | 6 |
| Aether baseline (what Aether already does) | 29 | 0 |
| Comparative findings (Rust) | 43 | 0 |
| 1. Axum | 45 | 10 |
| 2. Actix Web | 60 | 7 |
| 3. ntex | 74 | 8 |
| 4. Xitca-web | 89 | 7 |
| 5. Rocket | 103 | 4 |
| Aether opportunities (evidence-ranked) | 114 | 9 |
| What not to do | 126 | 4 |
| Next study step | 133 | 1 |

per-file cap: 577 quoted decision lines

