# Design (No Code): PERF-002/003, PERF-004, ARCH-003

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.4 KiB, 44 line(s), sha256 `3bffaf5468ee`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Evidence: request id generated/stored as mutable `String` in `RequestContext` (`aether/src/app.rs`, `serve.rs`); middleware test mutates request_id. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:4`

## Headings

- # Design (No Code): PERF-002/003, PERF-004, ARCH-003
- ## PERF-002/003 — Request-id allocation/copy (contract-safe redesign)
- ### Proposed design options
- ### Recommendation
- ### Verification plan
- ## PERF-004 — Router param clone
- ### Proposed design
- ### Risks
- ### Verification plan
- ## ARCH-003 — Static files dual implementation
- ### Proposed design
- ### Verification plan

## Decision coverage (verbatim)

### PERF-002/003 — Request-id allocation/copy (contract-safe redesign) - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:3`

- Evidence: request id generated/stored as mutable `String` in `RequestContext` (`aether/src/app.rs`, `serve.rs`); middleware test mutates request_id. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:4`

- Constraint: cannot just make immutable without contract redesign. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:5`

### Proposed design options - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:7`

1. **Dual-field model**: keep mutable `request_id` for middleware compatibility, add internal immutable `request_id_original: Arc<str>` (or generated once) and response/log use selected canonical source. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:8`

2. **Explicit override API**: freeze default id as shared `Arc<str>`; provide `set_request_id_override()` method that marks override; response/log use override when present. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:9`

3. **Minimal now**: keep behavior but avoid extra clones by borrowing where possible (limited gain). - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:10`

### Recommendation - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:12`

- Choose option 2 (explicit) for clarity, but implement behind compatibility tests. If API break risk is high, option 1 first. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:13`

### Verification plan - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:15`

- Preserve middleware mutation test behavior (or provide migration). - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:16`

- Assert same request id appears in response header and error reporting path. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:17`

- Concurrency tests around request-id uniqueness. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:18`

### PERF-004 — Router param clone - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:20`

- Evidence: `router/src/trie.rs` clones param map during match (`PERF-004`). - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:21`

- Goal: move params out instead of cloning. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:22`

### Proposed design - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:24`

- Refactor match traversal to own/return param accumulator without clone at match success. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:25`

- Keep `SmallVec`/fixed-size map behavior and precedence unchanged. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:26`

### Risks - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:28`

- Subtle behavior change in backtracking/wildcard cases. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:29`

### Verification plan - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:31`

- Existing router tests + add regression tests for static-vs-param, wildcard, multi-param backtracking. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:32`

### ARCH-003 — Static files dual implementation - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:34`

- Evidence: `aether/src/static_dir.rs` (streaming fs) and `http/src/static_files.rs` (Bytes full-body) overlap. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:35`

### Proposed design - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:37`

- Define one canonical static-file service path (prefer streaming `static_dir` for runtime). - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:38`

- Keep `http::static_files` as low-level helpers only (MIME/etag/range parsing) or re-export thin wrappers. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:39`

- Document which API is for in-memory small assets vs filesystem streaming. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:40`

### Verification plan - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:42`

- Tests for range/etag/if-none-match/if-range/path traversal/content-type/head behavior across both entry points. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:43`

- Ensure no behavior drift for existing public API. - `framework/docs/engineering-research/recommendations/design-perf-002-003-perf-004-arch-003.md:44`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Design (No Code): PERF-002/003, PERF-004, ARCH-003 | 1 | 0 |
| PERF-002/003 — Request-id allocation/copy (contract-safe redesign) | 3 | 2 |
| Proposed design options | 7 | 3 |
| Recommendation | 12 | 1 |
| Verification plan | 15 | 3 |
| PERF-004 — Router param clone | 20 | 2 |
| Proposed design | 24 | 2 |
| Risks | 28 | 1 |
| Verification plan | 31 | 1 |
| ARCH-003 — Static files dual implementation | 34 | 1 |
| Proposed design | 37 | 3 |
| Verification plan | 42 | 2 |

per-file cap: 577 quoted decision lines

