# hamza-aether-performance-analysis — Aether Performance Analysis

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-performance-analysis.md`
- role: framework-docs / kind: markdown / status: live
- size: 3.7 KiB, 79 line(s), sha256 `39ddeebb5a0b`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / HYPOTHESIS (source-based, no measurements run) **Source:** All previously inspected Aether source files - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:3`

## Headings

- # hamza-aether-performance-analysis — Aether Performance Analysis
- ## 1. Allocation profile (per request, inferred)
- ## 2. Bottleneck candidates
- ### PERF-001 — Handler clone in dispatch
- ### PERF-002 — Request-id alloc/copy per request
- ### PERF-003 — Request-id dedupe blocked by mutable contract
- ### PERF-004 — Router params clone on match
- ## 3. Memory efficiency
- ## 4. CPU efficiency
- ## 5. No measurements run
- ## 6. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] The same request ID must reach both handler (in `parts`) and response (copied in `serve`). Dedupe would require the response to borrow from `parts`, which moves into dispatch. Hypothesis only — not verified that this is measurable. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:30`

## Decision coverage (verbatim)

### hamza-aether-performance-analysis — Aether Performance Analysis - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / HYPOTHESIS (source-based, no measurements run)
**Source:** All previously inspected Aether source files - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:3`

### PERF-001 — Handler clone in dispatch - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:23`

`dispatch()` clones `HandlerEntry` (`Arc`) before running. The clone is a refcount bump (cheap), but indicates the handler is not moved directly. Verified at `serve.rs:961`. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:24`

### PERF-002 — Request-id alloc/copy per request - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:26`

`next_request_id()` formats a `String`; `serve()` clones `parts.request_id` for the response header. Every request pays one allocation + one clone. Verified at `app.rs:73-90`, `serve.rs:327`. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:27`

### PERF-003 — Request-id dedupe blocked by mutable contract - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:29`

The same request ID must reach both handler (in `parts`) and response (copied in `serve`). Dedupe would require the response to borrow from `parts`, which moves into dispatch. Hypothesis only — not verified that this is measurable. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:30`

### PERF-004 — Router params clone on match - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:32`

`OwnedRoute::from_match()` copies captures into `HashMap<String,String>` on every match. One map allocation + per-entry allocations. Verified at `serve.rs:1230-1242`. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:33`

### 3. Memory efficiency - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:35`

- One-slot streamed body lane — no queue ahead of handler; client TCP window is backpressure - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:38`

- Connection memory budget with per-chunk re-pricing - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:39`

- `HeaderStore` contiguous values + interned names - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:40`

- `Response.body: Bytes` — refcounted, zero-copy clones - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:41`

- `BodyStream` — pull-based, one chunk at a time - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:42`

**Concerns (hypothesis):** - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:44`

- Buffered bodies copied into `Bytes` before handler — no zero-copy path - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:45`

- `ChunkedBodyDecoder.body: Vec<u8>` doubles — 1.5 MiB body in 2 MiB block - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:46`

- `AppStateContainer` single `HashMap` — no sharding, contention under high concurrency - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:47`

### 4. CPU efficiency - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:49`

**Strengths:** - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:51`

- `poll_catching_unwind` — panic isolation without task spawn - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:52`

- Handler runs inline on connection task — no scheduling hop for fast path - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:53`

- `write_http1_to()` hand-written bytes — no `fmt` machinery for status line - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:54`

- Thread-local `Date` cache — one format per second per thread - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:55`

- `Method` bitmask — O(1) method checks - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:56`

**Concerns (hypothesis):** - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:58`

- `Mutex<SchedulerEngine>` single lock for all admission decisions - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:59`

- `poll_catching_unwind` uses `AssertUnwindSafe` + `catch_unwind` — some overhead even on non-panicking path - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:60`

- Header store linear scan for field lookup (O(fields), bounded by 8 inline + spill) - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:61`

### 5. No measurements run - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:63`

No benchmarks have been executed. All performance observations are source-based inferences. See `hamza-benchmarks-benchmark-proposals.md` for proposed measurements. - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:65`

### 6. Open questions - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:67`

- Actual throughput/latency under load (no data) - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:69`

- `Mutex<SchedulerEngine>` contention under concurrent admissions - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:70`

- Handler inline execution impact on keep-alive connection throughput - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:71`

- Comparison against Axum/Actix/ntex/Xitca on equivalent hardware - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:72`

### Related findings - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:74`

- PERF-001 through PERF-004 - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:76`

- MEM-001 - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:77`

- CONC-001 - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:78`

- ROUTER-001 - `framework/docs/engineering-research/hamza-aether-performance-analysis.md:79`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-performance-analysis — Aether Performance Analysis | 1 | 4 |
| 1. Allocation profile (per request, inferred) | 8 | 0 |
| 2. Bottleneck candidates | 21 | 0 |
| PERF-001 — Handler clone in dispatch | 23 | 1 |
| PERF-002 — Request-id alloc/copy per request | 26 | 1 |
| PERF-003 — Request-id dedupe blocked by mutable contract | 29 | 1 |
| PERF-004 — Router params clone on match | 32 | 1 |
| 3. Memory efficiency | 35 | 9 |
| 4. CPU efficiency | 49 | 10 |
| 5. No measurements run | 63 | 1 |
| 6. Open questions | 67 | 4 |
| Related findings | 74 | 4 |

per-file cap: 577 quoted decision lines

