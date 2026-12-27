# Sources inspected

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/rocket.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.2 KiB, 42 line(s), sha256 `8677afaa2af6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Rocket (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/rocket.md:1`

## Headings

- ## Sources inspected
- ## Architecture (VERIFIED / partial)
- ## Comparison vs Aether
- ## Takeaways
- ## Deeper source pass (router)
- ### Router (VERIFIED)
- ### Comparison vs Aether
- ## Deeper source pass (route matching and ranking)

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/rocket.md:1`

﻿# Rocket (source study, no measurements) - `framework/docs/engineering-research/rust-frameworks/rocket.md:1`

### Sources inspected - `framework/docs/engineering-research/rust-frameworks/rocket.md:3`

- `C:\tmp\rocket-src\core\lib\src\rocket.rs` - `framework/docs/engineering-research/rust-frameworks/rocket.md:4`

- `C:\tmp\rocket-src\core\lib\src\router.rs` (expected path missing in this pass; router module location differs) - `framework/docs/engineering-research/rust-frameworks/rocket.md:5`

### Architecture (VERIFIED / partial) - `framework/docs/engineering-research/rust-frameworks/rocket.md:7`

- Rocket uses explicit phased lifecycle: Build -> Ignite -> Orbit (`Rocket<P: Phase>`), with type-state progression and async launch/ignite APIs. - `framework/docs/engineering-research/rust-frameworks/rocket.md:8`

- Central app object manages config, routes/catchers, state, fairings, shutdown. - `framework/docs/engineering-research/rust-frameworks/rocket.md:9`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/rocket.md:11`

- Similarity: strong typed configuration/lifecycle concepts (Aether has config + serve; Rocket enforces phases in types). - `framework/docs/engineering-research/rust-frameworks/rocket.md:12`

- Difference: Rocket is macro/ergonomics-heavy full framework with managed lifecycle; Aether is lower-level explicit runtime/framework core with manual wiring. - `framework/docs/engineering-research/rust-frameworks/rocket.md:13`

- Aether can borrow lifecycle clarity, but not Rocket's heavier abstraction/macro model. - `framework/docs/engineering-research/rust-frameworks/rocket.md:14`

### Takeaways - `framework/docs/engineering-research/rust-frameworks/rocket.md:16`

- ADAPT: clearer staged lifecycle docs/contracts (build/validate/run). - `framework/docs/engineering-research/rust-frameworks/rocket.md:17`

- REJECT: macro-driven hidden control flow. - `framework/docs/engineering-research/rust-frameworks/rocket.md:18`

- NEEDS DEEPER STUDY: routing, request local state, fairings, form/data guards, catcher dispatch. - `framework/docs/engineering-research/rust-frameworks/rocket.md:19`

### Router (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/rocket.md:24`

- Source: `C:\tmp\rocket-src\core\lib\src\router\router.rs`. - `framework/docs/engineering-research/rust-frameworks/rocket.md:25`

- `Router<Pending>` finalizes into `Router<Finalized>`: detects route/catcher collisions, builds method->RouteId maps, expands method-less routes to all methods, sorts by rank. - `framework/docs/engineering-research/rust-frameworks/rocket.md:26`

- `route(req)` iterates pre-sorted candidate routes for method then filters by `matches(req)`. - `framework/docs/engineering-research/rust-frameworks/rocket.md:27`

- `catch(status, req)` selects explicit status catcher first then default, with rank tie-breaking. - `framework/docs/engineering-research/rust-frameworks/rocket.md:28`

### Comparison vs Aether - `framework/docs/engineering-research/rust-frameworks/rocket.md:30`

- Rocket has explicit finalize/collision detection and rank-based selection with forwarding-friendly semantics. - `framework/docs/engineering-research/rust-frameworks/rocket.md:31`

- Aether router is simpler (static/param/wildcard segments, no rank graph, no collision finalization pass over user-declared rank system). - `framework/docs/engineering-research/rust-frameworks/rocket.md:32`

- Takeaway: Aether should keep simple deterministic router; consider explicit collision diagnostics in tooling/docs, not Rocket-style rank complexity. - `framework/docs/engineering-research/rust-frameworks/rocket.md:33`

### Deeper source pass (route matching and ranking) - `framework/docs/engineering-research/rust-frameworks/rocket.md:35`

- Source: `C:\tmp\rocket-src\core\lib\src\route\route.rs` (plus the router pass already recorded). - `framework/docs/engineering-research/rust-frameworks/rocket.md:37`

- Matching is precedence-based: a request goes to the matched route with the lowest `rank`. Collisions (routes that can match the same request) are checked at ignite time, after registration is closed. - `framework/docs/engineering-research/rust-frameworks/rocket.md:38`

- Default ranking is a table over path/query "colour" (static / partial / wild): static path beats partial beats wild, and path colour outweighs query colour (ranks -12..-1). - `framework/docs/engineering-research/rust-frameworks/rocket.md:39`

- If a route returns `Forward`, the next ranked route is tried; when all are exhausted the request falls to a catcher (404). - `framework/docs/engineering-research/rust-frameworks/rocket.md:40`

- Comparison: Aether encodes precedence structurally in the trie (static child, then param, then catch-all) with a method bitmask; it has no query-based ranking, no user rank, no forwarding between routes. Rocket is more flexible; Aether is more predictable and needs no ignite-time collision resolution. - `framework/docs/engineering-research/rust-frameworks/rocket.md:41`

- Takeaway: keep Aether's structural precedence. The one idea worth borrowing is a build-time diagnostic for ambiguous registrations (Rocket reports collisions early); Aether already rejects duplicate method+path and conflicting dynamic names at registration. - `framework/docs/engineering-research/rust-frameworks/rocket.md:42`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Sources inspected | 3 | 2 |
| Architecture (VERIFIED / partial) | 7 | 2 |
| Comparison vs Aether | 11 | 3 |
| Takeaways | 16 | 3 |
| Deeper source pass (router) | 22 | 0 |
| Router (VERIFIED) | 24 | 4 |
| Comparison vs Aether | 30 | 3 |
| Deeper source pass (route matching and ranking) | 35 | 6 |

per-file cap: 577 quoted decision lines

