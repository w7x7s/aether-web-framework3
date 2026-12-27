# Rocket vs Aether — Axis-by-Axis Study

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read Rocket implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.

Sources (local):
- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/http/src/parser.rs`
- Rocket: `C:\tmp\rocket-src\core\lib\src\route\handler.rs`, `C:\tmp\rocket-src\core\lib\src\request\from_request.rs`, `C:\tmp\rocket-src\core\lib\src\response\response.rs`, `C:\tmp\rocket-src\core\lib\src\fairing\mod.rs`

## Axis 1 — Dispatch

| Aspect | Aether (current) | Rocket (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Dispatch core | Aether dispatch is concrete and in-process: route lookup -> guard/admission checks -> handler run with timeout/panic/disconnect envelope (`aether/src/serve.rs`). | Rocket dispatches to a `Handler` trait object (`async fn handle(&self, req, data) -> Outcome`) returning boxed future (`route/handler.rs`). Route handlers are managed through Rocket's routing/lifecycle. | Rocket's object model is flexible and extensible for dynamic handlers/plugins. Aether's concrete path is simpler and has less indirection on hot path. For Aether perf goal, concrete dispatch is stronger. | **Keep Aether**. | Benchmark/profile (no claim now). |
| Request guards / argument evaluation | Aether extracts typed args via `FromRequestParts`/`FromRequest` in handler wrappers (`extract.rs`, `handler.rs`). | Rocket evaluates request guards left-to-right; `FromRequest` returns `Outcome<Self,(Status,E),Status>` with Success/Error/Forward semantics (`request/from_request.rs`). Forward can route to next match. | Rocket's Forward outcome is powerful for routing fallback/guard composition. Aether currently separates routing and extraction more strictly. Rocket gives richer guard control; Aether gives simpler predictable dispatch. | **Adapt idea selectively** (guard rejection/forward semantics only if API need appears). | API proposal + tests. |
| Lifecycle hooks | Aether middleware + explicit serve/post-process path. | Rocket fairings provide ignite/liftoff/request/response/shutdown callbacks with attach ordering (`fairing/mod.rs`). | Rocket is stronger for global lifecycle ergonomics/observability. Aether is lighter. | **Adapt docs/ergonomics only**; no fairing runtime in hot path. | N/A. |
| Handler cloning/capture | Aether clones `HandlerEntry` handle in dispatch (C1). | Rocket requires `Handler: Cloneable + Send + Sync + 'static` (trait object cloneability) (`route/handler.rs`). | Both need cloneable handlers; cost depends representation. | **Aether C1 still safe**. | tests. |

## Axis 2 — Extractors

| Aspect | Aether (current) | Rocket (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Extractor model | Aether split: parts borrow, last consumes (`extract.rs`). Rejections are HTTP responses. | Rocket `FromRequest` guards return `Outcome` (Success/Error/Forward) and are invoked before handler; errors can be caught via `Option<T>`/`Result<T,E>` patterns (`request/from_request.rs`). | Rocket is stronger in guard composition semantics (Forward/Error distinction). Aether is stronger in explicit body-consumption boundary and simplicity. | **Keep Aether split**; consider optional Forward-like mechanism only as explicit feature. | Design + tests. |
| Type safety/ergonomics | Aether uses typed extractor wrappers (`Path<T>`, `Query<T>`, `Json<T>`, etc.) with serde-based deserialization. | Rocket uses guard/request/data guard traits integrated with codegen/macros and rich built-ins. | Rocket DX is stronger for beginners and macro-driven routes. Aether is less magical and easier to audit. | **Keep Aether identity**. Borrow docs/error clarity. | Docs/examples. |
| Failure behavior | Aether extractor failure short-circuits and returns rejection response. | Rocket guard error can be forwarded/errored; order is left-to-right and short-circuits (`from_request.rs`). | Similar short-circuit. Rocket adds forward path. | **No change now**. | N/A. |

## Axis 3 — Response

| Aspect | Aether (current) | Rocket (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Response construction | Aether constructs `Response` (status/headers/body bytes) and serializes via `write_http1_to` which owns framing (`http/src/response.rs`). | Rocket uses `Response`/builder with header replacement/adjoin/merge/join semantics and body kinds (`response/response.rs`). | Rocket has richer response composition ergonomics. Aether has stronger central framing safety invariant. | **Keep Aether framing authority**; maybe add ergonomic builder helpers later. | API tests. |
| Header semantics | Aether `add_header` pushes; writer normalizes Content-Length/TE behavior. | Rocket builder distinguishes replace vs adjoin and has merge/join semantics (`response.rs`). | Rocket's header API is more explicit about replace/adjoin. Aether is simpler but can duplicate singleton headers. | **Adapt small helper** for insert-if-absent on singleton headers (Allow), keep push for multi-value. | Tests. |
| Body representation | Aether uses bytes + optional stream handle. | Rocket body supports async read/seek/handler patterns (`response.rs` imports AsyncRead/AsyncSeek/IoHandler). | Rocket is flexible for IO-backed bodies. Aether is optimized for bytes/stream handle paths. | **Keep Aether**. | N/A. |

## Axis 4 — Body (request path)

| Aspect | Aether (current) | Rocket (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Body access model | Aether parser materializes body (or stream lane) and extractor consumes `RequestContext` for Json/Form. | Rocket uses data guards/data stream and async IO abstractions for request body/data. | Rocket's data-guard model is flexible for large/streaming uploads. Aether's explicit bytes/stream-lane split is simple and already optimized for framed HTTP/1 zero-copy slice. | **Keep Aether**. | streaming tests. |
| Allocation/copy discipline | Aether avoids header-map clone and uses zero-copy body slice for framed requests (MVP10). | Rocket prioritizes ergonomics; body/data abstractions are general-purpose. | Aether is stronger for hot-path alloc discipline in this specific area. | **Keep**. | alloc probe. |
| Safety/limits | Aether parser/serve enforce limits and smuggling checks. | Rocket has form/data limits and guard outcomes; model differs. | Different systems; Aether's HTTP parser guards are central for wire safety. | **Keep Aether parser limits**. | fuzz/tests. |

## Ranked next actions (Rocket-informed)

1. **Keep Aether non-macro, explicit dispatch/extractor/response architecture** (identity + perf).
2. **Borrow DX selectively**: clearer extractor error messages/docs; consider optional guard outcome ergonomics later.
3. **MVP-B**: explicit singleton-header insert-if-absent helper (Rocket builder's explicit header semantics reinforce this need).
4. **No change**: do not introduce fairing-style global callback runtime on hot path.

## Evidence gaps / cautions

- Rocket source is large and macro-heavy; this pass focused on core handler/request guard/response/fairing concepts relevant to Aether axes.
- Rocket is primarily a DX/ergonomics reference here, not a hot-path performance model.
- No code changed, no benchmark run.
