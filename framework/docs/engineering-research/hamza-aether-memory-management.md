# hamza-aether-memory-management — Aether Memory Management

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/request_body.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs`

## 1. Memory model overview

Aether uses a connection-level memory budget rather than per-request heap unboundedness. Each connection registers a base memory charge and is re-priced as buffers grow/shrink. The scheduler engine tracks total memory and can refuse admission (503) when the budget is exceeded.

## 2. Connection memory charges

Defined in `scheduling.rs`:

| Constant | Value | Meaning |
|---|---|---|
| `CONN_BASE_MEMORY` | 32 KiB | Per-socket overhead while holding nothing |
| `CONN_BUF_INITIAL_CAPACITY` | 8 KiB | Initial read buffer (inside base charge) |
| `WRITE_BUF_INITIAL_CAPACITY` | 4 KiB | Initial write buffer (inside base charge) |
| `EXTENSION_ENTRY_MEMORY` | 160 bytes | Per-extension-map-entry overhead |

`CONN_BASE_MEMORY` pays for the socket, initial buffers, and per-connection bookkeeping. An idle keep-alive connection carries only this charge — it does not reserve its maximum possible body for the whole connection lifetime.

## 3. HeaderStore — contiguous value buffer

`HeaderStore` (`app.rs:373`):
- `fields: SmallVec<[(HeaderName, SmallVec<[LineRange; 2]>); 8]>` — inline entry array (8 inline fields)
- `values: String` — all field values contiguous in one buffer

Each field line is a `LineRange = Range<u32>` into `values`. Header names are `HeaderName = Cow<'static, str>` — interned common names (`INTERNED_FIELD_NAMES`, 36 entries) are borrowed `&'static str`; uncommon names are lowercased owned `String`.

Cost model: at most two heap blocks per request — the inline entry array (usually stack) and one `String` for all values. vs. a `HashMap<String,String>` which charges one block for the table plus one per field line.

`with_value_capacity(bytes)` pre-reserves the value buffer exactly, so it never grows past declared length.

## 4. Request body buffering

Buffered requests copy the body into `RequestParts.body: Bytes` before the handler runs (`parser.rs` `RequestView::parse`). The parser borrows from the socket buffer; `RequestContext.body` is an owned `Bytes` copy.

Streamed requests use `RequestBody` / `BodyWriter` — a one-slot lane (`request_body.rs`):
- `Lane.slot: Option<Bytes>` — at most one chunk ahead of the handler
- Pump reads socket → lane slot; handler takes slot → pump reads next
- Client's TCP window is the backpressure; server never queues ahead of the handler

`BodyWriter::held()` returns the bytes currently in the slot, charged to the connection's memory registration.

## 5. ChunkedBodyDecoder

`ChunkedBodyDecoder` (`http/src/parser.rs:882`):
- `body: Vec<u8>` — decoded payload accumulated
- `pos: usize` — wire offset of next unvalidated byte
- `body_bytes()` / `body_capacity_bytes()` — live length vs. allocated capacity (Vec doubling means 1.5 MiB body may occupy 2 MiB block)

For streamed chunked bodies, `stream_feed()` decodes and hands payload out immediately, clearing `self.body` after each feed — resident memory stays at "one wire window + one decoded window" rather than "the whole body".

## 6. Response memory

`Response` (`http/src/response.rs`):
- `body: Bytes` — reference-counted, cheap to clone
- `headers: SmallVec<[(static str, Cow<static str>); 2]>` — 2 inline header entries, spills to heap beyond
- `stream: Option<BodyStream>` — pull-based, one chunk at a time, no whole-body buffering

`BodyStream::from_chunks()` collects chunks into a `Vec` then iterates — the chunks themselves are `Bytes` (refcounted). A streaming response holds one chunk plus what the socket/send buffer hasn't drained.

## 7. Extension pricing

`Extensions` (`aether/src/extensions.rs` — not deep-read, referenced in scheduling.rs docs):
- `insert_sized(value, owned_heap)` declares heap bytes behind a value so the request's memory registration can hold them
- Without declaration, budget sees only container + inline size (24 bytes for a `String` regardless of pointed-to megabytes)
- `EXTENSION_ENTRY_MEMORY = 160` per entry covers map overhead

`ctx.extension_charged_bytes()` and `attach_extension_charge(layer, job_id)` route charges to the handler's scheduler job; released with the job.

## 8. Re-pricing

`reprice_conn_memory()` (referenced in `app.rs`, used by `body_pump.rs:check_budget`) updates the connection's registration after each pump step:
- `Reprice::Updated(value)` — charge changed
- `Reprice::Unchanged` — no change
- `Reprice::OverBudget` — grow refused, body fails with `TooLarge`

Charges computed in `body_pump.rs:check_budget()`:
```
buffered = conn_buffer_charge(conn_buf) + writer.held() + (chunked ? body_capacity_bytes : 0)
```

## 9. RequestArena (unused by default path)

`aether_core::RequestArena` — request-scoped bump arena, documented in `lib.rs` as available but not used by the default server path. Bodies are copied into owned `Bytes` instead. Reset requires `&mut` for safety. See MEM-001.

## 10. Allocation hotspots (inferred)

| Site | Allocation per request | Mitigation present? |
|---|---|---|
| Header values String | 1 (contiguous, pre-reserved) | Yes — HeaderStore |
| Header field names | 0 for interned, 1 String for uncommon | Yes — INTERNED_FIELD_NAMES |
| Request ID string | 1 (manual hex, one alloc) | Partial — avoids double grow |
| Params HashMap | 1 table + entries on match | No — ROUTER-004 |
| Path copy for log | 1 when logging enabled | Yes — conditional copy |
| Body Bytes copy | 1 for buffered requests | No — unavoidable without zero-copy handoff |
| Handler future box | 1 for async handlers | Partial — Arc clone only |

## 11. Open questions / needs verification

- Exact `conn_buffer_charge()` implementation (referenced but not in inspected files)
- Whether `RequestArena` is used anywhere in production path
- Memory cost of `HandlerEntry::Async` (`Arc<dyn Fn>`) vs sync
- Extension map shape — `Option<Box<HashMap<...>>>` referenced in scheduling.rs comments but `extensions.rs` not deep-read

## Related findings

- MEM-001: extension pricing best-effort by design
- HTTP-002: streamed one-slot lane + repricing
- PERF-004: router params clone on match
- PERF-002: request-id alloc/copy per request
