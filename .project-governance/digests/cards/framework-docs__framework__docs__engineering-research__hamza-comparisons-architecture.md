# hamza-comparisons-architecture — Architecture Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-architecture.md`
- role: framework-docs / kind: markdown / status: dated
- size: 4.2 KiB, 66 line(s), sha256 `806c9181a4d3`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (synthesis of source inspections) **Sources:** hamza-aether-architecture.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-architecture.md:3`

## Headings

- # hamza-comparisons-architecture — Architecture Comparison
- ## 1. Application initialization and lifecycle
- ## 2. TCP listener and connection acceptance
- ## 3. State management
- ## 4. Cross-cutting architectural insights
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-architecture — Architecture Comparison - `framework/docs/engineering-research/hamza-comparisons-architecture.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (synthesis of source inspections)
**Sources:** hamza-aether-architecture.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-architecture.md:3`

### 1. Application initialization and lifecycle - `framework/docs/engineering-research/hamza-comparisons-architecture.md:8`

**Aether position:** Custom `AetherServer` + transport classifier gives full control over protocol selection (h1/h2/TLS on one port), but more maintenance burden than delegating to hyper (Axum) or actix-server (Actix). - `framework/docs/engineering-research/hamza-comparisons-architecture.md:25`

### 2. TCP listener and connection acceptance - `framework/docs/engineering-research/hamza-comparisons-architecture.md:27`

**Aether position:** Peek-based protocol classifier (`transport.rs:304`) is a strength — non-consuming, supports h1/h2/TLS on one port. Bounded by `CLASSIFY_RETRY_LIMIT=4` (100ms max). - `framework/docs/engineering-research/hamza-comparisons-architecture.md:40`

### 3. State management - `framework/docs/engineering-research/hamza-comparisons-architecture.md:42`

**Aether weakness:** Single global `HashMap` with `TypeId` downcast — no sharding, potential contention. Axum/Actix typed state is faster and safer. - `framework/docs/engineering-research/hamza-comparisons-architecture.md:53`

### 4. Cross-cutting architectural insights - `framework/docs/engineering-research/hamza-comparisons-architecture.md:55`

- **Axum + ntex: Composable service architecture** — Axum's tower `Service` + ntex's service chain/pipeline show that middleware should be `Service`-compatible, not custom closures. - `framework/docs/engineering-research/hamza-comparisons-architecture.md:57`

- **Actix + Tokio: Worker-local state without abandoning Tokio** — Actix's `HttpServer::new(|| App::new())` factory creates one app per worker, enabling worker-local state. Aether's single global `AppStateContainer` misses this opportunity. - `framework/docs/engineering-research/hamza-comparisons-architecture.md:58`

- **Xitca + Hyper: Efficient request representation** — Xitca's zero-copy `PathRef`/`LazyJson` borrow from request buffer; Aether's parser borrows but `RequestContext.body` is owned `Bytes`. - `framework/docs/engineering-research/hamza-comparisons-architecture.md:59`

- **Drogon + Cinatra: Connection lifecycle** — Drogon's explicit thread count + event loop pool; Cinatra's ASIO-based async. Aether uses Tokio which abstracts both. - `framework/docs/engineering-research/hamza-comparisons-architecture.md:60`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-architecture.md:62`

- ARCH-001: large app/serve files - `framework/docs/engineering-research/hamza-comparisons-architecture.md:64`

- ARCH-002: runtime crate legacy prototype - `framework/docs/engineering-research/hamza-comparisons-architecture.md:65`

- CONC-003: no worker-local state sharding - `framework/docs/engineering-research/hamza-comparisons-architecture.md:66`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-architecture — Architecture Comparison | 1 | 4 |
| 1. Application initialization and lifecycle | 8 | 1 |
| 2. TCP listener and connection acceptance | 27 | 1 |
| 3. State management | 42 | 1 |
| 4. Cross-cutting architectural insights | 55 | 4 |
| Related findings | 62 | 3 |

per-file cap: 577 quoted decision lines

