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
**Still unfixed downstream (verified 2026-10-20):** `../aether-probe/src/main.rs:98` passes an
unannotated `|_|` to `get_async` and fails `cargo check` with E0283 — pre-existing, not caused
by track 13 (which adds nothing to the public API). `../aether-bench-compare` checks clean.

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

## Active Track 5 — Simulation honesty (2026-10-20, commit da2b547)
`SimResult.throughput_work_per_s` was generated workload ÷ makespan while
`SCHEDULING_COMPARISON.md` called it "work units finished", and the invariant test
guarding it could not fail (it recomputed the same product, and skipped its body whenever
any policy rejected — which every 200-job scenario does). Throughput is now derived from
engine `work_executed` (`SimResult.served_work`, also printed as its own column), the test
asserts its no-shed precondition instead of assuming it, a second test pins that shed work
is never counted as served, and `SimResult.scenario` — hardcoded `""` — is set from the
`Scenario` now passed to `run()`. **API impact:** `run()` gained a parameter (bench
harness only: 10 call sites, no serve-path or downstream use); the published tables are
annotated as historical instead of regenerated, because re-sweeping is the campaign the
owner paused.

## Active Track 4 — Scheduler batch E correctness (2026-10-20)
Four defects in `framework/scheduler`, all verified against code first, none on the
bench hot path by default (`AdaptiveTree` is the shipped policy):
1. **Deficit round robin re-billed its own credit.** `on_slice` did `deficit += granted
   − used` while `granted` already contained the banked deficit, so a job that once
   under-used a quantum got `quantum + owed` every round forever and the debt was never
   repaid — the advertised algorithm was not deficit round robin. `on_slice` now sets the
   bank to the unused part of the grant just made and clears it when the credit is spent
   (`policy.rs`, regression `deficit_round_robin_repays_the_banked_credit_instead_of_re_billing_it`).
   `SCHEDULING_COMPARISON.md` §"what the data shows" item 4 and `ADAPTIVE_TREE_SCHEDULING_DESIGN.md` §5
   corrected; the published tables stand unchanged, because that generator always consumes
   its full grant, which is exactly why the bug never showed there.
2. **Per-job policy state leaked on cancel.** The trait had no cancel hook and
   `finish()` only notified on completion, while cancel is the *most common* terminal
   transition (disconnect, timeout, shutdown drain). Added `SchedulingPolicy::on_cancel`
   (default no-op, so no existing implementation breaks), wired it into `finish()`, and
   `DeficitRoundRobin` now drops its entry there. Regression pins both that every terminal
   transition notifies the policy once and that a repeat call on a terminal job does not
   double-release.
3. **Memory shedding never reached the adaptive signal.** `rejected_in_window` is the only
   rejection term of pressure, and only queue-full rejections entered it: over-ceiling
   arrivals bumped `rejected_memory` alone and a refused `adjust_memory` grow bumped
   `memory_shed` alone, so a memory-bound server kept its full handler ceiling — the load
   that consumes the budget. Both now feed the window. `skipped_unfit` (ordinary slot
   backpressure, which fires constantly and is not a rejection) deliberately does not.
4. **`complete()` billed never-run work.** The public `complete()` had no state guard, so
   finishing a job still in `Queued` credited its whole declared hint into
   `work_executed` and into the baseline sample the policy learns from. Implicit remainder
   is now credited only for a job that was actually admitted; the intended
   completion-accounts-the-whole-total path is unchanged (`run_slices`/guards only ever
   complete Active jobs).
Suite: `cargo test -p aether-scheduler` 54 passed / 0 failed (6 new), `cargo test --workspace`
green, release build clean. No benchmark run: the DRR change cannot move the published sim
rows (reason above) and the memory-pressure change only acts when the budget is already
shedding work.

