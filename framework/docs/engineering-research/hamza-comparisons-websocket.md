# hamza-comparisons-websocket — WebSocket Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-websocket.md, hamza-cpp-frameworks-uwebsockets.md

## 1. WebSocket support

| Project | Support | Upgrade path | Limits | Evidence |
|---|---|---|---|---|
| Aether | HTTP/1.1 only (400 on h2) | `ws()` route, middleware + 101 sentinel | `max_message_bytes`, `max_frame_bytes` | `serve.rs:666-848` |
| Axum | Via tower-http / axum-ws | Not deeply inspected | — | axum ecosystem |
| Actix Web | Yes | `actix-web-actors` | — | actix-web |
| Xitca-web | Yes (feature) | `websocket` extractor | — | xitca-web `web/src/lib.rs` |
| uWebSockets | Native (core focus) | `App().ws(...)` | Per-message/frame limits | uwebsockets-src `src/App.h` |
| facil.io 0.7.x | Yes | `websockets.c` | — | facil-io-0.7x-src `lib/facil/http/websockets.c` |

## 2. Upgrade flow

Aether's upgrade flow (`serve.rs:666-848`):
1. Router matches WebSocket route (`ws_handlers`)
2. Non-GET → 405; `!allows_upgrade` (h2) → 400
3. Route middleware runs via `wrap_with_middleware()` with 101 sentinel terminal
4. `Arc<Mutex<Option<RequestContext>>>` captures context from terminal
5. `validate_handshake()` checks upgrade/connection/version/key headers
6. `select_subprotocol()` matches offered/declared subprotocols
7. Returns `ServeOutcome::WebSocketUpgrade` with `ws_memory` for re-pricing

**Aether weakness:** The `Arc<Mutex<Option<RequestContext>>>` sentinel is an indirection for a simple state transfer. uWebSockets handles upgrades directly in the event loop without such indirection.

## 3. WebSocket memory

| Project | Buffer model | Evidence |
|---|---|---|
| Aether | `ws_memory = max_message_bytes + max_frame_bytes + 16KiB` per session | `serve.rs:823-825` |
| uWebSockets | `PreparedMessage` pre-compressed, co-allocated | uwebsockets-src `src/Loop.h` |

**Aether strength:** `ws_memory` is charged to connection registration before writing 101 — budget-aware upgrades.

## Related findings

- WS-001: WebSocket upgrade sentinel indirection
- MEM: prepared messages vs separate buffers
