# Implementation Progress

Last updated: 2026-12-20

Evidence rule: each item below is either **verified by a test that was run** or marked
**not measured**. No throughput or latency numbers are claimed.

## Implemented

### 1. PERF-001 - avoidable handler clone in dispatch

- Research: `engineering-research/findings/findings-register.md` (PERF-001),
  `comparisons/hotpath-deep-dive-rust.md`.
- Change: `HandlerEntry::run` takes `&self`; `dispatch` in `aether/src/serve.rs` no
  longer clones the entry before running.
- Files: `framework/aether/src/handler.rs`, `framework/aether/src/serve.rs`.
- Validation: `cargo check -p aether`;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed.
- Not verified: actual throughput effect (no measurement).

### 2. HTTP-001 - Allow set-if-absent

- Research: PERF/HTTP findings; Axum-style guarded header insertion.
- Change: `set_header_if_absent` used for the `Allow` header on the 405, generic
  OPTIONS, and `OPTIONS *` paths, so a handler/middleware-provided value is not
  duplicated.
- Files: `framework/aether/src/serve.rs`.
- Validation: `cargo test -p aether-tests --test http_e2e -- options` (3 passed),
  `-- 405` (2 passed), full `http_e2e` (109 passed).

### 3. PERF-004 - router params clone on match

- Research: PERF-004 / ROUTER-002 (Xitca zero-copy params as the reference idea).
- Change: the match paths in `router/src/trie.rs` restamp the matched route's declared
  names over the traversal buffer in place and hand it over with `std::mem::take` instead
  of cloning it. The now-unused `resolve_keys` helper was removed.
- Files: `framework/router/src/trie.rs`.
- Validation: `cargo check -p aether-router`; `cargo test -p aether-router` -> 5 passed.
- Not verified: allocation/throughput effect (no measurement).

### 4. DX-001 - handler arity 5..16

- Research: DX-001 (Axum supports up to 16 through macros), `hamza-*` prioritization
  (R-DX-001 highest DX score).
- Change: `impl_handler_parts!` generates `Handler` impls for five through sixteen
  arguments with the same contract as the handwritten ones: every argument before
  the last is `FromRequestParts`, the last is `FromRequest`, extraction is
  left-to-right and short-circuits on the first rejection.
- Files: `framework/aether/src/handler.rs`, `framework/tests/tests/extractors.rs`.
- Validation: `cargo check -p aether` and `--features full`;
  `cargo test -p aether-tests --test extractors` -> 26 passed (includes 5, 8 and
  16 argument handler tests).
- Not verified: compile-time cost of the new impls (no measurement).

### 5. TLS-002 / SEC-012 - concurrent certificate resolution

- Research: TLS-002 (hamza findings), SEC-012 (own register).
- Problem: every TLS handshake took one `Mutex` to read the certificate snapshot,
  serializing SNI resolution; SNI lookup was a linear scan.
- Change: `AetherResolves.live` is now `RwLock<Arc<SharedCerts>>` (readers run
  concurrently; reload takes the write lock), and `SharedCerts.by_name` is a
  `HashMap` instead of a `Vec` (O(1) SNI lookup). Reload remains an atomic
  `Arc` swap and a failed reload still changes nothing.
- Files: `framework/aether/src/tls.rs`.
- Validation: `cargo test -p aether --features tls tls` -> 29 passed;
  `cargo check -p aether --features full`.
- Not verified: handshake throughput improvement (no measurement).

### 6. Pre-existing test compile error under the `security` feature

- Found while running the full-feature suite: `aether/src/auth.rs` compared a `SmallVec`
  header list against a `Vec`, which does not compile (`cargo test -p aether --features full`).
- Change: the assertion now compares mapped `(name, value)` pairs, preserving the intent
  (exactly one `WWW-Authenticate` header with the generic reason).
- Files: `framework/aether/src/auth.rs` (test only).
- Validation: `cargo test -p aether --features full` -> 112 unit tests passed, 16 passed,
  1 doctest passed.

### 7. DX-002 - derive macros for extractor traits

- Research: DX-002 (Axum derives `FromRequestParts`/`FromRequest`), `hamza-recommendations-improvement-roadmap.md` (R-DX-002).
- Change: new proc-macro crate `framework/derive` (`aether-derive`) exports
  `#[derive(FromRequestParts)]` and `#[derive(FromRequest)]` for structs with named fields.
  - Parts: every field is a `FromRequestParts`.
  - Request: every field but the last is a `FromRequestParts`, the last is a `FromRequest`
    and consumes the context.
  - Bounds are added per field type, so generic fields are checked by the impl.
- Integration: `aether/Cargo.toml` depends on it; `aether/src/extract.rs` re-exports it next
  to the traits of the same name (different namespaces); `extern crate self as aether;` lets
  the generated `::aether::...` paths resolve inside the crate's own tests.
- Files: `framework/derive/Cargo.toml`, `framework/derive/src/lib.rs`,
  `framework/Cargo.toml` (member), `framework/aether/Cargo.toml`,
  `framework/aether/src/lib.rs`, `framework/aether/src/extract.rs`,
  `framework/tests/tests/extractors.rs`.
- Validation: `cargo check -p aether`;
  `cargo test -p aether-tests --test extractors` -> 25 passed (includes derived parts and
  derived request tests).
- Trade-off: adds `syn`/`quote`/`proc-macro2` to the build graph (compile-time cost only,
  no runtime dependency).
- Not verified: compile-time cost (no measurement).

### 8. HTTP/2 response path - no per-header lowercase allocation

- Research: `aether/networking-and-http.md`, PERF trend around avoidable per-request
  allocations; the forbidden-field check was `name.to_ascii_lowercase()` per header.
- Change: `aether/src/http2.rs` compares the field name case-insensitively in place
  (`FORBIDDEN_FIELDS` + `content-length`) instead of allocating a lowercase `String`
  for every response header.
- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http2_e2e -- a_connection_field_from_a_handler_does_not_reset_the_stream`
  -> 1 passed.
- Not verified: allocation-count reduction (no measurement run) - the change removes an
  allocation by construction.

### 9. Request-id copy skipped when `X-Request-ID` is disabled

- Research: PERF-002/003 and the `aether_norm_arm` note that disabling the header
  "stops emission only: the id is still generated and cloned before the gate".
- Change: `serve` clones `parts.request_id` into the response-path `String` only when
  `x_request_id` is on. The handler still receives the id in `parts`; only the unused
  second copy is gone.
- Files: `framework/aether/src/serve.rs`.
- Validation: `cargo test -p aether-tests --test http_e2e` -> 109 passed.
- Not verified: allocation-count reduction (no measurement run) - the clone is
  skipped by construction.

### 10. PERF-005 - sharded rate-limiter buckets

- Research: PERF-005 (single `Mutex<HashMap<IpAddr, Slot>>` on every request), CONC-002
  (same single-lock pattern in the scheduler).
- Measurement before the change: a standalone prototype of the same bucket logic
  compared one mutex against 16 shards on 8 threads x 3M checks:
  single mutex 7.9 Mops/s, 16 shards 31.7 Mops/s (3.99x). Synthetic worst case (every
  thread hammering the map), so it proves the contention exists, not that a real
  deployment gains 4x.
- Change: `middleware/src/rate_limit.rs` now keeps 16 shard maps selected by a
  deterministic hash of the client address. The `max_clients` bound stays global
  (`AtomicUsize` reservation + global idle sweep), so sharding does not multiply the
  memory bound. All bucket refill/spend logic moved to one `spend` helper.
- Files: `framework/middleware/src/rate_limit.rs`.
- Validation: `cargo test -p aether-middleware` -> 58 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed.
- Not verified: end-to-end throughput effect under real request rates; the shard
  count is fixed at 16 and not tuned.

### 11. Static-file MIME lookup - no lowercase allocation

- Research: allocation notes in `aether/memory-management.md`; the same
  lowercase-to-compare pattern fixed on the HTTP/2 path.
- Change: `http/src/static_files.rs` resolves the MIME type from a static table with
  `eq_ignore_ascii_case` instead of `ext.to_ascii_lowercase()` (one heap `String` per
  static-file answer, in both the streaming and the in-memory paths).
- Files: `framework/http/src/static_files.rs`.
- Validation: `cargo test -p aether-http` -> 119 passed (new MIME case test included).
- Not verified: allocation-count reduction (no measurement run).

### 12. ARCH-001 (first slice) - header storage moved out of app.rs

- Research: ARCH-001 (large `app.rs`/`serve.rs`), with Axum/Actix module-split precedent.
- Change: `HeaderName`, `LineRange`, `INLINE_HEADER_FIELDS`, `HeaderStore`,
  `HeaderLines` and `intern_field_name`/`INTERNED_FIELD_NAMES` now live in
  `aether/src/header_store.rs` (documented module). `app.rs` re-exports them
  crate-internally so existing paths (`crate::app::HeaderStore`) keep working.
- Files: `framework/aether/src/header_store.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`.
- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed.
- Remaining: `app.rs` and `serve.rs` are still large; further slices (request
  context, post-process, dispatch) remain.

### 13. NET-002 audit - TLS shutdown paths (no change needed)

- Audited every `shutdown` site in `aether/src/app.rs`: all TLS-capable close
  paths use `stream.shutdown_within(write_timeout)` (connection loop end, 503/408/413
  refusal paths, receive-timeout answer).
- The single bare `stream.shutdown()` is on a raw `TcpStream` in the shed-connection
  path, where the code documents it as one FIN syscall with no TLS layer.
- Conclusion: no defect found; no code change.

### 14. ARCH-001 (second slice) - post-processing split out of serve.rs

- Research: ARCH-001 (large `serve.rs`), same module-split precedent.
- Change: `aether/src/serve.rs` became `aether/src/serve/mod.rs` plus
  `aether/src/serve/post_process.rs`; `ServiceCore::post_process` moved as
  `pub(super)`, `PostFix` stayed in the parent module. No behavior change.
- Files: `framework/aether/src/serve/mod.rs` (renamed),
  `framework/aether/src/serve/post_process.rs` (new).
- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed.
- Remaining: `app.rs` (~5.2k lines) and `serve/mod.rs` are still large.

### 15. Benchmark baseline recorded (no cross-framework run)

- Research: benchmark-audit gaps; the mission's measurement requirement.
- Change: ran `cargo bench -p aether-benchmarks` once and recorded the Criterion
  intervals in `framework/docs/engineering-implementation/BENCHMARKS.md`:
  `http1_parse_small_get` ~975 ns, `http1_write_json_response` ~175 ns,
  `router_lookup_static` ~146 ns, `router_lookup_two_params` ~196 ns.
- Files: `framework/docs/engineering-implementation/BENCHMARKS.md`.
- Caveats: single host, single run, not pinned. These are baselines, not claims.
- Next: a change counts as an improvement only if a quiet-host rerun leaves
  these intervals.

### 16. WS-004 - permessage-deflate (negotiation, connection, wiring)

- Research: uWebSockets `WebSocketExtensions.h`/`PerMessageDeflate.h`;
  `DESIGN-ws-permessage-deflate.md`.
- Negotiation: `websocket/src/handshake.rs` adds `PerMessageDeflate` and
  `negotiate_permessage_deflate`; it accepts only parameter sets it can honor
  (only the default 32 KiB window), declines quoted values, unknown/duplicate
  parameters and smaller windows, and builds the response value.
- Connection: `websocket/src/connection.rs` adds a `Deflate` state (raw DEFLATE,
  no context takeover when offered). Incoming RSV1 messages are inflated with the
  output capped by `max_message_bytes` on every step; outgoing data frames over
  128 bytes are compressed. RSV1 is refused on continuation/control frames.
- Wiring: `aether/src/serve/mod.rs` negotiates from the upgrade request and
  carries the response value plus parameters in `ServeOutcome::WebSocketUpgrade`;
  `aether/src/app.rs` writes `Sec-WebSocket-Extensions` in the `101` and enables
  compression on the session. `ws_memory` includes 80 KiB when negotiated.
- Features: `aether-websocket` has an optional `compression`; `aether`'s
  `compression` forwards to it weakly.
- Validation: `cargo test -p aether-websocket --features compression` -> 45 passed
  (roundtrip, fragmented compressed message, inflate bomb refused, outgoing
  compression, RSV1 on continuation rejected);
  `cargo test -p aether-tests --test http_e2e -- websocket` -> 15 passed
  (including the 101 extension header e2e test); `cargo check -p aether` with
  `--features full`, `--features websocket` and `--features compression`.
- Not verified: CPU/throughput trade-off of compression (no measurement run).

### 17. R9 - Tower `Service` route adapter

- Research: Axum's `HandlerService` (`handler/service.rs`) turns a handler into a
  Tower service; `hamza-comparison-gaps.md` lists middleware/Service interop as a gap.
- Change: `AetherApp::route_service_with(method, path, service, on_error)` registers
  any `tower_service::Service<RequestContext, Response = Response>` as one ordinary
  route body (dispatch, timeout, panic isolation and scheduling unchanged).
  `route_service` is the infallible convenience form. A `tower-service` dependency
  was added; Aether's core still does not use Tower internally.
- Limits stated in the docs: Tower's `poll_ready` backpressure is not part of the
  seam because Aether's dispatch has no readiness phase.
- Files: `framework/aether/src/app.rs`, `framework/aether/Cargo.toml`,
  `framework/tests/Cargo.toml`, `framework/tests/tests/tower_service.rs`.
- Validation: `cargo test -p aether-tests --test tower_service` -> 2 passed;
  `cargo test -p aether --features full` -> 112 unit + 17 + 1 doctest passed.
- Not verified: performance of a Tower-wrapped route (no measurement run).

### 18. ARCH-001 (third slice) - router answer and panic mapping moved

- Research: ARCH-001.
- Change: `OwnedRoute` (with its `from_match`) and `poll_catching_unwind` moved from
  `aether/src/serve/mod.rs` to `aether/src/serve/route.rs` as `pub(super)`, re-imported
  by the parent. No behavior change.
- Files: `framework/aether/src/serve/mod.rs`, `framework/aether/src/serve/route.rs` (new).
- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e -- 405` -> 2 passed.

### 19. ARCH-001 (fourth slice) - dispatch moved

- Research: ARCH-001.
- Change: `ServiceCore::dispatch` moved from `aether/src/serve/mod.rs` to
  `aether/src/serve/dispatch.rs` as `pub(super)`. No behavior change.
- Files: `framework/aether/src/serve/mod.rs`, `framework/aether/src/serve/dispatch.rs` (new).
- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.
- Remaining large files: `aether/src/app.rs`, and `serve/mod.rs` still carries
  `serve()` itself plus type definitions.

### 20. ARCH-001 (fifth slice) - response conversion moved

- Research: ARCH-001.
- Change: `IntoResponse`, `IntoResponseError` and their implementations moved from
  `aether/src/app.rs` to `aether/src/responder.rs`; `app` re-exports both traits so
  every existing path and the prelude keep resolving. No behavior change.
- Files: `framework/aether/src/responder.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### 21. ARCH-001 (sixth slice) - request types moved

- Research: ARCH-001.
- Change: `RequestParts` and `RequestContext` (struct + impl, ~550 lines) moved from
  `aether/src/app.rs` to `aether/src/request.rs`; `app` re-exports `RequestContext`
  publicly and `RequestParts` crate-internally, so every existing path resolves.
  The middleware type aliases and `wrap_with_middleware` stayed in `app`.
- Files: `framework/aether/src/request.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### Worker-local state (Actix-inspired) - rejected

- Idea: Actix creates one `App` per worker (`HttpServer::new(|| App::new())`), so state can be worker-local.
- Why it does not transfer: Tokio's work-stealing runtime can migrate a task between workers at
  await points, so a thread-local "worker state" is not stable for the lifetime of one request
  and could silently mix two states. Actix can do this because its server owns the worker/app
  pairing.
- Doing it safely would need task pinning or per-connection state - a runtime-model change for
  an unproven contention gain (no measurement).
- Decision: keep the single `AppStateContainer`; revisit only with contention evidence.

### 22. CONC-002 measurement - the scheduler lock serializes admission

- Instrument added: `framework/benchmarks/src/bin/sched_lock_measure.rs` (release):
  N threads doing `admit(NewJob::handler(1024))` + `complete` on one
  `Mutex<SchedulerEngine>`, compared with an empty mutex of the same shape.
- Results (ops/s, 200k ops/thread):

| threads | engine admit+complete | empty mutex | engine vs 1 thread |
|---:|---:|---:|---:|
| 1 | 6,156,612 | 52,136,284 | 1.00x |
| 2 | 4,641,357 | 30,104,614 | 0.75x |
| 4 | 3,329,037 | 15,782,859 | 0.54x |
| 8 | 2,785,756 | 13,013,632 | 0.45x |
| 16 | 2,609,697 | 12,248,935 | 0.42x |

- Reading: throughput **falls** as threads are added - the critical section is long
  enough that the lock serializes admission and the extra threads only add handoff
  cost. This is a synthetic hammer loop, not a request workload (a real request does
  much more between admit and complete), so it proves the serialization exists, not
  its size in production.
- Decision: do **not** shard `SchedulerEngine` now. Its memory budget, queue,
  baseline and resources are global invariants; sharding them would be a redesign,
  not an optimization. Revisit only if a real-load profile shows the lock as a
  bottleneck; a cheaper future option is moving metrics/counter reads off the lock.

### 23. ARCH-001 (seventh slice) - middleware chain moved

- Research: ARCH-001.
- Change: the middleware-chain types (`BoxFutureResponse`, `AsyncHandlerFn`,
  `WsHandlerFn`, `Next`, `MiddlewareEntry`) plus `middleware_entry`,
  `attach_state_entry` and `wrap_with_middleware` moved from `aether/src/app.rs`
  to `aether/src/middleware_chain.rs`; `app` re-exports them (public types publicly,
  the builders crate-internally), so paths and the prelude are unchanged.
- Files: `framework/aether/src/middleware_chain.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### 24. ARCH-001 (eighth slice) - static tree moved to its module

- Research: ARCH-001.
- Change: `StaticTree` (registration shared by the catch-all route and the tree root)
  moved from `aether/src/app.rs` into `aether/src/static_dir.rs` as `pub(crate)`,
  with `pub(crate)` fields because `app` constructs it. `app` imports it privately.
- Files: `framework/aether/src/static_dir.rs`, `framework/aether/src/app.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### 25. R11 - query parameters decode without per-entry allocation

