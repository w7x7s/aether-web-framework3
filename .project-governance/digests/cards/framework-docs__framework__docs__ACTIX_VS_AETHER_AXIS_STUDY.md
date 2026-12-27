# Actix Web vs Aether — Axis-by-Axis Study

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md`
- role: framework-docs / kind: markdown / status: live
- size: 10.8 KiB, 58 line(s), sha256 `5d104b35fd5c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research only (no code changes) Method: read Aether implementation first, read Actix implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:3`

## Headings

- # Actix Web vs Aether — Axis-by-Axis Study
- ## Axis 1 — Dispatch
- ## Axis 2 — Extractors
- ## Axis 3 — Response
- ## Axis 4 — Body (request path)
- ## Ranked next actions (from this axis study)
- ## Evidence gaps / cautions

## Key lines (verbatim)

- [decision] Any Aether change must pass: tests, no correctness/security regression, and isolated control-vs-variant measurement before claiming improvement. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:58`

## Decision coverage (verbatim)

### Actix Web vs Aether — Axis-by-Axis Study - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:1`

Sources (local): - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:7`

- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/http/src/parser.rs` - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:8`

- Actix: `...\actix-web-4.17.0\src\handler.rs`, `...\actix-web-4.17.0\src\extract.rs`, `...\actix-web-4.17.0\src\service.rs`; `...\actix-http-3.19.0\src\h1\dispatcher.rs`, `...\actix-http-3.19.0\src\body\body_stream.rs` - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:9`

### Axis 1 — Dispatch - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:11`

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:13`

|---|---|---|---|---|---| - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:14`

| Handler invocation | `ServiceCore::dispatch` takes `&HandlerEntry`, but clones it: `let handler = handler.clone();` (`aether/src/serve.rs:953-962`). `HandlerEntry::run(self, ctx)` consumes entry and internally matches Arc-backed Sync/Async (`aether/src/handler.rs:55-60`). | `handler_service` clones handler per request: `let handler = handler.clone();` then extracts args and calls `handler.call(data).await` (`actix-web/src/handler.rs:129-150`). | Both clone handler refs. Aether clone is avoidable because `run` only needs `&self` and handlers are Arc-backed; removing clone removes refcount bumps and clarifies ownership. Not a big perf win, but clean. | **Adapt (small, safe)**. Change `HandlerEntry::run(&self, ...)` and remove clone in dispatch. | Unit/integration tests unchanged; optional microbench/alloc count on hot loop; confirm no semantic change. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:15`

| Request identity plumbing | Serve copies request id string once (`req_id_str = parts.request_id.clone()`, `serve.rs:327`) because original moves into `RequestContext` and response also needs id. | Actix request identity is not this same per-request string-clone pattern in handler service; request is `HttpRequest`/`ServiceRequest` pipeline object. | Aether's clone is an explicit allocation/copy cost per request. It exists because of dual ownership (context + response/log). | **Blocked as-is**. Cannot make `request_id` immutable/shared without redesign because middleware can mutate `RequestContext.request_id` (`tests/tests/user_middleware.rs` expects mutation). | Before any change: add/keep contract test; prototype redesign that preserves mutability but avoids extra clone on normal path; measure allocs/req. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:16`

| Dispatch safety envelope | Dispatch wraps admission, extension charge, security nonce, request-local scope, panic catch (`poll_catching_unwind`), timeout/disconnect handling (`serve.rs:963+`). | Actix handler service awaits extractor then handler then converts to response; error becomes `HttpResponse::from_error` (`handler.rs:139-148`). Pipeline/middleware handle broader concerns. | Aether puts explicit safety envelope close to handler execution (panic containment, timeout, disconnect). Actix relies more on service stack composition. Aether's is easier to audit for "handler cannot crash connection loop". | **Keep Aether model**. | Existing panic/timeout/disconnect tests; fuzz/e2e regression suite. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:17`

