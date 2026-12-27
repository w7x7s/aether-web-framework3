# hamza-findings-cross-framework-insights — Cross-Framework Insights

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md`
- role: framework-docs / kind: markdown / status: live
- size: 7.1 KiB, 129 line(s), sha256 `1c406a0ca79c`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED (synthesis of cross-project source inspection) **Source:** All inspected Aether source files and reference project source - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:3`

## Headings

- # hamza-findings-cross-framework-insights — Cross-Framework Insights
- ## Insight 1: Composable service architecture (Axum + ntex)
- ## Insight 2: Worker-local state without abandoning Tokio (Actix + Tokio)
- ## Insight 3: Zero-copy request representation (Xitca + Hyper)
- ## Insight 4: Connection lifecycle and async streaming (Drogon + Cinatra)
- ## Insight 5: Efficient WebSocket messaging and event integration (uWebSockets + Tokio)
- ## Insight 6: Explicit resource separation and bounded execution (Oat++ + Tokio)
- ## Insight 7: Rust ownership + C allocation strategies (facil.io + Rust)
- ## Insight 8: Event loop engine selection (facil.io 0.7.x)
- ## Summary: highest-value combinations

## Key lines (verbatim)

- [number] **Insight:** uWebSockets pre-compresses WebSocket messages once and reuses them for broadcast. Aether's WebSocket allocates `max_message_bytes + max_frame_bytes + 16KiB` per session without pre-compression. - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:68`

## Decision coverage (verbatim)

### hamza-findings-cross-framework-insights — Cross-Framework Insights - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED (synthesis of cross-project source inspection)
**Source:** All inspected Aether source files and reference project source - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:3`

### Insight 1: Composable service architecture (Axum + ntex) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:8`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:16`

- Benefits: ecosystem access, interop, proven pattern - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:17`

- Complexity: medium (rewrite middleware layer) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:18`

- Runtime overhead: similar or lower (tower `poll_ready` backpressure) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:19`

- Compatibility: breaking change to middleware API - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:20`

### Insight 2: Worker-local state without abandoning Tokio (Actix + Tokio) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:22`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:30`

- Benefits: reduced contention, better cache locality - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:31`

- Complexity: medium (state resolution logic) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:32`

- Runtime overhead: lower for worker-local state - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:33`

- Compatibility: additive (existing global API preserved) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:34`

### Insight 3: Zero-copy request representation (Xitca + Hyper) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:36`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:44`

- Benefits: zero-allocation param access - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:45`

- Complexity: medium (lifetime management) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:46`

- Runtime overhead: lower for read-only handlers - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:47`

- Compatibility: additive (owned API preserved) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:48`

### Insight 4: Connection lifecycle and async streaming (Drogon + Cinatra) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:50`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:58`

- Benefits: clearer lifecycle, easier to add protocols - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:59`

- Complexity: medium (refactor transport/serve boundary) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:60`

- Runtime overhead: similar - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:61`

- Compatibility: internal only - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:62`

### Insight 5: Efficient WebSocket messaging and event integration (uWebSockets + Tokio) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:64`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:72`

- Benefits: lower CPU for broadcast WebSocket - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:73`

- Complexity: medium (compression buffer management) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:74`

- Runtime overhead: lower for broadcast, higher memory (pre-compressed copies) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:75`

- Compatibility: additive - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:76`

### Insight 6: Explicit resource separation and bounded execution (Oat++ + Tokio) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:78`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:86`

- Benefits: clearer architecture, easier to reason about resources - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:87`

- Complexity: low (documentation + minor refactor) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:88`

- Runtime overhead: none - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:89`

- Compatibility: none (documentation only) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:90`

### Insight 7: Rust ownership + C allocation strategies (facil.io + Rust) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:92`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:100`

- Benefits: confirmation of existing design - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:101`

- Complexity: none - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:102`

- Runtime overhead: none - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:103`

- Compatibility: none - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:104`

### Insight 8: Event loop engine selection (facil.io 0.7.x) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:106`

**Evaluation:** - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:114`

- Benefits: potentially lower overhead - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:115`

- Complexity: high (Tokio integration) - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:116`

- Runtime overhead: marginally lower - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:117`

- Compatibility: none - `framework/docs/engineering-research/hamza-findings-cross-framework-insights.md:118`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-findings-cross-framework-insights — Cross-Framework Insights | 1 | 4 |
| Insight 1: Composable service architecture (Axum + ntex) | 8 | 5 |
| Insight 2: Worker-local state without abandoning Tokio (Actix + Tokio) | 22 | 5 |
| Insight 3: Zero-copy request representation (Xitca + Hyper) | 36 | 5 |
| Insight 4: Connection lifecycle and async streaming (Drogon + Cinatra) | 50 | 5 |
| Insight 5: Efficient WebSocket messaging and event integration (uWebSockets + Tokio) | 64 | 5 |
| Insight 6: Explicit resource separation and bounded execution (Oat++ + Tokio) | 78 | 5 |
| Insight 7: Rust ownership + C allocation strategies (facil.io + Rust) | 92 | 5 |
| Insight 8: Event loop engine selection (facil.io 0.7.x) | 106 | 5 |
| Summary: highest-value combinations | 120 | 0 |

per-file cap: 577 quoted decision lines

