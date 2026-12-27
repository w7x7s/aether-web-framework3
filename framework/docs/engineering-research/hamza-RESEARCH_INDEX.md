# hamza-RESEARCH_INDEX — Central Navigation

**Author:** hamza awad
**Date:** 2026-12-19
**Mission status:** Phase 1 (Aether baseline) deep-read in progress; phases 2-8 pending

## Core tracking

| Document | Purpose |
|---|---|
| [hamza-README.md](hamza-README.md) | Mission scope, write restrictions, evidence classes, resume procedure |
| [hamza-RESEARCH_INDEX.md](hamza-RESEARCH_INDEX.md) | This file — document map |
| [hamza-RESEARCH_PROGRESS.md](hamza-RESEARCH_PROGRESS.md) | Checkpoints, phase status, pending work |
| [hamza-EXECUTIVE_SUMMARY.md](hamza-EXECUTIVE_SUMMARY.md) | Overall assessment of Aether |

## Aether baseline

| Document | Subsystem |
|---|---|
| [hamza-aether-architecture.md](hamza-aether-architecture.md) | Application init, lifecycle, structural layout |
| [hamza-aether-request-lifecycle.md](hamza-aether-request-lifecycle.md) | TCP accept → routing → dispatch → response |
| [hamza-aether-memory-management.md](hamza-aether-memory-management.md) | Buffers, arena, extensions, HeaderStore, pricing |
| [hamza-aether-routing.md](hamza-aether-routing.md) | RadixRouter, route matching, params, OPTIONS/HEAD |
| [hamza-aether-concurrency-and-scheduling.md](hamza-aether-concurrency-and-scheduling.md) | Tokio runtime, worker arch, SchedulingLayer, admission |
| [hamza-aether-middleware.md](hamza-aether-middleware.md) | Middleware chain, extractors, guards, typed errors |
| [hamza-aether-networking-and-http.md](hamza-aether-networking-and-http.md) | Transport, classifier, HTTP parser, response writer |
| [hamza-aether-websocket.md](hamza-aether-websocket.md) | WebSocket handshake, upgrade, lifecycle |
| [hamza-aether-performance-analysis.md](hamza-aether-performance-analysis.md) | Bottlenecks, allocation patterns, cache locality |

## Reference frameworks

### Rust

| Document | Project |
|---|---|
| [hamza-rust-frameworks-axum.md](hamza-rust-frameworks-axum.md) | Axum 0.8.9 + axum-core 0.5.6 |
| [hamza-rust-frameworks-actix-web.md](hamza-rust-frameworks-actix-web.md) | Actix Web 4.17.0 + actix-http 3.19.0 |
| [hamza-rust-frameworks-ntex.md](hamza-rust-frameworks-ntex.md) | ntex |
| [hamza-rust-frameworks-xitca-web.md](hamza-rust-frameworks-xitca-web.md) | Xitca-web |
| [hamza-rust-frameworks-rocket.md](hamza-rust-frameworks-rocket.md) | Rocket |
| [hamza-rust-frameworks-hyper-tokio-tower.md](hamza-rust-frameworks-hyper-tokio-tower.md) | Hyper, Tokio, Tower, Bytes |

### C++

| Document | Project |
|---|---|
| [hamza-cpp-frameworks-drogon.md](hamza-cpp-frameworks-drogon.md) | Drogon |
| [hamza-cpp-frameworks-cinatra.md](hamza-cpp-frameworks-cinatra.md) | Cinatra |
| [hamza-cpp-frameworks-oatpp.md](hamza-cpp-frameworks-oatpp.md) | Oat++ |
| [hamza-cpp-frameworks-uwebsockets.md](hamza-cpp-frameworks-uwebsockets.md) | uWebSockets |

### C

| Document | Project |
|---|---|
| [hamza-c-libraries-facil-io.md](hamza-c-libraries-facil-io.md) | facil.io (wrapper/documentation repo) |
| [hamza-c-libraries-facil-io-07x.md](hamza-c-libraries-facil-io-07x.md) | facil.io 0.7.x |
| [hamza-c-libraries-facil-cstl-08x.md](hamza-c-libraries-facil-cstl-08x.md) | facil.io CSTL 0.8.x |

## Cross-cutting comparisons