## Active Track 6 — `QueueToken` pin (2026-10-20, PROB-0002 closed)
The claim "wire tests assert no stranded jobs" was stronger than reality: every existing
abort test cancels an already-`Active` handler, so the RAII token that cancels a job still
sitting in the queue had no regression pin. Added
`framework/tests/tests/scheduling.rs::aborting_a_queued_admit_leaves_no_stranded_job`: one
handler guard saturates the single slot, a second `admit` is spawned and confirmed queued via
`queue_diag()`, its task is aborted, and the test asserts the queue drains to 0, `active_handlers`
stays at the one legitimately held, `cancelled == 1` (exactly once, no double-release), and the
freed slot admits a later request. To express that test at the wire layer, `NewJob` was added to
the `pub use aether_scheduler::{...}` list in `framework/aether/src/lib.rs` — additive re-export of
an already-public dependency type, no API removed or changed.
Result: the mechanism held. No production code changed; the defect was the missing pin, and the
Actix-comparison note's claim is now true.
Suite: `cargo test --workspace` 340 passed / 0 failed (1 ignored), release build clean.

## Active Track 7 — Dead-crate doc honesty (2026-10-20, PROB-0001 closed)
Verified before editing, with evidence: `aether-security`, `aether-observability`,
`aether-serialization` and `aether-openapi` have zero dependents (no member `Cargo.toml` lists
them, no `.rs` file anywhere contains `aether_security::` etc.), `sonic-rs` appears only in
`framework/Cargo.toml:39` `[workspace.dependencies]`, is referenced by no member, and does not
even reach `Cargo.lock` (zero matches); `subtle` — credited by
`AETHER_CORE_CAPABILITIES.md` for constant-time comparison — is not a dependency of anything, and
`aether-http` contains no HTTP/2 code (no `h2` dep, no frame layer). Test counts were re-measured:
`cargo test --workspace` 340 passed / 0 failed / 1 ignored, and the per-target numbers now in
`BASELINE_MEASUREMENTS.md` sum to 212 unit + 125 integration + 3 doc tests = the same 340, which is
how the stale "aether-security: 2 tests" contradiction (real number: 7) was resolved.
Doc edits: crate table in `FULL_FRAMEWORK_DOCUMENTATION_AR.md` gained an explicit unwired marker per
dead crate plus a "wiring status" note listing the eight crates `aether` actually depends on; the
§8/§10/§13/§14 examples that `use aether_security::` / `_validation::` / `_openapi::` /
`_observability::` each gained a one-line "not part of `aether`" caveat; the HTTP/2 claim and the
`sonic-rs` claim were removed; `AETHER_CORE_CAPABILITIES.md` JWT row now names the real mechanism
(`ring::hmac` + the hand-written `constant_time_eq`) and states the crate is unreachable from the
facade; `FEATURE_COMPLETENESS_MATRIX.md` gained an `UNWIRED_IMPLEMENTATION` status code and the JWT,
constant-time and OpenAPI rows were reclassified with it; `PRODUCTION_READINESS_REPORT.md` no longer
lists JWT validation as a shipped capability in either place. `FINAL_REPORT.md` keeps its stale
counts because the file is already headed **SUPERSEDED**.
Docs only — no code changed, no test or build re-run needed beyond the counts above. The "or wire
`aether-security`" branch of the fix was not silently dropped: it is recorded as PROP-0001.

