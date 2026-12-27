# PROJECT MAP - Current Repository Evidence Map

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/PROJECT_MAP.md`
- role: governance / kind: markdown / status: live
- size: 26.5 KiB, 190 line(s), sha256 `7652b190f123`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- _Generated: 2026-12-18T20:35:39Z by 4.3-clean-en_ _Root Path: C:\Users\hamza\Desktop\nwfm\aether-web-framework_ _Regenerate with: `python -B .project-governance/tools/project_governance_bootstrap.py map`_ - `.project-governance/PROJECT_MAP.md:2`

## Headings

- # PROJECT MAP - Current Repository Evidence Map
- ## Detected Stack
- ## Source & Config Files
- ## Governance Directory Structure
- ## Agent Team

## Decision coverage (verbatim)

### PROJECT MAP - Current Repository Evidence Map - `.project-governance/PROJECT_MAP.md:1`

_Generated: 2026-12-18T20:35:39Z by 4.3-clean-en_
_Root Path: C:\Users\hamza\Desktop\nwfm\aether-web-framework_
_Regenerate with: `python -B .project-governance/tools/project_governance_bootstrap.py map`_ - `.project-governance/PROJECT_MAP.md:2`

### Detected Stack - `.project-governance/PROJECT_MAP.md:6`

- Rust - `.project-governance/PROJECT_MAP.md:7`

- Python - `.project-governance/PROJECT_MAP.md:8`

### Source & Config Files - `.project-governance/PROJECT_MAP.md:10`

Total Files Scanned: 151 executable/config files (markdown, data files, files over 800 KB and `.project-governance/` excluded) - `.project-governance/PROJECT_MAP.md:11`

| Path | Kind | Purpose (useful summary) | - `.project-governance/PROJECT_MAP.md:13`

|---|---|---| - `.project-governance/PROJECT_MAP.md:14`

| `gates.sh` | File .sh (.) | gates.sh — run every gate this repository has, and exit with the truth. | - `.project-governance/PROJECT_MAP.md:15`

| `framework/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:16`

| `framework/aether/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:17`

| `framework/benchmarks/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:18`

| `framework/core/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:19`

| `framework/dependency/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:20`

| `framework/examples/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:21`

| `framework/examples/basic_api.rs` | Rust (framework/examples) | Defines: main. | - `.project-governance/PROJECT_MAP.md:22`

| `framework/examples/full_async_api.rs` | Rust (framework/examples) | Defines: main. | - `.project-governance/PROJECT_MAP.md:23`

| `framework/examples/scheduling_demo.rs` | Rust (framework/examples) | Defines: main. | - `.project-governance/PROJECT_MAP.md:24`

| `framework/fuzz/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:25`

| `framework/http/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:26`

| `framework/middleware/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:27`

| `framework/openapi/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:28`

| `framework/router/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:29`

| `framework/runtime/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:30`

| `framework/scheduler/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:31`

| `framework/security/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:32`

| `framework/tests/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:33`

| `framework/validation/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:34`

| `framework/websocket/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:35`

| `framework/aether/src/app.rs` | Rust (framework/aether/src) | Defines: next_request_id. | - `.project-governance/PROJECT_MAP.md:36`

| `framework/aether/src/auth.rs` | Rust (framework/aether/src) | ! # Bearer authentication middleware Defines: require_bearer, refusal, the_refusal_names_the_scheme_without_a_reason. | - `.project-governance/PROJECT_MAP.md:37`

| `framework/aether/src/body_pump.rs` | Rust (framework/aether/src) | ! The HTTP/1.1 pump behind a streamed request body. Defines: new. | - `.project-governance/PROJECT_MAP.md:38`

| `framework/aether/src/config.rs` | Rust (framework/aether/src) | ! # Aether Production Configuration Engine | - `.project-governance/PROJECT_MAP.md:39`

| `framework/aether/src/cookie.rs` | Rust (framework/aether/src) | ! Signed cookie values, read off the request. Defines: issued, example, signed_cookie. | - `.project-governance/PROJECT_MAP.md:40`

| `framework/aether/src/diagnostics.rs` | Rust (framework/aether/src) | ! Where a 5xx detail goes when the response body redacts it. Defines: fmt, set_error_reporter, within_request, report_redacted_error. | - `.project-governance/PROJECT_MAP.md:41`

| `framework/aether/src/extensions.rs` | Rust (framework/aether/src) | ! Request-scoped values: a type-keyed map that travels with one request. | - `.project-governance/PROJECT_MAP.md:42`

| `framework/aether/src/extract.rs` | Rust (framework/aether/src) | ! Typed request extractors. Defines: example, from_parts, from_request, reject. | - `.project-governance/PROJECT_MAP.md:43`

| `framework/aether/src/handler.rs` | Rust (framework/aether/src) | ! Handler dispatch for the typed extractor system. Defines: run, into_async, call, call, call. | - `.project-governance/PROJECT_MAP.md:44`

| `framework/aether/src/http2.rs` | Rust (framework/aether/src) | ! The HTTP/2 frontend: `h2`'s stream machinery wired onto the same [`ServiceCore`] that | - `.project-governance/PROJECT_MAP.md:45`

| `framework/aether/src/lib.rs` | Rust (framework/aether/src) | ! # Aether Web Framework | - `.project-governance/PROJECT_MAP.md:46`

| `framework/aether/src/request_body.rs` | Rust (framework/aether/src) | ! The handler half of a streamed request body. Defines: fmt, fmt, next_chunk, poll_chunk. | - `.project-governance/PROJECT_MAP.md:47`

| `framework/aether/src/scheduling.rs` | Rust (framework/aether/src) | ! Opt-in adaptive scheduling for the Aether serve path. Defines: progressed, finished. | - `.project-governance/PROJECT_MAP.md:48`

| `framework/aether/src/serve.rs` | Rust (framework/aether/src) | ! The protocol-independent request-serving core. | - `.project-governance/PROJECT_MAP.md:49`

| `framework/aether/src/static_dir.rs` | Rust (framework/aether/src) | ! # Dynamic static-directory serving Defines: with_max_age, default, serve_from_dir. | - `.project-governance/PROJECT_MAP.md:50`

| `framework/aether/src/test_client.rs` | Rust (framework/aether/src) | ! Ergonomic in-process HTTP test client. Defines: example, start, addr, url, request, get. | - `.project-governance/PROJECT_MAP.md:51`

| `framework/aether/src/tls.rs` | Rust (framework/aether/src) | ! TLS termination: certificate loading, ALPN advertisement, and live renewal. Defines: fmt. | - `.project-governance/PROJECT_MAP.md:52`

| `framework/aether/src/transport.rs` | Rust (framework/aether/src) | ! The connection transport layer: one socket, several possible framings. Defines: peer_addr, negotiated_alpn, shutdown_within, poll_read, poll_write. | - `.project-governance/PROJECT_MAP.md:53`

| `framework/benchmarks/benches/http_hotpath_bench.rs` | Rust (framework/benchmarks/benches) | ! Targeted hot-path micro-benchmarks: only the parts under suspicion. Defines: bench_http1_parse, bench_response_write. | - `.project-governance/PROJECT_MAP.md:54`

| `framework/benchmarks/benches/router_bench.rs` | Rust (framework/benchmarks/benches) | Defines: bench_radix_router. | - `.project-governance/PROJECT_MAP.md:55`

| `framework/benchmarks/comparators/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:56`

| `framework/core/src/arena.rs` | Rust (framework/core/src) | ! # Aether Request-Scoped Arena Allocator Defines: with_capacity, alloc, alloc_slice, reset, bytes_used. | - `.project-governance/PROJECT_MAP.md:57`

| `framework/core/src/bitset.rs` | Rust (framework/core/src) | ! # Aether Bitset Utilities Defines: new, set, clear, contains, intersects, count_ones. | - `.project-governance/PROJECT_MAP.md:58`

| `framework/core/src/ccb.rs` | Rust (framework/core/src) | ! # Aether Connection Control Block (CCB) Defines: new, is_keepalive, is_tls, increment_requests. | - `.project-governance/PROJECT_MAP.md:59`

| `framework/core/src/diagnostic.rs` | Rust (framework/core/src) | ! # Aether Diagnostic & Error Experience Engine Defines: code_str, title. | - `.project-governance/PROJECT_MAP.md:60`

| `framework/core/src/error.rs` | Rust (framework/core/src) | Defines: error_code, to_diagnostic. | - `.project-governance/PROJECT_MAP.md:61`

| `framework/core/src/lib.rs` | Rust (framework/core/src) | Rust source file; read for exact role. | - `.project-governance/PROJECT_MAP.md:62`

| `framework/dependency/src/dag.rs` | Rust (framework/dependency/src) | ! # Precompiled Topological DAG Dependency Graph Defines: new, add_node, compile_execution_plan, default, test_topological_sort_and_cycle_check. | - `.project-governance/PROJECT_MAP.md:63`

| `framework/dependency/src/lib.rs` | Rust (framework/dependency/src) | ! # Aether Precompiled Dependency Injection Crate | - `.project-governance/PROJECT_MAP.md:64`

| `framework/dependency/src/scope.rs` | Rust (framework/dependency/src) | ! # DI Scopes and Lifetime Management | - `.project-governance/PROJECT_MAP.md:65`

| `framework/docs/perf-baseline/extensions_pricing-2026-10-26.rs` | Rust (framework/docs/perf-baseline) | ! Track 74 / PROB-0016 durable evidence: what a per-request `Extensions` payload actually costs | - `.project-governance/PROJECT_MAP.md:66`

| `framework/docs/perf-baseline/socket_paths-2026-10-19.rs` | Rust (framework/docs/perf-baseline) | Isolated A/B: same socket I/O loop, two handler-execution paths. Defines: done_work, serve_conn, window_complete, starts_with_crlfcrlf, complete_request_len, run_server. | - `.project-governance/PROJECT_MAP.md:67`

| `framework/fuzz/fuzz_targets/http_parse_fuzz.rs` | Rust (framework/fuzz/fuzz_targets) | ! # HTTP parser fuzz runner Defines: usage, unsigned, seconds, main. | - `.project-governance/PROJECT_MAP.md:68`

| `framework/fuzz/src/lib.rs` | Rust (framework/fuzz/src) | ! # Deterministic HTTP parser fuzz campaign Defines: mix, scale, new, next_u64, below, byte. | - `.project-governance/PROJECT_MAP.md:69`

| `framework/http/src/header.rs` | Rust (framework/http/src) | ! # Zero-Copy and Compact HTTP Headers Defines: value_str. | - `.project-governance/PROJECT_MAP.md:70`

| `framework/http/src/lib.rs` | Rust (framework/http/src) | ! # Aether HTTP Core Crate | - `.project-governance/PROJECT_MAP.md:71`

| `framework/http/src/limits.rs` | Rust (framework/http/src) | ! # HTTP Security Limits (RFC9112 & DoS Protection) | - `.project-governance/PROJECT_MAP.md:72`

| `framework/http/src/method.rs` | Rust (framework/http/src) | ! # Fast Bitset-backed HTTP Method Representation Defines: bit, bitmask, from_bytes, as_str, fmt. | - `.project-governance/PROJECT_MAP.md:73`

| `framework/http/src/multipart.rs` | Rust (framework/http/src) | ! # RFC 7578 `multipart/form-data` parser Defines: text, header, parse, parse_with_boundary. | - `.project-governance/PROJECT_MAP.md:74`

| `framework/http/src/parser.rs` | Rust (framework/http/src) | ! # Ultra-fast Zero-Copy HTTP Request Parser Defines: ows_trim, ows_trim_bytes, parse, from_head, parse_head. | - `.project-governance/PROJECT_MAP.md:75`

| `framework/http/src/response.rs` | Rust (framework/http/src) | ! # Aether Response Builder Defines: next_chunk, new, from_chunks, next_chunk, next_chunk, next_chunk. | - `.project-governance/PROJECT_MAP.md:76`

| `framework/http/src/static_files.rs` | Rust (framework/http/src) | ! # Aether Static Files Engine Defines: mime_from_extension, generate_etag, etag_matches, safe_resolve_path. | - `.project-governance/PROJECT_MAP.md:77`

| `framework/http/src/url.rs` | Rust (framework/http/src) | ! # URL Percent-Decoding Defines: hex_val, percent_decode_cow, percent_decode, form_decode, form_decode_cow, test_no_escapes_borrows. | - `.project-governance/PROJECT_MAP.md:78`

| `framework/http/tests/parser_properties.rs` | Rust (framework/http/tests) | ! Property tests for the HTTP/1.1 request parser. Defines: limits, method_strategy, path_strategy, valid_request_strategy, raw_uri, wire. | - `.project-governance/PROJECT_MAP.md:79`

| `framework/middleware/src/compression.rs` | Rust (framework/middleware/src) | ! # Compression Middleware (Gzip & Brotli) Defines: default, default, new, apply. | - `.project-governance/PROJECT_MAP.md:80`

| `framework/middleware/src/cors.rs` | Rust (framework/middleware/src) | ! # CORS Middleware Defines: default, new, apply, apply_for_origin. | - `.project-governance/PROJECT_MAP.md:81`

| `framework/middleware/src/forwarded.rs` | Rust (framework/middleware/src) | ! # Trusted-proxy client identity Defines: new, trusts, client_ip. | - `.project-governance/PROJECT_MAP.md:82`

| `framework/middleware/src/host_validation.rs` | Rust (framework/middleware/src) | ! `Host` header allow-listing. Defines: new, accepts. | - `.project-governance/PROJECT_MAP.md:83`

| `framework/middleware/src/lib.rs` | Rust (framework/middleware/src) | ! # Aether Middleware Pipeline Crate | - `.project-governance/PROJECT_MAP.md:84`

| `framework/middleware/src/logger.rs` | Rust (framework/middleware/src) | Defines: new, enabled, start, log. | - `.project-governance/PROJECT_MAP.md:85`

| `framework/middleware/src/rate_limit.rs` | Rust (framework/middleware/src) | ! Per-client flood mitigation (OWNER_VISION §5: Slowloris & Flood Mitigation). Defines: default, new, config, counters, check. | - `.project-governance/PROJECT_MAP.md:86`

| `framework/middleware/src/security.rs` | Rust (framework/middleware/src) | Defines: default, new, needs_nonce, apply. | - `.project-governance/PROJECT_MAP.md:87`

| `framework/openapi/src/lib.rs` | Rust (framework/openapi/src) | ! # Aether OpenAPI v3.1 Spec Generator | - `.project-governance/PROJECT_MAP.md:88`

| `framework/router/src/lib.rs` | Rust (framework/router/src) | ! # Aether Router Crate | - `.project-governance/PROJECT_MAP.md:89`

| `framework/router/src/node.rs` | Rust (framework/router/src) | ! # Radix Trie Node Representation Defines: new, supports_method, get_handler, add_handler, set_param_names, param_names_for. | - `.project-governance/PROJECT_MAP.md:90`

| `framework/router/src/params.rs` | Rust (framework/router/src) | ! # Zero-Copy Path Parameter Extraction | - `.project-governance/PROJECT_MAP.md:91`

| `framework/router/src/trie.rs` | Rust (framework/router/src) | ! # Segment Trie Router with Single-Instruction Bitmask Method Matching Defines: new, allow_header_for_target, bitmask_to_allow_header, add_route. | - `.project-governance/PROJECT_MAP.md:92`

| `framework/router/tests/router_properties.rs` | Rust (framework/router/tests) | ! Property tests for the segment trie router. Defines: token, a_registered_static_route_matches_its_own_path, parametrised_route. | - `.project-governance/PROJECT_MAP.md:93`

| `framework/runtime/src/lib.rs` | Rust (framework/runtime/src) | ! # Aether Runtime Crate | - `.project-governance/PROJECT_MAP.md:94`

| `framework/runtime/src/worker.rs` | Rust (framework/runtime/src) | ! # Aether Connection Worker Event Loop Defines: handle_connection, respond. | - `.project-governance/PROJECT_MAP.md:95`

| `framework/runtime/tests/connection.rs` | Rust (framework/runtime/tests) | ! The legacy worker loop is a byte-stream frontend, so a request it cannot reassemble is a Defines: demo_router, serve_once, exchange, a_request_split_across_two_reads_is_answered_once, two_pipelined_requests_in_one_read_are_both_answered,  | - `.project-governance/PROJECT_MAP.md:96`

| `framework/scheduler/examples/active_trace.rs` | Rust (framework/scheduler/examples) | ! Deterministic behavioural trace of the engine, used to prove an internal change is Defines: ns, dump, scene_rotation. | - `.project-governance/PROJECT_MAP.md:97`

| `framework/scheduler/examples/pump_cost.rs` | Rust (framework/scheduler/examples) | ! Cost of one HTTP request's scheduling cycle as a function of live connection count. Defines: request_cycle, bench, main, measure. | - `.project-governance/PROJECT_MAP.md:98`

| `framework/scheduler/src/baseline.rs` | Rust (framework/scheduler/src) | Defines: from_cfg, observe_completed, sample_count, value, classify, cfg_with. | - `.project-governance/PROJECT_MAP.md:99`

| `framework/scheduler/src/config.rs` | Rust (framework/scheduler/src) | Defines: default. | - `.project-governance/PROJECT_MAP.md:100`

| `framework/scheduler/src/engine.rs` | Rust (framework/scheduler/src) | Defines: new, job, job_mut. | - `.project-governance/PROJECT_MAP.md:101`

| `framework/scheduler/src/job.rs` | Rust (framework/scheduler/src) | Defines: is_divisible, is_terminal, index, connection, handler, cpu_heavy. | - `.project-governance/PROJECT_MAP.md:102`

| `framework/scheduler/src/lib.rs` | Rust (framework/scheduler/src) | ! # aether-scheduler | - `.project-governance/PROJECT_MAP.md:103`

| `framework/scheduler/src/policy.rs` | Rust (framework/scheduler/src) | Defines: name, admission_order, pick_execution, quota, round_budget, on_arrive. | - `.project-governance/PROJECT_MAP.md:104`

| `framework/scheduler/src/quota.rs` | Rust (framework/scheduler/src) | Defines: grant, observe_slice. | - `.project-governance/PROJECT_MAP.md:105`

| `framework/scheduler/src/resources.rs` | Rust (framework/scheduler/src) | Defines: new, over_ceiling, memory_available, grow_memory, shrink_memory, capacity_block. | - `.project-governance/PROJECT_MAP.md:106`

| `framework/scheduler/src/sim.rs` | Rust (framework/scheduler/src) | ! Deterministic discrete-event simulator used by tests and the policy-comparison Defines: name, new, next_u64, f64, below, exponential. | - `.project-governance/PROJECT_MAP.md:107`

| `framework/scheduler/src/tree.rs` | Rust (framework/scheduler/src) | Defines: new, queue, is_queued, unqueue, reclassify, promote_divisible. | - `.project-governance/PROJECT_MAP.md:108`

| `framework/scheduler/tests/engine.rs` | Rust (framework/scheduler/tests) | ! Deterministic engine tests on a virtual clock (design §9.1). Every policy Defines: ms, cfg_with, res_with, engine, admission_respects_slot_bounds, queue_overflow_rejects_oldest_arrival_policy. | - `.project-governance/PROJECT_MAP.md:109`

| `framework/scheduler/tests/memory_reprice.rs` | Rust (framework/scheduler/tests) | ! Re-pricing a live job's memory registration (`SchedulerEngine::adjust_memory`). Defines: ms, engine, activate, growth_beyond_the_budget_is_refused_and_changes_nothing, shrinking_returns_bytes_to_work_that_was_blocked_on_them, only_a_runni | - `.project-governance/PROJECT_MAP.md:110`

| `framework/scheduler/tests/policy_extension.rs` | Rust (framework/scheduler/tests) | ! A scheduling policy from outside this crate. Defines: ms, slots, new, bump, name, pick_execution. | - `.project-governance/PROJECT_MAP.md:111`

| `framework/scheduler/tests/pump_head_of_line.rs` | Rust (framework/scheduler/tests) | ! Head-of-line blocking in `SchedulerEngine::pump`. Defines: ms, engine, tree, state, handler_behind_unfittable_connection_is_admitted, interleaved_unfittable_and_fitting_jobs_all_progress. | - `.project-governance/PROJECT_MAP.md:112`

| `framework/scheduler/tests/sim.rs` | Rust (framework/scheduler/tests) | ! Invariant tests for the deterministic policy-comparison simulator. Defines: workload_is_reproducible_byte_for_byte, every_job_is_accounted_for_exactly_once, all_policies_do_identical_total_work_when_nothing_is_rejected, throughput_reports | - `.project-governance/PROJECT_MAP.md:113`

| `framework/scheduler/tests/stress.rs` | Rust (framework/scheduler/tests) | ! Stress tests for the scheduling engine: high-volume mixed-kind workloads and a Defines: next, below, engine, stress_mixed_kinds_5000_jobs_no_leaks. | - `.project-governance/PROJECT_MAP.md:114`

| `framework/security/src/auth.rs` | Rust (framework/security/src) | ! # Bearer authentication Defines: owned_heap, value_heap, fmt. | - `.project-governance/PROJECT_MAP.md:115`

| `framework/security/src/constant_time.rs` | Rust (framework/security/src) | ! # Constant-Time Comparison Utilities Defines: constant_time_eq, test_constant_time. | - `.project-governance/PROJECT_MAP.md:116`

| `framework/security/src/cookie.rs` | Rust (framework/security/src) | ! # Name-bound signed cookie values Defines: fmt. | - `.project-governance/PROJECT_MAP.md:117`

| `framework/security/src/csp.rs` | Rust (framework/security/src) | ! Content-Security-Policy nonces and hashes. Defines: fmt, generate, from_token. | - `.project-governance/PROJECT_MAP.md:118`

| `framework/security/src/csrf.rs` | Rust (framework/security/src) | ! # Signed double-submit CSRF tokens Defines: as_str, default. | - `.project-governance/PROJECT_MAP.md:119`

| `framework/security/src/jwt.rs` | Rust (framework/security/src) | ! # JWT Validator Defines: default, new, verify_signature. | - `.project-governance/PROJECT_MAP.md:120`

| `framework/security/src/lib.rs` | Rust (framework/security/src) | ! # Aether Security Crate | - `.project-governance/PROJECT_MAP.md:121`

| `framework/security/src/smuggling.rs` | Rust (framework/security/src) | ! # HTTP Request Smuggling & Desync Detection (RFC 9112 Section 6.3) Defines: audit_request_desync, ows_str, audit, malformed. | - `.project-governance/PROJECT_MAP.md:122`

| `framework/security/tests/secret_rendering.rs` | Rust (framework/security/tests) | ! The credential-shaped values the framework hands out must not carry their secret into a log. Defines: the_csrf_token_renders_a_placeholder, a_refusal_carries_no_credential. | - `.project-governance/PROJECT_MAP.md:123`

| `framework/tests/examples/h2_handframed_cap.py` | Python (framework/tests/examples) | Hand-framed HTTP/2 client: the check a cap-aware library client cannot make. Defines: launch, main. | - `.project-governance/PROJECT_MAP.md:124`

| `framework/tests/examples/h2_interop_server.rs` | Rust (framework/tests/examples) | ! A live HTTP/2 server, for the manual interop check against a client implementation that is Defines: pki, main. | - `.project-governance/PROJECT_MAP.md:125`

| `framework/tests/examples/openloop_loadgen.rs` | Rust (framework/tests/examples) | ! A fixed-rate (open-loop) HTTP/1.1 load generator, for measuring the server's throughput | - `.project-governance/PROJECT_MAP.md:126`

| `framework/tests/examples/pgo_train.rs` | Rust (framework/tests/examples) | ! Profile-guided training run that terminates on its own. Defines: main, parse. | - `.project-governance/PROJECT_MAP.md:127`

| `framework/tests/examples/sched_serve.rs` | Rust (framework/tests/examples) | ! A serve path with the admission scheduler switched on, for measuring it under real load. | - `.project-governance/PROJECT_MAP.md:128`

| `framework/tests/src/lib.rs` | Rust (framework/tests/src) | [cfg(test)] Defines: test_error_codes_and_diagnostics, test_server_banner, test_static_mime_and_etag. | - `.project-governance/PROJECT_MAP.md:129`

| `framework/tests/tests/bearer_auth.rs` | Rust (framework/tests/tests) | ! End-to-end tests for the bearer-authentication layer (F-13). Defines: mint, bearer_token, every_invalid_credential_gets_the_same_401_and_the_route_never_runs. | - `.project-governance/PROJECT_MAP.md:130`

| `framework/tests/tests/csrf.rs` | Rust (framework/tests/tests) | ! End-to-end tests for the signed double-submit CSRF layer (F-12). Defines: tokens, cookies, issued, planted, pair, app_with_form. | - `.project-governance/PROJECT_MAP.md:131`

| `framework/tests/tests/error_reporting.rs` | Rust (framework/tests/tests) | ! The redacted half of the handler-error contract, over a real socket. Defines: seen, error_status, redacted_detail, error_status, error_detail, a_redacted_5xx_detail_reaches_the_reporter_under_the_response_request_id. | - `.project-governance/PROJECT_MAP.md:132`

| `framework/tests/tests/extensions_e2e.rs` | Rust (framework/tests/tests) | ! Request-scoped extensions, end to end over the HTTP/1.1 frontend. Defines: marked_app, an_extension_set_by_middleware_reaches_the_handler, two_middlewares_share_one_map_and_both_values_survive, a_group_extension_reaches_its_routes_and_no_ | - `.project-governance/PROJECT_MAP.md:133`

| `framework/tests/tests/extractors.rs` | Rust (framework/tests/tests) | ! Tests for the typed extractor system (`Path`, `Query`, `Json`, `Form`, `State`). Defines: extractor_app, path_primitive, path_string, path_struct_with_multiple_params, cross_name_params_extract_under_each_methods_name. | - `.project-governance/PROJECT_MAP.md:134`

| `framework/tests/tests/facade_wiring.rs` | Rust (framework/tests/tests) | ! # Facade wiring — security and OpenAPI reachable through `aether` Defines: headers, a_jwt_verifies_through_the_facade, constant_time_comparison_is_reachable_through_the_facade, the_desync_audit_rejects_conflicting_framing_through_the_faca | - `.project-governance/PROJECT_MAP.md:135`

| `framework/tests/tests/handler_exec_semantics.rs` | Rust (framework/tests/tests) | ! Stage 0: wire-level contract tests for handler EXECUTION semantics. Defines: start, signal_shutdown, finish_shutdown, stop, header, connect. | - `.project-governance/PROJECT_MAP.md:136`

| `framework/tests/tests/http2_e2e.rs` | Rust (framework/tests/tests) | ! HTTP/2 end-to-end tests: a real rustls handshake, ALPN `h2`, a real `h2` client, real Defines: start, stop, pki. | - `.project-governance/PROJECT_MAP.md:137`

| `framework/tests/tests/http_conformance.rs` | Rust (framework/tests/tests) | ! RFC 9112 §3.2 request-target conformance, driven over real TCP sockets. Defines: start, stop, header, body_text, ask. | - `.project-governance/PROJECT_MAP.md:138`

| `framework/tests/tests/http_e2e.rs` | Rust (framework/tests/tests) | ! End-to-end tests over real TCP sockets. Defines: start, stop, header, json, connect, send. | - `.project-governance/PROJECT_MAP.md:139`

| `framework/tests/tests/nested_routers.rs` | Rust (framework/tests/tests) | ! Nested state and mountable sub-applications, over real sockets. Defines: temp_dir, a_mounted_router_serves_under_its_prefix_and_not_without_it, a_mounted_router_state_answers_before_the_app_state, a_scope_that_does_not_register_a_type_kee | - `.project-governance/PROJECT_MAP.md:140`

| `framework/tests/tests/openapi_derivation.rs` | Rust (framework/tests/tests) | ! The OpenAPI document is derived from the route table, not written by hand. Defines: operations, parameter_names, status_codes, the_document_covers_every_route_the_app_registered, a_shared_dynamic_level_is_named_per_route. | - `.project-governance/PROJECT_MAP.md:141`

| `framework/tests/tests/response_exit.rs` | Rust (framework/tests/tests) | ! The response exit: the last place a status, an identifier and a reason phrase can be Defines: error_status, error_detail, read_head, an_error_status_outside_the_error_range_answers_500. | - `.project-governance/PROJECT_MAP.md:142`

| `framework/tests/tests/scheduling.rs` | Rust (framework/tests/tests) | ! Wire-level tests for the adaptive scheduling integration over real TCP sockets. Defines: start, stop, get_raw, status_of, base_cfg, scheduled_server_serves_requests_normally. | - `.project-governance/PROJECT_MAP.md:143`

| `framework/tests/tests/signed_cookies.rs` | Rust (framework/tests/tests) | ! End-to-end tests for signed cookie values (PRR §8 item 7, the half this track closed). Defines: signer, classify, app, issued, signed_pair, issued_value. | - `.project-governance/PROJECT_MAP.md:144`

| `framework/tests/tests/streaming.rs` | Rust (framework/tests/tests) | ! Streamed response bodies over real sockets. Defines: start, stop, header, connect, send, send_request. | - `.project-governance/PROJECT_MAP.md:145`

| `framework/tests/tests/streaming_request.rs` | Rust (framework/tests/tests) | ! Streamed request bodies over real sockets. Defines: start, stop, header, json, connect, send. | - `.project-governance/PROJECT_MAP.md:146`

| `framework/tests/tests/test_client.rs` | Rust (framework/tests/tests) | ! Tests for `aether::test_client::TestClient`. Defines: echo_app, get_text_roundtrip, url_points_at_bound_port, path_params_and_decoded_query, post_json_body_and_json_helper, form_post_is_decoded_by_handler. | - `.project-governance/PROJECT_MAP.md:147`

| `framework/tests/tests/tls_e2e.rs` | Rust (framework/tests/tests) | ! TLS end-to-end tests over real TCP sockets and a real rustls client. Defines: start, stop, pki. | - `.project-governance/PROJECT_MAP.md:148`

| `framework/tests/tests/user_middleware.rs` | Rust (framework/tests/tests) | ! Tests for user-defined and group-scoped middleware. Defines: middleware_modifies_response, middleware_runs_in_registration_order, middleware_can_short_circuit, middleware_applies_only_to_routes_registered_after, group_middleware_scopes_to | - `.project-governance/PROJECT_MAP.md:149`

| `framework/validation/src/lib.rs` | Rust (framework/validation/src) | ! # Aether Validation Crate | - `.project-governance/PROJECT_MAP.md:150`

| `framework/validation/src/simd.rs` | Rust (framework/validation/src) | ! # Word-at-a-time validation primitives Defines: validate_ascii_fast, validate_email_format. | - `.project-governance/PROJECT_MAP.md:151`

| `framework/validation/src/validator.rs` | Rust (framework/validation/src) | ! # Compile-Time Monomorphic Validation Engine Defines: validate, try_new, as_str, try_new, as_str. | - `.project-governance/PROJECT_MAP.md:152`

| `framework/websocket/src/connection.rs` | Rust (framework/websocket/src) | ! # Bounded RFC 6455 connection driver Defines: default, fmt. | - `.project-governance/PROJECT_MAP.md:153`

| `framework/websocket/src/handshake.rs` | Rust (framework/websocket/src) | ! # RFC 6455 opening handshake Defines: fmt, validate_handshake. | - `.project-governance/PROJECT_MAP.md:154`

| `framework/websocket/src/lib.rs` | Rust (framework/websocket/src) | ! # Aether WebSocket (RFC 6455) Defines: parse_frame, parse_client_frame. | - `.project-governance/PROJECT_MAP.md:155`

| `framework/benchmarks/comparators/actix_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:156`

| `framework/benchmarks/comparators/aether_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:157`

| `framework/benchmarks/comparators/aether_norm_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:158`

| `framework/benchmarks/comparators/axum_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:159`

| `framework/benchmarks/comparators/null_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. | - `.project-governance/PROJECT_MAP.md:160`

