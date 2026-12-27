# Rocket (source study, no measurements)

## Sources inspected
- `C:\tmp\rocket-src\core\lib\src\rocket.rs`
- `C:\tmp\rocket-src\core\lib\src\router.rs` (expected path missing in this pass; router module location differs)

## Architecture (VERIFIED / partial)
- Rocket uses explicit phased lifecycle: Build -> Ignite -> Orbit (`Rocket<P: Phase>`), with type-state progression and async launch/ignite APIs.
- Central app object manages config, routes/catchers, state, fairings, shutdown.

## Comparison vs Aether
- Similarity: strong typed configuration/lifecycle concepts (Aether has config + serve; Rocket enforces phases in types).
- Difference: Rocket is macro/ergonomics-heavy full framework with managed lifecycle; Aether is lower-level explicit runtime/framework core with manual wiring.
- Aether can borrow lifecycle clarity, but not Rocket's heavier abstraction/macro model.

## Takeaways
- ADAPT: clearer staged lifecycle docs/contracts (build/validate/run).
- REJECT: macro-driven hidden control flow.
- NEEDS DEEPER STUDY: routing, request local state, fairings, form/data guards, catcher dispatch.


## Deeper source pass (router)

### Router (VERIFIED)
- Source: `C:\tmp\rocket-src\core\lib\src\router\router.rs`.
- `Router<Pending>` finalizes into `Router<Finalized>`: detects route/catcher collisions, builds method->RouteId maps, expands method-less routes to all methods, sorts by rank.
- `route(req)` iterates pre-sorted candidate routes for method then filters by `matches(req)`.
- `catch(status, req)` selects explicit status catcher first then default, with rank tie-breaking.

### Comparison vs Aether
- Rocket has explicit finalize/collision detection and rank-based selection with forwarding-friendly semantics.
- Aether router is simpler (static/param/wildcard segments, no rank graph, no collision finalization pass over user-declared rank system).
- Takeaway: Aether should keep simple deterministic router; consider explicit collision diagnostics in tooling/docs, not Rocket-style rank complexity.

## Deeper source pass (route matching and ranking)

- Source: `C:\tmp\rocket-src\core\lib\src\route\route.rs` (plus the router pass already recorded).
- Matching is precedence-based: a request goes to the matched route with the lowest `rank`. Collisions (routes that can match the same request) are checked at ignite time, after registration is closed.
- Default ranking is a table over path/query "colour" (static / partial / wild): static path beats partial beats wild, and path colour outweighs query colour (ranks -12..-1).
- If a route returns `Forward`, the next ranked route is tried; when all are exhausted the request falls to a catcher (404).
- Comparison: Aether encodes precedence structurally in the trie (static child, then param, then catch-all) with a method bitmask; it has no query-based ranking, no user rank, no forwarding between routes. Rocket is more flexible; Aether is more predictable and needs no ignite-time collision resolution.
- Takeaway: keep Aether's structural precedence. The one idea worth borrowing is a build-time diagnostic for ambiguous registrations (Rocket reports collisions early); Aether already rejects duplicate method+path and conflicting dynamic names at registration.
