# Implementation Progress

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/engineering-implementation/PROGRESS.md`
- role: framework-docs / kind: markdown / status: live
- size: 75.5 KiB, 1051 line(s), sha256 `34f3013d4b2f`
- modified: 2026-12-21

## Gist (first paragraph, verbatim)

- Evidence rule: each item below is either **verified by a test that was run** or marked **not measured**. No throughput or latency numbers are claimed. - `framework/docs/engineering-implementation/PROGRESS.md:5`

## Headings

- ### 60. Request-ID response header: eliminate second String clone (2026-12-20)
- ### 61. WebSocket compression context takeover test fix (2026-12-20)
- ### 62. PERF-006: Raw URI, path, and request-id converted to `Arc<str>` (2026-12-21)
- ### Known open item (not blocking trial use)
- ### Not yet done (deferred to next improvement cycle)
- ## Decisions that rejected a proposed change
- ### NET-001 - "use Tokio readiness in classify()" is rejected
- ## Open / next candidates (need decision or measurement)
- ## How to validate this log
- ## Release readiness — first trial version (2026-12-20)
- ### Ready for trial use
- ### Known open item (not blocking trial use)
- ### Not yet done (deferred to next improvement cycle)
- ### How to run the trial server

## Key lines (verbatim)

- [decision] Research: `aether/networking-and-http.md`, PERF trend around avoidable per-request allocations; the forbidden-field check was `name.to_ascii_lowercase()` per header. - `framework/docs/engineering-implementation/PROGRESS.md:104`
- [decision] Connection: `websocket/src/connection.rs` adds a `Deflate` state (raw DEFLATE, no context takeover when offered). Incoming RSV1 messages are inflated with the output capped by `max_message_bytes` on every step; outgoing data frames over 128 bytes are compressed. RSV1 is refused on continuation/control frames. - `framework/docs/engineering-implementation/PROGRESS.md:212`
- [number] Wiring: `aether/src/serve/mod.rs` negotiates from the upgrade request and carries the response value plus parameters in `ServeOutcome::WebSocketUpgrade`; `aether/src/app.rs` writes `Sec-WebSocket-Extensions` in the `101` and enables compression on the session. `ws_memory` includes 80 KiB when negotiated. - `framework/docs/engineering-implementation/PROGRESS.md:216`
- [decision] Validation: `cargo test -p aether-websocket --features compression` -> 45 passed (roundtrip, fragmented compressed message, inflate bomb refused, outgoing compression, RSV1 on continuation rejected); `cargo test -p aether-tests --test http_e2e -- websocket` -> 15 passed (including the 101 extension header e2e test); `cargo check -p aether` with `--features full`, `--features websocket` and `--features compression`. - `framework/docs/engineering-implementation/PROGRESS.md:222`
- [number] Result (all arms delivered 1000/s, exit 0): Aether p99 1231 us / 355.5 us CPU per request / 6.5 MB; Actix 1201 / 386.7 / 7.0; Axum 1280 / 371.1 / 6.0; null floor 1119 / 214.8 / 4.9. - `framework/docs/engineering-implementation/PROGRESS.md:429`
- [decision] Reading: parity with Actix and Axum on this fixed-rate workload, within one uncalibrated rep. Aether also emits two headers the others do not. - `framework/docs/engineering-implementation/PROGRESS.md:432`
- [number] Medians: Aether p99 1232 / 460.9 us CPU; Aether measured again as `aether_self` 1243 / 304.7; Actix 1240 / 375.0; Axum 1193 / 234.4. - `framework/docs/engineering-implementation/PROGRESS.md:443`
- [number] The same Aether binary differed by 0.66x CPU between its two labels, which is larger than the Actix delta (0.81x) and comparable to the Axum one (0.51x) given its per-rep spread (371/148/461 us). - `framework/docs/engineering-implementation/PROGRESS.md:445`
- [verdict] Change: new `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md` defining what counts as a valid measurement (same binary, multiple runs, in-process A/B, no superiority claim without `compare_arms.ps1` + `check_arms_run.ps1` exit 0), how to read Criterion intervals, allocation-vs-timing preference, cross-framework comparison rules, and reproduction commands. - `framework/docs/engineering-implementation/PROGRESS.md:920`

## Decision coverage (verbatim)

### Implementation Progress - `framework/docs/engineering-implementation/PROGRESS.md:1`

Last updated: 2026-12-20 - `framework/docs/engineering-implementation/PROGRESS.md:3`

Evidence rule: each item below is either **verified by a test that was run** or marked
**not measured**. No throughput or latency numbers are claimed. - `framework/docs/engineering-implementation/PROGRESS.md:5`

### 1. PERF-001 - avoidable handler clone in dispatch - `framework/docs/engineering-implementation/PROGRESS.md:10`

- Research: `engineering-research/findings/findings-register.md` (PERF-001),
  `comparisons/hotpath-deep-dive-rust.md`. - `framework/docs/engineering-implementation/PROGRESS.md:12`

- Change: `HandlerEntry::run` takes `&self`; `dispatch` in `aether/src/serve.rs` no
  longer clones the entry before running. - `framework/docs/engineering-implementation/PROGRESS.md:14`

- Files: `framework/aether/src/handler.rs`, `framework/aether/src/serve.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:16`

- Validation: `cargo check -p aether`;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed. - `framework/docs/engineering-implementation/PROGRESS.md:17`

- Not verified: actual throughput effect (no measurement). - `framework/docs/engineering-implementation/PROGRESS.md:19`

### 2. HTTP-001 - Allow set-if-absent - `framework/docs/engineering-implementation/PROGRESS.md:21`

- Research: PERF/HTTP findings; Axum-style guarded header insertion. - `framework/docs/engineering-implementation/PROGRESS.md:23`

- Change: `set_header_if_absent` used for the `Allow` header on the 405, generic
  OPTIONS, and `OPTIONS *` paths, so a handler/middleware-provided value is not
  duplicated. - `framework/docs/engineering-implementation/PROGRESS.md:24`

- Files: `framework/aether/src/serve.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:27`

- Validation: `cargo test -p aether-tests --test http_e2e -- options` (3 passed),
  `-- 405` (2 passed), full `http_e2e` (109 passed). - `framework/docs/engineering-implementation/PROGRESS.md:28`

### 3. PERF-004 - router params clone on match - `framework/docs/engineering-implementation/PROGRESS.md:31`

- Research: PERF-004 / ROUTER-002 (Xitca zero-copy params as the reference idea). - `framework/docs/engineering-implementation/PROGRESS.md:33`

- Change: the match paths in `router/src/trie.rs` restamp the matched route's declared
  names over the traversal buffer in place and hand it over with `std::mem::take` instead
  of cloning it. The now-unused `resolve_keys` helper was removed. - `framework/docs/engineering-implementation/PROGRESS.md:34`

- Files: `framework/router/src/trie.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:37`

- Validation: `cargo check -p aether-router`; `cargo test -p aether-router` -> 5 passed. - `framework/docs/engineering-implementation/PROGRESS.md:38`

- Not verified: allocation/throughput effect (no measurement). - `framework/docs/engineering-implementation/PROGRESS.md:39`

### 4. DX-001 - handler arity 5..16 - `framework/docs/engineering-implementation/PROGRESS.md:41`

- Research: DX-001 (Axum supports up to 16 through macros), `hamza-*` prioritization
  (R-DX-001 highest DX score). - `framework/docs/engineering-implementation/PROGRESS.md:43`

- Change: `impl_handler_parts!` generates `Handler` impls for five through sixteen
  arguments with the same contract as the handwritten ones: every argument before
  the last is `FromRequestParts`, the last is `FromRequest`, extraction is
  left-to-right and short-circuits on the first rejection. - `framework/docs/engineering-implementation/PROGRESS.md:45`

- Files: `framework/aether/src/handler.rs`, `framework/tests/tests/extractors.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:49`

- Validation: `cargo check -p aether` and `--features full`;
  `cargo test -p aether-tests --test extractors` -> 26 passed (includes 5, 8 and
  16 argument handler tests). - `framework/docs/engineering-implementation/PROGRESS.md:50`

- Not verified: compile-time cost of the new impls (no measurement). - `framework/docs/engineering-implementation/PROGRESS.md:53`

### 5. TLS-002 / SEC-012 - concurrent certificate resolution - `framework/docs/engineering-implementation/PROGRESS.md:55`

- Research: TLS-002 (hamza findings), SEC-012 (own register). - `framework/docs/engineering-implementation/PROGRESS.md:57`

- Problem: every TLS handshake took one `Mutex` to read the certificate snapshot,
  serializing SNI resolution; SNI lookup was a linear scan. - `framework/docs/engineering-implementation/PROGRESS.md:58`

- Change: `AetherResolves.live` is now `RwLock<Arc<SharedCerts>>` (readers run
  concurrently; reload takes the write lock), and `SharedCerts.by_name` is a
  `HashMap` instead of a `Vec` (O(1) SNI lookup). Reload remains an atomic
  `Arc` swap and a failed reload still changes nothing. - `framework/docs/engineering-implementation/PROGRESS.md:60`

- Files: `framework/aether/src/tls.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:64`

- Validation: `cargo test -p aether --features tls tls` -> 29 passed;
  `cargo check -p aether --features full`. - `framework/docs/engineering-implementation/PROGRESS.md:65`

### 6. Pre-existing test compile error under the `security` feature - `framework/docs/engineering-implementation/PROGRESS.md:69`

- Found while running the full-feature suite: `aether/src/auth.rs` compared a `SmallVec`
  header list against a `Vec`, which does not compile (`cargo test -p aether --features full`). - `framework/docs/engineering-implementation/PROGRESS.md:71`

- Change: the assertion now compares mapped `(name, value)` pairs, preserving the intent
  (exactly one `WWW-Authenticate` header with the generic reason). - `framework/docs/engineering-implementation/PROGRESS.md:73`

- Files: `framework/aether/src/auth.rs` (test only). - `framework/docs/engineering-implementation/PROGRESS.md:75`

- Validation: `cargo test -p aether --features full` -> 112 unit tests passed, 16 passed,
  1 doctest passed. - `framework/docs/engineering-implementation/PROGRESS.md:76`

### 7. DX-002 - derive macros for extractor traits - `framework/docs/engineering-implementation/PROGRESS.md:79`

- Research: DX-002 (Axum derives `FromRequestParts`/`FromRequest`), `hamza-recommendations-improvement-roadmap.md` (R-DX-002). - `framework/docs/engineering-implementation/PROGRESS.md:81`

- Change: new proc-macro crate `framework/derive` (`aether-derive`) exports
  `#[derive(FromRequestParts)]` and `#[derive(FromRequest)]` for structs with named fields. - `framework/docs/engineering-implementation/PROGRESS.md:82`

  - Parts: every field is a `FromRequestParts`. - `framework/docs/engineering-implementation/PROGRESS.md:84`

  - Request: every field but the last is a `FromRequestParts`, the last is a `FromRequest`
    and consumes the context. - `framework/docs/engineering-implementation/PROGRESS.md:85`

  - Bounds are added per field type, so generic fields are checked by the impl. - `framework/docs/engineering-implementation/PROGRESS.md:87`

