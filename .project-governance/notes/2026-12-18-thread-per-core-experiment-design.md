# Thread-per-core experiment design (Aether serve path)

Status: design only, 2026-12-18. Nothing built or run yet. Not a problem
record and not a stage close; this note exists so the experiment is
pre-registered before code changes, per OWNER_VISION "design a reproducible
experiment before changing code".

## Question

Does Aether's p99 wait-shaped gap against Actix come from Tokio
multi-thread work stealing, and does a thread-per-core serve path remove it?

## Evidence this design rests on

- Actix is thread-per-core by construction: `actix-rt` builds one
  `Builder::new_current_thread()` runtime plus a `LocalSet` per worker on
  its own OS thread (`actix-rt-2.15.0/src/runtime.rs:23`,
  `arbiter.rs:172`), and one accept thread distributes connections by
  worker availability (`actix-server-2.10.0/src/accept.rs`).
- Aether uses `new_multi_thread` (`framework/aether/src/app.rs`,
  `build_runtime`), and the accepted comparison rounds measured more
  context switches per request for Aether than Actix (1.33-1.45 vs
  1.10-1.11).
- The 2026-11-16 consultation classified the mechanism as wake/handoff,
  not CPU.

## Hypothesis

With one single-threaded runtime per core and no cross-worker stealing,
Aether's context switches per request fall toward Actix's, and p99 narrows
at equal offered load, without raising cpu/req or RSS.

## Variant (isolated copy only)

In `C:/tmp/aether-exp-tpc/framework`:

- Parse and bind the listener once, wrap it in `Arc`.
- Spawn N OS threads (N = `AETHER_WORKERS` or available cores). Each:
  builds `Builder::new_current_thread()`, pins itself to one CPU
  (`SetThreadAffinityMask`, reused from the affinity experiment), runs
  `LocalSet`, and loops `listener.accept()` on the shared listener.
  Tokio's `TcpListener::accept` takes `&self`, so concurrent accepts on
  one listener are safe and the kernel distributes connections.
- Each accepted connection is served on that worker's `LocalSet`; no task
  migrates.
- Graceful shutdown: a shared `CancellationToken`-like `AtomicBool` plus
  listener wake (close the listener) so all workers exit.
- Everything else (routing, limits, middleware) unchanged.

## Acceptance criteria (declared before running)

Primary: p50 and p99 medians of the variant versus the current arm at
3000/s, 8 and 64 connections, 5 reps, with `aether_self` as the same-session
zero. CONFIRM only if the variant is lower than Aether in BOTH shapes by
more than the self band, with cpu/req and peak RSS not worse beyond the
band, and `check_arms_run.ps1` exit 0.

REFUTE if p99 does not clear the band in both shapes, or if any correctness
test fails, or if cpu/req or RSS regress.

Correctness gate first: full workspace suite plus the
peer-gone/timeout/streaming/websocket tests must pass in the variant before
any measurement.

## Risks

- Per-worker accept means uneven connection distribution under bursty
  load (Actix solves it with the availability queue).
- Graceful shutdown and connection-task ownership must be re-verified.
- Blocking pools and TLS handshakes may need their own placement.

## Disposition

No number from this experiment enters a record unless the owner runs it or
delegates its disposition (ruling 2026-10-24). The affinity A/B currently
running is the cheaper first approximation: it removes migration but not
stealing.
