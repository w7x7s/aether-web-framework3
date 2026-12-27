# Aether Routing (Baseline)

## Implementation (VERIFIED)
Source: `framework/router/src/trie.rs`, `router/src/lib.rs`.
- `RadixRouter` stores `RouteNode` root; path segmented by `/`.
- Not a compressed radix/prefix tree (explicitly documented): lookup is O(segments*siblings).
- Registration (`add_route`) supports static, param `{name}`, catch-all `*name` (must be last segment).
- Rejects duplicate method+path and conflicting dynamic names at same position.
- Match order: static child, then param, then catch-all.
- Returns `MatchResult::{Found{handler_id,params}, MethodNotAllowed{allowed_bitmask}, NotFound}`.
- `allow_header_for_target` includes OPTIONS always and HEAD when GET route serves it.

## Data structures
- `PathParams` / `Param` from `router/src/params.rs` (SmallVec-like small parameter container; borrowed slices).
- Handler IDs are `u32` (`HandlerId`).

## Observations
- Correctness/clarity features: duplicate detection, 405 bitmask, explicit catch-all validation.
- PERF-004: params cloned when returning found match.
- HYP-001: scaling behavior for very large route tables needs benchmark.
