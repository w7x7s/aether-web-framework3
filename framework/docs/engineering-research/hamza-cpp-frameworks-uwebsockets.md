# hamza-cpp-frameworks-uwebsockets — uWebSockets (C++)

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source inspected — Loop.h, src structure)
**Source:** `C:\tmp\uwebsockets-src\` (src/, uSockets/, examples/, benchmarks/)

## 1. Architecture philosophy

uWebSockets is a lightweight WebSocket/HTTP library for C++. Focused on efficiency, minimal allocations, and direct event loop integration. Uses `libusockets` (custom socket library) for cross-platform event loop (epoll/kqueue/IOCP).

## 2. Key patterns

### Loop (`src/Loop.h`)
- Per-thread event loop, lazily created, run with `run()`
- `LoopData` — per-loop state with defer queues (`deferQueues[2]` double-buffered)
- `wakeupCb` — swaps defer queue and drains callbacks
- `preCb`/`postCb` — pre/post loop iteration handlers
- Cork buffer enforcement — must not be held across iterations

### PreparedMessage (`src/Loop.h`)
```cpp
struct PreparedMessage {
    std::string originalMessage, compressedMessage;
    bool compressed;
    int opCode;
};
```
- Single allocation with message itself (static)
- Pre-compressed messages for efficient WebSocket broadcasting

### libusockets (`uSockets/`)
- Cross-platform socket library (epoll, kqueue, IOCP)
- Underlying transport for uWebSockets

## 3. Comparison with Aether

| Aspect | uWebSockets | Aether |
|---|---|---|
| Event loop | Per-thread `Loop` with defer queues | Tokio runtime (worker threads) |
| WebSocket | `PreparedMessage` pre-compression | `WebSocket<Stream>` with reassembly buffers |
| Memory | Single-allocation prepared messages | `Bytes` refcounted buffers |
| Socket lib | `libusockets` (custom) | `tokio` (mio underneath) |
| Language | C++ | Rust |

## 4. Lessons for Aether

- **Adopt**: Per-thread event loop with defer queues — Tokio's worker threads are similar, but explicit per-loop defer queues could improve batch callback execution
- **Adopt**: Pre-compressed WebSocket messages — uWebSockets compresses once and reuses; Aether's WebSocket could benefit from pre-compression for broadcast scenarios
- **Adopt**: Single-allocation patterns — uWebSockets allocates message + metadata together; Aether's `Bytes` is refcounted but not co-allocated with metadata

## 5. Open questions

- uWebSockets HTTP server implementation not inspected (focus is WebSocket)
- uWebSockets backpressure handling not inspected
- uWebSockets connection lifecycle not deeply inspected

## Related findings

- WS-001: WebSocket upgrade sentinel indirection (uWebSockets' direct loop integration is simpler)
- MEM: allocation patterns (prepared messages vs Bytes)