### 8. HTTP/2 response path - no per-header lowercase allocation - `framework/docs/engineering-implementation/PROGRESS.md:102`

- Research: `aether/networking-and-http.md`, PERF trend around avoidable per-request
  allocations; the forbidden-field check was `name.to_ascii_lowercase()` per header. - `framework/docs/engineering-implementation/PROGRESS.md:104`

- Change: `aether/src/http2.rs` compares the field name case-insensitively in place
  (`FORBIDDEN_FIELDS` + `content-length`) instead of allocating a lowercase `String`
  for every response header. - `framework/docs/engineering-implementation/PROGRESS.md:106`

- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http2_e2e -- a_connection_field_from_a_handler_does_not_reset_the_stream`
  -> 1 passed. - `framework/docs/engineering-implementation/PROGRESS.md:109`

- Not verified: allocation-count reduction (no measurement run) - the change removes an
  allocation by construction. - `framework/docs/engineering-implementation/PROGRESS.md:112`

### 9. Request-id copy skipped when `X-Request-ID` is disabled - `framework/docs/engineering-implementation/PROGRESS.md:115`

- Research: PERF-002/003 and the `aether_norm_arm` note that disabling the header
  "stops emission only: the id is still generated and cloned before the gate". - `framework/docs/engineering-implementation/PROGRESS.md:117`

- Change: `serve` clones `parts.request_id` into the response-path `String` only when
  `x_request_id` is on. The handler still receives the id in `parts`; only the unused
  second copy is gone. - `framework/docs/engineering-implementation/PROGRESS.md:119`

- Files: `framework/aether/src/serve.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:122`

- Validation: `cargo test -p aether-tests --test http_e2e` -> 109 passed. - `framework/docs/engineering-implementation/PROGRESS.md:123`

- Not verified: allocation-count reduction (no measurement run) - the clone is
  skipped by construction. - `framework/docs/engineering-implementation/PROGRESS.md:124`

### 10. PERF-005 - sharded rate-limiter buckets - `framework/docs/engineering-implementation/PROGRESS.md:127`

- Research: PERF-005 (single `Mutex<HashMap<IpAddr, Slot>>` on every request), CONC-002
  (same single-lock pattern in the scheduler). - `framework/docs/engineering-implementation/PROGRESS.md:129`

- Measurement before the change: a standalone prototype of the same bucket logic
  compared one mutex against 16 shards on 8 threads x 3M checks:
  single mutex 7.9 Mops/s, 16 shards 31.7 Mops/s (3.99x). Synthetic worst case (every
  thread hammering the map), so it proves the contention exists, not that a real
  deployment gains 4x. - `framework/docs/engineering-implementation/PROGRESS.md:131`

- Change: `middleware/src/rate_limit.rs` now keeps 16 shard maps selected by a
  deterministic hash of the client address. The `max_clients` bound stays global
  (`AtomicUsize` reservation + global idle sweep), so sharding does not multiply the
  memory bound. All bucket refill/spend logic moved to one `spend` helper. - `framework/docs/engineering-implementation/PROGRESS.md:136`

- Files: `framework/middleware/src/rate_limit.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:140`

- Validation: `cargo test -p aether-middleware` -> 58 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed. - `framework/docs/engineering-implementation/PROGRESS.md:141`

### 11. Static-file MIME lookup - no lowercase allocation - `framework/docs/engineering-implementation/PROGRESS.md:146`

- Research: allocation notes in `aether/memory-management.md`; the same
  lowercase-to-compare pattern fixed on the HTTP/2 path. - `framework/docs/engineering-implementation/PROGRESS.md:148`

- Change: `http/src/static_files.rs` resolves the MIME type from a static table with
  `eq_ignore_ascii_case` instead of `ext.to_ascii_lowercase()` (one heap `String` per
  static-file answer, in both the streaming and the in-memory paths). - `framework/docs/engineering-implementation/PROGRESS.md:150`

- Files: `framework/http/src/static_files.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:153`

- Validation: `cargo test -p aether-http` -> 119 passed (new MIME case test included). - `framework/docs/engineering-implementation/PROGRESS.md:154`

- Not verified: allocation-count reduction (no measurement run). - `framework/docs/engineering-implementation/PROGRESS.md:155`

### 12. ARCH-001 (first slice) - header storage moved out of app.rs - `framework/docs/engineering-implementation/PROGRESS.md:157`

- Research: ARCH-001 (large `app.rs`/`serve.rs`), with Axum/Actix module-split precedent. - `framework/docs/engineering-implementation/PROGRESS.md:159`

- Change: `HeaderName`, `LineRange`, `INLINE_HEADER_FIELDS`, `HeaderStore`,
  `HeaderLines` and `intern_field_name`/`INTERNED_FIELD_NAMES` now live in
  `aether/src/header_store.rs` (documented module). `app.rs` re-exports them
  crate-internally so existing paths (`crate::app::HeaderStore`) keep working. - `framework/docs/engineering-implementation/PROGRESS.md:160`

- Files: `framework/aether/src/header_store.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:164`

- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed. - `framework/docs/engineering-implementation/PROGRESS.md:166`

- Remaining: `app.rs` and `serve.rs` are still large; further slices (request
  context, post-process, dispatch) remain. - `framework/docs/engineering-implementation/PROGRESS.md:168`

### 13. NET-002 audit - TLS shutdown paths (no change needed) - `framework/docs/engineering-implementation/PROGRESS.md:171`

- Audited every `shutdown` site in `aether/src/app.rs`: all TLS-capable close
  paths use `stream.shutdown_within(write_timeout)` (connection loop end, 503/408/413
  refusal paths, receive-timeout answer). - `framework/docs/engineering-implementation/PROGRESS.md:173`

- The single bare `stream.shutdown()` is on a raw `TcpStream` in the shed-connection
  path, where the code documents it as one FIN syscall with no TLS layer. - `framework/docs/engineering-implementation/PROGRESS.md:176`

- Conclusion: no defect found; no code change. - `framework/docs/engineering-implementation/PROGRESS.md:178`

### 14. ARCH-001 (second slice) - post-processing split out of serve.rs - `framework/docs/engineering-implementation/PROGRESS.md:180`

- Research: ARCH-001 (large `serve.rs`), same module-split precedent. - `framework/docs/engineering-implementation/PROGRESS.md:182`

- Change: `aether/src/serve.rs` became `aether/src/serve/mod.rs` plus
  `aether/src/serve/post_process.rs`; `ServiceCore::post_process` moved as
  `pub(super)`, `PostFix` stayed in the parent module. No behavior change. - `framework/docs/engineering-implementation/PROGRESS.md:183`

- Files: `framework/aether/src/serve/mod.rs` (renamed),
  `framework/aether/src/serve/post_process.rs` (new). - `framework/docs/engineering-implementation/PROGRESS.md:186`

- Validation: `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e` -> 109 passed. - `framework/docs/engineering-implementation/PROGRESS.md:188`

- Remaining: `app.rs` (~5.2k lines) and `serve/mod.rs` are still large. - `framework/docs/engineering-implementation/PROGRESS.md:190`

### 15. Benchmark baseline recorded (no cross-framework run) - `framework/docs/engineering-implementation/PROGRESS.md:192`

- Research: benchmark-audit gaps; the mission's measurement requirement. - `framework/docs/engineering-implementation/PROGRESS.md:194`

- Change: ran `cargo bench -p aether-benchmarks` once and recorded the Criterion
  intervals in `framework/docs/engineering-implementation/BENCHMARKS.md`:
  `http1_parse_small_get` ~975 ns, `http1_write_json_response` ~175 ns,
  `router_lookup_static` ~146 ns, `router_lookup_two_params` ~196 ns. - `framework/docs/engineering-implementation/PROGRESS.md:195`

- Files: `framework/docs/engineering-implementation/BENCHMARKS.md`. - `framework/docs/engineering-implementation/PROGRESS.md:199`

- Caveats: single host, single run, not pinned. These are baselines, not claims. - `framework/docs/engineering-implementation/PROGRESS.md:200`

- Next: a change counts as an improvement only if a quiet-host rerun leaves
  these intervals. - `framework/docs/engineering-implementation/PROGRESS.md:201`

### 16. WS-004 - permessage-deflate (negotiation, connection, wiring) - `framework/docs/engineering-implementation/PROGRESS.md:204`

- Research: uWebSockets `WebSocketExtensions.h`/`PerMessageDeflate.h`;
  `DESIGN-ws-permessage-deflate.md`. - `framework/docs/engineering-implementation/PROGRESS.md:206`

- Negotiation: `websocket/src/handshake.rs` adds `PerMessageDeflate` and
  `negotiate_permessage_deflate`; it accepts only parameter sets it can honor
  (only the default 32 KiB window), declines quoted values, unknown/duplicate
  parameters and smaller windows, and builds the response value. - `framework/docs/engineering-implementation/PROGRESS.md:208`

- Connection: `websocket/src/connection.rs` adds a `Deflate` state (raw DEFLATE,
  no context takeover when offered). Incoming RSV1 messages are inflated with the
  output capped by `max_message_bytes` on every step; outgoing data frames over
  128 bytes are compressed. RSV1 is refused on continuation/control frames. - `framework/docs/engineering-implementation/PROGRESS.md:212`

- Wiring: `aether/src/serve/mod.rs` negotiates from the upgrade request and
  carries the response value plus parameters in `ServeOutcome::WebSocketUpgrade`;
  `aether/src/app.rs` writes `Sec-WebSocket-Extensions` in the `101` and enables
  compression on the session. `ws_memory` includes 80 KiB when negotiated. - `framework/docs/engineering-implementation/PROGRESS.md:216`

- Validation: `cargo test -p aether-websocket --features compression` -> 45 passed
  (roundtrip, fragmented compressed message, inflate bomb refused, outgoing
  compression, RSV1 on continuation rejected);
  `cargo test -p aether-tests --test http_e2e -- websocket` -> 15 passed
  (including the 101 extension header e2e test); `cargo check -p aether` with
  `--features full`, `--features websocket` and `--features compression`. - `framework/docs/engineering-implementation/PROGRESS.md:222`

### 17. R9 - Tower `Service` route adapter - `framework/docs/engineering-implementation/PROGRESS.md:230`

- Research: Axum's `HandlerService` (`handler/service.rs`) turns a handler into a
  Tower service; `hamza-comparison-gaps.md` lists middleware/Service interop as a gap. - `framework/docs/engineering-implementation/PROGRESS.md:232`

- Change: `AetherApp::route_service_with(method, path, service, on_error)` registers
  any `tower_service::Service<RequestContext, Response = Response>` as one ordinary
  route body (dispatch, timeout, panic isolation and scheduling unchanged).
  `route_service` is the infallible convenience form. A `tower-service` dependency
  was added; Aether's core still does not use Tower internally. - `framework/docs/engineering-implementation/PROGRESS.md:234`

- Limits stated in the docs: Tower's `poll_ready` backpressure is not part of the
  seam because Aether's dispatch has no readiness phase. - `framework/docs/engineering-implementation/PROGRESS.md:239`

- Files: `framework/aether/src/app.rs`, `framework/aether/Cargo.toml`,
  `framework/tests/Cargo.toml`, `framework/tests/tests/tower_service.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:241`

- Validation: `cargo test -p aether-tests --test tower_service` -> 2 passed;
  `cargo test -p aether --features full` -> 112 unit + 17 + 1 doctest passed. - `framework/docs/engineering-implementation/PROGRESS.md:243`

### 18. ARCH-001 (third slice) - router answer and panic mapping moved - `framework/docs/engineering-implementation/PROGRESS.md:247`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:249`

