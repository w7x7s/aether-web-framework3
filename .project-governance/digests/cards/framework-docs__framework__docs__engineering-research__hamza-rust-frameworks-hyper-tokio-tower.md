# hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.3 KiB, 81 line(s), sha256 `28d07cda1981`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** DOCUMENTED / INFERRED (underlying dependencies, not yet deep-inspected in source) **Source:** Documentation references in Aether source; registry crates present - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:3`

## Headings

- # hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes
- ## 1. Hyper
- ## 2. Tokio
- ## 3. Tower
- ## 4. Bytes
- ## 5. mio
- ## 6. h2
- ## 7. Comparison with Aether's usage
- ## 8. Lessons for Aether
- ## 9. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** DOCUMENTED / INFERRED (underlying dependencies, not yet deep-inspected in source)
**Source:** Documentation references in Aether source; registry crates present - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:3`

### 1. Hyper - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:8`

Key concepts: - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:12`

- `Request<Body>`, `Response<Body>` — HTTP types - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:13`

- `Body` — streaming body type - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:14`

- `Server` — HTTP server over a `TcpListener` - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:15`

- `conn::Builder` — connection building - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:16`

### 2. Tokio - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:18`

- `TcpListener`, `TcpStream` — TCP networking - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:21`

- `time::sleep`, `time::sleep_until` — timers/deadlines - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:22`

- `signal` — OS signals (Ctrl+C, etc.) - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:23`

- `spawn` — task spawning - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:24`

- `sync::Mutex`, `sync::Notify` — synchronization - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:25`

- `select!` — multi-source async selection - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:26`

Aether uses Tokio directly (`tokio::net::TcpListener`, `tokio::time::sleep`, `tokio::signal`). - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:28`

### 3. Tower - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:30`

Service abstraction for middleware composition: - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:32`

- `Service` trait — `poll_ready`/`call`, async, backpressure-aware - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:33`

- `Layer` — transforms `Service` into another `Service` - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:34`

- `ServiceBuilder` — composes layers - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:35`

- Axum uses tower for middleware (no built-in middleware system) - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:36`

### 4. Bytes - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:38`

`Bytes` / `BytesMut` — reference-counted byte buffers: - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:40`

- `Bytes::from_static()` — zero-copy for `&'static [u8]` - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:41`

- `Bytes::from(Vec)` — takes ownership, no copy - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:42`

- `Bytes::copy_from_slice()` — copies data - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:43`

- `BytesMut` — mutable buffer, `freeze()` converts to `Bytes` - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:44`

- Used by Aether for `RequestContext.body`, `Response.body`, `BodyWriter` lane chunks - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:45`

### 5. mio - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:47`

Low-level IO abstraction used by Tokio internally. Provides epoll (Linux), kqueue (BSD/macOS), IOCP (Windows). - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:49`

### 6. h2 - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:51`

HTTP/2 implementation. Provides HTTP/2 framing over bytes. Used by hyper for HTTP/2 server support. - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:53`

### 8. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:66`

- **Adopt**: Tower `Service`/`Layer` for middleware — would give Aether access to tower-http ecosystem (trace, compression, timeout, CORS) - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:68`

- **Adopt**: Hyper delegation — Aether's own server is more complex; delegating to hyper could reduce maintenance - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:69`

- **Combine**: Tower middleware + Aether's connection memory budget — Aether could keep its budget layer as a tower middleware - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:70`

### 9. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:72`

- Why did Aether choose its own server over hyper? - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:74`

- Is tower considered for middleware? - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:75`

- Is h2 used for HTTP/2 or is it a custom implementation? - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:76`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:78`

- ARCH-002: runtime crate legacy prototype (Aether uses Tokio directly) - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:80`

- CONC-002: `Mutex<SchedulerEngine>` single lock (tower's `Service` has `poll_ready` backpressure instead) - `framework/docs/engineering-research/hamza-rust-frameworks-hyper-tokio-tower.md:81`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes | 1 | 4 |
| 1. Hyper | 8 | 5 |
| 2. Tokio | 18 | 7 |
| 3. Tower | 30 | 5 |
| 4. Bytes | 38 | 6 |
| 5. mio | 47 | 1 |
| 6. h2 | 51 | 1 |
| 7. Comparison with Aether's usage | 55 | 0 |
| 8. Lessons for Aether | 66 | 3 |
| 9. Open questions | 72 | 3 |
| Related findings | 78 | 2 |

per-file cap: 577 quoted decision lines

