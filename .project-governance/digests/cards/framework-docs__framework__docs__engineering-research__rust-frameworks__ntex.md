# Sources inspected

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/ntex.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.5 KiB, 43 line(s), sha256 `a72e3f6ee801`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# ntex / ntex-http (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/ntex.md:1`

## Headings

- ## Sources inspected
- ## Architecture (VERIFIED)
- ## Comparison points vs Aether (INFERRED from module shape)
- ## Takeaways
- ## Deeper source pass (body model)
- ### ntex-http body (VERIFIED)
- ### Comparison vs Aether
- ## Deeper source pass (pipeline readiness)

## Key lines (verbatim)

- [decision] The model is explicitly thread-local: retained checks and their wakers must be polled and finally dropped on the pipeline's thread, and foreign wakes or drops panic. - `framework/docs/engineering-research/rust-frameworks/ntex.md:40`
- [decision] Comparison: Aether has no readiness phase at all - dispatch calls the handler directly and admission is the opt-in scheduler's job. Adopting `Pipeline` would put a readiness protocol between routing and dispatch and require thread-local discipline that Tokio's work-stealing tasks do not fit. The advisory-shutdown lesson is already reflected in Aether's own shutdown flag. - `framework/docs/engineering-research/rust-frameworks/ntex.md:42`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/ntex.md:1`

﻿# ntex / ntex-http (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/ntex.md:1`

### Sources inspected - `framework/docs/engineering-research/rust-frameworks/ntex.md:3`

- `C:\tmp\ntex-src\ntex\src\web\mod.rs` - `framework/docs/engineering-research/rust-frameworks/ntex.md:4`

- `C:\tmp\ntex-src\ntex-http\src\h1\dispatcher.rs` (not found at expected path in this pass; http dispatcher layout differs) - `framework/docs/engineering-research/rust-frameworks/ntex.md:5`

- `C:\tmp\ntex-src\ntex\src\web\{handler,extract,app_service,service,resource,route}.rs` (selected reads pending deeper pass) - `framework/docs/engineering-research/rust-frameworks/ntex.md:6`

### Architecture (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/ntex.md:8`

- ntex web is modular: app/resource/route/scope/service layers with extractors and responders (`web/mod.rs` exports `App`, `Handler`, `FromRequest`, `Responder`, middleware, server). - `framework/docs/engineering-research/rust-frameworks/ntex.md:9`

- Uses ntex service ecosystem (`ServiceFactory`/service stack style) rather than Tower. - `framework/docs/engineering-research/rust-frameworks/ntex.md:10`

- Supports HTTP/1, HTTP/2, WS, compression, TLS backends (feature-gated). - `framework/docs/engineering-research/rust-frameworks/ntex.md:11`

### Comparison points vs Aether (INFERRED from module shape) - `framework/docs/engineering-research/rust-frameworks/ntex.md:13`

- Similar: handler extraction/response abstraction and middleware layering. - `framework/docs/engineering-research/rust-frameworks/ntex.md:14`

- Different: Aether uses split `FromRequestParts`/`FromRequest` (body-consumption explicit) and owns concrete runtime/scheduler/security model in one workspace; ntex spreads concerns across crates/services. - `framework/docs/engineering-research/rust-frameworks/ntex.md:15`

- Needs deeper evidence: routing internals, dispatch hot path allocs, body handling, HTTP/1 dispatcher state machine. - `framework/docs/engineering-research/rust-frameworks/ntex.md:16`

### Takeaways - `framework/docs/engineering-research/rust-frameworks/ntex.md:18`

- ADAPT (idea): explicit service-factory composition can improve modularity boundaries. - `framework/docs/engineering-research/rust-frameworks/ntex.md:19`

- REJECT (direct): adopting ntex service stack would be invasive for Aether's current explicit serve path. - `framework/docs/engineering-research/rust-frameworks/ntex.md:20`

### ntex-http body (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/ntex.md:25`

- Source: `C:\tmp\ntex-src\ntex-http\src\body.rs`. - `framework/docs/engineering-research/rust-frameworks/ntex.md:26`

- Defines `BodySize` (`None/Empty/Sized/Stream`) and `MessageBody` trait (`size`, `poll_next_chunk`). - `framework/docs/engineering-research/rust-frameworks/ntex.md:27`

- Provides type-erased `Body` enum (`None/Empty/Bytes/Message(Box<dyn MessageBody>)`) and `ResponseBody<B>` wrapper. - `framework/docs/engineering-research/rust-frameworks/ntex.md:28`

- This separates body-size semantics from concrete body type and supports streaming/boxed bodies. - `framework/docs/engineering-research/rust-frameworks/ntex.md:29`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/ntex.md:31`

- Aether currently models body as `Bytes` + optional stream handle in `http::Response`/serve path (simpler, less generic). - `framework/docs/engineering-research/rust-frameworks/ntex.md:32`

- ntex model is more extensible for varied body producers; Aether model is easier to reason about and likely cheaper on fixed paths. - `framework/docs/engineering-research/rust-frameworks/ntex.md:33`

- Takeaway: keep Aether simple body model; only introduce trait-erased body abstraction if needed for real extensibility. - `framework/docs/engineering-research/rust-frameworks/ntex.md:34`

### Deeper source pass (pipeline readiness) - `framework/docs/engineering-research/rust-frameworks/ntex.md:36`

- Source: `C:\tmp\ntex-src\ntex-service\src\pipeline.rs`. - `framework/docs/engineering-research/rust-frameworks/ntex.md:38`

- `Pipeline` is an execution container that owns one state value and coordinates readiness, calls and shutdown. Successful readiness is **shared** by all bindings and is not consumed by a call; a subscribed `ReadyNotifier` invalidates it. A pending readiness check is retained by the pipeline even if its caller stops polling, and other callers keep driving it. - `framework/docs/engineering-research/rust-frameworks/ntex.md:39`

- The model is explicitly thread-local: retained checks and their wakers must be polled and finally dropped on the pipeline's thread, and foreign wakes or drops panic. - `framework/docs/engineering-research/rust-frameworks/ntex.md:40`

- Shutdown is advisory: readiness returns `Ok(())` after shutdown starts and calls are still forwarded; callers check `is_shutdown` to stop admitting. - `framework/docs/engineering-research/rust-frameworks/ntex.md:41`

- Comparison: Aether has no readiness phase at all - dispatch calls the handler directly and admission is the opt-in scheduler's job. Adopting `Pipeline` would put a readiness protocol between routing and dispatch and require thread-local discipline that Tokio's work-stealing tasks do not fit. The advisory-shutdown lesson is already reflected in Aether's own shutdown flag. - `framework/docs/engineering-research/rust-frameworks/ntex.md:42`

- Takeaway: keep Aether's direct dispatch; the readiness machinery is a fit for ntex's own runtime, not a portable optimization. - `framework/docs/engineering-research/rust-frameworks/ntex.md:43`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Sources inspected | 3 | 3 |
| Architecture (VERIFIED) | 8 | 3 |
| Comparison points vs Aether (INFERRED from module shape) | 13 | 3 |
| Takeaways | 18 | 2 |
| Deeper source pass (body model) | 23 | 0 |
| ntex-http body (VERIFIED) | 25 | 4 |
| Comparison vs Aether | 31 | 3 |
| Deeper source pass (pipeline readiness) | 36 | 6 |

per-file cap: 577 quoted decision lines

