# hamza-aether-memory-management — Aether Memory Management

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-memory-management.md`
- role: framework-docs / kind: markdown / status: live
- size: 6.4 KiB, 115 line(s), sha256 `0b2981208898`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/request_body.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs` - `framework/docs/engineering-research/hamza-aether-memory-management.md:3`

## Headings

- # hamza-aether-memory-management — Aether Memory Management
- ## 1. Memory model overview
- ## 2. Connection memory charges
- ## 3. HeaderStore — contiguous value buffer
- ## 4. Request body buffering
- ## 5. ChunkedBodyDecoder
- ## 6. Response memory
- ## 7. Extension pricing
- ## 8. Re-pricing
- ## 9. RequestArena (unused by default path)
- ## 10. Allocation hotspots (inferred)
- ## 11. Open questions / needs verification
- ## Related findings

## Key lines (verbatim)

- [decision] Aether uses a connection-level memory budget rather than per-request heap unboundedness. Each connection registers a base memory charge and is re-priced as buffers grow/shrink. The scheduler engine tracks total memory and can refuse admission (503) when the budget is exceeded. - `framework/docs/engineering-research/hamza-aether-memory-management.md:10`
- [decision] `with_value_capacity(bytes)` pre-reserves the value buffer exactly, so it never grows past declared length. - `framework/docs/engineering-research/hamza-aether-memory-management.md:35`
- [decision] Client's TCP window is the backpressure; server never queues ahead of the handler - `framework/docs/engineering-research/hamza-aether-memory-management.md:44`
- [number] `body_bytes()` / `body_capacity_bytes()` — live length vs. allocated capacity (Vec doubling means 1.5 MiB body may occupy 2 MiB block) - `framework/docs/engineering-research/hamza-aether-memory-management.md:53`
- [decision] `Reprice::OverBudget` — grow refused, body fails with `TooLarge` - `framework/docs/engineering-research/hamza-aether-memory-management.md:80`

## Decision coverage (verbatim)

### hamza-aether-memory-management — Aether Memory Management - `framework/docs/engineering-research/hamza-aether-memory-management.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/body_pump.rs`, `framework/aether/src/request_body.rs`, `framework/http/src/parser.rs`, `framework/http/src/response.rs` - `framework/docs/engineering-research/hamza-aether-memory-management.md:3`

### 1. Memory model overview - `framework/docs/engineering-research/hamza-aether-memory-management.md:8`

Aether uses a connection-level memory budget rather than per-request heap unboundedness. Each connection registers a base memory charge and is re-priced as buffers grow/shrink. The scheduler engine tracks total memory and can refuse admission (503) when the budget is exceeded. - `framework/docs/engineering-research/hamza-aether-memory-management.md:10`

### 2. Connection memory charges - `framework/docs/engineering-research/hamza-aether-memory-management.md:12`

`CONN_BASE_MEMORY` pays for the socket, initial buffers, and per-connection bookkeeping. An idle keep-alive connection carries only this charge — it does not reserve its maximum possible body for the whole connection lifetime. - `framework/docs/engineering-research/hamza-aether-memory-management.md:23`

### 3. HeaderStore — contiguous value buffer - `framework/docs/engineering-research/hamza-aether-memory-management.md:25`

- `fields: SmallVec<[(HeaderName, SmallVec<[LineRange; 2]>); 8]>` — inline entry array (8 inline fields) - `framework/docs/engineering-research/hamza-aether-memory-management.md:28`

- `values: String` — all field values contiguous in one buffer - `framework/docs/engineering-research/hamza-aether-memory-management.md:29`

`with_value_capacity(bytes)` pre-reserves the value buffer exactly, so it never grows past declared length. - `framework/docs/engineering-research/hamza-aether-memory-management.md:35`

### 4. Request body buffering - `framework/docs/engineering-research/hamza-aether-memory-management.md:37`

- `Lane.slot: Option<Bytes>` — at most one chunk ahead of the handler - `framework/docs/engineering-research/hamza-aether-memory-management.md:42`

- Pump reads socket → lane slot; handler takes slot → pump reads next - `framework/docs/engineering-research/hamza-aether-memory-management.md:43`

- Client's TCP window is the backpressure; server never queues ahead of the handler - `framework/docs/engineering-research/hamza-aether-memory-management.md:44`

`BodyWriter::held()` returns the bytes currently in the slot, charged to the connection's memory registration. - `framework/docs/engineering-research/hamza-aether-memory-management.md:46`

### 5. ChunkedBodyDecoder - `framework/docs/engineering-research/hamza-aether-memory-management.md:48`

- `body: Vec<u8>` — decoded payload accumulated - `framework/docs/engineering-research/hamza-aether-memory-management.md:51`

- `pos: usize` — wire offset of next unvalidated byte - `framework/docs/engineering-research/hamza-aether-memory-management.md:52`

- `body_bytes()` / `body_capacity_bytes()` — live length vs. allocated capacity (Vec doubling means 1.5 MiB body may occupy 2 MiB block) - `framework/docs/engineering-research/hamza-aether-memory-management.md:53`

