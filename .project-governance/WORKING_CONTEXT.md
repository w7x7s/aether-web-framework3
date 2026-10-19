# Working Context

## Current Goal
Execute REQ-0001: full Aether re-engineering mission (10 phases per vision doc attached 2026-10-18).

## Active Track
Adaptive Tree Scheduling phase (user-requested 2026-10-18). Delivered and verified:
- `aether-scheduler` crate: protocol-independent engine (admission, bounded queues,
  three-class tree, baseline from measurements excluding large jobs, quota slicing,
  starvation guard, adaptive per-kind capacity; FIFO/RR/Deficit/AdaptiveTree policies)
  — 17 engine + 8 simulator-invariant + 2 stress tests
- Opt-in serve-path integration (`AetherApp::with_scheduling`): connection/handler
  admission, 503 + Retry-After shedding, RAII release on panic/abort/disconnect,
  `run_slices` divisible driver — 9 wire tests; default path unchanged
- Windows RST fix on the scheduling reject path (graceful `shutdown()` before close)
- Design doc `framework/docs/ADAPTIVE_TREE_SCHEDULING_DESIGN.md`; measured four-policy
  comparison `framework/docs/SCHEDULING_COMPARISON.md` (real simulator output, including
  the large-heavy scenario where RoundRobin beats AdaptiveTree); example
  `framework/examples/scheduling_demo.rs` run live (20 000-unit job sliced to completion
  while HTTP traffic kept flowing)

Workspace: 328 tests, 0 failures, 1 ignored (46 suites; was 258). Release build clean.

Previous track (Developer Experience, delivered 2026-10-18): `TestClient`, typed
extractors, `use_middleware`.

## Known Breaking Change (documented)
`get_async`/`route_async`/group `*_async` now take `Handler<Args>`: closures taking
`RequestContext` directly must annotate: `|req: RequestContext| async { .. }`. Sync
`get`/`post`/... unchanged.

## Active Track 2 — Scheduling performance campaign (2026-10-19 → 2026-10-20)
Goal: find where Aether's measured cost vs Actix/axum comes from, one variable at a time.
Delivered: (1) connection-memory cliff fixed — per-socket reservation is re-priced live
instead of reserving `max_body` for the whole keep-alive lifetime, which had stalled
admission near 127 connections; (2) **rotation-index fix** — `JobTree` held every job kind,
so `pump()` was O(live connections) under the engine lock (9.20× cost growth 32→256 conns,
−55.6 % throughput at 256); now divisible-jobs only: slope 1.11×, `pump only`
10.77 µs → 74 ns. Anchor: `framework/docs/perf-baseline/BASELINE-2026-10-20-SCHED-ROTATION.md`;
(3) **Mutex-as-bottleneck hypothesis REFUTED** by a bench-side WAIT/HOLD split
(`aether-bench-compare/results/lock_split/SUMMARY.md`): WAIT 17–34 ns at the server's
operating rate, HOLD 162→315 ns/acq from 1→8 threads, mutex held ≈2.2 % of wall clock —
therefore do **not** split, shard or replace `Mutex`/`Notify`; the only lever left is the
work `admit()` does inside the section. Instruments: `scheduler/examples/pump_cost.rs`,
`scheduler/examples/active_trace.rs` (main-scene decisions byte-identical before/after).
Not proven: attribution of the residual scheduled-vs-plain gap at 256 connections (8 reps,
sign test p ≈ 0.29) and whether a Tokio worker is descheduled while holding the engine lock.

## Next Candidate Tracks (user priority order TBD)
- **Layer ablation ladder L0→L5** (current step): raw_accept → +parse → +route → +headers →
  +middleware → full app → +scheduling, with a counting `#[global_allocator]` cross-check on
  the production binary, to find the first layer where CPU/req or allocations rise.
- Security: rate limiting, CSRF, Host validation
- Streaming request/response bodies
- HTTP/2 (via h2), TLS termination
- Remaining DX: request-scoped extensions, dedicated per-route middleware API

## Last Update
2026-10-20 (rotation-index fix + mutex hypothesis refuted; next: L0→L5 ablation ladder)
