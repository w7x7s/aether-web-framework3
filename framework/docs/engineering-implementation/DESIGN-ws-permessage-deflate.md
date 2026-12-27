# Design - WebSocket permessage-deflate (RFC 7692)

Status: IMPLEMENTED (see PROGRESS.md item 16). Source inspiration: uWebSockets
`src/PerMessageDeflate.h`, `src/WebSocketExtensions.h` (negotiation and per-message
deflate with bounded buffers). Aether's current state: no extension support;
`websocket/src/lib.rs` documents "Extensions (permessage-deflate) are not implemented".

## Why it is worth doing

Compression is the one WebSocket capability every studied C/C++ implementation has
and Aether lacks. Doing it in Rust with explicit bounds is how we can be *better*:
uWS optimizes for speed with a large shared zlib context; Aether can make the
memory and decompression limits part of the type contract.

## Non-negotiable safety rules

1. **Bounded inflation.** A compressed message may inflate to gigabytes. Decode
   with a fixed output buffer and refuse as soon as the total would exceed
   `WebSocketLimits::max_message_bytes` (RFC 7692 leaves this to the endpoint).
2. **RSV1 only where legal.** RSV1 on the first data frame of a message means
   "compressed". It must be rejected on continuation frames, on control frames,
   and on any frame when the extension was not negotiated.
3. **No trust in negotiated parameters.** `client_max_window_bits` etc. are
   parsed with explicit ranges (8..=15) and unsupported offers are declined.
4. **No context takeover in v1.** Negotiate
   `server_no_context_takeover; client_no_context_takeover`, so each message is
   independent and the per-connection state is bounded and resettable.

## What uWebSockets does (source evidence) and what Aether changes

Read from `C:\tmp\uwebsockets-src\src\PerMessageDeflate.h` and `WebSocketExtensions.h`:

- Negotiation is a token-hash parser over the offer; it understands
  `permessage-deflate`, both no-context-takeover parameters, window-bit parameters,
  and the legacy `x-webkit-deflate-frame` alias.
- Deflate uses raw zlib with `Z_SYNC_FLUSH`, then strips the trailing four bytes.
- Inflate appends the `00 00 ff ff` tail **in place** over the caller's buffer and
  restores the overwritten bytes afterwards, bounding output by the caller's
  `maxPayloadLength`.
- Compressor/inflater contexts can be shared or dedicated, with a configurable
  window.

Aether keeps the mechanism but changes three things for safety and honesty:

1. Never mutate the input buffer to append the tail; assemble the deflate stream in
   an owned buffer (the Rust borrow rules make the C trick unnecessary and unsafe).
2. Check the decompressed size **while** decoding, not only after, so a bomb cannot
   force a large intermediate allocation before being rejected.
3. v1 negotiates no context takeover in both directions, so per-connection state is
   fixed and resettable.

## Negotiation (handshake)

- Input: every `Sec-WebSocket-Extensions` field value (comma-separated offers,
  each with `;` parameters).
- Accept only `permessage-deflate`; decline the extension (no header) if absent
  or malformed. If we accept, answer:
  `permessage-deflate; server_no_context_takeover; client_no_context_takeover`.
- `x-webkit-deflate-frame` is deliberately not supported (legacy, Safari alias).
- The response header is emitted by the 101 writer in `serve`, beside the
  subprotocol echo.

## Frame and message handling

- Incoming: first data frame with RSV1 -> compressed message; assemble payload as
  today, then inflate with a 32 KiB window and `max_message_bytes` cap. Trailing
  `00 00 ff ff` is appended before inflating and the final four bytes are dropped
  from the writer's output (RFC 7692 section 7.2.1).
- Outgoing: compress only when `payload.len() >= threshold` (128 bytes) and
  compression was negotiated; set RSV1 on the single data frame written by
  `send_text`/`send_binary`; strip the trailing `00 00 ff ff` that sync flush
  produces.
- Control frames are never compressed and never carry RSV1.

## Memory model

- One inflater + one deflater per connection (window 32 KiB each) when negotiated.
- With no context takeover both are reset per message, so a pathological message
  cannot grow the state beyond the fixed window.
- Compression buffers are ordinary connection-held bytes and are priced like the
  current frame buffers (StreamCharge / connection registration on the serve path).

## API and feature wiring

- `aether-websocket` gains an optional `compression` feature backed by the
  workspace `flate2`.
- `aether`'s existing `compression` feature forwards to it weakly
  (`aether-websocket?/compression`), so `compression` without `websocket` still
  builds.
- `WebSocketLimits` stays unchanged in v1: when the feature is compiled and the
  client offers the extension, it is negotiated. A future explicit knob can be
  added without breaking struct literals via a builder method.

## Verification plan

| Test | Proves |
|---|---|
| Negotiation: valid offer, absent offer, malformed params | response header correctness |
| Echo a compressed text and binary message | roundtrip |
| Inflate a message that would exceed the limit | bounded refusal, no OOM |
| RSV1 on continuation/control/unnegotiated frame | protocol error |
| Uncompressed messages still roundtrip | no regression |
| Existing websocket unit tests and `http_e2e` websocket tests | behavior preserved |

## Risks

- The upgrade path in `serve` is delicate (sentinel handoff); the extension header is
  added only where the 101 is already written by the frontend.
- `flate2` in the websocket crate increases the build graph for users who enable it;
  the feature stays opt-in.
- Compression is a CPU trade: only compress above a threshold, and never claim a
  throughput win without measurement.