## Active Track 8 — Per-method path param names (2026-10-20, PROB-0007 closed)
`/users/{id}` GET + `/users/{user}` POST collapsed onto one radix node and extraction only ever
saw the first-registered name, so the POST handler's `ctx.param("user")` was `None` — a silent
wrong-answer, not an error. The kind-based child lookup was deliberate (name-matched siblings made
the second handler unreachable and `reject_duplicate` never fired) and is kept; what was wrong was
carrying one name for the whole node. `RouteNode` now holds
`param_names: Vec<(Method, String)>`, `add_route` binds the declared name to the registering method
when it reuses an existing dynamic node (`framework/router/src/trie.rs`), and `search` resolves each
Param/CatchAll key through `param_name_for(method)` with the node's own name as fallback
(`framework/router/src/node.rs`). Same-method duplicate registration still panics, and no public API
changed: `RouteNode` is not re-exported by `aether` and no code in the workspace constructs it with
an exhaustive struct literal, so the new field is additive.
Tests: the trie test that *pinned* first-name-wins was rewritten (its expectation was the defect) to
assert both directions for Param and CatchAll, plus a three-way GET/POST/DELETE independence case;
and a wire test in `framework/tests/tests/extractors.rs` proves `ctx.param()` at the `RequestContext`
layer returns each method's own name and never the other method's.
Falsifiability note: the direct "run it against pre-fix code" check was blocked by the permission
layer, so it is argued from the old data path instead — pre-fix, `POST /items/shirt` pushed only
`("id","shirt")`, so the new assertions would have produced `post-item:?:leaked` against the expected
`post-item:shirt:clean` and failed.
Suite: `cargo test -p aether-router` 20 passed (was 19), `cargo test --workspace` 342 passed / 0 failed,
release build clean. No benchmark: routing cost is a per-node `Vec` scan over the methods actually
registered on that one dynamic level (normally 1-2), and the change adds nothing to the static path.

## Active Track 9 — Scheduler extension point made implementable (2026-10-20, PROB-0003 closed)
`aether_scheduler` exported the `SchedulingPolicy` trait while `SchedulerState` — the first parameter
of every hook — stayed crate-private, so no third-party policy could be written at all (the failure
was a compile-time `E0425`, not a design limitation). Fixed by adding `SchedulerState` to the
`pub use engine::{...}` list in `framework/scheduler/src/lib.rs:29`. Compatibility: purely additive —
no signature, method or existing export changed, nothing was removed; it makes an already-public
trait's own parameter name reachable, which is the least disruptive option (the alternative was
un-exporting `SchedulingPolicy`, which would break the documented pluggable-policy design instead).
`framework/scheduler/tests/policy_extension.rs` is the proof and lives *outside* the crate on purpose:
one external policy observes `on_arrive`/`on_slice`/`on_complete`/`on_cancel` through shared counters
(2 admits, 1 completion, 1 cancellation → exactly one hook each, also re-pinning batch E's
`on_cancel` from downstream), and a second overrides the defaulted `admission_order` and
`round_budget` to show the defaults are callable on the re-exported state.
Falsifiability is structural here and needs no revert: `git show HEAD:framework/scheduler/src/lib.rs`
still lacks `SchedulerState` in the export list while the new test names it in two signatures, so the
test could only ever compile after this change.
Suite: `cargo test --workspace` 344 passed / 0 failed, release build clean.

## Active Track 10 — HTTP/1.x protocol gaps closed (2026-10-20, PROB-0006 partially closed)
Re-triaged the four items PROB-0006 recorded before touching anything. Two were already done
and test-pinned (1.0 close-by-default + keep-alive echo, chunked-on-1.0 rejection:
`framework/aether/src/app.rs` version decision and `http_e2e.rs::http10_*`/`http10_chunked_request_is_rejected`),
one was a default-tuning choice (`max_headers_count` 64 vs hyper's 100 — enforced, configurable
and tested already, so it stays a decision), and two were genuine: no `Expect: 100-continue`
anywhere in the tree, and chunked bodies re-decoded from byte zero after every read.

**100-continue.** `parser.rs::awaits_100_continue(buf, limits)` answers from the head alone:
head complete, `version_minor >= 1`, and an `expect` field whose comma-separated token list
contains exactly `100-continue` (a token that merely contains it — `100-continue-x` — is a
different expectation and earns nothing). The connection loop calls it only in the
`Ok(None)` branch, i.e. after a complete head with the body still pending, behind a
per-request `continue_sent` flag, and writes `HTTP/1.1 100 Continue\r\n\r\n` with no headers.
A whole request in one read never reaches that branch, so it never gets an interim response.
Falsifiability by derivation: pre-change a head-only `Expect` request sat in the read timeout
and the wire test's first `response()` would have hit its 5 s timeout; without the per-request
reset the second pipelined `Expect` on the same connection would have got no interim response.

