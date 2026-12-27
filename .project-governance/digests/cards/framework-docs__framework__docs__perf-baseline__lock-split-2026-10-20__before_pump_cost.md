# framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt`
- role: framework-docs / kind: text / status: dated
- size: 1.1 KiB, 30 line(s), sha256 `501e66568fe8`
- modified: 2026-10-19

## Gist (first paragraph, verbatim)

- cost of one request cycle (admit+pump+complete+pump) vs live connections - `framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt:1`

## Key lines (verbatim)

- [number] --- verdict --- 256 vs 32 live connections: 9.20x active=1     0.70 us/request active=32    2.41 us/request active=64    4.28 us/request active=128   9.80 us/request active=256   22.15 us/request active=512   48.90 us/request active=1024  96.32 us/request - `framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt:22`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt:22`

--- verdict ---
256 vs 32 live connections: 9.20x
active=1     0.70 us/request
active=32    2.41 us/request
active=64    4.28 us/request
active=128   9.80 us/request
active=256   22.15 us/request
active=512   48.90 us/request
active=1024  96.32 us/request - `framework/docs/perf-baseline/lock-split-2026-10-20/before_pump_cost.txt:22`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 22 | 9 |

per-file cap: 577 quoted decision lines

