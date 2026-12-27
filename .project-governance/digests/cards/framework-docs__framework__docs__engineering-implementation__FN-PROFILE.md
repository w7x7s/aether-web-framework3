# Per-function timing (fn-profile)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/FN-PROFILE.md`
- role: framework-docs / kind: markdown / status: live
- size: 5.0 KiB, 122 line(s), sha256 `0cbae66fae6e`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Feature: `aether/fn-profile` (off by default). Implementation: `framework/aether/src/fn_profile.rs`. - `framework/docs/engineering-implementation/FN-PROFILE.md:3`

## Headings

- # Per-function timing (fn-profile)
- ## What it measures
- ## Honest limits
- ## How to read a result
- ## Run it
- ## Measured tables
- ### Scheduling phase (same process, accumulators reset between phases)

## Key lines (verbatim)

- [decision] The overhead is real: two clock reads plus two atomics per call. Numbers are for finding where time goes, never for quoting as production performance. - `framework/docs/engineering-implementation/FN-PROFILE.md:31`
- [number] Reading: enabling the scheduler adds ~4.1 us to `serve` per request (about +44% on this path). Lock wait is 0.085 us - contention is not the cost here; the engine work itself (admit/release/pump, four pumps per request) is. `pump` is the largest single engine row. This is a profiling build with overhead, but the direction is clear: the scheduler is a real per-request cost, and its overload benefit is a separate, still unproven question. - `framework/docs/engineering-implementation/FN-PROFILE.md:117`

## Decision coverage (verbatim)

### Per-function timing (fn-profile) - `framework/docs/engineering-implementation/FN-PROFILE.md:1`

Feature: `aether/fn-profile` (off by default). Implementation:
`framework/aether/src/fn_profile.rs`. - `framework/docs/engineering-implementation/FN-PROFILE.md:3`

### What it measures - `framework/docs/engineering-implementation/FN-PROFILE.md:6`

A closed set of stages on the request path, each accumulated with two relaxed
atomics and two `Instant::now()` reads per instrumented call: - `framework/docs/engineering-implementation/FN-PROFILE.md:8`

| Report name | Where | - `framework/docs/engineering-implementation/FN-PROFILE.md:11`

|---|---| - `framework/docs/engineering-implementation/FN-PROFILE.md:12`

| serve | whole `ServiceCore::serve` | - `framework/docs/engineering-implementation/FN-PROFILE.md:13`

| router.find | router lookup (including the HEAD->GET retry) | - `framework/docs/engineering-implementation/FN-PROFILE.md:14`

| host validation | host allow-list check | - `framework/docs/engineering-implementation/FN-PROFILE.md:15`

| rate limit | rate-limiter check | - `framework/docs/engineering-implementation/FN-PROFILE.md:16`

| csrf | CSRF cookie/header decision | - `framework/docs/engineering-implementation/FN-PROFILE.md:17`

| dispatch | whole `ServiceCore::dispatch` | - `framework/docs/engineering-implementation/FN-PROFILE.md:18`

| scheduler admit | scheduler admission (only when scheduling is enabled) | - `framework/docs/engineering-implementation/FN-PROFILE.md:19`

| handler | handler execution envelope (fast path and pending loop) | - `framework/docs/engineering-implementation/FN-PROFILE.md:20`

| post-process | response post-processing | - `framework/docs/engineering-implementation/FN-PROFILE.md:21`

| response write | HTTP/1 response serialization + socket write | - `framework/docs/engineering-implementation/FN-PROFILE.md:22`

| parse head | HTTP/1 head parsing (streaming probe and incremental parse) | - `framework/docs/engineering-implementation/FN-PROFILE.md:23`

| header store | building the request header store | - `framework/docs/engineering-implementation/FN-PROFILE.md:24`

| socket read | one socket read in the HTTP/1 loop | - `framework/docs/engineering-implementation/FN-PROFILE.md:25`

