# Hyper / Tokio / Tower / Bytes / mio / h2 (Infra study - static source evidence)

## Scope (no measurements)
This note records source-level integration facts relevant to Aether. No runtime benchmarks were run.

## Tower `Service` contract (VERIFIED)
- Source: `C:\Users\hamza\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\tower-service-0.3.3\src\lib.rs`
- `Service::poll_ready` + `call` define backpressure-aware async request handling.
- Aether does **not** expose a Tower `Service` API; it uses its own `ServiceCore`/handler model (`framework/aether/src/serve.rs`, `handler.rs`). This is an intentional independence/complexity tradeoff.

## Hyper (VERIFIED presence)
- Local registry: `hyper-1.8.1` present. (http1 server conn module path differs by layout; not fully read this pass.)
- Aether uses `h2` directly for HTTP/2 and custom HTTP/1 handling; it does not depend on hyper runtime server stack.

## Tokio
- Workspace uses Tokio full (`framework/Cargo.toml`).
- Aether runtime path is Tokio-based (`TcpListener`, async IO/time/signal in `aether/src/app.rs`, `transport.rs`, `serve.rs`).

## h2
- Aether pins `h2 = 0.4.20` with rationale in `framework/aether/Cargo.toml` (RUSTSEC fix + shutdown race fix + duplicate content-length rejection).
- HTTP/2 frontend implemented in `aether/src/http2.rs` over `h2` server handshake/accept loop.

## Bytes
- Used across aether/http/websocket paths (`Bytes`, `BytesMut`).
- Supports zero-copy slicing strategy (important for request/response body handling).

## mio / OS I/O (partial)
- mio not directly inspected in this pass; Tokio abstracts platform pollers (epoll/kqueue/IOCP) per target.
- facil.io CSTL sock layer shows explicit WinSock function-table abstraction (`C:\tmp\facil-cstl-src\fio-stl\004 sock.h`) as portability strategy; relevant as C-side reference only.

## Implications for Aether
- Keep Rust/Tokio ownership and explicit framing. Consider Tower adapter only as optional interop layer (no hot-path rewrite).
- Any hyper/tower adoption must be measured against current custom HTTP/1+HTTP/2 frontends and preserve Aether safety contracts.
