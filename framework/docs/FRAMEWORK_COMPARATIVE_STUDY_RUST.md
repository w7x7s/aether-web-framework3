# Rust Framework Comparative Study (Aether-focused)

Date: 2026-12-19  
Status: research notes (no code changes applied from this study)  
Scope: Rust web frameworks selected by owner (Axum, Actix Web, ntex, Xitca-web, Rocket) compared against Aether source. C/C++ references are phase 2.

## Method (required)

For every component studied:

1. Read Aether implementation first (actual file/line behavior).
2. Read the same component in the other framework (same axis: transport/runtime, parsing, routing, dispatch/extractors, response, middleware, lifecycle).
3. Compare by mechanism, not reputation: copies/allocations, ownership, state transitions, failure modes, safety boundaries, complexity.
4. Explain why the other design is stronger or weaker *for that axis*.
5. Return to Aether: is Aether actually weaker here? does it matter for Aether's workload/identity? would a change break correctness/API?
6. Decision: adopt / adapt / redesign / reject. Only MVP-apply after control-vs-variant measurement.

No superiority claims without reproducible evidence.

## Sources read (local)

- Aether: `framework/aether/src/serve.rs`, `app.rs`, `extract.rs`, `handler.rs`, `transport.rs`; `framework/http/src/parser.rs`, `response.rs`; `framework/router/src/trie.rs`.
- Axum 0.8.9 / axum-core 0.5.6: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\...`, `...\axum-core-0.5.6\src\...` (serve, routing/path_router/method_routing/route, handler/mod/service, extract, middleware, response/into_response, ext_traits/request).
- Actix Web 4.17.0 / actix-http 3.19.0: `...\actix-web-4.17.0\src\handler.rs`, `extract.rs`, `service.rs`, `app_service.rs`; `...\actix-http-3.19.0\src\h1\dispatcher.rs`.
- ntex (clone): `C:\tmp\ntex-src\ntex\src\web\handler.rs`, `ntex\src\http\h1\dispatcher.rs`, `ntex-router\src\router.rs`, `ntex-server\src\server.rs`, `ntex-server\src\manager.rs`, `ntex-http\src\body.rs`.
- Xitca-web (clone): `C:\tmp\xitca-src\http\src\service.rs`, `http\src\h1\dispatcher.rs`, `router\src\lib.rs`, `http\src\http.rs`.
- Rocket (clone): `C:\tmp\rocket-src\core\lib\src\lib.rs`, `route/handler.rs`, `fairing/mod.rs`, `router/mod.rs`.

## Aether baseline (what Aether already does)

| Axis | Aether current implementation | Evidence |
|---|---|---|
| Transport/protocol detection | Aether owns preface/peek classify and frontend selection (Http1/Http2/TLS/WS handoff). | `framework/aether/src/transport.rs` (`classify`, `establish`, `Frontend`). |
| HTTP parsing | Borrowed parse view (`RequestView`) with slices into request buffer; request-smuggling guards. | `framework/http/src/parser.rs`. |
| Body handling | HTTP/1 framed body can be served zero-copy as slice of request block (MVP10). | `framework/aether/src/app.rs` (`request_block.freeze().slice(range)`, comment). |
| Routing | Custom `RadixRouter`; static before param before catch-all; method bitmask union for 405 Allow; duplicate method+path panics at startup. | `framework/router/src/trie.rs:1-8,321-459`. |
| Dispatch | `ServiceCore::serve` routes/dispatches/post-processes; handler run wrapped with admission/timeout/disconnect/panic handling. | `framework/aether/src/serve.rs` (`serve`, `dispatch`). |
| Handler model | `HandlerEntry` is `Sync`/`Async` Arc-backed enum; sync handler invoked during poll (no boxed future at registration). | `framework/aether/src/handler.rs:23-67`. |
| Extractors | `FromRequestParts` borrows context; `FromRequest` consumes context; last arg consumes; `Extension<T>` clones (`T: Clone`) by design. | `framework/aether/src/extract.rs:44-90,476-628`. |
| Response | `Response` has `SmallVec` header storage (`ResponseHeaders`); writer is sole framing authority (`Content-Length`/TE rules). | `framework/http/src/response.rs` (`ResponseHeaders`, `add_header`, `write_http1_to`). |
| Request id | `next_request_id(format_id)` returns `(serial, String)`; serial carried for redacted error reporting. | `framework/aether/src/app.rs:73-99,571-575,651-687`. |

## Comparative findings (Rust)

### 1. Axum

**Why strong (mechanism):**
- Composable runtime boundary: hyper auto conn + tower `Service` means ecosystem middleware/layers are reusable (`axum/src/serve/mod.rs`, tower `Layer` usage across routing/handler).
- Extractor safety boundary: body-consuming extractor is last (`FromRequest`), others borrow parts (`FromRequestParts`) (`axum-core/src/extract/mod.rs`).
- Low-copy extraction plumbing: `extract_parts_with_state` uses `mem::take` (`axum-core/src/ext_traits/request.rs:289-314`).
- Response post-processing is conservative: set Allow only if missing; set Content-Length only for exact size hint; clear body for HEAD/successful CONNECT (`axum/src/routing/route.rs:163-208`).

**Aether comparison:**
- Aether already matches the important extractor split and clone contract for extensions. This is good; do not regress to Actix-style single extractor trait.
- Aether deliberately differs on transport (owns classify) and routing implementation (custom RadixRouter, not matchit). Difference is identity/ownership tradeoff, not automatic weakness.
- Aether has a similar "writer owns framing" rule in response writer; keep it.

**Action:** adopt/adapt Axum principles only where Aether has a concrete gap (Allow duplicate avoidance, avoid avoidable clones). Do not copy tower/hyper architecture into Aether core.

### 2. Actix Web

**Why strong (mechanism):**
- Mature HTTP/1 dispatcher state machine: explicit flags (`STARTED/KEEP_ALIVE/SHUTDOWN/READ_DISCONNECT/WRITE_DISCONNECT/LINGER/DRAINING`), timer states, payload sender, pipelined queue, drain-vs-linger behavior (`actix-http/src/h1/dispatcher.rs`).
- Mature service composition and app initialization (`app_service.rs`, `service.rs`).
- Handler extraction is ergonomic but single-trait tuple extraction (`FromRequest` for all args; `handler.rs` clones handler per request and extracts tuple).

**Aether comparison:**
- Aether is weaker in lifecycle explicitness/documentation compared to Actix dispatcher (Actix names more states). Aether is not obviously weaker in correctness for covered cases; it has targeted fixes (shed, drain, smuggling guards) but less formalized state matrix.
- Aether is stronger/cleaner than Actix for extractor body-safety model because it separates parts/body (Axum-like) rather than all-args `FromRequest`.
- Actix clones handler per request (`handler.rs`); Aether also clones handler (`serve.rs:961`) but can avoid this safely because `HandlerEntry::run` only needs `&self`.

**Action:** adapt Actix lifecycle discipline as an audit checklist/state-matrix for Aether; reject copying Actix dispatcher/service stack. Consider safe Aether-only clone removal.

### 3. ntex

**Why strong (mechanism):**
- Handler wrapper stores type-erased handler and fills inline future slot (`InlineFuture`, `SLOT_WORDS=32`) with `fut.set_with(...)`, reducing per-request boxing when future fits (`ntex/src/web/handler.rs`).
- Request is split before async block so dead request state is not retained across await states (commented in handler wrapper).
- Server has explicit control plane: `ServerShared` atomic status + event + metrics; manager handles worker updates/balancing (`ntex-server/src/server.rs`, `manager.rs`).
- Router is tree/resource based with `recognize` and registration-order semantics (`ntex-router/src/router.rs`).

**Aether comparison:**
- Aether avoids boxed future for sync handlers (`handler.rs` says sync route is not erased into boxed future at registration) — good. But async dispatch still constructs futures normally; ntex inline-slot optimization is more specialized.
- Aether has no equivalent lightweight server status/metrics control-plane object in serve path; observability is less explicit.
- Aether router has richer built-in method/405 semantics than a simple "first match wins" description, but algorithmic complexity is declared O(segments x siblings).

**Action:** reject direct inline-future transplant for now (complex/risky). Adapt idea as future experiment only with profiling. Consider low-risk metrics/status counters pattern.

### 4. Xitca-web

**Why strong (mechanism):**
- Explicit low-level HTTP/service composition and const-generic limits (`HEADER_LIMIT`, `READ_BUF_LIMIT`, `WRITE_BUF_LIMIT`) in service type (`xitca-http/src/service.rs`), reducing runtime config surface in hot path.
- H1 dispatcher uses explicit shared IO/timer/context/buffer lifecycle (`xitca-http/src/h1/dispatcher.rs`).
- Router is dedicated radix crate with explicit conflict rules (`xitca-router/src/lib.rs`).

**Aether comparison:**
- Aether already shares the key zero-copy direction: borrowed request view and zero-copy body slice (MVP10). This is aligned.
- Aether uses runtime config (`AetherConfig`) not const-generic config. Runtime config is more ergonomic/flexible; const generics would be a breaking API/design shift.
- Aether router is custom and uncompressed by design; Xitca/matchit style routers suggest possible lookup-shape improvements, but Aether has method-bitmask/405 behavior integrated.

**Action:** keep Aether runtime-config ergonomics; borrow Xitca's "buffer ownership is explicit" discipline (already present). Router compression only as profile-driven redesign.

### 5. Rocket

**Why strong (mechanism):**
- Developer experience: macro-based routes/guards, clear lifecycle fairings (`ignite/liftoff/request/response/shutdown`), typed handler outcome model (`core/lib/src/fairing/mod.rs`, `route/handler.rs`).

**Aether comparison:**
- Rocket is not a hot-path reference for Aether's performance goals. Its handler/fairing abstractions prioritize DX and extensibility.
- Aether's identity is explicit runtime/router/HTTP control with low-overhead handlers; importing Rocket macro/fairing model would be high-cost and identity-breaking.

**Action:** reject copying Rocket internals. Adapt only DX lessons (clear errors, explicit lifecycle hooks/docs) where they do not add hot-path cost.

## Aether opportunities (evidence-ranked)

| ID | Aether evidence | External reference | Why stronger mechanism | Risk | Decision |
|---|---|---|---|---|---|
| C1 | `aether/src/serve.rs:961` clones `HandlerEntry`; `handler.rs:55-60` takes `self` | Actix clones handler too; Axum avoids unnecessary owned call patterns in some paths | Removing clone avoids refcount bumps and clarifies ownership; no semantic need for owned handler | Low | Adapt (MVP candidate, measure no regression) |
| C2 | `router/src/trie.rs:428,499` clones params then returns | Axum/other routers avoid extra copies; Aether can `mem::take` after restamp | Removes stack memcpy on match path (small) | Low | Adapt (MVP candidate) |
| C3 | `serve.rs:327` clones request id string; `app.rs:73-99` allocates id string | Xitca/Axum style favors avoiding avoidable per-request copies | One fewer allocation/copy per request on normal path | Medium (behavior contract) | Blocked by `tests/tests/user_middleware.rs:139-153` (middleware mutates `request_id`); redesign needed before MVP |
| C4 | `serve.rs:522,600,680,891` always adds Allow | Axum route sets Allow only if absent (`route.rs`) | Prevents duplicate/overridden Allow semantics | Low | Adapt (defensive consistency) |
| C5 | `extract.rs` Query builds `HashMap<String,String>` and decodes into map | Axum uses serde_urlencoded deserializer over query | Can avoid intermediate HashMap/String map for some targets | Medium (deps/behavior parity) | Defer; needs MVP |
| C6 | No lightweight request counters in serve hot path; ntex has explicit server metrics/status | ntex `ServerShared` atomic status/metrics | Better observability for perf/debug | Low | Adapt as opt-in counters |
| C7 | Router declared O(segments x siblings), uncompressed (`trie.rs:1-8`) | Xitca/matchit compressed radix/tree model | Better asymptotic lookup for large route sets | High | Defer/profile-driven redesign |

## What not to do

- Do not copy Rocket macro/fairing architecture.
- Do not replace Aether extractor split with Actix-style single FromRequest model.
- Do not rewrite router/transport around Xitca/Actix internals without measured bottleneck.
- Do not apply C3 by making `request_id` immutable without redesigning the mutable-request-id contract.

## Next study step

Phase 2 (per owner plan): C/C++ references (Drogon, Cinatra, Oat++, uWebSockets, facil.io) + Hyper/Tokio/Tower infrastructure notes, using the same method: read Aether component first, read other implementation, explain mechanism, then decide adapt/redesign/reject.
