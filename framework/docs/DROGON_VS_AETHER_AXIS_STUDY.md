# Drogon (C++) vs Aether — Axis-by-Axis Study

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read Drogon implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.

Sources (local):
- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs`
- Drogon: `C:\tmp\drogon-src\lib\src\HttpServer.cc`, `HttpRequestImpl.h`, `HttpControllersRouter.cc`, `HttpResponseImpl.h` (plus public headers in `lib/inc/drogon`)

## Axis 1 — Dispatch

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Event/connection model | Aether runs async Rust tasks over Tokio runtime; `ServiceCore::serve` handles one request head and returns explicit outcome (`aether/src/serve.rs`). | Drogon `HttpServer` is built on trantor `EventLoop`/`TcpServer`; connection callbacks and recv callbacks are registered (`HttpServer.cc` sets connection/recv callbacks, idle connection kickoff). | Drogon leverages mature C++ event-loop server (trantor) with explicit connection lifecycle hooks. Aether leverages Tokio tasks and custom transport classification. Different ecosystems; both explicit. Drogon has less memory-safety guarantee by language. | **No architecture copy**. Keep Aether Rust/Tokio model. | N/A. |
| Request lifecycle counters | Aether has admission guard and request-local scope; no global in-flight atomic shown in this path. | Drogon tracks requests in flight with thread-local shared atomic counter via `PendingHttpRequest`/`requestsInFlight()` (`HttpServer.cc`). | Drogon has cheap in-flight accounting for drain/shutdown decisions. Useful mechanism. | **Adapt idea** (optional atomic in-flight counter) for graceful drain observability. | Add counter + tests under shutdown/load. |
| Routing dispatch prep | Aether router is runtime trie lookup; middleware/wrappers composed at app build. | Drogon router initializes middleware chains and CORS method strings per binder during init (`HttpControllersRouter.cc:init` builds `middlewares_` and `corsMethods_`). | Drogon precomputes route metadata to reduce per-request work. Aether does lookup per request but data structures are prepared. | **Adapt selectively**: precompute Allow/cors strings where safe. | Microbench route+method miss path. |
| Handler safety | Aether catches panics and maps to 500 (`serve.rs` dispatch). | C++ exceptions/errors are handled by framework conventions; no Rust panic containment equivalent. | Aether has stronger memory-safety/panic isolation by language + explicit catch. | **Keep Aether**. | existing tests. |

## Axis 2 — Extractors / request data

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Request object | Aether builds `RequestParts`/`RequestContext` from parsed view; typed extractors decode from context (`extract.rs`). | `HttpRequestImpl` stores mutable parsing/request state (method/version/headers/cookies/query/params/json/cacheFile/stream state etc.) (`HttpRequestImpl.h`). | Drogon keeps rich mutable request object for framework features. Aether keeps narrower request context and typed extractors. Aether's boundary is clearer and less mutable. | **Keep Aether**. | N/A. |
| Extraction model | Typed `FromRequestParts`/`FromRequest` with explicit consume boundary. | Drogon controller handlers receive request/response objects and framework-provided parsed data (controller model), not Rust-style extractor traits. | Aether's extractor traits are composable and compile-time checked for argument shapes. Drogon is ergonomic in C++ controller style but less type-driven extraction composition. | **Keep Aether**. | compile-time tests. |
| Body/stream state | Aether explicit buffered body or `body_stream` lane. | Drogon request impl tracks stream status (`ReqStreamStatus`), stream reader/finish/exception callbacks, and decompression status (`HttpRequestImpl.h`). | Drogon supports rich streaming/upload state machine in request object. Aether is simpler; has streaming route lane but less feature surface. | **Adapt only if needed** for upload/stream features. | feature-specific tests. |

## Axis 3 — Response

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Framing/rendering | Aether `write_http1_to` computes framing and writes buffer; sole authority. | Drogon `HttpResponseImpl` holds version/status/headers/body and manages render cache invalidation when close-connection/version changes (`HttpResponseImpl.h`). | Drogon caches rendered HTTP strings for some cases, which can reduce repeated formatting cost. But cache invalidation adds complexity/risk. Aether currently favors simple, correct write path. | **Research idea only**: response render cache for static/immutable responses, with strict invalidation. | Benchmark before/after on static responses. |
| Connection header control | Aether manages keep-alive/close by version/policy in serve/write path. | Drogon separates explicit `setCloseConnection` (user) from `setCloseConnectionInternal` (framework) (`HttpResponseImpl.h`). | Drogon distinguishes policy source, reducing accidental override semantics. Good mechanism. | **Adapt conceptually** in API/docs/internal flags if needed. | Unit tests for close semantics. |
| Content type/status | Aether response constructors set status/body/headers; writer normalizes. | Drogon stores status/content type string/flag and manages header/body state internally. | Similar; Drogon includes more mutable convenience surface. | **Keep Aether minimal**. | N/A. |

## Axis 4 — Body / memory

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Buffer ownership | Aether uses Rust `Bytes`/`BytesMut` and borrows parser slices; zero-copy framed body (MVP10). | Drogon uses trantor `MsgBuffer`/std strings and internal cache files/stream objects. | Aether has ownership/safety guarantees and explicit Bytes model. Drogon uses mature C++ buffer abstractions but manual correctness burden. | **Keep Aether**. | alloc/fuzz tests. |
| Large body handling | Aether has request body limits and streaming lanes. | Drogon request impl includes `CacheFilePtr` and stream reader/exception state (`HttpRequestImpl.h`), suggesting file-backed/streaming handling paths. | Drogon has practical large-upload mechanisms. Aether may need similar features later, but carefully. | **Defer** feature-level design. | design doc. |
| Work reuse | Aether minimizes per-request allocs (recent MVPs). | Drogon can memoize rendered response (`httpString_` mentioned in invalidation comment) and precompute route metadata. | Memoization can save CPU for repeated static responses but risks stale bytes if invalidation wrong. | **Only with strict tests**. | cache correctness tests + benchmark. |

## Ranked next actions (Drogon-informed)

1. **Keep Aether Rust safety model**; do not copy C++ mutable object architecture.
2. **Consider small observability adaptation**: in-flight request counter / drain state metrics (low risk).
3. **Consider precomputed metadata** for 405/Allow or static route responses (only if measured).
4. **Avoid response render cache for now**; Aether's correctness-first writer is safer.

## Evidence gaps / cautions

- Drogon depends on trantor internals (not fully read here); this pass sampled server/request/router/response files.
- No runtime benchmark or code change performed.
- C++ mechanisms are informative but must be translated to Rust ownership/async model, not copied.
