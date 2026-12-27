# hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md`
- role: framework-docs / kind: markdown / status: dated
- size: 3.5 KiB, 58 line(s), sha256 `d24212a35c42`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (source inspection) **Sources:** hamza-aether-memory-management.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:3`

## Headings

- # hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison
- ## 1. Buffer management
- ## 2. Connection memory budget
- ## 3. Allocation hotspots (Aether vs references)
- ## 4. Cross-framework memory insights
- ## Related findings

## Key lines (verbatim)

- [number] **uWebSockets + Tokio: Efficient WebSocket messaging** — uWebSockets' `PreparedMessage` pre-compresses and co-allocates message+metadata. Aether's WebSocket uses separate buffers (`max_message_bytes + max_frame_bytes + 16KiB`). - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:52`

## Decision coverage (verbatim)

### hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-memory-management.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:3`

### 1. Buffer management - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:8`

**Aether weakness:** Buffered body copied into owned `Bytes` before handler — no zero-copy path from parser to handler (Xitca does better with `PathRef`). - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:22`

### 2. Connection memory budget - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:24`

**Aether strength:** Connection memory budget with per-chunk re-pricing is more granular than simple max-connections. Idle keep-alive connections pay only `CONN_BASE_MEMORY` (32 KiB). - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:35`

### 4. Cross-framework memory insights - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:49`

- **Xitca + Hyper: Efficient request representation** — Xitca's zero-copy extractors borrow from the request buffer instead of copying into owned types. Aether's parser already borrows (`RequestView`), but `RequestContext` converts to owned `String`/`Bytes`. - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:51`

- **uWebSockets + Tokio: Efficient WebSocket messaging** — uWebSockets' `PreparedMessage` pre-compresses and co-allocates message+metadata. Aether's WebSocket uses separate buffers (`max_message_bytes + max_frame_bytes + 16KiB`). - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:52`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:54`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:56`

- PERF-004: router params clone on match - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:57`

- HTTP-002: streamed one-slot lane + repricing - `framework/docs/engineering-research/hamza-comparisons-memory-and-allocation.md:58`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-memory-and-allocation — Memory and Allocation Comparison | 1 | 4 |
| 1. Buffer management | 8 | 1 |
| 2. Connection memory budget | 24 | 1 |
| 3. Allocation hotspots (Aether vs references) | 37 | 0 |
| 4. Cross-framework memory insights | 49 | 2 |
| Related findings | 54 | 3 |

per-file cap: 577 quoted decision lines

