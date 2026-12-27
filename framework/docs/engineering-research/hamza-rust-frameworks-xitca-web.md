# hamza-rust-frameworks-xitca-web — Xitca-web

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** DOCUMENTED / INFERRED (source partially inspected — lib.rs module docs)
**Source:** `C:\tmp\xitca-src\web\src/lib.rs` (workspace includes: http, http-body, http-encoding, http-file, http-ws, router, server, service, io, tokio-uring, unsafe_collection)

## 1. Architecture philosophy

Xitca-web is a web framework focused on **memory efficiency, composability, and fast compile time**. Feature flags for HTTP/1, HTTP/2, HTTP/3 (QUIC), io-uring, TLS (openssl/rustls), extractors, compression, static files, middleware, and codegen.

## 2. Key patterns

### Zero-copy extractors
- `PathRef<'_>` — borrows HTTP request's path string as reference without copying
- `LazyJson<User<'_>>` — lazily deserializes JSON with zero-copy `&str`
- "Almost all magic extract types in xitca-web utilize zero copy to avoid unnecessary memory copy"

### Zero-cost service tree
- `handler_service()` — wraps handlers as services
- `ServiceExt::enclosed_fn` — async function as middleware, unboxed and potentially inlined
- `ServiceExt::enclosed` — type impl `Service` trait as middleware, unboxed and inlined
- "efficient binary code with less memory allocation"

### App
```rust
App::new()
    .at("/", get(handler_service(async || "Hello,World!")))
    .serve()
    .bind("localhost:8080")?
    .run()
    .wait()
```

## 3. Feature highlights

| Feature | Description |
|---|---|
| HTTP/3 (QUIC) | Via `http3` feature |
| io-uring | Linux io-uring async IO (`io-uring` feature, `tokio-uring` crate) |
| Zero-copy extractors | `PathRef`, `LazyJson`, etc. |
| Zero-cost middleware | `enclosed_fn`/`enclosed` — unboxed, inlined |
| Compression | br, gz, de, zs |
| Static files | `file`, `file-io-uring`, `file-raw` |
| Tower compat | `tower-http-compat` layer |

## 4. Comparison with Aether

| Aspect | Xitca-web | Aether |
|---|---|---|
| Zero-copy | `PathRef`, `LazyJson` (borrow from request) | `RequestView` borrows from socket buffer (parser), but `RequestContext.body` is owned `Bytes` |
| Middleware cost | `enclosed_fn`/`enclosed` — unboxed, inlined | `MiddlewareEntry` — `Arc<dyn Fn>` (boxed, type-erased) |
| HTTP versions | 1.1, 2, 3 (QUIC) | 1.1, 2 (no QUIC) |
| IO | io-uring option | Tokio only (epoll/kqueue/IOCP via Tokio) |
| Compile time | Focus on fast compile time | Not emphasized |

## 5. Lessons for Aether

- **Adopt**: Zero-copy path/JSON extractors — Aether's `param()` returns `&str` from `HashMap`, but could borrow directly from path buffer
- **Adopt**: Unboxed middleware (`enclosed_fn`/`enclosed`) — Aether's `Arc<dyn Fn>` boxes every middleware; generic/monomorphized middleware could reduce allocations
- **Adopt**: HTTP/3 (QUIC) — Aether does not have QUIC
- **Combine**: Xitca's zero-cost service + Axum's tower compatibility — Aether could have monomorphized middleware with tower interop

## 6. Open questions

- Xitca's router implementation (`router/` crate) not inspected
- Xitca's HTTP/1.1 and HTTP/2 server implementation not inspected
- Xitca's body handling (streaming vs buffered) not inspected
- Xitca's connection management and backpressure not inspected

## Related findings

- PERF-004: router params clone on match (Aether — Xitca's `PathRef` borrows instead)
- DX-001: handler arity limited (Aether — Xitca uses `handler_service` with flexible args)
