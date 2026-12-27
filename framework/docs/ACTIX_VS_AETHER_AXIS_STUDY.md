# Actix Web vs Aether — Axis-by-Axis Study

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read Actix implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.

Sources (local):
- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/http/src/parser.rs`
- Actix: `...\actix-web-4.17.0\src\handler.rs`, `...\actix-web-4.17.0\src\extract.rs`, `...\actix-web-4.17.0\src\service.rs`; `...\actix-http-3.19.0\src\h1\dispatcher.rs`, `...\actix-http-3.19.0\src\body\body_stream.rs`

## Axis 1 — Dispatch

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Handler invocation | `ServiceCore::dispatch` takes `&HandlerEntry`, but clones it: `let handler = handler.clone();` (`aether/src/serve.rs:953-962`). `HandlerEntry::run(self, ctx)` consumes entry and internally matches Arc-backed Sync/Async (`aether/src/handler.rs:55-60`). | `handler_service` clones handler per request: `let handler = handler.clone();` then extracts args and calls `handler.call(data).await` (`actix-web/src/handler.rs:129-150`). | Both clone handler refs. Aether clone is avoidable because `run` only needs `&self` and handlers are Arc-backed; removing clone removes refcount bumps and clarifies ownership. Not a big perf win, but clean. | **Adapt (small, safe)**. Change `HandlerEntry::run(&self, ...)` and remove clone in dispatch. | Unit/integration tests unchanged; optional microbench/alloc count on hot loop; confirm no semantic change. |
| Request identity plumbing | Serve copies request id string once (`req_id_str = parts.request_id.clone()`, `serve.rs:327`) because original moves into `RequestContext` and response also needs id. | Actix request identity is not this same per-request string-clone pattern in handler service; request is `HttpRequest`/`ServiceRequest` pipeline object. | Aether's clone is an explicit allocation/copy cost per request. It exists because of dual ownership (context + response/log). | **Blocked as-is**. Cannot make `request_id` immutable/shared without redesign because middleware can mutate `RequestContext.request_id` (`tests/tests/user_middleware.rs` expects mutation). | Before any change: add/keep contract test; prototype redesign that preserves mutability but avoids extra clone on normal path; measure allocs/req. |
| Dispatch safety envelope | Dispatch wraps admission, extension charge, security nonce, request-local scope, panic catch (`poll_catching_unwind`), timeout/disconnect handling (`serve.rs:963+`). | Actix handler service awaits extractor then handler then converts to response; error becomes `HttpResponse::from_error` (`handler.rs:139-148`). Pipeline/middleware handle broader concerns. | Aether puts explicit safety envelope close to handler execution (panic containment, timeout, disconnect). Actix relies more on service stack composition. Aether's is easier to audit for "handler cannot crash connection loop". | **Keep Aether model**. | Existing panic/timeout/disconnect tests; fuzz/e2e regression suite. |
| Route miss/method handling | Router gives `MethodNotAllowed { allowed_bitmask }`; serve builds 405 with Allow (`serve.rs` branches around 880-900). | Actix routing is service/resource based; method handling differs by resource/router stack. | Aether has direct method-bitmask to Allow path, which is simple and testable. | **Keep**, but harmonize "insert only if absent" semantics where relevant. | Header tests for 405/OPTIONS/CORS. |

## Axis 2 — Extractors

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Extraction contract | Split traits: `FromRequestParts` borrows `&RequestContext`; `FromRequest` consumes `RequestContext`; last arg may consume (`extract.rs:44-55`, impls at 476-628). | Single trait: `FromRequest` takes `(&HttpRequest, &mut Payload)` and returns future (`actix-web/src/extract.rs:74-120`). Tuple extractor polls all tuple members (`tuple_from_req` macro around 300+). | Aether/Axum split makes body-consumption boundary explicit (only last arg consumes). Actix is flexible but easier to misuse when multiple extractors touch payload; Actix docs warn payload can only be consumed by one extractor. Aether's type shape enforces more. | **Keep Aether contract**. | Compile-time tests/examples; existing extractor tests. |
| Body/parts separation | Parts extractors (`Path/Query/State/Extension`) borrow; body extractors (`Json/Form`) consume; `RequestContext` itself is `FromRequest` (`extract.rs:476-628`). | Same trait family for both; extractor decides how it uses payload. | Aether's separation gives stronger local reasoning and less accidental payload double-read. | **Keep**. | No change. |
| Option/Result ergonomics | No built-in `Option<T>`/`Result<T>` extractor shown in this file (can be added). | Actix provides `Option<T>` (returns None on extractor error, logs debug) and `Result<T>` pass-through semantics (`extract.rs:150-260`). | Actix has convenient ergonomics for optional extraction. Useful DX, but can hide errors if overused. | **Adapt selectively**. Consider `Option<T>`/`Result<T>` only with clear docs/tests. | New extractor tests: malformed input -> None/Err as documented. |
| Handler arg model | Handler impls handwritten for arities; extracts in order, short-circuits on rejection (`handler.rs`). | Handler macro impls for tuple arities; all args extracted as tuple via `FromRequest` (`handler.rs:165-220`). | Similar ergonomics. Aether currently has explicit handwritten impls (auditable). Actix supports larger arity and mature tuple extraction. | **Keep Aether style** unless arity pressure appears. | Compile/test. |

## Axis 3 — Response

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Framing authority | `write_http1_to` is sole framing authority: ignores stored `Content-Length` (except declared stream case), derives/normalizes body framing (`http/src/response.rs:388-420+, 293+`). | Actix response/body uses `MessageBody`/`BodySize` abstractions (`actix-http/src/body/*`, e.g. `BodyStream` sets `BodySize::Stream`); dispatcher/codec handle wire encoding. | Both centralize framing. Aether's single writer function is easy to audit for HTTP/1 smuggling/duplication rules. Actix has richer body abstraction for many body kinds. | **Keep Aether writer authority**. | Existing http_e2e/http2_e2e framing tests. |
| Header insertion | `add_header` always pushes (`response.rs:388-390`), so duplicates are possible by callers. | Axum `set_allow_header` inserts Allow only if absent (from Axum study). Actix has response builder/header APIs. | Unconditional push is simple but can create duplicate semantics for single-valued headers like Allow. | **Adapt narrowly**: add "insert if absent" helper for Allow/security-sensitive singletons; keep `add_header` for multi-value headers like Set-Cookie. | Tests: 405/OPTIONS produce one Allow; Set-Cookie still allows multiple. |
| Body stream model | `Response` carries `body: Bytes` and optional stream handle; writer special-cases stream length (`response.rs` comments around 400-420). | `BodyStream<S>` wraps stream, skips empty chunks, declares `BodySize::Stream` (`actix-http/src/body/body_stream.rs`). | Actix body trait is a clean abstraction boundary. Aether's special case is simpler but less uniform. | **Defer redesign**. Possible future `Body` trait, but high churn. | Only if profiled/needed. |
| Content-Length behavior | Explicitly derived from body, prevents duplicate Content-Length response-splitting vector (response writer comments). | Uses body size abstractions; codec/writer emit framing. | Aether's explicit anti-duplication rule is strong for security. | **Keep**. | Existing malformed-header/response-splitting tests. |

## Axis 4 — Body (request path)

| Aspect | Aether (current) | Actix Web (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Buffered vs streaming | `RequestParts` carries `body: Bytes` and optional `body_stream`; `from_parts` moves into `RequestContext` (`app.rs:571-687`). HTTP/1 can pass framed body as zero-copy slice (`request_block.freeze().slice(range)`, MVP10). | Actix passes `&mut Payload` to extractors; body readers consume payload stream; dispatcher manages payload sender/backpressure (`h1/dispatcher.rs`, `extract.rs`). | Aether's explicit two-mode model is easy to reason about (buffered bytes or stream). Zero-copy buffered path is strong for fixed bodies. Actix is more uniform stream-first. | **Keep Aether two-mode model**. | Existing streaming/body tests; alloc histograms. |
| Zero-copy opportunity | Already taken for framed HTTP/1 body (MVP10): no `Bytes::copy_from_slice(req.body)`. | Actix uses payload/bytes pipeline; optimization depends on body type and codec path. | Aether has concrete measured win (body probe showed 1024-byte bucket count 0 after MVP10). | **Keep and protect**. | Re-run body-probe/microbench when touching body path. |
| Parser/ownership boundary | Parser yields view/slices; serve/app materializes owned parts only where needed. `serve.rs` comment says header multi borrowed before parts move. | Actix uses `HttpRequest`/`RequestHead`/payload objects; app service clones app_data/extensions as needed. | Aether already shows careful ownership to avoid header-map clone. Good discipline. | **Keep discipline; document invariants**. | Code review checklist; perf counters. |
| Backpressure/admission | Admission guard (`aether_scheduler::NewJob::handler(body_mem)`) can reject with 503 + Retry-After (`serve.rs:963-980`). | Actix has server/service limits and dispatcher flow control; different mechanism. | Aether's explicit admission is clear and tunable. Needs real-serve-path evidence for scheduler claims. | **Keep, but evidence-gated**. | compare_arms/load harness with admission counters. |

## Ranked next actions (from this axis study)

1. **MVP-A (safe):** remove handler clone in Aether dispatch (`run(&self)`), no behavior change.
2. **MVP-B (safe):** add Allow-header insert-if-absent helper and use for 405/OPTIONS/CORS; preserve multi-header behavior.
3. **MVP-C (design needed):** remove request-id extra copy without breaking mutable `RequestContext.request_id` contract.
4. **MVP-D (defer):** Query extractor zero-intermediate-map optimization; body trait abstraction; router compression.

## Evidence gaps / cautions

- No new runtime benchmark was run in this study.
- Actix internals are complex; this comparison focuses on handler/extract/response/body axes, not full server internals.
- Any Aether change must pass: tests, no correctness/security regression, and isolated control-vs-variant measurement before claiming improvement.