| Route miss/method handling | Router gives `MethodNotAllowed { allowed_bitmask }`; serve builds 405 with Allow (`serve.rs` branches around 880-900). | Actix routing is service/resource based; method handling differs by resource/router stack. | Aether has direct method-bitmask to Allow path, which is simple and testable. | **Keep**, but harmonize "insert only if absent" semantics where relevant. | Header tests for 405/OPTIONS/CORS. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:18`

### Axis 3 — Response - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:29`

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:31`

|---|---|---|---|---|---| - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:32`

| Framing authority | `write_http1_to` is sole framing authority: ignores stored `Content-Length` (except declared stream case), derives/normalizes body framing (`http/src/response.rs:388-420+, 293+`). | Actix response/body uses `MessageBody`/`BodySize` abstractions (`actix-http/src/body/*`, e.g. `BodyStream` sets `BodySize::Stream`); dispatcher/codec handle wire encoding. | Both centralize framing. Aether's single writer function is easy to audit for HTTP/1 smuggling/duplication rules. Actix has richer body abstraction for many body kinds. | **Keep Aether writer authority**. | Existing http_e2e/http2_e2e framing tests. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:33`

| Header insertion | `add_header` always pushes (`response.rs:388-390`), so duplicates are possible by callers. | Axum `set_allow_header` inserts Allow only if absent (from Axum study). Actix has response builder/header APIs. | Unconditional push is simple but can create duplicate semantics for single-valued headers like Allow. | **Adapt narrowly**: add "insert if absent" helper for Allow/security-sensitive singletons; keep `add_header` for multi-value headers like Set-Cookie. | Tests: 405/OPTIONS produce one Allow; Set-Cookie still allows multiple. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:34`

| Body stream model | `Response` carries `body: Bytes` and optional stream handle; writer special-cases stream length (`response.rs` comments around 400-420). | `BodyStream<S>` wraps stream, skips empty chunks, declares `BodySize::Stream` (`actix-http/src/body/body_stream.rs`). | Actix body trait is a clean abstraction boundary. Aether's special case is simpler but less uniform. | **Defer redesign**. Possible future `Body` trait, but high churn. | Only if profiled/needed. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:35`

| Content-Length behavior | Explicitly derived from body, prevents duplicate Content-Length response-splitting vector (response writer comments). | Uses body size abstractions; codec/writer emit framing. | Aether's explicit anti-duplication rule is strong for security. | **Keep**. | Existing malformed-header/response-splitting tests. | - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:36`

### Ranked next actions (from this axis study) - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:47`

1. **MVP-A (safe):** remove handler clone in Aether dispatch (`run(&self)`), no behavior change. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:49`

2. **MVP-B (safe):** add Allow-header insert-if-absent helper and use for 405/OPTIONS/CORS; preserve multi-header behavior. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:50`

3. **MVP-C (design needed):** remove request-id extra copy without breaking mutable `RequestContext.request_id` contract. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:51`

4. **MVP-D (defer):** Query extractor zero-intermediate-map optimization; body trait abstraction; router compression. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:52`

### Evidence gaps / cautions - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:54`

- No new runtime benchmark was run in this study. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:56`

- Actix internals are complex; this comparison focuses on handler/extract/response/body axes, not full server internals. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:57`

- Any Aether change must pass: tests, no correctness/security regression, and isolated control-vs-variant measurement before claiming improvement. - `framework/docs/ACTIX_VS_AETHER_AXIS_STUDY.md:58`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Actix Web vs Aether — Axis-by-Axis Study | 1 | 3 |
| Axis 1 — Dispatch | 11 | 6 |
| Axis 2 — Extractors | 20 | 0 |
| Axis 3 — Response | 29 | 6 |
| Axis 4 — Body (request path) | 38 | 0 |
| Ranked next actions (from this axis study) | 47 | 4 |
| Evidence gaps / cautions | 54 | 3 |

per-file cap: 577 quoted decision lines

