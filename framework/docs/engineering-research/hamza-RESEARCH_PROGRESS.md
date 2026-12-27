# hamza-RESEARCH_PROGRESS — Checkpoint Tracking

**Author:** hamza awad
**Mission:** Aether engineering research (read-only, documentation only)
**Last updated:** 2026-12-19

## Mission constraints (active)

- Research/analysis only. No implementation.
- Only allowed writes: `framework/docs/engineering-research/**`.
- No source/config/test/benchmark/git-history changes.

## Phase status (final)

| Phase | Status | Evidence |
|---|---|---|
| 1. Aether baseline | COMPLETE | lib.rs, app.rs, serve.rs, transport.rs, handler.rs, scheduling.rs, body_pump.rs, request_body.rs, config.rs, http/parser.rs, http/response.rs, http/limits.rs deep-read |
| 2. Rust framework investigation | COMPLETE | axum, actix-web, actix-http, ntex, xitca-web, rocket, hyper/tokio/tower inspected |
| 3. C/C++ investigation | COMPLETE | drogon, cinatra, oatpp, uwebsockets, facil.io, facil-cstl inspected |
| 4. Underlying tech investigation | COMPLETE | Hyper/Tokio/Tower/Bytes/mio/h2 context documented |
| 5. Cross-framework comparison | COMPLETE | 8 comparison docs (architecture, memory, concurrency, http/networking, routing, middleware, websocket, DX) |
| 6. Performance/architecture evaluation | COMPLETE (no measurements) | No benchmarks run; all perf claims INFERRED/HYPOTHESIS |
| 7. Recommendations/roadmap | COMPLETE | improvement-roadmap, alternative-designs, prioritization, validation-strategy |
| 8. Documentation consolidation | COMPLETE | 47 hamza-*.md files in engineering-research/ |

## Inspected (this project)

### Governance
- AGENTS.md, `.project-governance/SYSTEM_PROMPT.md`, OWNER_VISION.md, OWNER_PROFILE.md, WORKING_CONTEXT.md, WISDOM.md, notes/skills-recurring.md, CHECKLISTS.md

### Aether manifests
- `framework/Cargo.toml`, `aether/Cargo.toml`, `http/Cargo.toml`

### Aether source deep-read
- `aether/src/lib.rs` — public surface, RequestParts, HeaderStore, RequestContext, IntoResponse/IntoResponseError
- `aether/src/app.rs` — AetherApp, request-id generation, INTERNED_FIELD_NAMES, middleware entry, chain wrapping
- `aether/src/serve.rs` — ServiceCore, serve(), dispatch(), PeerWatch, ReadAheadWatch, post_process(), OwnedRoute
- `aether/src/transport.rs` — Stream enum, establish(), classify(), Greeting, peek-based classifier
- `aether/src/handler.rs` — Handler trait, HandlerEntry Sync/Async, arity up to 4 args
- `aether/src/scheduling.rs` — SchedulingLayer, AdmissionGuard, QueueToken, run_slices(), memory budget
- `aether/src/body_pump.rs` — Http1Body pump, one-slot lane backpressure, re-pricing
- `aether/src/request_body.rs` — RequestBody, BodyWriter, Lane (one-slot), BodyError
- `aether/src/config.rs` — AetherConfig, env loading, defaults
- `http/src/parser.rs` — httparse-based RequestView, ChunkedBodyDecoder, CL/TE smuggling guards
- `http/src/response.rs` — Response, BodyStream, write_http1_to, canonical_reason, thread-local date cache
- `http/src/limits.rs` — ServerLimits defaults, wire budget

## Reference projects inspected

