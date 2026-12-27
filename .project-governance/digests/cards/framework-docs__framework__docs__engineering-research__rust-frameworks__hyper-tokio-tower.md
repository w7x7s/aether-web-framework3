# Scope (no measurements)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.1 KiB, 33 line(s), sha256 `603dae22102a`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- ﻿# Hyper / Tokio / Tower / Bytes / mio / h2 (Infra study - static source evidence) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:1`

## Headings

- ## Scope (no measurements)
- ## Tower `Service` contract (VERIFIED)
- ## Hyper (VERIFIED presence)
- ## Tokio
- ## h2
- ## Bytes
- ## mio / OS I/O (partial)
- ## Implications for Aether

## Key lines (verbatim)

- [decision] Any hyper/tower adoption must be measured against current custom HTTP/1+HTTP/2 frontends and preserve Aether safety contracts. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:33`

## Decision coverage (verbatim)

### preamble - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:1`

﻿# Hyper / Tokio / Tower / Bytes / mio / h2 (Infra study - static source evidence) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:1`

### Scope (no measurements) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:3`

This note records source-level integration facts relevant to Aether. No runtime benchmarks were run. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:4`

### Tower `Service` contract (VERIFIED) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:6`

- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\tower-service-0.3.3\src\lib.rs` - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:7`

- `Service::poll_ready` + `call` define backpressure-aware async request handling. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:8`

- Aether does **not** expose a Tower `Service` API; it uses its own `ServiceCore`/handler model (`framework/aether/src/serve.rs`, `handler.rs`). This is an intentional independence/complexity tradeoff. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:9`

### Hyper (VERIFIED presence) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:11`

- Local registry: `hyper-1.8.1` present. (http1 server conn module path differs by layout; not fully read this pass.) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:12`

- Aether uses `h2` directly for HTTP/2 and custom HTTP/1 handling; it does not depend on hyper runtime server stack. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:13`

### Tokio - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:15`

- Workspace uses Tokio full (`framework/Cargo.toml`). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:16`

- Aether runtime path is Tokio-based (`TcpListener`, async IO/time/signal in `aether/src/app.rs`, `transport.rs`, `serve.rs`). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:17`

### h2 - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:19`

- Aether pins `h2 = 0.4.20` with rationale in `framework/aether/Cargo.toml` (RUSTSEC fix + shutdown race fix + duplicate content-length rejection). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:20`

- HTTP/2 frontend implemented in `aether/src/http2.rs` over `h2` server handshake/accept loop. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:21`

### Bytes - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:23`

- Used across aether/http/websocket paths (`Bytes`, `BytesMut`). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:24`

- Supports zero-copy slicing strategy (important for request/response body handling). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:25`

### mio / OS I/O (partial) - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:27`

- mio not directly inspected in this pass; Tokio abstracts platform pollers (epoll/kqueue/IOCP) per target. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:28`

- facil.io CSTL sock layer shows explicit WinSock function-table abstraction (`C:\tmp\facil-cstl-src\fio-stl\004 sock.h`) as portability strategy; relevant as C-side reference only. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:29`

### Implications for Aether - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:31`

- Keep Rust/Tokio ownership and explicit framing. Consider Tower adapter only as optional interop layer (no hot-path rewrite). - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:32`

- Any hyper/tower adoption must be measured against current custom HTTP/1+HTTP/2 frontends and preserve Aether safety contracts. - `framework/docs/engineering-research/rust-frameworks/hyper-tokio-tower.md:33`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Scope (no measurements) | 3 | 1 |
| Tower `Service` contract (VERIFIED) | 6 | 3 |
| Hyper (VERIFIED presence) | 11 | 2 |
| Tokio | 15 | 2 |
| h2 | 19 | 2 |
| Bytes | 23 | 2 |
| mio / OS I/O (partial) | 27 | 2 |
| Implications for Aether | 31 | 2 |

per-file cap: 577 quoted decision lines

