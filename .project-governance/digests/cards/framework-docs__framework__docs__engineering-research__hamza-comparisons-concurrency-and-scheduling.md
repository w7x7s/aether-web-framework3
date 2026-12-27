# hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md`
- role: framework-docs / kind: markdown / status: dated
- size: 3.5 KiB, 64 line(s), sha256 `d9288a5c5b12`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **Author:** hamza awad **Date:** 2026-12-19 **Evidence class:** INFERRED / VERIFIED (source inspection) **Sources:** hamza-aether-concurrency-and-scheduling.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:3`

## Headings

- # hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison
- ## 1. Concurrency model
- ## 2. Scheduling and admission
- ## 3. Task management
- ## 4. Worker and thread architecture
- ## Related findings

## Decision coverage (verbatim)

### hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:1`

**Author:** hamza awad
**Date:** 2026-12-19
**Evidence class:** INFERRED / VERIFIED (source inspection)
**Sources:** hamza-aether-concurrency-and-scheduling.md, hamza-rust-frameworks-*, hamza-cpp-frameworks-*, hamza-c-libraries-* - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:3`

### 2. Scheduling and admission - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:21`

| Project | Admission control | Backpressure | Evidence | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:23`

|---|---|---|---| - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:24`

| Aether | `SchedulingLayer` (opt-in): bounded queue, 503 on overflow | One-slot lane, `CONN_BASE_MEMORY` + re-pricing | `scheduling.rs`, `body_pump.rs` | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:25`

| Axum | tower `Service::poll_ready` | `poll_ready` backpressure | tower `Service` trait | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:26`

| Actix Web | `actix_server` worker limits | `actix-service` `poll_ready` | actix-service | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:27`

| Xitca-web | `Service::poll_ready` | `poll_ready` backpressure | xitca-src `service/` | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:28`

| Drogon | `HttpConnectionLimit` | Connection limit | drogon `HttpConnectionLimit.h` | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:29`

| uWebSockets | None explicit | Socket write buffer | uwebsockets-src | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:30`

| facil.io 0.7.x | None explicit | Socket buffer | facil-io-0.7x-src | - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:31`

**Aether strength:** `SchedulingLayer` with bounded queue + memory budget + 503 on overflow is more comprehensive than most references (which rely on `poll_ready` or connection limits only). - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:33`

**Aether weakness:** `Mutex<SchedulerEngine>` is a single lock for all admission decisions — potential contention. Tower's `poll_ready` distributes backpressure per-service. - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:35`

### 3. Task management - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:37`

**Aether strength:** Inline execution avoids per-request task-box allocation. Risk: long handler blocks keep-alive on that connection. - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:47`

### 4. Worker and thread architecture - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:49`

**Aether weakness:** No worker-local state. Actix's `HttpServer::new(|| App::new())` creates one app instance per worker — Aether could adopt this pattern for worker-local caches/pools. - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:58`

### Related findings - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:60`

- CONC-001: scheduler integration present, real-path gain unproven - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:62`

- CONC-002: `Mutex<SchedulerEngine>` single lock - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:63`

- CONC-003: no worker-local state sharding - `framework/docs/engineering-research/hamza-comparisons-concurrency-and-scheduling.md:64`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| hamza-comparisons-concurrency-and-scheduling — Concurrency and Scheduling Comparison | 1 | 4 |
| 1. Concurrency model | 8 | 0 |
| 2. Scheduling and admission | 21 | 11 |
| 3. Task management | 37 | 1 |
| 4. Worker and thread architecture | 49 | 1 |
| Related findings | 60 | 3 |

per-file cap: 577 quoted decision lines