For streamed chunked bodies, `stream_feed()` decodes and hands payload out immediately, clearing `self.body` after each feed — resident memory stays at "one wire window + one decoded window" rather than "the whole body". - `framework/docs/engineering-research/hamza-aether-memory-management.md:55`

### 6. Response memory - `framework/docs/engineering-research/hamza-aether-memory-management.md:57`

- `body: Bytes` — reference-counted, cheap to clone - `framework/docs/engineering-research/hamza-aether-memory-management.md:60`

- `headers: SmallVec<[(static str, Cow<static str>); 2]>` — 2 inline header entries, spills to heap beyond - `framework/docs/engineering-research/hamza-aether-memory-management.md:61`

- `stream: Option<BodyStream>` — pull-based, one chunk at a time, no whole-body buffering - `framework/docs/engineering-research/hamza-aether-memory-management.md:62`

`BodyStream::from_chunks()` collects chunks into a `Vec` then iterates — the chunks themselves are `Bytes` (refcounted). A streaming response holds one chunk plus what the socket/send buffer hasn't drained. - `framework/docs/engineering-research/hamza-aether-memory-management.md:64`

### 7. Extension pricing - `framework/docs/engineering-research/hamza-aether-memory-management.md:66`

- `insert_sized(value, owned_heap)` declares heap bytes behind a value so the request's memory registration can hold them - `framework/docs/engineering-research/hamza-aether-memory-management.md:69`

- Without declaration, budget sees only container + inline size (24 bytes for a `String` regardless of pointed-to megabytes) - `framework/docs/engineering-research/hamza-aether-memory-management.md:70`

- `EXTENSION_ENTRY_MEMORY = 160` per entry covers map overhead - `framework/docs/engineering-research/hamza-aether-memory-management.md:71`

`ctx.extension_charged_bytes()` and `attach_extension_charge(layer, job_id)` route charges to the handler's scheduler job; released with the job. - `framework/docs/engineering-research/hamza-aether-memory-management.md:73`

### 8. Re-pricing - `framework/docs/engineering-research/hamza-aether-memory-management.md:75`

`reprice_conn_memory()` (referenced in `app.rs`, used by `body_pump.rs:check_budget`) updates the connection's registration after each pump step: - `framework/docs/engineering-research/hamza-aether-memory-management.md:77`

- `Reprice::Updated(value)` — charge changed - `framework/docs/engineering-research/hamza-aether-memory-management.md:78`

- `Reprice::Unchanged` — no change - `framework/docs/engineering-research/hamza-aether-memory-management.md:79`

- `Reprice::OverBudget` — grow refused, body fails with `TooLarge` - `framework/docs/engineering-research/hamza-aether-memory-management.md:80`

Charges computed in `body_pump.rs:check_budget()`: - `framework/docs/engineering-research/hamza-aether-memory-management.md:82`

### 9. RequestArena (unused by default path) - `framework/docs/engineering-research/hamza-aether-memory-management.md:87`

`aether_core::RequestArena` — request-scoped bump arena, documented in `lib.rs` as available but not used by the default server path. Bodies are copied into owned `Bytes` instead. Reset requires `&mut` for safety. See MEM-001. - `framework/docs/engineering-research/hamza-aether-memory-management.md:89`

### 11. Open questions / needs verification - `framework/docs/engineering-research/hamza-aether-memory-management.md:103`

- Exact `conn_buffer_charge()` implementation (referenced but not in inspected files) - `framework/docs/engineering-research/hamza-aether-memory-management.md:105`

- Whether `RequestArena` is used anywhere in production path - `framework/docs/engineering-research/hamza-aether-memory-management.md:106`

- Memory cost of `HandlerEntry::Async` (`Arc<dyn Fn>`) vs sync - `framework/docs/engineering-research/hamza-aether-memory-management.md:107`

- Extension map shape — `Option<Box<HashMap<...>>>` referenced in scheduling.rs comments but `extensions.rs` not deep-read - `framework/docs/engineering-research/hamza-aether-memory-management.md:108`

### Related findings - `framework/docs/engineering-research/hamza-aether-memory-management.md:110`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-aether-memory-management.md:112`

- HTTP-002: streamed one-slot lane + repricing - `framework/docs/engineering-research/hamza-aether-memory-management.md:113`

- PERF-004: router params clone on match - `framework/docs/engineering-research/hamza-aether-memory-management.md:114`

- PERF-002: request-id alloc/copy per request - `framework/docs/engineering-research/hamza-aether-memory-management.md:115`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-memory-management — Aether Memory Management | 1 | 4 |
| 1. Memory model overview | 8 | 1 |
| 2. Connection memory charges | 12 | 1 |
| 3. HeaderStore — contiguous value buffer | 25 | 3 |
| 4. Request body buffering | 37 | 4 |
| 5. ChunkedBodyDecoder | 48 | 4 |
| 6. Response memory | 57 | 4 |
| 7. Extension pricing | 66 | 4 |
| 8. Re-pricing | 75 | 5 |
| 9. RequestArena (unused by default path) | 87 | 1 |
| 10. Allocation hotspots (inferred) | 91 | 0 |
| 11. Open questions / needs verification | 103 | 4 |
| Related findings | 110 | 4 |

per-file cap: 577 quoted decision lines