- Change: `OwnedRoute` (with its `from_match`) and `poll_catching_unwind` moved from
  `aether/src/serve/mod.rs` to `aether/src/serve/route.rs` as `pub(super)`, re-imported
  by the parent. No behavior change. - `framework/docs/engineering-implementation/PROGRESS.md:250`

- Files: `framework/aether/src/serve/mod.rs`, `framework/aether/src/serve/route.rs` (new). - `framework/docs/engineering-implementation/PROGRESS.md:253`

- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 passed;
  `cargo test -p aether-tests --test http_e2e -- 405` -> 2 passed. - `framework/docs/engineering-implementation/PROGRESS.md:254`

### 19. ARCH-001 (fourth slice) - dispatch moved - `framework/docs/engineering-implementation/PROGRESS.md:258`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:260`

- Change: `ServiceCore::dispatch` moved from `aether/src/serve/mod.rs` to
  `aether/src/serve/dispatch.rs` as `pub(super)`. No behavior change. - `framework/docs/engineering-implementation/PROGRESS.md:261`

- Files: `framework/aether/src/serve/mod.rs`, `framework/aether/src/serve/dispatch.rs` (new). - `framework/docs/engineering-implementation/PROGRESS.md:263`

- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:264`

- Remaining large files: `aether/src/app.rs`, and `serve/mod.rs` still carries
  `serve()` itself plus type definitions. - `framework/docs/engineering-implementation/PROGRESS.md:267`

### 20. ARCH-001 (fifth slice) - response conversion moved - `framework/docs/engineering-implementation/PROGRESS.md:270`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:272`

- Change: `IntoResponse`, `IntoResponseError` and their implementations moved from
  `aether/src/app.rs` to `aether/src/responder.rs`; `app` re-exports both traits so
  every existing path and the prelude keep resolving. No behavior change. - `framework/docs/engineering-implementation/PROGRESS.md:273`

- Files: `framework/aether/src/responder.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:276`

- Validation: `cargo check -p aether --features full`;
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:278`

### 21. ARCH-001 (sixth slice) - request types moved - `framework/docs/engineering-implementation/PROGRESS.md:282`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:284`

- Change: `RequestParts` and `RequestContext` (struct + impl, ~550 lines) moved from
  `aether/src/app.rs` to `aether/src/request.rs`; `app` re-exports `RequestContext`
  publicly and `RequestParts` crate-internally, so every existing path resolves.
  The middleware type aliases and `wrap_with_middleware` stayed in `app`. - `framework/docs/engineering-implementation/PROGRESS.md:285`

- Files: `framework/aether/src/request.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:289`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:291`

### Worker-local state (Actix-inspired) - rejected - `framework/docs/engineering-implementation/PROGRESS.md:295`

- Idea: Actix creates one `App` per worker (`HttpServer::new(|| App::new())`), so state can be worker-local. - `framework/docs/engineering-implementation/PROGRESS.md:297`

- Why it does not transfer: Tokio's work-stealing runtime can migrate a task between workers at
  await points, so a thread-local "worker state" is not stable for the lifetime of one request
  and could silently mix two states. Actix can do this because its server owns the worker/app
  pairing. - `framework/docs/engineering-implementation/PROGRESS.md:298`

- Doing it safely would need task pinning or per-connection state - a runtime-model change for
  an unproven contention gain (no measurement). - `framework/docs/engineering-implementation/PROGRESS.md:302`

- Decision: keep the single `AppStateContainer`; revisit only with contention evidence. - `framework/docs/engineering-implementation/PROGRESS.md:304`

### 22. CONC-002 measurement - the scheduler lock serializes admission - `framework/docs/engineering-implementation/PROGRESS.md:306`

- Instrument added: `framework/benchmarks/src/bin/sched_lock_measure.rs` (release):
  N threads doing `admit(NewJob::handler(1024))` + `complete` on one
  `Mutex<SchedulerEngine>`, compared with an empty mutex of the same shape. - `framework/docs/engineering-implementation/PROGRESS.md:308`

- Results (ops/s, 200k ops/thread): - `framework/docs/engineering-implementation/PROGRESS.md:311`

| threads | engine admit+complete | empty mutex | engine vs 1 thread | - `framework/docs/engineering-implementation/PROGRESS.md:313`

|---:|---:|---:|---:| - `framework/docs/engineering-implementation/PROGRESS.md:314`

- Decision: do **not** shard `SchedulerEngine` now. Its memory budget, queue,
  baseline and resources are global invariants; sharding them would be a redesign,
  not an optimization. Revisit only if a real-load profile shows the lock as a
  bottleneck; a cheaper future option is moving metrics/counter reads off the lock. - `framework/docs/engineering-implementation/PROGRESS.md:326`

### 23. ARCH-001 (seventh slice) - middleware chain moved - `framework/docs/engineering-implementation/PROGRESS.md:331`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:333`

- Change: the middleware-chain types (`BoxFutureResponse`, `AsyncHandlerFn`,
  `WsHandlerFn`, `Next`, `MiddlewareEntry`) plus `middleware_entry`,
  `attach_state_entry` and `wrap_with_middleware` moved from `aether/src/app.rs`
  to `aether/src/middleware_chain.rs`; `app` re-exports them (public types publicly,
  the builders crate-internally), so paths and the prelude are unchanged. - `framework/docs/engineering-implementation/PROGRESS.md:334`

- Files: `framework/aether/src/middleware_chain.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:339`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:341`

### 24. ARCH-001 (eighth slice) - static tree moved to its module - `framework/docs/engineering-implementation/PROGRESS.md:345`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:347`

- Change: `StaticTree` (registration shared by the catch-all route and the tree root)
  moved from `aether/src/app.rs` into `aether/src/static_dir.rs` as `pub(crate)`,
  with `pub(crate)` fields because `app` constructs it. `app` imports it privately. - `framework/docs/engineering-implementation/PROGRESS.md:348`

- Files: `framework/aether/src/static_dir.rs`, `framework/aether/src/app.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:351`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:352`

### 25. R11 - query parameters decode without per-entry allocation - `framework/docs/engineering-implementation/PROGRESS.md:356`

- Research: Xitca's zero-copy params (`Params<'req>` with `&str`), R11 lazy params;
  `http/src/url.rs` already had `form_decode_cow`. - `framework/docs/engineering-implementation/PROGRESS.md:358`

- Change: `Query<T>` now builds `HashMap<Cow<str>, Cow<str>>` with `form_decode_cow`
  (borrowing when a pair has no `%`/`+`), and the serde map deserializer was made
  generic over a small `ParamMap` trait so both the owned path-param map and the Cow
  query map reuse the same code. `Path<T>` and `Form<T>` behavior is unchanged. - `framework/docs/engineering-implementation/PROGRESS.md:360`

- Files: `framework/aether/src/extract.rs`, `framework/tests/tests/extractors.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:364`

- Validation: `cargo test -p aether-tests --test extractors` -> 27 passed
  (including `%20`, `+`, and last-value-wins); `cargo test -p aether --features full`
  -> 112 + 17 + 1 doctest; `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:365`

- Not verified: allocation-count reduction (no measurement run). - `framework/docs/engineering-implementation/PROGRESS.md:368`

### 26. ARCH-001 (ninth slice) - application state container moved - `framework/docs/engineering-implementation/PROGRESS.md:370`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:372`

- Change: `AppStateContainer` (struct + impl) moved from `aether/src/app.rs` to
  `aether/src/state.rs`; `app` re-exports it, so `aether::app::AppStateContainer`
  and the prelude keep resolving. - `framework/docs/engineering-implementation/PROGRESS.md:373`

- Files: `framework/aether/src/state.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:376`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:378`

### 27. ARCH-001 (tenth slice) - the server loop moved to `server.rs` - `framework/docs/engineering-implementation/PROGRESS.md:382`

- Research: ARCH-001 (the largest remaining chunk: the accept loop, per-connection
  lifecycle and graceful shutdown). - `framework/docs/engineering-implementation/PROGRESS.md:384`

- Change: `AetherServer` + its 1,500-line impl, plus `RouteGroup` and `Router` (which lived
  inside that region), moved from `aether/src/app.rs` to `aether/src/server.rs`.
  `app` re-exports them, so the public paths are unchanged. - `framework/docs/engineering-implementation/PROGRESS.md:386`

- Visibility work this required (all internal): `AetherApp` fields and `AetherServer`/
  `RouteGroup` fields are now `pub(crate)`; several helpers became `pub(crate)`
  (`reprice_conn_memory`, `conn_buffered_charge`, `header_store`, `parts_from_view`,
  `discard_after_close`, `write_http1_response`, `answer_receive_timeout`,
  `refuse_over_budget`, `wait_for_shutdown_signal`, `route_sync_scoped`,
  `route_async_scoped`, `static_dir_scoped`, `ws_scoped`, `scope`, the `Answered` and
  `Reprice` enums, `SHED_CLASSIFY_GRACE` and `WS_SHUTDOWN_GRACE`). - `framework/docs/engineering-implementation/PROGRESS.md:389`

- Result: `app.rs` 4,904 -> 3,338 lines; `server.rs` 1,600 lines. - `framework/docs/engineering-implementation/PROGRESS.md:396`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:397`

