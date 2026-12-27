# Aether Concurrency and Scheduling (Baseline)

## Runtime model
- Tokio multi-thread runtime (`workspace` tokio full; server uses tokio net/io/time/signal).
- `aether-runtime` crate is legacy prototype; production path is `aether::app`/`serve`.

## Scheduling layer (VERIFIED)
Source: `framework/aether/src/scheduling.rs`.
- Wraps `aether-scheduler` engine with mutex + notify.
- Admission: bounded queue wait, fail-fast for queue full/memory budget.
- RAII `AdmissionGuard` releases on complete/cancel/drop.
- Supports memory repricing (`adjust_memory`) and divisible work slices (`run_slices`).
- Queue diagnostics (`QueueDiag`) for stuck-queue analysis.

## Integration points (VERIFIED by code inspection)
- `serve.rs` dispatch admits handler job when scheduling enabled; rejects with 503 + Retry-After.
- Body pump reprices connection memory as buffered bytes/lane/decoder change.
- Extensions can charge/release request-scoped payload bytes against admitted job.

## Risks / unknowns
- CONC-001/HYP-002: real serve-path benefit unproven in this session.
- Need evidence for lock contention in `Mutex<SchedulerEngine>` under load.
