# Aether Routing (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/routing.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.1 KiB, 20 line(s), sha256 `4eb64ee84fc1`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Source: `framework/router/src/trie.rs`, `router/src/lib.rs`. - `framework/docs/engineering-research/aether/routing.md:4`

## Headings

- # Aether Routing (Baseline)
- ## Implementation (VERIFIED)
- ## Data structures
- ## Observations

## Key lines (verbatim)

- [decision] Registration (`add_route`) supports static, param `{name}`, catch-all `*name` (must be last segment). - `framework/docs/engineering-research/aether/routing.md:7`
- [decision] `allow_header_for_target` includes OPTIONS always and HEAD when GET route serves it. - `framework/docs/engineering-research/aether/routing.md:11`

## Decision coverage (verbatim)

### Implementation (VERIFIED) - `framework/docs/engineering-research/aether/routing.md:3`

Source: `framework/router/src/trie.rs`, `router/src/lib.rs`. - `framework/docs/engineering-research/aether/routing.md:4`

- `RadixRouter` stores `RouteNode` root; path segmented by `/`. - `framework/docs/engineering-research/aether/routing.md:5`

- Not a compressed radix/prefix tree (explicitly documented): lookup is O(segments*siblings). - `framework/docs/engineering-research/aether/routing.md:6`

- Registration (`add_route`) supports static, param `{name}`, catch-all `*name` (must be last segment). - `framework/docs/engineering-research/aether/routing.md:7`

- Rejects duplicate method+path and conflicting dynamic names at same position. - `framework/docs/engineering-research/aether/routing.md:8`

- Match order: static child, then param, then catch-all. - `framework/docs/engineering-research/aether/routing.md:9`

- Returns `MatchResult::{Found{handler_id,params}, MethodNotAllowed{allowed_bitmask}, NotFound}`. - `framework/docs/engineering-research/aether/routing.md:10`

- `allow_header_for_target` includes OPTIONS always and HEAD when GET route serves it. - `framework/docs/engineering-research/aether/routing.md:11`

### Data structures - `framework/docs/engineering-research/aether/routing.md:13`

- `PathParams` / `Param` from `router/src/params.rs` (SmallVec-like small parameter container; borrowed slices). - `framework/docs/engineering-research/aether/routing.md:14`

- Handler IDs are `u32` (`HandlerId`). - `framework/docs/engineering-research/aether/routing.md:15`

### Observations - `framework/docs/engineering-research/aether/routing.md:17`

- Correctness/clarity features: duplicate detection, 405 bitmask, explicit catch-all validation. - `framework/docs/engineering-research/aether/routing.md:18`

- PERF-004: params cloned when returning found match. - `framework/docs/engineering-research/aether/routing.md:19`

- HYP-001: scaling behavior for very large route tables needs benchmark. - `framework/docs/engineering-research/aether/routing.md:20`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Routing (Baseline) | 1 | 0 |
| Implementation (VERIFIED) | 3 | 8 |
| Data structures | 13 | 2 |
| Observations | 17 | 3 |

per-file cap: 577 quoted decision lines