**Chunked decode is now resumable.** The old `decode_chunked(data, limits)` re-scanned the whole
body-wire after every read and threw the partially decoded `Vec` away: with the default 2 MiB
body limit and 8 KiB reads that is ~256 re-decodes ≈ 256 MiB of copying per upload request,
an ~130x CPU amplification a client pays nothing for. Replaced by `ChunkedBodyDecoder`, which
keeps the validated offset, the decoded `Vec`, the current chunk's remaining bytes and the
trailer budgets, so each wire byte is validated once. `parse_request_incremental` is the
connection-loop entry point; `parse_request` keeps its exact signature as a whole-buffer
wrapper over it, so the one implementation stays shared with the fuzz target, the legacy
`RequestView::parse` and every existing test. The body budget is now checked on the chunk
*declaration* rather than after its data lands (same error, less work).
`framework/aether/src/app.rs` holds one decoder per connection and charges
`conn_buf.len() + decoder.body_bytes()` at the post-read reprice: the wire copy and the decoded
copy are both live until the request is served, so the decoded prefix must not be invisible to
the memory budget. Peak memory during a chunked upload is unchanged (wire + decoded); the fix is
CPU and allocation count, not the 2x.

**Bug the new tests caught, not the old ones:** the first version treated `chunk_remaining == 0`
as "between chunks", so a read boundary landing on a chunk's trailing CRLF made the CRLF be
parsed as an empty — illegal — size line, and every split body failed with 400. Fixed with an
explicit `in_chunk` state. A second defect: a completed decoder kept `complete == true`, so
re-parsing the same buffer short-circuited and returned an *empty* body; fixed by resetting the
decoder inside `parse_request_incremental` when the body is handed over, which also makes the
stale-offset case (a pipelined request consumed and the buffer rebased) self-correcting.

Tests: 2 parser Expect + 4 parser incremental (resume at slice sizes 1/2/3/7/13/64/4096,
monotonic held progress with no early serve, two chunked requests through one decoder, a
remembered offset past a deliberately shortened buffer) +
3 `http_e2e` wire (interim-before-body with a second keep-alive `Expect`, none for 1.0 or a
whole request, chunked split across nine writes then reused and pipelined). Suite:
`cargo test --workspace` **353 passed / 0 failed** (was 344), release build clean, no benchmark run.

Docs corrected against measurement: the `FEATURE_COMPLETENESS_MATRIX.md` HTTP/1.0 row claimed
"1.0 close-by-default semantics are not applied" (wrong since the version handling landed) and
its test counts were stale; the always-`HTTP/1.1` status line is now recorded as the actual
deviation — permitted, because 1.1 is the greatest version this server supports (RFC 9110 §9.6),
but it does not echo the request version, which stays an owner decision. Baseline per-target
counts re-measured (219 unit / 131 integration / 3 doc). New registry item **PROB-0008** records
a gap found while wiring the charge: memory is priced on buffer *length* while the allocator
holds *capacity*, which doubles as a body grows, so a large-body connection is under-priced by
up to roughly 2x.

## Track 11 — rate limiting + Host validation wired into `AetherApp` (2026-10-20, delivered)
Both started as library code and are now reachable opt-in features. `framework/middleware/src/rate_limit.rs`
is a per-client token bucket (`RateLimiter::check(IpAddr, Instant)`) that refills in whole periods,
advances a slot's `last` by exactly `granted × per` so fractional time is not lost, does not bank
idle time, sweeps dead clients at `max_clients` and fails *open* (counted) rather than refusing all
traffic when its map is still full; 10 tests. `host_validation.rs` normalises a `Host` value
(lowercase, one trailing root dot, port stripped, `@`/`?`/`#`/`://`/slash and bracketless multi-colon
authorities refused) and matches an allow-list where `*.example.com` means sub-at-any-depth and never
the apex; a rejection is a 400 with a fixed body — the offending host is never reflected. 7 tests.
Two real bugs those tests caught before any wiring: a config entry carrying a scheme
(`http://good.com`) was silently accepted, and `*.` was accepted as a pattern no client can present.

