# Drogon (C++) vs Aether — Axis-by-Axis Study

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.7 KiB, 55 line(s), sha256 `bf598c744a47`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research only (no code changes) Method: read Aether implementation first, read Drogon implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:3`

## Headings

- # Drogon (C++) vs Aether — Axis-by-Axis Study
- ## Axis 1 — Dispatch
- ## Axis 2 — Extractors / request data
- ## Axis 3 — Response
- ## Axis 4 — Body / memory
- ## Ranked next actions (Drogon-informed)
- ## Evidence gaps / cautions

## Key lines (verbatim)

- [decision] **Keep Aether Rust safety model**; do not copy C++ mutable object architecture. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:46`
- [decision] C++ mechanisms are informative but must be translated to Rust ownership/async model, not copied. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:55`

## Decision coverage (verbatim)

### Drogon (C++) vs Aether — Axis-by-Axis Study - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:1`

Sources (local): - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:7`

- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs` - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:8`

- Drogon: `C:\tmp\drogon-src\lib\src\HttpServer.cc`, `HttpRequestImpl.h`, `HttpControllersRouter.cc`, `HttpResponseImpl.h` (plus public headers in `lib/inc/drogon`) - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:9`

### Axis 1 — Dispatch - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:11`

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:13`

|---|---|---|---|---|---| - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:14`

| Event/connection model | Aether runs async Rust tasks over Tokio runtime; `ServiceCore::serve` handles one request head and returns explicit outcome (`aether/src/serve.rs`). | Drogon `HttpServer` is built on trantor `EventLoop`/`TcpServer`; connection callbacks and recv callbacks are registered (`HttpServer.cc` sets connection/recv callbacks, idle connection kickoff). | Drogon leverages mature C++ event-loop server (trantor) with explicit connection lifecycle hooks. Aether leverages Tokio tasks and custom transport classification. Different ecosystems; both explicit. Drogon has less memory-safety guarantee by language. | **No architecture copy**. Keep Aether Rust/Tokio model. | N/A. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:15`

| Request lifecycle counters | Aether has admission guard and request-local scope; no global in-flight atomic shown in this path. | Drogon tracks requests in flight with thread-local shared atomic counter via `PendingHttpRequest`/`requestsInFlight()` (`HttpServer.cc`). | Drogon has cheap in-flight accounting for drain/shutdown decisions. Useful mechanism. | **Adapt idea** (optional atomic in-flight counter) for graceful drain observability. | Add counter + tests under shutdown/load. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:16`

| Routing dispatch prep | Aether router is runtime trie lookup; middleware/wrappers composed at app build. | Drogon router initializes middleware chains and CORS method strings per binder during init (`HttpControllersRouter.cc:init` builds `middlewares_` and `corsMethods_`). | Drogon precomputes route metadata to reduce per-request work. Aether does lookup per request but data structures are prepared. | **Adapt selectively**: precompute Allow/cors strings where safe. | Microbench route+method miss path. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:17`

| Handler safety | Aether catches panics and maps to 500 (`serve.rs` dispatch). | C++ exceptions/errors are handled by framework conventions; no Rust panic containment equivalent. | Aether has stronger memory-safety/panic isolation by language + explicit catch. | **Keep Aether**. | existing tests. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:18`

### Axis 2 — Extractors / request data - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:20`

| Aspect | Aether (current) | Drogon (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:22`

|---|---|---|---|---|---| - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:23`

| Request object | Aether builds `RequestParts`/`RequestContext` from parsed view; typed extractors decode from context (`extract.rs`). | `HttpRequestImpl` stores mutable parsing/request state (method/version/headers/cookies/query/params/json/cacheFile/stream state etc.) (`HttpRequestImpl.h`). | Drogon keeps rich mutable request object for framework features. Aether keeps narrower request context and typed extractors. Aether's boundary is clearer and less mutable. | **Keep Aether**. | N/A. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:24`

| Extraction model | Typed `FromRequestParts`/`FromRequest` with explicit consume boundary. | Drogon controller handlers receive request/response objects and framework-provided parsed data (controller model), not Rust-style extractor traits. | Aether's extractor traits are composable and compile-time checked for argument shapes. Drogon is ergonomic in C++ controller style but less type-driven extraction composition. | **Keep Aether**. | compile-time tests. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:25`

| Body/stream state | Aether explicit buffered body or `body_stream` lane. | Drogon request impl tracks stream status (`ReqStreamStatus`), stream reader/finish/exception callbacks, and decompression status (`HttpRequestImpl.h`). | Drogon supports rich streaming/upload state machine in request object. Aether is simpler; has streaming route lane but less feature surface. | **Adapt only if needed** for upload/stream features. | feature-specific tests. | - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:26`

### Ranked next actions (Drogon-informed) - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:44`

1. **Keep Aether Rust safety model**; do not copy C++ mutable object architecture. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:46`

2. **Consider small observability adaptation**: in-flight request counter / drain state metrics (low risk). - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:47`

3. **Consider precomputed metadata** for 405/Allow or static route responses (only if measured). - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:48`

4. **Avoid response render cache for now**; Aether's correctness-first writer is safer. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:49`

### Evidence gaps / cautions - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:51`

- Drogon depends on trantor internals (not fully read here); this pass sampled server/request/router/response files. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:53`

- No runtime benchmark or code change performed. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:54`

- C++ mechanisms are informative but must be translated to Rust ownership/async model, not copied. - `framework/docs/DROGON_VS_AETHER_AXIS_STUDY.md:55`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Drogon (C++) vs Aether — Axis-by-Axis Study | 1 | 3 |
| Axis 1 — Dispatch | 11 | 6 |
| Axis 2 — Extractors / request data | 20 | 5 |
| Axis 3 — Response | 28 | 0 |
| Axis 4 — Body / memory | 36 | 0 |
| Ranked next actions (Drogon-informed) | 44 | 4 |
| Evidence gaps / cautions | 51 | 3 |

per-file cap: 577 quoted decision lines

