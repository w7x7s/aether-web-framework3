# Confirmed Issues (source-evidence)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/findings/confirmed-issues.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.7 KiB, 33 line(s), sha256 `f22fbc0ea27c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- This file lists issues confirmed by source inspection in this session. Performance impact is **not** claimed without measurement. - `framework/docs/engineering-research/findings/confirmed-issues.md:3`

## Headings

- # Confirmed Issues (source-evidence)
- ## PERF-001 - Handler clone in dispatch
- ## PERF-002 / PERF-003 - Request ID allocation and clone; mutability contract blocks naive dedupe
- ## PERF-004 - Router param clone on match
- ## HTTP-001 - Allow header insertion can duplicate
- ## ARCH-001 - Large core files
- ## ARCH-002 - Legacy runtime crate still present

## Key lines (verbatim)

- [decision] Decision: do not make immutable without redesign. - `framework/docs/engineering-research/findings/confirmed-issues.md:19`

## Decision coverage (verbatim)

### Confirmed Issues (source-evidence) - `framework/docs/engineering-research/findings/confirmed-issues.md:1`

This file lists issues confirmed by source inspection in this session. Performance impact is **not** claimed without measurement. - `framework/docs/engineering-research/findings/confirmed-issues.md:3`

### PERF-001 - Handler clone in dispatch - `framework/docs/engineering-research/findings/confirmed-issues.md:5`

- Evidence:
ramework/aether/src/serve.rs (let handler = handler.clone(); inside dispatch);
ramework/aether/src/handler.rs (HandlerEntry::run(self, ctx) consumes entry; variants hold Arc). - `framework/docs/engineering-research/findings/confirmed-issues.md:6`

- Why it matters: avoidable refcount increments on hot path; also obscures ownership. - `framework/docs/engineering-research/findings/confirmed-issues.md:9`

- Risk of fix: low if signature changed to &self and clone removed carefully. - `framework/docs/engineering-research/findings/confirmed-issues.md:10`

- Validation: existing tests + dispatch micro/alloc probe. - `framework/docs/engineering-research/findings/confirmed-issues.md:11`

### PERF-002 / PERF-003 - Request ID allocation and clone; mutability contract blocks naive dedupe - `framework/docs/engineering-research/findings/confirmed-issues.md:13`

- Evidence:
ramework/aether/src/app.rs
ext_request_id() allocates String; serve.rs clones parts.request_id. - `framework/docs/engineering-research/findings/confirmed-issues.md:14`

- Constraint: RequestContext.request_id is mutable String;
ramework/tests/tests/user_middleware.rs mutates it. - `framework/docs/engineering-research/findings/confirmed-issues.md:17`

- Decision: do not make immutable without redesign. - `framework/docs/engineering-research/findings/confirmed-issues.md:19`

### PERF-004 - Router param clone on match - `framework/docs/engineering-research/findings/confirmed-issues.md:21`

- Evidence:
ramework/router/src/trie.rs returns params.clone()/out.clone() in match paths. - `framework/docs/engineering-research/findings/confirmed-issues.md:22`

- Impact: small (SmallVec of borrowed slices); not a proven hotspot. - `framework/docs/engineering-research/findings/confirmed-issues.md:24`

### HTTP-001 - Allow header insertion can duplicate - `framework/docs/engineering-research/findings/confirmed-issues.md:26`

- Evidence:
esponse.rs::add_header pushes unconditionally; serve sets Allow in 404/405/OPTIONS/CORS paths. - `framework/docs/engineering-research/findings/confirmed-issues.md:27`

- Validation: add/inspect tests for duplicate Allow. - `framework/docs/engineering-research/findings/confirmed-issues.md:29`

### ARCH-001 - Large core files - `framework/docs/engineering-research/findings/confirmed-issues.md:31`

- Evidence: ether/src/app.rs (~5821 lines), ether/src/serve.rs (~1309 lines). - `framework/docs/engineering-research/findings/confirmed-issues.md:32`

- Risk: review/maintenance burden. - `framework/docs/engineering-research/findings/confirmed-issues.md:33`

### ARCH-002 - Legacy runtime crate still present - `framework/docs/engineering-research/findings/confirmed-issues.md:35`

- Evidence:
untime/src/lib.rs warns legacy prototype; worker.rs contains demo behavior. - `framework/docs/engineering-research/findings/confirmed-issues.md:36`

- Risk: misuse by contributors. - `framework/docs/engineering-research/findings/confirmed-issues.md:38`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Confirmed Issues (source-evidence) | 1 | 1 |
| PERF-001 - Handler clone in dispatch | 5 | 6 |
| PERF-002 / PERF-003 - Request ID allocation and clone; mutability contract blocks naive dedupe | 13 | 6 |
| PERF-004 - Router param clone on match | 21 | 3 |
| HTTP-001 - Allow header insertion can duplicate | 26 | 3 |
| ARCH-001 - Large core files | 31 | 2 |
| ARCH-002 - Legacy runtime crate still present | 35 | 3 |

per-file cap: 577 quoted decision lines

