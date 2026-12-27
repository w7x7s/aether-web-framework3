# Current goal and status

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/WORKING_CONTEXT.md`
- role: governance / kind: markdown / status: live
- size: 39.5 KiB, 304 line(s), sha256 `47c5357f8032`
- modified: 2026-12-21

## Gist (first paragraph, verbatim)

- REQ-0001 remains active: improve Aether through evidence-led correctness, security, performance, and developer experience. The implementation and tests are the source of truth; old test totals, file coordinates, and benchmark figures below are dated snapshots, not current claims. - `.project-governance/WORKING_CONTEXT.md:4`

## Headings

- ## Current goal and status
- ## Latest work: feature-gated build (2026-12-19)
- ## Latest work: ARCH-001 Phase 2 complete (2026-12-20)
- ## Latest work: Benchmark methodology + variance baseline (2026-12-20)
- ## Latest work: HTTP/2 Date header cached per-thread per-second (2026-12-20)
- ## Latest work: Request-ID response header — eliminate second String clone (2026-12-20)
- ## Latest work: WebSocket compression context takeover test fix (2026-12-20)
- ## Latest work: PERF-006 zero-copy request path via Arc<str> (2026-12-21)
- ## Latest work: feature examples, matrix gate and dev live reload (2026-12-19)
- ## Latest work: build feedback and performance (2026-12-18)
- ## Condensed historical record (2026-10-20 to 2026-10-27)
- ## Operating constraints
- ## Index (2026-10-27)
- ## Owner decision (2026-11-24) â€” Linux deferred to phase 2

## Key lines (verbatim)

- [decision] `aether` now declares opt-in features `tls`, `http2`, `websocket`, `security`, `compression`, `openapi` and `full`; essentials (HTTP/1.1, JSON, routing, runtime, scheduler) are always compiled. `aether-middleware` compression is optional behind `compression`. The test crate and benchmark arms opt into `full`, so coverage and the measured binary are unchanged; examples use defaults. - `.project-governance/WORKING_CONTEXT.md:8`
- [verdict] Created `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md`: defines valid measurement criteria (same binary, multiple runs, in-process A/B, no superiority claim without `compare_arms.ps1` + `check_arms_run.ps1` exit 0), Criterion interval reading, allocation-vs-timing preference, cross-framework rules, reproduction commands. - `.project-governance/WORKING_CONTEXT.md:24`
- [number] Validation: `cargo test -p aether-websocket --features compression --lib` — all 49 tests pass including the previously failing test. Full workspace `cargo test --workspace --all-features` — all tests pass (zero regressions). - `.project-governance/WORKING_CONTEXT.md:51`
- [decision] Added a wire regression test `brotli_is_reachable_through_the_app_and_gzip_stays_the_default` in `framework/tests/tests/http_e2e.rs`: Brotli configured through `enable_compression_with` must reach the wire, and the default `enable_compression()` must stay gzip-only. It passed. Suite is now **991 passed / 0 failed / 1 ignored** (64 suites; `http_e2e` 109). All pins describing the old 990/451/108/1486 figures and the two citation coordinates shifted by the new test were re-derived from this run; cite/evidence/count are 0 findings and the feature-matrix gate still passes (lean + full). - `.project-governance/WORKING_CONTEXT.md:69`
- [number] Capability Audit V1 measured existing Cargo/Rust behavior: `aether-examples/basic_api` warm no-op builds had a 382 ms median across three runs, while one comment-only edit in `basic_api.rs` took 3086 ms. A final restoration build took 2290 ms and the temporary comment was removed. These are single-host warm observations, not a clean-build or throughput result. - `.project-governance/WORKING_CONTEXT.md:74`
- [number] The Windows dev watcher now builds its source snapshot with .NET filesystem enumeration instead of PowerShell object traversal. On this 150-file checkout, the five-run scan median changed from 834 ms to 377 ms (about 55% lower); this is polling overhead only. Three warm comment-only edits in `examples/basic_api.rs` rebuilt `basic_api` in 5.1-6.4 s (median 5.2 s); three no-op Cargo runs took 0.745-1.578 s (median 0.814 s). The temporary comment was removed and the restored `dev.ps1 -BuildOnly` build passed. - `.project-governance/WORKING_CONTEXT.md:76`
- [decision] ABI/Panic/Loader validation completed only in `C:/tmp/aether-smartbuild-native-prototype`: `/panic` was caught and returned `panic_contained:true`; unit tests passed for missing DLL, invalid DLL bytes, and ABI mismatch (3/3). A live ABI mismatch was rejected while a 60-second callback remained active with `active_callbacks:1`, and the old `native-v10` response remained available. This is Windows/MSVC evidence only and does not prove general unload, callback, resource, Linux, panic-over-FFI, or memory-lifetime safety. - `.project-governance/WORKING_CONTEXT.md:79`
- [decision] The prototype proves that native hot-patching is technically possible for an explicit Handler boundary, not that arbitrary Rust state/types/API changes are safe or that it belongs in Aether's production runtime yet. It needs ABI boundary ownership, in-flight call lifetime, unload/unload safety, route/middleware rebuild policy, cross-platform verification, and independent review before adoption. - `.project-governance/WORKING_CONTEXT.md:83`

## Decision coverage (verbatim)

### preamble - `.project-governance/WORKING_CONTEXT.md:1`

﻿# Working Context - `.project-governance/WORKING_CONTEXT.md:1`

### Current goal and status - `.project-governance/WORKING_CONTEXT.md:3`

REQ-0001 remains active: improve Aether through evidence-led correctness, security, performance, and developer experience. The implementation and tests are the source of truth; old test totals, file coordinates, and benchmark figures below are dated snapshots, not current claims. - `.project-governance/WORKING_CONTEXT.md:4`

### Latest work: feature-gated build (2026-12-19) - `.project-governance/WORKING_CONTEXT.md:6`

- The owner removed the guarded dependency cleaner on 2026-12-19 (tool, config, fixtures and the dev.ps1 integration): no custom dependency tooling; Cargo features decide what is built. dev.ps1 keeps its build/watch loop and the capability audit (`-Audit`). - `.project-governance/WORKING_CONTEXT.md:7`

- `aether` now declares opt-in features `tls`, `http2`, `websocket`, `security`, `compression`, `openapi` and `full`; essentials (HTTP/1.1, JSON, routing, runtime, scheduler) are always compiled. `aether-middleware` compression is optional behind `compression`. The test crate and benchmark arms opt into `full`, so coverage and the measured binary are unchanged; examples use defaults. - `.project-governance/WORKING_CONTEXT.md:8`

- `framework/tools/build_features.ps1` explains the resolved dependency graph per optional component; `-Gate` fails if a component is built without its gate. Verified: check/clippy clean with no features, all features, each feature alone and key pairs; full workspace tests 990 passed / 0 failed / 1 ignored. - `.project-governance/WORKING_CONTEXT.md:9`

### Latest work: ARCH-001 Phase 2 complete (2026-12-20) - `.project-governance/WORKING_CONTEXT.md:10`

- `serve/core.rs` — `ServiceCore` (already extracted; imports cleaned) - `.project-governance/WORKING_CONTEXT.md:13`

- `serve/head.rs` — `Head` struct + `Version` enum (new) - `.project-governance/WORKING_CONTEXT.md:14`

- `serve/watch.rs` — `PeerWatch` trait + `ReadAheadWatch` struct (new) - `.project-governance/WORKING_CONTEXT.md:15`

- `serve/outcome.rs` — `ConnectionWake` enum (`pub(crate)`) + `ServeOutcome` enum (new) - `.project-governance/WORKING_CONTEXT.md:16`

Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether` 58 unit + 12 doctest + 1 compile-fail passed; `cargo test --workspace` all suites pass except one pre-existing websocket compression test (documented in OWNER_VISION.md Appendix A.3, fails identically on unmodified code). - `.project-governance/WORKING_CONTEXT.md:20`

