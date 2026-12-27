# hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.0 KiB, 73 line(s), sha256 `31298b81bf7c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/facil/ structure) **Source:** `C:\tmp\facil-io-0.7x-src\` (lib/facil/{fio.c, fio.h, http/, fiobj/, legacy/, redis/, tls/, cli/}) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:3`

## Headings

- # hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C)
- ## 1. Architecture philosophy
- ## 2. Key patterns
- ### Event loop engine (`fio.c`, `fio.h`)
- ### fiobj object system (`lib/facil/fiobj/`)
- ### HTTP (`lib/facil/http/`)
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Decision coverage (verbatim)

### hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / DOCUMENTED (source partially inspected — lib/facil/ structure)
**Source:** `C:\tmp\facil-io-0.7x-src\` (lib/facil/{fio.c, fio.h, http/, fiobj/, legacy/, redis/, tls/, cli/}) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:8`

facil.io 0.7.x is a C web/networking library with an event-loop core (`fio.c`/`fio.h`), HTTP server/client (`lib/facil/http/`), object system (`lib/facil/fiobj/`), WebSocket (`websockets.c`), Redis client, and TLS support. - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:10`

### Event loop engine (`fio.c`, `fio.h`) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:14`

- `FIO_ENGINE_EPOLL` — Linux epoll - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:16`

- `FIO_ENGINE_KQUEUE` — BSD/macOS kqueue - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:17`

- `FIO_ENGINE_WSAPOLL` — Windows WSAPoll - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:18`

- `FIO_ENGINE_POLL` — poll (for testing) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:19`

Platform-detected at compile time: - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:21`

### fiobj object system (`lib/facil/fiobj/`) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:32`

- `fiobj.h` / `fiobject.c` — base object type with reference counting - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:33`

- `fiobj_str`, `fiobj_hash`, `fiobj_ary` — string, hash map, array objects - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:34`

- `fiobj_json` — JSON serialization - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:35`

- `fiobj_mustache` — templating - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:36`

### HTTP (`lib/facil/http/`) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:38`

- `http.c`, `http.h` — HTTP abstraction - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:39`

- `http1.c`, `http1.h` — HTTP/1.1 implementation - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:40`

- `http_internal.c`, `http_internal.h` — internal HTTP state - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:41`

- `parsers/` — HTTP parsers - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:42`

- `websockets.c`, `websockets.h` — WebSocket support - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:43`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:57`

- **Adopt**: Compile-time event loop engine selection — facilitates platform optimization; Aether uses Tokio which abstracts this, but compile-time selection could reduce abstraction overhead - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:59`

- **Adopt**: `fiobj` reference-counted object system — similar to Aether's `Bytes` and `Arc`; shows manual refcounting can work in C for shared buffers - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:60`

- **Combine**: facil.io's platform-specific event loop selection with Tokio's abstraction — Aether could expose compile-time backend hints - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:61`

### 5. Open questions - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:63`

- facil.io 0.7.x connection lifecycle not deeply inspected - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:65`

- facil.io 0.7.x backpressure and admission control not inspected - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:66`

- facil.io 0.7.x HTTP parser details not inspected - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:67`

- Threading model (one loop per thread vs single loop) not confirmed - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:68`

### Related findings - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:70`

- Cross-platform event loop comparison (epoll/kqueue/IOCP) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:72`

- Memory management comparison (refcounting vs ownership) - `framework/docs/engineering-research/hamza-c-libraries-facil-io-07x.md:73`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-c-libraries-facil-io-07x — facil.io 0.7.x (C) | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns | 12 | 0 |
| Event loop engine (`fio.c`, `fio.h`) | 14 | 5 |
| fiobj object system (`lib/facil/fiobj/`) | 32 | 4 |
| HTTP (`lib/facil/http/`) | 38 | 5 |
| 3. Comparison with Aether | 45 | 0 |
| 4. Lessons for Aether | 57 | 3 |
| 5. Open questions | 63 | 4 |
| Related findings | 70 | 2 |

per-file cap: 577 quoted decision lines

