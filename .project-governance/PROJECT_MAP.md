# PROJECT MAP - Current Repository Evidence Map
_Generated: 2026-12-18T20:35:39Z by 4.3-clean-en_
_Root Path: C:\Users\hamza\Desktop\nwfm\aether-web-framework_
_Regenerate with: `python -B .project-governance/tools/project_governance_bootstrap.py map`_

## Detected Stack
- Rust
- Python

## Source & Config Files
Total Files Scanned: 151 executable/config files (markdown, data files, files over 800 KB and `.project-governance/` excluded)

| Path | Kind | Purpose (useful summary) |
|---|---|---|
| `gates.sh` | File .sh (.) | gates.sh — run every gate this repository has, and exit with the truth. |
| `framework/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/aether/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/core/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/dependency/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/examples/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/examples/basic_api.rs` | Rust (framework/examples) | Defines: main. |
| `framework/examples/full_async_api.rs` | Rust (framework/examples) | Defines: main. |
| `framework/examples/scheduling_demo.rs` | Rust (framework/examples) | Defines: main. |
| `framework/fuzz/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/http/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/middleware/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/openapi/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/router/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/runtime/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/scheduler/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/security/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/tests/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/validation/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/websocket/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/aether/src/app.rs` | Rust (framework/aether/src) | Defines: next_request_id. |
| `framework/aether/src/auth.rs` | Rust (framework/aether/src) | ! # Bearer authentication middleware Defines: require_bearer, refusal, the_refusal_names_the_scheme_without_a_reason. |
| `framework/aether/src/body_pump.rs` | Rust (framework/aether/src) | ! The HTTP/1.1 pump behind a streamed request body. Defines: new. |
| `framework/aether/src/config.rs` | Rust (framework/aether/src) | ! # Aether Production Configuration Engine |
| `framework/aether/src/cookie.rs` | Rust (framework/aether/src) | ! Signed cookie values, read off the request. Defines: issued, example, signed_cookie. |
| `framework/aether/src/diagnostics.rs` | Rust (framework/aether/src) | ! Where a 5xx detail goes when the response body redacts it. Defines: fmt, set_error_reporter, within_request, report_redacted_error. |
| `framework/aether/src/extensions.rs` | Rust (framework/aether/src) | ! Request-scoped values: a type-keyed map that travels with one request. |
| `framework/aether/src/extract.rs` | Rust (framework/aether/src) | ! Typed request extractors. Defines: example, from_parts, from_request, reject. |
| `framework/aether/src/handler.rs` | Rust (framework/aether/src) | ! Handler dispatch for the typed extractor system. Defines: run, into_async, call, call, call. |
| `framework/aether/src/http2.rs` | Rust (framework/aether/src) | ! The HTTP/2 frontend: `h2`'s stream machinery wired onto the same [`ServiceCore`] that |
| `framework/aether/src/lib.rs` | Rust (framework/aether/src) | ! # Aether Web Framework |
| `framework/aether/src/request_body.rs` | Rust (framework/aether/src) | ! The handler half of a streamed request body. Defines: fmt, fmt, next_chunk, poll_chunk. |
| `framework/aether/src/scheduling.rs` | Rust (framework/aether/src) | ! Opt-in adaptive scheduling for the Aether serve path. Defines: progressed, finished. |
| `framework/aether/src/serve.rs` | Rust (framework/aether/src) | ! The protocol-independent request-serving core. |
| `framework/aether/src/static_dir.rs` | Rust (framework/aether/src) | ! # Dynamic static-directory serving Defines: with_max_age, default, serve_from_dir. |
| `framework/aether/src/test_client.rs` | Rust (framework/aether/src) | ! Ergonomic in-process HTTP test client. Defines: example, start, addr, url, request, get. |
| `framework/aether/src/tls.rs` | Rust (framework/aether/src) | ! TLS termination: certificate loading, ALPN advertisement, and live renewal. Defines: fmt. |
| `framework/aether/src/transport.rs` | Rust (framework/aether/src) | ! The connection transport layer: one socket, several possible framings. Defines: peer_addr, negotiated_alpn, shutdown_within, poll_read, poll_write. |
| `framework/benchmarks/benches/http_hotpath_bench.rs` | Rust (framework/benchmarks/benches) | ! Targeted hot-path micro-benchmarks: only the parts under suspicion. Defines: bench_http1_parse, bench_response_write. |
| `framework/benchmarks/benches/router_bench.rs` | Rust (framework/benchmarks/benches) | Defines: bench_radix_router. |
| `framework/benchmarks/comparators/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/core/src/arena.rs` | Rust (framework/core/src) | ! # Aether Request-Scoped Arena Allocator Defines: with_capacity, alloc, alloc_slice, reset, bytes_used. |
| `framework/core/src/bitset.rs` | Rust (framework/core/src) | ! # Aether Bitset Utilities Defines: new, set, clear, contains, intersects, count_ones. |
| `framework/core/src/ccb.rs` | Rust (framework/core/src) | ! # Aether Connection Control Block (CCB) Defines: new, is_keepalive, is_tls, increment_requests. |
| `framework/core/src/diagnostic.rs` | Rust (framework/core/src) | ! # Aether Diagnostic & Error Experience Engine Defines: code_str, title. |
| `framework/core/src/error.rs` | Rust (framework/core/src) | Defines: error_code, to_diagnostic. |
| `framework/core/src/lib.rs` | Rust (framework/core/src) | Rust source file; read for exact role. |
| `framework/dependency/src/dag.rs` | Rust (framework/dependency/src) | ! # Precompiled Topological DAG Dependency Graph Defines: new, add_node, compile_execution_plan, default, test_topological_sort_and_cycle_check. |
| `framework/dependency/src/lib.rs` | Rust (framework/dependency/src) | ! # Aether Precompiled Dependency Injection Crate |
| `framework/dependency/src/scope.rs` | Rust (framework/dependency/src) | ! # DI Scopes and Lifetime Management |
| `framework/docs/perf-baseline/extensions_pricing-2026-10-26.rs` | Rust (framework/docs/perf-baseline) | ! Track 74 / PROB-0016 durable evidence: what a per-request `Extensions` payload actually costs |
| `framework/docs/perf-baseline/socket_paths-2026-10-19.rs` | Rust (framework/docs/perf-baseline) | Isolated A/B: same socket I/O loop, two handler-execution paths. Defines: done_work, serve_conn, window_complete, starts_with_crlfcrlf, complete_request_len, run_server. |
| `framework/fuzz/fuzz_targets/http_parse_fuzz.rs` | Rust (framework/fuzz/fuzz_targets) | ! # HTTP parser fuzz runner Defines: usage, unsigned, seconds, main. |
| `framework/fuzz/src/lib.rs` | Rust (framework/fuzz/src) | ! # Deterministic HTTP parser fuzz campaign Defines: mix, scale, new, next_u64, below, byte. |
| `framework/http/src/header.rs` | Rust (framework/http/src) | ! # Zero-Copy and Compact HTTP Headers Defines: value_str. |
| `framework/http/src/lib.rs` | Rust (framework/http/src) | ! # Aether HTTP Core Crate |
| `framework/http/src/limits.rs` | Rust (framework/http/src) | ! # HTTP Security Limits (RFC9112 & DoS Protection) |
| `framework/http/src/method.rs` | Rust (framework/http/src) | ! # Fast Bitset-backed HTTP Method Representation Defines: bit, bitmask, from_bytes, as_str, fmt. |
| `framework/http/src/multipart.rs` | Rust (framework/http/src) | ! # RFC 7578 `multipart/form-data` parser Defines: text, header, parse, parse_with_boundary. |
| `framework/http/src/parser.rs` | Rust (framework/http/src) | ! # Ultra-fast Zero-Copy HTTP Request Parser Defines: ows_trim, ows_trim_bytes, parse, from_head, parse_head. |
| `framework/http/src/response.rs` | Rust (framework/http/src) | ! # Aether Response Builder Defines: next_chunk, new, from_chunks, next_chunk, next_chunk, next_chunk. |
| `framework/http/src/static_files.rs` | Rust (framework/http/src) | ! # Aether Static Files Engine Defines: mime_from_extension, generate_etag, etag_matches, safe_resolve_path. |
| `framework/http/src/url.rs` | Rust (framework/http/src) | ! # URL Percent-Decoding Defines: hex_val, percent_decode_cow, percent_decode, form_decode, form_decode_cow, test_no_escapes_borrows. |
| `framework/http/tests/parser_properties.rs` | Rust (framework/http/tests) | ! Property tests for the HTTP/1.1 request parser. Defines: limits, method_strategy, path_strategy, valid_request_strategy, raw_uri, wire. |
| `framework/middleware/src/compression.rs` | Rust (framework/middleware/src) | ! # Compression Middleware (Gzip & Brotli) Defines: default, default, new, apply. |
| `framework/middleware/src/cors.rs` | Rust (framework/middleware/src) | ! # CORS Middleware Defines: default, new, apply, apply_for_origin. |
| `framework/middleware/src/forwarded.rs` | Rust (framework/middleware/src) | ! # Trusted-proxy client identity Defines: new, trusts, client_ip. |
| `framework/middleware/src/host_validation.rs` | Rust (framework/middleware/src) | ! `Host` header allow-listing. Defines: new, accepts. |
| `framework/middleware/src/lib.rs` | Rust (framework/middleware/src) | ! # Aether Middleware Pipeline Crate |
| `framework/middleware/src/logger.rs` | Rust (framework/middleware/src) | Defines: new, enabled, start, log. |
| `framework/middleware/src/rate_limit.rs` | Rust (framework/middleware/src) | ! Per-client flood mitigation (OWNER_VISION §5: Slowloris & Flood Mitigation). Defines: default, new, config, counters, check. |
| `framework/middleware/src/security.rs` | Rust (framework/middleware/src) | Defines: default, new, needs_nonce, apply. |
| `framework/openapi/src/lib.rs` | Rust (framework/openapi/src) | ! # Aether OpenAPI v3.1 Spec Generator |
| `framework/router/src/lib.rs` | Rust (framework/router/src) | ! # Aether Router Crate |
| `framework/router/src/node.rs` | Rust (framework/router/src) | ! # Radix Trie Node Representation Defines: new, supports_method, get_handler, add_handler, set_param_names, param_names_for. |
| `framework/router/src/params.rs` | Rust (framework/router/src) | ! # Zero-Copy Path Parameter Extraction |
| `framework/router/src/trie.rs` | Rust (framework/router/src) | ! # Segment Trie Router with Single-Instruction Bitmask Method Matching Defines: new, allow_header_for_target, bitmask_to_allow_header, add_route. |
| `framework/router/tests/router_properties.rs` | Rust (framework/router/tests) | ! Property tests for the segment trie router. Defines: token, a_registered_static_route_matches_its_own_path, parametrised_route. |
| `framework/runtime/src/lib.rs` | Rust (framework/runtime/src) | ! # Aether Runtime Crate |
| `framework/runtime/src/worker.rs` | Rust (framework/runtime/src) | ! # Aether Connection Worker Event Loop Defines: handle_connection, respond. |
| `framework/runtime/tests/connection.rs` | Rust (framework/runtime/tests) | ! The legacy worker loop is a byte-stream frontend, so a request it cannot reassemble is a Defines: demo_router, serve_once, exchange, a_request_split_across_two_reads_is_answered_once, two_pipelined_requests_in_one_read_are_both_answered,  |
| `framework/scheduler/examples/active_trace.rs` | Rust (framework/scheduler/examples) | ! Deterministic behavioural trace of the engine, used to prove an internal change is Defines: ns, dump, scene_rotation. |
| `framework/scheduler/examples/pump_cost.rs` | Rust (framework/scheduler/examples) | ! Cost of one HTTP request's scheduling cycle as a function of live connection count. Defines: request_cycle, bench, main, measure. |
| `framework/scheduler/src/baseline.rs` | Rust (framework/scheduler/src) | Defines: from_cfg, observe_completed, sample_count, value, classify, cfg_with. |
| `framework/scheduler/src/config.rs` | Rust (framework/scheduler/src) | Defines: default. |
| `framework/scheduler/src/engine.rs` | Rust (framework/scheduler/src) | Defines: new, job, job_mut. |
| `framework/scheduler/src/job.rs` | Rust (framework/scheduler/src) | Defines: is_divisible, is_terminal, index, connection, handler, cpu_heavy. |
| `framework/scheduler/src/lib.rs` | Rust (framework/scheduler/src) | ! # aether-scheduler |
| `framework/scheduler/src/policy.rs` | Rust (framework/scheduler/src) | Defines: name, admission_order, pick_execution, quota, round_budget, on_arrive. |
| `framework/scheduler/src/quota.rs` | Rust (framework/scheduler/src) | Defines: grant, observe_slice. |
| `framework/scheduler/src/resources.rs` | Rust (framework/scheduler/src) | Defines: new, over_ceiling, memory_available, grow_memory, shrink_memory, capacity_block. |
| `framework/scheduler/src/sim.rs` | Rust (framework/scheduler/src) | ! Deterministic discrete-event simulator used by tests and the policy-comparison Defines: name, new, next_u64, f64, below, exponential. |
| `framework/scheduler/src/tree.rs` | Rust (framework/scheduler/src) | Defines: new, queue, is_queued, unqueue, reclassify, promote_divisible. |
| `framework/scheduler/tests/engine.rs` | Rust (framework/scheduler/tests) | ! Deterministic engine tests on a virtual clock (design §9.1). Every policy Defines: ms, cfg_with, res_with, engine, admission_respects_slot_bounds, queue_overflow_rejects_oldest_arrival_policy. |
| `framework/scheduler/tests/memory_reprice.rs` | Rust (framework/scheduler/tests) | ! Re-pricing a live job's memory registration (`SchedulerEngine::adjust_memory`). Defines: ms, engine, activate, growth_beyond_the_budget_is_refused_and_changes_nothing, shrinking_returns_bytes_to_work_that_was_blocked_on_them, only_a_runni |
| `framework/scheduler/tests/policy_extension.rs` | Rust (framework/scheduler/tests) | ! A scheduling policy from outside this crate. Defines: ms, slots, new, bump, name, pick_execution. |
| `framework/scheduler/tests/pump_head_of_line.rs` | Rust (framework/scheduler/tests) | ! Head-of-line blocking in `SchedulerEngine::pump`. Defines: ms, engine, tree, state, handler_behind_unfittable_connection_is_admitted, interleaved_unfittable_and_fitting_jobs_all_progress. |
| `framework/scheduler/tests/sim.rs` | Rust (framework/scheduler/tests) | ! Invariant tests for the deterministic policy-comparison simulator. Defines: workload_is_reproducible_byte_for_byte, every_job_is_accounted_for_exactly_once, all_policies_do_identical_total_work_when_nothing_is_rejected, throughput_reports |
| `framework/scheduler/tests/stress.rs` | Rust (framework/scheduler/tests) | ! Stress tests for the scheduling engine: high-volume mixed-kind workloads and a Defines: next, below, engine, stress_mixed_kinds_5000_jobs_no_leaks. |
| `framework/security/src/auth.rs` | Rust (framework/security/src) | ! # Bearer authentication Defines: owned_heap, value_heap, fmt. |
| `framework/security/src/constant_time.rs` | Rust (framework/security/src) | ! # Constant-Time Comparison Utilities Defines: constant_time_eq, test_constant_time. |
| `framework/security/src/cookie.rs` | Rust (framework/security/src) | ! # Name-bound signed cookie values Defines: fmt. |
| `framework/security/src/csp.rs` | Rust (framework/security/src) | ! Content-Security-Policy nonces and hashes. Defines: fmt, generate, from_token. |
| `framework/security/src/csrf.rs` | Rust (framework/security/src) | ! # Signed double-submit CSRF tokens Defines: as_str, default. |
| `framework/security/src/jwt.rs` | Rust (framework/security/src) | ! # JWT Validator Defines: default, new, verify_signature. |
| `framework/security/src/lib.rs` | Rust (framework/security/src) | ! # Aether Security Crate |
| `framework/security/src/smuggling.rs` | Rust (framework/security/src) | ! # HTTP Request Smuggling & Desync Detection (RFC 9112 Section 6.3) Defines: audit_request_desync, ows_str, audit, malformed. |
| `framework/security/tests/secret_rendering.rs` | Rust (framework/security/tests) | ! The credential-shaped values the framework hands out must not carry their secret into a log. Defines: the_csrf_token_renders_a_placeholder, a_refusal_carries_no_credential. |
| `framework/tests/examples/h2_handframed_cap.py` | Python (framework/tests/examples) | Hand-framed HTTP/2 client: the check a cap-aware library client cannot make. Defines: launch, main. |
| `framework/tests/examples/h2_interop_server.rs` | Rust (framework/tests/examples) | ! A live HTTP/2 server, for the manual interop check against a client implementation that is Defines: pki, main. |
| `framework/tests/examples/openloop_loadgen.rs` | Rust (framework/tests/examples) | ! A fixed-rate (open-loop) HTTP/1.1 load generator, for measuring the server's throughput |
| `framework/tests/examples/pgo_train.rs` | Rust (framework/tests/examples) | ! Profile-guided training run that terminates on its own. Defines: main, parse. |
| `framework/tests/examples/sched_serve.rs` | Rust (framework/tests/examples) | ! A serve path with the admission scheduler switched on, for measuring it under real load. |
| `framework/tests/src/lib.rs` | Rust (framework/tests/src) | [cfg(test)] Defines: test_error_codes_and_diagnostics, test_server_banner, test_static_mime_and_etag. |
| `framework/tests/tests/bearer_auth.rs` | Rust (framework/tests/tests) | ! End-to-end tests for the bearer-authentication layer (F-13). Defines: mint, bearer_token, every_invalid_credential_gets_the_same_401_and_the_route_never_runs. |
| `framework/tests/tests/csrf.rs` | Rust (framework/tests/tests) | ! End-to-end tests for the signed double-submit CSRF layer (F-12). Defines: tokens, cookies, issued, planted, pair, app_with_form. |
| `framework/tests/tests/error_reporting.rs` | Rust (framework/tests/tests) | ! The redacted half of the handler-error contract, over a real socket. Defines: seen, error_status, redacted_detail, error_status, error_detail, a_redacted_5xx_detail_reaches_the_reporter_under_the_response_request_id. |
| `framework/tests/tests/extensions_e2e.rs` | Rust (framework/tests/tests) | ! Request-scoped extensions, end to end over the HTTP/1.1 frontend. Defines: marked_app, an_extension_set_by_middleware_reaches_the_handler, two_middlewares_share_one_map_and_both_values_survive, a_group_extension_reaches_its_routes_and_no_ |
| `framework/tests/tests/extractors.rs` | Rust (framework/tests/tests) | ! Tests for the typed extractor system (`Path`, `Query`, `Json`, `Form`, `State`). Defines: extractor_app, path_primitive, path_string, path_struct_with_multiple_params, cross_name_params_extract_under_each_methods_name. |
| `framework/tests/tests/facade_wiring.rs` | Rust (framework/tests/tests) | ! # Facade wiring — security and OpenAPI reachable through `aether` Defines: headers, a_jwt_verifies_through_the_facade, constant_time_comparison_is_reachable_through_the_facade, the_desync_audit_rejects_conflicting_framing_through_the_faca |
| `framework/tests/tests/handler_exec_semantics.rs` | Rust (framework/tests/tests) | ! Stage 0: wire-level contract tests for handler EXECUTION semantics. Defines: start, signal_shutdown, finish_shutdown, stop, header, connect. |
| `framework/tests/tests/http2_e2e.rs` | Rust (framework/tests/tests) | ! HTTP/2 end-to-end tests: a real rustls handshake, ALPN `h2`, a real `h2` client, real Defines: start, stop, pki. |
| `framework/tests/tests/http_conformance.rs` | Rust (framework/tests/tests) | ! RFC 9112 §3.2 request-target conformance, driven over real TCP sockets. Defines: start, stop, header, body_text, ask. |
| `framework/tests/tests/http_e2e.rs` | Rust (framework/tests/tests) | ! End-to-end tests over real TCP sockets. Defines: start, stop, header, json, connect, send. |
| `framework/tests/tests/nested_routers.rs` | Rust (framework/tests/tests) | ! Nested state and mountable sub-applications, over real sockets. Defines: temp_dir, a_mounted_router_serves_under_its_prefix_and_not_without_it, a_mounted_router_state_answers_before_the_app_state, a_scope_that_does_not_register_a_type_kee |
| `framework/tests/tests/openapi_derivation.rs` | Rust (framework/tests/tests) | ! The OpenAPI document is derived from the route table, not written by hand. Defines: operations, parameter_names, status_codes, the_document_covers_every_route_the_app_registered, a_shared_dynamic_level_is_named_per_route. |
| `framework/tests/tests/response_exit.rs` | Rust (framework/tests/tests) | ! The response exit: the last place a status, an identifier and a reason phrase can be Defines: error_status, error_detail, read_head, an_error_status_outside_the_error_range_answers_500. |
| `framework/tests/tests/scheduling.rs` | Rust (framework/tests/tests) | ! Wire-level tests for the adaptive scheduling integration over real TCP sockets. Defines: start, stop, get_raw, status_of, base_cfg, scheduled_server_serves_requests_normally. |
| `framework/tests/tests/signed_cookies.rs` | Rust (framework/tests/tests) | ! End-to-end tests for signed cookie values (PRR §8 item 7, the half this track closed). Defines: signer, classify, app, issued, signed_pair, issued_value. |
| `framework/tests/tests/streaming.rs` | Rust (framework/tests/tests) | ! Streamed response bodies over real sockets. Defines: start, stop, header, connect, send, send_request. |
| `framework/tests/tests/streaming_request.rs` | Rust (framework/tests/tests) | ! Streamed request bodies over real sockets. Defines: start, stop, header, json, connect, send. |
| `framework/tests/tests/test_client.rs` | Rust (framework/tests/tests) | ! Tests for `aether::test_client::TestClient`. Defines: echo_app, get_text_roundtrip, url_points_at_bound_port, path_params_and_decoded_query, post_json_body_and_json_helper, form_post_is_decoded_by_handler. |
| `framework/tests/tests/tls_e2e.rs` | Rust (framework/tests/tests) | ! TLS end-to-end tests over real TCP sockets and a real rustls client. Defines: start, stop, pki. |
| `framework/tests/tests/user_middleware.rs` | Rust (framework/tests/tests) | ! Tests for user-defined and group-scoped middleware. Defines: middleware_modifies_response, middleware_runs_in_registration_order, middleware_can_short_circuit, middleware_applies_only_to_routes_registered_after, group_middleware_scopes_to |
| `framework/validation/src/lib.rs` | Rust (framework/validation/src) | ! # Aether Validation Crate |
| `framework/validation/src/simd.rs` | Rust (framework/validation/src) | ! # Word-at-a-time validation primitives Defines: validate_ascii_fast, validate_email_format. |
| `framework/validation/src/validator.rs` | Rust (framework/validation/src) | ! # Compile-Time Monomorphic Validation Engine Defines: validate, try_new, as_str, try_new, as_str. |
| `framework/websocket/src/connection.rs` | Rust (framework/websocket/src) | ! # Bounded RFC 6455 connection driver Defines: default, fmt. |
| `framework/websocket/src/handshake.rs` | Rust (framework/websocket/src) | ! # RFC 6455 opening handshake Defines: fmt, validate_handshake. |
| `framework/websocket/src/lib.rs` | Rust (framework/websocket/src) | ! # Aether WebSocket (RFC 6455) Defines: parse_frame, parse_client_frame. |
| `framework/benchmarks/comparators/actix_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/comparators/aether_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/comparators/aether_norm_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/comparators/axum_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/comparators/null_arm/Cargo.toml` | Rust project config | Defines package metadata, dependencies and build settings. |
| `framework/benchmarks/comparators/actix_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. |
| `framework/benchmarks/comparators/aether_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. |
| `framework/benchmarks/comparators/aether_norm_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. |
| `framework/benchmarks/comparators/axum_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. |
| `framework/benchmarks/comparators/null_arm/src/main.rs` | Rust entry point | Bootstraps the application and starts runtime execution. |

