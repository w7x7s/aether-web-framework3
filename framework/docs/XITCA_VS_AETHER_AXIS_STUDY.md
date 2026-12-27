# Xitca-web vs Aether — Axis-by-Axis Study

Date: 2026-12-19  
Status: research only (no code changes)  
Method: read Aether implementation first, read Xitca implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject.

Sources (local):
- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs`
- Xitca: `C:\tmp\xitca-src\http\src\service.rs`, `C:\tmp\xitca-src\http\src\h1\dispatcher.rs`, `C:\tmp\xitca-src\http\src\h1\service.rs`, `C:\tmp\xitca-src\http\src\util\service\handler.rs`, `C:\tmp\xitca-src\web\src\context.rs`, `C:\tmp\xitca-src\web\src\body.rs`, `C:\tmp\xitca-src\router\src\lib.rs`

## Axis 1 — Dispatch

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Dispatch model | Aether has concrete `ServiceCore::serve` + `dispatch`; per-request logic is explicit (routing, admission, timeout, panic catch, post-process) (`aether/src/serve.rs`). | Xitca composes typed services. `handler_service` builds a service factory/service where `call(&self, req)` does `FromRequest::from_request(&req).await?`, calls handler, then `res.respond(req)` (`xitca-http/src/util/service/handler.rs:90-115`). | Xitca's generic service composition is highly reusable and zero-cost abstracted; Aether's concrete dispatch is easier to audit and tailor. For Aether's "single framework" goal, concrete dispatch is not weaker; it is clearer. | **Keep Aether concrete dispatch**. | Maintainability/review; no perf claim without benchmark. |
| Handler allocation/clone | Aether clones `HandlerEntry` in dispatch (`serve.rs:961`) but handler storage is Arc-backed enum (`handler.rs`). | Xitca `HandlerService` clones function for service factory (`new(func.clone())`, `handler.rs:55-75`) and service model clones as needed. | Both rely on cheap clones (function/Arc). Aether's clone is removable. | **Adapt Aether C1** (remove unnecessary clone). | Tests. |
| Protocol dispatch | Aether transport classifies and routes to frontend loops (`transport.rs`, app serve path). | Xitca `HttpService` is generic over version/IO/state/service/tls acceptor and const limits; H1 service/dispatcher run with read/write buffers and timers (`http/src/service.rs`, `http/src/h1/dispatcher.rs`). | Xitca separates protocol/service with strong typing and compile-time config. Aether separates frontend by transport classification and dedicated loops. Xitca is more generic; Aether is more explicit per frontend. | **Keep Aether**; borrow only explicitness lessons. | N/A. |
| Connection lifecycle timers | Aether has timeout/shed/watch logic in serve/transport paths. | Xitca keeps `DateTimeService`, keep-alive timer and request-head timeout handling (`service.rs:120-160`, `h1/dispatcher.rs` uses timer). | Xitca centralizes timer primitives in service/dispatcher. Aether has equivalent concerns but spread across layers. | **Adapt as audit/doc** (lifecycle matrix), not rewrite. | Targeted timeout tests. |

## Axis 2 — Extractors

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Extraction trait | Aether: `FromRequestParts` borrows `&RequestContext`; `FromRequest` consumes context (`extract.rs:44-55`). | Xitca: GAT-based `FromRequest<'a, Req>` returns `Type<'b>: FromRequest<'b, Req>` (`handler.rs:118-170`), enabling borrowed extraction with lifetime flexibility. | Xitca's GAT model is stronger for zero-copy borrowed extraction across lifetimes. Aether's concrete context model is simpler and already safe, but usually returns owned/cloned values (`Extension<T>: Clone`). | **Adapt selectively**. Do not rewrite all extractors now; consider GAT-style borrowed extractor only for proven hot borrowed cases. | Prototype benchmark for borrowed vs clone-heavy extractor. |
| Body consumption boundary | Aether enforces last-arg consumes request (`FromRequest`); parts borrow. | Xitca extractor takes `&'a Req` and async extracts; body consumption discipline depends on extractor impl and request type. | Aether's boundary is explicit in API shape. Xitca is flexible but less visibly "last consumes body" in this trait. | **Keep Aether boundary**. | Compile-time API tests. |
| Tuple extraction | Aether handwritten handler/extractor arities. | Xitca macro impls tuple `FromRequest` (`from_req_impl!`) by awaiting members sequentially (`handler.rs:140-175`). | Similar; Xitca macro scales. | **Defer**. | N/A. |
| Request context ergonomics | Aether gives `RequestContext` with methods (params/query/body/headers/extensions). | Xitca `WebContext` exposes `reborrow()`, `extract()`, `req()/req_mut()`, `body()`/borrow/get_mut/take_request (`web/src/context.rs:1-140`). | Xitca's reborrow/body-borrow APIs are strong for controlled mutable access without losing ownership. Aether's context is straightforward but less explicit about reborrow patterns. | **Adapt idea** only if needed for complex middleware/extractor composition. | API prototype. |

