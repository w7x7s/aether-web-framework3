# Rocket vs Aether — Axis-by-Axis Study

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.5 KiB, 55 line(s), sha256 `ee04b0510347`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Date: 2026-12-19 Status: research only (no code changes) Method: read Aether implementation first, read Rocket implementation second, compare by mechanism, then decide adopt/adapt/redesign/reject. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:3`

## Headings

- # Rocket vs Aether — Axis-by-Axis Study
- ## Axis 1 — Dispatch
- ## Axis 2 — Extractors
- ## Axis 3 — Response
- ## Axis 4 — Body (request path)
- ## Ranked next actions (Rocket-informed)
- ## Evidence gaps / cautions

## Key lines (verbatim)

- [decision] **No change**: do not introduce fairing-style global callback runtime on hot path. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:49`

## Decision coverage (verbatim)

### Rocket vs Aether — Axis-by-Axis Study - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:1`

Sources (local): - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:7`

- Aether: `framework/aether/src/serve.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/aether/src/app.rs`, `framework/http/src/response.rs`, `framework/http/src/parser.rs` - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:8`

- Rocket: `C:\tmp\rocket-src\core\lib\src\route\handler.rs`, `C:\tmp\rocket-src\core\lib\src\request\from_request.rs`, `C:\tmp\rocket-src\core\lib\src\response\response.rs`, `C:\tmp\rocket-src\core\lib\src\fairing\mod.rs` - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:9`

### Axis 1 — Dispatch - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:11`

| Aspect | Aether (current) | Rocket (current) | Why stronger / weaker (mechanism) | Take for Aether? | How to prove | - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:13`

|---|---|---|---|---|---| - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:14`

| Dispatch core | Aether dispatch is concrete and in-process: route lookup -> guard/admission checks -> handler run with timeout/panic/disconnect envelope (`aether/src/serve.rs`). | Rocket dispatches to a `Handler` trait object (`async fn handle(&self, req, data) -> Outcome`) returning boxed future (`route/handler.rs`). Route handlers are managed through Rocket's routing/lifecycle. | Rocket's object model is flexible and extensible for dynamic handlers/plugins. Aether's concrete path is simpler and has less indirection on hot path. For Aether perf goal, concrete dispatch is stronger. | **Keep Aether**. | Benchmark/profile (no claim now). | - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:15`

| Request guards / argument evaluation | Aether extracts typed args via `FromRequestParts`/`FromRequest` in handler wrappers (`extract.rs`, `handler.rs`). | Rocket evaluates request guards left-to-right; `FromRequest` returns `Outcome<Self,(Status,E),Status>` with Success/Error/Forward semantics (`request/from_request.rs`). Forward can route to next match. | Rocket's Forward outcome is powerful for routing fallback/guard composition. Aether currently separates routing and extraction more strictly. Rocket gives richer guard control; Aether gives simpler predictable dispatch. | **Adapt idea selectively** (guard rejection/forward semantics only if API need appears). | API proposal + tests. | - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:16`

| Lifecycle hooks | Aether middleware + explicit serve/post-process path. | Rocket fairings provide ignite/liftoff/request/response/shutdown callbacks with attach ordering (`fairing/mod.rs`). | Rocket is stronger for global lifecycle ergonomics/observability. Aether is lighter. | **Adapt docs/ergonomics only**; no fairing runtime in hot path. | N/A. | - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:17`

| Handler cloning/capture | Aether clones `HandlerEntry` handle in dispatch (C1). | Rocket requires `Handler: Cloneable + Send + Sync + 'static` (trait object cloneability) (`route/handler.rs`). | Both need cloneable handlers; cost depends representation. | **Aether C1 still safe**. | tests. | - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:18`

### Ranked next actions (Rocket-informed) - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:44`

1. **Keep Aether non-macro, explicit dispatch/extractor/response architecture** (identity + perf). - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:46`

2. **Borrow DX selectively**: clearer extractor error messages/docs; consider optional guard outcome ergonomics later. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:47`

3. **MVP-B**: explicit singleton-header insert-if-absent helper (Rocket builder's explicit header semantics reinforce this need). - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:48`

4. **No change**: do not introduce fairing-style global callback runtime on hot path. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:49`

### Evidence gaps / cautions - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:51`

- Rocket source is large and macro-heavy; this pass focused on core handler/request guard/response/fairing concepts relevant to Aether axes. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:53`

- Rocket is primarily a DX/ergonomics reference here, not a hot-path performance model. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:54`

- No code changed, no benchmark run. - `framework/docs/ROCKET_VS_AETHER_AXIS_STUDY.md:55`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Rocket vs Aether — Axis-by-Axis Study | 1 | 3 |
| Axis 1 — Dispatch | 11 | 6 |
| Axis 2 — Extractors | 20 | 0 |
| Axis 3 — Response | 28 | 0 |
| Axis 4 — Body (request path) | 36 | 0 |
| Ranked next actions (Rocket-informed) | 44 | 4 |
| Evidence gaps / cautions | 51 | 3 |

per-file cap: 577 quoted decision lines

