# hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-concurrency-and-scheduling.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-*

## 1. Concurrency model

| Project | Runtime | Model | Evidence |
|---|---|---|---|
| Aether | Tokio (multi-thread) | Connection tasks, inline handler execution | `app.rs`, `serve.rs` |
| Axum | Tokio + hyper | Connection tasks via hyper | axum `serve()` |
| Actix Web | Tokio | `actix_server::Server`, one app per worker | actix-web `server.rs` |
| ntex | `ntex-rt` | Service-based, Tokio-compatible | ntex-src `ntex-rt/` |
| Xitca-web | Tokio or io-uring | `server/` crate, optional io-uring | xitca-src `server/`, `tokio-uring/` |
| Drogon | Custom | `trantor::EventLoopThreadPool`, one loop per thread | drogon `HttpAppFrameworkImpl.h` |
| uWebSockets | Custom (`libusockets`) | Per-thread `Loop` | uwebsockets-src `src/Loop.h` |
| facil.io 0.7.x | Custom (`fio.c`) | epoll/kqueue/WSAPoll event loop | facil-io-0.7x-src `lib/facil/fio.c` |

## 2. Scheduling and admission

| Project | Admission control | Backpressure | Evidence |
|---|---|---|---|
| Aether | `SchedulingLayer` (opt-in): bounded queue, 503 on overflow | One-slot lane, `CONN_BASE_MEMORY` + re-pricing | `scheduling.rs`, `body_pump.rs` |
| Axum | tower `Service::poll_ready` | `poll_ready` backpressure | tower `Service` trait |
| Actix Web | `actix_server` worker limits | `actix-service` `poll_ready` | actix-service |
| Xitca-web | `Service::poll_ready` | `poll_ready` backpressure | xitca-src `service/` |
| Drogon | `HttpConnectionLimit` | Connection limit | drogon `HttpConnectionLimit.h` |
| uWebSockets | None explicit | Socket write buffer | uwebsockets-src |
| facil.io 0.7.x | None explicit | Socket buffer | facil-io-0.7x-src |

**Aether strength:** `SchedulingLayer` with bounded queue + memory budget + 503 on overflow is more comprehensive than most references (which rely on `poll_ready` or connection limits only).

**Aether weakness:** `Mutex<SchedulerEngine>` is a single lock for all admission decisions — potential contention. Tower's `poll_ready` distributes backpressure per-service.

## 3. Task management

| Project | Handler execution | Evidence |
|---|---|---|
| Aether | Inline on connection task (no spawn) | `serve.rs:991-996` |
| Axum | Spawned per request (via hyper) | hyper |
| Actix Web | Per-worker, spawned | actix-server |
| Xitca-web | Service `call()`, potentially inlined | xitca `enclosed_fn` |
| Drogon | On event loop thread | drogon `HttpAppFrameworkImpl.h` |

**Aether strength:** Inline execution avoids per-request task-box allocation. Risk: long handler blocks keep-alive on that connection.

## 4. Worker and thread architecture

| Project | Worker model | State sharing |
|---|---|---|
| Aether | Tokio workers, shared `AppStateContainer` | `HashMap<TypeId, Arc<dyn Any>>` |
| Actix Web | One `App` per worker (factory), worker-local state | `Data<T>` (`Arc<T>`) shared |
| Drogon | `EventLoopThreadPool`, one loop per thread | Shared via pointers |
| uWebSockets | Per-thread `Loop` | Shared via loop data |

**Aether weakness:** No worker-local state. Actix's `HttpServer::new(|| App::new())` creates one app instance per worker — Aether could adopt this pattern for worker-local caches/pools.

## Related findings

- CONC-001: scheduler integration present, real-path gain unproven
- CONC-002: `Mutex<SchedulerEngine>` single lock
- CONC-003: no worker-local state sharding
