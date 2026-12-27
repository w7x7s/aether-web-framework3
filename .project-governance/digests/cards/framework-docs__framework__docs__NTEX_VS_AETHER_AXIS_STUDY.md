# ntex vs Aether — Axis-by-Axis Study

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md`
- role: framework-docs / kind: markdown / status: live
- size: 9.6 KiB, 57 line(s), sha256 `c7461de2f1ce`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research only (no code changes) Method: read Aether implementation first, read ntex implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:3`

## Headings

- # ntex vs Aether — Axis-by-Axis Study
- ## Axis 1 — Dispatch
- ## Axis 2 — Extractors
- ## Axis 3 — Response
- ## Axis 4 — Body (request path)
- ## Ranked next actions (ntex-informed)
- ## Evidence gaps / cautions

## Key lines (verbatim)

- [decision] Do not import ntex service/runtime architecture wholesale; borrow only mechanisms that fit Aether's simpler identity. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:57`

## Decision coverage (verbatim)

### ntex vs Aether — Axis-by-Axis Study - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:1`

Sources (local): - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:7`

- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/router/src/trie.rs` - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:8`

- ntex: `C:\tmp\ntex-src\ntex\src\web\handler.rs`, `C:\tmp\ntex-src\ntex\src\http\h1\dispatcher.rs`, `C:\tmp\ntex-src\ntex-http\src\body.rs`, `C:\tmp\ntex-src\ntex-router\src\router.rs`, `C:\tmp\ntex-src\ntex-server\src\server.rs` - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:9`

### Axis 3 — Response - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:29`

| Aspect | Aether (current) | ntex (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:31`

|---|---|---|---|---|---| - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:32`

| Body abstraction | Aether `Response` stores `Bytes` body + optional stream handle; HTTP/1 writer owns framing (`http/src/response.rs`). | ntex defines `MessageBody` trait (`size`, `poll_next_chunk`) and `ResponseBody<B>` enum (`Body` or `Other(Body)`) (`ntex-http/src/body.rs:41-150`). | ntex has uniform body trait across concrete/erased bodies and streaming. Aether is simpler but special-cases body/stream. ntex abstraction is stronger for composability; Aether is easier to audit for one HTTP/1 writer. | **Defer**. Consider body trait only if needed for composition/perf. | Prototype trait without changing wire behavior. | - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:33`

| Framing/sizing | Aether writer derives Content-Length and rejects/normalizes duplicates. | ntex `BodySize` enum (`None/Empty/Sized/Stream`) and body trait drive encoding decisions (`ntex-http/src/body.rs:9-40`). | Both make size explicit. Aether has strict anti-duplication writer rule; ntex has explicit size type. | **Keep Aether framing authority**; maybe borrow `BodySize`-like clarity internally. | Framing tests. | - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:34`

| Error/body conversion | Aether handlers return `Response`/`IntoResponse` values. | ntex handler wraps result into `WebResponse::new(response, req)` after `respond_to` (`handler.rs:141-144`). | Similar role. ntex carries request/response wrapper types through web stack. | **No change**. | N/A. | - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:35`

### Ranked next actions (ntex-informed) - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:45`

1. **MVP-A (safe):** remove Aether handler clone in dispatch (`run(&self)`) — compatible with Aether's Arc-backed handler model. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:47`

2. **MVP-B (safe):** add Allow insert-if-absent helper for singleton headers. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:48`

3. **MVP-C (design):** request-id dedupe without breaking mutable request-id contract. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:49`

4. **Research prototype (defer):** inline-handler-future / future-size reduction experiment; only with profiling evidence. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:50`

5. **Observability (low risk):** lightweight atomic request/connection counters inspired by ntex server metrics. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:51`

### Evidence gaps / cautions - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:53`

- ntex is a large framework; this study focused on web handler + HTTP/1 dispatcher + body/router/server control-plane files relevant to Aether axes. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:55`

- No Aether code changed and no benchmark run. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:56`

- Do not import ntex service/runtime architecture wholesale; borrow only mechanisms that fit Aether's simpler identity. - `framework/docs/NTEX_VS_AETHER_AXIS_STUDY.md:57`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| ntex vs Aether — Axis-by-Axis Study | 1 | 3 |
| Axis 1 — Dispatch | 11 | 0 |
| Axis 2 — Extractors | 20 | 0 |
| Axis 3 — Response | 29 | 5 |
| Axis 4 — Body (request path) | 37 | 0 |
| Ranked next actions (ntex-informed) | 45 | 5 |
| Evidence gaps / cautions | 53 | 3 |

per-file cap: 577 quoted decision lines

