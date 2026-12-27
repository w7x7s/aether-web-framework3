# Track 100 design note — a request body the handler reads while it arrives

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md`
- role: governance-notes / kind: markdown / status: live
- size: 4.6 KiB, 69 line(s), sha256 `39122b7c6b1a`
- modified: 2026-10-29

## Gist (first paragraph, verbatim)

- Written before the code. Roadmap §19 row 100 names the constraint this note has to satisfy: *the wire budget is the design constraint*. Every decision below is an answer to one question — how does a body larger than the server's held memory stay inside the server's memory budget while the handler is still reading it? - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:3`

## Headings

- # Track 100 design note — a request body the handler reads while it arrives
- ## What is being changed
- ## The four decisions
- ## Framing and limits
- ## What is deliberately out of scope

## Key lines (verbatim)

- [decision] Declared length over `max_stream_body_bytes` is refused with `413` before dispatch — the one refusal that can be made without reading anything. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:54`
- [decision] The body must arrive inside `receive_timeout` counted from the head, not from the last byte: the handler deadline (`request_timeout`) bounds execution, and an upload is not execution. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:57`

## Decision coverage (verbatim)

### Track 100 design note — a request body the handler reads while it arrives - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:1`

Written before the code. Roadmap §19 row 100 names the constraint this note has to satisfy: *the
wire budget is the design constraint*. Every decision below is an answer to one question — how does
a body larger than the server's held memory stay inside the server's memory budget while the
handler is still reading it? - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:3`

### What is being changed - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:8`

Until this track the HTTP/1.1 loop did not dispatch a request until its whole body sat in
`conn_buf` (or in the chunked decoder's copy). That is correct and cheap for ordinary forms, and it
is the reason an upload costs its full length in resident memory, twice while a chunked body is
being decoded. Response streaming (track 99) already proved the pull-based shape on the other
direction; this track applies it to the request. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:10`

## The four decisions - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:16`

**1. Opt-in per route, not automatic.** `ctx.body()` is synchronous and every existing handler
reads it. Switching every request to "dispatch at head, body arrives later" would leave those
handlers reading an empty `Bytes` with no compile error — the worst kind of change. So a route is
registered as streaming (`route_stream` / group equivalent) or it is not, and the frontend knows
before the body moves. A route that is not streaming keeps today's path byte for byte. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:18`

**2. Pull, one slot, no queue.** The handler holds a `RequestBody`; the frontend holds the other
half of a one-chunk lane. The pump reads the socket only when the lane is empty, so a handler that
stops reading stops the socket read: the client's own TCP window becomes the backpressure, not a
queue in the server. This is the same "the consumer decides" rule track 99 used for response
bodies, and it is why the lane is a single slot rather than an `mpsc` channel with a buffer. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:24`

**3. The memory bound is the existing connection registration, updated per chunk.** The live set
during a streamed upload is `conn_buf` (one read), the lane slot (one chunk), and the chunked
decoder's accumulator since its last drain — none of them proportional to the body. They are
re-priced through `reprice_conn_memory` as bytes move, exactly as the buffered path prices
`conn_buf`. A body is therefore bounded by *time* and by a declared cap (`max_stream_body_bytes`),
not by memory. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:30`

**4. A body the handler did not finish reading closes the connection.** Mid-request bytes on a
keep-alive socket are indistinguishable from the next request, and continuing to parse them is
request smuggling by construction. So: pump finished cleanly → the socket may be reused; pump
failed (cap, framing, timeout, peer gone) or was abandoned → the response is written, then FIN,
then a bounded discard of what the peer already queued. The discard is not optional on Windows: a
close over unread received bytes resets the connection and destroys the response the client is
still reading (measured 2026-10-26 for the buffer-budget refusal, recorded on
`refuse_over_budget`). - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:37`

### Framing and limits - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:46`

- `Content-Length` is a promise the pump enforces in both directions: it delivers exactly that many
  bytes and leaves anything after them in `conn_buf` for the next request. A peer that stops early
  is a failed body, not a short one. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:48`

- `chunked` uses the **same** decoder as the buffered path (`ChunkedBodyDecoder`), in a draining
  mode. A second chunk parser would be a second place for a smuggling disagreement to hide; the
  state machine stays single-sourced. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:51`

- Declared length over `max_stream_body_bytes` is refused with `413` before dispatch — the one
  refusal that can be made without reading anything. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:54`

- A chunked body is bounded by the same cap on cumulative payload, checked per chunk. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:56`

- The body must arrive inside `receive_timeout` counted from the head, not from the last byte: the
  handler deadline (`request_timeout`) bounds execution, and an upload is not execution. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:57`

### What is deliberately out of scope - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:60`

- **HTTP/2 DATA frames.** The h2 frontend still collects the body before dispatch. It is tracked as
  row 100b rather than claimed here; the matrix row says `PARTIALLY_IMPLEMENTED` until it lands. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:62`

- **Extractors on a streaming route.** `Json<T>`/`Form<T>` read `ctx.body`, which is empty on a
  streamed request by design. A streaming route reads the body itself (`ctx.read_body(limit)`).
  The documentation states this; making an extractor stream would be a second body API. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:64`

- **`multipart/form-data` parsing.** Unchanged; out of this track's scope entirely. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:67`

- **TLS-specific behaviour.** The pump reads through `crate::transport::Stream`, so it is the same
  code path for plaintext and TLS; nothing here can tell them apart. - `.project-governance/notes/2026-10-29-track-100-streaming-request-body-design.md:68`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Track 100 design note — a request body the handler reads while it arrives | 1 | 4 |
| What is being changed | 8 | 5 |
| The four decisions | 16 | 24 |
| Framing and limits | 46 | 11 |
| What is deliberately out of scope | 60 | 8 |

per-file cap: 577 quoted decision lines

