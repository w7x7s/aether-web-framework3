# hamza-comparisons-middleware — Middleware Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-middleware.md`
- role: framework-docs / kind: markdown / status: dated
- size: 2.9 KiB, 55 line(s), sha256 `60f3b686d8cf`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (source inspection) **Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-middleware.md:3`

## Headings

- # hamza-comparisons-middleware — Middleware Comparison
- ## 1. Middleware architecture
- ## 2. Middleware cost
- ## 3. Error handling in middleware
- ## 4. Extractors and guards
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-middleware — Middleware Comparison - `framework/docs/engineering-research/hamza-comparisons-middleware.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-middleware.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-* - `framework/docs/engineering-research/hamza-comparisons-middleware.md:3`

### 2. Middleware cost - `framework/docs/engineering-research/hamza-comparisons-middleware.md:20`

**Aether weakness:** `MiddlewareEntry` uses `Arc<dyn Fn>` — every middleware is a boxed trait object, preventing inlining and adding indirection. Xitca's `enclosed_fn`/`enclosed` and Axum's tower `Layer` avoid this. - `framework/docs/engineering-research/hamza-comparisons-middleware.md:29`

### 3. Error handling in middleware - `framework/docs/engineering-research/hamza-comparisons-middleware.md:31`

| Project | Error model | Evidence | - `framework/docs/engineering-research/hamza-comparisons-middleware.md:33`

|---|---|---| - `framework/docs/engineering-research/hamza-comparisons-middleware.md:34`

| Aether | `IntoResponseError` — error types declare status | `app.rs:159-202` | - `framework/docs/engineering-research/hamza-comparisons-middleware.md:35`

| Axum | `IntoResponse` + `Rejection` types | axum-core `extract/mod.rs` | - `framework/docs/engineering-research/hamza-comparisons-middleware.md:36`

| Actix Web | `actix_web::Error` | actix-web `error.rs` | - `framework/docs/engineering-research/hamza-comparisons-middleware.md:37`

**Aether strength:** `IntoResponseError` requires explicit status declaration — prevents internal failures from being answered as 400. Similar to Axum's `Rejection` pattern. - `framework/docs/engineering-research/hamza-comparisons-middleware.md:39`

### 4. Extractors and guards - `framework/docs/engineering-research/hamza-comparisons-middleware.md:41`

**Rocket lesson:** Guards provide declarative access control at route level — Aether could add guard-like extractors. - `framework/docs/engineering-research/hamza-comparisons-middleware.md:50`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-middleware.md:52`

- DX-001: handler/extractor arity limited (4 args) - `framework/docs/engineering-research/hamza-comparisons-middleware.md:54`

- AXUM + NTEX: Composable service architecture (tower Service) - `framework/docs/engineering-research/hamza-comparisons-middleware.md:55`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-middleware — Middleware Comparison | 1 | 4 |
| 1. Middleware architecture | 8 | 0 |
| 2. Middleware cost | 20 | 1 |
| 3. Error handling in middleware | 31 | 6 |
| 4. Extractors and guards | 41 | 1 |
| Related findings | 52 | 2 |

per-file cap: 577 quoted decision lines

