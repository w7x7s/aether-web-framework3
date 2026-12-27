# hamza-comparisons-http-and-networking — HTTP and Networking Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source inspection)
**Sources:** hamza-aether-networking-and-http.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-*

## 1. HTTP parsing

| Project | Parser | Zero-copy | Smuggling protection | Evidence |
|---|---|---|---|---|
| Aether | httparse-based `RequestView` | Borrows from socket buffer | Duplicate CL, TE+CL, duplicate Host, obfuscated TE | `http/src/parser.rs` |
| Axum | hyper (httparse-based) | Borrows | Via hyper | hyper |
| Actix Web | actix-http own parser | Borrows | Via actix-http | actix-http |
| Xitca-web | Own parser | Zero-copy extractors | Not inspected | xitca-src `http/` |
| facil.io 0.7.x | `lib/facil/http/parsers/` | Not inspected | Not inspected | facil-io-0.7x-src |
| uWebSockets | `HttpParser.h` | Not inspected | Not inspected | uwebsockets-src `src/HttpParser.h` |

**Aether strength:** Smuggling protections are explicitly implemented and verified (duplicate Content-Length, TE+CL conflict, duplicate Host, obfuscated TE spellings).

**Aether strength:** `ChunkedBodyDecoder` maintains resumable state across reads — each wire byte parsed exactly once, no O(n²) re-decoding.

## 2. Protocol support

| Project | HTTP/1.1 | HTTP/2 | HTTP/3 | TLS | Evidence |
|---|---|---|---|---|---|
| Aether | Yes | Yes (feature-gated) | No | rustls (feature-gated) | `lib.rs`, `transport.rs` |
| Axum | Yes (hyper) | Yes (hyper) | No | via hyper | axum |
| Actix Web | Yes | Yes | No | openssl/rustls | actix-web `lib.rs` |
| Xitca-web | Yes | Yes | Yes (feature) | openssl/rustls | xitca-web `web/src/lib.rs` |
| Drogon | Yes | Yes | No | openssl | drogon |
| uWebSockets | Yes | No | No | via usockets | uwebsockets-src |
| facil.io 0.7.x | Yes | No | No | OpenSSL (optional) | facil-io-0.7x-src |

**Aether gap:** No HTTP/3 (QUIC). Xitca-web has it via `http3` feature.

## 3. Request body handling

| Project | Buffered | Streamed | Backpressure | Evidence |
|---|---|---|---|---|
| Aether | Yes (`Bytes` copy) | Yes (`RequestBody` one-slot lane) | One-slot lane, client TCP window | `request_body.rs`, `body_pump.rs` |
| Axum | Yes (hyper `Body`) | Yes (hyper `Body` stream) | `poll_ready` | hyper |
| Actix Web | Yes | Yes (`Payload` stream) | `poll_ready` | actix-http `payload.rs` |
| Xitca-web | Not inspected | Not inspected | `poll_ready` | xitca `service/` |

**Aether strength:** One-slot streamed body lane — pump cannot read ahead of handler; client's TCP window is backpressure. Verified in `request_body.rs` and `body_pump.rs`.

## 4. Response writing

| Project | Framing authority | Zero-copy | Date caching | Evidence |
|---|---|---|---|---|
| Aether | `write_http1_to()` — sole authority, derives Content-Length | `Bytes` body | Thread-local cache (1/sec/thread) | `http/src/response.rs` |
| Axum | hyper | `Bytes` | Not inspected | hyper |
| Actix Web | actix-http | Not inspected | Not inspected | actix-http |

**Aether strength:** `write_http1_to()` is the sole framing authority — ignores caller-set `Content-Length`/`Transfer-Encoding`, preventing response splitting. Thread-local `Date` cache removes per-response allocation.

## 5. Cross-platform networking

| Project | Linux | BSD/macOS | Windows | Evidence |
|---|---|---|---|---|
| Aether | Via Tokio (epoll) | Via Tokio (kqueue) | Via Tokio (IOCP) | `app.rs` |
| Drogon | epoll | kqueue | — | trantor |
| uWebSockets | epoll | kqueue | IOCP | `libusockets` |
| facil.io 0.7.x | `FIO_ENGINE_EPOLL` | `FIO_ENGINE_KQUEUE` | `FIO_ENGINE_WSAPOLL` | `fio.c` |

**Aether position:** Tokio abstracts platform differences. facil.io's compile-time engine selection is an alternative that could reduce abstraction overhead.

## Related findings

- SEC-001: parser/limits smuggling/budget posture
- HTTP-002: streamed one-slot lane + repricing
- NET-001: `classify()` uses 25ms sleep granularity