`serve` and `dispatch` are inclusive: the nested rows add up inside them. - `framework/docs/engineering-implementation/FN-PROFILE.md:27`

### Honest limits - `framework/docs/engineering-implementation/FN-PROFILE.md:29`

- The overhead is real: two clock reads plus two atomics per call. Numbers are
  for finding where time goes, never for quoting as production performance. - `framework/docs/engineering-implementation/FN-PROFILE.md:31`

- `socket read` is mostly waiting for the peer's bytes (network round trip), not
  CPU. In this test client one connection is opened per request, so it includes
  connection setup and the read that observes EOF. - `framework/docs/engineering-implementation/FN-PROFILE.md:33`

- The test client drives the server on a caller-built runtime (one Tokio worker),
  so absolute values differ from a multi-worker server. - `framework/docs/engineering-implementation/FN-PROFILE.md:36`

- No TLS, HTTP/2 or WebSocket in this profile test; those paths are only partly
  instrumented. - `framework/docs/engineering-implementation/FN-PROFILE.md:38`

### How to read a result - `framework/docs/engineering-implementation/FN-PROFILE.md:41`

Total time ranks the stages; mean time says what one call costs. A row with many
calls and a small mean is cheap per event; one with a large mean is where a single
request waits. Compare only rows from the same run and build profile. - `framework/docs/engineering-implementation/FN-PROFILE.md:43`

### Run it - `framework/docs/engineering-implementation/FN-PROFILE.md:47`

For a live server, set `AETHER_FN_PROFILE_SECS=<n>` and the report is dumped to
stderr every `n` seconds (requires the feature). - `framework/docs/engineering-implementation/FN-PROFILE.md:54`

### Measured tables - `framework/docs/engineering-implementation/FN-PROFILE.md:57`

Reading: - `framework/docs/engineering-implementation/FN-PROFILE.md:84`

- `transport establish` runs once per connection, and this test client opens one
  connection per request; it includes waiting for the peer's first bytes. On a
  keep-alive server it is not a per-request cost. - `framework/docs/engineering-implementation/FN-PROFILE.md:86`

- `socket read` and `response socket write` are waiting for the peer/kernel, not CPU
  burned by the server (they are wall-clock rows around `await`). - `framework/docs/engineering-implementation/FN-PROFILE.md:89`

- The CPU work is spread thin: `serve` 10.1 us (dispatch 4.5, handler 3.7),
  `parse head` 3.4 (http parse 1.9: httparse 1.0 + header scan 0.4 + framing 0.2),
  `header store` 1.2, `router.find` 1.0, `post-process` 0.5, `build context` 0.2. - `framework/docs/engineering-implementation/FN-PROFILE.md:91`

- A partial request head is parsed again on the next read, which is why parse call
  counts exceed the request count. - `framework/docs/engineering-implementation/FN-PROFILE.md:94`

- Values move by tens of percent between runs on an unpinned host: compare rows
  from one run, not across runs. - `framework/docs/engineering-implementation/FN-PROFILE.md:96`

### Scheduling phase (same process, accumulators reset between phases) - `framework/docs/engineering-implementation/FN-PROFILE.md:99`

Reading: enabling the scheduler adds ~4.1 us to `serve` per request (about +44% on
this path). Lock wait is 0.085 us - contention is not the cost here; the engine
work itself (admit/release/pump, four pumps per request) is. `pump` is the largest
single engine row. This is a profiling build with overhead, but the direction is
clear: the scheduler is a real per-request cost, and its overload benefit is a
separate, still unproven question. - `framework/docs/engineering-implementation/FN-PROFILE.md:117`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Per-function timing (fn-profile) | 1 | 2 |
| What it measures | 6 | 18 |
| Honest limits | 29 | 9 |
| How to read a result | 41 | 3 |
| Run it | 47 | 2 |
| Measured tables | 57 | 13 |
| Scheduling phase (same process, accumulators reset between phases) | 99 | 6 |

per-file cap: 577 quoted decision lines

