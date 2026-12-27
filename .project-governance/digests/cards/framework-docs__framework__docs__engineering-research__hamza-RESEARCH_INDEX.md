# hamza-RESEARCH_INDEX — Central Navigation

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.1 KiB, 123 line(s), sha256 `abd67e371341`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Mission status:** Phase 1 (Aether baseline) deep-read in progress; phases 2-8 pending - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:3`

## Headings

- # hamza-RESEARCH_INDEX — Central Navigation
- ## Core tracking
- ## Aether baseline
- ## Reference frameworks
- ### Rust
- ### C++
- ### C
- ## Cross-cutting comparisons
- ## Findings / recommendations / benchmarks
- ## Source locations inspected (evidence)
- ## Reference project local paths

## Decision coverage (verbatim)

### hamza-RESEARCH_INDEX — Central Navigation - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Mission status:** Phase 1 (Aether baseline) deep-read in progress; phases 2-8 pending - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:3`

### Source locations inspected (evidence) - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:89`

Aether source paths verified against the actual tree: - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:91`

- `framework/aether/src/lib.rs` — public API, RequestParts, HeaderStore, RequestContext, IntoResponse/IntoResponseError - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:93`

- `framework/aether/src/app.rs` — AetherApp, request-id generation, interned field names - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:94`

- `framework/aether/src/serve.rs` — ServiceCore, serve(), dispatch(), PeerWatch, ReadAheadWatch - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:95`

- `framework/aether/src/transport.rs` — Stream enum, establish(), classify(), Greeting - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:96`

- `framework/aether/src/handler.rs` — Handler trait, HandlerEntry (Sync/Async), arity up to 4 - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:97`

- `framework/aether/src/scheduling.rs` — SchedulingLayer, AdmissionGuard, SliceProgress - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:98`

- `framework/aether/src/body_pump.rs` — Http1Body pump, one-slot lane backpressure - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:99`

- `framework/aether/src/request_body.rs` — RequestBody, BodyWriter, Lane, BodyError - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:100`

- `framework/aether/src/config.rs` — AetherConfig, env loading, defaults - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:101`

- `framework/http/src/parser.rs` — httparse-based parser, RequestView, ChunkedBodyDecoder, smuggling guards - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:102`

- `framework/http/src/response.rs` — Response, BodyStream, write_http1_to, canonical_reason, date cache - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:103`

- `framework/http/src/limits.rs` — ServerLimits defaults, wire budget math - `framework/docs/engineering-research/hamza-RESEARCH_INDEX.md:104`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-RESEARCH_INDEX — Central Navigation | 1 | 3 |
| Core tracking | 7 | 0 |
| Aether baseline | 16 | 0 |
| Reference frameworks | 30 | 0 |
| Rust | 32 | 0 |
| C++ | 43 | 0 |
| C | 52 | 0 |
| Cross-cutting comparisons | 60 | 0 |
| Findings / recommendations / benchmarks | 73 | 0 |
| Source locations inspected (evidence) | 89 | 13 |
| Reference project local paths | 106 | 0 |

per-file cap: 577 quoted decision lines