### 28. ARCH-001 (eleventh slice) - connection helpers moved to `conn.rs` - `framework/docs/engineering-implementation/PROGRESS.md:402`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:404`

- Change: the connection helper block (buffer charging, HTTP/1 response
  writing, close/drain handling, listen-address parsing, `Answered`, `Reprice`)
  moved from `aether/src/app.rs` to `aether/src/conn.rs`; `app` re-exports the
  crate-visible names, so `crate::app::...` paths and the tests are unchanged. - `framework/docs/engineering-implementation/PROGRESS.md:405`

- Result: `app.rs` 3,338 -> 2,611 lines; `conn.rs` 750 lines. - `framework/docs/engineering-implementation/PROGRESS.md:409`

- Files: `framework/aether/src/conn.rs` (new), `framework/aether/src/app.rs`,
  `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:410`

- Validation: `cargo check -p aether --features full` (no warnings);
  `cargo test -p aether --features full` -> 112 + 17 + 1 doctest passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed. - `framework/docs/engineering-implementation/PROGRESS.md:412`

### 29. Full workspace validation after the architecture slices - `framework/docs/engineering-implementation/PROGRESS.md:416`

- Run: `cargo test --workspace --no-fail-fast` (output filtered to the last 80 result lines). - `framework/docs/engineering-implementation/PROGRESS.md:418`

- Result: every captured target reported `0 failed`; no `FAILED` or `error` line appears.
  Caveat: the command's own filter kept only the tail, so an earlier failure would not be
  visible in that file; the individual suites were also run directly and passed. - `framework/docs/engineering-implementation/PROGRESS.md:419`

- This validates the server/conn/request/responder/state/middleware-chain splits together,
  not only one at a time. - `framework/docs/engineering-implementation/PROGRESS.md:422`

### 30. First cross-framework comparator run (owner harness) - `framework/docs/engineering-implementation/PROGRESS.md:425`

- Command: `tools/compare_arms.ps1 -Arms aether,actix,axum,null -Connections 8
  -Rate 1000 -Duration 4 -Reps 1`. - `framework/docs/engineering-implementation/PROGRESS.md:427`

- Result (all arms delivered 1000/s, exit 0): Aether p99 1231 us / 355.5 us CPU per
  request / 6.5 MB; Actix 1201 / 386.7 / 7.0; Axum 1280 / 371.1 / 6.0; null floor
  1119 / 214.8 / 4.9. - `framework/docs/engineering-implementation/PROGRESS.md:429`

- Reading: parity with Actix and Axum on this fixed-rate workload, within one
  uncalibrated rep. Aether also emits two headers the others do not. - `framework/docs/engineering-implementation/PROGRESS.md:432`

- Recorded with caveats in `framework/docs/engineering-implementation/BENCHMARKS.md`. - `framework/docs/engineering-implementation/PROGRESS.md:434`

- Not concluded: no win or loss. Rerun with `-SelfArm` and more reps first. - `framework/docs/engineering-implementation/PROGRESS.md:435`

### 31. Calibrated comparator run - the harness's own zero dominates - `framework/docs/engineering-implementation/PROGRESS.md:439`

- Command: `compare_arms.ps1 -Arms aether,actix,axum -SelfArm -Connections 8
  -Rate 1000 -Duration 4 -Reps 3 -NoBuild`. - `framework/docs/engineering-implementation/PROGRESS.md:441`

- Medians: Aether p99 1232 / 460.9 us CPU; Aether measured again as
  `aether_self` 1243 / 304.7; Actix 1240 / 375.0; Axum 1193 / 234.4. - `framework/docs/engineering-implementation/PROGRESS.md:443`

- The same Aether binary differed by 0.66x CPU between its two labels, which is
  larger than the Actix delta (0.81x) and comparable to the Axum one (0.51x) given
  its per-rep spread (371/148/461 us). - `framework/docs/engineering-implementation/PROGRESS.md:445`

- Conclusion: no framework delta may be announced. The environment dominates.
  Recorded in `BENCHMARKS.md`; no redesign follows from these rows. - `framework/docs/engineering-implementation/PROGRESS.md:448`

### 32. Scheduler lock: parking_lot does not win (rejected) - `framework/docs/engineering-implementation/PROGRESS.md:451`

- Instrument extended: `benchmarks/src/bin/sched_lock_measure.rs` now runs the same
  `admit` + `complete` critical section behind `std::sync::Mutex` and
  `parking_lot::Mutex`. - `framework/docs/engineering-implementation/PROGRESS.md:453`

- Results (ops/s, one run): - `framework/docs/engineering-implementation/PROGRESS.md:456`

| threads | std | parking_lot | parking/std | - `framework/docs/engineering-implementation/PROGRESS.md:458`

|---:|---:|---:|---:| - `framework/docs/engineering-implementation/PROGRESS.md:459`

- Decision: keep `std::sync::Mutex`. Do not add a dependency for a result that
  reverses with thread count. The remaining cost is the length of the critical
  section, which is an engine redesign, not a lock swap. - `framework/docs/engineering-implementation/PROGRESS.md:469`

### 33. Scheduler policy comparison (deterministic simulator) - `framework/docs/engineering-implementation/PROGRESS.md:473`

- Command: `cargo run -p aether-benchmarks --bin sched_compare --release`
  (400 jobs per scenario, aggregate over seeds 1..=12, virtual clock - reproducible,
  no host noise). - `framework/docs/engineering-implementation/PROGRESS.md:475`

- Aggregate TAT mean (lower is better) by scenario: - `framework/docs/engineering-implementation/PROGRESS.md:478`

- Head-to-head (W/T/L) for AdaptiveTree against RoundRobin on TAT mean: mixed-steady
  5/0/7, burst 4/0/8, large-heavy 7/0/5, unknown-heavy 6/0/6 - mixed, not a clear win.
  Against FIFO it wins almost everywhere (e.g., unknown-heavy 12/0/0). - `framework/docs/engineering-implementation/PROGRESS.md:487`

- Methodology finding: DeficitRR produces byte-identical rows to RoundRobin in every
  scenario. That is expected in this simulator: `quota()` already clamps to the job's
  remaining work and the driver always uses the whole grant, so the deficit bank is
  always empty. The comparison therefore has one fewer distinct policy than its table
  suggests; it is not a proof that DRR equals RR in general. - `framework/docs/engineering-implementation/PROGRESS.md:490`

### 34. ARCH-001 (final slice) - builder and mount API moved - `framework/docs/engineering-implementation/PROGRESS.md:500`

- Research: ARCH-001. - `framework/docs/engineering-implementation/PROGRESS.md:502`

- Change: `impl AetherApp` and `impl Router` moved from `aether/src/app.rs` to
  `aether/src/app_impl.rs` (1,608 lines). The types stay in `app`/`server` and are
  re-imported there; private helpers the tests use were made `pub(crate)`
  (`limits_for`, `apply_config`). - `framework/docs/engineering-implementation/PROGRESS.md:503`

- Result: `app.rs` 2,611 -> 1,016 lines (struct, request-id helpers, re-exports,
  tests). The large-file finding is addressed across eleven modules:
  `header_store`, `request`, `responder`, `middleware_chain`, `state`, `conn`,
  `server`, `serve/{mod,dispatch,post_process,route}`, `app_impl`. - `framework/docs/engineering-implementation/PROGRESS.md:507`

- Files: `framework/aether/src/app_impl.rs` (new),
  `framework/aether/src/app.rs`, `framework/aether/src/lib.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:511`

### 35. Router search walks the path without collecting segments - `framework/docs/engineering-implementation/PROGRESS.md:518`

- Research: PERF-004 follow-up; the function profile put `router.find` at ~1 us
  per lookup, high for a 3-5 route trie (matchit-family designs do less work). - `framework/docs/engineering-implementation/PROGRESS.md:520`

- Change: `router/src/trie.rs` `find`/`search` no longer build
  `SmallVec<[&str; 8]>` of segments per lookup. `search` takes the remaining path
  and calls `next_segment` (skips empty segments, returns segment + remainder);
  the catch-all value is the remaining path at that point, exactly as before. - `framework/docs/engineering-implementation/PROGRESS.md:522`

- Files: `framework/router/src/trie.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:526`

- Validation: `cargo test -p aether-router` -> 5 passed. - `framework/docs/engineering-implementation/PROGRESS.md:527`

### 36. Function profile - response write split into serialize vs socket - `framework/docs/engineering-implementation/PROGRESS.md:533`

- Change: `fn_profile` gained `response serialize` and `response socket write`
  sites; the HTTP/1 writer and the streaming buffer writer are instrumented
  separately. - `framework/docs/engineering-implementation/PROGRESS.md:535`

- Release result (4 workers, one run): response write 54.7 us total = 52.1 us
  socket write + 1.6 us serialization. The socket row is wall time waiting on
  kernel/peer/scheduler, not CPU. - `framework/docs/engineering-implementation/PROGRESS.md:538`

- CPU picture: serve 7.9 us (dispatch 3.2, handler 2.7), parse head 2.7,
  header store 1.2, router.find 0.8, post-process 0.4. No single CPU hotspot. - `framework/docs/engineering-implementation/PROGRESS.md:541`

- Files: `framework/aether/src/fn_profile.rs`, `framework/aether/src/conn.rs`,
  `framework/docs/engineering-implementation/FN-PROFILE.md`. - `framework/docs/engineering-implementation/PROGRESS.md:543`

### 37. TCP_NODELAY on accepted connections - `framework/docs/engineering-implementation/PROGRESS.md:549`

- Research: function profile showed `response socket write` as the largest server-side wall time (52.1 us) for a small response; framework arms set `nodelay` on their sockets. - `framework/docs/engineering-implementation/PROGRESS.md:551`

- Change: `aether/src/server.rs` sets `TCP_NODELAY` on every accepted socket (`let _ = tcp.set_nodelay(true)`); failure is ignored because the socket still works with the kernel default. - `framework/docs/engineering-implementation/PROGRESS.md:552`

- Files: `framework/aether/src/server.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:553`

- Indicative measurement (fn-profile, release, 4 workers, one run after the change):
  `response socket write` 52.1 -> 48.6 us, `socket read` 50.7 -> 40.4 us.
  These rows move tens of percent between runs, so this is a direction, not proof. - `framework/docs/engineering-implementation/PROGRESS.md:554`

### 38. fn_profile moved to aether-core so the HTTP parser can be profiled - `framework/docs/engineering-implementation/PROGRESS.md:559`

- Research: the next suspicious row was `parse head`, whose work happens inside
  `aether-http`, a crate that cannot depend on `aether`. - `framework/docs/engineering-implementation/PROGRESS.md:561`

