# hamza-aether-performance-analysis — Aether Performance Analysis

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (source-based, no measurements run)
**Source:** All previously inspected Aether source files

## 1. Allocation profile (per request, inferred)

| Site | Allocation | Mitigation |
|---|---|---|
| Header values | 1 `String` (contiguous, pre-reserved) | HeaderStore |
| Header names | 0 (interned) / 1 `String` (uncommon) | `INTERNED_FIELD_NAMES` |
| Request ID | 1 `String` (manual hex) | Single alloc, no double-grow |
| Params `HashMap` | 1 table + entries | None (ROUTER-004) |
| Log path copy | 1 `String` (only when logging enabled) | Conditional |
| Body `Bytes` copy | 1 for buffered requests | Unavoidable without zero-copy |
| Handler future `Arc` | 1 clone at dispatch | `Arc` refcount only |
| Extension map | 1 `HashMap` + entries | First entry ~264 bytes |

## 2. Bottleneck candidates

### PERF-001 — Handler clone in dispatch
`dispatch()` clones `HandlerEntry` (`Arc`) before running. The clone is a refcount bump (cheap), but indicates the handler is not moved directly. Verified at `serve.rs:961`.

### PERF-002 — Request-id alloc/copy per request
`next_request_id()` formats a `String`; `serve()` clones `parts.request_id` for the response header. Every request pays one allocation + one clone. Verified at `app.rs:73-90`, `serve.rs:327`.

### PERF-003 — Request-id dedupe blocked by mutable contract
The same request ID must reach both handler (in `parts`) and response (copied in `serve`). Dedupe would require the response to borrow from `parts`, which moves into dispatch. Hypothesis only — not verified that this is measurable.

### PERF-004 — Router params clone on match
`OwnedRoute::from_match()` copies captures into `HashMap<String,String>` on every match. One map allocation + per-entry allocations. Verified at `serve.rs:1230-1242`.

## 3. Memory efficiency

**Strengths:**
- One-slot streamed body lane — no queue ahead of handler; client TCP window is backpressure
- Connection memory budget with per-chunk re-pricing
- `HeaderStore` contiguous values + interned names
- `Response.body: Bytes` — refcounted, zero-copy clones
- `BodyStream` — pull-based, one chunk at a time

**Concerns (hypothesis):**
- Buffered bodies copied into `Bytes` before handler — no zero-copy path
- `ChunkedBodyDecoder.body: Vec<u8>` doubles — 1.5 MiB body in 2 MiB block
- `AppStateContainer` single `HashMap` — no sharding, contention under high concurrency

## 4. CPU efficiency

**Strengths:**
- `poll_catching_unwind` — panic isolation without task spawn
- Handler runs inline on connection task — no scheduling hop for fast path
- `write_http1_to()` hand-written bytes — no `fmt` machinery for status line
- Thread-local `Date` cache — one format per second per thread
- `Method` bitmask — O(1) method checks

**Concerns (hypothesis):**
- `Mutex<SchedulerEngine>` single lock for all admission decisions
- `poll_catching_unwind` uses `AssertUnwindSafe` + `catch_unwind` — some overhead even on non-panicking path
- Header store linear scan for field lookup (O(fields), bounded by 8 inline + spill)

## 5. No measurements run

No benchmarks have been executed. All performance observations are source-based inferences. See `hamza-benchmarks-benchmark-proposals.md` for proposed measurements.

## 6. Open questions

- Actual throughput/latency under load (no data)
- `Mutex<SchedulerEngine>` contention under concurrent admissions
- Handler inline execution impact on keep-alive connection throughput
- Comparison against Axum/Actix/ntex/Xitca on equivalent hardware

## Related findings

- PERF-001 through PERF-004
- MEM-001
- CONC-001
- ROUTER-001
