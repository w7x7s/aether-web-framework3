# Potential Issues / Hypotheses

## HYP-001 - Router scaling under large route tables
- Observation: 
outer/src/trie.rs is uncompressed segment trie (O(segments*siblings)).
- Evidence level: VERIFIED structure, HYPOTHESIS performance impact.
- Needed: benchmark with large route sets and mixed static/param/catch-all patterns.

## HYP-002 - Scheduler benefit in real serve path
- Observation: admission/memory repricing integrated (scheduling.rs, serve.rs, ody_pump.rs).
- Evidence level: VERIFIED integration, HYPOTHESIS net throughput/latency gain under production-like load.
- Needed: compare_arms/A-B with scheduling on/off and adversarial workloads.

## HYP-003 - Response write coalescing/corking opportunity
- Observation: HTTP/1 uses BytesMut write buffer and write_http1_to; HTTP/2 handled via h2.
- Evidence level: HYPOTHESIS.
- Needed: profile syscalls/copies under pipelined/keep-alive workloads.

## HYP-004 - Header lookup/allocation overhead in hot path
- Observation: RequestParts stores Bytes method/path + HeaderStore + params/extensions/body.
- Evidence level: HYPOTHESIS.
- Needed: allocation profile on representative handlers.
