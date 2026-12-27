# hamza-cpp-frameworks-uwebsockets — uWebSockets (C++)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md`
- role: framework-docs / kind: markdown / status: live
- size: 2.6 KiB, 61 line(s), sha256 `ca6ecd17e225`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (source inspected — Loop.h, src structure) **Source:** `C:\tmp\uwebsockets-src\` (src/, uSockets/, examples/, benchmarks/) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:3`

## Headings

- # hamza-cpp-frameworks-uwebsockets — uWebSockets (C++)
- ## 1. Architecture philosophy
- ## 2. Key patterns
- ### Loop (`src/Loop.h`)
- ### PreparedMessage (`src/Loop.h`)
- ### libusockets (`uSockets/`)
- ## 3. Comparison with Aether
- ## 4. Lessons for Aether
- ## 5. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] Cork buffer enforcement — must not be held across iterations - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:19`

## Decision coverage (verbatim)

### hamza-cpp-frameworks-uwebsockets — uWebSockets (C++) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source inspected — Loop.h, src structure)
**Source:** `C:\tmp\uwebsockets-src\` (src/, uSockets/, examples/, benchmarks/) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:3`

### 1. Architecture philosophy - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:8`

uWebSockets is a lightweight WebSocket/HTTP library for C++. Focused on efficiency, minimal allocations, and direct event loop integration. Uses `libusockets` (custom socket library) for cross-platform event loop (epoll/kqueue/IOCP). - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:10`

### Loop (`src/Loop.h`) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:14`

- Per-thread event loop, lazily created, run with `run()` - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:15`

- `LoopData` — per-loop state with defer queues (`deferQueues[2]` double-buffered) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:16`

- `wakeupCb` — swaps defer queue and drains callbacks - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:17`

- `preCb`/`postCb` — pre/post loop iteration handlers - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:18`

- Cork buffer enforcement — must not be held across iterations - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:19`

### PreparedMessage (`src/Loop.h`) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:21`

- Single allocation with message itself (static) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:29`

- Pre-compressed messages for efficient WebSocket broadcasting - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:30`

### libusockets (`uSockets/`) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:32`

- Cross-platform socket library (epoll, kqueue, IOCP) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:33`

- Underlying transport for uWebSockets - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:34`

### 4. Lessons for Aether - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:46`

- **Adopt**: Per-thread event loop with defer queues — Tokio's worker threads are similar, but explicit per-loop defer queues could improve batch callback execution - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:48`

- **Adopt**: Pre-compressed WebSocket messages — uWebSockets compresses once and reuses; Aether's WebSocket could benefit from pre-compression for broadcast scenarios - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:49`

- **Adopt**: Single-allocation patterns — uWebSockets allocates message + metadata together; Aether's `Bytes` is refcounted but not co-allocated with metadata - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:50`

### 5. Open questions - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:52`

- uWebSockets HTTP server implementation not inspected (focus is WebSocket) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:54`

- uWebSockets backpressure handling not inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:55`

- uWebSockets connection lifecycle not deeply inspected - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:56`

### Related findings - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:58`

- WS-001: WebSocket upgrade sentinel indirection (uWebSockets' direct loop integration is simpler) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:60`

- MEM: allocation patterns (prepared messages vs Bytes) - `framework/docs/engineering-research/hamza-cpp-frameworks-uwebsockets.md:61`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-cpp-frameworks-uwebsockets — uWebSockets (C++) | 1 | 4 |
| 1. Architecture philosophy | 8 | 1 |
| 2. Key patterns | 12 | 0 |
| Loop (`src/Loop.h`) | 14 | 5 |
| PreparedMessage (`src/Loop.h`) | 21 | 2 |
| libusockets (`uSockets/`) | 32 | 2 |
| 3. Comparison with Aether | 36 | 0 |
| 4. Lessons for Aether | 46 | 3 |
| 5. Open questions | 52 | 3 |
| Related findings | 58 | 2 |

per-file cap: 577 quoted decision lines