**Wiring.** `AetherApp::enable_host_validation(&[…])` (panics on an unparsable entry, so a typo in a
security allow-list cannot degrade into "protects less than intended") and
`AetherApp::enable_rate_limit(RateLimitConfig)`, with `AetherApp::rate_limiter()` handing out an
`Arc<RateLimiter>` *before* `serve` moves the app so a metrics route can read the counters afterwards.
`RequestContext` gained a **private** `peer_addr` and a `pub fn peer_addr()` accessor: the struct
already had private fields, so no external caller could construct it with a literal, which is why
this is non-breaking where a public field would have been breaking. The decision runs after the head
parses and before routing, so a refused request never reaches a handler, a static file, the WebSocket
upgrade path, or the router's 404/405 work; Host is checked first because it is a header comparison
while the limiter takes a lock. A 429 carries a rounded-up, never-zero `Retry-After` and keeps the
connection open. Both default to off, so the recorded benchmark path is untouched.
Known limit, documented on the accessor: the key is the *transport* peer, so behind a proxy every
end client shares one bucket — signing a forwarded identity is not implemented.

Tests: 4 new raw-socket wire tests (off-list host → 400 with the handler counter still at zero and the
host absent from the body, on-list host → 200; burst 2 → third request 429 + `Retry-After ≥ 1` and a
fourth on the same connection still answered; counters == 2 refusals for 3 requests at burst 1;
`peer_addr()` returns the accepted loopback peer). Suite: `cargo test --workspace` **376 passed /
0 failed / 1 ignored** (31 in `http_e2e`), release build clean with 0 warnings, no benchmark run.
The FEATURE matrix rate-limiting and Host-validation rows moved to VERIFIED_IMPLEMENTED and the
PRODUCTION_READINESS status table was recounted mechanically from the matrix column (86 verified /
11 partial / 24 not implemented / 3 unwired / 2 not applicable) — its previous 78/12/30 snapshot had
already drifted, including a `UNWIRED_IMPLEMENTATION` status it did not list at all.

## Active Track 12 — PROB-0006 closed (2026-10-20)
The last two items Track 10 left. **Status-line version echo:** `Response` is an all-public-field
struct, so adding a `version` field would break every construction site; the version is instead a
parameter of serialisation — `write_http1_to_for_request_version(out, minor, include_body)` with
the old `write_http1_to`/`write_http1_to_with_body` kept as thin 1.1 wrappers, and anything other
than minor 0 or 1 clamped to 1.1 rather than emitting a token no client parses. Wiring is at the
two sites where the request actually parsed: the main response (`app.rs:1507`, body suppressed for
HEAD) and the WebSocket memory-reprice 503 (`app.rs:1295`). Sites that fire *before* a head parses
— the scheduler's pre-read 503, 408, the 431/413/400 parse failures, the buffer-limit 413, and the
`HTTP/1.1 100 Continue` interim — still claim 1.1, which is what they know.
Honesty about severity: answering an HTTP/1.0 request with `HTTP/1.1` was **not** illegal (RFC 9110
§9.6 only forbids exceeding the greatest supported version), so this is an interoperability fix —
a 1.0 client keys persistence off the version token and would hold a connection the server already
decided to close. It stays recorded as a deviation that a WebSocket `101` still claims `HTTP/1.1`,
which is unreachable for a 1.0 client in practice.
**Header budget default:** `max_headers_count` 64 → 100, hyper's `httparse` ceiling. The count limit
exists to cap per-line work amplification; `max_header_bytes` (8 KiB) is what actually bounds it, so
the old default only rejected legitimate clients (gRPC metadata, large cookie jars, JWT headers).
Falsifiable without a revert: `test_default_header_budget_is_a_hundred_field_lines` asserts the
default *is* 100 and that 101 returns 431, so pre-change it could not compile-and-pass; the e2e
harness now captures the status-line version as `HttpResponse::version`, so the three `http10_*` /
`http11_*` wire tests assert `HTTP/1.0` / `HTTP/1.1` where they previously asserted only framing,
and `http10_head_echoes_the_version_and_sends_no_body` pins the echo × HEAD interaction (version
echoed, `Content-Length: 4` kept, no payload, connection closed).
Suite: `cargo test --workspace` **372 passed / 0 failed / 1 ignored** (was 353; 87 in `aether-http`,
59 in `aether-middleware` incl. the parked modules, 27 raw-socket tests in `http_e2e`, 132
integration, 3 doc), release build clean with 0 warnings, no benchmark run.
Docs re-measured against this: FEATURE matrix header/evidence lines, its parsing + HTTP/1.0 +
header-budget rows, BASELINE per-target table and the stale "missing tests for middleware/websocket"
claim (both crates have tests), PRODUCTION_READINESS §4.1. PROB-0006 is closed; the register keeps
PROB-0004, PROB-0005, PROB-0008, PROB-0009 and PROP-0001 — all owner decisions.

