# hamza-findings-findings-register — Complete Findings Register

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** Mixed (see each finding)
**Source:** All inspected Aether source files and reference projects

## Register format

Each finding: ID | Title | Category | Subsystem | Severity | Evidence class | Aether source | Reference source | Status

## Findings register

| ID | Title | Category | Subsystem | Severity | Evidence | Status |
|---|---|---|---|---|---|---|
| ARCH-001 | Large app/serve files | Architecture | architecture | Medium | INFERRED | Open |
| ARCH-002 | Runtime crate legacy prototype | Architecture | architecture | Medium | INFERRED | Open |
| PERF-001 | Handler clone in dispatch | Performance | request-lifecycle | Low | INFERRED | Open |
| PERF-002 | Request-id alloc/copy per request | Performance | request-lifecycle | Low | INFERRED | Open |
| PERF-003 | Request-id dedupe blocked by mutable contract | Performance | request-lifecycle | Low | HYPOTHESIS | Open |
| PERF-004 | Router params clone on match | Performance | routing | Medium | INFERRED | Open |
| HTTP-001 | Allow header unconditional push/possible duplication | HTTP | networking-and-http | Low | INFERRED | Open |
| HTTP-002 | Streamed one-slot lane + repricing | Strength | networking-and-http | — | VERIFIED | Confirmed |
| MEM-001 | Extension pricing best-effort by design | Memory | memory-management | Medium | INFERRED | Open |
| CONC-001 | Scheduler integration present, real-path gain unproven | Concurrency | concurrency-and-scheduling | Medium | HYPOTHESIS | Open |
| CONC-002 | Mutex<SchedulerEngine> single lock | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open |
| CONC-003 | No worker-local state sharding | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open |
| CONC-004 | Handler inline on connection task blocks keep-alive | Concurrency | concurrency-and-scheduling | Medium | INFERRED | Open |
| ROUTER-001 | Uncompressed segment trie by design | Routing | routing | Low | INFERRED | Open |
| ROUTER-002 | Router params clone on match (see PERF-004) | Routing | routing | Medium | INFERRED | Open |
| WS-001 | WebSocket upgrade sentinel indirection | WebSocket | websocket | Low | INFERRED | Open |
| WS-002 | WsHandlerFn returns () — no post-upgrade response | WebSocket | websocket | Low | INFERRED | Open |
| WS-003 | Separate ws_handlers from HTTP handlers | WebSocket | websocket | Low | INFERRED | Open |
| DX-001 | Handler/extractor arity limited (4 args) | DX | middleware | High | VERIFIED | Open |
| DX-002 | No derive macro for custom extractors | DX | middleware | Medium | INFERRED | Open |
| DX-003 | Middleware is type-erased (Arc<dyn Fn>) | DX | middleware | Medium | INFERRED | Open |
| SEC-001 | Parser/limits smuggling/budget posture | Strength | networking-and-http | — | VERIFIED | Confirmed |
| NET-001 | Classify() uses 25ms sleep granularity | Networking | networking-and-http | Low | INFERRED | Open |

## Strength findings (positive, confirmed)

| ID | Title | Evidence | Source |
|---|---|---|---|
| SEC-001 | Request smuggling resistance (duplicate CL, TE+CL, duplicate Host, obfuscated TE) | VERIFIED | `http/src/parser.rs:389-448, 403-417` |
| HTTP-002 | One-slot streamed body lane with true backpressure | VERIFIED | `request_body.rs`, `body_pump.rs` |
| — | HeaderStore: contiguous values + interned names | VERIFIED | `app.rs:373-543` |
| — | write_http1_to() sole framing authority | VERIFIED | `http/src/response.rs:413-511` |
| — | Thread-local Date cache (1/sec/thread) | VERIFIED | `http/src/response.rs:728-751` |
| — | poll_catching_unwind panic isolation | VERIFIED | `serve.rs:1201-1210` |
| — | IntoResponseError explicit status contract | VERIFIED | `app.rs:159-202` |
| — | Connection memory budget with per-chunk re-pricing | VERIFIED | `scheduling.rs:61-92`, `body_pump.rs:297-312` |

## Cross-references

- PERF-004 = ROUTER-002 (same finding, different categories)
- CONC-002 relates to MEM-001 (lock contention + memory pricing)
- WS-001 relates to HTTP-002 (both use sentinel/lane patterns)
- DX-001 relates to ROUTER-004 (arity limits both handler and extraction)

## Related documents

- [hamza-findings-confirmed-issues.md](hamza-findings-confirmed-issues.md)
- [hamza-findings-potential-issues.md](hamza-findings-potential-issues.md)
- [hamza-findings-cross-framework-insights.md](hamza-findings-cross-framework-insights.md)
- [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md)
