# Aether Architecture & Design Specification

> **DESIGN DOCUMENT — 2026-10-18.** Parts of this document describe intended or aspirational
> architecture, not the verified implementation. In particular, the server runs on Tokio's
> multi-threaded work-stealing runtime (not thread-per-core); request bodies and headers are
> copied into `RequestContext` before handlers run; and `RequestArena` is not used by the
> server path. HTTP/2 and HTTP/3 are not implemented. HTTP/1.1 runs over plaintext *and* over
> TLS on the same port (`transport.rs` + `tls.rs`, verified by `tests/tests/tls_e2e.rs`); an
> h2c preface is closed, not answered. See
> [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md) for verified status.

## 1. Architectural Philosophy
Aether is an ultra-high-throughput, zero-copy native web framework engineered to combine the developer ergonomics of FastAPI with the zero-allocation performance of Drogon (C++) and the fearless concurrency and memory safety of Rust.

```
                      ┌────────────────────────────┐
                      │    FastAPI-Style DX API    │
                      └─────────────┬──────────────┘
                                    │
                                    ▼
                      ┌────────────────────────────┐
                      │    Precompiled Request     │
                      │       Execution Plan       │
                      └─────────────┬──────────────┘
                                    │
          ┌─────────────────────────┼────────────────────────┐
          ▼                         ▼                        ▼
┌──────────────────┐      ┌──────────────────┐     ┌──────────────────┐
│ Radix Trie       │      │ Compile-Time     │     │ Constant-Time    │
│ Router (Bitsets) │      │ Monomorphic DTO  │     │ Security & RFC   │
└─────────┬────────┘      └─────────┬────────┘     └─────────┬────────┘
          │                         │                        │
          └─────────────────────────┼────────────────────────┘
                                    │
                                    ▼
                      ┌────────────────────────────┐
                      │   Zero-Copy HTTP Engine    │
                      │  (SmallVec + httparse)     │
                      └─────────────┬──────────────┘
                                    │
                                    ▼
                      ┌────────────────────────────┐
                      │ Thread-per-Core Async Core │
                      │  (io_uring / epoll / tokio)│
                      └────────────────────────────┘
```

## 2. Zero-Copy Borrowing Model
Standard frameworks allocate strings and heap vectors for request methods, path tokens, query maps, and headers.
Aether borrows directly from the socket read ring buffer:
- `RequestView<'req>`: Borrows `&'req str` for method, path, headers, and body.
- `SmallVec<[HeaderView<'req>; 16]>`: 16 headers allocated on the stack.
- `RequestArena`: Bump-pointer 4KB arena per worker connection. Resetting on Keep-Alive requests is an $O(1)$ offset zeroing operation.

## 3. Bitset-Accelerated Radix Router
- Routes are organized into a Radix compressed trie.
- Allowed methods are packed into a 64-bit scalar (`u64 bitmask`).
- Checking whether an incoming method is permitted is a single machine instruction:
  `if (node.allowed_methods & (1 << method.bit())) != 0`
- Extracted URL path parameters are placed into a `SmallVec<[Param<'req>; 4]>` directly borrowing slices from the URI string.

## 4. Precompiled Dependency Injection Graph
- Unlike Python FastAPI's dynamic runtime reflection on every request, Aether analyzes all handlers, singletons, database pools, and request-scoped services at application boot.
- Performs topological cycle validation (Kahn's algorithm).
- Generates an inlined DAG execution vector, resolving dependencies in deterministic $O(1)$ index accesses.

## 5. One Serving Core, Several Protocol Frontends
`framework/aether/src/serve.rs` holds the protocol-independent half of request handling —
routing, security rejections, CORS preflight, handler dispatch under the scheduling layer, and
response post-processing. `ServiceCore` is built once at `serve` and cloned per connection.

- A frontend only parses framing and writes bytes. It hands the core a `RequestParts`, and
  `RequestContext::from_parts` is the only way to reach a handler, so HTTP/1.1 and HTTP/2 cannot
  disagree about header dedup, parameter decoding or guard ordering.
- Version-specific wire semantics stay in the frontend: the HTTP/1 `Connection` header, HEAD body
  suppression, status-line version echo, keep-alive draining and the WebSocket raw-stream handoff.
- `Connection`-based close decisions are HTTP/1.x only. An HTTP/2 client cannot close a
  multiplexed connection it does not own (RFC 7540 §8.1 forbids the field anyway).

### 5.1 Transport: one port, framing decided per connection
`framework/aether/src/transport.rs` is the layer under the frontends. A listener hands each
accepted socket to `classify`, which `peek`s (non-consuming, bounded by `read_timeout`) and
decides from the first bytes: `0x16 0x03` → TLS record, the 24-byte `PRI * HTTP/2.0…` preface →
h2c, anything else → HTTP/1.1. Nothing is decided by port number, so `http://` and `https://`
share a listener, and `establish` returns the type-erased `Stream` that both the HTTP/1.1 loop
and `WebSocket<S>` are written against.

Three consequences worth knowing before editing this file:
- **A refusal is a close, not an HTTP status.** Before any framing exists there is nothing to
  answer in, so a TLS client on a server with no certificate, a plaintext client on a
  `require_tls(true)` server, and an h2c preface all get a graceful FIN — `shutdown()`, because
  on Windows a bare drop turns into an RST that discards bytes already written.
- **ALPN advertises only what this build serves.** `http/1.1` alone today; `TlsAcceptorBuilder::advertise_h2`
  stays off until the h2 frontend in §5 exists, because offering `h2` makes a client start HTTP/2
  framing after a handshake the server cannot answer — a silent corruption, not an error.
- **Certificate state is one `Arc`.** `tls.rs` resolves SNI through a `ResolvesServerCert` that
  reads a `Mutex<Arc<SharedCerts>>`; `replace_certificates` validates a whole new table before
  swapping the pointer, so a failed reload leaves the live certificate untouched and an in-flight
  handshake keeps the snapshot it already took. Unknown SNI falls back to the catch-all rather
  than aborting, and a builder with no catch-all is refused at build time.

The breaking change this introduced: handler signatures that name the transport explicitly moved
from `WebSocket<tokio::net::TcpStream>` to `WebSocket<aether::transport::Stream>`.

## 6. Algorithm & data-structure strategy
See [`adr/ADR-001-algorithm-strategy.md`](adr/ADR-001-algorithm-strategy.md): what is already
implemented, what is evidence-gated (and therefore parked until a measurement justifies it), and
what is rejected outright.