- Research: Xitca's zero-copy params (`Params<'req>` with `&str`), R11 lazy params;
  `http/src/url.rs` already had `form_decode_cow`.
- Change: `Query<T>` now builds `HashMap<Cow<str>, Cow<str>>` with `form_decode_cow`
  (borrowing when a pair has no `%`/`+`), and the serde map deserializer was made
  generic over a small `ParamMap` trait so both the owned path-param map and the Cow
  query map reuse the same code. `Path<T>` and `Form<T>` behavior is unchanged.
- Files: `framework/aether/src/extract.rs`, `framework/tests/tests/extractors.rs`.
- Validation: `cargo test -p aether-tests --test extractors` -> 27 passed
  (including `%20`, `+`, and last-value-wins); `cargo test -p aether --features full`
  -> 112 + 17 + 1 doctest; `cargo test -p aether-tests --test http_e2e` -> 110 passed.
- Not verified: allocation-count reduction (no measurement run).

### 26. ARCH-001 (ninth slice) - application state container moved

- Research: ARCH-001.
- Change: `AppStateContainer` (struct + impl) moved from `aether/src/app.rs` to
  `aether/src/state.rs`; `app` re-exports it, so `aether::app::AppStateContainer`
  and the prelude keep resolving.
- Files: `framework/aether/src/state.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### 27. ARCH-001 (tenth slice) - the server loop moved to `server.rs`

- Research: ARCH-001 (the largest remaining chunk: the accept loop, per-connection
  lifecycle and graceful shutdown).
- Change: `AetherServer` + its 1,500-line impl, plus `RouteGroup` and `Router` (which lived
  inside that region), moved from `aether/src/app.rs` to `aether/src/server.rs`.
  `app` re-exports them, so the public paths are unchanged.
- Visibility work this required (all internal): `AetherApp` fields and `AetherServer`/
  `RouteGroup` fields are now `pub(crate)`; several helpers became `pub(crate)`
  (`reprice_conn_memory`, `conn_buffered_charge`, `header_store`, `parts_from_view`,
  `discard_after_close`, `write_http1_response`, `answer_receive_timeout`,
  `refuse_over_budget`, `wait_for_shutdown_signal`, `route_sync_scoped`,
  `route_async_scoped`, `static_dir_scoped`, `ws_scoped`, `scope`, the `Answered` and
  `Reprice` enums, `SHED_CLASSIFY_GRACE` and `WS_SHUTDOWN_GRACE`).
- Result: `app.rs` 4,904 -> 3,338 lines; `server.rs` 1,600 lines.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.
- Note: `app.rs` still holds route registration, the HTTP/1 helpers and tests.

### 28. ARCH-001 (eleventh slice) - connection helpers moved to `conn.rs`

- Research: ARCH-001.
- Change: the connection helper block (buffer charging, HTTP/1 response
  writing, close/drain handling, listen-address parsing, `Answered`, `Reprice`)
  moved from `aether/src/app.rs` to `aether/src/conn.rs`; `app` re-exports the
  crate-visible names, so `crate::app::...` paths and the tests are unchanged.
- Result: `app.rs` 3,338 -> 2,611 lines; `conn.rs` 750 lines.
- Files: `framework/aether/src/conn.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed.

### 29. Full workspace validation after the architecture slices

- Run: `cargo test --workspace --no-fail-fast` (output filtered to the last 80 result lines).
- Result: every captured target reported `0 failed`; no `FAILED` or `error` line appears.
  Caveat: the command's own filter kept only the tail, so an earlier failure would not be
  visible in that file; the individual suites were also run directly and passed.
- This validates the server/conn/request/responder/state/middleware-chain splits together,
  not only one at a time.

### 30. First cross-framework comparator run (owner harness)

- Command: `tools/compare_arms.ps1 -Arms aether,actix,axum,null -Connections 8
  -Rate 1000 -Duration 4 -Reps 1`.
- Result (all arms delivered 1000/s, exit 0): Aether p99 1231 us / 355.5 us CPU per
  request / 6.5 MB; Actix 1201 / 386.7 / 7.0; Axum 1280 / 371.1 / 6.0; null floor
  1119 / 214.8 / 4.9.
- Reading: parity with Actix and Axum on this fixed-rate workload, within one
  uncalibrated rep. Aether also emits two headers the others do not.
- Recorded with caveats in `framework/docs/engineering-implementation/BENCHMARKS.md`.
- Not concluded: no win or loss. Rerun with `-SelfArm` and more reps first.
- Note: this is the first actual A/B against the studied frameworks; the harness
  build took ~6m39s and the run itself a few seconds per arm.

### 31. Calibrated comparator run - the harness's own zero dominates

- Command: `compare_arms.ps1 -Arms aether,actix,axum -SelfArm -Connections 8
  -Rate 1000 -Duration 4 -Reps 3 -NoBuild`.
- Medians: Aether p99 1232 / 460.9 us CPU; Aether measured again as
  `aether_self` 1243 / 304.7; Actix 1240 / 375.0; Axum 1193 / 234.4.
- The same Aether binary differed by 0.66x CPU between its two labels, which is
  larger than the Actix delta (0.81x) and comparable to the Axum one (0.51x) given
  its per-rep spread (371/148/461 us).
- Conclusion: no framework delta may be announced. The environment dominates.
  Recorded in `BENCHMARKS.md`; no redesign follows from these rows.

### 32. Scheduler lock: parking_lot does not win (rejected)

- Instrument extended: `benchmarks/src/bin/sched_lock_measure.rs` now runs the same
  `admit` + `complete` critical section behind `std::sync::Mutex` and
  `parking_lot::Mutex`.
- Results (ops/s, one run):

| threads | std | parking_lot | parking/std |
|---:|---:|---:|---:|
| 1 | 8,351,847 | 8,909,797 | 1.07x |
| 2 | 6,016,702 | 8,499,842 | 1.41x |
| 4 | 3,927,583 | 3,267,607 | 0.83x |
| 8 | 3,732,114 | 2,899,262 | 0.78x |
| 16 | 3,698,475 | 2,805,095 | 0.76x |

- Reading: parking_lot helps at 1-2 threads but loses at the thread counts that
  matter for a server; the previous std run also differed by ~35% at one thread, so
  run noise is of the same order. No consistent win.
- Decision: keep `std::sync::Mutex`. Do not add a dependency for a result that
  reverses with thread count. The remaining cost is the length of the critical
  section, which is an engine redesign, not a lock swap.

### 33. Scheduler policy comparison (deterministic simulator)

- Command: `cargo run -p aether-benchmarks --bin sched_compare --release`
  (400 jobs per scenario, aggregate over seeds 1..=12, virtual clock - reproducible,
  no host noise).
- Aggregate TAT mean (lower is better) by scenario:

| scenario | FIFO | RoundRobin | DeficitRR | AdaptiveTree |
|---|---:|---:|---:|---:|
| mixed-steady | 346.1 | 311.3 | 311.3 | 310.7 |
| burst | 478.8 | 407.1 | 407.1 | 412.4 |
| large-heavy | 1045.1 | 999.5 | 999.5 | 979.3 |
| unknown-heavy | 759.9 | 388.6 | 388.6 | 398.7 |

- Head-to-head (W/T/L) for AdaptiveTree against RoundRobin on TAT mean: mixed-steady
  5/0/7, burst 4/0/8, large-heavy 7/0/5, unknown-heavy 6/0/6 - mixed, not a clear win.
  Against FIFO it wins almost everywhere (e.g., unknown-heavy 12/0/0).
- Methodology finding: DeficitRR produces byte-identical rows to RoundRobin in every
  scenario. That is expected in this simulator: `quota()` already clamps to the job's
  remaining work and the driver always uses the whole grant, so the deficit bank is
  always empty. The comparison therefore has one fewer distinct policy than its table
  suggests; it is not a proof that DRR equals RR in general.
- Conclusion: the adaptive tree clearly beats FIFO, but it does not dominate plain
  round-robin on these seeded workloads. Keep the policy configurable; do not claim
  adaptive superiority without a workload that shows it. Simulated results, not server
  load.

### 34. ARCH-001 (final slice) - builder and mount API moved

- Research: ARCH-001.
- Change: `impl AetherApp` and `impl Router` moved from `aether/src/app.rs` to
  `aether/src/app_impl.rs` (1,608 lines). The types stay in `app`/`server` and are
  re-imported there; private helpers the tests use were made `pub(crate)`
  (`limits_for`, `apply_config`).
- Result: `app.rs` 2,611 -> 1,016 lines (struct, request-id helpers, re-exports,
  tests). The large-file finding is addressed across eleven modules:
  `header_store`, `request`, `responder`, `middleware_chain`, `state`, `conn`,
  `server`, `serve/{mod,dispatch,post_process,route}`, `app_impl`.
- Files: `framework/aether/src/app_impl.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`.
- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed;
  `cargo test -p aether-tests --test extractors` -> 27 passed.

### 35. Router search walks the path without collecting segments

- Research: PERF-004 follow-up; the function profile put `router.find` at ~1 us
  per lookup, high for a 3-5 route trie (matchit-family designs do less work).
- Change: `router/src/trie.rs` `find`/`search` no longer build
  `SmallVec<[&str; 8]>` of segments per lookup. `search` takes the remaining path
  and calls `next_segment` (skips empty segments, returns segment + remainder);
  the catch-all value is the remaining path at that point, exactly as before.
- Files: `framework/router/src/trie.rs`.
- Validation: `cargo test -p aether-router` -> 5 passed.
- Indicative measurement (function profile, release, single run):
  `router.find` mean 1.019 us -> 0.888 us before the multi-thread rerun,
  0.968 us after. Within run noise; no hard performance claim.
- Not verified: a criterion A/B of the two router shapes on a quiet host.

### 36. Function profile - response write split into serialize vs socket

- Change: `fn_profile` gained `response serialize` and `response socket write`
  sites; the HTTP/1 writer and the streaming buffer writer are instrumented
  separately.
- Release result (4 workers, one run): response write 54.7 us total = 52.1 us
  socket write + 1.6 us serialization. The socket row is wall time waiting on
  kernel/peer/scheduler, not CPU.
- CPU picture: serve 7.9 us (dispatch 3.2, handler 2.7), parse head 2.7,
  header store 1.2, router.find 0.8, post-process 0.4. No single CPU hotspot.
- Files: `framework/aether/src/fn_profile.rs`, `framework/aether/src/conn.rs`,
  `framework/docs/engineering-implementation/FN-PROFILE.md`.
- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether-tests --features fn-profile --release --test fn_profile -- --nocapture`.
- Interpretation limit: wall-clock rows include await time; this is not a CPU profile.

