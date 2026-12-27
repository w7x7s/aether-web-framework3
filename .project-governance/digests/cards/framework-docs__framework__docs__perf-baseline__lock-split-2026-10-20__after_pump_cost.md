# framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt`
- role: framework-docs / kind: text / status: dated
- size: 1.1 KiB, 30 line(s), sha256 `e432e4f635d1`
- modified: 2026-10-19

## Gist (first paragraph, verbatim)

- cost of one request cycle (admit+pump+complete+pump) vs live connections - `framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt:1`

## Key lines (verbatim)

- [number] --- verdict --- 256 vs 32 live connections: 1.11x active=1     1.88 us/request active=32    1.23 us/request active=64    1.42 us/request active=128   1.56 us/request active=256   1.36 us/request active=512   1.17 us/request active=1024  1.15 us/request - `framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt:22`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt:22`

--- verdict ---
256 vs 32 live connections: 1.11x
active=1     1.88 us/request
active=32    1.23 us/request
active=64    1.42 us/request
active=128   1.56 us/request
active=256   1.36 us/request
active=512   1.17 us/request
active=1024  1.15 us/request - `framework/docs/perf-baseline/lock-split-2026-10-20/after_pump_cost.txt:22`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 22 | 9 |

per-file cap: 577 quoted decision lines

