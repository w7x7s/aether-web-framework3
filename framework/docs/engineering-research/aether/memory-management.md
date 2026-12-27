# Aether Memory Management (Baseline)

## Allocation/ownership patterns (VERIFIED)
- Bytes-oriented parsing/response: uses `bytes::{Bytes, BytesMut}` (`app.rs`, `http/response.rs`, parser).
- Request context stores owned `Bytes` for path/body and `HeaderStore`/extensions/params.
- `RequestArena` exists in core but default path does not use it for request allocation (`aether/src/lib.rs` note).

## Request body handling
- Buffered path: parser/body handling materializes body bytes (with limits).
- Streamed path: one-slot lane (`request_body.rs`) prevents frontend read-ahead queue; `body_pump.rs` reprices `conn_buf`/lane/decoder capacity into scheduler registration after steps.
- Zero-copy note from prior MVP context: HTTP/1 framed body can be sliced from request block (`MVP10` in prior context; code path in app/serve/body handling should be re-confirmed line-by-line during deep pass).

## Response/body
- `Response` uses `Bytes` body and `SmallVec`-backed header list (`http/src/response.rs`, `ResponseHeaders`).
- Writer avoids duplicate Content-Length hazards by being framing authority.

## Scheduler memory accounting
- `scheduling.rs` defines `CONN_BASE_MEMORY`, buffer initial capacities, extension entry pricing.
- `Extensions` (`extensions.rs`) optionally charges container + `size_of<T>` + declared heap when attached to admitted job; best-effort if no ticket or budget refusal.

## Confirmed/hypothesis
- CONFIRMED: best-effort extension pricing and non-repriced heap mutation (`extensions.rs` docs).
- CONFIRMED: streamed lane bounds memory to one chunk/held bytes.
- HYPOTHESIS: avoidable per-request allocs remain in request-id/handler/router clones.