## Axis 3 — Response

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Response construction | Aether builds `aether_http::Response` and normalizes with one HTTP/1 writer. | Xitca `WebContext` can `into_response`/`as_response` reusing request heap allocation (`context.rs:120-140`). | Xitca's response-from-request reuse is a nice allocation-reuse trick. Aether currently allocates/owns response separately. | **Research/adapt later**. Requires careful ownership/lifetime redesign. | Alloc/profile benchmark. |
| Body model | Aether body is `Bytes` + optional stream handle; writer special-cases stream. | Xitca body has rich type graph (`Body`, `ResponseBody`, `StreamBody`, `BoxBody`, `RequestBody`); `downcast_body` tries to avoid boxing when body is already `RequestBody` (`web/src/body.rs:1-45`). | Xitca is stronger at generic body composition and avoiding double-boxing. Aether is simpler. | **Defer**. Keep simple unless generic composition needs arise. | Prototype. |
| Framing/safety | Aether writer is sole framing authority, derives Content-Length, anti-dup logic. | Xitca HTTP layer has service/dispatcher/protocol implementations; body/size handled by protocol stack. | Aether's explicit single-writer invariant is easy to audit for response-splitting. | **Keep Aether**. | Existing security/framing tests. |

## Axis 4 — Body (request path)

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove |
|---|---|---|---|---|---|
| Buffered/zero-copy body | Aether: zero-copy framed body slice (`request_block.freeze().slice(range)`) for HTTP/1 (MVP10). | Xitca emphasizes borrow/zero-copy and body downcasting; request body can be boxed only when needed (`downcast_body`). | Both pursue avoidable-copy reduction. Aether already applied a concrete zero-copy win for framed body. Xitca's downcast is a good pattern for generic bodies. | **Keep Aether MVP10**. Consider downcast-style optimization if generic body erasure appears. | alloc probe. |
| Buffer/timer config | Aether runtime config (`AetherConfig`) dynamic. | Xitca service uses const generics for header/read/write limits (`HttpService<..., HEADER_LIMIT, READ_BUF_LIMIT, WRITE_BUF_LIMIT>`) and central keep-alive timer (`http/src/service.rs:90-160`). | Xitca's const limits can remove runtime checks/config indirection in hot paths and specialize code. Aether's runtime config is more flexible/ergonomic. | **Reject const-generic rewrite now** (API break). Maybe optional fixed-profile build later. | Build/API design study. |
| Request body ownership | Aether request context owns `Bytes` or stream handle. | Xitca `WebContext` borrows `RefCell<B>` body and can `take_request()`/borrow mut (`context.rs`). | Xitca gives fine-grained borrow control; useful in generic middleware stacks. Aether is simpler with owned context. | **Keep Aether**. | N/A. |

## Ranked next actions (Xitca-informed)

1. **Keep** Aether's zero-copy body slice (MVP10) and explicit framing writer.
2. **MVP-A (safe):** remove handler clone in Aether dispatch.
3. **MVP-C design:** request-id copy removal without breaking mutable-id contract.
4. **Research (defer):** borrowed-extractor GAT model for hot zero-copy cases; response/request allocation reuse; body downcast optimization if generic body layers added.
5. **Reject now:** const-generic config rewrite of Aether public API.

## Evidence gaps / cautions

- Xitca has many crates/features (`http`, `web`, `io-uring`, etc.); study sampled core HTTP/web/router paths relevant to Aether.
- No benchmark or code change performed.
- Borrowing Xitca's generic patterns must not break Aether's simpler public API or correctness contracts.