## Governance Directory Structure
| File | Role |
|---|---|
| OWNER_VISION.md | Read-only owner intent and constraints |
| SYSTEM_PROMPT.md | Project-independent AI instructions (managing brain rules) |
| TASK_SPLIT.md | Owner-editable coding/AI effort estimates by task type |
| WORKING_CONTEXT.md | Current work context (goal/state/next) - keep updated |
| PROJECT_MAP.md | Generated repository file index (roles/purpose per file) |
| WISDOM.md | AI-curated, source-backed project knowledge and decisions |
| notes/ | AI knowledge store (small markdown notes, reviewable) |
| routines/ | Deterministic routine scripts/checks (proposed by agent, confirmed by owner) |
| requirements.json | Active tasks - deleted upon completion |
| problems.json | Active bugs or obstacles |
| proposals.json | Proposed additions requiring approval |
| criticisms.json | Architecture or code quality concerns |

## Agent Team
| File | Role |
|---|---|
| agent-team/agent_dispatch.py | Background worker dispatcher; routines spend no model call |
| agent-team/dispatcher.json | Engines, concurrency and this project's routine presets |
| agent-team/HANDOFF.md | Manager handoff, rewritten after each milestone |
| agent-team/jobs/ | Worker prompts and transcripts, local only; digest.md keeps one line per deleted job |
| agent-team/consults/ | Consultation records: question, opinions, synthesis and decision; kept after the jobs are swept |