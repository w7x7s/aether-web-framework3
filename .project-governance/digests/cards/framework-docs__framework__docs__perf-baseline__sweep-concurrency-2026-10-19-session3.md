# framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt`
- role: framework-docs / kind: text / status: dated
- size: 0.6 KiB, 9 line(s), sha256 `959abc22224a`
- modified: 2026-10-19

## Gist (first paragraph, verbatim)

- conn= 1 procs=1 Aether rps=    9598 p50=0.087 p95=0.193 p99=0.252 fail=0 conn= 1 procs=1 Actix  rps=    9690 p50=0.085 p95=0.192 p99=0.342 fail=0 conn= 4 procs=1 Actix  rps=   23724 p50=0.115 p95=0.263 p99=0.552 fail=0 conn= 4 procs=1 Aether rps=   22461 p50=0.124 p95=0.302 p99=0.754 fail=0 conn=16 procs=2 Aether rps=   23693 p50=0.540 p95=1.447 p99=2.666 fail=0 conn=16 procs=2 Actix  rps=   25984 p50=0.228 p95=0.860 p99=4.254 fail=0 conn=32 procs=4 Actix  rps=   23444 p50=0.337 p95=2.012 p99=6.666 fail=0 conn=32 procs=4 Aether rps=   40404 p50=0.648 p95=1.831 p99=2.535 fail=0 sweep complete - `framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt:1`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt:1`

conn= 1 procs=1 Aether rps=    9598 p50=0.087 p95=0.193 p99=0.252 fail=0
conn= 1 procs=1 Actix  rps=    9690 p50=0.085 p95=0.192 p99=0.342 fail=0
conn= 4 procs=1 Actix  rps=   23724 p50=0.115 p95=0.263 p99=0.552 fail=0
conn= 4 procs=1 Aether rps=   22461 p50=0.124 p95=0.302 p99=0.754 fail=0
conn=16 procs=2 Aether rps=   23693 p50=0.540 p95=1.447 p99=2.666 fail=0
conn=16 procs=2 Actix  rps=   25984 p50=0.228 p95=0.860 p99=4.254 fail=0
conn=32 procs=4 Actix  rps=   23444 p50=0.337 p95=2.012 p99=6.666 fail=0
conn=32 procs=4 Aether rps=   40404 p50=0.648 p95=1.831 p99=2.535 fail=0
sweep complete - `framework/docs/perf-baseline/sweep-concurrency-2026-10-19-session3.txt:1`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 9 |

per-file cap: 577 quoted decision lines

