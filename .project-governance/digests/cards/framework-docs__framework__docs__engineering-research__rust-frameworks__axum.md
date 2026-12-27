# Sources inspected

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/axum.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.8 KiB, 35 line(s), sha256 `64a3c79284ff`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- `axum-0.8.9/src/{serve/mod.rs,routing/path_router.rs,routing/method_routing.rs,routing/route.rs,extract/mod.rs,middleware/mod.rs,response/into_response.rs}` - `framework/docs/engineering-research/rust-frameworks/axum.md:4`

## Headings

- ## Sources inspected
- ## Architecture
- ## Routing and method behavior
- ## Extraction model
- ## Response model
- ## Aether comparison
- ## Deeper source pass (path router)

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/axum.md:1`

﻿# Axum (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/axum.md:1`

### Sources inspected - `framework/docs/engineering-research/rust-frameworks/axum.md:3`

- `axum-0.8.9/src/{serve/mod.rs,routing/path_router.rs,routing/method_routing.rs,routing/route.rs,extract/mod.rs,middleware/mod.rs,response/into_response.rs}` - `framework/docs/engineering-research/rust-frameworks/axum.md:4`

- `axum-core-0.5.6/src/{extract/mod.rs,ext_traits/request.rs,response/into_response.rs}` - `framework/docs/engineering-research/rust-frameworks/axum.md:5`

### Architecture - `framework/docs/engineering-research/rust-frameworks/axum.md:7`

- Axum composes over Tower `Service`/`Layer` and Hyper server utilities (`serve` + `TowerToHyperService`/`ServiceExt` usage in serve module). - `framework/docs/engineering-research/rust-frameworks/axum.md:8`

- Router has path router + method router layers (`PathRouter` uses `matchit::Router`). - `framework/docs/engineering-research/rust-frameworks/axum.md:9`

### Routing and method behavior - `framework/docs/engineering-research/rust-frameworks/axum.md:11`

- `matchit` used for path matching (compressed-radix style matcher in external crate; Axum integrates it). - `framework/docs/engineering-research/rust-frameworks/axum.md:12`

- Method routing/route future handle method fallback, HEAD behavior, and Allow header insertion (set Allow only when absent in route post-processing path, per prior inspection). - `framework/docs/engineering-research/rust-frameworks/axum.md:13`

### Extraction model - `framework/docs/engineering-research/rust-frameworks/axum.md:15`

- `FromRequestParts` (parts/state, no body consume) and `FromRequest` (consumes request/body; last extractor) (`axum-core/src/extract/mod.rs`). - `framework/docs/engineering-research/rust-frameworks/axum.md:16`

- `RequestExt::extract_parts_with_state` uses `mem::take` to avoid cloning parts (`axum-core/src/ext_traits/request.rs`). - `framework/docs/engineering-research/rust-frameworks/axum.md:17`

- Aether aligns strongly with this model (`framework/aether/src/extract.rs`). - `framework/docs/engineering-research/rust-frameworks/axum.md:18`

### Response model - `framework/docs/engineering-research/rust-frameworks/axum.md:20`

- `IntoResponse`/`IntoResponseParts` traits; route future post-processes response (Allow header insertion guarded; body/head semantics handled). - `framework/docs/engineering-research/rust-frameworks/axum.md:21`

### Aether comparison - `framework/docs/engineering-research/rust-frameworks/axum.md:23`

- Similarity: extractor split, extension clone semantics, route method fallback/405 concepts. - `framework/docs/engineering-research/rust-frameworks/axum.md:24`

- Difference: Aether owns transport/protocol frontend and custom router/runtime/scheduler; Axum delegates transport/service composition to Hyper/Tower ecosystem. - `framework/docs/engineering-research/rust-frameworks/axum.md:25`

- Takeaway: keep Aether-owned runtime but adopt small Axum principles where proven (Allow-if-absent, avoid unnecessary clones/copies). - `framework/docs/engineering-research/rust-frameworks/axum.md:26`

### Deeper source pass (path router) - `framework/docs/engineering-research/rust-frameworks/axum.md:28`

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\routing\path_router.rs`. - `framework/docs/engineering-research/rust-frameworks/axum.md:30`

- `PathRouter<S, const IS_FALLBACK: bool>` holds a `matchit::Router`-style node plus `HashMap<RouteId, Endpoint<S>>`; the const generic makes the fallback router a separate instance instead of a flag check on every lookup. - `framework/docs/engineering-research/rust-frameworks/axum.md:31`

- Registering the same path twice **merges** the two `MethodRouter`s (`merge_for_path`), so `route("/", get).route("/", post)` composes. - `framework/docs/engineering-research/rust-frameworks/axum.md:32`

- v0.7 compatibility checks reject `:param` / `*wildcard` spellings with a message naming the new syntax. - `framework/docs/engineering-research/rust-frameworks/axum.md:33`

- Comparison: Aether's single trie returns `Found { handler_id }` / `MethodNotAllowed { bitmask }` / `NotFound`; method merging happens by registering per method on the same node with duplicate detection, and there is no second fallback router. Both models are sound; Axum's split keeps fallback lookup off the main path, Aether's bitmask gives the 405 `Allow` union for free. - `framework/docs/engineering-research/rust-frameworks/axum.md:34`

- Takeaway: keep Aether's model; the `Allow` union is a real advantage. - `framework/docs/engineering-research/rust-frameworks/axum.md:35`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Sources inspected | 3 | 2 |
| Architecture | 7 | 2 |
| Routing and method behavior | 11 | 2 |
| Extraction model | 15 | 3 |
| Response model | 20 | 1 |
| Aether comparison | 23 | 3 |
| Deeper source pass (path router) | 28 | 6 |

per-file cap: 577 quoted decision lines

