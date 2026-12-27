# Axum (source study, no measurements)

## Sources inspected
- `axum-0.8.9/src/{serve/mod.rs,routing/path_router.rs,routing/method_routing.rs,routing/route.rs,extract/mod.rs,middleware/mod.rs,response/into_response.rs}`
- `axum-core-0.5.6/src/{extract/mod.rs,ext_traits/request.rs,response/into_response.rs}`

## Architecture
- Axum composes over Tower `Service`/`Layer` and Hyper server utilities (`serve` + `TowerToHyperService`/`ServiceExt` usage in serve module).
- Router has path router + method router layers (`PathRouter` uses `matchit::Router`).

## Routing and method behavior
- `matchit` used for path matching (compressed-radix style matcher in external crate; Axum integrates it).
- Method routing/route future handle method fallback, HEAD behavior, and Allow header insertion (set Allow only when absent in route post-processing path, per prior inspection).

## Extraction model
- `FromRequestParts` (parts/state, no body consume) and `FromRequest` (consumes request/body; last extractor) (`axum-core/src/extract/mod.rs`).
- `RequestExt::extract_parts_with_state` uses `mem::take` to avoid cloning parts (`axum-core/src/ext_traits/request.rs`).
- Aether aligns strongly with this model (`framework/aether/src/extract.rs`).

## Response model
- `IntoResponse`/`IntoResponseParts` traits; route future post-processes response (Allow header insertion guarded; body/head semantics handled).

## Aether comparison
- Similarity: extractor split, extension clone semantics, route method fallback/405 concepts.
- Difference: Aether owns transport/protocol frontend and custom router/runtime/scheduler; Axum delegates transport/service composition to Hyper/Tower ecosystem.
- Takeaway: keep Aether-owned runtime but adopt small Axum principles where proven (Allow-if-absent, avoid unnecessary clones/copies).

## Deeper source pass (path router)

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\src\routing\path_router.rs`.
- `PathRouter<S, const IS_FALLBACK: bool>` holds a `matchit::Router`-style node plus `HashMap<RouteId, Endpoint<S>>`; the const generic makes the fallback router a separate instance instead of a flag check on every lookup.
- Registering the same path twice **merges** the two `MethodRouter`s (`merge_for_path`), so `route("/", get).route("/", post)` composes.
- v0.7 compatibility checks reject `:param` / `*wildcard` spellings with a message naming the new syntax.
- Comparison: Aether's single trie returns `Found { handler_id }` / `MethodNotAllowed { bitmask }` / `NotFound`; method merging happens by registering per method on the same node with duplicate detection, and there is no second fallback router. Both models are sound; Axum's split keeps fallback lookup off the main path, Aether's bitmask gives the 405 `Allow` union for free.
- Takeaway: keep Aether's model; the `Allow` union is a real advantage.