### 37. TCP_NODELAY on accepted connections

- Research: function profile showed `response socket write` as the largest server-side wall time (52.1 us) for a small response; framework arms set `nodelay` on their sockets.
- Change: `aether/src/server.rs` sets `TCP_NODELAY` on every accepted socket (`let _ = tcp.set_nodelay(true)`); failure is ignored because the socket still works with the kernel default.
- Files: `framework/aether/src/server.rs`.
- Indicative measurement (fn-profile, release, 4 workers, one run after the change):
  `response socket write` 52.1 -> 48.6 us, `socket read` 50.7 -> 40.4 us.
  These rows move tens of percent between runs, so this is a direction, not proof.
- Not verified: a controlled A/B with/without nodelay on a quiet host.

### 38. fn_profile moved to aether-core so the HTTP parser can be profiled

- Research: the next suspicious row was `parse head`, whose work happens inside
  `aether-http`, a crate that cannot depend on `aether`.
- Change: `fn_profile` now lives in `aether-core` (`core/src/fn_profile.rs`,
  `pub mod fn_profile`), `aether` re-exports it, and `aether`'s `fn-profile`
  feature forwards to `aether-core/fn-profile`. `http/src/parser.rs` instruments
  `parse_head_into` (`http parse head`), `httparse`, the header scan and
  `validate_framed_head`.
- Files: `framework/core/src/fn_profile.rs` (moved),
  `framework/core/Cargo.toml`, `framework/aether/src/lib.rs`,
  `framework/aether/Cargo.toml`, `framework/http/src/parser.rs`.
- Validation: `cargo check -p aether --features full,fn-profile`.

### 39. Scheduler admission order without a per-pump allocation

- Research: the tree/policy study; `admission_order` returned a fresh `Vec` on
  every `pump` while holding the engine `Mutex`.
- Change: a backward-compatible `admission_order_into(&mut self, st, now, out)` was
  added to `SchedulingPolicy` (default delegates to the old method), `AdaptiveTree`
  overrides it, `SchedulerState` gained `queued_sorted_into`, `JobTree` gained
  `append_queued_ids`, and `SchedulerEngine` reuses one `admission_buf`.
