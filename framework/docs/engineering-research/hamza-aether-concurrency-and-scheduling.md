# hamza-aether-concurrency-and-scheduling — Aether Concurrency and Scheduling

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** VERIFIED / INFERRED / HYPOTHESIS (direct source inspection)
**Source:** `framework/aether/src/app.rs`, `framework/aether/src/serve.rs`, `framework/aether/src/scheduling.rs`, `framework/aether/src/config.rs`

## 1. Runtime model

Aether uses Tokio directly (multi-threaded runtime) — `tokio::net::TcpListener`, `tokio::signal`, `tokio::time` are imported in `app.rs`. The `runtime/` crate exists but is not on the production serve path (see ARCH-002).

Each accepted connection becomes a connection task that owns the socket (`transport::Stream`). The connection task runs the protocol frontend loop (HTTP/1 read loop or HTTP/2 pump) and calls `ServiceCore::serve()` per request.

Handler execution runs **inline on the connection task** — not spawned as a separate task (`serve.rs:991-996`):
- Avoids per-request task-box allocation and scheduling hop
- Handler deadline and peer-watch share the same task
- `poll_catching_unwind` catches handler panics

## 2. SchedulingLayer (opt-in)

`SchedulingLayer` (`scheduling.rs:112`) wraps `aether-scheduler::SchedulerEngine` behind a `Mutex`. Three integration points:

### 2.1 Connection admission
Bounded queue + rejection (503) instead of unbounded blocking wait on a connection semaphore. `max_connections` from `ServerLimits` is the ceiling.

### 2.2 Handler execution admission
A per-handler permit taken **before** the handler runs. Handlers are indivisible — never preempted. `dispatch()` (`serve.rs:965-975`) calls `l.admit(NewJob::handler(body_mem))`:
- `Ok(g)` → `Some(g)` guard, handler proceeds
- `Err(QueueFull | MemoryBudget)` → 503 Service Unavailable + `Retry-After: 1`

### 2.3 Divisible work driver (`run_slices`)
For caller code with explicit safe yield points. Runs `f` one granted slice at a time, yielding between slices. Measures wall time for quota adaptation.

## 3. AdmissionGuard

RAII token (`scheduling.rs:121`):
- `complete()` — success, releases capacity, lets next waiter in
- `cancel()` — explicit cancellation (client gone, shutdown), counted separately in metrics
- `Drop` — cancels if not finished (panic, abort, future-drop), exactly once

`QueueToken` wraps the waiting window of `admit()`: if the future is dropped before a guard exists, the queued job is cancelled exactly once.

## 4. Memory budget constants

| Constant | Value | Role |
|---|---|---|
| `CONN_BASE_MEMORY` | 32 KiB | Per-socket overhead |
| `CONN_BUF_INITIAL_CAPACITY` | 8 KiB | Initial read buffer |
| `WRITE_BUF_INITIAL_CAPACITY` | 4 KiB | Initial write buffer |
| `EXTENSION_ENTRY_MEMORY` | 160 bytes | Per extension-map entry |

## 5. Concurrency model summary

- Connection tasks: one per accepted socket, owned by Tokio workers
- Handler execution: inline on connection task, bounded by scheduler admission
- No worker-local application state (see `AppStateContainer` — single `HashMap<TypeId, Arc<dyn Any>>`, no sharding)
- Scheduler engine behind `Mutex<SchedulerEngine>` — single lock contention point for all admission decisions
- `Notify` wakes waiters on release/reprice

## 6. Weaknesses (inferred/hypothesis)

| ID | Issue | Evidence class |
|---|---|---|
| CONC-001 | Scheduler integration present but real-path gain unproven (no measurements) | HYPOTHESIS |
| CONC-002 | `Mutex<SchedulerEngine>` is a single lock for all admission decisions — potential contention under high concurrency | INFERRED |
| CONC-003 | No worker-local state sharding; `AppStateContainer` is a single global `HashMap` with `Arc<dyn Any>` downcast | INFERRED |
| CONC-004 | Handler runs inline on connection task — a long-running handler blocks the connection's keep-alive and next request | INFERRED |

## 7. Timeouts and cancellation

| Timeout | Default | Role |
|---|---|---|
| `request_timeout` | 30s | Handler execution deadline → 504 |
| `receive_timeout` | 30s | Whole request arrival → 408 |
| `read_timeout` | 5s | Header/body read idle → slowloris mitigation |
| `max_queue_wait` | config | Scheduling queue wait bound |
| `keep_alive_timeout` | 60s | Idle keep-alive close |

Cancellation paths: handler deadline (504), peer-gone (ClientGone, no response), queue timeout (503), body deadline (lane fails, handler answers).

## 8. Open questions

- Is `runtime/` crate's scheduler the same as `aether-scheduler`, or a separate legacy prototype?
- How many Tokio workers are configured (`AetherConfig.workers`)?
- Is the scheduler `Mutex` contended in production loads?

## Related findings

- CONC-001: scheduler integration present, real-path gain unproven
- MEM-001: extension pricing best-effort by design
- ARCH-002: runtime crate legacy prototype