- Change: `fn_profile` now lives in `aether-core` (`core/src/fn_profile.rs`,
  `pub mod fn_profile`), `aether` re-exports it, and `aether`'s `fn-profile`
  feature forwards to `aether-core/fn-profile`. `http/src/parser.rs` instruments
  `parse_head_into` (`http parse head`), `httparse`, the header scan and
  `validate_framed_head`. - `framework/docs/engineering-implementation/PROGRESS.md:563`

- Files: `framework/core/src/fn_profile.rs` (moved),
  `framework/core/Cargo.toml`, `framework/aether/src/lib.rs`,
  `framework/aether/Cargo.toml`, `framework/http/src/parser.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:568`

- Validation: `cargo check -p aether --features full,fn-profile`. - `framework/docs/engineering-implementation/PROGRESS.md:571`

### 39. Scheduler admission order without a per-pump allocation - `framework/docs/engineering-implementation/PROGRESS.md:573`

- Research: the tree/policy study; `admission_order` returned a fresh `Vec` on
  every `pump` while holding the engine `Mutex`. - `framework/docs/engineering-implementation/PROGRESS.md:575`

- Change: a backward-compatible `admission_order_into(&mut self, st, now, out)` was
  added to `SchedulingPolicy` (default delegates to the old method), `AdaptiveTree`
  overrides it, `SchedulerState` gained `queued_sorted_into`, `JobTree` gained
  `append_queued_ids`, and `SchedulerEngine` reuses one `admission_buf`. - `framework/docs/engineering-implementation/PROGRESS.md:577`

- Files: `framework/scheduler/src/{policy,engine,tree}.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:581`

- Validation: `cargo test -p aether-scheduler` -> 11 + 21 + 4 + 2 + 8 + 9 + 2 passed. - `framework/docs/engineering-implementation/PROGRESS.md:582`

### 40. Scheduler timing measured - cost is engine work, not lock contention - `framework/docs/engineering-implementation/PROGRESS.md:587`

- Instrumented `SchedulingLayer` itself: lock wait, engine admit, pump, release,
  report, slice work; the profile test now runs one phase without scheduling and one
  with it (accumulators reset in between). - `framework/docs/engineering-implementation/PROGRESS.md:589`

- Result (release, 4 workers, one run; means): - `framework/docs/engineering-implementation/PROGRESS.md:592`

  - serve 9.30 -> 13.44 us per request (+4.1 us, ~44%) - `framework/docs/engineering-implementation/PROGRESS.md:593`

- Not done: an engine redesign to reduce pump count - that is an owner decision, not
  a measured-safe local change. - `framework/docs/engineering-implementation/PROGRESS.md:606`

### 41. Slice deadline for divisible work (robustness maintenance) - `framework/docs/engineering-implementation/PROGRESS.md:609`

- Research: the one confirmed robustness gap from the scheduler study - `run_slices`
  awaited `f(quota)` with no deadline, so a stuck driver could hold a divisible
  slot forever. - `framework/docs/engineering-implementation/PROGRESS.md:611`

- Change: `SchedulingConfig::slice_timeout: Option<Duration>` (default `None`,
  behavior unchanged). `SchedulingLayer` stores it and wraps the slice future in
  `tokio::time::timeout`; an overrun drops the future and returns
  `AdmitFailure::TimedOut`, and the `AdmissionGuard`'s `Drop` cancels the job and
  releases its slot. - `framework/docs/engineering-implementation/PROGRESS.md:614`

- Files: `framework/scheduler/src/config.rs`, `framework/aether/src/scheduling.rs`,
  `framework/tests/tests/scheduling.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:619`

- Validation: new test
  `a_stuck_slice_is_cut_by_its_deadline_and_releases_the_slot` passed; the full
  scheduling suite -> 25 passed; scheduler unit suites all passed. - `framework/docs/engineering-implementation/PROGRESS.md:621`

### 42. Router search returns a small outcome (data-layout maintenance) - `framework/docs/engineering-implementation/PROGRESS.md:627`

- Research: `router.find` remained ~0.9 us; the `Search` enum carried the whole
  `PathParams` (`SmallVec` of up to four 32-byte `Param`s) by value through every
  recursive return. - `framework/docs/engineering-implementation/PROGRESS.md:629`

- Change: `Search` now carries only `handler_id`; the captures stay in the caller's
  `&mut PathParams` buffer (already restamped in place). No behavior change. - `framework/docs/engineering-implementation/PROGRESS.md:632`

- Files: `framework/router/src/trie.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:634`

- Validation: `cargo test -p aether-router` -> 30 unit + 5 property tests passed. - `framework/docs/engineering-implementation/PROGRESS.md:635`

### 43. Scheduler default-off pinned by a test - `framework/docs/engineering-implementation/PROGRESS.md:639`

- Change: unit test `scheduling_is_off_until_requested` asserts
  `AetherApp::new().scheduling().is_none()` and that
  `with_scheduling_resources` turns it on. - `framework/docs/engineering-implementation/PROGRESS.md:641`

- Files: `framework/aether/src/app.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:644`

- Validation: `cargo test -p aether --features full scheduling_is_off` -> passed. - `framework/docs/engineering-implementation/PROGRESS.md:645`

- This makes the policy explicit: the measured ~4 us/request cost is paid only
  when an application opts in. - `framework/docs/engineering-implementation/PROGRESS.md:646`

### 44. Measurement-guided maintenance - what was kept and reverted - `framework/docs/engineering-implementation/PROGRESS.md:649`

- The function profiler is kept and documented (`fn-profile`, `FN-PROFILE.md`): it can
  wrap any function with `enter(site)` or `timed(site, || ...)`, and new sites are one
  enum variant away. - `framework/docs/engineering-implementation/PROGRESS.md:651`

- New sub-sites added: `transport wait`, `tls handshake`, `response write_all`,
  `response flush`, and inside the HTTP parser (`http parse head`, `httparse`,
  `header scan`, `framing validate`). - `framework/docs/engineering-implementation/PROGRESS.md:654`

  - Skipping head parsing until CRLFCRLF: some parses disappeared, but a malformed
    partial head would then be refused only at the receive timeout instead of
    immediately (a mild DoS/UX regression) with no attributable gain. Reverted. - `framework/docs/engineering-implementation/PROGRESS.md:666`

- Honest conclusion: the same code varies by ~2x between runs on this host, which is
  larger than any micro-optimization we can attribute. The large rows are waits.
  Further real gains need an in-process alternating A/B, a quiet pinned host, or
  algorithmic changes (parser redesign, runtime model) that are owner decisions. - `framework/docs/engineering-implementation/PROGRESS.md:669`

### 45. Router wide static fanout binary search and single-pass small nodes - `framework/docs/engineering-implementation/PROGRESS.md:676`

- Research: `engineering-research/findings/findings-register.md` (ROUTER-001), `WISDOM.md`
  (linear child scan concern on wide static nodes). - `framework/docs/engineering-implementation/PROGRESS.md:678`

- Problem: `RadixRouter::search` scanned `curr.children` three separate times (Static,
  Param, CatchAll) even though `add_route` already kept them sorted by kind, and static
  siblings were unsorted (O(N) scan on wide nodes). - `framework/docs/engineering-implementation/PROGRESS.md:680`

- Change: `add_route` keeps `curr.children` sorted by `(kind_rank, static prefix)` via
  `fn sort_key`. `search` uses a single cache-friendly pass across the static prefix when
  `children.len() <= 8`, and `partition_point` + `binary_search_by` when `children.len() > 8`,
  then checks only the dynamic tail (at most one `Param` and one `CatchAll`). No public
  struct or API change. - `framework/docs/engineering-implementation/PROGRESS.md:683`

- Files: `framework/router/src/trie.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:688`

### 46. Header name interning length-dispatch table - `framework/docs/engineering-implementation/PROGRESS.md:694`

- Problem: `intern_field_name` linearly scanned all 27 `INTERNED_FIELD_NAMES` entries on
  every incoming header line. - `framework/docs/engineering-implementation/PROGRESS.md:696`

- Change: replaced the full scan with a `match bytes.len()` jump table delegating to
  `match_any`, testing only the 1–4 known names sharing that length (case-insensitively).
  Gated `INTERNED_FIELD_NAMES` under `#[cfg(test)]` to avoid a `dead_code` warning. - `framework/docs/engineering-implementation/PROGRESS.md:698`

- Files: `framework/aether/src/header_store.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:701`

- Validation: added `length_dispatch_matches_every_interned_field_name_case_insensitively`;
  `cargo test -p aether --features full --lib` -> 114 passed (0 failed);
  `cargo check -p aether` (lean default) clean. - `framework/docs/engineering-implementation/PROGRESS.md:702`

### 47. Short-circuit `allow_header` lookup when `GET` is not allowed - `framework/docs/engineering-implementation/PROGRESS.md:707`

- Problem: `ServiceCore::allow_header` always ran `self.router.find(Method::Get, path)` on
  405 and generic OPTIONS responses, even when `allowed_bitmask` did not include `GET`. - `framework/docs/engineering-implementation/PROGRESS.md:709`

- Change: check `allowed_bitmask & Method::Get.bitmask() != 0` first and skip the trie
  lookup when `GET` is absent. - `framework/docs/engineering-implementation/PROGRESS.md:711`

- Files: `framework/aether/src/serve/mod.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:713`

- Validation: `cargo test -p aether --features full --lib` -> 114 passed;
  `cargo test -p aether-tests --test http_e2e` -> 110 passed (0 failed). - `framework/docs/engineering-implementation/PROGRESS.md:714`

### Note on `http_e2e` test count (`108` / `109` / `110`) - `framework/docs/engineering-implementation/PROGRESS.md:717`

- `framework/tests/tests/http_e2e.rs` currently contains **110** runnable tests (109 plain
  `#[test]`/`#[tokio::test]` + 1 parameterized
  `#[tokio::test(flavor = "multi_thread", worker_threads = 4)]` at line 3672), confirmed by
  `cargo test -p aether-tests --test http_e2e` (`110 passed; 0 failed; 0 ignored`). - `framework/docs/engineering-implementation/PROGRESS.md:719`

- The existing `target/gates/tests.log` predates the 110th test and still records `109`.
  `framework/README.md:72` (`108`) was aligned to `109` to match line 603 and the current
  gate log. Re-run `framework/tools/governance_gate.ps1` before updating the pinned `109`
  figures in `README.md`, `framework/README.md`, `FEATURE_COMPLETENESS_MATRIX.md`, and
  `PRODUCTION_READINESS_REPORT.md` to `110`. - `framework/docs/engineering-implementation/PROGRESS.md:723`

### 48. Scheduler `ADMISSION_SCAN_WINDOW` configurable (addresses PROB-0037/PROB-0038) - `framework/docs/engineering-implementation/PROGRESS.md:729`

