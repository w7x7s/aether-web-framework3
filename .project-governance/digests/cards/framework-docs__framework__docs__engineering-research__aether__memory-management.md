# Aether Memory Management (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/memory-management.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.6 KiB, 24 line(s), sha256 `6370b887e5ec`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Bytes-oriented parsing/response: uses `bytes::{Bytes, BytesMut}` (`app.rs`, `http/response.rs`, parser). - `framework/docs/engineering-research/aether/memory-management.md:4`

## Headings

- # Aether Memory Management (Baseline)
- ## Allocation/ownership patterns (VERIFIED)
- ## Request body handling
- ## Response/body
- ## Scheduler memory accounting
- ## Confirmed/hypothesis

## Decision coverage (verbatim)

### Allocation/ownership patterns (VERIFIED) - `framework/docs/engineering-research/aether/memory-management.md:3`

- Bytes-oriented parsing/response: uses `bytes::{Bytes, BytesMut}` (`app.rs`, `http/response.rs`, parser). - `framework/docs/engineering-research/aether/memory-management.md:4`

- Request context stores owned `Bytes` for path/body and `HeaderStore`/extensions/params. - `framework/docs/engineering-research/aether/memory-management.md:5`

- `RequestArena` exists in core but default path does not use it for request allocation (`aether/src/lib.rs` note). - `framework/docs/engineering-research/aether/memory-management.md:6`

### Request body handling - `framework/docs/engineering-research/aether/memory-management.md:8`

- Buffered path: parser/body handling materializes body bytes (with limits). - `framework/docs/engineering-research/aether/memory-management.md:9`

- Streamed path: one-slot lane (`request_body.rs`) prevents frontend read-ahead queue; `body_pump.rs` reprices `conn_buf`/lane/decoder capacity into scheduler registration after steps. - `framework/docs/engineering-research/aether/memory-management.md:10`

- Zero-copy note from prior MVP context: HTTP/1 framed body can be sliced from request block (`MVP10` in prior context; code path in app/serve/body handling should be re-confirmed line-by-line during deep pass). - `framework/docs/engineering-research/aether/memory-management.md:11`

### Response/body - `framework/docs/engineering-research/aether/memory-management.md:13`

- `Response` uses `Bytes` body and `SmallVec`-backed header list (`http/src/response.rs`, `ResponseHeaders`). - `framework/docs/engineering-research/aether/memory-management.md:14`

- Writer avoids duplicate Content-Length hazards by being framing authority. - `framework/docs/engineering-research/aether/memory-management.md:15`

### Scheduler memory accounting - `framework/docs/engineering-research/aether/memory-management.md:17`

- `scheduling.rs` defines `CONN_BASE_MEMORY`, buffer initial capacities, extension entry pricing. - `framework/docs/engineering-research/aether/memory-management.md:18`

- `Extensions` (`extensions.rs`) optionally charges container + `size_of<T>` + declared heap when attached to admitted job; best-effort if no ticket or budget refusal. - `framework/docs/engineering-research/aether/memory-management.md:19`

### Confirmed/hypothesis - `framework/docs/engineering-research/aether/memory-management.md:21`

- CONFIRMED: best-effort extension pricing and non-repriced heap mutation (`extensions.rs` docs). - `framework/docs/engineering-research/aether/memory-management.md:22`

- CONFIRMED: streamed lane bounds memory to one chunk/held bytes. - `framework/docs/engineering-research/aether/memory-management.md:23`

- HYPOTHESIS: avoidable per-request allocs remain in request-id/handler/router clones. - `framework/docs/engineering-research/aether/memory-management.md:24`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Memory Management (Baseline) | 1 | 0 |
| Allocation/ownership patterns (VERIFIED) | 3 | 3 |
| Request body handling | 8 | 3 |
| Response/body | 13 | 2 |
| Scheduler memory accounting | 17 | 2 |
| Confirmed/hypothesis | 21 | 3 |

per-file cap: 577 quoted decision lines