### Latest work: Benchmark methodology + variance baseline (2026-12-20) - `.project-governance/WORKING_CONTEXT.md:22`

- Created `framework/docs/engineering-implementation/BENCHMARK_METHODOLOGY.md`: defines valid measurement criteria (same binary, multiple runs, in-process A/B, no superiority claim without `compare_arms.ps1` + `check_arms_run.ps1` exit 0), Criterion interval reading, allocation-vs-timing preference, cross-framework rules, reproduction commands. - `.project-governance/WORKING_CONTEXT.md:24`

- Ran Criterion benchmarks 3 times consecutively (identical code): timing swings ~24–86% between runs on this un-pinned host. All timing numbers recorded as "indicative" only. - `.project-governance/WORKING_CONTEXT.md:25`

- Ran `alloc_bench` and `parts_bench` 2 times each: deterministic — parse/write = 0.00 allocs/op; `parts_from_view` = 4.00 allocs/op (raw_uri 1, path 1, header_store 1, request_id 1). - `.project-governance/WORKING_CONTEXT.md:26`

- No code changed; no performance claim made. - `.project-governance/WORKING_CONTEXT.md:27`

### Latest work: HTTP/2 Date header cached per-thread per-second (2026-12-20) - `.project-governance/WORKING_CONTEXT.md:29`

- `http2.rs` `send()` called `http_date_now()` on every HTTP/2 response without a user-supplied `Date`, allocating one `String` per response. HTTP/1 already had a thread-local cached `write_http_date_now()` (zero alloc per response after the first in a second); no equivalent existed for the `HeaderValue`-based HTTP/2 path. - `.project-governance/WORKING_CONTEXT.md:31`

- Added `http_date_header_value() -> Option<http::HeaderValue>` to `http/src/response.rs` — thread-local cache keyed by UNIX second, returns a cheap clone (internal `Bytes` is reference-counted, atomic refcount bump only). `http2.rs` `send()` now calls `http_date_header_value()` instead of `HeaderValue::from_bytes(http_date_now().as_bytes())`. Added `http = "1"` to workspace dependencies and `aether-http` dependencies. - `.project-governance/WORKING_CONTEXT.md:32`

- Files: `framework/http/src/response.rs` (new function), `framework/http/Cargo.toml` (added `http` dep), `framework/Cargo.toml` (added `http` to workspace deps), `framework/aether/src/http2.rs` (import + call site). - `.project-governance/WORKING_CONTEXT.md:33`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-http --lib` (119 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http_conformance` (7 passed). - `.project-governance/WORKING_CONTEXT.md:34`

- No performance claim made; allocation eliminated but not measured end-to-end. - `.project-governance/WORKING_CONTEXT.md:35`

### Latest work: Request-ID response header — eliminate second String clone (2026-12-20) - `.project-governance/WORKING_CONTEXT.md:37`

- `serve()` already clones `parts.request_id` into `req_id_str` (one `String` alloc per request when `x_request_id` is on). `post_process.rs` then cloned `fix.req_id` again via `Cow::Owned(fix.req_id)` for the `X-Request-ID` header — a second heap allocation per request. - `.project-governance/WORKING_CONTEXT.md:39`

- Changed `post_process.rs` line 36 to `Cow::Owned(std::mem::take(&mut fix.req_id))`, moving the value out without a clone (leaves empty `String`, no heap cost). Made `fix` parameter `mut`. Request-ID now costs exactly one `String` clone instead of two. - `.project-governance/WORKING_CONTEXT.md:40`

