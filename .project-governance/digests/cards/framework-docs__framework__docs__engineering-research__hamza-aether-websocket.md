# hamza-aether-websocket — Aether WebSocket

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-websocket.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.1 KiB, 68 line(s), sha256 `8d55c8196561`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/websocket/src/connection.rs`, `framework/aether/src/lib.rs` - `framework/docs/engineering-research/hamza-aether-websocket.md:3`

## Headings

- # hamza-aether-websocket — Aether WebSocket
- ## 1. WebSocket support
- ## 2. Types
- ## 3. Upgrade flow (`serve.rs:666-848`)
- ## 4. Shutdown
- ## 5. Weaknesses (inferred)
- ## 6. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] Route declares some → must match offered, else 400 - `framework/docs/engineering-research/hamza-aether-websocket.md:42`

## Decision coverage (verbatim)

### hamza-aether-websocket — Aether WebSocket - `framework/docs/engineering-research/hamza-aether-websocket.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/websocket/src/connection.rs`, `framework/aether/src/lib.rs` - `framework/docs/engineering-research/hamza-aether-websocket.md:3`

### 1. WebSocket support - `framework/docs/engineering-research/hamza-aether-websocket.md:8`

Feature-gated (`#[cfg(feature = "websocket")]`). WebSocket upgrades are an HTTP/1.1 mechanism — work over plaintext and TLS. A WebSocket route reached over HTTP/2 answers `400` (RFC 9113 §8.1). - `framework/docs/engineering-research/hamza-aether-websocket.md:10`

### 2. Types - `framework/docs/engineering-research/hamza-aether-websocket.md:12`

`WebSocket<Stream>` — generic over the transport stream. `WsHandlerFn`: - `framework/docs/engineering-research/hamza-aether-websocket.md:14`

`WebSocketLimits` — `max_message_bytes`, `max_frame_bytes` (defaults imply ~16 MiB message + ~16 MiB frame reassembly buffers). - `framework/docs/engineering-research/hamza-aether-websocket.md:25`

### 3. Upgrade flow (`serve.rs:666-848`) - `framework/docs/engineering-research/hamza-aether-websocket.md:27`

1. Router matches WebSocket route (`ws_handlers` contains handler_id) - `framework/docs/engineering-research/hamza-aether-websocket.md:29`

2. Non-GET → 405 + `Allow: GET, OPTIONS` - `framework/docs/engineering-research/hamza-aether-websocket.md:30`

3. `!allows_upgrade` (HTTP/2) → 400 Bad Request - `framework/docs/engineering-research/hamza-aether-websocket.md:31`

4. Route's middleware runs via `wrap_with_middleware()` with a terminal that: - `framework/docs/engineering-research/hamza-aether-websocket.md:32`

   - Stores `RequestContext` in an `Arc<Mutex<Option<RequestContext>>>` - `framework/docs/engineering-research/hamza-aether-websocket.md:33`

   - Returns `Response::status(101, "Switching Protocols")`
5. After dispatch, checks `chain_response.status == 101` AND a context was handed off
6. Validates handshake via `aether_websocket::validate_handshake()`: - `framework/docs/engineering-research/hamza-aether-websocket.md:34`

   - `upgrade`, `connection`, `sec-websocket-version`, `sec-websocket-key` - `framework/docs/engineering-research/hamza-aether-websocket.md:37`

   - `UnsupportedVersion` → 426 + `Sec-WebSocket-Version: 13` - `framework/docs/engineering-research/hamza-aether-websocket.md:38`

   - Other errors → 400
7. Subprotocol selection via `select_subprotocol()`: - `framework/docs/engineering-research/hamza-aether-websocket.md:39`

   - Route declares none → ignores offer - `framework/docs/engineering-research/hamza-aether-websocket.md:41`

   - Route declares some → must match offered, else 400
8. Returns `ServeOutcome::WebSocketUpgrade { accept, ctx, handler, ws_memory, protocol }` - `framework/docs/engineering-research/hamza-aether-websocket.md:42`

   - `ws_memory = max_message_bytes + max_frame_bytes + 16*1024` - `framework/docs/engineering-research/hamza-aether-websocket.md:44`

   - Frontend re-prices connection registration before writing 101 - `framework/docs/engineering-research/hamza-aether-websocket.md:45`

### 4. Shutdown - `framework/docs/engineering-research/hamza-aether-websocket.md:47`

`WS_SHUTDOWN_GRACE = 1s` (`app.rs:45`). WebSocket session holds the same shutdown flag and writes a 1001 close frame on next `recv`. After grace, session is aborted. - `framework/docs/engineering-research/hamza-aether-websocket.md:49`

### 6. Open questions - `framework/docs/engineering-research/hamza-aether-websocket.md:59`

- `websocket/src/connection.rs` not deep-read — frame parsing, masking, close handling, ping/pong not inspected - `framework/docs/engineering-research/hamza-aether-websocket.md:61`

- No WebSocket message size streaming — reassembly buffers held for whole session - `framework/docs/engineering-research/hamza-aether-websocket.md:62`

- Per-connection WebSocket limits vs. global limits not clear - `framework/docs/engineering-research/hamza-aether-websocket.md:63`

### Related findings - `framework/docs/engineering-research/hamza-aether-websocket.md:65`

- HTTP-002: streamed one-slot lane + repricing (same backpressure philosophy) - `framework/docs/engineering-research/hamza-aether-websocket.md:67`

- MEM-001: extension pricing (WebSocket sessions charged `ws_memory`) - `framework/docs/engineering-research/hamza-aether-websocket.md:68`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-websocket — Aether WebSocket | 1 | 4 |
| 1. WebSocket support | 8 | 1 |
| 2. Types | 12 | 2 |
| 3. Upgrade flow (`serve.rs:666-848`) | 27 | 17 |
| 4. Shutdown | 47 | 1 |
| 5. Weaknesses (inferred) | 51 | 0 |
| 6. Open questions | 59 | 3 |
| Related findings | 65 | 2 |

per-file cap: 577 quoted decision lines