## Active Track 13 — Shared serving core, pre-HTTP/2 (2026-10-20)
Owner picked the next front: **HTTP/2 + TLS on the same port**, using proven `h2` + `rustls`
(not a bespoke protocol stack). Stage 1 of 4 is the prerequisite refactor, delivered here.
`framework/aether/src/serve.rs` now owns everything protocol-independent that used to be
inlined in the HTTP/1.1 connection task: radix match (+ HEAD fallback to GET), Host-validation
and rate-limit rejections before routing, CORS preflight routability rule, handler dispatch
with scheduler admission / `request_timeout` / panic→500 / timeout→504+abort, and the shared
post-processing (`X-Request-ID`, CORS, security headers, compression, the response-derived
close decision). A `ServiceCore` is built once in `serve_with_shutdown` and cloned per
connection; the frontend builds a `RequestParts` (new `pub(crate)` type, the single shape both
protocols must agree on — same case-insensitive first-line dedup, same lowercase multi store,
same percent-decoded params) and `RequestContext::from_parts` is the only way in, with `state`
supplied by the core instead of smuggled through a thread-local.
Two behaviours moved with intent, not accident:
- **WebSocket upgrade** now surfaces as `ServeOutcome::WebSocketUpgrade { accept, ctx, handler,
  ws_memory }`. The core validates the handshake and hands the transport the handler plus the
  session's *extra* memory headroom; the frontend re-prices and only then writes the `101`,
  because after the switch there is no HTTP status left to refuse with. `reprice_conn_memory`
  gained an `extra` parameter for exactly this (it also makes the old
  `conn_buf.len() + decoder.body_bytes()` charge explicit instead of arithmetic).
- **`Connection: close` semantics are version-scoped.** The core decides close only for
  HTTP/1.x; on HTTP/2 a `Connection` field is invalid (RFC 7540 §8.1) and honouring it would
  let one client drop a multiplexed connection carrying other live streams, so `Version::Http2`
  never sets it and a response cannot close an h2 connection either. Emitting the `Connection`
  header itself stays in the HTTP/1.1 frontend, which is where the wire syntax belongs.
Falsifiability: three wire tests failed on the first run (`http10_requests_close_after_one_response_by_default`,
`http10_explicit_keepalive_persists_and_is_advertised`, `repeated_connection_lines_still_signal_close`)
because the extraction had dropped the HTTP/1 `Connection` header emission — restored, then green.
Suite: `cargo test --workspace` **376 passed / 0 failed**, identical to the pre-refactor count,
`cargo build --release -p aether` clean with 0 warnings. No benchmark: this change moves code
between modules, adds no allocations to the hot path, and the HTTP/2 track is what needs
measuring (it will need a fresh baseline, not a comparison against these numbers).
Also recorded: `framework/docs/adr/ADR-001-algorithm-strategy.md`, answering the owner's
algorithm-strategy advisory against real code — what Aether already does, what stays
evidence-gated (direct-match vs radix, SIMD head scan, mutex sharding, bespoke allocator),
and what is rejected (per-component protocol reinvention; "1–2 cycle dispatch" as a criterion).
Stages 2–4 pending: transport abstraction + same-port sniffing (TLS record `0x16` / h2 preface
/ else HTTP/1.1), TLS termination with ALPN, then the h2→core bridge.