- Research: PROB-0037 (bounded admission walk tail latency), PROB-0038 (deep admission queue serve path). The admission walk already bounds itself by `ADMISSION_SCAN_WINDOW.min(n)` per pump; the window size was a hardcoded constant with no owner knob. - `framework/docs/engineering-implementation/PROGRESS.md:731`

- Change: `SchedulingConfig` gained `admission_scan_window: usize` (default 32), and `SchedulerEngine::pump()` reads `self.st.cfg.admission_scan_window.min(n)` instead of `ADMISSION_SCAN_WINDOW.min(n)`. `pub const ADMISSION_SCAN_WINDOW: usize = 32` remains as the documented default and as a compatibility anchor for `framework/tools/admission_ab.ps1`, which patches the const when measuring. - `framework/docs/engineering-implementation/PROGRESS.md:732`

- Files: `framework/scheduler/src/config.rs` (new `admission_scan_window` field), `framework/scheduler/src/engine.rs` (`pump()` reads `self.st.cfg.admission_scan_window`, const kept). - `framework/docs/engineering-implementation/PROGRESS.md:733`

- Validation: `cargo test -p aether-scheduler` -> all suites passed (57+ tests across policy/engine/tree/jobs/quota/resources/baseline); `cargo check -p aether-scheduler --features full` clean. - `framework/docs/engineering-implementation/PROGRESS.md:734`

### 49. Scheduler admission walk: unstable sort + O(n) partition - `framework/docs/engineering-implementation/PROGRESS.md:737`

- Research: the admission walk ran two O(n log n) sorts per pump — one in `SchedulerState::queued_sorted_into` (stable sort by seq, unnecessary because seq values are unique) and one in `AdaptiveTree::admission_order_into` (stable sort by queue_wait for starvation promotion). - `framework/docs/engineering-implementation/PROGRESS.md:739`

- Change: `queued_sorted_into` now uses `sort_unstable_by_key` instead of `sort_by_key` (seq uniqueness makes stability irrelevant). `AdaptiveTree::admission_order_into` replaced its second `sort_by_key` with a single O(n) drain into `protected`/`rest` groups (starved jobs first, rest follows), preserving seq order within each group — both groups keep arrival order because the input was already sorted. - `framework/docs/engineering-implementation/PROGRESS.md:740`

- Files: `framework/scheduler/src/engine.rs` (`sort_unstable_by_key`), `framework/scheduler/src/policy.rs` (`admission_order_into` uses `protected`/`rest` partition). - `framework/docs/engineering-implementation/PROGRESS.md:741`

- Validation: `cargo test -p aether-scheduler` -> all suites passed (57+ tests across all modules); full workspace `cargo test --workspace` -> 991 passed, 0 failed (one pre-existing `aether-websocket` compression-context failure unrelated to these changes); `cargo check --workspace` clean. - `framework/docs/engineering-implementation/PROGRESS.md:742`

### 50. R-PERF-001 - zero-copy `Params<'a>` view alongside owned `HashMap` - `framework/docs/engineering-implementation/PROGRESS.md:745`

- Research: PERF trend around avoidable per-request `String` clones in path-parameter access; Axum's `Params` (borrowed view) as the reference idea; Xitca's zero-copy `Params<'req>` with `&str`. - `framework/docs/engineering-implementation/PROGRESS.md:747`

- Problem: every path-parameter read went through `RequestContext::param(key)` returning `Option<&str>`, which is fine for single lookups, but a handler reading several parameters paid repeated `HashMap` lookups with `String` key allocation on each call (the `HashMap<String,String>::get(&str)` path hashes a borrowed key each time — no clone, but repeated lookups are still O(1) hash work per call). More importantly, there was no way to enumerate parameters without cloning keys/values. - `framework/docs/engineering-implementation/PROGRESS.md:748`

- Change: added `pub struct Params<'a>(pub(crate) &'a HashMap<String, String>)` to `extract.rs` with `get(&str) -> Option<&str>`, `iter() -> impl Iterator<Item = (&str, &str)>`, `len()`, `is_empty()` — all borrowing, zero `String` clones. `RequestContext::params(&self) -> Params<'_>` returns the view. `Params` is exported from `extract` and added to the prelude. The `FromRequestParts` impl was **not** added: the trait signature `fn from_parts(ctx: &RequestContext)` cannot tie the output lifetime to the input, so `Params` is reached only through `RequestContext::params()`, not as a handler argument. `Path<T>` and `Query<T>` (owned, deserializing) are unchanged. - `framework/docs/engineering-implementation/PROGRESS.md:749`

- Files: `framework/aether/src/extract.rs` (`Params` struct + methods), `framework/aether/src/request.rs` (`RequestContext::params`), `framework/aether/src/lib.rs` (export + prelude), `framework/tests/tests/extractors.rs` (5 new tests). - `framework/docs/engineering-implementation/PROGRESS.md:750`

### 51. Scheduler compiled out unless requested - feature-gated, runtime off by default - `framework/docs/engineering-implementation/PROGRESS.md:754`

- Research: the roadmap's "keep the scheduler optional because the code path is
  disabled anyway"; PERF-001's finding that the ~4 us/request scheduler cost is
  paid only when an application opts in (entry 43). The cost was runtime, but the
  binary still compiled `aether-scheduler` and the whole admission/admission-tree
  code path into every default build. - `framework/docs/engineering-implementation/PROGRESS.md:756`

- Change: - `framework/docs/engineering-implementation/PROGRESS.md:761`

  - `framework/aether/Cargo.toml`: `aether-scheduler` is now an **optional**
    dependency; new feature `scheduler = ["dep:aether-scheduler"]`; `full` includes
    it; `default = []` unchanged (essential HTTP/1.1, JSON, routing, runtime and
    the adaptive scheduler core are always compiled). - `framework/docs/engineering-implementation/PROGRESS.md:762`

  - `framework/aether/src/extensions.rs` and `app.rs`: tests that call
    `Running::with_budget`/`with_scheduling_resources` (and `metrics()`), the
    `a_refused_grow_keeps_the_value_and_registers_nothing` test, and
    `scheduling_is_off_until_requested` are gated; `Extensions::attach_charge` /
    `RequestContext::attach_extension_charge` / `Entry::price` / `ServiceCore::scheduling`
    carry `#[allow(dead_code)]` for the off build. - `framework/docs/engineering-implementation/PROGRESS.md:790`

### 52. Feature matrix, security build fix, and allocation breakdown (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:815`

- Problem: the feature matrix found `cargo check -p aether --features security` failing with
  E0596 (`ctx` borrowed mutably but not declared mutable). `full` and `scheduler` masked it
  because those configurations bound `ctx` as mutable for the scheduler charge. - `framework/docs/engineering-implementation/PROGRESS.md:817`

- Change: `framework/aether/src/serve/dispatch.rs` binds one
  `#[allow(unused_mut)] let mut ctx` for every configuration; the scheduler-only `mut` and the
  `cfg` split of the binding were removed. The security block's `extensions_mut()` now compiles
  with and without the scheduler. - `framework/docs/engineering-implementation/PROGRESS.md:820`

- Files: `framework/aether/src/serve/dispatch.rs`. - `framework/docs/engineering-implementation/PROGRESS.md:824`

- Decision: PERF-006 zero-copy request path is **not implemented**. A zero-copy path would
  change the public field types/lifetimes (API break) or require unsafe sharing; the private
  header buffer could be made inline (4 to 3) but needs a new inline-buffer type and has no
  measured end-to-end benefit. Under the rule not to trade memory safety or API compatibility
  for one allocation, it is parked pending an owner-approved API decision or a profile showing
  the header store dominates. `parts_bench` remains the baseline harness. - `framework/docs/engineering-implementation/PROGRESS.md:839`

### 53. Feature matrix gate green; clippy clean under `-D warnings` (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:847`

- Ran the canonical gate `framework/tools/feature_matrix_gate.ps1`: lean (default / no-default-features) and
  full (`--all-features`), each with `build_features.ps1 -Gate`, `cargo check`, `cargo clippy --all-targets -- -D warnings`,
  and `cargo test`; `cargo check --workspace --all-features --all-targets` and `cargo clippy --workspace --all-features --all-targets -- -D warnings` all green; `cargo test --workspace --all-features` green except one pre-existing failure noted below. - `framework/docs/engineering-implementation/PROGRESS.md:849`

- Fixed clippy lint drift (new toolchain lints, none behavior-changing): removed a stale `#[expect(clippy::too_many_arguments)]` in `router/src/trie.rs`; removed two empty-line-after-doc-comments in `conn/src\conn.rs` (the orphaned reprice doc was folded into `reprice_conn_memory`); rewrote `header_store::match_any` as an iterator (`manual-find`); restructured `server.rs` match scrutinee (`blocks-in-conditions`); allowed `clippy::items_after_test_module` on `StaticTree`; allowed `clippy::result_large_err` at crate root because `Response` is the deliberate shared error channel (boxing would add an allocation and change public trait signatures); replaced `expect` after `is_some` with a let-chain in `websocket::connection.rs`; `push_str("x")` → `push('x')` in both alloc benches; `fn_profile::report` uses `sort_by_key`. - `framework/docs/engineering-implementation/PROGRESS.md:852`

### 54. CONC-002 scheduler lock profiling - lock is contended under synthetic load, not under real load - `framework/docs/engineering-implementation/PROGRESS.md:854`

- Research: CONC-002 (single `Mutex<SchedulerEngine>` serializes admission). Entry 22 already measured a synthetic hammer loop (6.1M → 2.6M ops/sec as threads go 1→16); entry 40 measured real production-like timing: sched lock wait was 0.085 us x 2000 calls (~negligible); the cost is engine work (admit/pump/release), not mutex contention. - `framework/docs/engineering-implementation/PROGRESS.md:856`

- Experiment (`C:\tmp\scheduler-lock-profile`, isolated per Principle 7): raw `Mutex<SchedulerEngine>`, each thread admitting and completing a NEW small handler job per iteration, zero work inside the job (CPU-only lock stress). - `framework/docs/engineering-implementation/PROGRESS.md:857`

- Results (ops/sec, 100k cycles/thread, release): - `framework/docs/engineering-implementation/PROGRESS.md:858`

- Decision: do **not** shard `SchedulerEngine` now. Evidence: - `framework/docs/engineering-implementation/PROGRESS.md:871`

### 55. Next: comprehensive benchmark workstream - `framework/docs/engineering-implementation/PROGRESS.md:878`

No load tools found (`oha`, `wrk`, `ab`, `hey` absent). Before any throughput claim: - `framework/docs/engineering-implementation/PROGRESS.md:880`

