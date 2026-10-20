# Aether Architecture & Design Specification

> **DESIGN DOCUMENT — 2026-10-18.** Parts of this document describe intended or aspirational
> architecture, not the verified implementation. In particular, the server runs on Tokio's
> multi-threaded work-stealing runtime (not thread-per-core); request bodies and headers are
> copied into `RequestContext` before handlers run; and `RequestArena` is not used by the
> server path. HTTP/2 and HTTP/3 are not implemented. See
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

## 6. Algorithm & data-structure strategy
See [`adr/ADR-001-algorithm-strategy.md`](adr/ADR-001-algorithm-strategy.md): what is already
implemented, what is evidence-gated (and therefore parked until a measurement justifies it), and
what is rejected outright.
