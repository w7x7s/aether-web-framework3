# hamza-rust-frameworks-hyper-tokio-tower — Hyper, Tokio, Tower, Bytes

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** DOCUMENTED / INFERRED (underlying dependencies, not yet deep-inspected in source)
**Source:** Documentation references in Aether source; registry crates present

## 1. Hyper

HTTP library for Rust. Provides client and server HTTP/1.1 and HTTP/2 implementations. Axum delegates server serving to hyper (`axum::serve(listener, app)`). Actix Web uses its own `actix-http` instead of hyper.

Key concepts:
- `Request<Body>`, `Response<Body>` — HTTP types
- `Body` — streaming body type
- `Server` — HTTP server over a `TcpListener`
- `conn::Builder` — connection building

## 2. Tokio

Async runtime. Provides:
- `TcpListener`, `TcpStream` — TCP networking
- `time::sleep`, `time::sleep_until` — timers/deadlines
- `signal` — OS signals (Ctrl+C, etc.)
- `spawn` — task spawning
- `sync::Mutex`, `sync::Notify` — synchronization
- `select!` — multi-source async selection

Aether uses Tokio directly (`tokio::net::TcpListener`, `tokio::time::sleep`, `tokio::signal`).

## 3. Tower

Service abstraction for middleware composition:
- `Service` trait — `poll_ready`/`call`, async, backpressure-aware
- `Layer` — transforms `Service` into another `Service`
- `ServiceBuilder` — composes layers
- Axum uses tower for middleware (no built-in middleware system)

## 4. Bytes

`Bytes` / `BytesMut` — reference-counted byte buffers:
- `Bytes::from_static()` — zero-copy for `&'static [u8]`
- `Bytes::from(Vec)` — takes ownership, no copy
- `Bytes::copy_from_slice()` — copies data
- `BytesMut` — mutable buffer, `freeze()` converts to `Bytes`
- Used by Aether for `RequestContext.body`, `Response.body`, `BodyWriter` lane chunks

## 5. mio

Low-level IO abstraction used by Tokio internally. Provides epoll (Linux), kqueue (BSD/macOS), IOCP (Windows).

## 6. h2

HTTP/2 implementation. Provides HTTP/2 framing over bytes. Used by hyper for HTTP/2 server support.

## 7. Comparison with Aether's usage

| Dependency | Aether usage | Pattern |
|---|---|---|
| Tokio | Direct — `TcpListener`, `time::sleep`, `signal`, `select!` | Connection tasks, deadlines, signal handling |
| Bytes | `RequestContext.body`, `Response.body`, lane chunks | Refcounted buffers, zero-copy clone |
| Tower | Not used (custom `MiddlewareEntry`) | Axum uses tower for middleware |
| Hyper | Not used directly (own server) | Axum delegates to hyper |
| h2 | Not yet (http2.rs is feature-gated, own implementation) | — |
| mio | Via Tokio | — |

## 8. Lessons for Aether

- **Adopt**: Tower `Service`/`Layer` for middleware — would give Aether access to tower-http ecosystem (trace, compression, timeout, CORS)
- **Adopt**: Hyper delegation — Aether's own server is more complex; delegating to hyper could reduce maintenance
- **Combine**: Tower middleware + Aether's connection memory budget — Aether could keep its budget layer as a tower middleware

## 9. Open questions

- Why did Aether choose its own server over hyper?
- Is tower considered for middleware?
- Is h2 used for HTTP/2 or is it a custom implementation?

## Related findings

- ARCH-002: runtime crate legacy prototype (Aether uses Tokio directly)
- CONC-002: `Mutex<SchedulerEngine>` single lock (tower's `Service` has `poll_ready` backpressure instead)
