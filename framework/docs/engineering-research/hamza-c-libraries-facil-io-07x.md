# hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/facil/ structure)
**Source:** `C:\tmp\facil-io-0.7x-src\` (lib/facil/{fio.c, fio.h, http/, fiobj/, legacy/, redis/, tls/, cli/})

## 1. Architecture philosophy

facil.io 0.7.x is a C web/networking library with an event-loop core (`fio.c`/`fio.h`), HTTP server/client (`lib/facil/http/`), object system (`lib/facil/fiobj/`), WebSocket (`websockets.c`), Redis client, and TLS support.

## 2. Key patterns

### Event loop engine (`fio.c`, `fio.h`)
Compile-time engine selection:
- `FIO_ENGINE_EPOLL` — Linux epoll
- `FIO_ENGINE_KQUEUE` — BSD/macOS kqueue
- `FIO_ENGINE_WSAPOLL` — Windows WSAPoll
- `FIO_ENGINE_POLL` — poll (for testing)

Platform-detected at compile time:
```c
#if defined(__linux__)
#define FIO_ENGINE_EPOLL 1
#elif defined(__APPLE__) || defined(__FreeBSD__) || ...
#define FIO_ENGINE_KQUEUE 1
#elif defined(__MINGW32__)
#define FIO_ENGINE_WSAPOLL 1
#endif
```

### fiobj object system (`lib/facil/fiobj/`)
- `fiobj.h` / `fiobject.c` — base object type with reference counting
- `fiobj_str`, `fiobj_hash`, `fiobj_ary` — string, hash map, array objects
- `fiobj_json` — JSON serialization
- `fiobj_mustache` — templating

### HTTP (`lib/facil/http/`)
- `http.c`, `http.h` — HTTP abstraction
- `http1.c`, `http1.h` — HTTP/1.1 implementation
- `http_internal.c`, `http_internal.h` — internal HTTP state
- `parsers/` — HTTP parsers
- `websockets.c`, `websockets.h` — WebSocket support

## 3. Comparison with Aether

| Aspect | facil.io 0.7.x | Aether |
|---|---|---|
| Language | C | Rust |
| Event loop | Compile-time engine (epoll/kqueue/WSAPoll) | Tokio (runtime-selected) |
| Object system | `fiobj` with reference counting | `Bytes` (refcounted) + `Arc<dyn Any>` |
| HTTP | `http1.c` + parsers | Own httparse-based parser |
| WebSocket | `websockets.c` | `WebSocket<Stream>` |
| Memory | Manual (refcounted objects) | Ownership-based (Rust) |
| Config | Compile-time defines (`FIO_ENGINE_*`) | `AetherConfig` struct + env vars |

## 4. Lessons for Aether

- **Adopt**: Compile-time event loop engine selection — facilitates platform optimization; Aether uses Tokio which abstracts this, but compile-time selection could reduce abstraction overhead
- **Adopt**: `fiobj` reference-counted object system — similar to Aether's `Bytes` and `Arc`; shows manual refcounting can work in C for shared buffers
- **Combine**: facil.io's platform-specific event loop selection with Tokio's abstraction — Aether could expose compile-time backend hints

## 5. Open questions

- facil.io 0.7.x connection lifecycle not deeply inspected
- facil.io 0.7.x backpressure and admission control not inspected
- facil.io 0.7.x HTTP parser details not inspected
- Threading model (one loop per thread vs single loop) not confirmed

## Related findings

- Cross-platform event loop comparison (epoll/kqueue/IOCP)
- Memory management comparison (refcounting vs ownership)