| Document | Topic |
|---|---|
| [hamza-comparisons-architecture.md](hamza-comparisons-architecture.md) | Architecture comparison |
| [hamza-comparisons-memory-and-allocation.md](hamza-comparisons-memory-and-allocation.md) | Memory and allocation |
| [hamza-comparisons-concurrency-and-scheduling.md](hamza-comparisons-concurrency-and-scheduling.md) | Concurrency and scheduling |
| [hamza-comparisons-http-and-networking.md](hamza-comparisons-http-and-networking.md) | HTTP and networking |
| [hamza-comparisons-routing.md](hamza-comparisons-routing.md) | Routing algorithms |
| [hamza-comparisons-middleware.md](hamza-comparisons-middleware.md) | Middleware architecture |
| [hamza-comparisons-websocket.md](hamza-comparisons-websocket.md) | WebSocket |
| [hamza-comparisons-developer-experience.md](hamza-comparisons-developer-experience.md) | Developer experience |

## Findings / recommendations / benchmarks

| Document | Purpose |
|---|---|
| [hamza-findings-findings-register.md](hamza-findings-findings-register.md) | Full findings register with IDs |
| [hamza-findings-confirmed-issues.md](hamza-findings-confirmed-issues.md) | Confirmed issues |
| [hamza-findings-potential-issues.md](hamza-findings-potential-issues.md) | Potential/hypothesis issues |
| [hamza-findings-cross-framework-insights.md](hamza-findings-cross-framework-insights.md) | Cross-framework insights |
| [hamza-recommendations-improvement-roadmap.md](hamza-recommendations-improvement-roadmap.md) | Improvement roadmap |
| [hamza-recommendations-alternative-designs.md](hamza-recommendations-alternative-designs.md) | Alternative designs |
| [hamza-recommendations-prioritization.md](hamza-recommendations-prioritization.md) | Prioritization |
| [hamza-recommendations-validation-strategy.md](hamza-recommendations-validation-strategy.md) | Validation strategy |
| [hamza-benchmarks-benchmark-audit.md](hamza-benchmarks-benchmark-audit.md) | Benchmark audit |
| [hamza-benchmarks-benchmark-proposals.md](hamza-benchmarks-benchmark-proposals.md) | Benchmark proposals |
| [hamza-benchmarks-benchmark-results.md](hamza-benchmarks-benchmark-results.md) | Benchmark results |

## Source locations inspected (evidence)

Aether source paths verified against the actual tree:

- `framework/aether/src/lib.rs` — public API, RequestParts, HeaderStore, RequestContext, IntoResponse/IntoResponseError
- `framework/aether/src/app.rs` — AetherApp, request-id generation, interned field names
- `framework/aether/src/serve.rs` — ServiceCore, serve(), dispatch(), PeerWatch, ReadAheadWatch
- `framework/aether/src/transport.rs` — Stream enum, establish(), classify(), Greeting
- `framework/aether/src/handler.rs` — Handler trait, HandlerEntry (Sync/Async), arity up to 4
- `framework/aether/src/scheduling.rs` — SchedulingLayer, AdmissionGuard, SliceProgress
- `framework/aether/src/body_pump.rs` — Http1Body pump, one-slot lane backpressure
- `framework/aether/src/request_body.rs` — RequestBody, BodyWriter, Lane, BodyError
- `framework/aether/src/config.rs` — AetherConfig, env loading, defaults
- `framework/http/src/parser.rs` — httparse-based parser, RequestView, ChunkedBodyDecoder, smuggling guards
- `framework/http/src/response.rs` — Response, BodyStream, write_http1_to, canonical_reason, date cache
- `framework/http/src/limits.rs` — ServerLimits defaults, wire budget math

## Reference project local paths

| Project | Path | Version |
|---|---|---|
| Axum | `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\axum-0.8.9\` | 0.8.9 |
| Axum Core | `...axum-core-0.5.6\` | 0.5.6 |
| Actix Web | `...actix-web-4.17.0\` | 4.17.0 |
| Actix HTTP | `...actix-http-3.19.0\` | 3.19.0 |
| ntex | `C:\tmp\ntex-src\` | — |
| Xitca-web | `C:\tmp\xitca-src\` | — |
| Rocket | `C:\tmp\rocket-src\` | — |
| Drogon | `C:\tmp\drogon-src\` | — |
| Cinatra | `C:\tmp\cinatra-src\` | — |
| Oat++ | `C:\tmp\oatpp-src\` | — |
| uWebSockets | `C:\tmp\uwebsockets-src\` | — |
| facil.io | `C:\tmp\facil-io-src\` | — |
| facil.io 0.7.x | `C:\tmp\facil-io-0.7x-src\` | 0.7.x |
| facil.io CSTL 0.8.x | `C:\tmp\facil-cstl-src\` | 0.8.x |
