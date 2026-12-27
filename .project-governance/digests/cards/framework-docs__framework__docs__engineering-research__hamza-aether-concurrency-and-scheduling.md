# hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md`
- role: framework-docs / kind: markdown / status: live
- size: 4.7 KiB, 91 line(s), sha256 `8b2d12d7f5a5`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** VERIFIED / INFERRED / HYPOTHESIS (direct source inspection) **Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/config.rs` - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:3`

## Headings

- # hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling
- ## 1. Runtime model
- ## 2. SchedulingLayer (opt-in)
- ### 2.1 Connection admission
- ### 2.2 Handler execution admission
- ### 2.3 Divisible work driver (`run_slices`)
- ## 3. AdmissionGuard
- ## 4. Memory budget constants
- ## 5. Concurrency model summary
- ## 6. Weaknesses (inferred/hypothesis)
- ## 7. Timeouts and cancellation
- ## 8. Open questions
- ## Related findings

## Key lines (verbatim)

- [decision] A per-handler permit taken **before** the handler runs. Handlers are indivisible — never preempted. `dispatch()` (`serve.rs:965-975`) calls `l.admit(NewJob::handler(body_mem))`: - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:27`

## Decision coverage (verbatim)

### hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED / HYPOTHESIS (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/config.rs` - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:3`

### 1. Runtime model - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:8`

Handler execution runs **inline on the connection task** — not spawned as a separate task (`serve.rs:991-996`): - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:14`

- Avoids per-request task-box allocation and scheduling hop - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:15`

- Handler deadline and peer-watch share the same task - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:16`

- `poll_catching_unwind` catches handler panics - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:17`

### 2. SchedulingLayer (opt-in) - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:19`

`SchedulingLayer` (`scheduling.rs:112`) wraps `aether-scheduler::SchedulerEngine` behind a `Mutex`. Three integration points: - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:21`

### 2.1 Connection admission - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:23`

Bounded queue + rejection (503) instead of unbounded blocking wait on a connection semaphore. `max_connections` from `ServerLimits` is the ceiling. - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:24`

### 2.2 Handler execution admission - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:26`

A per-handler permit taken **before** the handler runs. Handlers are indivisible — never preempted. `dispatch()` (`serve.rs:965-975`) calls `l.admit(NewJob::handler(body_mem))`: - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:27`

- `Ok(g)` → `Some(g)` guard, handler proceeds - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:28`

- `Err(QueueFull | MemoryBudget)` → 503 Service Unavailable + `Retry-After: 1` - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:29`

### 2.3 Divisible work driver (`run_slices`) - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:31`

For caller code with explicit safe yield points. Runs `f` one granted slice at a time, yielding between slices. Measures wall time for quota adaptation. - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:32`

### 3. AdmissionGuard - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:34`

- `complete()` — success, releases capacity, lets next waiter in - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:37`

- `cancel()` — explicit cancellation (client gone, shutdown), counted separately in metrics - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:38`

- `Drop` — cancels if not finished (panic, abort, future-drop), exactly once - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:39`

`QueueToken` wraps the waiting window of `admit()`: if the future is dropped before a guard exists, the queued job is cancelled exactly once. - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:41`

### 5. Concurrency model summary - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:52`

- Connection tasks: one per accepted socket, owned by Tokio workers - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:54`

- Handler execution: inline on connection task, bounded by scheduler admission - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:55`

- No worker-local application state (see `AppStateContainer` — single `HashMap<TypeId, Arc<dyn Any>>`, no sharding) - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:56`

- Scheduler engine behind `Mutex<SchedulerEngine>` — single lock contention point for all admission decisions - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:57`

- `Notify` wakes waiters on release/reprice - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:58`

### 6. Weaknesses (inferred/hypothesis) - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:60`

| ID | Issue | Evidence class | - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:62`

|---|---|---| - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:63`

| CONC-001 | Scheduler integration present but real-path gain unproven (no measurements) | HYPOTHESIS | - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:64`

| CONC-002 | `Mutex<SchedulerEngine>` is a single lock for all admission decisions — potential contention under high concurrency | INFERRED | - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:65`

| CONC-003 | No worker-local state sharding; `AppStateContainer` is a single global `HashMap` with `Arc<dyn Any>` downcast | INFERRED | - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:66`

| CONC-004 | Handler runs inline on connection task — a long-running handler blocks the connection's keep-alive and next request | INFERRED | - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:67`

### 7. Timeouts and cancellation - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:69`

Cancellation paths: handler deadline (504), peer-gone (ClientGone, no response), queue timeout (503), body deadline (lane fails, handler answers). - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:79`

### 8. Open questions - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:81`

- Is `runtime/` crate's scheduler the same as `aether-scheduler`, or a separate legacy prototype? - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:83`

- How many Tokio workers are configured (`AetherConfig.workers`)? - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:84`

- Is the scheduler `Mutex` contended in production loads? - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:85`

### Related findings - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:87`

- CONC-001: scheduler integration present, real-path gain unproven - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:89`

- MEM-001: extension pricing best-effort by design - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:90`

- ARCH-002: runtime crate legacy prototype - `framework/docs/engineering-research/hamza-aether-concurrency-and-scheduling.md:91`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling | 1 | 4 |
| 1. Runtime model | 8 | 4 |
| 2. SchedulingLayer (opt-in) | 19 | 1 |
| 2.1 Connection admission | 23 | 1 |
| 2.2 Handler execution admission | 26 | 3 |
| 2.3 Divisible work driver (`run_slices`) | 31 | 1 |
| 3. AdmissionGuard | 34 | 4 |
| 4. Memory budget constants | 43 | 0 |
| 5. Concurrency model summary | 52 | 5 |
| 6. Weaknesses (inferred/hypothesis) | 60 | 6 |
| 7. Timeouts and cancellation | 69 | 1 |
| 8. Open questions | 81 | 3 |
| Related findings | 87 | 3 |

per-file cap: 577 quoted decision lines

