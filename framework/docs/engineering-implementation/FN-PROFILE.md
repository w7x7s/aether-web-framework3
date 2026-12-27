# Per-function timing (fn-profile)

Feature: `aether/fn-profile` (off by default). Implementation:
`framework/aether/src/fn_profile.rs`.

## What it measures

A closed set of stages on the request path, each accumulated with two relaxed
atomics and two `Instant::now()` reads per instrumented call:

| Report name | Where |
|---|---|
| serve | whole `ServiceCore::serve` |
| router.find | router lookup (including the HEAD->GET retry) |
| host validation | host allow-list check |
| rate limit | rate-limiter check |
| csrf | CSRF cookie/header decision |
| dispatch | whole `ServiceCore::dispatch` |
| scheduler admit | scheduler admission (only when scheduling is enabled) |
| handler | handler execution envelope (fast path and pending loop) |
| post-process | response post-processing |
| response write | HTTP/1 response serialization + socket write |
| parse head | HTTP/1 head parsing (streaming probe and incremental parse) |
| header store | building the request header store |
| socket read | one socket read in the HTTP/1 loop |

`serve` and `dispatch` are inclusive: the nested rows add up inside them.

## Honest limits

- The overhead is real: two clock reads plus two atomics per call. Numbers are
  for finding where time goes, never for quoting as production performance.
- `socket read` is mostly waiting for the peer's bytes (network round trip), not
  CPU. In this test client one connection is opened per request, so it includes
  connection setup and the read that observes EOF.
- The test client drives the server on a caller-built runtime (one Tokio worker),
  so absolute values differ from a multi-worker server.
- No TLS, HTTP/2 or WebSocket in this profile test; those paths are only partly
  instrumented.

## How to read a result

Total time ranks the stages; mean time says what one call costs. A row with many
calls and a small mean is cheap per event; one with a large mean is where a single
request waits. Compare only rows from the same run and build profile.

## Run it

```text
cd framework
cargo test -p aether-tests --features fn-profile --release --test fn_profile -- --nocapture
```

For a live server, set `AETHER_FN_PROFILE_SECS=<n>` and the report is dumped to
stderr every `n` seconds (requires the feature).

## Measured tables

Release build, 4 Tokio workers, TestClient over loopback (one run, 2026-12-19):

| function | calls | total ms | mean us |
|---|---:|---:|---:|
| transport establish | 500 | 70.163 | 140.327 |
| socket read | 1148 | 62.252 | 54.227 |
| response write | 500 | 32.637 | 65.274 |
| response socket write | 500 | 31.183 | 62.366 |
| serve | 500 | 5.064 | 10.127 |
| dispatch | 500 | 2.256 | 4.512 |
| parse head | 648 | 2.172 | 3.353 |
| handler | 500 | 1.858 | 3.716 |
| http parse head | 796 | 1.522 | 1.912 |
| response serialize | 500 | 1.010 | 2.019 |
| httparse | 796 | 0.768 | 0.964 |
| header store | 500 | 0.604 | 1.208 |
| router.find | 500 | 0.524 | 1.049 |
| header scan | 796 | 0.289 | 0.363 |
| post-process | 500 | 0.250 | 0.500 |
| framing validate | 648 | 0.147 | 0.227 |
| build context | 500 | 0.089 | 0.177 |
| rate limit | 500 | 0.058 | 0.115 |
| csrf | 500 | 0.048 | 0.096 |
| host validation | 500 | 0.037 | 0.075 |

Reading:

- `transport establish` runs once per connection, and this test client opens one
  connection per request; it includes waiting for the peer's first bytes. On a
  keep-alive server it is not a per-request cost.
- `socket read` and `response socket write` are waiting for the peer/kernel, not CPU
  burned by the server (they are wall-clock rows around `await`).
- The CPU work is spread thin: `serve` 10.1 us (dispatch 4.5, handler 3.7),
  `parse head` 3.4 (http parse 1.9: httparse 1.0 + header scan 0.4 + framing 0.2),
  `header store` 1.2, `router.find` 1.0, `post-process` 0.5, `build context` 0.2.
- A partial request head is parsed again on the next read, which is why parse call
  counts exceed the request count.
- Values move by tens of percent between runs on an unpinned host: compare rows
  from one run, not across runs.

### Scheduling phase (same process, accumulators reset between phases)

| function | without scheduling | with scheduling |
|---|---:|---:|
| serve (mean) | 9.30 us | 13.44 us |
| dispatch (mean) | 3.90 us | 7.41 us |
| handler (mean) | 3.23 us | 4.66 us |

Scheduler-only rows in the scheduling phase:

| function | calls | total ms | mean us |
|---|---:|---:|---:|
| sched pump | 2000 | 1.462 | 0.731 |
| scheduler admit (dispatch level) | 500 | 1.000 | 1.999 |
| sched release | 1000 | 0.567 | 0.567 |
| sched admit (engine) | 1000 | 0.511 | 0.511 |
| sched lock wait | 2000 | 0.170 | 0.085 |

Reading: enabling the scheduler adds ~4.1 us to `serve` per request (about +44% on
this path). Lock wait is 0.085 us - contention is not the cost here; the engine
work itself (admit/release/pump, four pumps per request) is. `pump` is the largest
single engine row. This is a profiling build with overhead, but the direction is
clear: the scheduler is a real per-request cost, and its overload benefit is a
separate, still unproven question.
