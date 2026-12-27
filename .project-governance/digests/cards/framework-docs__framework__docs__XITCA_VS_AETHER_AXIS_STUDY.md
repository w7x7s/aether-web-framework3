# Xitca-web vs Aether — Axis-by-Axis Study

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md`
- role: framework-docs / kind: markdown / status: live
- size: 8.8 KiB, 57 line(s), sha256 `ece4088a26d0`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research only (no code changes) Method: read Aether implementation first, read Xitca implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:3`

## Headings

- # Xitca-web vs Aether — Axis-by-Axis Study
- ## Axis 1 — Dispatch
- ## Axis 2 — Extractors
- ## Axis 3 — Response
- ## Axis 4 — Body (request path)
- ## Ranked next actions (Xitca-informed)
- ## Evidence gaps / cautions

## Key lines (verbatim)

- [decision] Borrowing Xitca's generic patterns must not break Aether's simpler public API or correctness contracts. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:57`

## Decision coverage (verbatim)

### Xitca-web vs Aether — Axis-by-Axis Study - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:1`

Sources (local): - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:7`

- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs` - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:8`

- Xitca: `C:\tmp\xitca-src\http\src\service.rs`, `C:\tmp\xitca-src\http\src\h1\dispatcher.rs`, `C:\tmp\xitca-src\http\src\h1\service.rs`, `C:\tmp\xitca-src\http\src\util\service\handler.rs`, `C:\tmp\xitca-src\web\src\context.rs`, `C:\tmp\xitca-src\web\src\body.rs`, `C:\tmp\xitca-src\router\src\lib.rs` - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:9`

### Axis 2 — Extractors - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:20`

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:22`

|---|---|---|---|---|---| - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:23`

| Extraction trait | Aether: `FromRequestParts` borrows `&RequestContext`; `FromRequest` consumes context (`extract.rs:44-55`). | Xitca: GAT-based `FromRequest<'a, Req>` returns `Type<'b>: FromRequest<'b, Req>` (`handler.rs:118-170`), enabling borrowed extraction with lifetime flexibility. | Xitca's GAT model is stronger for zero-copy borrowed extraction across lifetimes. Aether's concrete context model is simpler and already safe, but usually returns owned/cloned values (`Extension<T>: Clone`). | **Adapt selectively**. Do not rewrite all extractors now; consider GAT-style borrowed extractor only for proven hot borrowed cases. | Prototype benchmark for borrowed vs clone-heavy extractor. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:24`

| Body consumption boundary | Aether enforces last-arg consumes request (`FromRequest`); parts borrow. | Xitca extractor takes `&'a Req` and async extracts; body consumption discipline depends on extractor impl and request type. | Aether's boundary is explicit in API shape. Xitca is flexible but less visibly "last consumes body" in this trait. | **Keep Aether boundary**. | Compile-time API tests. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:25`

| Tuple extraction | Aether handwritten handler/extractor arities. | Xitca macro impls tuple `FromRequest` (`from_req_impl!`) by awaiting members sequentially (`handler.rs:140-175`). | Similar; Xitca macro scales. | **Defer**. | N/A. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:26`

| Request context ergonomics | Aether gives `RequestContext` with methods (params/query/body/headers/extensions). | Xitca `WebContext` exposes `reborrow()`, `extract()`, `req()/req_mut()`, `body()`/borrow/get_mut/take_request (`web/src/context.rs:1-140`). | Xitca's reborrow/body-borrow APIs are strong for controlled mutable access without losing ownership. Aether's context is straightforward but less explicit about reborrow patterns. | **Adapt idea** only if needed for complex middleware/extractor composition. | API prototype. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:27`

### Axis 3 — Response - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:29`

| Aspect | Aether (current) | Xitca (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:31`

|---|---|---|---|---|---| - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:32`

| Response construction | Aether builds `aether_http::Response` and normalizes with one HTTP/1 writer. | Xitca `WebContext` can `into_response`/`as_response` reusing request heap allocation (`context.rs:120-140`). | Xitca's response-from-request reuse is a nice allocation-reuse trick. Aether currently allocates/owns response separately. | **Research/adapt later**. Requires careful ownership/lifetime redesign. | Alloc/profile benchmark. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:33`

| Body model | Aether body is `Bytes` + optional stream handle; writer special-cases stream. | Xitca body has rich type graph (`Body`, `ResponseBody`, `StreamBody`, `BoxBody`, `RequestBody`); `downcast_body` tries to avoid boxing when body is already `RequestBody` (`web/src/body.rs:1-45`). | Xitca is stronger at generic body composition and avoiding double-boxing. Aether is simpler. | **Defer**. Keep simple unless generic composition needs arise. | Prototype. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:34`

| Framing/safety | Aether writer is sole framing authority, derives Content-Length, anti-dup logic. | Xitca HTTP layer has service/dispatcher/protocol implementations; body/size handled by protocol stack. | Aether's explicit single-writer invariant is easy to audit for response-splitting. | **Keep Aether**. | Existing security/framing tests. | - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:35`

### Ranked next actions (Xitca-informed) - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:45`

1. **Keep** Aether's zero-copy body slice (MVP10) and explicit framing writer. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:47`

2. **MVP-A (safe):** remove handler clone in Aether dispatch. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:48`

3. **MVP-C design:** request-id copy removal without breaking mutable-id contract. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:49`

4. **Research (defer):** borrowed-extractor GAT model for hot zero-copy cases; response/request allocation reuse; body downcast optimization if generic body layers added. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:50`

5. **Reject now:** const-generic config rewrite of Aether public API. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:51`

### Evidence gaps / cautions - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:53`

- Xitca has many crates/features (`http`, `web`, `io-uring`, etc.); study sampled core HTTP/web/router paths relevant to Aether. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:55`

- No benchmark or code change performed. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:56`

- Borrowing Xitca's generic patterns must not break Aether's simpler public API or correctness contracts. - `framework/docs/XITCA_VS_AETHER_AXIS_STUDY.md:57`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Xitca-web vs Aether — Axis-by-Axis Study | 1 | 3 |
| Axis 1 — Dispatch | 11 | 0 |
| Axis 2 — Extractors | 20 | 6 |
| Axis 3 — Response | 29 | 5 |
| Axis 4 — Body (request path) | 37 | 0 |
| Ranked next actions (Xitca-informed) | 45 | 5 |
| Evidence gaps / cautions | 53 | 3 |

per-file cap: 577 quoted decision lines

