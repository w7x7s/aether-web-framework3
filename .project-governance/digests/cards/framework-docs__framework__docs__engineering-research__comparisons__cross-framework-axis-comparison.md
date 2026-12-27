# 1) Dispatch / handler model

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md`
- role: framework-docs / kind: markdown / status: dated
- size: 3.4 KiB, 49 line(s), sha256 `238fd1a949e6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Cross-framework axis comparison (consolidated, source evidence / no measurements) - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:1`

## Headings

- ## 1) Dispatch / handler model
- ## 2) Routing
- ## 3) Request extraction / body
- ## 4) Response / headers / framing
- ## 5) Runtime / concurrency / scheduling
- ## 6) Security
- ## 7) Benchmarks

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:1`

﻿# Cross-framework axis comparison (consolidated, source evidence / no measurements) - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:1`

### 1) Dispatch / handler model - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:3`

- **Aether**: concrete dispatch in `aether/src/serve.rs` + `Handler` wrappers in `aether/src/handler.rs`; clones handler entry per dispatch (PERF-001). Simple, auditable. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:4`

- **Axum**: Tower service/layer composition; handler traits/extractors over service stack. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:5`

- **Actix**: service factory + handler service; extractors from `HttpRequest`/payload. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:6`

- **ntex/Xitca**: service-composition models, generic typed services. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:7`

- **Rocket**: route handler trait objects + lifecycle/fairings. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:8`

- **Drogon/Oat++/uWS/Cinatra/facil**: framework-specific dispatch (C++ object/callback/event-loop models; facil C handler model).
**Decision:** keep Aether concrete dispatch; fix PERF-001; reject heavy service/object indirection unless needed. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:9`

### 2) Routing - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:12`

- **Aether**: segment trie (`router/src/trie.rs`), method bitmask, static > param > wildcard precedence, params copied into small map (PERF-004). No regex. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:13`

- **Axum**: `matchit` radix router. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:14`

- **Actix**: `ResourceDef` / router composition. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:15`

- **Xitca**: `matchit`-like/tree router (`xitca-router`). - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:16`

- **Rocket**: route table + ranking/forwarding semantics. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:17`

- **C/C++**: varies (Drogon internal routers/controllers, Cinatra router, Oat++ router, uWS routing tree, facil http routing glue).
**Decision:** keep Aether router; optimize param ownership; add tests for Allow/405 behavior. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:18`

### 3) Request extraction / body - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:21`

- **Aether**: split `FromRequestParts`/`FromRequest` (`aether/src/extract.rs`) enforces body-consumption boundary; request body buffered/stream lane (`request_body.rs`, `body_pump.rs`). - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:22`

- **Axum**: similar split; mature extractor ecosystem. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:23`

- **Actix/ntex**: FromRequest over request+payload. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:24`

- **Xitca**: service/request abstractions with typed extraction patterns. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:25`

- **Rocket**: guards/data guards with outcome semantics.
**Decision:** keep Aether split (good safety/clarity). Borrow ergonomics only. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:26`

### 4) Response / headers / framing - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:29`

- **Aether**: `Response::write_http1_to` central framing (`http/src/response.rs`); post-process in `serve.rs` adds Date/X-Request-ID/content-type defaults and manages body streaming. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:30`

- **Axum/Actix**: response types integrated with service stacks. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:31`

- **facil/Drogon/uWS**: framework-specific response writers.
**Decision:** keep central writer; fix Allow insertion rule (HTTP-001); preserve no-body invariants. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:32`

### 5) Runtime / concurrency / scheduling - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:35`

- **Aether**: Tokio runtime (`aether-runtime` legacy prototype exists; production path in `aether/src`). Optional deterministic scheduler (`aether-scheduler`) integrated via `scheduling.rs`. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:36`

- **Axum/Actix/ntex/Xitca/Rocket**: Tokio/service ecosystems (different abstractions). - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:37`

- **Oat++**: thread/connection handler model (observed header-level evidence). - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:38`

- **uWS**: event-loop/native performance-focused architecture.
**Decision:** keep Tokio + explicit runtime; keep scheduler optional; no thread-per-connection. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:39`

### 6) Security - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:42`

- **Aether**: parser limits/smuggling checks, host validation, forwarded trust, CORS, rate limit, auth/JWT/CSRF/cookie/CSP primitives, TLS/rustls. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:43`

- **Others**: vary widely; some delegate to middleware/proxies.
**Decision:** Aether has strong baseline; improve rate-limit scaling and keep fail-closed invariants. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:44`

### 7) Benchmarks - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:47`

- Existing comparator/micro/simulator evidence is narrow. No new measurements run.
**Decision:** treat perf claims as unproven until reproducible A/B with raw artifacts. - `framework/docs/engineering-research/comparisons/cross-framework-axis-comparison.md:48`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| 1) Dispatch / handler model | 3 | 7 |
| 2) Routing | 12 | 7 |
| 3) Request extraction / body | 21 | 6 |
| 4) Response / headers / framing | 29 | 4 |
| 5) Runtime / concurrency / scheduling | 35 | 5 |
| 6) Security | 42 | 3 |
| 7) Benchmarks | 47 | 2 |

per-file cap: 577 quoted decision lines

