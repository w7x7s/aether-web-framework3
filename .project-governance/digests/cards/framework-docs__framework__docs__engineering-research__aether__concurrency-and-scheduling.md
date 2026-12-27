# Aether Concurrency and Scheduling (Baseline)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/aether/concurrency-and-scheduling.md`
- role: framework-docs / kind: markdown / status: live
- size: 1.1 KiB, 22 line(s), sha256 `f28420271738`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- Tokio multi-thread runtime (`workspace` tokio full; server uses tokio net/io/time/signal). - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:4`

## Headings

- # Aether Concurrency and Scheduling (Baseline)
- ## Runtime model
- ## Scheduling layer (VERIFIED)
- ## Integration points (VERIFIED by code inspection)
- ## Risks / unknowns

## Decision coverage (verbatim)

### Runtime model - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:3`

- Tokio multi-thread runtime (`workspace` tokio full; server uses tokio net/io/time/signal). - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:4`

- `aether-runtime` crate is legacy prototype; production path is `aether::app`/`serve`. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:5`

### Scheduling layer (VERIFIED) - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:7`

Source: `framework/aether/src/scheduling.rs`. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:8`

- Wraps `aether-scheduler` engine with mutex + notify. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:9`

- Admission: bounded queue wait, fail-fast for queue full/memory budget. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:10`

- RAII `AdmissionGuard` releases on complete/cancel/drop. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:11`

- Supports memory repricing (`adjust_memory`) and divisible work slices (`run_slices`). - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:12`

- Queue diagnostics (`QueueDiag`) for stuck-queue analysis. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:13`

### Integration points (VERIFIED by code inspection) - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:15`

- `serve.rs` dispatch admits handler job when scheduling enabled; rejects with 503 + Retry-After. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:16`

- Body pump reprices connection memory as buffered bytes/lane/decoder change. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:17`

- Extensions can charge/release request-scoped payload bytes against admitted job. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:18`

### Risks / unknowns - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:20`

- CONC-001/HYP-002: real serve-path benefit unproven in this session. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:21`

- Need evidence for lock contention in `Mutex<SchedulerEngine>` under load. - `framework/docs/engineering-research/aether/concurrency-and-scheduling.md:22`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Concurrency and Scheduling (Baseline) | 1 | 0 |
| Runtime model | 3 | 2 |
| Scheduling layer (VERIFIED) | 7 | 6 |
| Integration points (VERIFIED by code inspection) | 15 | 3 |
| Risks / unknowns | 20 | 2 |

per-file cap: 577 quoted decision lines