- Files: `framework/aether/src/serve/post_process.rs` (signature + call site). - `.project-governance/WORKING_CONTEXT.md:41`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo test -p aether-tests --test http_e2e` (110 passed); `cargo test -p aether-tests --test http2_e2e` (90 passed); `cargo test -p aether-tests --test http_conformance` (7 passed); `cargo test -p aether-tests --test request_id_contract` (1 passed). - `.project-governance/WORKING_CONTEXT.md:42`

- No performance claim made; one allocation eliminated but not measured end-to-end. - `.project-governance/WORKING_CONTEXT.md:43`

- `dev.ps1 -LiveReload` serves a dev-only polling helper (`/livereload.js`, `/reload-token`) on `127.0.0.1:35729`; the token rotates only after a successful rebuild/restart, so a subscribed page reloads itself. End-to-end verified 2026-12-19: touching `examples/basic_api.rs` rebuilt and restarted the server, the token changed, and `/health` answered before and after. This is build-and-restart plus browser refresh, not stateful in-process hot reload; Rust process state still resets. - `.project-governance/WORKING_CONTEXT.md:44`

### Latest work: WebSocket compression context takeover test fix (2026-12-20) - `.project-governance/WORKING_CONTEXT.md:46`

- `prepared_message_respects_sliding_window_when_takeover_enabled` failed on unmodified code (documented pre-existing failure). The test sets `server_no_context_takeover = false` (server preserves deflater state between messages) but left `client_no_context_takeover = true` (from `params()`). With server context takeover ON, message 2's compressed data references message 1's sliding window, but `Deflate::inflate()` resets the inflater after each call when `reset_inflater = true`, so the client's fresh inflater cannot decode message 2's back-references. - `.project-governance/WORKING_CONTEXT.md:48`

- Fix: added `takeover.client_no_context_takeover = false;` so both sides preserve context between messages, matching the test's own comment ("A single persistent inflater decodes both frames cleanly"). - `.project-governance/WORKING_CONTEXT.md:49`

- Files: `framework/websocket/src/connection.rs` (test only — no production code changed). - `.project-governance/WORKING_CONTEXT.md:50`

- Validation: `cargo test -p aether-websocket --features compression --lib` — all 49 tests pass including the previously failing test. Full workspace `cargo test --workspace --all-features` — all tests pass (zero regressions). - `.project-governance/WORKING_CONTEXT.md:51`

- No performance claim made; this is a test fix, not a performance change. - `.project-governance/WORKING_CONTEXT.md:52`

### Latest work: PERF-006 zero-copy request path via Arc<str> (2026-12-21) - `.project-governance/WORKING_CONTEXT.md:54`

- `RequestParts.raw_uri`, `RequestParts.path`, `RequestParts.request_id`, `RequestContext.raw_uri`, `RequestContext.path`, `RequestContext.request_id` converted from `String` to `Arc<str>`. Clone is now an atomic refcount bump instead of a heap allocation. - `.project-governance/WORKING_CONTEXT.md:56`

- Construction sites in `conn.rs`, `server.rs`, `http2.rs` (×2), and `app.rs` use `.into()` to convert `String` → `Arc<str>`. - `.project-governance/WORKING_CONTEXT.md:57`

- `PostFix.req_id` in `serve/mod.rs` changed from `String` to `Arc<str>`. - `.project-governance/WORKING_CONTEXT.md:58`

- `post_process.rs` pushes `X-Request-ID` via `Cow::Owned(fix.req_id.to_string())` — one allocation per request when `x_request_id` is on (down from two before: clone in `serve` + clone in `post_process`). - `.project-governance/WORKING_CONTEXT.md:59`

- `RequestContext::request_id()` accessor uses `as_ref()` instead of `as_str()` (unstable feature). - `.project-governance/WORKING_CONTEXT.md:60`

- Test files updated: `request_id_contract.rs` (request_id now immutable), `user_middleware.rs` (path comparison via `&*`), `extensions_e2e.rs` (path comparisons via `&*`), `http2_e2e.rs` (path comparison via `&*`). - `.project-governance/WORKING_CONTEXT.md:61`

- Files: `framework/aether/src/request.rs`, `framework/aether/src/conn.rs`, `framework/aether/src/server.rs`, `framework/aether/src/http2.rs`, `framework/aether/src/serve/mod.rs`, `framework/aether/src/serve/post_process.rs`, `framework/aether/src/app.rs`, `framework/tests/tests/request_id_contract.rs`, `framework/tests/tests/user_middleware.rs`, `framework/tests/tests/extensions_e2e.rs`, `framework/tests/tests/http2_e2e.rs`. - `.project-governance/WORKING_CONTEXT.md:62`

- Validation: `cargo check --workspace --all-features --all-targets` clean; `cargo clippy --workspace --all-features --all-targets -- -D warnings` zero warnings; `cargo fmt --all -- --check` clean; `cargo test --workspace --all-features` — all tests pass (including previously failing websocket compression test). - `.project-governance/WORKING_CONTEXT.md:63`

- Allocation impact: `RequestParts` → `RequestContext` clone goes from 3 heap `String` allocations to 0 (3 `Arc` refcount bumps). `X-Request-ID` header push goes from 2 heap allocations to 1 (when `x_request_id` is on). - `.project-governance/WORKING_CONTEXT.md:64`

### Latest work: feature examples, matrix gate and dev live reload (2026-12-19) - `.project-governance/WORKING_CONTEXT.md:66`

- Gates re-run after the README/dev changes: `cargo fmt --all -- --check` clean, workspace tests regenerated into `target/gates/tests.log`, cite/evidence/count all 0 findings. No commit/push; no new performance claim. - `.project-governance/WORKING_CONTEXT.md:67`

- Follow-up audit of the same bug class across the other optional features found no second gap: `enable_cors` takes a full `CorsMiddleware`, `enable_rate_limit` takes `RateLimitConfig`, `enable_security_headers_with` and `enable_csrf` expose their configs. The remaining problem was documentation accuracy, not code: the README said "gzip/Brotli" without stating that gzip is the default, so the three relevant lines were corrected. - `.project-governance/WORKING_CONTEXT.md:68`

- Added a wire regression test `brotli_is_reachable_through_the_app_and_gzip_stays_the_default` in `framework/tests/tests/http_e2e.rs`: Brotli configured through `enable_compression_with` must reach the wire, and the default `enable_compression()` must stay gzip-only. It passed. Suite is now **991 passed / 0 failed / 1 ignored** (64 suites; `http_e2e` 109). All pins describing the old 990/451/108/1486 figures and the two citation coordinates shifted by the new test were re-derived from this run; cite/evidence/count are 0 findings and the feature-matrix gate still passes (lean + full). - `.project-governance/WORKING_CONTEXT.md:69`

- Live-reload safety boundary verified in an isolated copy at `C:/tmp/aether-livereload-safety-20261219` (source copied without `target`): after a deliberately broken `basic_api.rs`, the watcher logged `Build failed`, left no server listening, and **did not rotate the reload token**; restoring the source rebuilt, restarted, rotated the token and served `/health` again. The first run's apparent token change was a harness race (the helper serves its startup token before the first successful publish); the rerun waited for two equal token reads. This is dev-only evidence on Windows, not a Rust hot-reload claim. - `.project-governance/WORKING_CONTEXT.md:70`

- `.github/workflows/feature-matrix.yml` was checked statically (trigger, windows runner, pwsh, framework working directory, fmt and gate commands all present); it was not executed because no commit/push was made. PyYAML is not installed, so this is a structural check, not a full YAML parse. - `.project-governance/WORKING_CONTEXT.md:71`

- Runtime smoke of every optional-feature example passed 2026-12-19 (built with `--features full`, real requests): compression gzip round-trip (5000 bytes), OpenAPI served at `/openapi.json`, signed-cookie login/profile (anon `401`), HTTPS `/health`, HTTP/2 prior-knowledge via a `h2` Python client (`:status 200`) plus HTTP/1.1 on the same port, and WebSocket greeting+echo. One discrepancy was found and fixed: dynamic Brotli was unreachable through `AetherApp` because `enable_compression()` uses the default config (`enable_brotli: false`); added `enable_compression_with(CompressionMiddleware)` (same pattern as `enable_security_headers_with`) and the example now enables Brotli explicitly — verified `Accept-Encoding: br` answers `Content-Encoding: br` (38 vs 5000 bytes). - `.project-governance/WORKING_CONTEXT.md:72`

### Latest work: build feedback and performance (2026-12-18) - `.project-governance/WORKING_CONTEXT.md:73`

- Capability Audit V1 measured existing Cargo/Rust behavior: `aether-examples/basic_api` warm no-op builds had a 382 ms median across three runs, while one comment-only edit in `basic_api.rs` took 3086 ms. A final restoration build took 2290 ms and the temporary comment was removed. These are single-host warm observations, not a clean-build or throughput result. - `.project-governance/WORKING_CONTEXT.md:74`

- `framework/tools/dev.ps1 -Audit` now uses Cargo metadata, `cargo tree -e features`, the installed Cargo/Rust versions and a single warm target build. It does not add cache, dependencies or custom build logic. `-AnalyzeDependencies` remains a read-only dependency inventory. - `.project-governance/WORKING_CONTEXT.md:75`

- The Windows dev watcher now builds its source snapshot with .NET filesystem enumeration instead of PowerShell object traversal. On this 150-file checkout, the five-run scan median changed from 834 ms to 377 ms (about 55% lower); this is polling overhead only. Three warm comment-only edits in `examples/basic_api.rs` rebuilt `basic_api` in 5.1-6.4 s (median 5.2 s); three no-op Cargo runs took 0.745-1.578 s (median 0.814 s). The temporary comment was removed and the restored `dev.ps1 -BuildOnly` build passed. - `.project-governance/WORKING_CONTEXT.md:76`

- Added `framework/tools/tests/dev_loop_snapshot_fixtures.ps1`; it verifies tracked manifest/source extensions, excluded directories, and add/edit/delete detection. Both it and the existing dependency-intelligence fixture pass. No Cargo dependency, custom artifact cache, or hot-patching path was added. - `.project-governance/WORKING_CONTEXT.md:77`

- Dependency Intelligence V1 remains read-only in `framework/tools/dev.ps1`: `-AnalyzeDependencies` reports direct Cargo dependencies by package, kind and features using `cargo metadata`, with no manifest edits and no unused-dependency verdict. - `.project-governance/WORKING_CONTEXT.md:78`

- ABI/Panic/Loader validation completed only in `C:/tmp/aether-smartbuild-native-prototype`: `/panic` was caught and returned `panic_contained:true`; unit tests passed for missing DLL, invalid DLL bytes, and ABI mismatch (3/3). A live ABI mismatch was rejected while a 60-second callback remained active with `active_callbacks:1`, and the old `native-v10` response remained available. This is Windows/MSVC evidence only and does not prove general unload, callback, resource, Linux, panic-over-FFI, or memory-lifetime safety. - `.project-governance/WORKING_CONTEXT.md:79`

- Deterministic in-flight swap test passed on the isolated native prototype: an old `/hold` request pinned `native-v7` and returned v7 after the library changed, while a new request after the swap returned `native-v8`. This tests request-dispatch pinning on this prototype only; it does not yet prove general ABI, panic, callback, or unload lifetime safety. - `.project-governance/WORKING_CONTEXT.md:80`

- Concurrency safety test completed on the isolated native prototype: 24 concurrent workers ran 300 requests each (7,200 total) while `native-v4` was installed; all requests succeeded, the host remained responsive, and a deliberately invalid rebuild kept serving `native-v4`. The prototype was restored to `native-v5` and stopped. This is a Windows protocol/loader smoke test, not proof of ABI or Rust object lifetime safety. - `.project-governance/WORKING_CONTEXT.md:81`

- Isolated native hot-patch prototype completed in `C:/tmp/aether-smartbuild-native-prototype`: a persistent host kept listening while a separate `cdylib` Handler was rebuilt and swapped through a stable C ABI. Warm successful update reached `native-v2` 6.365 s after the edit; a deliberately invalid source rebuild failed but the server kept serving `native-v2`; restoring source loaded `native-v3` without restarting the host. - `.project-governance/WORKING_CONTEXT.md:82`

- The prototype proves that native hot-patching is technically possible for an explicit Handler boundary, not that arbitrary Rust state/types/API changes are safe or that it belongs in Aether's production runtime yet. It needs ABI boundary ownership, in-flight call lifetime, unload/unload safety, route/middleware rebuild policy, cross-platform verification, and independent review before adoption. - `.project-governance/WORKING_CONTEXT.md:83`

- Isolated SmartBuild measurement completed on 2026-12-18 after copying the framework to `C:/tmp/aether-smartbuild-comparison-20261218` and fixing the isolated copy's executable lookup. A real `basic_api` `/health` Handler edit reached the new response 9.467 s after the measured save, while an immediate warm rebuild reported 1.63 s and the no-op/BuildOnly path reported 0.42 s. This is a single Windows/MSVC warm sample, not a competitive benchmark or proof of Hot Reload. - `.project-governance/WORKING_CONTEXT.md:84`

- A repository-level bug in `framework/tools/dev.ps1` was found and fixed: the built-in `dev` profile is emitted under Cargo's `target/debug` directory, not `target/dev`. It now maps `dev` to `target/debug`; the `release-fast` mapping remains `target/release-fast`. `-BuildOnly` passed locally. - `.project-governance/WORKING_CONTEXT.md:85`

- `framework/tools/dev.ps1` is the Windows edit loop: it watches Rust sources/Cargo manifests, builds one selected binary, and restarts it. It automates build/restart; it is not in-process hot reload, and application state resets on restart. The add/delete watcher probe and `/health` smoke test passed; the temporary probe and server were removed. - `.project-governance/WORKING_CONTEXT.md:86`

- On Windows 11 Pro, Rust 1.98.1, 4 cores/8 logical processors: no-change builds took 0.4-1.2 s. Two warm comment-only edits in `aether/src/app.rs` rebuilt `aether-examples/basic_api` in 6.7-12.9 s with `dev`, versus 44.2-69.6 s with thin-LTO `release-fast`. One no-LTO edit took 20.7 s after dependencies were populated; its clean profile setup was not measured. These are smoke measurements, not a controlled cold-build comparison. - `.project-governance/WORKING_CONTEXT.md:87`

- Criterion profile A/B: thin LTO helped the isolated response writer and static router in short samples, while parser and parameter-router results were not significant; outliers remain. No request-path algorithm, SIMD, assembly, or LTO profile change was justified. Use `dev` for edits and `release-fast` for optimized validation; the measured microbench limits and exact commands are in [BENCHMARKS](../framework/docs/BENCHMARKS.md). - `.project-governance/WORKING_CONTEXT.md:88`

- Both `dev` and `release-fast` builds passed after restoring the source tree. No workspace-wide test suite or end-to-end throughput comparison was run in this measurement round. Do not claim Aether is faster than Actix/Flutter from these results. - `.project-governance/WORKING_CONTEXT.md:89`

### Condensed historical record (2026-10-20 to 2026-10-27) - `.project-governance/WORKING_CONTEXT.md:91`

- The Rust/Tokio framework gained and tested HTTP/1 parsing/framing and limits, routing, middleware and typed extractors, TLS/SNI and HTTP/2 over ALPN plus opt-in h2c, streamed bodies, request extensions, WebSockets, and adaptive scheduling. Feature status and dated limitations belong in the [feature matrix](../framework/docs/FEATURE_COMPLETENESS_MATRIX.md) and [readiness report](../framework/docs/PRODUCTION_READINESS_REPORT.md). - `.project-governance/WORKING_CONTEXT.md:92`

- Performance work was measurement-led: scheduler pump work was narrowed from all live jobs to divisible jobs (10.77 us to 74 ns in its isolated test); mutex sharding was rejected after the lock-wait hypothesis was refuted; header materialisation reduced measured allocations; incremental chunk decoding avoids reprocessing buffered bytes. These figures are historical and must not be presented as current end-to-end performance. - `.project-governance/WORKING_CONTEXT.md:93`

- PGO showed no gain distinguishable from the same-session noise floor and had a large build cost. Worker count traded more near-saturation headroom for higher CPU/request. No absolute request-rate ceiling was established. See the dated [benchmark record](../framework/docs/BENCHMARKS.md) and [scheduling comparison](../framework/docs/SCHEDULING_COMPARISON.md). - `.project-governance/WORKING_CONTEXT.md:94`

- Repeated protocol reviews added regression tests for request smuggling/framing, timeouts/cancellation, HTTP/2 flow control and memory accounting, WebSocket middleware/handover, and error responses. Security/correctness takes precedence over speculative speedups. - `.project-governance/WORKING_CONTEXT.md:95`

- Documentation was repeatedly reconciled against source and tests; citation/evidence checks and governance tooling were added. Detailed track history and rationale remain in [TRACK_INDEX](TRACK_INDEX.md), the [improvement register](notes/2026-10-21-improvement-register.md), and the [remediation roadmap](notes/2026-10-26-remediation-roadmap.md). - `.project-governance/WORKING_CONTEXT.md:96`

## Operating constraints - `.project-governance/WORKING_CONTEXT.md:98`

- Read current `requirements.json` and `problems.json` before acting; historical problem IDs may be recycled, so use title and evidence as well as ID. - `.project-governance/WORKING_CONTEXT.md:99`

- The worktree has substantial pre-existing uncommitted changes. Preserve them; do not clean, reset, or revert unrelated paths. - `.project-governance/WORKING_CONTEXT.md:100`

- Verification so far is Windows/MSVC only. The owner deferred Linux verification to phase 2; do not claim cross-platform support without new evidence. `WORKING_CONTEXT` history is not a substitute for re-running the relevant gates. - `.project-governance/WORKING_CONTEXT.md:101`

- The original final 200 lines are retained verbatim below. Their first line continues an older entry; the tail includes historical WebSocket/HTTP2 work and the 2026-11-24 Linux-phase-2 owner decision. - `.project-governance/WORKING_CONTEXT.md:102`

terminal's sentinel can be identified without a user-visible marker), then the flag was replaced by a
status guard: the upgrade proceeds only when the chain returns the terminal's `101` untouched.
Two new wire tests plus a widened third:
`a_middleware_that_answers_after_next_refuses_the_upgrade` (403 after `next`, handler counter stays
0, connection still serves), `a_middleware_hanging_after_next_times_the_upgrade_request_out`
(`max_request_time` 150 ms â†’ 504 + `Connection: close`, no `101`, no orphaned socket), and
`a_panicking_middleware_answers_the_upgrade_request_with_500` now panics both before **and** after
`next`. **The fix was falsified, not assumed:** replacing the status guard with the old
always-hand-off behaviour made all three fail with `left: 101`, `right: 403 / 504 / 500`, and they
pass with it in place. Suite **452 passed / 0 failed / 1 ignored** (262 unit + 185 integration across
15 targets + 5 doc; `http_e2e.rs` is 38). `cargo build -p aether` and `cargo doc --no-deps -p aether`
clean apart from the pre-existing `MultipartError::UnsupportedContentType` link; clippy's unique
warning count is unchanged and none of its `serve.rs` locations (87, 192, 429, 445) fall inside the
upgrade branch. Documentation corrected wherever the old claim was written: `AetherApp::ws` (the
"exactly as it does for an HTTP route" phrase removed, the header-store limit and the embedder-facing
behavioural break added), matrix item 18 and the two WebSocket/test rows, `PRODUCTION_READINESS Â§13`,
`ARCHITECTURE Â§5`, `AETHER_CORE_CAPABILITIES Â§2`, both READMEs and both Arabic docs. Matrix item 16
was also repaired honestly rather than re-guessing: the "41 could not be reproduced" note was wrong â€”
39 is the sum of `cargo clippy --workspace` per-target summaries, 41 is that command's raw `warning:`
line count under `-p aether --all-targets` including lib/lib-test duplicates, and the doc now names
which number comes from which count. Independent agent: **used** for this review (the track-18 entry
below, written before it, says otherwise â€” that statement is superseded). No commit; no benchmark (the
owner measures); Windows only, `PROB-0012` remains open. - `.project-governance/WORKING_CONTEXT.md:104`

2026-10-21 (track 18): **PROB-0017 closed â€” WebSocket upgrade requests now run the route's middleware
chain.** Found while documenting track 17, by asking which routes `wrap_with_middleware` actually
touches: `app.ws` inserted into `ws_handlers`, which that function never sees, and
`ServiceCore::serve` answered an upgrade with `ServeOutcome::WebSocketUpgrade` without dispatching a
handler â€” so an `use_middleware` auth guard covered every HTTP route and left every `app.ws` route
open, and a middleware-inserted extension could never reach a session. `RouteGroup::ws` compounded it
by calling `AetherApp::ws` and dropping the group's own middleware. Method, per the protocol: a
characterization wire test ran against the unmodified tree first and measured the defect (HTTP control
route `stamped`, upgraded handler reported `absent`); only then was the code changed. Delivered: each
`ws` registration captures its middleware list (app then group, same composition as HTTP routes) in
`ServiceCore::ws_middleware`; on an upgrade request the core folds it around a terminal that records
the request and flags that the route was reached (a `101` is synthesized by the frontend, so the
terminal cannot answer), dispatches it through the same `dispatch` path â€” admission, request timeout,
panic mapping â€” and either serves the middleware's refusal or validates the handshake against the
post-middleware context and hands that context to the session. Suite **450 passed / 0 failed /
1 ignored** (262 unit + 183 integration across 15 targets + 5 doc): 5 new wire tests in `http_e2e.rs`
(chain runs, refusal answers 401 and the handler counter stays 0 and the socket still serves the next
request, panic maps to 500, group middleware composes, late-registered middleware does not wrap).
`cargo build --workspace --release` clean; clippy unchanged, with no reported location inside the new
code. **One existing expectation was corrected, not weakened:**
`scheduling.rs::panicking_websocket_session_is_tallied_as_cancelled` asserted `completed == 0` and
failed on the first run after the change, because an upgrade request is now itself a dispatched unit of
work; the measured tally is `admitted 2, completed 1, cancelled 1`, so it asserts `completed == 1`
(the chain) with the panicking session still the cancellation â€” a session that tallied itself would
make it 2 and fail. Deliberate non-actions: the Axum shape where the upgrade *is* a `Response` was not
adopted (it moves socket handover and the WS memory re-pricing into the response path and breaks every
`app.ws` handler; recorded as matrix item 18), no benchmark was run (the owner measures), and no
commit was made. Limits stated in the matrix, both READMEs, `ARCHITECTURE Â§5`,
`AETHER_CORE_CAPABILITIES Â§2`, `PRODUCTION_READINESS Â§13` and the two Arabic docs: middleware cannot
edit the `101`, nothing wraps the session after handover, a WS route over HTTP/2 still answers `400`
before middleware, and an upgrade now consumes a handler admission slot (no dedicated test for the
503-under-load case). Windows only â€” PROB-0012 remains open. No independent agent was used for this
slice; the falsification attempts are in the tests named above. *(This last sentence was true when
written and is now superseded: an independent adversarial review run afterwards found the handoff
defect described in the entry above, which is what the 452-test recount reflects.)* - `.project-governance/WORKING_CONTEXT.md:128`

2026-10-21 (track 17): request-scoped extensions landed as a complete slice. Ground truth first:
`PRODUCTION_READINESS Â§9` and the matrix still listed "typed extractors and request extensions" and
"HTTP/2" as remaining work while the code had extractors (`extract.rs`, 18 wire tests) and middleware
(`user_middleware.rs`, 8 wire tests) â€” so the remaining-work lists were re-derived from the tree, not
trusted, and `extensions` was the one genuinely missing parity mechanism. Delivered:
`aether/src/extensions.rs` (a `TypeId` map, boxed only on first insert, `insert`/`get`/`get_mut`/
`remove`, values need not be `Clone`, `Debug` prints a count never the values), plumbed through
`RequestParts` â†’ `RequestContext::from_parts` so both frontends populate it identically, exposed as
`RequestContext::{extensions, extensions_mut, extension, insert_extension}` and as the `Extension<T>`
extractor (Clone-gated exactly like Axum's). Suite **445 passed / 0 failed / 1 ignored** â€” 262 unit +
178 integration across 15 targets + 5 doc; 19 of those are new here (8 unit, 6 HTTP/1.1 wire,
3 HTTP/2 wire, 2 doc examples). `http2_e2e.rs` is now **27** tests, and its transport split was
recounted from the file (17 TLS-with-ALPN, 8 cleartext via the `h2` client, 2 raw-frame-only) because
the three different splits previously recorded in three different documents were all wrong or
out of date. The falsification attempts that matter are in the tests, not in prose: a non-`Clone`
value defeats a cloning context, four concurrent streams that must each finish inside 280 ms defeat a
sequential "concurrency" test, and an unmarked fourth stream defeats a connection-scoped map.
Newly registered **PROB-0016** (extension payloads are not priced by the memory budget â€” same
accounting class as PROB-0008, needs an owner decision because an arbitrary `Send + Sync` type has no
measurable size). No independent agent was used for this slice; it was self-reviewed against
`http::Extensions` and Actix `req.extensions()`, and Â§6 of the vision requires saying so.
Clippy is unchanged at 41 style warnings and none of them come from this slice (the single
`extract.rs` warning is a pre-existing empty-line-after-doc-comment above `ParamsDeserializer`,
already in `HEAD` before these edits â€” left alone rather than folded into this diff). Windows only â€”
**PROB-0012 (Linux/macOS) is still open and now environmentally blocked: `wsl.exe` reports no
installed distribution and there is no docker/podman on this box**, so no Linux claim is made anywhere
in this tree. No benchmark was run and no performance claim is made: the only cost statement here is
that an unused map allocates nothing, which comes from a unit test, not a measurement. Nothing is
committed.
2026-10-21 (track 16): the HTTP/2 stage was re-reviewed against the owner's six points and one real
defect was found and closed. `http2.rs::read_body` consumed request bodies without calling
`RecvStream::flow_control().release_capacity(n)`; `h2` credits the peer only on that call, so every
upload past one receive window (64 KiB default) stalled to `request_timeout` and answered 408, while
downloads were unaffected and the suite stayed green. Fixed, with two regression tests
(`a_body_larger_than_the_receive_window_arrives_whole`,
`a_body_over_the_limit_is_413_when_the_limit_is_crossed_mid_stream`); the pre-existing 413 test could
not have caught it (16-byte limit, 64-byte body: the limit is crossed inside the first window). The
same blind spot was then found in this suite's own harness â€” `read_body` in `http2_e2e.rs` released
nothing for response bodies either, which is what the "failing" 256 KiB test actually was
(`UnexpectedEof` at 60 s). Rule recorded: a body test confined to one receive window is not a flow
control test. Five wire tests added for the cases no well-behaved client can produce, hand-framed:
over-cap streams reset with REFUSED_STREAM (no GOAWAY, connection survives), a header list over the
per-line budget (431), a panicking handler (500 on one stream, 200 on the next), a peer that vanishes
mid-body (registration settles at 0), an unusable `:method` token (400). Scratch example
`h2_canonical_server.rs` deleted. Suite **426 passed / 0 failed / 1 ignored** (24 h2 wire tests:
16 over TLS with ALPN `h2`, 10 over cleartext h2c, two covering both transports). Release binary re-probed with independent clients on three listeners: Node.js
`http2` **16/16** on both TLS ports (ALPN h2, ALPN http/1.1, and served with no ALPN offered),
cleartext **3/3 refused** on the `require_tls` + `enable_h2c` port, 1 MiB upload â†’ 200, 3 MiB â†’ 413
at 2,146,304 bytes mid-stream. Two probe corrections kept in the record: python-h2's "blocked by flow
control, window 16383" measured the probe's own accounting, and Node's `remoteSettings` mixes
client-assumed defaults. No performance claim: nothing was benchmarked this round. PROB-0013 (the
defect) recorded and closed; PROB-0014 (`max_concurrent_streams` / `max_headers_count` not reachable
from `AetherConfig`) and PROB-0015 (response side writes the whole payload in one `send_data`, so a
slow client holds it in `h2`'s send buffer, uncharged) opened as owner-decision items. `enable_h2c`
docs now state prior-knowledge-only and that it cannot open a cleartext door on a strict port; the
`enable_cleartext_http2` rename is left as an owner decision, not applied. Windows only â€” PROB-0012
(Linux/macOS) stays open.
A third class of claim died in this round: **my own counts**. `framework/README.md` still described
17 HTTP/2 wire tests split 12 TLS + 5 cleartext, and the matrix said 16 + 8, when `http2_e2e.rs`
holds 24 in a 16-TLS / 10-cleartext split with two tests covering both transports. Both were written
from memory of the diff rather than from the suite output; the numbers now come from pairing each
`Running â€¦` line with its `test result` line in the log. External evidence was re-taken against a
fresh `--release` build of the final tree â€” 16/16 Node checks on each TLS port, 3/3 cleartext
refusals plus the permissive-port contrast on the strict port, 1 MiB upload â†’ 200 / 3 MiB â†’ 413 at
2,146,304 bytes, and 110 hand-framed streams â†’ 100 answered + 10 `REFUSED_STREAM` with no GOAWAY.
`cargo clippy -p aether --all-targets` = 41 style warnings, 5 in `http2.rs`, none correctness-class;
left unfixed to keep this diff protocol-only and recorded as matrix item 16.
Scratch rule, restated because the owner deletes these on purpose: every probe/client script this
round lives **outside** the repository (`C:\tmp\` for the current round's 38 items â€” `strict_probe.py`,
`h2_node_client.js`, `flow_control_client.js`, `handframed_overflow.py`, `h2c_*.py`, `*_ca.pem`, the
`*.log` captures â€” plus `C:\Users\hamza\AppData\Local\Temp\aether_*.{py,log}` from earlier rounds), and
nothing in the record depends on them surviving: the numbers are transcribed into
`PRODUCTION_READINESS_REPORT` Â§10/Â§11 and the matrix, and Â§10 now carries the commands that remake a
run. `C:\Users\hamza\Desktop\nwfm\aether-probe` is the exception â€” it is the downstream compile check,
not scratch. Also added this round, outside the repo: `C:\tmp\bench.py`, a fixed-count keep-alive HTTP
load client (`-n`, `-c`, `--path`, `--pid`) handed to the owner to run; its ceiling is the client's, so
its rps is not server evidence â€” the caveat is written into ADR-001.
Review method for this track, stated because the mandate requires it: one independent agent **was**
used â€” an `Explore` subagent audited connection-permit and stream-registration ownership
(`app.rs` owns the permit through `AdmissionGuard`, `http2.rs` re-prices per stream) and named the
paths its read could not close, which is what put "permit release on the unscheduled semaphore path"
and "the drain-timeout abort branch" on the unverified list in `PRODUCTION_READINESS_REPORT` Â§11; the
review is
therefore independent for the lifecycle question and self-conducted everywhere else. Everything else
was: reading the vendored `h2` 0.4.20 source for each API touched, then running the suites, then
running the non-Rust clients. The two probe corrections above are the check on my own reasoning â€”
both were my conclusions that only the wire disproved.
2026-10-21 (track 15): stage 4 and its cleartext follow-up landed together â€” `h2` 0.4.20 bridged
onto the shared `ServiceCore` (`http2.rs`, one task per stream, per-stream memory re-pricing, GOAWAY
drain), the framing decision consolidated into `transport::Frontend` returned by `establish`,
`AetherApp::enable_h2c` for RFC 9113 Â§3.3 prior knowledge (off by default, refused while
`require_tls` is set), and an unbounded HTTP/2 handshake made a bounded one. `Upgrade: h2c` and
server push are declined on RFC grounds, not overlooked; a WebSocket route over h2 answers 400.
Suite **419 passed / 0 failed / 1 ignored** (17 h2 wire tests: 12 TLS + 5 cleartext), release build
clean. Independent clients: Node.js `http2` over TLS, python-h2 20/20 over cleartext, and 8/8 from a
hand-framed hpack HEADERS probe â€” the same probe that exposed two of my own false conclusions
(a SETTINGS list that was really the client's defaults, and a request-field check `h2` performs
before any handler, so mine was unreachable and is deleted). PROB-0010 closed by `01e79ef`. Matrix:
94/11/22/3/0/0/2 over 133 rows. Windows only â€” PROB-0012 (Linux/macOS) is still open.
2026-10-20 (track 14): stages 2 and 3 of the HTTP/2 + TLS front landed together â€” a peek-based
per-connection classifier and type-erased `Stream` (`transport.rs`), rustls termination with SNI,
live certificate reload and a bounded handshake on one port (`tls.rs`, `tls_handshake_timeout`),
ALPN deliberately advertising `http/1.1` only until the h2 bridge exists. Public API break:
`WebSocket<tokio::net::TcpStream>` â†’ `WebSocket<aether::transport::Stream>`, documented in
ARCHITECTURE Â§5.1 and the feature matrix. Workspace **395 passed / 0 failed / 1 ignored** (after
restoring a `#[test]` that had been swallowed by a doc comment in `http/src/parser.rs`), release
build clean with 0 warnings, no benchmark. Matrix recount is mechanical again:
92/12/22/3/2 over 131 rows.
2026-10-20 (track 11): the token-bucket limiter and the Host allow-list became reachable features â€”
`AetherApp::enable_rate_limit` / `enable_host_validation`, both applied after the head parses and
before any routing, upgrade or static-file work, with 429 + non-zero `Retry-After` on a connection
that stays open and a 400 whose body never echoes the refused host. `RequestContext::peer_addr()` is
the non-breaking shape (private field + accessor). Defaults are unchanged: neither runs unless asked.
Workspace **376 passed / 0 failed / 1 ignored** (31 wire tests in `http_e2e`), release build clean
with 0 warnings, no benchmark run. The PRODUCTION_READINESS status table was recounted mechanically
from the matrix (86/11/24/3/2) because its 78/12/30 snapshot had drifted.
2026-10-20 (track 12): PROB-0006 closed. The response status line now echoes the request version at
the two sites where the head parsed (main response + the WebSocket reprice 503) â€” interoperability,
not legality, since RFC 9110 Â§9.6 permitted the old always-`HTTP/1.1` â€” and `max_headers_count`
defaults to 100 field lines (hyper's ceiling) instead of 64. Interim/error responses emitted before
a head parses still claim 1.1, as does a WebSocket `101`. Newly recorded: PROB-0009 (handler errors
collapse to 400 with a contradictory `E5002` body). Registry: PROB-0004, PROB-0005, PROB-0008,
PROB-0009, PROP-0001 â€” all owner decisions. Perf campaign stays paused â€” no new benchmark campaigns,
resume only for a specific unresolved technical cause.) - `.project-governance/WORKING_CONTEXT.md:164`