| Project | Path | Status |
|---|---|---|
| axum 0.8.9 | `.cargo/registry/src/.../axum-0.8.9\` | Deep-read |
| actix-web 4.17.0 | `.cargo/registry/src/.../actix-web-4.17.0\` | Deep-read |
| actix-http 3.19.0 | `.cargo/registry/src/.../actix-http-3.19.0\` | Deep-read |
| ntex | `C:\tmp\ntex-src\` | Inspected |
| xitca-web | `C:\tmp\xitca-src\` | Inspected |
| rocket | `C:\tmp\rocket-src\` | Inspected |
| drogon | `C:\tmp\drogon-src\` | Inspected |
| cinatra | `C:\tmp\cinatra-src\` | Inspected |
| oatpp | `C:\tmp\oatpp-src\` | Inspected |
| uWebSockets | `C:\tmp\uwebsockets-src\` | Inspected |
| facil.io | `C:\tmp\facil-io-src\` | Inspected |
| facil.io 0.7.x | `C:\tmp\facil-io-07x-src\` | Inspected |
| facil-cstl | `C:\tmp\facil-cstl-src\` | Inspected |

## Findings register (final)

| ID | Title | Subsystem | Severity | Evidence | Status |
|---|---|---|---|---|---|
| ARCH-001 | Large app/serve files | architecture | Medium | INFERRED | Open |
| ARCH-002 | Runtime crate legacy prototype | architecture | Medium | INFERRED | Open |
| PERF-001 | Handler clone in dispatch | request-lifecycle | Low | INFERRED | Open |
| PERF-002 | Request-id alloc/copy per request | request-lifecycle | Low | INFERRED | Open |
| PERF-003 | Request-id dedupe blocked | request-lifecycle | Low | HYPOTHESIS | Open |
| PERF-004 | Router params clone on match | routing | Medium | INFERRED | Open |
| HTTP-001 | Allow header duplication | networking-and-http | Low | INFERRED | Open |
| HTTP-002 | Streamed one-slot lane | networking-and-http | — | VERIFIED | Confirmed (strength) |
| MEM-001 | Extension pricing best-effort | memory-management | Medium | INFERRED | Open |
| CONC-001 | Scheduler gain unproven | concurrency-and-scheduling | Medium | HYPOTHESIS | Open |
| CONC-002 | Mutex<SchedulerEngine> single lock | concurrency-and-scheduling | Medium | INFERRED | Open |
| CONC-003 | No worker-local state sharding | concurrency-and-scheduling | Medium | INFERRED | Open |
| CONC-004 | Handler inline blocks keep-alive | concurrency-and-scheduling | Medium | INFERRED | Open |
| ROUTER-001 | Uncompressed segment trie | routing | Low | INFERRED | Open |
| ROUTER-002 | Router params clone (dup of PERF-004) | routing | Medium | INFERRED | Open |
| WS-001 | WebSocket upgrade sentinel | websocket | Low | INFERRED | Open |
| WS-002 | WsHandlerFn returns () | websocket | Low | INFERRED | Open |
| WS-003 | Separate ws_handlers map | websocket | Low | INFERRED | Open |
| DX-001 | Handler arity limited to 4 | middleware | High | VERIFIED | Open |
| DX-002 | No derive macros for extractors | middleware | Medium | INFERRED | Open |
| DX-003 | Middleware type-erased Arc<dyn Fn> | middleware | Medium | INFERRED | Open |
| SEC-001 | Parser smuggling resistance | networking-and-http | — | VERIFIED | Confirmed (strength) |
| NET-001 | classify() 25ms sleep | networking-and-http | Low | INFERRED | Open |

**Strength findings confirmed:** SEC-001, HTTP-002

## Recommendations (final)

**16 recommendations across 5 phases:**

- **Phase 1 (DX):** R-DX-001 (Handler arity macros), R-DX-002 (derive macros), R-DX-003 (unify ws_handlers)
- **Phase 2 (Perf/Concurrency):** R-PERF-001 (zero-copy params), R-PERF-002 (lazy request-id), R-CONC-001 (shard scheduler), R-CONC-002 (worker-local state), R-CONC-003 (spawn slow handlers)
- **Phase 3 (Memory/HTTP):** R-MEM-001 (mandatory heap declaration), R-HTTP-001 (Allow dedupe), R-MEM-002 (Vec doubling audit)
- **Phase 4 (Architecture):** R-ARCH-001 (split app/serve files), R-ARCH-002 (runtime/ crate fate)
- **Phase 5 (WS/Networking):** R-WS-001 (remove sentinel), R-NET-001 (readiness classify), R-NET-002 (TLS shutdown audit)

**Top priority:** R-HTTP-001, R-PERF-002, R-MEM-002, R-ARCH-001, R-NET-002 (quick wins, low risk)

## Benchmark status

**No benchmarks have been run.** All performance claims are INFERRED/HYPOTHESIS.

- `hamza-benchmarks-benchmark-audit.md` — confirms no benchmark infrastructure exists
- `hamza-benchmarks-benchmark-proposals.md` — 12 proposed benchmarks (BP-001 to BP-012)
- `hamza-benchmarks-benchmark-results.md` — empty placeholder awaiting execution

## Last completed research checkpoint

2026-12-19: All 47 hamza-*.md documentation files complete across 8 categories plus hamza-common-architectures-across-frameworks.md and hamza-strategic-redesign-roadmap.md (strategic redesign plan with cross-language policy, 21 proposals across 6 phases, evaluation framework, and verification requirements).

## Next recommended action

Present findings to owner for review. Owner must approve before any implementation:
- R-MEM-001 (breaking API change to `insert_extension_sized`)
- R-ARCH-002 (remove vs complete runtime/)
- R-DX-001 / R-DX-002 (public API changes)
- R-CONC-001 / R-CONC-002 (architecture changes, require benchmark validation first)

## Documentation tree (45 files)

Root: `framework/docs/engineering-research/`

- hamza-README.md
- hamza-RESEARCH_INDEX.md
- hamza-RESEARCH_PROGRESS.md
- hamza-EXECUTIVE_SUMMARY.md
- hamza-aether-*.md (9 subsystem docs)
- hamza-rust-frameworks-*.md (6 framework docs)
- hamza-cpp-frameworks-*.md (4 framework docs)
- hamza-c-libraries-*.md (3 library docs)
- hamza-comparisons-*.md (8 comparison docs)
- hamza-findings-*.md (4 docs: register, confirmed, potential, cross-framework)
- hamza-recommendations-*.md (4 docs: roadmap, alternatives, prioritization, validation)
- hamza-benchmarks-*.md (3 docs: audit, proposals, results)
- hamza-common-architectures-across-frameworks.md (universal abstractions present in every framework)
- hamza-strategic-redesign-roadmap.md (strategic redesign plan: cross-language policy, 21 proposals across 6 phases, evaluation framework, verification requirements)