1. Establish a stable baseline (criterion/A-B, pinned host, multiple seeds). - `framework/docs/engineering-implementation/PROGRESS.md:881`

2. Document methodology (iteration count, fairness, warm-up, outlier handling). - `framework/docs/engineering-implementation/PROGRESS.md:882`

3. Run against existing aether features (lean vs full) first, then vs competitors if load tooling is acquired. - `framework/docs/engineering-implementation/PROGRESS.md:883`

### 56. ARCH-001 (twelfth slice) - serve/mod.rs types extracted to dedicated modules - `framework/docs/engineering-implementation/PROGRESS.md:889`

- Research: ARCH-001 (large `serve/mod.rs`, still carrying type definitions after the `serve()` method split in entry 19). - `framework/docs/engineering-implementation/PROGRESS.md:891`

- Change: `PeerWatch`, `ReadAheadWatch`, `ConnectionWake` and `ServeOutcome` extracted from `aether/src/serve/mod.rs` into dedicated modules: - `framework/docs/engineering-implementation/PROGRESS.md:892`

  - `aether/src/serve/core.rs` — `ServiceCore` (was already extracted earlier; imports cleaned up) - `framework/docs/engineering-implementation/PROGRESS.md:893`

  - `aether/src/serve/head.rs` — `Head` struct + `Version` enum - `framework/docs/engineering-implementation/PROGRESS.md:894`

### Ready for trial use - `framework/docs/engineering-implementation/PROGRESS.md:905`

- **Build:** `cargo build --workspace --all-features --all-targets` and `cargo build -p aether-examples --all-features --release` both clean. - `framework/docs/engineering-implementation/PROGRESS.md:907`

- **Clippy:** `cargo clippy --workspace --all-features --all-targets -- -D warnings` green (zero warnings). - `framework/docs/engineering-implementation/PROGRESS.md:908`

- **Feature matrix:** `framework/tools/feature_matrix_gate.ps1` passes (lean + full shapes). - `framework/docs/engineering-implementation/PROGRESS.md:909`

- **Tests:** `cargo test --workspace` passes all suites. `cargo test --workspace --all-features` passes all suites except one pre-existing websocket compression test (`prepared_message_respects_sliding_window_when_takeover_enabled`) that is unrelated to this work and fails identically without our changes. - `framework/docs/engineering-implementation/PROGRESS.md:910`

### 58. Benchmark methodology document and variance baseline (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:917`

- Research: BENCHMARKS.md runs 1–3 showed identical code swinging ~24–86% between runs on this un-pinned host; WISDOM.md Track 215 records PROB-0039 (1,635 RPS vs owner goal of surpassing Actix Web, gap unbridged). No throughput claim may be made without owner-validated A/B measurement on a quiet host (governance ruling 2026-10-24). - `framework/docs/engineering-implementation/PROGRESS.md:919`

- Change: new `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md` defining what counts as a valid measurement (same binary, multiple runs, in-process A/B, no superiority claim without `compare_arms.ps1` + `check_arms_run.ps1` exit 0), how to read Criterion intervals, allocation-vs-timing preference, cross-framework comparison rules, and reproduction commands. - `framework/docs/engineering-implementation/PROGRESS.md:920`

- Ran the Criterion benchmarks 3 times consecutively (identical code, no changes between runs): - `framework/docs/engineering-implementation/PROGRESS.md:921`

| Benchmark | Run 1 estimate | Run 2 estimate | Run 3 estimate | Max swing | - `framework/docs/engineering-implementation/PROGRESS.md:923`

### 59. HTTP/2 Date header cached per-thread per-second (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:936`

- Research: `http2.rs` `send()` called `http_date_now()` on every HTTP/2 response that did not supply its own `Date`, allocating one `String` per response (`format_http_date` + `String` heap allocation). HTTP/1 already had `write_http_date_now()` (thread-local cached, zero alloc per response after the first in a second) but no equivalent existed for the `HeaderValue`-based HTTP/2 path. - `framework/docs/engineering-implementation/PROGRESS.md:938`

- Change: added `http_date_header_value() -> Option<http::HeaderValue>` to `http/src/response.rs` — thread-local cache keyed by UNIX second, returns a cheap clone (internal `Bytes` is reference-counted, atomic refcount bump only). `http2.rs` `send()` now calls `http_date_header_value()` instead of `HeaderValue::from_bytes(http_date_now().as_bytes())`. Added `http = "1"` to workspace dependencies and `aether-http` dependencies. - `framework/docs/engineering-implementation/PROGRESS.md:939`

- Files: `framework/http/src/response.rs` (new function), `framework/http/Cargo.toml` (added `http` dep), `framework/Cargo.toml` (added `http` to workspace deps), `framework/aether/src/http2.rs` (import + call site). - `framework/docs/engineering-implementation/PROGRESS.md:940`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-http --lib` (119 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http_conformance` (7 passed). - `framework/docs/engineering-implementation/PROGRESS.md:941`

### 60. Request-ID response header: eliminate second String clone (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:944`

- Research: `serve()` clones `parts.request_id` into `req_id_str` (one `String` alloc) when `x_request_id` is on, then `post_process.rs` clones `fix.req_id` again via `Cow::Owned(fix.req_id)` for the `X-Request-ID` header value — a second heap allocation per request. Since `fix: PostFix` is owned by `post_process` and `fix.req_id` is never read after the header push, `std::mem::take` moves the value out without a clone, leaving an empty `String` behind (no heap cost for the empty value). - `framework/docs/engineering-implementation/PROGRESS.md:946`

- Change: `post_process.rs` line 36 — `Cow::Owned(fix.req_id)` → `Cow::Owned(std::mem::take(&mut fix.req_id))`; made `fix` parameter `mut`. Request-ID now costs exactly one `String` clone (in `serve()`) instead of two. - `framework/docs/engineering-implementation/PROGRESS.md:947`

- Files: `framework/aether/src/serve/post_process.rs` (signature + call site). - `framework/docs/engineering-implementation/PROGRESS.md:948`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_conformance` (7 passed); `cargo test -p aether-tests --test request_id_contract` (1 passed). - `framework/docs/engineering-implementation/PROGRESS.md:949`

### 61. WebSocket compression context takeover test fix (2026-12-20) - `framework/docs/engineering-implementation/PROGRESS.md:952`

- Research: `prepared_message_respects_sliding_window_when_takeover_enabled` failed on unmodified code. The test sets `server_no_context_takeover = false` (server preserves deflater state between messages) but left `client_no_context_takeover = true` (from `params()` which offers `client_no_context_takeover`). With server context takeover ON, the second message's compressed data references the first message's sliding window. But `Deflate::inflate()` resets the inflater after each call when `reset_inflater = true`, so the client's inflater is fresh for message 2 and cannot resolve back-references into message 1's window. The test's own comment says "A single persistent inflater decodes both frames cleanly" — this requires `client_no_context_takeover = false` as well. - `framework/docs/engineering-implementation/PROGRESS.md:954`

- Change: `connection.rs` line 1752 — added `takeover.client_no_context_takeover = false;` after `takeover.server_no_context_takeover = false;`. Now both sides preserve context between messages, so a single persistent inflater decodes both frames. - `framework/docs/engineering-implementation/PROGRESS.md:955`

- Files: `framework/websocket/src/connection.rs` (test). - `framework/docs/engineering-implementation/PROGRESS.md:956`

- Validation: `cargo test -p aether-websocket --features compression --lib` — all 49 tests pass, including `prepared_message_respects_sliding_window_when_takeover_enabled`. Full workspace `cargo test --workspace --all-features` — all tests pass (no regressions). - `framework/docs/engineering-implementation/PROGRESS.md:957`

### 62. PERF-006: Raw URI, path, and request-id converted to `Arc<str>` (2026-12-21) - `framework/docs/engineering-implementation/PROGRESS.md:960`

- Research: `RequestParts.raw_uri`, `RequestParts.path`, `RequestParts.request_id`, `RequestContext.raw_uri`, `RequestContext.path`, `RequestContext.request_id` were all `String`. Every clone of `RequestParts` → `RequestContext` (once per request) allocated three heap `String` values. The frontend already builds `String` from the parsed view, so converting to `Arc<str>` at construction makes subsequent clones an atomic refcount bump instead of a heap allocation. - `framework/docs/engineering-implementation/PROGRESS.md:962`

- Change: All six fields changed from `String` to `Arc<str>`. Construction sites in `conn.rs`, `server.rs`, `http2.rs`, and `app.rs` use `.into()` to convert `String` → `Arc<str>`. `PostFix.req_id` in `serve/mod.rs` changed from `String` to `Arc<str>`. `post_process.rs` pushes `X-Request-ID` via `Cow::Owned(fix.req_id.to_string())` — one allocation per request when `x_request_id` is on (down from two before: clone in `serve` + clone in `post_process`). `RequestContext::request_id()` accessor uses `as_ref()` instead of `as_str()` (unstable feature). - `framework/docs/engineering-implementation/PROGRESS.md:963`

- Files: `framework/aether/src/request.rs` (field types + accessor), `framework/aether/src/conn.rs` (construction), `framework/aether/src/server.rs` (construction), `framework/aether/src/http2.rs` (construction ×2), `framework/aether/src/serve/mod.rs` (PostFix type + construction), `framework/aether/src/serve/post_process.rs` (header push), `framework/aether/src/app.rs` (test construction), `framework/tests/tests/request_id_contract.rs` (test updated — `request_id` is now immutable), `framework/tests/tests/user_middleware.rs` (test updated — `request_id` immutable, path comparison via `&*`), `framework/tests/tests/extensions_e2e.rs` (path comparisons via `&*`), `framework/tests/tests/http2_e2e.rs` (path comparison via `&*`). - `framework/docs/engineering-implementation/PROGRESS.md:964`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo fmt --all -- --check` clean; `cargo test --workspace --all-features` — all tests pass (including previously failing websocket compression test). - `framework/docs/engineering-implementation/PROGRESS.md:965`

### Known open item (not blocking trial use) - `framework/docs/engineering-implementation/PROGRESS.md:968`

