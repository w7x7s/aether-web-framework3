# ntex / ntex-http (source study, no measurements)

## Sources inspected
- `C:\tmp\ntex-src\ntex\src\web\mod.rs`
- `C:\tmp\ntex-src\ntex-http\src\h1\dispatcher.rs` (not found at expected path in this pass; http dispatcher layout differs)
- `C:\tmp\ntex-src\ntex\src\web\{handler,extract,app_service,service,resource,route}.rs` (selected reads pending deeper pass)

## Architecture (VERIFIED)
- ntex web is modular: app/resource/route/scope/service layers with extractors and responders (`web/mod.rs` exports `App`, `Handler`, `FromRequest`, `Responder`, middleware, server).
- Uses ntex service ecosystem (`ServiceFactory`/service stack style) rather than Tower.
- Supports HTTP/1, HTTP/2, WS, compression, TLS backends (feature-gated).

## Comparison points vs Aether (INFERRED from module shape)
- Similar: handler extraction/response abstraction and middleware layering.
- Different: Aether uses split `FromRequestParts`/`FromRequest` (body-consumption explicit) and owns concrete runtime/scheduler/security model in one workspace; ntex spreads concerns across crates/services.
- Needs deeper evidence: routing internals, dispatch hot path allocs, body handling, HTTP/1 dispatcher state machine.

## Takeaways
- ADAPT (idea): explicit service-factory composition can improve modularity boundaries.
- REJECT (direct): adopting ntex service stack would be invasive for Aether's current explicit serve path.


## Deeper source pass (body model)

### ntex-http body (VERIFIED)
- Source: `C:\tmp\ntex-src\ntex-http\src\body.rs`.
- Defines `BodySize` (`None/Empty/Sized/Stream`) and `MessageBody` trait (`size`, `poll_next_chunk`).
- Provides type-erased `Body` enum (`None/Empty/Bytes/Message(Box<dyn MessageBody>)`) and `ResponseBody<B>` wrapper.
- This separates body-size semantics from concrete body type and supports streaming/boxed bodies.

### Comparison vs Aether
- Aether currently models body as `Bytes` + optional stream handle in `http::Response`/serve path (simpler, less generic).
- ntex model is more extensible for varied body producers; Aether model is easier to reason about and likely cheaper on fixed paths.
- Takeaway: keep Aether simple body model; only introduce trait-erased body abstraction if needed for real extensibility.

## Deeper source pass (pipeline readiness)

- Source: `C:\tmp\ntex-src\ntex-service\src\pipeline.rs`.
- `Pipeline` is an execution container that owns one state value and coordinates readiness, calls and shutdown. Successful readiness is **shared** by all bindings and is not consumed by a call; a subscribed `ReadyNotifier` invalidates it. A pending readiness check is retained by the pipeline even if its caller stops polling, and other callers keep driving it.
- The model is explicitly thread-local: retained checks and their wakers must be polled and finally dropped on the pipeline's thread, and foreign wakes or drops panic.
- Shutdown is advisory: readiness returns `Ok(())` after shutdown starts and calls are still forwarded; callers check `is_shutdown` to stop admitting.
- Comparison: Aether has no readiness phase at all - dispatch calls the handler directly and admission is the opt-in scheduler's job. Adopting `Pipeline` would put a readiness protocol between routing and dispatch and require thread-local discipline that Tokio's work-stealing tasks do not fit. The advisory-shutdown lesson is already reflected in Aether's own shutdown flag.
- Takeaway: keep Aether's direct dispatch; the readiness machinery is a fit for ntex's own runtime, not a portable optimization.
