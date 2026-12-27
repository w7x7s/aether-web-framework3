# What we learned (applied already)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/next-implementation-design.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.9 KiB, 44 line(s), sha256 `4f08932fa525`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Next Implementation Design (from study learnings) — No code - `framework/docs/engineering-research/recommendations/next-implementation-design.md:1`

## Headings

- ## What we learned (applied already)
- ## Next design targets
- ### 1) PERF-002/003 Request ID (compat-safe redesign)
- ### 2) ARCH-003 Static files consolidation
- ### 3) ARCH-002 Runtime crate
- ## Decision needed from owner

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/recommendations/next-implementation-design.md:1`

﻿# Next Implementation Design (from study learnings) — No code - `framework/docs/engineering-research/recommendations/next-implementation-design.md:1`

### What we learned (applied already) - `framework/docs/engineering-research/recommendations/next-implementation-design.md:3`

- **Actix handler pattern** (`actix-web handler.rs`): handler clone per request is common in service factories. Aether could avoid it because `HandlerEntry` is Arc-backed -> implemented as PERF-001. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:4`

- **Axum header discipline**: avoid unconditional header insertion conflicts -> implemented HTTP-001 as set-if-absent. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:5`

- **Xitca/matchit-family routing lesson**: keep hot path copy-light and explicit -> implemented PERF-004 by removing explicit param clone on match. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:6`

- **Cinatra static sidecar**: precompressed variant negotiation exists in ecosystem; Aether already has `static_dir` precompressed option and shared helpers -> ARCH-003 is smaller than expected. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:7`

### 1) PERF-002/003 Request ID (compat-safe redesign) - `framework/docs/engineering-research/recommendations/next-implementation-design.md:11`

**Problem (evidence):** `next_request_id()` returns `String`; `RequestParts.request_id`/`RequestContext.request_id` are owned `String`; `serve.rs` clones for response header. Middleware tests mutate `RequestContext.request_id`. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:12`

**Design (learned from Axum-style cheap propagation + Aether compat constraint):** - `framework/docs/engineering-research/recommendations/next-implementation-design.md:14`

- Introduce internal canonical id as `Arc<str>` (or `SmolStr`-like owned compact) generated once. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:15`

- `RequestParts` stores canonical id cheaply cloneable. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:16`

- `RequestContext` keeps mutable `request_id: String` for compatibility, but also tracks `request_id_dirty` or compares override. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:17`

- Response/log/error reporter use: if context id unchanged -> canonical Arc (no extra alloc/copy); if changed -> overridden String. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:18`

- Keep `set_request_id(String)` API; optionally add `set_request_id_str(&str)` later. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:19`

**Verification:** existing middleware mutation tests, request-id header/log correlation tests, no duplicate IDs. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:21`

### 2) ARCH-003 Static files consolidation - `framework/docs/engineering-research/recommendations/next-implementation-design.md:23`

**Problem:** `http::static_files` is full-buffer bytes API; `aether::static_dir` is streaming filesystem API and already uses shared helpers. Drift risk is in semantics, not two runtime engines. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:24`

**Design:** - `framework/docs/engineering-research/recommendations/next-implementation-design.md:26`

- Canonical runtime path: `static_dir` (streaming). - `framework/docs/engineering-research/recommendations/next-implementation-design.md:27`

- `http::static_files` remains as low-level helper module (MIME/etag/range/plan/safe_resolve) + explicit small-bytes serving helper. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:28`

- Add docs/comments: "for large/static filesystem serving use `AetherApp::static_dir`". - `framework/docs/engineering-research/recommendations/next-implementation-design.md:29`

- Optional later: precompressed support for in-memory `static_asset` path (only if requested). - `framework/docs/engineering-research/recommendations/next-implementation-design.md:30`

**Verification:** static_dir e2e tests, http static_files unit tests, path traversal/range/etag tests. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:32`

### 3) ARCH-002 Runtime crate - `framework/docs/engineering-research/recommendations/next-implementation-design.md:34`

**Problem:** `aether-runtime` is legacy prototype (already documented). - `framework/docs/engineering-research/recommendations/next-implementation-design.md:35`

**Design options:** - `framework/docs/engineering-research/recommendations/next-implementation-design.md:37`

- A (safe): keep crate but mark deprecated in Cargo.toml/readme/docs; exclude from default marketing/examples. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:38`

- B (owner decision): remove from workspace after confirming no external users. - `framework/docs/engineering-research/recommendations/next-implementation-design.md:39`

**Verification:** workspace build/test unaffected (for A). - `framework/docs/engineering-research/recommendations/next-implementation-design.md:41`

## Decision needed from owner - `framework/docs/engineering-research/recommendations/next-implementation-design.md:43`

Pick 1 (request-id compat redesign), 2 (static files consolidation), or 3 (runtime deprecation/removal). - `framework/docs/engineering-research/recommendations/next-implementation-design.md:44`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| What we learned (applied already) | 3 | 4 |
| Next design targets | 9 | 0 |
| 1) PERF-002/003 Request ID (compat-safe redesign) | 11 | 8 |
| 2) ARCH-003 Static files consolidation | 23 | 7 |
| 3) ARCH-002 Runtime crate | 34 | 5 |
| Decision needed from owner | 43 | 1 |

per-file cap: 577 quoted decision lines

