# Potential Issues / Hypotheses

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/findings/potential-issues.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.1 KiB, 22 line(s), sha256 `f29db3c1ec61`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Observation: outer/src/trie.rs is uncompressed segment trie (O(segments*siblings)). - `framework/docs/engineering-research/findings/potential-issues.md:4`

## Headings

- # Potential Issues / Hypotheses
- ## HYP-001 - Router scaling under large route tables
- ## HYP-002 - Scheduler benefit in real serve path
- ## HYP-003 - Response write coalescing/corking opportunity
- ## HYP-004 - Header lookup/allocation overhead in hot path

## Decision coverage (verbatim)

### HYP-001 - Router scaling under large route tables - `framework/docs/engineering-research/findings/potential-issues.md:3`

- Observation:
outer/src/trie.rs is uncompressed segment trie (O(segments*siblings)). - `framework/docs/engineering-research/findings/potential-issues.md:4`

- Evidence level: VERIFIED structure, HYPOTHESIS performance impact. - `framework/docs/engineering-research/findings/potential-issues.md:6`

- Needed: benchmark with large route sets and mixed static/param/catch-all patterns. - `framework/docs/engineering-research/findings/potential-issues.md:7`

### HYP-002 - Scheduler benefit in real serve path - `framework/docs/engineering-research/findings/potential-issues.md:9`

- Observation: admission/memory repricing integrated (scheduling.rs, serve.rs, ody_pump.rs). - `framework/docs/engineering-research/findings/potential-issues.md:10`

- Evidence level: VERIFIED integration, HYPOTHESIS net throughput/latency gain under production-like load. - `framework/docs/engineering-research/findings/potential-issues.md:11`

- Needed: compare_arms/A-B with scheduling on/off and adversarial workloads. - `framework/docs/engineering-research/findings/potential-issues.md:12`

### HYP-003 - Response write coalescing/corking opportunity - `framework/docs/engineering-research/findings/potential-issues.md:14`

- Observation: HTTP/1 uses BytesMut write buffer and write_http1_to; HTTP/2 handled via h2. - `framework/docs/engineering-research/findings/potential-issues.md:15`

- Evidence level: HYPOTHESIS. - `framework/docs/engineering-research/findings/potential-issues.md:16`

- Needed: profile syscalls/copies under pipelined/keep-alive workloads. - `framework/docs/engineering-research/findings/potential-issues.md:17`

### HYP-004 - Header lookup/allocation overhead in hot path - `framework/docs/engineering-research/findings/potential-issues.md:19`

- Observation: RequestParts stores Bytes method/path + HeaderStore + params/extensions/body. - `framework/docs/engineering-research/findings/potential-issues.md:20`

- Evidence level: HYPOTHESIS. - `framework/docs/engineering-research/findings/potential-issues.md:21`

- Needed: allocation profile on representative handlers. - `framework/docs/engineering-research/findings/potential-issues.md:22`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Potential Issues / Hypotheses | 1 | 0 |
| HYP-001 - Router scaling under large route tables | 3 | 4 |
| HYP-002 - Scheduler benefit in real serve path | 9 | 3 |
| HYP-003 - Response write coalescing/corking opportunity | 14 | 3 |
| HYP-004 - Header lookup/allocation overhead in hot path | 19 | 3 |

per-file cap: 577 quoted decision lines

