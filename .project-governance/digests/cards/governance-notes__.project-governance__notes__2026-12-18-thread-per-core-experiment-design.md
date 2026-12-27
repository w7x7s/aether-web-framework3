# Thread-per-core experiment design (Aether serve path)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md`
- role: governance-notes / kind: markdown / status: live
- size: 3.2 KiB, 77 line(s), sha256 `b3698b08de40`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- Status: design only, 2026-12-18. Nothing built or run yet. Not a problem record and not a stage close; this note exists so the experiment is pre-registered before code changes, per OWNER_VISION "design a reproducible experiment before changing code". - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:3`

## Headings

- # Thread-per-core experiment design (Aether serve path)
- ## Question
- ## Evidence this design rests on
- ## Hypothesis
- ## Variant (isolated copy only)
- ## Acceptance criteria (declared before running)
- ## Risks
- ## Disposition

## Key lines (verbatim)

- [verdict] Primary: p50 and p99 medians of the variant versus the current arm at 3000/s, 8 and 64 connections, 5 reps, with `aether_self` as the same-session zero. CONFIRM only if the variant is lower than Aether in BOTH shapes by more than the self band, with cpu/req and peak RSS not worse beyond the band, and `check_arms_run.ps1` exit 0. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:52`
- [decision] Correctness gate first: full workspace suite plus the peer-gone/timeout/streaming/websocket tests must pass in the variant before any measurement. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:61`
- [decision] Graceful shutdown and connection-task ownership must be re-verified. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:69`
- [decision] No number from this experiment enters a record unless the owner runs it or delegates its disposition (ruling 2026-10-24). The affinity A/B currently running is the cheaper first approximation: it removes migration but not stealing. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:74`

## Decision coverage (verbatim)

### Thread-per-core experiment design (Aether serve path) - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:1`

Status: design only, 2026-12-18. Nothing built or run yet. Not a problem
record and not a stage close; this note exists so the experiment is
pre-registered before code changes, per OWNER_VISION "design a reproducible
experiment before changing code". - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:3`

### Question - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:8`

Does Aether's p99 wait-shaped gap against Actix come from Tokio
multi-thread work stealing, and does a thread-per-core serve path remove it? - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:10`

### Evidence this design rests on - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:13`

- Actix is thread-per-core by construction: `actix-rt` builds one
  `Builder::new_current_thread()` runtime plus a `LocalSet` per worker on
  its own OS thread (`actix-rt-2.15.0/src/runtime.rs:23`,
  `arbiter.rs:172`), and one accept thread distributes connections by
  worker availability (`actix-server-2.10.0/src/accept.rs`). - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:15`

- Aether uses `new_multi_thread` (`framework/aether/src/app.rs`,
  `build_runtime`), and the accepted comparison rounds measured more
  context switches per request for Aether than Actix (1.33-1.45 vs
  1.10-1.11). - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:20`

- The 2026-11-16 consultation classified the mechanism as wake/handoff,
  not CPU. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:24`

### Hypothesis - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:27`

With one single-threaded runtime per core and no cross-worker stealing,
Aether's context switches per request fall toward Actix's, and p99 narrows
at equal offered load, without raising cpu/req or RSS. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:29`

### Variant (isolated copy only) - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:33`

In `C:/tmp/aether-exp-tpc/framework`: - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:35`

- Parse and bind the listener once, wrap it in `Arc`. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:37`

- Spawn N OS threads (N = `AETHER_WORKERS` or available cores). Each:
  builds `Builder::new_current_thread()`, pins itself to one CPU
  (`SetThreadAffinityMask`, reused from the affinity experiment), runs
  `LocalSet`, and loops `listener.accept()` on the shared listener.
  Tokio's `TcpListener::accept` takes `&self`, so concurrent accepts on
  one listener are safe and the kernel distributes connections. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:38`

- Each accepted connection is served on that worker's `LocalSet`; no task
  migrates. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:44`

- Graceful shutdown: a shared `CancellationToken`-like `AtomicBool` plus
  listener wake (close the listener) so all workers exit. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:46`

- Everything else (routing, limits, middleware) unchanged. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:48`

### Acceptance criteria (declared before running) - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:50`

Primary: p50 and p99 medians of the variant versus the current arm at
3000/s, 8 and 64 connections, 5 reps, with `aether_self` as the same-session
zero. CONFIRM only if the variant is lower than Aether in BOTH shapes by
more than the self band, with cpu/req and peak RSS not worse beyond the
band, and `check_arms_run.ps1` exit 0. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:52`

REFUTE if p99 does not clear the band in both shapes, or if any correctness
test fails, or if cpu/req or RSS regress. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:58`

Correctness gate first: full workspace suite plus the
peer-gone/timeout/streaming/websocket tests must pass in the variant before
any measurement. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:61`

### Risks - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:65`

- Per-worker accept means uneven connection distribution under bursty
  load (Actix solves it with the availability queue). - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:67`

- Graceful shutdown and connection-task ownership must be re-verified. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:69`

- Blocking pools and TLS handshakes may need their own placement. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:70`

### Disposition - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:72`

No number from this experiment enters a record unless the owner runs it or
delegates its disposition (ruling 2026-10-24). The affinity A/B currently
running is the cheaper first approximation: it removes migration but not
stealing. - `.project-governance/notes/2026-12-18-thread-per-core-experiment-design.md:74`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Thread-per-core experiment design (Aether serve path) | 1 | 4 |
| Question | 8 | 2 |
| Evidence this design rests on | 13 | 11 |
| Hypothesis | 27 | 3 |
| Variant (isolated copy only) | 33 | 13 |
| Acceptance criteria (declared before running) | 50 | 10 |
| Risks | 65 | 4 |
| Disposition | 72 | 4 |

per-file cap: 577 quoted decision lines

