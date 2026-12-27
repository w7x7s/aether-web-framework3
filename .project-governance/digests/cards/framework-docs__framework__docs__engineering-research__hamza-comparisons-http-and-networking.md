# hamza-comparisons-http-and-networking — HTTP and Networking Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md`
- role: framework-docs / kind: markdown / status: dated
- size: 3.9 KiB, 73 line(s), sha256 `a78f3890a43f`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED (source inspection) **Sources:** hamza-aether-networking-and-http.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:3`

## Headings

- # hamza-comparisons-http-and-networking — HTTP and Networking Comparison
- ## 1. HTTP parsing
- ## 2. Protocol support
- ## 3. Request body handling
- ## 4. Response writing
- ## 5. Cross-platform networking
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-http-and-networking — HTTP and Networking Comparison - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED (source inspection)
**Sources:** hamza-aether-networking-and-http.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:3`

### 1. HTTP parsing - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:8`

**Aether strength:** `ChunkedBodyDecoder` maintains resumable state across reads — each wire byte parsed exactly once, no O(n²) re-decoding. - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:21`

### 2. Protocol support - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:23`

**Aether gap:** No HTTP/3 (QUIC). Xitca-web has it via `http3` feature. - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:35`

### 3. Request body handling - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:37`

**Aether strength:** One-slot streamed body lane — pump cannot read ahead of handler; client's TCP window is backpressure. Verified in `request_body.rs` and `body_pump.rs`. - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:46`

### 4. Response writing - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:48`

**Aether strength:** `write_http1_to()` is the sole framing authority — ignores caller-set `Content-Length`/`Transfer-Encoding`, preventing response splitting. Thread-local `Date` cache removes per-response allocation. - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:56`

### 5. Cross-platform networking - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:58`

**Aether position:** Tokio abstracts platform differences. facil.io's compile-time engine selection is an alternative that could reduce abstraction overhead. - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:67`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:69`

- SEC-001: parser/limits smuggling/budget posture - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:71`

- HTTP-002: streamed one-slot lane + repricing - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:72`

- NET-001: `classify()` uses 25ms sleep granularity - `framework/docs/engineering-research/hamza-comparisons-http-and-networking.md:73`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-http-and-networking — HTTP and Networking Comparison | 1 | 4 |
| 1. HTTP parsing | 8 | 1 |
| 2. Protocol support | 23 | 1 |
| 3. Request body handling | 37 | 1 |
| 4. Response writing | 48 | 1 |
| 5. Cross-platform networking | 58 | 1 |
| Related findings | 69 | 3 |

per-file cap: 577 quoted decision lines

