# hamza-aether-websocket — Aether WebSocket

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/websocket/src/connection.rs`, `framework/aether/src/lib.rs`

## 1. WebSocket support

Feature-gated (`#[cfg(feature = "websocket")]`). WebSocket upgrades are an HTTP/1.1 mechanism — work over plaintext and TLS. A WebSocket route reached over HTTP/2 answers `400` (RFC 9113 §8.1).

## 2. Types

`WebSocket<Stream>` — generic over the transport stream. `WsHandlerFn`:
```rust
pub type WsHandlerFn = Arc<
    dyn Fn(
            RequestContext,
            WebSocket<crate::transport::Stream>,
        ) -> Pin<Box<dyn Future<Output = ()> + Send + 'static>>
        + Send + Sync + 'static,
>;
```

`WebSocketLimits` — `max_message_bytes`, `max_frame_bytes` (defaults imply ~16 MiB message + ~16 MiB frame reassembly buffers).

## 3. Upgrade flow (`serve.rs:666-848`)

1. Router matches WebSocket route (`ws_handlers` contains handler_id)
2. Non-GET → 405 + `Allow: GET, OPTIONS`
3. `!allows_upgrade` (HTTP/2) → 400 Bad Request
4. Route's middleware runs via `wrap_with_middleware()` with a terminal that:
   - Stores `RequestContext` in an `Arc<Mutex<Option<RequestContext>>>`
   - Returns `Response::status(101, "Switching Protocols")`
5. After dispatch, checks `chain_response.status == 101` AND a context was handed off
6. Validates handshake via `aether_websocket::validate_handshake()`:
   - `upgrade`, `connection`, `sec-websocket-version`, `sec-websocket-key`
   - `UnsupportedVersion` → 426 + `Sec-WebSocket-Version: 13`
   - Other errors → 400
7. Subprotocol selection via `select_subprotocol()`:
   - Route declares none → ignores offer
   - Route declares some → must match offered, else 400
8. Returns `ServeOutcome::WebSocketUpgrade { accept, ctx, handler, ws_memory, protocol }`
   - `ws_memory = max_message_bytes + max_frame_bytes + 16*1024`
   - Frontend re-prices connection registration before writing 101

## 4. Shutdown

`WS_SHUTDOWN_GRACE = 1s` (`app.rs:45`). WebSocket session holds the same shutdown flag and writes a 1001 close frame on next `recv`. After grace, session is aborted.

## 5. Weaknesses (inferred)

| ID | Issue | Evidence class |
|---|---|---|
| WS-001 | WebSocket upgrade handoff uses `Arc<Mutex<Option<RequestContext>>>` as a sentinel — indirection for a simple state transfer | INFERRED |
| WS-002 | `WsHandlerFn` returns `()` — no response after upgrade, handler owns the full duplex session | INFERRED |
| WS-003 | WebSocket routes are separate from HTTP routes (`ws_handlers` vs `handlers`) — duplicate routing logic | INFERRED |

## 6. Open questions

- `websocket/src/connection.rs` not deep-read — frame parsing, masking, close handling, ping/pong not inspected
- No WebSocket message size streaming — reassembly buffers held for whole session
- Per-connection WebSocket limits vs. global limits not clear

## Related findings

- HTTP-002: streamed one-slot lane + repricing (same backpressure philosophy)
- MEM-001: extension pricing (WebSocket sessions charged `ws_memory`)
