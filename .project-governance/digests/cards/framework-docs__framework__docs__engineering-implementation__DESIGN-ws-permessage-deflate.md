# Design - WebSocket permessage-deflate (RFC 7692)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.5 KiB, 112 line(s), sha256 `5d0b27482b42`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Status: IMPLEMENTED (see PROGRESS.md item 16). Source inspiration: uWebSockets `src/PerMessageDeflate.h`, `src/WebSocketExtensions.h` (negotiation and per-message deflate with bounded buffers). Aether's current state: no extension support; `websocket/src/lib.rs` documents "Extensions (permessage-deflate) are not implemented". - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:3`

## Headings

- # Design - WebSocket permessage-deflate (RFC 7692)
- ## Why it is worth doing
- ## Non-negotiable safety rules
- ## What uWebSockets does (source evidence) and what Aether changes
- ## Negotiation (handshake)
- ## Frame and message handling
- ## Memory model
- ## API and feature wiring
- ## Verification plan
- ## Risks

## Key lines (verbatim)

- [decision] **Bounded inflation.** A compressed message may inflate to gigabytes. Decode with a fixed output buffer and refuse as soon as the total would exceed `WebSocketLimits::max_message_bytes` (RFC 7692 leaves this to the endpoint). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:17`
- [decision] **RSV1 only where legal.** RSV1 on the first data frame of a message means "compressed". It must be rejected on continuation frames, on control frames, and on any frame when the extension was not negotiated. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:20`
- [decision] Never mutate the input buffer to append the tail; assemble the deflate stream in an owned buffer (the Rust borrow rules make the C trick unnecessary and unsafe). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:45`
- [decision] Check the decompressed size **while** decoding, not only after, so a bomb cannot force a large intermediate allocation before being rejected. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:47`

## Decision coverage (verbatim)

### Design - WebSocket permessage-deflate (RFC 7692) - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:1`

Status: IMPLEMENTED (see PROGRESS.md item 16). Source inspiration: uWebSockets
`src/PerMessageDeflate.h`, `src/WebSocketExtensions.h` (negotiation and per-message
deflate with bounded buffers). Aether's current state: no extension support;
`websocket/src/lib.rs` documents "Extensions (permessage-deflate) are not implemented". - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:3`

### Why it is worth doing - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:8`

Compression is the one WebSocket capability every studied C/C++ implementation has
and Aether lacks. Doing it in Rust with explicit bounds is how we can be *better*:
uWS optimizes for speed with a large shared zlib context; Aether can make the
memory and decompression limits part of the type contract. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:10`

### Non-negotiable safety rules - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:15`

1. **Bounded inflation.** A compressed message may inflate to gigabytes. Decode
   with a fixed output buffer and refuse as soon as the total would exceed
   `WebSocketLimits::max_message_bytes` (RFC 7692 leaves this to the endpoint). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:17`

2. **RSV1 only where legal.** RSV1 on the first data frame of a message means
   "compressed". It must be rejected on continuation frames, on control frames,
   and on any frame when the extension was not negotiated. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:20`

3. **No trust in negotiated parameters.** `client_max_window_bits` etc. are
   parsed with explicit ranges (8..=15) and unsupported offers are declined. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:23`

4. **No context takeover in v1.** Negotiate
   `server_no_context_takeover; client_no_context_takeover`, so each message is
   independent and the per-connection state is bounded and resettable. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:25`

### What uWebSockets does (source evidence) and what Aether changes - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:29`

- Negotiation is a token-hash parser over the offer; it understands
  `permessage-deflate`, both no-context-takeover parameters, window-bit parameters,
  and the legacy `x-webkit-deflate-frame` alias. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:33`

- Deflate uses raw zlib with `Z_SYNC_FLUSH`, then strips the trailing four bytes. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:36`

- Inflate appends the `00 00 ff ff` tail **in place** over the caller's buffer and
  restores the overwritten bytes afterwards, bounding output by the caller's
  `maxPayloadLength`. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:37`

- Compressor/inflater contexts can be shared or dedicated, with a configurable
  window. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:40`

Aether keeps the mechanism but changes three things for safety and honesty: - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:43`

1. Never mutate the input buffer to append the tail; assemble the deflate stream in
   an owned buffer (the Rust borrow rules make the C trick unnecessary and unsafe). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:45`

2. Check the decompressed size **while** decoding, not only after, so a bomb cannot
   force a large intermediate allocation before being rejected. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:47`

3. v1 negotiates no context takeover in both directions, so per-connection state is
   fixed and resettable. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:49`

### Negotiation (handshake) - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:52`

- Input: every `Sec-WebSocket-Extensions` field value (comma-separated offers,
  each with `;` parameters). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:54`

- Accept only `permessage-deflate`; decline the extension (no header) if absent
  or malformed. If we accept, answer:
  `permessage-deflate; server_no_context_takeover; client_no_context_takeover`. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:56`

- `x-webkit-deflate-frame` is deliberately not supported (legacy, Safari alias). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:59`

- The response header is emitted by the 101 writer in `serve`, beside the
  subprotocol echo. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:60`

### Frame and message handling - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:63`

- Incoming: first data frame with RSV1 -> compressed message; assemble payload as
  today, then inflate with a 32 KiB window and `max_message_bytes` cap. Trailing
  `00 00 ff ff` is appended before inflating and the final four bytes are dropped
  from the writer's output (RFC 7692 section 7.2.1). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:65`

- Outgoing: compress only when `payload.len() >= threshold` (128 bytes) and
  compression was negotiated; set RSV1 on the single data frame written by
  `send_text`/`send_binary`; strip the trailing `00 00 ff ff` that sync flush
  produces. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:69`

- Control frames are never compressed and never carry RSV1. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:73`

### Memory model - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:75`

- One inflater + one deflater per connection (window 32 KiB each) when negotiated. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:77`

- With no context takeover both are reset per message, so a pathological message
  cannot grow the state beyond the fixed window. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:78`

- Compression buffers are ordinary connection-held bytes and are priced like the
  current frame buffers (StreamCharge / connection registration on the serve path). - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:80`

### API and feature wiring - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:83`

- `aether-websocket` gains an optional `compression` feature backed by the
  workspace `flate2`. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:85`

- `aether`'s existing `compression` feature forwards to it weakly
  (`aether-websocket?/compression`), so `compression` without `websocket` still
  builds. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:87`

- `WebSocketLimits` stays unchanged in v1: when the feature is compiled and the
  client offers the extension, it is negotiated. A future explicit knob can be
  added without breaking struct literals via a builder method. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:90`

### Risks - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:105`

- The upgrade path in `serve` is delicate (sentinel handoff); the extension header is
  added only where the 101 is already written by the frontend. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:107`

- `flate2` in the websocket crate increases the build graph for users who enable it;
  the feature stays opt-in. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:109`

- Compression is a CPU trade: only compress above a threshold, and never claim a
  throughput win without measurement. - `framework/docs/engineering-implementation/DESIGN-ws-permessage-deflate.md:111`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Design - WebSocket permessage-deflate (RFC 7692) | 1 | 4 |
| Why it is worth doing | 8 | 4 |
| Non-negotiable safety rules | 15 | 11 |
| What uWebSockets does (source evidence) and what Aether changes | 29 | 16 |
| Negotiation (handshake) | 52 | 8 |
| Frame and message handling | 63 | 9 |
| Memory model | 75 | 5 |
| API and feature wiring | 83 | 8 |
| Verification plan | 94 | 0 |
| Risks | 105 | 6 |

per-file cap: 577 quoted decision lines

