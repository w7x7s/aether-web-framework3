# hamza-rust-frameworks-xitca-web — Xitca-web

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.3 KiB, 74 line(s), sha256 `e3caf8626233`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** DOCUMENTED / INFERRED (source partially inspected — lib.rs module docs) **Source:** `C:\tmp\xitca-src\web\src/lib.rs` (workspace includes: http, http-body, http-encoding, http-file, http-ws, router, server, service, io, tokio-uring, unsafe_collection) - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:3`

## Headings

- # hamza-rust-frameworks-xitca-web — Xitca-web
- ## 1. Architecture philosophy
- ## 2. Key patterns
- ### Zero-copy extractors
- ### Zero-cost service tree
- ### App
- ## 3. Feature highlights
- ## 4. Comparison with Aether
- ## 5. Lessons for Aether
- ## 6. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-xitca-web — Xitca-web - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** DOCUMENTED / INFERRED (source partially inspected — lib.rs module docs)
**Source:** `C:\tmp\xitca-src\web\src/lib.rs` (workspace includes: http, http-body, http-encoding, http-file, http-ws, router, server, service, io, tokio-uring, unsafe_collection) - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:8`

Xitca-web is a web framework focused on **memory efficiency, composability, and fast compile time**. Feature flags for HTTP/1, HTTP/2, HTTP/3 (QUIC), io-uring, TLS (openssl/rustls), extractors, compression, static files, middleware, and codegen. - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:10`

### Zero-copy extractors - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:14`

- `PathRef<'_>` — borrows HTTP request's path string as reference without copying - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:15`

- `LazyJson<User<'_>>` — lazily deserializes JSON with zero-copy `&str` - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:16`

- "Almost all magic extract types in xitca-web utilize zero copy to avoid unnecessary memory copy" - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:17`

### Zero-cost service tree - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:19`

- `handler_service()` — wraps handlers as services - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:20`

- `ServiceExt::enclosed_fn` — async function as middleware, unboxed and potentially inlined - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:21`

- `ServiceExt::enclosed` — type impl `Service` trait as middleware, unboxed and inlined - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:22`

- "efficient binary code with less memory allocation" - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:23`

### 5. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:57`

- **Adopt**: Zero-copy path/JSON extractors — Aether's `param()` returns `&str` from `HashMap`, but could borrow directly from path buffer - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:59`

- **Adopt**: Unboxed middleware (`enclosed_fn`/`enclosed`) — Aether's `Arc<dyn Fn>` boxes every middleware; generic/monomorphized middleware could reduce allocations - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:60`

- **Adopt**: HTTP/3 (QUIC) — Aether does not have QUIC - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:61`

- **Combine**: Xitca's zero-cost service + Axum's tower compatibility — Aether could have monomorphized middleware with tower interop - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:62`

### 6. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:64`

- Xitca's router implementation (`router/` crate) not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:66`

- Xitca's HTTP/1.1 and HTTP/2 server implementation not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:67`

- Xitca's body handling (streaming vs buffered) not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:68`

- Xitca's connection management and backpressure not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:69`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:71`

- PERF-004: router params clone on match (Aether — Xitca's `PathRef` borrows instead) - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:73`

- DX-001: handler arity limited (Aether — Xitca uses `handler_service` with flexible args) - `framework/docs/engineering-research/hamza-rust-frameworks-xitca-web.md:74`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-xitca-web — Xitca-web | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns | 12 | 0 |
| Zero-copy extractors | 14 | 3 |
| Zero-cost service tree | 19 | 4 |
| App | 25 | 0 |
| 3. Feature highlights | 35 | 0 |
| 4. Comparison with Aether | 47 | 0 |
| 5. Lessons for Aether | 57 | 4 |
| 6. Open questions | 64 | 4 |
| Related findings | 71 | 2 |

per-file cap: 577 quoted decision lines