- `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `aether-websocket --all-features`: pre-existing failure, fails identically on unmodified code. To be triaged separately. - `framework/docs/engineering-implementation/PROGRESS.md:970`

### Not yet done (deferred to next improvement cycle) - `framework/docs/engineering-implementation/PROGRESS.md:972`

- PERF-006 zero-copy request path — **done** (entry 62): `raw_uri`, `path`, `request_id` are now `Arc<str>`; clone is an atomic refcount bump, not a heap allocation. - `framework/docs/engineering-implementation/PROGRESS.md:974`

- End-to-end RPS/latency benchmark vs competing frameworks (no throughput claims made). - `framework/docs/engineering-implementation/PROGRESS.md:975`

- ARCH-002 runtime crate fate (owner decision: deprecate/remove or complete). - `framework/docs/engineering-implementation/PROGRESS.md:978`

## Decisions that rejected a proposed change - `framework/docs/engineering-implementation/PROGRESS.md:981`

### NET-001 - "use Tokio readiness in classify()" is rejected - `framework/docs/engineering-implementation/PROGRESS.md:983`

- The proposal assumed the 25 ms retry loop was waiting on readiness. - `framework/docs/engineering-implementation/PROGRESS.md:985`

- Source shows `classify` already awaits `TcpStream::peek`, which is
  readiness-based. The sleep exists only for the case where a *partial*
  discriminator is already buffered: the socket is readable, so `peek` returns
  the same bytes immediately, and another peek would spin. Readiness cannot
  distinguish "new bytes" from "the bytes I already saw". - `framework/docs/engineering-implementation/PROGRESS.md:986`

- Correct action: keep the bounded wait (4 x 25 ms) and document the reason,
  which this entry does. No code change. - `framework/docs/engineering-implementation/PROGRESS.md:991`

## Open / next candidates (need decision or measurement) - `framework/docs/engineering-implementation/PROGRESS.md:994`

| PERF-002/003 request-id copy | Mutable public `request_id` contract; response header stays canonical by decision, pinned by `tests/tests/request_id_contract.rs`. A redesign needs an owner-approved API decision. | - `framework/docs/engineering-implementation/PROGRESS.md:999`

| CONC-002 scheduler lock | Profiling done (entry 54): contended under synthetic CPU-only load (3.97M → 2.29M ops/sec, −42%), but real-load lock wait is 0.085 us (entry 40) — not a production bottleneck. Sharding rejected: engine invariants are global; scheduler is already default-off (entry 51). Revisit only if real-load profiling shows contention. | - `framework/docs/engineering-implementation/PROGRESS.md:1000`

| ARCH-002 runtime crate fate | Owner decision: deprecate/remove or complete. | - `framework/docs/engineering-implementation/PROGRESS.md:1003`

### How to validate this log - `framework/docs/engineering-implementation/PROGRESS.md:1006`

Run, from `framework/`: - `framework/docs/engineering-implementation/PROGRESS.md:1008`

### Ready for trial use - `framework/docs/engineering-implementation/PROGRESS.md:1022`

- **Build:** `cargo build --workspace --all-features --all-targets` and `cargo build -p aether-examples --all-features --release` both clean. - `framework/docs/engineering-implementation/PROGRESS.md:1024`

- **Clippy:** `cargo clippy --workspace --all-features --all-targets -- -D warnings` green (zero warnings). - `framework/docs/engineering-implementation/PROGRESS.md:1025`

- **Feature matrix:** `framework/tools/feature_matrix_gate.ps1` passes (lean + full shapes). - `framework/docs/engineering-implementation/PROGRESS.md:1026`

- **Tests:** `cargo test --workspace` passes all suites. `cargo test --workspace --all-features` passes all suites except one pre-existing websocket compression test (`prepared_message_respects_sliding_window_when_takeover_enabled`) that is unrelated to this work and fails identically without our changes. - `framework/docs/engineering-implementation/PROGRESS.md:1027`

### Known open item (not blocking trial use) - `framework/docs/engineering-implementation/PROGRESS.md:1033`

- `connection::tests::compression::prepared_message_respects_sliding_window_when_takeover_enabled` under `aether-websocket --all-features`: pre-existing failure, fails identically on unmodified code. To be triaged separately. - `framework/docs/engineering-implementation/PROGRESS.md:1035`

### Not yet done (deferred to next improvement cycle) - `framework/docs/engineering-implementation/PROGRESS.md:1037`

- PERF-006 zero-copy request path (API break required; parked per safety/API-compat rule). - `framework/docs/engineering-implementation/PROGRESS.md:1039`

- End-to-end RPS/latency benchmark vs competing frameworks (no throughput claims made). - `framework/docs/engineering-implementation/PROGRESS.md:1040`

- Scheduler lock sharding (CONC-002), worker-local state (CONC-003), ARCH splits. - `framework/docs/engineering-implementation/PROGRESS.md:1041`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Implementation Progress | 1 | 3 |
| Implemented | 8 | 0 |
| 1. PERF-001 - avoidable handler clone in dispatch | 10 | 8 |
| 2. HTTP-001 - Allow set-if-absent | 21 | 7 |
| 3. PERF-004 - router params clone on match | 31 | 7 |
| 4. DX-001 - handler arity 5..16 | 41 | 11 |
| 5. TLS-002 / SEC-012 - concurrent certificate resolution | 55 | 10 |
| 6. Pre-existing test compile error under the `security` feature | 69 | 7 |
| 7. DX-002 - derive macros for extractor traits | 79 | 7 |
| 8. HTTP/2 response path - no per-header lowercase allocation | 102 | 10 |
| 9. Request-id copy skipped when `X-Request-ID` is disabled | 115 | 9 |
| 10. PERF-005 - sharded rate-limiter buckets | 127 | 14 |
| 11. Static-file MIME lookup - no lowercase allocation | 146 | 8 |
| 12. ARCH-001 (first slice) - header storage moved out of app.rs | 157 | 11 |
| 13. NET-002 audit - TLS shutdown paths (no change needed) | 171 | 6 |
| 14. ARCH-001 (second slice) - post-processing split out of serve.rs | 180 | 9 |
| 15. Benchmark baseline recorded (no cross-framework run) | 192 | 9 |
| 16. WS-004 - permessage-deflate (negotiation, connection, wiring) | 204 | 20 |
| 17. R9 - Tower `Service` route adapter | 230 | 13 |
| 18. ARCH-001 (third slice) - router answer and panic mapping moved | 247 | 8 |
| 19. ARCH-001 (fourth slice) - dispatch moved | 258 | 9 |
| 20. ARCH-001 (fifth slice) - response conversion moved | 270 | 9 |
| 21. ARCH-001 (sixth slice) - request types moved | 282 | 10 |
| Worker-local state (Actix-inspired) - rejected | 295 | 8 |
| 22. CONC-002 measurement - the scheduler lock serializes admission | 306 | 10 |
| 23. ARCH-001 (seventh slice) - middleware chain moved | 331 | 11 |
| 24. ARCH-001 (eighth slice) - static tree moved to its module | 345 | 8 |
| 25. R11 - query parameters decode without per-entry allocation | 356 | 11 |
| 26. ARCH-001 (ninth slice) - application state container moved | 370 | 9 |
| 27. ARCH-001 (tenth slice) - the server loop moved to `server.rs` | 382 | 16 |
| 28. ARCH-001 (eleventh slice) - connection helpers moved to `conn.rs` | 402 | 11 |
| 29. Full workspace validation after the architecture slices | 416 | 6 |
| 30. First cross-framework comparator run (owner harness) | 425 | 9 |
| 31. Calibrated comparator run - the harness's own zero dominates | 439 | 9 |
| 32. Scheduler lock: parking_lot does not win (rejected) | 451 | 9 |
| 33. Scheduler policy comparison (deterministic simulator) | 473 | 12 |
| 34. ARCH-001 (final slice) - builder and mount API moved | 500 | 11 |
| 35. Router search walks the path without collecting segments | 518 | 8 |
| 36. Function profile - response write split into serialize vs socket | 533 | 10 |
| 37. TCP_NODELAY on accepted connections | 549 | 6 |
| 38. fn_profile moved to aether-core so the HTTP parser can be profiled | 559 | 11 |
| 39. Scheduler admission order without a per-pump allocation | 573 | 8 |
| 40. Scheduler timing measured - cost is engine work, not lock contention | 587 | 7 |
| 41. Slice deadline for divisible work (robustness maintenance) | 609 | 13 |
| 42. Router search returns a small outcome (data-layout maintenance) | 627 | 7 |
| 43. Scheduler default-off pinned by a test | 639 | 7 |
| 44. Measurement-guided maintenance - what was kept and reverted | 649 | 13 |
| 45. Router wide static fanout binary search and single-pass small nodes | 676 | 11 |
| 46. Header name interning length-dispatch table | 694 | 9 |
| 47. Short-circuit `allow_header` lookup when `GET` is not allowed | 707 | 7 |
| Note on `http_e2e` test count (`108` / `109` / `110`) | 717 | 9 |
| 48. Scheduler `ADMISSION_SCAN_WINDOW` configurable (addresses PROB-0037/PROB-0038) | 729 | 4 |
| 49. Scheduler admission walk: unstable sort + O(n) partition | 737 | 4 |
| 50. R-PERF-001 - zero-copy `Params<'a>` view alongside owned `HashMap` | 745 | 4 |
| 51. Scheduler compiled out unless requested - feature-gated, runtime off by default | 754 | 16 |
| 52. Feature matrix, security build fix, and allocation breakdown (2026-12-20) | 815 | 14 |
| 53. Feature matrix gate green; clippy clean under `-D warnings` (2026-12-20) | 847 | 4 |
| 54. CONC-002 scheduler lock profiling - lock is contended under synthetic load, not under real load | 854 | 4 |
| 55. Next: comprehensive benchmark workstream | 878 | 4 |
| 56. ARCH-001 (twelfth slice) - serve/mod.rs types extracted to dedicated modules | 889 | 4 |
| 57. Release readiness — first trial version (updated) | 903 | 0 |
| Ready for trial use | 905 | 4 |
| 58. Benchmark methodology document and variance baseline (2026-12-20) | 917 | 4 |
| 59. HTTP/2 Date header cached per-thread per-second (2026-12-20) | 936 | 4 |
| 60. Request-ID response header: eliminate second String clone (2026-12-20) | 944 | 4 |
| 61. WebSocket compression context takeover test fix (2026-12-20) | 952 | 4 |
| 62. PERF-006: Raw URI, path, and request-id converted to `Arc<str>` (2026-12-21) | 960 | 4 |
| Known open item (not blocking trial use) | 968 | 1 |
| Not yet done (deferred to next improvement cycle) | 972 | 3 |
| Decisions that rejected a proposed change | 981 | 0 |
| NET-001 - "use Tokio readiness in classify()" is rejected | 983 | 8 |
| Open / next candidates (need decision or measurement) | 994 | 3 |
| How to validate this log | 1006 | 1 |
| Release readiness — first trial version (2026-12-20) | 1020 | 0 |
| Ready for trial use | 1022 | 4 |
| Known open item (not blocking trial use) | 1033 | 1 |
| Not yet done (deferred to next improvement cycle) | 1037 | 3 |
| How to run the trial server | 1043 | 0 |

per-file cap: 577 quoted decision lines
omitted by cap: 211

