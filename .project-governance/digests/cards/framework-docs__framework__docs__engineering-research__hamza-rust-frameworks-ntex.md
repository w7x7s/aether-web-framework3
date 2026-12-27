# hamza-rust-frameworks-ntex — ntex

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.7 KiB, 61 line(s), sha256 `ce1b1413bfe6`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected) **Source:** `C:\tmp\ntex-src\` (workspace: ntex, ntex-http, ntex-service, ntex-router, ntex-server, ntex-io, ntex-net, ntex-tls, ntex-util, ntex-bytes, ntex-codec, ntex-dispatcher, ntex-error, ntex-macros, ntex-rt) - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:3`

## Headings

- # hamza-rust-frameworks-ntex — ntex
- ## 1. Architecture philosophy
- ## 2. Key crates and patterns
- ### ntex-service
- ### ntex-router
- ### ntex-http
- ### ntex-server / ntex-io / ntex-net
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-rust-frameworks-ntex — ntex - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected)
**Source:** `C:\tmp\ntex-src\` (workspace: ntex, ntex-http, ntex-service, ntex-router, ntex-server, ntex-io, ntex-net, ntex-tls, ntex-util, ntex-bytes, ntex-codec, ntex-dispatcher, ntex-error, ntex-macros, ntex-rt) - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:8`

ntex is a modular Rust web framework ecosystem with crates for HTTP, IO, service, router, server, and TLS. Designed for composability — each concern is a separate crate. - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:10`

### ntex-service - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:14`

Service abstractions (`fn_service.rs`, `chain.rs`, `pipeline.rs`, `middleware.rs`, `ready.rs`): - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:15`

- `Service` trait — `call(&self, req) -> Future` - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:16`

- `fn_service` — wrap async functions as services - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:17`

- `chain` — service composition - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:18`

- `pipeline` — sequential service pipeline - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:19`

- `middleware` — middleware combinators - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:20`

### ntex-router - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:22`

`Router<T, U>` (`ntex-router/src/router.rs`): - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:23`

- `Tree`-based path matching (`tree::Tree`) - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:24`

- `ResourceId(u16)` — matched resource identifier - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:25`

- Resources matched in registration order, first match wins - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:26`

- `recognize()` / `recognize_mut()` — path matching - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:27`

- Case-insensitive option - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:28`

### ntex-http - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:30`

HTTP types: `body.rs`, `error.rs`, `header.rs`, `lib.rs`, `map.rs`, `serde.rs`, `value.rs`. - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:31`

### ntex-server / ntex-io / ntex-net - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:33`

Server, IO, and networking abstractions. - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:34`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:46`

- **Adopt**: Modular crate separation (service, router, http, io as separate crates) — Aether's workspace already has some separation but could be more modular - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:48`

- **Adopt**: `fn_service` pattern for wrapping closures as services — similar to Aether's `middleware_entry()` but more Service-trait-aligned - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:49`

- **Combine**: ntex's service chain + Axum's tower compatibility — Aether could adopt tower `Service` for middleware interoperability - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:50`

### 5. Open questions - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:52`

- ntex HTTP/1.1 and HTTP/2 implementation details not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:54`

- ntex body handling (buffered vs streamed) not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:55`

- ntex connection management and backpressure not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:56`

- ntex state management pattern not inspected - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:57`

### Related findings - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:59`

- Reference for composable service architecture (Axum + ntex combination direction) - `framework/docs/engineering-research/hamza-rust-frameworks-ntex.md:61`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-rust-frameworks-ntex — ntex | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key crates and patterns | 12 | 0 |
| ntex-service | 14 | 6 |
| ntex-router | 22 | 6 |
| ntex-http | 30 | 1 |
| ntex-server / ntex-io / ntex-net | 33 | 1 |
| 3. Comparison with Aether | 36 | 0 |
| 4. Lessons for Aether | 46 | 3 |
| 5. Open questions | 52 | 4 |
| Related findings | 59 | 1 |

per-file cap: 577 quoted decision lines