| `framework/benchmarks/comparators/actix_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. | - `.project-governance/PROJECT_MAP.md:161`

| `framework/benchmarks/comparators/aether_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. | - `.project-governance/PROJECT_MAP.md:162`

| `framework/benchmarks/comparators/aether_norm_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. | - `.project-governance/PROJECT_MAP.md:163`

| `framework/benchmarks/comparators/axum_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. | - `.project-governance/PROJECT_MAP.md:164`

| `framework/benchmarks/comparators/null_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. | - `.project-governance/PROJECT_MAP.md:165`

### Governance Directory Structure - `.project-governance/PROJECT_MAP.md:167`

| File | Role | - `.project-governance/PROJECT_MAP.md:168`

|---|---| - `.project-governance/PROJECT_MAP.md:169`

| OWNER_VISION.md | Read-only owner intent and constraints | - `.project-governance/PROJECT_MAP.md:170`

| SYSTEM_PROMPT.md | Project-independent AI instructions (managing brain rules) | - `.project-governance/PROJECT_MAP.md:171`

| TASK_SPLIT.md | Owner-editable coding/AI effort estimates by task type | - `.project-governance/PROJECT_MAP.md:172`

| WORKING_CONTEXT.md | Current work context (goal/state/next) - keep updated | - `.project-governance/PROJECT_MAP.md:173`

| PROJECT_MAP.md | Generated repository file index (roles/purpose per file) | - `.project-governance/PROJECT_MAP.md:174`

| WISDOM.md | AI-curated, source-backed project knowledge and decisions | - `.project-governance/PROJECT_MAP.md:175`

| notes/ | AI knowledge store (small markdown notes, reviewable) | - `.project-governance/PROJECT_MAP.md:176`

| routines/ | Deterministic routine scripts/checks (proposed by agent, confirmed by owner) | - `.project-governance/PROJECT_MAP.md:177`

| requirements.json | Active tasks - deleted upon completion | - `.project-governance/PROJECT_MAP.md:178`

| problems.json | Active bugs or obstacles | - `.project-governance/PROJECT_MAP.md:179`

| proposals.json | Proposed additions requiring approval | - `.project-governance/PROJECT_MAP.md:180`

| criticisms.json | Architecture or code quality concerns | - `.project-governance/PROJECT_MAP.md:181`

### Agent Team - `.project-governance/PROJECT_MAP.md:183`

| File | Role | - `.project-governance/PROJECT_MAP.md:184`

|---|---| - `.project-governance/PROJECT_MAP.md:185`

| agent-team/agent_dispatch.py | Background worker dispatcher; routines spend no model call | - `.project-governance/PROJECT_MAP.md:186`

| agent-team/dispatcher.json | Engines, concurrency and this project's routine presets | - `.project-governance/PROJECT_MAP.md:187`

| agent-team/HANDOFF.md | Manager handoff, rewritten after each milestone | - `.project-governance/PROJECT_MAP.md:188`

| agent-team/jobs/ | Worker prompts and transcripts, local only; digest.md keeps one line per deleted job | - `.project-governance/PROJECT_MAP.md:189`

| agent-team/consults/ | Consultation records: question, opinions, synthesis and decision; kept after the jobs are swept | - `.project-governance/PROJECT_MAP.md:190`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| PROJECT MAP - Current Repository Evidence Map | 1 | 3 |
| Detected Stack | 6 | 2 |
| Source & Config Files | 10 | 154 |
| Governance Directory Structure | 167 | 14 |
| Agent Team | 183 | 7 |

per-file cap: 577 quoted decision lines