## Open defects register (2026-10-20) — what is left
Fixed since recording: PROB-0002 (`QueueToken` pin, track 6), PROB-0001 (dead-crate docs, track 7 →
PROP-0001 keeps the "or wire `aether-security`" branch), PROB-0007 (per-method param names, track 8),
PROB-0003 (`SchedulerState` re-export + external policy tests, track 9), and all four PROB-0006 items
(`Expect: 100-continue` + resumable chunked decode in track 10, status-line version echo + the
100-field-line header budget in track 12 — closed).
Still in `problems.json`: PROB-0004 (published comparison tables are historical; re-sweeping means
resuming the paused benchmark campaign — owner decision), PROB-0005 (the second owned header store;
true single ownership means a breaking accessor — owner decision), PROB-0008 (buffer capacity is not
what the memory budget prices — needs a decision because charging capacity also re-prices
`write_buf`/`temp_buf` and changes admitted connection counts), PROB-0009 (every handler `Err` answers
400 while the JSON body claims `E5002`; a non-breaking specialization is impossible under coherence
rules against the blanket `Result<T, E: Display + Send>` impl, so the status mapping is a breaking API
decision). Track 11 (rate limiting + Host validation) is delivered and wired, so it is not an open
defect.

## Next Candidate Tracks
Current front (owner decision 2026-10-20, `h2` + `rustls`, no bespoke protocol stack):
- Stage 2: transport abstraction + same-port protocol sniffing (see Track 13 stages)
- Stage 3: TLS termination with ALPN (`h2,http/1.1`), Windows/Linux/macOS compile+test parity
- Stage 4: h2 → `ServiceCore` bridge (multiplexed streams, hop-by-hop header stripping, upgrade
  refused on h2, GOAWAY/abort cleanup with no leaked tasks, limits from `ServerLimits`)
After that, previously listed: streaming request/response bodies, signed forwarded-client
identity (so rate limiting works behind a proxy), CSRF/auth middleware, request-scoped
extensions, per-route middleware API.

## Last Update
2026-10-20 (track 11): the token-bucket limiter and the Host allow-list became reachable features —
`AetherApp::enable_rate_limit` / `enable_host_validation`, both applied after the head parses and
before any routing, upgrade or static-file work, with 429 + non-zero `Retry-After` on a connection
that stays open and a 400 whose body never echoes the refused host. `RequestContext::peer_addr()` is
the non-breaking shape (private field + accessor). Defaults are unchanged: neither runs unless asked.
Workspace **376 passed / 0 failed / 1 ignored** (31 wire tests in `http_e2e`), release build clean
with 0 warnings, no benchmark run. The PRODUCTION_READINESS status table was recounted mechanically
from the matrix (86/11/24/3/2) because its 78/12/30 snapshot had drifted.
2026-10-20 (track 12): PROB-0006 closed. The response status line now echoes the request version at
the two sites where the head parsed (main response + the WebSocket reprice 503) — interoperability,
not legality, since RFC 9110 §9.6 permitted the old always-`HTTP/1.1` — and `max_headers_count`
defaults to 100 field lines (hyper's ceiling) instead of 64. Interim/error responses emitted before
a head parses still claim 1.1, as does a WebSocket `101`. Newly recorded: PROB-0009 (handler errors
collapse to 400 with a contradictory `E5002` body). Registry: PROB-0004, PROB-0005, PROB-0008,
PROB-0009, PROP-0001 — all owner decisions. Perf campaign stays paused — no new benchmark campaigns,
resume only for a specific unresolved technical cause.)
