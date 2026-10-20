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

## Active Track 3 — Header materialisation (2026-10-20)
The L0→L6 ladder found the first layer where allocations rise is **header materialisation**
(22.00 allocs/req, 56 % of all framework-path allocations). `RequestContext` owned two copies
of every field line — the public `headers: HashMap<String, String>` plus the private
`header_multi: HashMap<String, Vec<String>>` — and the public map deduplicated by *wire
casing*, so `X-Dup` and `x-dup` could both appear in it while `header()` reported only the
first line, and its doc comment claimed "last-value-wins", which the code never did.
Delivered (public API and HTTP semantics preserved): vacancy of the public map is now decided
on the lowercased key, so it can never contradict `header()`; `header_multi` values are
`SmallVec<[String; 2]>`, removing the per-field `Vec` allocation; `header()` reads the store
directly instead of building a `Vec<&str>` just to take element 0; lowercase query names skip
the `to_ascii_lowercase()` allocation; the stale docs in `app.rs`, `docs/05`,
`docs/09_api_reference.md`, `FEATURE_COMPLETENESS_MATRIX.md` and `PRODUCTION_READINESS_REPORT.md`
are corrected. Tests: 3 new E2E (mixed-case dedup vs `header()`, repeated `Connection` lines
still signal close, CORS preflight first-line rule) + 1 unit (lines past the inline capacity).
Suite: `cargo test --workspace` 332 passed / 0 failed / 1 ignored; release build clean.
Measured: ladder L2 rung 23.01 → 19.03 allocs/req (−4.00, spread 0.00); production binary A/B
at 8 connections 52.55 → 46.55 allocs/req (−6.00) and −96 B/req; at 128 connections the same
difference reads −24.00/−384 because the counter is per-request but the surplus scales with
connection count. CPU/req and rps unchanged within noise.
Not done (owner decision): collapsing the two stores into one would require replacing the
public `pub headers` field with an accessor — breaking for downstream readers.

## Next Candidate Tracks (user priority order TBD)
- Security: rate limiting, CSRF, Host validation
- Streaming request/response bodies
- HTTP/2 (via h2), TLS termination
- Remaining DX: request-scoped extensions, dedicated per-route middleware API
- Scheduler batch E (DRR deficit never repaid, deficit rows leak on cancel, memory rejections
  missing from the pressure window) and batch D honesty items

## Last Update
2026-10-20 (header materialisation fixed; perf campaign paused per owner instruction — no new
benchmark campaigns, resume only for a specific unresolved technical cause)
