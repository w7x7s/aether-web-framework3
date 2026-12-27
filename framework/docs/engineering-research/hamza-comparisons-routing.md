# hamza-comparisons-routing — Routing Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-routing.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*

## 1. Router implementation

| Project | Router type | Params handling | Evidence |
|---|---|---|---|
| Aether | `RadixRouter`, uncompressed segment trie | `HashMap<String,String>` copy on match | `serve.rs:379`, `serve.rs:1230` |
| Axum | `PathRouter` (radix tree) + `MethodRouter` | Not deeply inspected | axum `routing/mod.rs` |
| Actix Web | `Resource` + route macros | Not deeply inspected | actix-web `resource.rs` |
| ntex | `Tree`-based, first-match-wins | `ResourceId(u16)` | ntex-router `router.rs` |
| Xitca-web | `router/` crate | `PathRef` borrows from path | xitca-src `router/` |
| Rocket | Proc macro-generated | `FromParam` typed | rocket-src `core/` |
| Drogon | `HttpControllerBinder` | Not inspected | drogon `lib/src/` |

## 2. Parameter extraction cost

| Project | Cost | Optimization |
|---|---|---|
| Aether | One `HashMap` allocation + per-entry `String` copies on every match | None (ROUTER-004) |
| Xitca-web | Zero — `PathRef` borrows `&str` from path buffer | Borrow instead of copy |
| Axum | Not deeply inspected | Likely similar to Aether |
| Rocket | Compile-time via `FromParam` | Zero runtime parse for known types |

**Aether weakness:** `OwnedRoute::from_match()` copies captures into `HashMap<String,String>` on every match. Xitca's `PathRef` borrows directly — zero allocation.

## 3. HEAD handling

| Project | HEAD strategy | Evidence |
|---|---|---|
| Aether | HEAD→GET fallback, frontend drops payload | `serve.rs:384-389` |
| Axum | Via hyper | hyper |
| Actix Web | Via actix-http | actix-http |
| Rocket | Macro-generated | rocket macros |

**Aether strength:** Correct RFC 9112 §9.3.2 HEAD→GET fallback implemented in `serve()`.

## 4. OPTIONS handling

| Project | OPTIONS strategy | Evidence |
|---|---|---|
| Aether | `OPTIONS *` (204 + Allow), CORS preflight, generic fallback | `serve.rs:519-604` |
| Axum | Via tower-http CORS | tower-http |
| Actix Web | CORS middleware | actix-web `middleware/cors` |

**Aether strength:** Three OPTIONS paths (server-wide, CORS preflight, generic fallback) all handled in `ServiceCore::serve()`.

## Related findings

- ROUTER-001: uncompressed segment trie by design
- PERF-004: router params clone on match
- DX-001: handler/extractor arity limited