### Index (2026-10-27) - `.project-governance/WORKING_CONTEXT.md:289`

This file is the historical log. Tracks 16â€“81 are the append-only `## Last Update` section above.
Start at `.project-governance/TRACK_INDEX.md` instead: it maps every track to the file and section
that records it, names the open work, and states the rule that new tracks are recorded once, in the
register. - `.project-governance/WORKING_CONTEXT.md:291`

## Owner decision (2026-11-24) â€” Linux deferred to phase 2 - `.project-governance/WORKING_CONTEXT.md:296`

- Owner ruling: Linux development/verification is **phase 2, not now**. The owner is on Windows and
  cannot test Linux at this stage. Linux parity work will be reconsidered after publishing a strong
  initial version on GitHub. - `.project-governance/WORKING_CONTEXT.md:298`

- Effect: keep `PROB-0012` open (no Linux execution evidence exists), but do not spend current
  implementation time on Linux-specific changes/CI. Focus remains on Windows-verified strength,
  correctness, security/reliability, and owner-measured evidence for open scheduler problems. - `.project-governance/WORKING_CONTEXT.md:301`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Current goal and status | 3 | 1 |
| Latest work: feature-gated build (2026-12-19) | 6 | 3 |
| Latest work: ARCH-001 Phase 2 complete (2026-12-20) | 10 | 5 |
| Latest work: Benchmark methodology + variance baseline (2026-12-20) | 22 | 4 |
| Latest work: HTTP/2 Date header cached per-thread per-second (2026-12-20) | 29 | 5 |
| Latest work: Request-ID response header — eliminate second String clone (2026-12-20) | 37 | 6 |
| Latest work: WebSocket compression context takeover test fix (2026-12-20) | 46 | 5 |
| Latest work: PERF-006 zero-copy request path via Arc<str> (2026-12-21) | 54 | 9 |
| Latest work: feature examples, matrix gate and dev live reload (2026-12-19) | 66 | 6 |
| Latest work: build feedback and performance (2026-12-18) | 73 | 16 |
| Condensed historical record (2026-10-20 to 2026-10-27) | 91 | 5 |
| Operating constraints | 98 | 186 |
| Index (2026-10-27) | 289 | 4 |
| Owner decision (2026-11-24) â€” Linux deferred to phase 2 | 296 | 6 |

per-file cap: 577 quoted decision lines

