# Aether WebSocket (Baseline)

## Integration (VERIFIED by source/docs)
- Feature-gated `websocket` crate (`aether-websocket`) and `aether/src` integration.
- WS upgrade is HTTP/1-only mechanism; HTTP/2 WS route answers 400.
- `serve.rs` tracks WS handlers/middleware/subprotocols.
- Shutdown grace (`WS_SHUTDOWN_GRACE`) exists in `app.rs`.

## Crate files
- `framework/websocket/src/lib.rs`, `handshake.rs`, `connection.rs`.

## Status
- Needs deep per-file read for frame/masking/fragmentation/close/limits behavior and memory/perf profile.
