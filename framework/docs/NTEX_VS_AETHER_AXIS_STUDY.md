# ntex vs Aether — Axis-by-Axis Study

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read ntex implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.

Sources (local):
- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs`
- ntex: `C:\tmp\ntex-src\ntex\src\web\handler.rs`, `C:\tmp\ntex-src\ntex\src\http\h1\dispatcher.rs`, `C:\tmp\ntex-src\ntex-http\src\body.rs`, `C:\tmp\ntex-src\ntex-router\src\router.rs`, `C:\tmp\ntex-src\ntex-server\src\server.rs`

## Axis 1 — Dispatch

| Aspect | Aether (current) | ntex (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Handler dispatch shape | `ServiceCore::dispatch` clones `HandlerEntry` (`serve.rs:961`) then runs it through admission/timeout/panic envelope; `HandlerEntry::run(self, ctx)` is enum match (`handler.rs:55-60`). | Handler is type-erased as `Rc<dyn HandlerFn>`; `call()` fills an inline future slot with `fut.set_with(|| async move { ... })` (`web/handler.rs:100-150`). No per-call handler clone shown; future storage is reused/inline. | ntex avoids per-request future boxing when future fits `InlineFuture` (32 words) and keeps dispatch through a stable handler object. Aether avoids boxing for sync handlers at registration but still clones Arc handle in dispatch and constructs normal async futures. ntex is stronger on allocation/control for small handler futures; Aether is simpler/auditable. | **Adapt idea, not transplant now**. Safe immediate part is Aether C1 (remove handler clone). Inline-future slot is a redesign experiment. | C1: tests + no behavior diff. Inline-slot idea: prototype behind benchmark, compare allocs/CPU. |
| Request-state lifetime during dispatch | Aether builds `RequestContext` from parts and moves it into handler; request id is cloned for response path (`serve.rs:327`). | ntex splits request before async block (`let (req, mut payload, reqst) = req.into_parts();`) so dead `WebRequest` is not kept in every async state (`handler.rs:126-145`). | ntex explicitly minimizes captured state across await points. Aether has some ownership care (borrows header map before move) but still carries full `RequestContext` through handler future. | **Adapt as audit pattern**. Look for dead fields captured across awaits in hot handlers. | Profile future sizes / allocation; inspect async state machine sizes (`-Zprint-type-sizes` in nightly experiment). |
| Connection/request state machine | Aether serve loop manages outcomes (`ClientGone`, response, upgrade/handoff) in framework-specific control flow (`serve.rs`). | ntex HTTP/1 dispatcher is explicit state machine (`State::{CallPublish, CallControl, ReadRequest, ReadPayload, SendPayload, Stop}`) and polls service/control/payload with defined transitions (`http/h1/dispatcher.rs:150-210`). | ntex has clearer formal dispatcher states for HTTP/1 protocol engine. Aether's higher-level serve path is simpler but less explicit as protocol-state machine. | **Adapt discipline**: document Aether HTTP/1 state transitions; do not replace with ntex dispatcher. | State-matrix doc + tests for transition edges (disconnect, timeout, upgrade, drain). |
| Backpressure/control plane | Aether has optional admission guard (503+Retry-After) and scheduler integration. | ntex server has explicit shared status/metrics (`ServerShared` atomic status + event + metrics, `ntex-server/src/server.rs`) and manager command/update flow. | ntex separates operational control plane (status/metrics/worker updates). Aether has scheduler but less explicit server status/metrics surface. | **Adapt low-risk observability** (counters/status) if needed. | Add counters behind feature/config; verify no hot-path regression. |

## Axis 2 — Extractors

| Aspect | Aether (current) | ntex (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Extraction contract | Aether splits `FromRequestParts` (borrow) and `FromRequest` (consume) (`aether/src/extract.rs:44-55`). | ntex web uses `FromRequest<St>` with `(&St, &req, &mut payload)` style in handler wrapper (`handler.rs:133-138`); payload passed mutably. | Aether has stronger compile-time boundary for “last arg consumes request/context”. ntex is flexible but relies on extractor discipline over payload. | **Keep Aether contract**. | Existing compile/run tests. |
| Failure mapping | Aether returns typed rejection `Response` (400/415/500) from extractors. | ntex maps extractor error via `WebResponse::from_err(...)` (`handler.rs:135-138`). | Both centralize extraction errors. Different error surfaces; Aether's direct HTTP response is simple and explicit. | **Keep Aether**. | Extractor failure tests. |
| Handler ergonomics | Aether hand-written impls for up to 4 args. | ntex macro-generates handler tuples and has state-aware `HandlerSt`/plain `Handler` variants (`handler.rs` macros/traits). | ntex supports more arities and state-aware handler variant. Aether is smaller/auditable. | **Defer** unless arity/state pressure appears. | API design proposal + compile tests. |
| State model | Aether uses `State<T>` extractor over shared app state plus scoped state/extensions. | ntex passes `&St` state and supports `HandlerSt` with explicit state arg. | ntex state is explicit in signature; Aether state is extractor-based. Both valid; Aether is more uniform with extractor model. | **Keep Aether model**. | No change. |

## Axis 3 — Response

| Aspect | Aether (current) | ntex (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Body abstraction | Aether `Response` stores `Bytes` body + optional stream handle; HTTP/1 writer owns framing (`http/src/response.rs`). | ntex defines `MessageBody` trait (`size`, `poll_next_chunk`) and `ResponseBody<B>` enum (`Body` or `Other(Body)`) (`ntex-http/src/body.rs:41-150`). | ntex has uniform body trait across concrete/erased bodies and streaming. Aether is simpler but special-cases body/stream. ntex abstraction is stronger for composability; Aether is easier to audit for one HTTP/1 writer. | **Defer**. Consider body trait only if needed for composition/perf. | Prototype trait without changing wire behavior. |
| Framing/sizing | Aether writer derives Content-Length and rejects/normalizes duplicates. | ntex `BodySize` enum (`None/Empty/Sized/Stream`) and body trait drive encoding decisions (`ntex-http/src/body.rs:9-40`). | Both make size explicit. Aether has strict anti-duplication writer rule; ntex has explicit size type. | **Keep Aether framing authority**; maybe borrow `BodySize`-like clarity internally. | Framing tests. |
| Error/body conversion | Aether handlers return `Response`/`IntoResponse` values. | ntex handler wraps result into `WebResponse::new(response, req)` after `respond_to` (`handler.rs:141-144`). | Similar role. ntex carries request/response wrapper types through web stack. | **No change**. | N/A. |

## Axis 4 — Body (request path)

| Aspect | Aether (current) | ntex (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Buffered/streamed request model | Aether has explicit `body: Bytes` and optional `body_stream` in `RequestParts`/`RequestContext`; HTTP/1 can zero-copy slice framed body (MVP10). | ntex passes mutable payload through extraction/dispatcher and uses payload sender/state (`dispatcher.rs` includes payload handling, `pending_payload_error`, `poll_request_payload_inner`). | ntex is stream/payload-first with explicit payload error state. Aether is explicit two-mode and already has zero-copy buffered optimization. | **Keep Aether model**. | Body probe/alloc histograms; streaming tests. |
| Payload error timing | Aether handles body read limits/timeouts in parser/serve path (per existing code paths). | ntex checks payload errors while waiting for control service and stores `pending_payload_error` (`dispatcher.rs:195-205`). | ntex shows careful error handling when control future is pending. Useful discipline for edge cases. | **Adapt as audit checklist** for Aether control paths (upgrade/drain/shutdown). | Targeted tests for payload error during pending control/handler states. |
| Memory/lifetime discipline | Aether avoids cloning header map by borrowing before parts move (`serve.rs:329-338`). | ntex splits request before async block to avoid holding dead request in future states (`handler.rs:126-129`). | Both reduce unnecessary retention/copies with different tactics. ntex's future-state minimization is notable. | **Adapt pattern**: audit async captures in Aether hot paths. | Future-size inspection/microbench. |

## Ranked next actions (ntex-informed)

1. **MVP-A (safe):** remove Aether handler clone in dispatch (`run(&self)`) — compatible with Aether's Arc-backed handler model.
2. **MVP-B (safe):** add Allow insert-if-absent helper for singleton headers.
3. **MVP-C (design):** request-id dedupe without breaking mutable request-id contract.
4. **Research prototype (defer):** inline-handler-future / future-size reduction experiment; only with profiling evidence.
5. **Observability (low risk):** lightweight atomic request/connection counters inspired by ntex server metrics.

## Evidence gaps / cautions

- ntex is a large framework; this study focused on web handler + HTTP/1 dispatcher + body/router/server control-plane files relevant to Aether axes.
- No Aether code changed and no benchmark run.
- Do not import ntex service/runtime architecture wholesale; borrow only mechanisms that fit Aether's simpler identity.
