# framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt`
- role: framework-docs / kind: text / status: dated
- size: 4.4 KiB, 52 line(s), sha256 `c47d3abf9fbb`
- modified: 2026-10-27

## Gist (first paragraph, verbatim)

- === unpaced (lock saturated) === mode=real live_conn=256 handler_slots=32 registered=8388608 threads=8 live=256 cycles=1909298 -> 381835 cycle/s | per acquisition: wait 2944 ns, hold 506 ns | per cycle: wait 17.66 us + hold 3.03 us = 20.70 us (85% wait) | wait max 8795.9 us, hold max 8525.8 us fast path (<5us): wait 341 ns over 90.6% of acquisitions, hold 342 ns over 98.9% | slow ops hold 89.5% of all WAIT ticks and 33.1% of all HOLD ticks WAIT % : <100ns 74.3 | <500ns 3.1 | <1us 2.4 | <5us 10.8 | <50us 8.7 | >=50us 0.7 HOLD % : <100ns 21.4 | <500ns 57.0 | <1us 17.7 | <5us 2.8 | <50us 1.0 | >=50us 0.0 engine: admitted=3818852 completed=3818596 peak_queue=1 queued_now=0 - `framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt:1`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt:45`

=== null mode paced 25k, 8 threads (floor) ===
mode=null live_conn=256 handler_slots=32 registered=8388608
paced: target 25000 cycle/s over 8 threads -> one arrival every 320µs per thread
threads=8 live=256 cycles=124980 -> 24994 cycle/s | per acquisition: wait 799 ns, hold 196 ns | per cycle: wait 4.79 us + hold 1.17 us = 5.97 us (80% wait) | wait max 12223.5 us, hold max 8644.2 us
  fast path (<5us): wait 319 ns over 98.2% of acquisitions, hold 102 ns over 100.0% | slow ops hold 60.7% of all WAIT ticks and 47.8% of all HOLD ticks
  WAIT % : <100ns 73.7 | <500ns 11.9 | <1us 2.9 | <5us 9.7 | <50us 1.7 | >=50us 0.0
  HOLD % : <100ns 75.8 | <500ns 20.4 | <1us 3.4 | <5us 0.3 | <50us 0.0 | >=50us 0.0
  engine: admitted=256 completed=0 peak_queue=1 queued_now=0 - `framework/docs/perf-baseline/lock-split-2026-10-20/run1.txt:45`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 45 | 8 |

per-file cap: 577 quoted decision lines

