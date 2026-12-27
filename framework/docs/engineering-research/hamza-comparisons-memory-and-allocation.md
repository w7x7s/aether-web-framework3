# hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-memory-management.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-*

## 1. Buffer management

| Project | Buffer strategy | Evidence |
|---|---|---|
| Aether | `HeaderStore` contiguous values + interned names; `Bytes` body copy; `BytesMut` conn buf; per-chunk re-pricing | `app.rs:373`, `serve.rs`, `scheduling.rs` |
| Axum | hyper's `Body` (streaming, refcounted) | axum-core `body/` |
| Actix Web | `Payload` stream, `actix-http` body buffering | actix-http `payload.rs` |
| Xitca-web | Zero-copy extractors borrow from buffer | xitca-web `web/src/lib.rs` |
| uWebSockets | `PreparedMessage` single allocation | uwebsockets-src `src/Loop.h` |
| facil.io 0.7.x | `fiobj` refcounted objects | facil-io-0.7x-src `lib/facil/fiobj/` |
| Oat++ | DTOs with type mapping | oatpp-src `src/oatpp/data/` |

**Aether strength:** `HeaderStore` contiguous value buffer + interned names reduces allocations vs per-field `String`. `Bytes` refcounting for response body is zero-copy clone.

**Aether weakness:** Buffered body copied into owned `Bytes` before handler — no zero-copy path from parser to handler (Xitca does better with `PathRef`).

## 2. Connection memory budget

| Project | Model | Evidence |
|---|---|---|
| Aether | `CONN_BASE_MEMORY` + per-chunk re-pricing + extension pricing | `scheduling.rs:61-92` |
| Axum | No connection memory budget (delegated to hyper) | — |
| Actix Web | `h1_write_buffer_size`, `h2_initial_window_size` config | actix-web `server.rs` |
| Drogon | `HttpConnectionLimit` | drogon `lib/src/HttpConnectionLimit.h` |
| uWebSockets | Per-loop memory, no explicit budget | uwebsockets-src |
| facil.io 0.7.x | No explicit connection memory budget | facil-io-0.7x-src |

**Aether strength:** Connection memory budget with per-chunk re-pricing is more granular than simple max-connections. Idle keep-alive connections pay only `CONN_BASE_MEMORY` (32 KiB).

## 3. Allocation hotspots (Aether vs references)

| Site | Aether | Reference better? | How |
|---|---|---|---|
| Header field names | Interned `&'static str` for 36 common names | — | Aether is good here |
| Header values | One contiguous `String` per request | — | Aether is good here |
| Request ID | One `String` per request (manual hex) | — | Could use `u64` + format lazily |
| Params map | `HashMap<String,String>` per match | Xitca `PathRef` borrows | Xitca avoids allocation |
| Response body | `Bytes` refcounted | uWebSockets `PreparedMessage` | uWS co-allocates metadata |
| Middleware | `Arc<dyn Fn>` boxed | Xitca `enclosed_fn` unboxed | Xitca avoids boxing |
| State | `HashMap<TypeId, Arc<dyn Any>>` | Axum/Actix static generics | Static is faster |

## 4. Cross-framework memory insights

- **Xitca + Hyper: Efficient request representation** — Xitca's zero-copy extractors borrow from the request buffer instead of copying into owned types. Aether's parser already borrows (`RequestView`), but `RequestContext` converts to owned `String`/`Bytes`.
- **uWebSockets + Tokio: Efficient WebSocket messaging** — uWebSockets' `PreparedMessage` pre-compresses and co-allocates message+metadata. Aether's WebSocket uses separate buffers (`max_message_bytes + max_frame_bytes + 16KiB`).

## Related findings

- MEM-001: extension pricing best-effort by design
- PERF-004: router params clone on match
- HTTP-002: streamed one-slot lane + repricing