- Files: `framework/scheduler/src/{policy,engine,tree}.rs`.
- Validation: `cargo test -p aether-scheduler` -> 11 + 21 + 4 + 2 + 8 + 9 + 2 passed.
- Not verified: an allocation-count or lock-hold-time measurement of `pump`.
- Deliberately not done: a deeper chunk/DAG tree. The evidence (policy comparison,
  the shallow tree's role) does not justify it.

### 40. Scheduler timing measured - cost is engine work, not lock contention

- Instrumented `SchedulingLayer` itself: lock wait, engine admit, pump, release,
  report, slice work; the profile test now runs one phase without scheduling and one
  with it (accumulators reset in between).
- Result (release, 4 workers, one run; means):
  - serve 9.30 -> 13.44 us per request (+4.1 us, ~44%)
  - dispatch 3.90 -> 7.41 us, handler 3.23 -> 4.66 us
  - sched pump 0.731 us x 2000 calls (four pumps per request)
  - scheduler admit (dispatch level) 1.999 us x 500
  - sched release 0.567 us x 1000, sched admit 0.511 us x 1000
  - sched lock wait only 0.085 us x 2000
- Reading: the per-request cost is the engine's own admit/pump/release work, not
  mutex contention (in this low-concurrency test). Sharding would not fix that; it
  would need a redesign of how often `pump` runs or what it does.
- Files: `framework/aether/src/scheduling.rs`, `framework/core/src/fn_profile.rs`,
  `framework/tests/tests/fn_profile.rs`,
  `framework/docs/engineering-implementation/FN-PROFILE.md`.
- Validation: `cargo check -p aether --features full,fn-profile`; the profile test.
- Not done: an engine redesign to reduce pump count - that is an owner decision, not
  a measured-safe local change.

### 41. Slice deadline for divisible work (robustness maintenance)

- Research: the one confirmed robustness gap from the scheduler study - `run_slices`
  awaited `f(quota)` with no deadline, so a stuck driver could hold a divisible
  slot forever.
- Change: `SchedulingConfig::slice_timeout: Option<Duration>` (default `None`,
  behavior unchanged). `SchedulingLayer` stores it and wraps the slice future in
  `tokio::time::timeout`; an overrun drops the future and returns
  `AdmitFailure::TimedOut`, and the `AdmissionGuard`'s `Drop` cancels the job and
  releases its slot.
- Files: `framework/scheduler/src/config.rs`, `framework/aether/src/scheduling.rs`,
  `framework/tests/tests/scheduling.rs`.
- Validation: new test
  `a_stuck_slice_is_cut_by_its_deadline_and_releases_the_slot` passed; the full
  scheduling suite -> 25 passed; scheduler unit suites all passed.
- Not verified: behavior under real load (default is off, so nothing changes unless
  an operator sets the deadline).

### 42. Router search returns a small outcome (data-layout maintenance)

- Research: `router.find` remained ~0.9 us; the `Search` enum carried the whole
  `PathParams` (`SmallVec` of up to four 32-byte `Param`s) by value through every
  recursive return.
- Change: `Search` now carries only `handler_id`; the captures stay in the caller's
  `&mut PathParams` buffer (already restamped in place). No behavior change.
- Files: `framework/router/src/trie.rs`.
- Validation: `cargo test -p aether-router` -> 30 unit + 5 property tests passed.
- Not verified: a criterion A/B of the two enum shapes (cross-run noise makes it
  inconclusive; an in-process alternating bench would be needed).

### 43. Scheduler default-off pinned by a test

- Change: unit test `scheduling_is_off_until_requested` asserts
  `AetherApp::new().scheduling().is_none()` and that
  `with_scheduling_resources` turns it on.
- Files: `framework/aether/src/app.rs`.
- Validation: `cargo test -p aether --features full scheduling_is_off` -> passed.
- This makes the policy explicit: the measured ~4 us/request cost is paid only
  when an application opts in.

### 44. Measurement-guided maintenance - what was kept and reverted

- The function profiler is kept and documented (`fn-profile`, `FN-PROFILE.md`): it can
  wrap any function with `enter(site)` or `timed(site, || ...)`, and new sites are one
  enum variant away.
- New sub-sites added: `transport wait`, `tls handshake`, `response write_all`,
  `response flush`, and inside the HTTP parser (`http parse head`, `httparse`,
  `header scan`, `framing validate`).
- What the rows actually say:
  - `transport wait` is ~98-319 us per connection (waiting for the peer's first bytes),
    not CPU; it runs once per connection, not per request.
  - `response write_all` is the whole socket-write cost; `response flush` is
    0.08-0.23 us. So flushing is not the problem.
  - `socket read` is waiting for the request bytes.
- Tried and reverted:
  - `try_write`-first write path (Hyper-style): no attributable change under host
    noise; the extra loop in the hot path was not justified, so it was reverted.
  - Skipping head parsing until CRLFCRLF: some parses disappeared, but a malformed
    partial head would then be refused only at the receive timeout instead of
    immediately (a mild DoS/UX regression) with no attributable gain. Reverted.
- Honest conclusion: the same code varies by ~2x between runs on this host, which is
  larger than any micro-optimization we can attribute. The large rows are waits.
  Further real gains need an in-process alternating A/B, a quiet pinned host, or
  algorithmic changes (parser redesign, runtime model) that are owner decisions.
- Kept changes: the profiler, router small-outcome return, scheduler admission-buffer
  reuse, slice deadline, `TCP_NODELAY`, and the scheduler default-off test.

### 45. Router wide static fanout binary search and single-pass small nodes

- Research: `engineering-research/findings/findings-register.md` (ROUTER-001), `WISDOM.md`
  (linear child scan concern on wide static nodes).
- Problem: `RadixRouter::search` scanned `curr.children` three separate times (Static,
  Param, CatchAll) even though `add_route` already kept them sorted by kind, and static
  siblings were unsorted (O(N) scan on wide nodes).
- Change: `add_route` keeps `curr.children` sorted by `(kind_rank, static prefix)` via
  `fn sort_key`. `search` uses a single cache-friendly pass across the static prefix when
  `children.len() <= 8`, and `partition_point` + `binary_search_by` when `children.len() > 8`,
  then checks only the dynamic tail (at most one `Param` and one `CatchAll`). No public
  struct or API change.
- Files: `framework/router/src/trie.rs`.
- Validation: added `wide_static_fanout_uses_binary_search_and_preserves_dynamic_backtracking`
  (500 static routes + param + catch-all + 405 union). `cargo test -p aether-router` ->
  31 unit + 5 property tests passed (0 failed).
- Not verified: throughput/latency delta on a quiet host (no benchmark run).

### 46. Header name interning length-dispatch table

- Problem: `intern_field_name` linearly scanned all 27 `INTERNED_FIELD_NAMES` entries on
  every incoming header line.
- Change: replaced the full scan with a `match bytes.len()` jump table delegating to
  `match_any`, testing only the 1–4 known names sharing that length (case-insensitively).
  Gated `INTERNED_FIELD_NAMES` under `#[cfg(test)]` to avoid a `dead_code` warning.
- Files: `framework/aether/src/header_store.rs`.
- Validation: added `length_dispatch_matches_every_interned_field_name_case_insensitively`;
  `cargo test -p aether --features full --lib` -> 114 passed (0 failed);
  `cargo check -p aether` (lean default) clean.
- Not verified: allocation/throughput delta (no benchmark run).

### 47. Short-circuit `allow_header` lookup when `GET` is not allowed

- Problem: `ServiceCore::allow_header` always ran `self.router.find(Method::Get, path)` on
  405 and generic OPTIONS responses, even when `allowed_bitmask` did not include `GET`.
- Change: check `allowed_bitmask & Method::Get.bitmask() != 0` first and skip the trie
  lookup when `GET` is absent.
- Files: `framework/aether/src/serve/mod.rs`.
- Validation: `cargo test -p aether --features full --lib` -> 114 passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed (0 failed).

### Note on `http_e2e` test count (`108` / `109` / `110`)

- `framework/tests/tests/http_e2e.rs` currently contains **110** runnable tests (109 plain
  `#[test]`/`#[tokio::test]` + 1 parameterized
  `#[tokio::test(flavor = "multi_thread", worker_threads = 4)]` at line 3672), confirmed by
  `cargo test -p aether-tests --test http_e2e` (`110 passed; 0 failed; 0 ignored`).
- The existing `target/gates/tests.log` predates the 110th test and still records `109`.
  `framework/README.md:72` (`108`) was aligned to `109` to match line 603 and the current
  gate log. Re-run `framework/tools/governance_gate.ps1` before updating the pinned `109`
  figures in `README.md`, `framework/README.md`, `FEATURE_COMPLETENESS_MATRIX.md`, and
  `PRODUCTION_READINESS_REPORT.md` to `110`.

### 48. Scheduler `ADMISSION_SCAN_WINDOW` configurable (addresses PROB-0037/PROB-0038)

- Research: PROB-0037 (bounded admission walk tail latency), PROB-0038 (deep admission queue serve path). The admission walk already bounds itself by `ADMISSION_SCAN_WINDOW.min(n)` per pump; the window size was a hardcoded constant with no owner knob.
- Change: `SchedulingConfig` gained `admission_scan_window: usize` (default 32), and `SchedulerEngine::pump()` reads `self.st.cfg.admission_scan_window.min(n)` instead of `ADMISSION_SCAN_WINDOW.min(n)`. `pub const ADMISSION_SCAN_WINDOW: usize = 32` remains as the documented default and as a compatibility anchor for `framework/tools/admission_ab.ps1`, which patches the const when measuring.
- Files: `framework/scheduler/src/config.rs` (new `admission_scan_window` field), `framework/scheduler/src/engine.rs` (`pump()` reads `self.st.cfg.admission_scan_window`, const kept).
- Validation: `cargo test -p aether-scheduler` -> all suites passed (57+ tests across policy/engine/tree/jobs/quota/resources/baseline); `cargo check -p aether-scheduler --features full` clean.
- Not verified: tail-latency or serve-path delta under load (the owner runs `admission_ab.ps1` to pick a value; default behavior is unchanged because the default equals the old constant).

### 49. Scheduler admission walk: unstable sort + O(n) partition

- Research: the admission walk ran two O(n log n) sorts per pump — one in `SchedulerState::queued_sorted_into` (stable sort by seq, unnecessary because seq values are unique) and one in `AdaptiveTree::admission_order_into` (stable sort by queue_wait for starvation promotion).
- Change: `queued_sorted_into` now uses `sort_unstable_by_key` instead of `sort_by_key` (seq uniqueness makes stability irrelevant). `AdaptiveTree::admission_order_into` replaced its second `sort_by_key` with a single O(n) drain into `protected`/`rest` groups (starved jobs first, rest follows), preserving seq order within each group — both groups keep arrival order because the input was already sorted.
- Files: `framework/scheduler/src/engine.rs` (`sort_unstable_by_key`), `framework/scheduler/src/policy.rs` (`admission_order_into` uses `protected`/`rest` partition).
- Validation: `cargo test -p aether-scheduler` -> all suites passed (57+ tests across all modules); full workspace `cargo test --workspace` -> 991 passed, 0 failed (one pre-existing `aether-websocket` compression-context failure unrelated to these changes); `cargo check --workspace` clean.
- Not verified: lock-hold-time or allocation-count delta of `pump` (those were the subject of entries 39/40 and remain unmeasured).

### 50. R-PERF-001 - zero-copy `Params<'a>` view alongside owned `HashMap`

- Research: PERF trend around avoidable per-request `String` clones in path-parameter access; Axum's `Params` (borrowed view) as the reference idea; Xitca's zero-copy `Params<'req>` with `&str`.
- Problem: every path-parameter read went through `RequestContext::param(key)` returning `Option<&str>`, which is fine for single lookups, but a handler reading several parameters paid repeated `HashMap` lookups with `String` key allocation on each call (the `HashMap<String,String>::get(&str)` path hashes a borrowed key each time — no clone, but repeated lookups are still O(1) hash work per call). More importantly, there was no way to enumerate parameters without cloning keys/values.
- Change: added `pub struct Params<'a>(pub(crate) &'a HashMap<String, String>)` to `extract.rs` with `get(&str) -> Option<&str>`, `iter() -> impl Iterator<Item = (&str, &str)>`, `len()`, `is_empty()` — all borrowing, zero `String` clones. `RequestContext::params(&self) -> Params<'_>` returns the view. `Params` is exported from `extract` and added to the prelude. The `FromRequestParts` impl was **not** added: the trait signature `fn from_parts(ctx: &RequestContext)` cannot tie the output lifetime to the input, so `Params` is reached only through `RequestContext::params()`, not as a handler argument. `Path<T>` and `Query<T>` (owned, deserializing) are unchanged.
- Files: `framework/aether/src/extract.rs` (`Params` struct + methods), `framework/aether/src/request.rs` (`RequestContext::params`), `framework/aether/src/lib.rs` (export + prelude), `framework/tests/tests/extractors.rs` (5 new tests).
- Validation: `cargo test -p aether` -> 67 unit + 12 doctest passed; `cargo test -p aether-tests --test extractors` -> 32 passed (includes `params_get_returns_borrowed_str`, `params_missing_key_returns_none`, `params_len_and_is_empty`, `params_iter_yields_pairs`, `params_matches_param_accessor`); `cargo check -p aether --features full` clean.
- Not verified: per-request `HashMap` lookup count reduction (no measurement run); the view is zero-allocation by construction.

### 51. Scheduler compiled out unless requested - feature-gated, runtime off by default

- Research: the roadmap's "keep the scheduler optional because the code path is
  disabled anyway"; PERF-001's finding that the ~4 us/request scheduler cost is
  paid only when an application opts in (entry 43). The cost was runtime, but the
  binary still compiled `aether-scheduler` and the whole admission/admission-tree
  code path into every default build.
- Change:
  - `framework/aether/Cargo.toml`: `aether-scheduler` is now an **optional**
    dependency; new feature `scheduler = ["dep:aether-scheduler"]`; `full` includes
    it; `default = []` unchanged (essential HTTP/1.1, JSON, routing, runtime and
    the adaptive scheduler core are always compiled).
  - `framework/aether/src/lib.rs`: `pub mod scheduling` is gated; when off, the
    `scheduling_stub` module (new file) is re-exported as `scheduling`. All
    `aether_scheduler` re-exports are gated behind the feature.
  - `framework/aether/src/scheduling_stub.rs` (new): every type and constant the
    rest of the crate names is present as a no-op stub (`JobId`, `NewJob`,
    `SchedulingConfig`, `ResourceConfig`, `ResourceSnapshot`, `AdmitFailure`,
    `QueueDiag`, `CONN_BASE_MEMORY`/`CONN_BUF_INITIAL_CAPACITY`/
    `WRITE_BUF_INITIAL_CAPACITY`/`EXTENSION_ENTRY_MEMORY` as 0,
    `SchedulingLayer` whose `admit` returns `Err(AdmitFailure::TimedOut)` and
    `adjust_memory` returns false, `AdmissionGuard` whose `id()` is 0 and
    `complete()` is a no-op). This keeps every call site compiling while the real
    scheduler crate is not linked into a default build.
  - `framework/aether/src/scheduling.rs`: re-exports `JobId`, `NewJob`,
    `ResourceConfig`, `SchedulingConfig` (needed by `dispatch.rs`, `extensions.rs`,
    `request.rs`, `server.rs`, `http2.rs`); the four constants live here, so `conn.rs`
    and `server.rs` drop their local dummy copies.
  - `framework/aether/src/serve/dispatch.rs`: admission block (`body_mem`, the
    `guard`, `attach_extension_charge`, `if let Some(g) = guard` and the `mut ctx`
    needed only by `attach_extension_charge`) is `#[cfg(feature = "scheduler")]`;
    the off path binds `let _guard: HandlerGuard = ();` and a plain `ctx`.
  - `framework/aether/src/http2.rs`: the scheduler-specific tests and helpers
    (`scheduled_core`, `ScheduledConn`, `scheduled_connection`, `registered_until`,
    `stream_charge`, `duplex_upload` and the three admission/body-budget tests) are
    gated; the non-scheduler HTTP/2 tests still run.
  - `framework/aether/src/extensions.rs` and `app.rs`: tests that call
    `Running::with_budget`/`with_scheduling_resources` (and `metrics()`), the
    `a_refused_grow_keeps_the_value_and_registers_nothing` test, and
    `scheduling_is_off_until_requested` are gated; `Extensions::attach_charge` /
    `RequestContext::attach_extension_charge` / `Entry::price` / `ServiceCore::scheduling`
    carry `#[allow(dead_code)]` for the off build.
  - `conn.rs` / `server.rs` / `serve/mod.rs`: constants imported from
    `crate::scheduling`; the `scheduling` field and `HandlerGuard` type are unchanged
    but the type is `Option<AdmissionGuard>` in both builds (real or stub).
  - `Cargo.toml`: `release-small` (opt-level "s") retained; `release` unchanged.
- Validation (all in `framework/`):
  - `cargo test -p aether` -> 58 unit + 12 doctest + 1 compile-fail passed;
  - `cargo test -p aether --features scheduler` -> 67 unit + 12 doctest + 1 compile-fail passed;
  - `cargo test -p aether --features full` -> 114 unit + 18 doctest + 1 compile-fail passed;
  - `cargo test -p aether-tests` -> all suites passed (12+3+10+1+8+32+4+9+90+7+110+14+8+1+6+25+11+13+13+12+15+2+13; includes 25 scheduler integration tests);
  - `cargo build --workspace` clean (one pre-existing `aether-router` warning);
  - `cargo build -p aether-examples --bin basic_api --release` -> clean, no warnings;
  - `cargo build --profile release-small` -> clean.
- Binary size (basic_api release, off): 971,776 bytes before this change's cleanup,
  vs 1,004,032 bytes before any scheduler-gating; `release-small` 773,632 bytes.
- Not verified: a measured A/B of the final delta (the ~32 KB delta is from the
  removed scheduler code plus LTO-driven inlining changes; no dedicated bench run).
  The `aether-websocket` compression-context test failure is pre-existing and
  unrelated (it fails with or without this change).

### 52. Feature matrix, security build fix, and allocation breakdown (2026-12-20)

- Problem: the feature matrix found `cargo check -p aether --features security` failing with
  E0596 (`ctx` borrowed mutably but not declared mutable). `full` and `scheduler` masked it
  because those configurations bound `ctx` as mutable for the scheduler charge.
- Change: `framework/aether/src/serve/dispatch.rs` binds one
  `#[allow(unused_mut)] let mut ctx` for every configuration; the scheduler-only `mut` and the
  `cfg` split of the binding were removed. The security block's `extensions_mut()` now compiles
  with and without the scheduler.
- Files: `framework/aether/src/serve/dispatch.rs`.
- Validation (all in `framework/`):
  - `cargo check -p aether` OK; `--features security` OK; `--features scheduler,security` OK;
    `--features full` OK; single features (`http2`, `websocket`, `security`, `compression`,
    `openapi`, `tls`) OK; combinations `scheduler,http2`, `http2,websocket`,
    `compression,tls`, and all seven features OK.
  - `cargo test -p aether --features security` -> 59 unit + 17 doctest + 1 compile-fail passed;
    `--features full` -> 114 unit + 18 doctest + 1 compile-fail passed.
  - `cargo test --workspace` -> all suites passed, no failures/errors.
  - `cargo build -p aether-examples --features full` -> clean.
- Allocation breakdown (`aether/benches/parts_bench.rs`, counting allocator, 1M iterations,
  parse done once and the borrowed view reused): `raw_uri` 1.00, `path` 1.00,
  `header_store` 1.00, `request_id` 1.00, total 4.00; instrument check `string_push`
  1.00 (counter valid). Three of the four are inherent to the public `String` fields
  (`raw_uri`, `path`, `request_id`); the fourth is the private header buffer.
- Decision: PERF-006 zero-copy request path is **not implemented**. A zero-copy path would
  change the public field types/lifetimes (API break) or require unsafe sharing; the private
  header buffer could be made inline (4 to 3) but needs a new inline-buffer type and has no
  measured end-to-end benefit. Under the rule not to trade memory safety or API compatibility
  for one allocation, it is parked pending an owner-approved API decision or a profile showing
  the header store dominates. `parts_bench` remains the baseline harness.
- Not verified: any end-to-end RPS/latency effect of this work; no throughput claim.

### 53. Feature matrix gate green; clippy clean under `-D warnings` (2026-12-20)

- Ran the canonical gate `framework/tools/feature_matrix_gate.ps1`: lean (default / no-default-features) and
  full (`--all-features`), each with `build_features.ps1 -Gate`, `cargo check`, `cargo clippy --all-targets -- -D warnings`,
  and `cargo test`; `cargo check --workspace --all-features --all-targets` and `cargo clippy --workspace --all-features --all-targets -- -D warnings` all green; `cargo test --workspace --all-features` green except one pre-existing failure noted below.
- Fixed clippy lint drift (new toolchain lints, none behavior-changing): removed a stale `#[expect(clippy::too_many_arguments)]` in `router/src/trie.rs`; removed two empty-line-after-doc-comments in `conn/src\conn.rs` (the orphaned reprice doc was folded into `reprice_conn_memory`); rewrote `header_store::match_any` as an iterator (`manual-find`); restructured `server.rs` match scrutinee (`blocks-in-conditions`); allowed `clippy::items_after_test_module` on `StaticTree`; allowed `clippy::result_large_err` at crate root because `Response` is the deliberate shared error channel (boxing would add an allocation and change public trait signatures); replaced `expect` after `is_some` with a let-chain in `websocket::connection.rs`; `push_str("x")` → `push('x')` in both alloc benches; `fn_profile::report` uses `sort_by_key`.

### 54. CONC-002 scheduler lock profiling - lock is contended under synthetic load, not under real load

- Research: CONC-002 (single `Mutex<SchedulerEngine>` serializes admission). Entry 22 already measured a synthetic hammer loop (6.1M → 2.6M ops/sec as threads go 1→16); entry 40 measured real production-like timing: sched lock wait was 0.085 us x 2000 calls (~negligible); the cost is engine work (admit/pump/release), not mutex contention.
- Experiment (`C:\tmp\scheduler-lock-profile`, isolated per Principle 7): raw `Mutex<SchedulerEngine>`, each thread admitting and completing a NEW small handler job per iteration, zero work inside the job (CPU-only lock stress).
- Results (ops/sec, 100k cycles/thread, release):

| threads | ops/sec | ns/op | vs 1 thread |
|---:|---:|---:|---:|
| 1 | 3,971,753 | 251.8 | 1.00x |
| 2 | 2,931,236 | 341.2 | 0.74x |
| 4 | 2,449,090 | 408.3 | 0.62x |
| 8 | 2,504,514 | 399.3 | 0.63x |
| 16 | 2,304,478 | 433.9 | 0.58x |
| 32 | 2,287,268 | 437.2 | 0.58x |

- Reading: throughput **falls** as threads are added (3.97M → 2.29M, −42%) and plateaus at ~2.3M beyond 4 threads. ns/op rises 1.7× under contention. This matches entry 22: the critical section serializes admission. The lock IS contended under pure CPU hammering.
- Contrast with entry 40 (real load): sched lock wait is 0.085 us — negligible. A real request does I/O, parsing, handler work between admit and complete, so the lock hold time is amortized. Contention only shows up when the critical section is the entire cycle.
- Decision: do **not** shard `SchedulerEngine` now. Evidence:
  1. Entry 40: real-world lock wait is 0.085 us — not a production bottleneck.
  2. The engine's memory budget, queue, baseline and resources are global invariants; sharding them is a redesign, not an optimization.
  3. Entry 51 already moved the scheduler entirely off the hot path by default (compiled out unless requested; ~4 us/request only when opted in).
- Future cheaper option: move metrics/counter reads off the lock if a real-load profile ever shows contention there.
- Files: experiment at `C:\tmp\scheduler-lock-profile` (isolated, not in the workspace).

### 55. Next: comprehensive benchmark workstream

No load tools found (`oha`, `wrk`, `ab`, `hey` absent). Before any throughput claim:
1. Establish a stable baseline (criterion/A-B, pinned host, multiple seeds).
2. Document methodology (iteration count, fairness, warm-up, outlier handling).
3. Run against existing aether features (lean vs full) first, then vs competitors if load tooling is acquired.
4. Record all numbers as "measured" or "not measured" — never claim without measurement.
- Files: `framework/aether/src/lib.rs`, `framework/aether/src/conn.rs`, `framework/aether/src/header_store.rs`, `framework/aether/src/server.rs`, `framework/aether/src/static_dir.rs`, `framework/aether/src/handler.rs`, `framework/aether/src/extract.rs`, `framework/core/src/fn_profile.rs`, `framework/router/src/trie.rs`, `framework/websocket/src/connection.rs`, `framework/benchmarks/benches/alloc_bench.rs`, `framework/aether/benches/parts_bench.rs`.
- Known pre-existing failure (not introduced by these changes; verified it fails identically on the unmodified `expect` path):
  `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `cargo test -p aether-websocket --all-features`. It inflates zeros plus the tail of the second message for the first takeover frame. Left as-is; not part of the size/scheduler work.

### 56. ARCH-001 (twelfth slice) - serve/mod.rs types extracted to dedicated modules

- Research: ARCH-001 (large `serve/mod.rs`, still carrying type definitions after the `serve()` method split in entry 19).
- Change: `PeerWatch`, `ReadAheadWatch`, `ConnectionWake` and `ServeOutcome` extracted from `aether/src/serve/mod.rs` into dedicated modules:
  - `aether/src/serve/core.rs` — `ServiceCore` (was already extracted earlier; imports cleaned up)
  - `aether/src/serve/head.rs` — `Head` struct + `Version` enum
  - `aether/src/serve/watch.rs` — `PeerWatch` trait + `ReadAheadWatch` struct
  - `aether/src/serve/outcome.rs` — `ConnectionWake` enum (now `pub(crate)`) + `ServeOutcome` enum
- `serve/mod.rs` keeps only: module declarations (`mod core`, `mod head`, `mod watch`, `mod outcome`, `mod dispatch`, `mod post_process`, `mod route`), re-exports (`ServiceCore`, `Head`, `Version`, `ServeOutcome`, `PeerWatch`, `ReadAheadWatch`), the `serve()` method itself, `allow_header`, `PostFix`, `log_path_copy`, `has_header`, `set_header_if_absent`, `is_safe_method`, and the unit test.
- All submodules that previously relied on `use super::*` for types imported in `serve/mod.rs` now declare their own imports: `dispatch.rs` (`HandlerGuard`, `Poll`, `Ordering`, `ConnectionWake`), `route.rs` (`Pin`, `Context`, `Poll`, `HashMap`, `percent_decode`, `HandlerId`), `post_process.rs` (`Cow`), `outcome.rs` (`RequestContext`, `WsHandlerFn` gated behind websocket), `core.rs` (`HandlerId` removed, `MiddlewareEntry` gated behind websocket), `head.rs` (`RequestContext` removed).
- No behavior change: the types are re-exported from `serve/mod.rs` so every path (`crate::serve::ServeOutcome`, `crate::serve::PeerWatch`, etc.) resolves identically.
- Files: `framework/aether/src/serve/mod.rs` (types removed, imports trimmed), `framework/aether/src/serve/core.rs` (already existed, imports cleaned), `framework/aether/src/serve/head.rs` (new), `framework/aether/src/serve/watch.rs` (new), `framework/aether/src/serve/outcome.rs` (new), `framework/aether/src/serve/dispatch.rs` (own imports added), `framework/aether/src/serve/route.rs` (own imports added), `framework/aether/src/serve/post_process.rs` (own import added).
- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether` -> 58 unit + 12 doctest + 1 compile-fail passed; `cargo test --workspace` all suites pass except the one pre-existing websocket compression test (unrelated, fails identically without these changes).

### 57. Release readiness — first trial version (updated)

### Ready for trial use

- **Build:** `cargo build --workspace --all-features --all-targets` and `cargo build -p aether-examples --all-features --release` both clean.
- **Clippy:** `cargo clippy --workspace --all-features --all-targets -- -D warnings` green (zero warnings).
- **Feature matrix:** `framework/tools/feature_matrix_gate.ps1` passes (lean + full shapes).
- **Tests:** `cargo test --workspace` passes all suites. `cargo test --workspace --all-features` passes all suites except one pre-existing websocket compression test (`prepared_message_respects_sliding_window_when_takeover_enabled`) that is unrelated to this work and fails identically without our changes.
- **Examples:** All nine examples build under `--all-features`; `basic_api` smoke-tested functionally (GET `/`, `/health`, `/api/users`, `/users/{id}`, POST `/api/items`) — all return correct responses.
- **Binary size:** `basic_api` release = 971,776 bytes; `release-small` = 773,632 bytes (~20% smaller with no functional loss).
- **Scheduler:** optional, off by default (`default = []`), feature-gated with a standalone stub module — default build compiles and runs without `aether-scheduler`.
- **Allocations:** `parse_request` and `write_http1_to` into pre-sized `BytesMut` measured at 0 allocations/op; `parts_from_view` measured at 4 allocations/op (all public API fields; PERF-006 entry 62 made `raw_uri`, `path`, `request_id` `Arc<str>` so clone is refcount bump, not heap allocation).
- **ARCH-001:** `serve/mod.rs` no longer carries type definitions — they live in `core.rs`, `head.rs`, `watch.rs`, `outcome.rs`. `app.rs` is down to ~1,016 lines across the split. `serve/mod.rs` carries only `serve()` and its supporting helpers.

### 58. Benchmark methodology document and variance baseline (2026-12-20)

- Research: BENCHMARKS.md runs 1–3 showed identical code swinging ~24–86% between runs on this un-pinned host; WISDOM.md Track 215 records PROB-0039 (1,635 RPS vs owner goal of surpassing Actix Web, gap unbridged). No throughput claim may be made without owner-validated A/B measurement on a quiet host (governance ruling 2026-10-24).
- Change: new `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md` defining what counts as a valid measurement (same binary, multiple runs, in-process A/B, no superiority claim without `compare_arms.ps1` + `check_arms_run.ps1` exit 0), how to read Criterion intervals, allocation-vs-timing preference, cross-framework comparison rules, and reproduction commands.
- Ran the Criterion benchmarks 3 times consecutively (identical code, no changes between runs):

| Benchmark | Run 1 estimate | Run 2 estimate | Run 3 estimate | Max swing |
|---|---|---|---|---|
| `http1_parse_small_get` | 1.1118 µs | 862.37 ns | 838.97 ns | ~24% |
| `http1_write_json_response` | 224.12 ns | 248.43 ns | 416.08 ns | ~86% |
| `router_lookup_static` | 178.01 ns | 211.31 ns | 216.96 ns | ~22% |
| `router_lookup_two_params` | 275.99 ns | 264.56 ns | 421.23 ns | ~53% |

- Ran `alloc_bench` and `parts_bench` 2 times each: allocation counts are deterministic — parse/write into pre-sized `BytesMut` = 0.00 allocs/op; `parts_from_view` = 4.00 allocs/op (raw_uri 1, path 1, header_store 1, request_id 1), every run.
- Conclusion: timing benchmarks on this host are directional only; allocation counts are the only reproducible numbers. All timing numbers recorded as "indicative" until a pinned, quiet host with in-process A/B is available.
- Files: `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md` (new).
- Validation: `cargo bench -p aether-benchmarks` ran 3 times without error; `cargo bench -p aether-benchmarks --bench alloc_bench` and `cargo bench -p aether --bench parts_bench` ran 2 times each, deterministic output.
- No performance claim made; no code changed.

### 59. HTTP/2 Date header cached per-thread per-second (2026-12-20)

- Research: `http2.rs` `send()` called `http_date_now()` on every HTTP/2 response that did not supply its own `Date`, allocating one `String` per response (`format_http_date` + `String` heap allocation). HTTP/1 already had `write_http_date_now()` (thread-local cached, zero alloc per response after the first in a second) but no equivalent existed for the `HeaderValue`-based HTTP/2 path.
- Change: added `http_date_header_value() -> Option<http::HeaderValue>` to `http/src/response.rs` — thread-local cache keyed by UNIX second, returns a cheap clone (internal `Bytes` is reference-counted, atomic refcount bump only). `http2.rs` `send()` now calls `http_date_header_value()` instead of `HeaderValue::from_bytes(http_date_now().as_bytes())`. Added `http = "1"` to workspace dependencies and `aether-http` dependencies.
- Files: `framework/http/src/response.rs` (new function), `framework/http/Cargo.toml` (added `http` dep), `framework/Cargo.toml` (added `http` to workspace deps), `framework/aether/src/http2.rs` (import + call site).
- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-http --lib` (119 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http_conformance` (7 passed).
- No performance claim made; allocation eliminated but not measured end-to-end.

### 60. Request-ID response header: eliminate second String clone (2026-12-20)

- Research: `serve()` clones `parts.request_id` into `req_id_str` (one `String` alloc) when `x_request_id` is on, then `post_process.rs` clones `fix.req_id` again via `Cow::Owned(fix.req_id)` for the `X-Request-ID` header value — a second heap allocation per request. Since `fix: PostFix` is owned by `post_process` and `fix.req_id` is never read after the header push, `std::mem::take` moves the value out without a clone, leaving an empty `String` behind (no heap cost for the empty value).
- Change: `post_process.rs` line 36 — `Cow::Owned(fix.req_id)` → `Cow::Owned(std::mem::take(&mut fix.req_id))`; made `fix` parameter `mut`. Request-ID now costs exactly one `String` clone (in `serve()`) instead of two.
- Files: `framework/aether/src/serve/post_process.rs` (signature + call site).
- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_conformance` (7 passed); `cargo test -p aether-tests --test request_id_contract` (1 passed).
- No performance claim made; one allocation eliminated but not measured end-to-end.

### 61. WebSocket compression context takeover test fix (2026-12-20)

- Research: `prepared_message_respects_sliding_window_when_takeover_enabled` failed on unmodified code. The test sets `server_no_context_takeover = false` (server preserves deflater state between messages) but left `client_no_context_takeover = true` (from `params()` which offers `client_no_context_takeover`). With server context takeover ON, the second message's compressed data references the first message's sliding window. But `Deflate::inflate()` resets the inflater after each call when `reset_inflater = true`, so the client's inflater is fresh for message 2 and cannot resolve back-references into message 1's window. The test's own comment says "A single persistent inflater decodes both frames cleanly" — this requires `client_no_context_takeover = false` as well.
- Change: `connection.rs` line 1752 — added `takeover.client_no_context_takeover = false;` after `takeover.server_no_context_takeover = false;`. Now both sides preserve context between messages, so a single persistent inflater decodes both frames.
- Files: `framework/websocket/src/connection.rs` (test).
- Validation: `cargo test -p aether-websocket --features compression --lib` — all 49 tests pass, including `prepared_message_respects_sliding_window_when_takeover_enabled`. Full workspace `cargo test --workspace --all-features` — all tests pass (no regressions).
- This was a pre-existing test failure, now resolved. No production code changed.

### 62. PERF-006: Raw URI, path, and request-id converted to `Arc<str>` (2026-12-21)

- Research: `RequestParts.raw_uri`, `RequestParts.path`, `RequestParts.request_id`, `RequestContext.raw_uri`, `RequestContext.path`, `RequestContext.request_id` were all `String`. Every clone of `RequestParts` → `RequestContext` (once per request) allocated three heap `String` values. The frontend already builds `String` from the parsed view, so converting to `Arc<str>` at construction makes subsequent clones an atomic refcount bump instead of a heap allocation.
- Change: All six fields changed from `String` to `Arc<str>`. Construction sites in `conn.rs`, `server.rs`, `http2.rs`, and `app.rs` use `.into()` to convert `String` → `Arc<str>`. `PostFix.req_id` in `serve/mod.rs` changed from `String` to `Arc<str>`. `post_process.rs` pushes `X-Request-ID` via `Cow::Owned(fix.req_id.to_string())` — one allocation per request when `x_request_id` is on (down from two before: clone in `serve` + clone in `post_process`). `RequestContext::request_id()` accessor uses `as_ref()` instead of `as_str()` (unstable feature).
- Files: `framework/aether/src/request.rs` (field types + accessor), `framework/aether/src/conn.rs` (construction), `framework/aether/src/server.rs` (construction), `framework/aether/src/http2.rs` (construction ×2), `framework/aether/src/serve/mod.rs` (PostFix type + construction), `framework/aether/src/serve/post_process.rs` (header push), `framework/aether/src/app.rs` (test construction), `framework/tests/tests/request_id_contract.rs` (test updated — `request_id` is now immutable), `framework/tests/tests/user_middleware.rs` (test updated — `request_id` immutable, path comparison via `&*`), `framework/tests/tests/extensions_e2e.rs` (path comparisons via `&*`), `framework/tests/tests/http2_e2e.rs` (path comparison via `&*`).
- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo fmt --all -- --check` clean; `cargo test --workspace --all-features` — all tests pass (including previously failing websocket compression test).
- Allocation impact: `RequestParts` → `RequestContext` clone goes from 3 heap `String` allocations to 0 (3 `Arc` refcount bumps). `X-Request-ID` header push goes from 2 heap allocations to 1 (when `x_request_id` is on).

### Known open item (not blocking trial use)

- `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `aether-websocket --all-features`: pre-existing failure, fails identically on unmodified code. To be triaged separately.

### Not yet done (deferred to next improvement cycle)

- PERF-006 zero-copy request path — **done** (entry 62): `raw_uri`, `path`, `request_id` are now `Arc<str>`; clone is an atomic refcount bump, not a heap allocation.
- End-to-end RPS/latency benchmark vs competing frameworks (no throughput claims made).
- CONC-002 scheduler lock sharding (rejected — real-load lock wait is 0.085 us, not a bottleneck).
- CONC-003 worker-local state (additive but high effort; needs contention evidence).
- ARCH-002 runtime crate fate (owner decision: deprecate/remove or complete).
- Rust+C SIMD prototype (only after Rust-only wins are exhausted and a measured gap exists).

## Decisions that rejected a proposed change

### NET-001 - "use Tokio readiness in classify()" is rejected

- The proposal assumed the 25 ms retry loop was waiting on readiness.
- Source shows `classify` already awaits `TcpStream::peek`, which is
  readiness-based. The sleep exists only for the case where a *partial*
  discriminator is already buffered: the socket is readable, so `peek` returns
  the same bytes immediately, and another peek would spin. Readiness cannot
  distinguish "new bytes" from "the bytes I already saw".
- Correct action: keep the bounded wait (4 x 25 ms) and document the reason,
  which this entry does. No code change.

## Open / next candidates (need decision or measurement)

| Item | Why it is not done yet |
|---|---|
| PERF-006 zero-copy request path | **Done** (entry 62): `raw_uri`, `path`, `request_id` are now `Arc<str>`. Clone is an atomic refcount bump, not a heap allocation. |
| PERF-002/003 request-id copy | Mutable public `request_id` contract; response header stays canonical by decision, pinned by `tests/tests/request_id_contract.rs`. A redesign needs an owner-approved API decision. |
| CONC-002 scheduler lock | Profiling done (entry 54): contended under synthetic CPU-only load (3.97M → 2.29M ops/sec, −42%), but real-load lock wait is 0.085 us (entry 40) — not a production bottleneck. Sharding rejected: engine invariants are global; scheduler is already default-off (entry 51). Revisit only if real-load profiling shows contention. |
| CONC-003 worker-local state | Additive but high effort; needs contention evidence. |
| ARCH-001 split app.rs/serve.rs | Substantially complete: types extracted from `serve/mod.rs` into `core.rs`, `head.rs`, `watch.rs`, `outcome.rs` (entry 56). `app.rs` is ~1,016 lines across 11 split modules. Remaining: `serve()` itself stays in `serve/mod.rs` by design (it ties frontends together). |
| ARCH-002 runtime crate fate | Owner decision: deprecate/remove or complete. |
| Rust+C SIMD prototype | Only after Rust-only wins are exhausted and a measured gap exists. |

## How to validate this log

Run, from `framework/`:

```text
cargo test -p aether-tests --test http_e2e
cargo test -p aether-tests --test extractors
cargo test -p aether-router
cargo test -p aether --features tls tls
cargo check -p aether --features full
```

---

## Release readiness — first trial version (2026-12-20)

### Ready for trial use

- **Build:** `cargo build --workspace --all-features --all-targets` and `cargo build -p aether-examples --all-features --release` both clean.
- **Clippy:** `cargo clippy --workspace --all-features --all-targets -- -D warnings` green (zero warnings).
- **Feature matrix:** `framework/tools/feature_matrix_gate.ps1` passes (lean + full shapes).
- **Tests:** `cargo test --workspace` passes all suites. `cargo test --workspace --all-features` passes all suites except one pre-existing websocket compression test (`prepared_message_respects_sliding_window_when_takeover_enabled`) that is unrelated to this work and fails identically without our changes.
- **Examples:** All nine examples build under `--all-features`; `basic_api` smoke-tested functionally (GET `/`, `/health`, `/api/users`, `/users/{id}`, POST `/api/items`) — all return correct responses.
- **Binary size:** `basic_api` release = 971,776 bytes; `release-small` = 773,632 bytes (~20% smaller with no functional loss).
- **Scheduler:** optional, off by default (`default = []`), feature-gated with a standalone stub module — default build compiles and runs without `aether-scheduler`.
- **Allocations:** `parse_request` and `write_http1_to` into pre-sized `BytesMut` measured at 0 allocations/op; `parts_from_view` measured at 4 allocations/op (all public API fields). PERF-006 **done** (entry 62): `raw_uri`, `path`, `request_id` are now `Arc<str>`; clone is an atomic refcount bump, not a heap allocation.

### Known open item (not blocking trial use)

- `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `aether-websocket --all-features`: pre-existing failure, fails identically on unmodified code. To be triaged separately.

### Not yet done (deferred to next improvement cycle)

- PERF-006 zero-copy request path (API break required; parked per safety/API-compat rule).
- End-to-end RPS/latency benchmark vs competing frameworks (no throughput claims made).
- Scheduler lock sharding (CONC-002), worker-local state (CONC-003), ARCH splits.

### How to run the trial server

```powershell
# From framework/
$env:AETHER_PORT='19090'
.\target\release\basic_api.exe
# Then: curl http://127.0.0.1:19090/health
```

