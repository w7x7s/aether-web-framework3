# hamza-findings-findings-register — Complete Findings Register

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-findings-register.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.5 KiB, 65 line(s), sha256 `0cffd3740966`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** Mixed (see each finding) **Source:** All inspected Aether source files and reference projects - `framework/docs/engineering-research/hamza-findings-findings-register.md:3`

## Headings

- # hamza-findings-findings-register — Complete Findings Register
- ## Register format
- ## Findings register
- ## Strength findings (positive, confirmed)
- ## Cross-references
- ## Related documents

## Decision coverage (verbatim)

### hamza-findings-findings-register — Complete Findings Register - `framework/docs/engineering-research/hamza-findings-findings-register.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** Mixed (see each finding)
**Source:** All inspected Aether source files and reference projects - `framework/docs/engineering-research/hamza-findings-findings-register.md:3`

### Register format - `framework/docs/engineering-research/hamza-findings-findings-register.md:8`

Each finding: ID | Title | Category | Subsystem | Severity | Evidence class | Aether source | Reference source | Status - `framework/docs/engineering-research/hamza-findings-findings-register.md:10`

### Findings register - `framework/docs/engineering-research/hamza-findings-findings-register.md:12`

| ID | Title | Category | Subsystem | Severity | Evidence | Status | - `framework/docs/engineering-research/hamza-findings-findings-register.md:14`

|---|---|---|---|---|---|---| - `framework/docs/engineering-research/hamza-findings-findings-register.md:15`

| ARCH-001 | Large app/serve files | Architecture | architecture | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:16`

| ARCH-002 | Runtime crate legacy prototype | Architecture | architecture | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:17`

| PERF-001 | Handler clone in dispatch | Performance | request-lifecycle | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:18`

| PERF-002 | Request-id alloc/copy per request | Performance | request-lifecycle | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:19`

| PERF-003 | Request-id dedupe blocked by mutable contract | Performance | request-lifecycle | Low | HYPOTHESIS | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:20`

| PERF-004 | Router params clone on match | Performance | routing | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:21`

| HTTP-001 | Allow header unconditional push/possible duplication | HTTP | networking-and-http | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:22`

| HTTP-002 | Streamed one-slot lane + repricing | Strength | networking-and-http | — | VERIFIED | Confirmed | - `framework/docs/engineering-research/hamza-findings-findings-register.md:23`

| MEM-001 | Extension pricing best-effort by design | Memory | memory-management | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:24`

| CONC-001 | Scheduler integration present, real-path gain unproven | Concurrency | concurrency-and-scheduling | Medium | HYPOTHESIS | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:25`

| CONC-002 | Mutex<SchedulerEngine> single lock | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:26`

| CONC-003 | No worker-local state sharding | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:27`

| CONC-004 | Handler inline on connection task blocks keep-alive | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:28`

| ROUTER-001 | Uncompressed segment trie by design | Routing | routing | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:29`

| ROUTER-002 | Router params clone on match (see PERF-004) | Routing | routing | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:30`

| WS-001 | WebSocket upgrade sentinel indirection | WebSocket | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:31`

| WS-002 | WsHandlerFn returns () — no post-upgrade response | WebSocket | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:32`

| WS-003 | Separate ws_handlers from HTTP handlers | WebSocket | websocket | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:33`

| DX-001 | Handler/extractor arity limited (4 args) | DX | middleware | High | VERIFIED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:34`

| DX-002 | No derive macro for custom extractors | DX | middleware | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:35`

| DX-003 | Middleware is type-erased (Arc<dyn Fn>) | DX | middleware | Medium | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:36`

| SEC-001 | Parser/limits smuggling/budget posture | Strength | networking-and-http | — | VERIFIED | Confirmed | - `framework/docs/engineering-research/hamza-findings-findings-register.md:37`

| NET-001 | Classify() uses 25ms sleep granularity | Networking | networking-and-http | Low | INFERRED | Open | - `framework/docs/engineering-research/hamza-findings-findings-register.md:38`

### Cross-references - `framework/docs/engineering-research/hamza-findings-findings-register.md:53`

- PERF-004 = ROUTER-002 (same finding, different categories) - `framework/docs/engineering-research/hamza-findings-findings-register.md:55`

- CONC-002 relates to MEM-001 (lock contention + memory pricing) - `framework/docs/engineering-research/hamza-findings-findings-register.md:56`

- WS-001 relates to HTTP-002 (both use sentinel/lane patterns) - `framework/docs/engineering-research/hamza-findings-findings-register.md:57`

- DX-001 relates to ROUTER-004 (arity limits both handler and extraction) - `framework/docs/engineering-research/hamza-findings-findings-register.md:58`

### Related documents - `framework/docs/engineering-research/hamza-findings-findings-register.md:60`

- [hamza-findings-confirmed-issues.md](hamza-findings-confirmed-issues.md) - `framework/docs/engineering-research/hamza-findings-findings-register.md:62`

- [hamza-findings-potential-issues.md](hamza-findings-potential-issues.md) - `framework/docs/engineering-research/hamza-findings-findings-register.md:63`

- [hamza-findings-cross-framework-insights.md](hamza-findings-cross-framework-insights.md) - `framework/docs/engineering-research/hamza-findings-findings-register.md:64`

- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) - `framework/docs/engineering-research/hamza-findings-findings-register.md:65`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-findings-register — Complete Findings Register | 1 | 4 |
| Register format | 8 | 1 |
| Findings register | 12 | 25 |
| Strength findings (positive, confirmed) | 40 | 0 |
| Cross-references | 53 | 4 |
| Related documents | 60 | 4 |

per-file cap: 577 quoted decision lines

