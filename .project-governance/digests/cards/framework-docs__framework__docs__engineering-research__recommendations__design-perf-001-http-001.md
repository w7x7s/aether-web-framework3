# Design (No Code): PERF-001 + HTTP-001

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.6 KiB, 34 line(s), sha256 `702e8cdd7c91`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Evidence: `aether/src/serve.rs` dispatch path clones `HandlerEntry` (finding PERF-001). Handler internals are Arc-backed (`aether/src/handler.rs`). - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:4`

## Headings

- # Design (No Code): PERF-001 + HTTP-001
- ## PERF-001 — Remove avoidable handler clone in dispatch
- ### Proposed design
- ### Risks
- ### Verification plan
- ## HTTP-001 — Allow header set-if-absent
- ### Proposed design
- ### Risks
- ### Verification plan

## Key lines (verbatim)

- [decision] Existing 405/OPTIONS/CORS tests must pass. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:34`

## Decision coverage (verbatim)

### PERF-001 — Remove avoidable handler clone in dispatch - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:3`

- Evidence: `aether/src/serve.rs` dispatch path clones `HandlerEntry` (finding PERF-001). Handler internals are Arc-backed (`aether/src/handler.rs`). - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:4`

- Goal: eliminate unnecessary clone/refcount churn on hot path without changing behavior. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:5`

### Proposed design - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:7`

- Pass `&HandlerEntry` (or owned reference already in scope) through dispatch call path. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:8`

- Ensure middleware/handler invocation uses borrow-compatible API; avoid moving out of stored route entry. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:9`

- Keep panic/timeout/disconnect semantics identical. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:10`

### Risks - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:12`

- Borrow/lifetime friction around async handler invocation. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:13`

- Accidental API signature ripple into `serve.rs` helpers. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:14`

### Verification plan - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:16`

- Existing tests: routing/dispatch/extractors/streaming/middleware suites. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:17`

- Add/confirm a test that handler is invoked once per request and behavior unchanged. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:18`

- No perf claim without before/after measurement (future phase). - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:19`

### HTTP-001 — Allow header set-if-absent - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:21`

- Evidence: `aether/src/serve.rs` post-process pushes Allow/related behavior unconditionally (finding HTTP-001). - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:22`

### Proposed design - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:24`

- Before inserting Allow on 405/OPTIONS responses, check if header already present (case-insensitive). - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:25`

- Preserve existing behavior when absent. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:26`

- Keep multi-value headers unaffected. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:27`

### Risks - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:29`

- Wrong case-insensitive check may miss duplicates or alter valid custom behavior. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:30`

### Verification plan - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:32`

- Add e2e test: handler/middleware sets Allow -> framework does not duplicate. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:33`

- Existing 405/OPTIONS/CORS tests must pass. - `framework/docs/engineering-research/recommendations/design-perf-001-http-001.md:34`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Design (No Code): PERF-001 + HTTP-001 | 1 | 0 |
| PERF-001 — Remove avoidable handler clone in dispatch | 3 | 2 |
| Proposed design | 7 | 3 |
| Risks | 12 | 2 |
| Verification plan | 16 | 3 |
| HTTP-001 — Allow header set-if-absent | 21 | 1 |
| Proposed design | 24 | 3 |
| Risks | 29 | 1 |
| Verification plan | 32 | 2 |

per-file cap: 577 quoted decision lines

