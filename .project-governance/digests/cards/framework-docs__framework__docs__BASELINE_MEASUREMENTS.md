# Aether Baseline Measurements

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/BASELINE_MEASUREMENTS.md`
- role: framework-docs / kind: markdown / status: dated
- size: 18.2 KiB, 342 line(s), sha256 `9c5f50865161`
- modified: 2026-12-19

## Gist (first paragraph, verbatim)

- **SUPERSEDED — 2026-10-18.** Recorded on a different machine/profile (and with an incorrect Rust version line). Use [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md) for the measurements taken during the final audit. - `framework/docs/BASELINE_MEASUREMENTS.md:4`

## Headings

- ### Missing Protections
- ## Correctness Issues Found
- ### High Priority
- ### Medium Priority
- ### Low Priority
- ## Performance Gaps
- ### Missing Optimizations
- ### Potential Optimizations
- ## Developer Experience Gaps
- ### Missing Features
- ## Summary
- ### Strengths
- ### Weaknesses
- ### Priorities

## Key lines (verbatim)

- [number] **Total Tests**: 19 tests passed - `framework/docs/BASELINE_MEASUREMENTS.md:74`
- [number] **aether-core**: 2 tests (arena, bitset) - `framework/docs/BASELINE_MEASUREMENTS.md:84`
- [number] **aether-http**: 3 tests (smuggling protection, path traversal) - `framework/docs/BASELINE_MEASUREMENTS.md:85`
- [number] **aether-router**: 1 test (radix routing with params) - `framework/docs/BASELINE_MEASUREMENTS.md:86`
- [decision] Current, per test target (re-measured 2026-11-13 on the track-207 tree by parsing the `test result:` lines of `cargo test --workspace` — 64 result lines, 991 passed / 0 failed / 1 ignored; the chain below runs from track 60's 488 to track 86's 540 and is kept as the record of those tracks, not as the current total. Tracks 87–203 are all recorded in the register, mapped by `.project-governance/TRACK_INDEX.md`; track 207 is the reading this table carries). Track 60's read of the same table was 488, track 62's three `app.rs` worker-count unit tests took it to 491, track 65's one `app.rs` bind-advice unit test took it to 492, track 67's one `http2_e2e` wire test took it to 493, track 68's four `http2.rs` pricing-and-refusal unit tests took it to 497, track 69's six — three `transport.rs` classifier unit tests, two `trie.rs` catch-all unit tests, one `http_e2e` HTTP/1.0-upgrade wire test — took it to 503, track 70's three — two `http_e2e` wire tests and one `scheduling` wire test, all three delivering a budget-refused 413 over a live socket — took it to 506, track 71's three — two `trie.rs` router unit tests and one `extractors` wire test, all three pinning under which name a shared radix `Param` level reports a capture — took it to 509, and track 72's four — three `aether-websocket` unit tests and one `scheduling` wire test, all four poking the write side of a WebSocket session whose peer stopped consuming — took it to 513, track 73 added none (its work was lint-shaped rewrites and markdown, and no markdown here is a build input), and track 74's thirteen — nine `extensions.rs` unit tests for the priced map, one `http2.rs` unit test that calls every body producer, two `extensions_e2e` wire tests that park a live request and read its registration back, one `http2_e2e` wire test for the same over h2c — took it to 526, and track 75's one — a `http_e2e` wire test that pins both sides of the connection budget a 1-byte-chunk upload meets before the parser's decoded body limit does — took it to 527, and track 83's two — one `error_reporting` wire test that proves a redacted 5xx detail reaches the installed reporter under the response's own `X-Request-ID`, plus one `diagnostics.rs` doctest that installs a reporter — took it to 529, track 84's one — an `http_e2e` wire test that trickles a 4-byte body past a 100 ms handler timeout and is served because the receive budget is its own 5 s setting — took it to 530, and track 85's six — two `handler_exec_semantics` wire tests (an RST-earning client cancels its handler; a keep-alive client sitting on an in-flight request does not), two `http2_e2e` h2c wire tests (per-stream `RST_STREAM`, and a dropped connection), and two `tls_e2e` wire tests (abrupt departure cancels, `close_notify` half-close is still answered) — took it to 536, and track 86's four — three `aether-websocket` unit tests for the going-away close frame and one `http_e2e` wire test that reads `1001` off a live socket at shutdown, alongside the one it rewrote — took it to 540. The 2026-10-23 version of this table read 474 and the `2026-10-21` one pre-dated the WebSocket behaviour tests. The performance numbers above it remain the superseded 2026-10-18 snapshot; only this table is kept current): - `framework/docs/BASELINE_MEASUREMENTS.md:90`
- [decision] The ±5% deltas sit inside the 9.4% noise floor and flip sign between cells, so no cost number is claimed. The only solid facts: the enabled path serves correctly under load (0 failures, 0 refused — burst was never tripped) and adds no visible allocation change. A real number needs a quieter machine or far longer runs; per the perf protocol this measurement is closed as inconclusive rather than repeated. - `framework/docs/BASELINE_MEASUREMENTS.md:191`
- [decision] ❌ No Content-Security-Policy header - `framework/docs/BASELINE_MEASUREMENTS.md:258`

## Decision coverage (verbatim)

### preamble - `framework/docs/BASELINE_MEASUREMENTS.md:1`

<!-- cite-check: snapshot 2026-10-18 --> - `framework/docs/BASELINE_MEASUREMENTS.md:1`

### Aether Baseline Measurements - `framework/docs/BASELINE_MEASUREMENTS.md:2`

> **SUPERSEDED — 2026-10-18.** Recorded on a different machine/profile (and with an incorrect
> Rust version line). Use [PRODUCTION_READINESS_REPORT.md](PRODUCTION_READINESS_REPORT.md)
> for the measurements taken during the final audit. - `framework/docs/BASELINE_MEASUREMENTS.md:4`

### Environment - `framework/docs/BASELINE_MEASUREMENTS.md:8`

- **OS**: Windows (Windows Subsystem for Linux or native Windows) - `framework/docs/BASELINE_MEASUREMENTS.md:9`

- **Date**: 2026-10-18 - `framework/docs/BASELINE_MEASUREMENTS.md:10`

- **Rust Version**: 1.53.1 (from tokio dependency) - `framework/docs/BASELINE_MEASUREMENTS.md:11`

- **Build Profile**: Release (opt-level=3, lto=fat, codegen-units=1, panic=abort, strip=true) - `framework/docs/BASELINE_MEASUREMENTS.md:12`

### Clean Release Build - `framework/docs/BASELINE_MEASUREMENTS.md:18`

- **Time**: 1m 13.566s - `framework/docs/BASELINE_MEASUREMENTS.md:19`

- **Command**: `cargo clean && cargo build --release` - `framework/docs/BASELINE_MEASUREMENTS.md:20`

- **Result**: Successful with 2 warnings (unused variable, unused field) - `framework/docs/BASELINE_MEASUREMENTS.md:21`

### Benchmark Build - `framework/docs/BASELINE_MEASUREMENTS.md:23`

- **Time**: 3m 34s (includes criterion dependencies) - `framework/docs/BASELINE_MEASUREMENTS.md:24`

- **Command**: `cargo bench` - `framework/docs/BASELINE_MEASUREMENTS.md:25`

- **Result**: Successful - `framework/docs/BASELINE_MEASUREMENTS.md:26`

### Release Binaries - `framework/docs/BASELINE_MEASUREMENTS.md:32`

- **basic_api.exe**: 379 KB - `framework/docs/BASELINE_MEASUREMENTS.md:33`

- **full_async_api.exe**: 442 KB - `framework/docs/BASELINE_MEASUREMENTS.md:34`

**Analysis**: Binary sizes are reasonable for a Rust web framework with tokio. The ~2 GB size mentioned in the task was not observed. The actual sizes are: - `framework/docs/BASELINE_MEASUREMENTS.md:36`

- Small enough for container images - `framework/docs/BASELINE_MEASUREMENTS.md:37`

- Includes tokio runtime (largest dependency) - `framework/docs/BASELINE_MEASUREMENTS.md:38`

- No excessive debug symbols (strip=true enabled) - `framework/docs/BASELINE_MEASUREMENTS.md:39`

- LTO and optimizations active - `framework/docs/BASELINE_MEASUREMENTS.md:40`

### Static Route Lookup - `framework/docs/BASELINE_MEASUREMENTS.md:46`

- **Mean**: 231.36 ns - `framework/docs/BASELINE_MEASUREMENTS.md:47`

- **Range**: [221.59 ns, 241.61 ns] - `framework/docs/BASELINE_MEASUREMENTS.md:48`

- **Iterations**: 20M - `framework/docs/BASELINE_MEASUREMENTS.md:49`

- **Outliers**: 4 high severe (4%) - `framework/docs/BASELINE_MEASUREMENTS.md:50`

### Two-Parameter Route Lookup - `framework/docs/BASELINE_MEASUREMENTS.md:52`

- **Mean**: 459.82 ns - `framework/docs/BASELINE_MEASUREMENTS.md:53`

- **Range**: [434.85 ns, 489.49 ns] - `framework/docs/BASELINE_MEASUREMENTS.md:54`

- **Iterations**: 9.2M - `framework/docs/BASELINE_MEASUREMENTS.md:55`

- **Outliers**: 3 high mild (3%) - `framework/docs/BASELINE_MEASUREMENTS.md:56`

**Analysis**: - `framework/docs/BASELINE_MEASUREMENTS.md:58`

- Router performance is excellent (sub-microsecond) - `framework/docs/BASELINE_MEASUREMENTS.md:59`

- Static routes are ~2x faster than parameterized routes - `framework/docs/BASELINE_MEASUREMENTS.md:60`

- Low outlier count indicates stable performance - `framework/docs/BASELINE_MEASUREMENTS.md:61`

- Radix trie with bitmask matching is effective - `framework/docs/BASELINE_MEASUREMENTS.md:62`

### Unit Tests - `framework/docs/BASELINE_MEASUREMENTS.md:68`

> Snapshot of 2026-10-18, kept as the record of that run. It is not a current count: the same
> `cargo test --workspace` command now reports **518 in-crate unit tests** (the per-target table
> below is the current reading, re-measured 2026-11-13 on the track-207 tree — where it is 518). - `framework/docs/BASELINE_MEASUREMENTS.md:70`

- **Total Tests**: 19 tests passed - `framework/docs/BASELINE_MEASUREMENTS.md:74`

- **Failed**: 0 - `framework/docs/BASELINE_MEASUREMENTS.md:75`

- **Warnings**: 3 (unused imports, unused variable, unused field) - `framework/docs/BASELINE_MEASUREMENTS.md:76`

### Test Breakdown - `framework/docs/BASELINE_MEASUREMENTS.md:78`

> Re-measured 2026-10-20 with `cargo test --workspace` (376 passed / 0 failed / 1 ignored). The
> original snapshot below predates most of the framework and contradicted the per-crate counts
> elsewhere in these docs, so it is replaced rather than kept as a second source of truth.
>
> - **aether-core**: 2 tests (arena, bitset)
> - **aether-http**: 3 tests (smuggling protection, path traversal)
> - **aether-router**: 1 test (radix routing with params)
> - **aether-security**: 2 tests (constant-time, JWT verification)
> - **aether-serialization / -observability / -openapi / -runtime / -validation**: 0 tests - `framework/docs/BASELINE_MEASUREMENTS.md:80`

Current, per test target (re-measured 2026-11-13 on the track-207 tree by parsing the `test result:`
lines of `cargo test --workspace` — 64 result lines, 991 passed / 0 failed / 1 ignored; the chain
below runs from track 60's 488 to track 86's 540 and is kept as the record of those tracks, not as
the current total. Tracks 87–203 are all recorded in the register, mapped by
`.project-governance/TRACK_INDEX.md`; track 207 is the reading this table carries). Track 60's
read of the
same table was 488, track 62's three `app.rs` worker-count unit tests took it to 491, track 65's
one `app.rs` bind-advice unit test took it to 492, track 67's one `http2_e2e` wire test took it to
493, track 68's four `http2.rs` pricing-and-refusal unit tests took it to 497, track 69's six —
three `transport.rs` classifier unit tests, two `trie.rs` catch-all unit tests, one `http_e2e`
HTTP/1.0-upgrade wire test — took it to 503, track 70's three — two `http_e2e` wire tests and
one `scheduling` wire test, all three delivering a budget-refused 413 over a live socket — took it
to 506, track 71's three — two `trie.rs` router unit tests and one `extractors` wire test, all
three pinning under which name a shared radix `Param` level reports a capture — took it to 509, and
track 72's four — three `aether-websocket` unit tests and one `scheduling` wire test, all four
poking the write side of a WebSocket session whose peer stopped consuming — took it to 513, track 73
added none (its work was lint-shaped rewrites and markdown, and no markdown here is a build input), and
track 74's thirteen — nine `extensions.rs` unit tests for the priced map, one `http2.rs` unit test that
calls every body producer, two `extensions_e2e` wire tests that park a live request and read its
registration back, one `http2_e2e` wire test for the same over h2c — took it to 526, and track 75's
one — a `http_e2e` wire test that pins both sides of the connection budget a 1-byte-chunk upload
meets before the parser's decoded body limit does — took it to 527, and track 83's two — one
`error_reporting` wire test that proves a redacted 5xx detail reaches the installed reporter under
the response's own `X-Request-ID`, plus one `diagnostics.rs` doctest that installs a reporter —
took it to 529, track 84's one — an `http_e2e` wire test that trickles a 4-byte body past a
100 ms handler timeout and is served because the receive budget is its own 5 s setting — took it to
530, and track 85's six — two `handler_exec_semantics` wire tests (an RST-earning client cancels
its handler; a keep-alive client sitting on an in-flight request does not), two `http2_e2e` h2c
wire tests (per-stream `RST_STREAM`, and a dropped connection), and two `tls_e2e` wire tests
(abrupt departure cancels, `close_notify` half-close is still answered) — took it to 536, and
track 86's four — three `aether-websocket` unit tests for the going-away close frame and one
`http_e2e` wire test that reads `1001` off a live socket at shutdown, alongside the one it rewrote —
took it to 540. The
2026-10-23
version of this table read 474 and the `2026-10-21` one pre-dated the WebSocket behaviour tests. The
performance numbers above it remain the superseded 2026-10-18 snapshot; only this table is kept
current): - `framework/docs/BASELINE_MEASUREMENTS.md:90`

| Crate / target | Tests | - `framework/docs/BASELINE_MEASUREMENTS.md:128`

|---|---| - `framework/docs/BASELINE_MEASUREMENTS.md:129`

| `aether-http` (lib) | 117 (+1 ignored) — track 105's five request-target tests, track 110's `test_content_length_surplus_is_left_for_the_next_request`, the four `parser.rs` cases track 116 added for a field-line ceiling and an unhonourable `Expect`, the form-decoder case track 127 added for a browser-encoded key, track 130's adjacent-delimiter refusal case, track 142's declared-length ceiling case, and track 153's four `response.rs` constructor tests (no stored `Content-Length` on the body constructors, HEAD keeps the derived one, an attached stream is not framed by the replaced body's length, a length-declaring stream keeps its own) | - `framework/docs/BASELINE_MEASUREMENTS.md:130`

| `aether-middleware` (lib) | 94 — 76 before track 123's fifteen content-negotiation and CORS-cache tests, plus track 131's two compressed-metadata unit tests, plus track 154's compressed-body length test | - `framework/docs/BASELINE_MEASUREMENTS.md:131`

| `aether` (lib) | 112 — recounted from the files: `tls.rs` 26, `app.rs` 31, `extensions.rs` 17, `request_body.rs` 5, `transport.rs` 6 (three added by track 205: a TLS `close_notify` that pends when the peer stops reading, the bound that gives up on it, and the alert arriving when the peer is reading), `static_dir.rs` 8, `auth.rs` 1, `http2.rs` 17 (6 of them the request-head translation, two added by track 105 for which host an h2 request resolves to, two added by track 134 for the header-budget clamp), six in `app.rs` added by track 151 for the interned field-name table and the request-id capacity, one in `serve.rs` added by track 155 for the path copy that only the access log needs, one in `app.rs` added by track 158 for a head past the store's inline field capacity, and two in `app.rs` added by track 159 (a middleware-free sync route keeps its registered closure, and that closure answers on the dispatch future's first poll rather than when the future is built) | - `framework/docs/BASELINE_MEASUREMENTS.md:132`

| `aether-websocket` (lib) | 36 — track 205's `a_peer_that_takes_no_bytes_cannot_hold_the_going_away_close_open` bounds the FIN the going-away close writes | - `framework/docs/BASELINE_MEASUREMENTS.md:133`

| `aether-router` (lib) | 30 — all 30 live in `trie.rs`, including track 105's `for_each_route` test and track 108's four `route_listing` tests | - `framework/docs/BASELINE_MEASUREMENTS.md:134`

| `aether-tests` (lib) | 12 | - `framework/docs/BASELINE_MEASUREMENTS.md:135`

| `aether-scheduler` (lib) | 11 | - `framework/docs/BASELINE_MEASUREMENTS.md:136`

| `aether-core` (lib) | 20 — the twelve track 118 added: eight in `error.rs` and four in `diagnostic.rs` | - `framework/docs/BASELINE_MEASUREMENTS.md:137`

| `aether-security` (lib) | 67 — 42 before track 114 plus its fifteen signed-cookie unit tests, plus track 132's three empty-secret pins, plus track 136's six desync-audit unit tests, plus track 137's padded-signature pin | - `framework/docs/BASELINE_MEASUREMENTS.md:138`

| `aether-dependency` (lib) | 4 | - `framework/docs/BASELINE_MEASUREMENTS.md:139`

| `aether-openapi` (lib) | 7 — `the_document_uses_the_specs_field_names` plus track 108's six derivation tests | - `framework/docs/BASELINE_MEASUREMENTS.md:140`

| `aether-fuzz` (lib) | 8 — track 207's four tests for the multipart branch the campaign gained | - `framework/docs/BASELINE_MEASUREMENTS.md:141`

| doc tests | 21 over 15 doc runs (`aether` 17, `aether-security` 4) — track 111 took the 16 runs to 14, track 114 took 16 tests to 19, track 143 took 19 to 21: a `no_run` example on `tls_from_files` and the `compile_fail` pin that `RequestContext` has no `headers` field, while the crate's `compile_fail` example runs as a second doctest binary and took its runs from 14 to 15 | - `framework/docs/BASELINE_MEASUREMENTS.md:142`

| integration (`framework/tests/tests` + `framework/scheduler/tests` + crate `tests/`): `http_e2e` 109, `http2_e2e` 90, `nested_routers` 14, `engine` 21, `extractors` 21, `scheduling` 24, `user_middleware` 13, `test_client` 12, `tls_e2e` 15, `streaming` 13, `sim` 9, `handler_exec_semantics` 9, `csrf` 10, `streaming_request` 13, `pump_head_of_line` 8, `extensions_e2e` 8, `openapi_derivation` 8, `http_conformance` 7, `response_exit` 6, `memory_reprice` 4, `facade_wiring` 4, `router_properties` 5, `parser_properties` 4, `bearer_auth` 3, `connection` 4, `secret_rendering` 2, `stress` 2, `policy_extension` 2, `error_reporting` 1, `signed_cookies` 11 | 452 across 30 targets | - `framework/docs/BASELINE_MEASUREMENTS.md:143`

| `aether-runtime`, `aether-validation` | 0 lib tests — the runtime crate's four tests are the `connection` integration target counted above; the two rows this table carried for `aether-serialization` and `aether-observability` left with the crates track 111 deleted | - `framework/docs/BASELINE_MEASUREMENTS.md:144`

| **total** | **991 passed / 0 failed / 1 ignored** (518 unit + 452 integration + 21 doc) | - `framework/docs/BASELINE_MEASUREMENTS.md:145`

**Analysis**: - `framework/docs/BASELINE_MEASUREMENTS.md:147`

- Test coverage is partial: the crates that the framework actually runs on are covered, while
  `aether-validation` still has 0 tests and `aether-runtime` has none in its library — its four
  tests are the `connection` integration target (see the table above). `aether-openapi` left that list on 2026-10-31, when track 108 gave it the seven unit tests the table above counts - `framework/docs/BASELINE_MEASUREMENTS.md:148`

- Critical security tests exist (smuggling, path traversal) - `framework/docs/BASELINE_MEASUREMENTS.md:151`

- Need to add integration tests for full request lifecycle - `framework/docs/BASELINE_MEASUREMENTS.md:152`

### Aether vs Actix quick re-check (2026-10-20, same-session A/B, one solid cell + one open) - `framework/docs/BASELINE_MEASUREMENTS.md:156`

- Noise floor (aether ×5 @ 8 conns): **23.4%** — a burst on the laptop during the check. - `framework/docs/BASELINE_MEASUREMENTS.md:165`

- 8 conns: Aether 16 618 (16 476–16 649) vs Actix 16 804 (16 452–17 261) → delta 1.1%, both
  ranges tight and overlapping → **parity, resolvable and confirmed** for this cell. - `framework/docs/BASELINE_MEASUREMENTS.md:166`

- 64 conns: Aether 16 782 (12 594–16 905, one low outlier) vs Actix 15 226 (14 100–16 560)
  → Aether median +10.2%, but the ranges overlap and Aether's spread carries an outlier, so
  this cell is **suggestive, not claimed**. A quiet rerun is needed before anyone cites it. - `framework/docs/BASELINE_MEASUREMENTS.md:168`

Only the 8-conns parity is asserted; the 64-conns delta stays unclaimed by design. Consistent
with the standing conclusion (≈ parity); it does not reopen PROB-0004. - `framework/docs/BASELINE_MEASUREMENTS.md:172`

### Rate-limiter toggle A/B (2026-10-20, inconclusive — recorded so it is not re-run blindly) - `framework/docs/BASELINE_MEASUREMENTS.md:177`

Question: what does the newly wired `AetherApp::enable_rate_limit` decision path cost per
request? Harness: `aether-bench-compare/rl_toggle_ab.py`, release-vs-release, same plaintext
route, compiled `rlbench` client, `GET /plaintext`, per_conn=4000, 3 reps per arm with the
arm order rotated, one server process per run, fresh allocator-counter state per run. The
limiter arm used a burst no client could exhaust, so the run prices the per-request decision
(peer lookup + lock + bucket advance), not 429 retry behaviour. - `framework/docs/BASELINE_MEASUREMENTS.md:179`

- Noise floor (same arm ×5 @ 8 conns): **9.4%** rps spread. - `framework/docs/BASELINE_MEASUREMENTS.md:186`

- 8 conns: off 17 247 rps (16 241–17 772) vs on 16 399 (14 638–17 815) → +4.9%, ranges overlap. - `framework/docs/BASELINE_MEASUREMENTS.md:187`

- 64 conns: off 15 768 (12 421–17 188) vs on 16 622 (13 572–16 637) → −5.4% (sign flipped). - `framework/docs/BASELINE_MEASUREMENTS.md:188`

- allocs/req: 28–38 on both arms; failures 0 on both arms in every cell. - `framework/docs/BASELINE_MEASUREMENTS.md:189`

The ±5% deltas sit inside the 9.4% noise floor and flip sign between cells, so no cost number
is claimed. The only solid facts: the enabled path serves correctly under load (0 failures,
0 refused — burst was never tripped) and adds no visible allocation change. A real number
needs a quieter machine or far longer runs; per the perf protocol this measurement is closed
as inconclusive rather than repeated. - `framework/docs/BASELINE_MEASUREMENTS.md:191`

### Workspace Dependencies - `framework/docs/BASELINE_MEASUREMENTS.md:201`

- smallvec = "1.13" - `framework/docs/BASELINE_MEASUREMENTS.md:202`

- bitflags = "2.5" - `framework/docs/BASELINE_MEASUREMENTS.md:203`

- bytes = "1.6" - `framework/docs/BASELINE_MEASUREMENTS.md:204`

- httparse = "1.9" - `framework/docs/BASELINE_MEASUREMENTS.md:205`

- serde = { version = "1.0", features = ["derive"] } - `framework/docs/BASELINE_MEASUREMENTS.md:206`

- sonic-rs = "0.3" - `framework/docs/BASELINE_MEASUREMENTS.md:207`

- tokio = { version = "1.38", features = ["full"] } - `framework/docs/BASELINE_MEASUREMENTS.md:208`

- tracing = "0.1" - `framework/docs/BASELINE_MEASUREMENTS.md:209`

- ring = "0.17" - `framework/docs/BASELINE_MEASUREMENTS.md:210`

- flate2 = "1.0" - `framework/docs/BASELINE_MEASUREMENTS.md:211`

- brotli = "6.0" - `framework/docs/BASELINE_MEASUREMENTS.md:212`

- criterion = "0.5" - `framework/docs/BASELINE_MEASUREMENTS.md:213`

**Analysis**: - `framework/docs/BASELINE_MEASUREMENTS.md:215`

- Dependencies are reasonable and well-maintained - `framework/docs/BASELINE_MEASUREMENTS.md:216`

- sonic-rs (fast JSON) is included but not used in code - `framework/docs/BASELINE_MEASUREMENTS.md:217`

- flate2 and brotli are included but compression not implemented - `framework/docs/BASELINE_MEASUREMENTS.md:218`

- ring is used for cryptographic operations (JWT) - `framework/docs/BASELINE_MEASUREMENTS.md:219`

- tokio with "full" features may be overweight - `framework/docs/BASELINE_MEASUREMENTS.md:220`

### Per-Connection Memory - `framework/docs/BASELINE_MEASUREMENTS.md:226`

- **Connection buffer**: 8 KB (temp_buf) + variable (conn_buf) - `framework/docs/BASELINE_MEASUREMENTS.md:227`

- **Write buffer**: 4 KB (write_buf) - `framework/docs/BASELINE_MEASUREMENTS.md:228`

- **Request arena**: 4 KB (default capacity) - `framework/docs/BASELINE_MEASUREMENTS.md:229`

- **Router/Handler state**: Shared Arc (negligible per connection) - `framework/docs/BASELINE_MEASUREMENTS.md:230`

- **Total per connection**: ~16-20 KB (without body) - `framework/docs/BASELINE_MEASUREMENTS.md:231`

### With 10,000 connections (max_connections limit) - `framework/docs/BASELINE_MEASUREMENTS.md:233`

- **Estimated**: 160-200 MB - `framework/docs/BASELINE_MEASUREMENTS.md:234`

- **Analysis**: Reasonable for high-concurrency web server - `framework/docs/BASELINE_MEASUREMENTS.md:235`

### Basic API Example - `framework/docs/BASELINE_MEASUREMENTS.md:241`

- **Measured**: Not yet measured (needs manual timing) - `framework/docs/BASELINE_MEASUREMENTS.md:242`

- **Estimated**: < 100ms (typical for tokio apps) - `framework/docs/BASELINE_MEASUREMENTS.md:243`

### Implemented Protections - `framework/docs/BASELINE_MEASUREMENTS.md:249`

1. ✅ Request smuggling protection (CL.TE, TE.CL, dual CL) - `framework/docs/BASELINE_MEASUREMENTS.md:250`

2. ✅ Path traversal protection (safe_resolve_path) - `framework/docs/BASELINE_MEASUREMENTS.md:251`

3. ✅ Header size limits (max_header_bytes) - `framework/docs/BASELINE_MEASUREMENTS.md:252`

4. ✅ Body size limits (max_body_bytes) - `framework/docs/BASELINE_MEASUREMENTS.md:253`

5. ✅ Slowloris protection (read_timeout) - `framework/docs/BASELINE_MEASUREMENTS.md:254`

6. ✅ Constant-time comparison (JWT signature verification) - `framework/docs/BASELINE_MEASUREMENTS.md:255`

### Missing Protections - `framework/docs/BASELINE_MEASUREMENTS.md:257`

1. ❌ No Content-Security-Policy header - `framework/docs/BASELINE_MEASUREMENTS.md:258`

2. ❌ No CSRF token generation/validation - `framework/docs/BASELINE_MEASUREMENTS.md:259`

3. ❌ No rate limiting - `framework/docs/BASELINE_MEASUREMENTS.md:260`

4. ❌ No IP-based blocking - `framework/docs/BASELINE_MEASUREMENTS.md:261`

5. ❌ No request size validation beyond header/body limits - `framework/docs/BASELINE_MEASUREMENTS.md:262`

### High Priority - `framework/docs/BASELINE_MEASUREMENTS.md:268`

1. **405 responses missing Allow header** - Returns 405 but doesn't generate Allow header from allowed_methods bitmask - `framework/docs/BASELINE_MEASUREMENTS.md:269`

2. **No graceful shutdown** - No signal handling for SIGTERM/SIGINT - `framework/docs/BASELINE_MEASUREMENTS.md:270`

3. **No request timeout** - Handlers can hang indefinitely - `framework/docs/BASELINE_MEASUREMENTS.md:271`

4. **No panic recovery** - Panics in handlers will crash the task - `framework/docs/BASELINE_MEASUREMENTS.md:272`

### Medium Priority - `framework/docs/BASELINE_MEASUREMENTS.md:274`

1. **HTTP/2 not supported** - No hyper/h2 integration - `framework/docs/BASELINE_MEASUREMENTS.md:275`

2. **Compression not implemented** - Dependencies exist but unused - `framework/docs/BASELINE_MEASUREMENTS.md:276`

3. **No per-route middleware** - Cannot add middleware to specific routes - `framework/docs/BASELINE_MEASUREMENTS.md:277`

4. **No nested routers** - No Router::nest equivalent - `framework/docs/BASELINE_MEASUREMENTS.md:278`

5. **No custom middleware API** - No trait for user-defined middleware - `framework/docs/BASELINE_MEASUREMENTS.md:279`

### Low Priority - `framework/docs/BASELINE_MEASUREMENTS.md:281`

1. **Limited testing utilities** - No test request builder or client - `framework/docs/BASELINE_MEASUREMENTS.md:282`

2. **No typed extractors** - Manual extraction instead of trait-based - `framework/docs/BASELINE_MEASUREMENTS.md:283`

3. **No multipart form data** - No file upload support - `framework/docs/BASELINE_MEASUREMENTS.md:284`

4. **Partial WebSocket support** - Frame parser exists but no handshake - `framework/docs/BASELINE_MEASUREMENTS.md:285`

### Missing Optimizations - `framework/docs/BASELINE_MEASUREMENTS.md:291`

1. No connection pooling for database connections - `framework/docs/BASELINE_MEASUREMENTS.md:292`

2. No response streaming (chunked transfer encoding) - `framework/docs/BASELINE_MEASUREMENTS.md:293`

3. No compression middleware (gzip/brotli) - `framework/docs/BASELINE_MEASUREMENTS.md:294`

4. No connection reuse metrics - `framework/docs/BASELINE_MEASUREMENTS.md:295`

5. No backpressure handling for slow clients - `framework/docs/BASELINE_MEASUREMENTS.md:296`

### Potential Optimizations - `framework/docs/BASELINE_MEASUREMENTS.md:298`

1. sonic-rs not used (could replace serde_json for JSON) - `framework/docs/BASELINE_MEASUREMENTS.md:299`

2. Buffer reuse could be improved - `framework/docs/BASELINE_MEASUREMENTS.md:300`

3. Arena allocation not fully utilized in request path - `framework/docs/BASELINE_MEASUREMENTS.md:301`

4. No SIMD for header parsing - `framework/docs/BASELINE_MEASUREMENTS.md:302`

### Missing Features - `framework/docs/BASELINE_MEASUREMENTS.md:308`

1. No handler macros (#[handler], #[route]) - `framework/docs/BASELINE_MEASUREMENTS.md:309`

2. No auto OpenAPI generation from routes - `framework/docs/BASELINE_MEASUREMENTS.md:310`

3. No hot reloading for development - `framework/docs/BASELINE_MEASUREMENTS.md:311`

4. No request/response type validation at compile time - `framework/docs/BASELINE_MEASUREMENTS.md:312`

5. No built-in testing client or request builder - `framework/docs/BASELINE_MEASUREMENTS.md:313`

### Strengths - `framework/docs/BASELINE_MEASUREMENTS.md:319`

- ✅ Excellent router performance (sub-microsecond) - `framework/docs/BASELINE_MEASUREMENTS.md:320`

- ✅ Reasonable binary sizes (379-442 KB) - `framework/docs/BASELINE_MEASUREMENTS.md:321`

- ✅ Strong security foundation (smuggling, traversal protection) - `framework/docs/BASELINE_MEASUREMENTS.md:322`

- ✅ Clean architecture with good separation - `framework/docs/BASELINE_MEASUREMENTS.md:323`

- ✅ Rich error diagnostics - `framework/docs/BASELINE_MEASUREMENTS.md:324`

- ✅ Fuzzing support included - `framework/docs/BASELINE_MEASUREMENTS.md:325`

### Weaknesses - `framework/docs/BASELINE_MEASUREMENTS.md:327`

- ❌ Missing HTTP/2 support (critical for modern web) - `framework/docs/BASELINE_MEASUREMENTS.md:328`

- ❌ No graceful shutdown (production issue) - `framework/docs/BASELINE_MEASUREMENTS.md:329`

- ❌ Limited middleware system - `framework/docs/BASELINE_MEASUREMENTS.md:330`

- ❌ No compression (performance issue) - `framework/docs/BASELINE_MEASUREMENTS.md:331`

- ❌ Partial test coverage (~50%) - `framework/docs/BASELINE_MEASUREMENTS.md:332`

- ❌ Missing Allow header in 405 responses (correctness issue) - `framework/docs/BASELINE_MEASUREMENTS.md:333`

### Priorities - `framework/docs/BASELINE_MEASUREMENTS.md:335`

1. **Fix correctness**: Add Allow header to 405 responses - `framework/docs/BASELINE_MEASUREMENTS.md:336`

2. **Add production features**: Graceful shutdown, request timeout - `framework/docs/BASELINE_MEASUREMENTS.md:337`

3. **Add HTTP/2**: Integrate hyper/h2 - `framework/docs/BASELINE_MEASUREMENTS.md:338`

4. **Implement compression**: Use flate2/brotli dependencies - `framework/docs/BASELINE_MEASUREMENTS.md:339`

5. **Improve middleware**: Add custom middleware API and per-route support - `framework/docs/BASELINE_MEASUREMENTS.md:340`

6. **Increase test coverage**: Add tests for all crates - `framework/docs/BASELINE_MEASUREMENTS.md:341`

7. **Add testing utilities**: Request builder and test client - `framework/docs/BASELINE_MEASUREMENTS.md:342`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Aether Baseline Measurements | 2 | 3 |
| Environment | 8 | 4 |
| Build Time | 16 | 0 |
| Clean Release Build | 18 | 3 |
| Benchmark Build | 23 | 3 |
| Binary Size | 30 | 0 |
| Release Binaries | 32 | 7 |
| Performance Benchmarks (Router) | 44 | 0 |
| Static Route Lookup | 46 | 4 |
| Two-Parameter Route Lookup | 52 | 9 |
| Test Suite Results | 66 | 0 |
| Unit Tests | 68 | 6 |
| Test Breakdown | 78 | 70 |
| Aether vs Actix quick re-check (2026-10-20, same-session A/B, one solid cell + one open) | 156 | 8 |
| Rate-limiter toggle A/B (2026-10-20, inconclusive — recorded so it is not re-run blindly) | 177 | 15 |
| Dependencies | 199 | 0 |
| Workspace Dependencies | 201 | 18 |
| Memory Footprint (Estimated) | 224 | 0 |
| Per-Connection Memory | 226 | 5 |
| With 10,000 connections (max_connections limit) | 233 | 2 |
| Startup Time | 239 | 0 |
| Basic API Example | 241 | 2 |
| Security Audit Findings | 247 | 0 |
| Implemented Protections | 249 | 6 |
| Missing Protections | 257 | 5 |
| Correctness Issues Found | 266 | 0 |
| High Priority | 268 | 4 |
| Medium Priority | 274 | 5 |
| Low Priority | 281 | 4 |
| Performance Gaps | 289 | 0 |
| Missing Optimizations | 291 | 5 |
| Potential Optimizations | 298 | 4 |
| Developer Experience Gaps | 306 | 0 |
| Missing Features | 308 | 5 |
| Summary | 317 | 0 |
| Strengths | 319 | 6 |
| Weaknesses | 327 | 6 |
| Priorities | 335 | 7 |

per-file cap: 577 quoted decision lines

