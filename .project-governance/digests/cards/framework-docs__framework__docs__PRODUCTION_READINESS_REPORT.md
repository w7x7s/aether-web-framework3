# Aether Production-Readiness Report

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/PRODUCTION_READINESS_REPORT.md`
- role: framework-docs / kind: markdown / status: dated
- size: 190.4 KiB, 1958 line(s), sha256 `67d23c3d0d24`
- modified: 2026-12-19

## Gist (first paragraph of the read window, verbatim)

- This section is dated separately because the body of this report is the 2026-10-18 record and is not edited. It covers the protocol stage delivered after that date: HTTP/2 over TLS by ALPN and over cleartext by prior-knowledge opt-in, and the focused pre-commit review the owner asked for. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1276`

## Headings (newest 8 of a chronology)

- ## 11. Addendum — the HTTP/2 verification round, 2026-10-21
- ## 12. Addendum — request-scoped extensions, 2026-10-21
- ## 13. Addendum — WebSocket upgrade requests inside the middleware chain (PROB-0017), 2026-10-21
- ## 14. Addendum — the four behaviour tests this audit opened, 2026-10-22
- ## 15. Addendum — the hand-built `101` is refused: the protocol-correctness fix, 2026-10-22
- ## 16. Addendum — extension payloads priced, and the owner-backed residue (PROB-0016, PROB-0027), 2026-10-26
- ## 17. Addendum — the body limit is enforced twice, on two quantities, and only one of them was named (PROB-0028), 2026-10-26
- ## 18. Addendum — a memory-release test that measured the harness instead of the server (PROB-0033), 2026-10-27

## Key lines (verbatim)

- [number] **The defect found, and why the suite had not found it.** `h2` credits the peer for received bytes only when the application releases the capacity; `RecvStream::drop` clears the buffer and credits nothing. `framework/aether/src/http2.rs::read_body` consumed the request body and released nothing, so any upload larger than one receive window (64 KiB by default) could not be served: the server read one window, then waited for bytes the client was no longer permitted to send, and answered 408 at `request_timeout`. Downloads were unaffected, which is why a 5 MiB flow-controlled response had already been measured as intact and nothing looked wrong. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1280`
- [decision] The fix is the release call itself. The regression evidence is `a_body_larger_than_the_receive_window_arrives_whole` (256 KiB in, echoed byte-for-byte) and `a_body_over_the_limit_is_413_when_the_limit_is_crossed_mid_stream` (256 KiB against a 128 KiB budget, refused at the crossing and the connection then serving the next request). The pre-existing 413 test used a 16-byte limit and a 64-byte body — the limit is crossed inside the first window, so that path never needed a credit. Stated as a rule for the next round: a body test that stays inside one receive window does not test flow control at all. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1288`
- [decision] The same blind spot existed in this suite's own harness: `read_body` in `tests/http2_e2e.rs` never released capacity for **response** bodies either, so the new 256 KiB test failed with `UnexpectedEof` after 60 s and looked like a server bug. It was the client. The rule is symmetric, and the harness now obeys it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1302`
- [verdict] Every row was re-run **2026-10-23 on the current tree** — the one that carries the WebSocket-middleware change, the `101` refusal, the capacity-based connection pricing and the two WebSocket idle-deadline tests — against `cargo build --release -p aether-tests --example h2_interop_server` (exit 0, 3,958,784-byte artifact, `Finished release in 1m 51s`). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1324`
- [verdict] **Re-run 2026-10-25, from the repository: the reproducibility qualifier is closed.** It had two halves. The first fell on 2026-10-23. The second was that the clients were scratch files, so a reviewer could read the commands but not run them. Register item B8 allowed either answer — commit the files or keep only the commands — and the files are now committed beside the server they drive: `framework/tests/examples/node_h2_interop.cjs` and `framework/tests/examples/h2_handframed_cap.py`. Every row above was re-run from those paths against a fresh release build (`Finished release profile in 3m 16s`, 3,979,776-byte artifact) on the tree that also carries §15's core-level `101` refusal, **twice each**: Node **24/24 both times**, exit 0; the hand-framed probe **PASS both times** with 100 × `200`, 10 × `RST_STREAM(7)`, 0 GOAWAY and a post-storm `200 pong`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1329`
- [number] `node_h2_interop.cjs` (282 lines, Node builtins only — `http2`, `tls`, `net`, `child_process`) spawns the three listeners itself on ports 18943/18944/18945 and asserts: ALPN `h2`; `SETTINGS` **read off the wire by decoding the frame** (`MAX_CONCURRENT_STREAMS`=100 at id `0x3`, `MAX_HEADER_LIST_SIZE`=8192 at id `0x6`); `/ping` 200; the WS route 400 over TLS *and* over cleartext; 1 MiB upload echoed whole; 5 MiB download byte-exact; 50 concurrent streams; 60×200-byte headers → 431 and 120 header lines → 431 with the connection still serving; 2,146,304 B → 413 with the connection still serving; `RST_STREAM` mid-handler; 110 streams through Node's cap-aware client; the three cleartext-on-`strict` refusals; TLS with no ALPN and with `http/1.1` only; and an `Upgrade: h2c` request. `h2_handframed_cap.py` (151 lines, `hyperframe` 5.2 + `hpack` 3.0) is the one check a library client cannot make: it ignores the advertised cap and puts 110 `HEADERS` frames on the wire at once, then decodes the server's frames. The cap check is the one that needs `0x7` `REFUSED_STREAM` read from a `RST_STREAM` frame rather than inferred from a client callback. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1361`
- [number] **A cap-aware client cannot reproduce the cap row.** 110 streams through Node came back 110/110 answered with zero refusals, because Node queues the overflow against the advertised 100 — the only evidence such a run gives is the two-wave wall clock (651 ms for 110 × 300 ms handlers on 2026-10-23, 759 ms on 2026-10-25). The refusal itself needs a client that ignores `SETTINGS`, which is why the hand-framed script exists. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1380`
- [decision] **What is still not verified, stated plainly.** Linux and macOS have never run this suite (`PROB-0012` stays open). `max_concurrent_streams` and `max_headers_count` were advertised and enforced but not settable; as of 2026-10-22 they are `AetherConfig` fields and environment variables, and both bounds are now pinned at a configured value as well as at the default (`PROB-0014` closed). Receive window sizes are left at `h2`'s 64 KiB defaults: no measurement justifies changing them, so they were not changed. Server push and the `Upgrade: h2c` exchange remain deliberate non-goals. No performance claim is made in this addendum — the flow-control fix changes what is servable, not a measured throughput number, and no before/after benchmark was run for it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1409`
- [number] **What was built.** `framework/aether/src/extensions.rs`: a `TypeId`-keyed map, boxed on first insert so an unused request allocates nothing, holding non-`Clone` `Send + Sync + 'static` values, reachable through `RequestContext::{extensions, extensions_mut, extension, insert_extension}` and as the `Extension<T>` handler argument. It rides `RequestParts` into `RequestContext`, so both frontends populate it the same way — `http2.rs` and the HTTP/1.1 path each construct one `RequestContext`, and extraction happens inside the shared core, which is why no separate HTTP/2 extractor test was needed (the HTTP/2 tests below do exercise the map on that frontend). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1429`
- [decision] 8 unit tests in `extensions.rs` — type-keying, overwrite returns the previous value, `remove` hands over ownership, `get_mut` writes through, `Debug` prints a count and never a value, and the fresh map is asserted to have *not allocated*. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1438`

## Decision coverage (verbatim)

### Aether Production-Readiness Report - `framework/docs/PRODUCTION_READINESS_REPORT.md:1`

**Report date:** 2026-10-18
**Last revised:** 2026-10-30 (track 105)
**Workspace:** `aether-web-framework/framework`
**Toolchain:** rustc 1.98.1 (48a229cea 2026-09-01), cargo 1.98.1, edition 2024 - `framework/docs/PRODUCTION_READINESS_REPORT.md:3`

> **This file holds a dated record and statements that are maintained, and it now says which is
> which.** §1, §4, §6, §7 and §10 describe the 2026-10-18 tree; §2 is its 2026-10-18 summary
> with the dated re-measurements appended to it; §3, §5, §8 and §9 are kept current; §11–§18
> are dated addenda describing the tree of their own date. A coordinate inside a
> dated section is written as "line N of <file>", optionally anchored to a commit, and is not
> re-checked; a coordinate in §3/§5/§8/§9 names the code as it is now and is pinned in
> `cite_check.py`, so moving that code fails the gate. The row-by-row authority for status remains
> [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md), which is where track 103's
> *Secret management* refusal is recorded.
>
> Until track 104 this file carried a `cite-check: snapshot` marker. The marker said the text was
> the unedited 2026-10-18 record; twelve commits after it (tracks 94 through 103) had edited the
> file, §3, §5, §8 and §9 among them, so it exempted live claims from the only check that
> would have caught a stale one — and all five live coordinates it hid had drifted. The
> register's B22 keeps that finding. - `framework/docs/PRODUCTION_READINESS_REPORT.md:8`

This report records what was actually changed, tested, and measured. Where a claim could not
be verified in this environment it is marked as such. - `framework/docs/PRODUCTION_READINESS_REPORT.md:24`

### 1. Environment - `framework/docs/PRODUCTION_READINESS_REPORT.md:29`

The machine is a laptop, not a bare-metal benchmark host. Absolute throughput numbers are not
comparable with published framework benchmarks. - `framework/docs/PRODUCTION_READINESS_REPORT.md:40`

### 2. Executive summary - `framework/docs/PRODUCTION_READINESS_REPORT.md:45`

> **Re-measured 2026-10-20:** `cargo test --workspace` now passes **395 tests, 0 failures,
> 1 ignored**, and `cargo build --workspace --release` finishes with no warnings. **Re-measured
> again 2026-10-21 after the HTTP/2 stage: 426 passed, 0 failed, 1 ignored**, and once more the same
> day after request-scoped extensions landed: **445 passed, 0 failed, 1 ignored**; after §13
> (WebSocket upgrade requests inside the middleware chain, plus its review remediation):
> 452; after the handoff-edge round that settled forked chains, abandoned chains and the two
> header stores (same day): 455; after the four behaviour tests this audit opened (§14,
> 2026-10-22): 458; and after the `101` protocol-correctness fix that one of those tests led to
> (§15, same day): 459; and after PROB-0014 closed — the two HTTP/2 configuration wire tests plus one
> derivation unit test: **462 passed, 0 failed, 1 ignored**; after PROB-0008 closed — the
> capacity-based connection memory charge, three `app.rs` unit tests plus one `scheduling.rs` wire
> test (2026-10-23): 466; and after the two `aether-websocket` tests for the documented idle
> deadline, added later the same day: 468; and after the response-side write-block charge, the
> HTTP/2 block price and the handler-error body fix — three `app.rs` unit tests, one `scheduling`,
> one `http2_e2e` and one `http_e2e` wire test: **474 passed, 0 failed, 1 ignored**
> (271 unit + 198 integration across 15 targets + 5 doc tests; `http_e2e.rs` 46 raw-socket tests,
> `http2_e2e.rs` 30, `tls_e2e.rs` 9, `extensions_e2e.rs` 6, `scheduling.rs` 16). The counts in
> the bullets below are the 2026-10-18 snapshot and are deliberately left as written; §3 and §5
> carry the earlier state and §11 carries this one. - `framework/docs/PRODUCTION_READINESS_REPORT.md:47`

- **Correctness/security work is verified.** `cargo test --workspace` passes **182 tests, 0
  failures**, including **13 checked-in raw-socket end-to-end tests** in
  `framework/tests/tests/http_e2e.rs` (routing, pipelining, chunked bodies, duplicate headers,
  multipart, static ranges, CORS, limits, panic isolation, total deadline, graceful shutdown,
  and WebSocket upgrade/echo/close). An earlier external probe passed **86/86** checks against
  a release build, including smuggling attempts, oversized/malformed requests, and slow-client
  timeout. - `framework/docs/PRODUCTION_READINESS_REPORT.md:67`

- **Newly completed capabilities in this round:** RFC 7578 multipart parsing, RFC 9110
  `Range`/`If-Range` static-file serving, duplicate request-header preservation, testable
  server lifecycle with programmatic shutdown + SIGTERM, and full RFC 6455 WebSocket support
  (handshake validation, bounded connection driver, `app.ws` integration). - `framework/docs/PRODUCTION_READINESS_REPORT.md:74`

- **Aether speaks HTTP/1.1 and HTTP/2, over plaintext and over TLS, on one listener.** HTTP/3 is
  not implemented and is not claimed. TLS is terminated in-process by `aether::tls`; ALPN then picks
  HTTP/2 (`h2`) or HTTP/1.1 inside TLS, and a cleartext connection is HTTP/1.1 unless it opens with
  the HTTP/2 preface on a listener that called `AetherApp::enable_h2c`. This bullet said "HTTP/2 …
  not implemented" in the 2026-10-18 body; it was corrected on 2026-10-21 after the protocol stage
  landed — **§11 is the record of that stage**, and the matrix row at
  the matrix's HTTP/2 row is the current statement of what the server speaks. - `framework/docs/PRODUCTION_READINESS_REPORT.md:96`

### 3. Feature completeness - `framework/docs/PRODUCTION_READINESS_REPORT.md:106`

Full row-by-row matrix: [FEATURE_COMPLETENESS_MATRIX.md](FEATURE_COMPLETENESS_MATRIX.md). - `framework/docs/PRODUCTION_READINESS_REPORT.md:108`

Status counts (136 audited rows, recounted mechanically on 2026-11-04 by the command below; track 108 moved exactly one row — *OpenAPI generation* — from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`, the document being derived from the registered routes now rather than built by hand; track 120 moved *Bounded response memory* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`, its evidence having described the priced answer since track 74 while the status cell was never moved; track 107 moved *Nested routers / independent sub-apps* out of `NOT_IMPLEMENTED`; and the *Secret management* row still keeps `NOT_IMPLEMENTED` as a documented non-goal, track 103 having changed only its evidence cell): - `framework/docs/PRODUCTION_READINESS_REPORT.md:110`

| Status | Rows | - `framework/docs/PRODUCTION_READINESS_REPORT.md:112`

|---|---| - `framework/docs/PRODUCTION_READINESS_REPORT.md:113`

| VERIFIED_IMPLEMENTED | 123 | - `framework/docs/PRODUCTION_READINESS_REPORT.md:114`

### 4.1 HTTP framing and parser (`http/src/parser.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:173`

- Split head parsing from body framing (`RequestHead` internal type). `RequestView::parse`
  retains its public signature and semantics (Content-Length framing). - `framework/docs/PRODUCTION_READINESS_REPORT.md:175`

- Added public `parse_request`, which returns the request view, an optional owned chunked
  body, and the exact consumed byte count. - `framework/docs/PRODUCTION_READINESS_REPORT.md:177`

- 2026-10-20: the response status line now carries the version of the request it answers
  (`Response::write_http1_to_for_request_version`, wired at the main response site), so a
  HTTP/1.0 client no longer reads `HTTP/1.1` and assume persistence the server has already
  ruled out. Answering 1.0 with 1.1 was legal (RFC 9110 §9.6 — a server must not *exceed* the
  greatest version it supports), so this is an interoperability fix, not a legality one. The
  default `max_headers_count` moved 64 → 100 field lines (hyper's ceiling); `max_header_bytes`
  is the budget that actually bounds per-line work, and the old default rejected legitimate
  clients without buying anything. Interim/error responses written before the request version
  is known (`100 Continue`, 408, 431/413/417/400, the scheduler's 503) still claim `HTTP/1.1`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:195`

- 2026-11-04: `Expect` is now one reading shared by both frontends and both verdicts. The
  expectation is parsed as the RFC 9110 §10.1.1 extension list it is — comma-separated tokens
  spread over repeated field lines, optional whitespace trimmed, empty elements dropped, and any
  token the server cannot meet outweighing `100-continue` — and the refusal and the interim both
  come from that one reading, so a request cannot be refused for one reading of its list and
  answered with an interim for another. A head carrying an unmeetable token is refused
  (`AetherError::UnsupportedExpectation`) while the head is still all the server has seen: the
  HTTP/1 loop answers `417 (Expectation Failed)` with `Connection: close` before a body byte is
  read, and the HTTP/2 frontend takes the same verdict from the decoded header block before
  dispatch, streamed routes included. An HTTP/2 `100-continue` now earns a real informational
  `100` on its stream (RFC 9113 §8.2.3) — the first time this frontend called
  `send_informational`. What predates this change is the HTTP/1 interim itself and its
  per-request latch; what is new is that the latch is pinned, because with the latch removed
  every pre-existing HTTP/1 wire test still passed (measured: 88 of the target's 89) and only
  the piecewise-body test below failed.
  Pinned by `an_unsupported_expectation_is_refused_before_the_body_is_sent` on HTTP/1, by
  `an_unsupported_expectation_is_refused_over_http2_from_the_head`,
  `a_supported_expectation_earns_an_informational_response_over_http2` and
  `a_streamed_h2_route_answers_its_expectation_before_it_dispatches` on HTTP/2, by
  `a_streaming_route_sends_no_interim_for_a_request_that_arrived_whole` for the streamed
  no-interim rule, by `the_field_line_ceiling_outranks_the_expectation_over_http2` for the
  field-line ceiling outranking the expectation, and by the parser unit tests
  `test_unsupported_expectation_is_refused_from_the_head_ahead_of_the_body_budget`,
  `test_header_count_refusal_outranks_the_expectation_refusal` and
  `test_a_zero_header_budget_refuses_the_one_line_head_that_otherwise_parses`. The once-per-request
  latch half of the claim above is pinned only by the *pair*
  `a_body_that_arrives_in_pieces_earns_one_interim_not_one_per_piece` and
  `expect_100_continue_is_answered_before_the_body_arrives`; neither alone asserts the latch across a
  keep-alive pair, so no sentence may credit one of them with it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:204`

### 4.2 Server (`aether/src/app.rs`, new `aether/src/static_dir.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:234`

- Integrates `parse_request`; chunked bodies are delivered as owned `Bytes`, framed bodies are
  copied out of the reusable connection buffer before handler execution. - `framework/docs/PRODUCTION_READINESS_REPORT.md:236`

- Removed a per-request header-map clone (map is moved into `RequestContext`). - `framework/docs/PRODUCTION_READINESS_REPORT.md:238`

- Added a total receive deadline: each request receive phase is bounded by
  `max_request_time`; incomplete requests receive `408` and the connection closes. The 5 s
  per-read idle timeout remains. **Superseded 2026-10-27 (track 84):** the receive deadline is now
  its own setting, `max_receive_time` / `AETHER_MAX_RECEIVE_TIME_SECS`; `max_request_time` bounds
  handler execution only. **Narrowed again 2026-11-04:** the `408` this bullet promises holds
  while bytes keep arriving; **closed by track 117 (2026-11-04):** a request that stops arriving
  is also answered — the pending read is bounded by the shorter of the idle timeout and the
  receive budget's remainder, and expiry writes `408` + `Connection: close` (PROB-0034). An idle
  keep-alive socket has no request to answer and is still closed silently. - `framework/docs/PRODUCTION_READINESS_REPORT.md:240`

- Retained earlier fixes: HEAD→GET fallback with body suppression, CORS preflight only when no
  user OPTIONS route exists, preflight requires a routable requested method, percent-decoded
  path parameters, IPv6-aware config, JSON-escaped error bodies, graceful Ctrl+C drain with
  `JoinSet` and a 10 s deadline. - `framework/docs/PRODUCTION_READINESS_REPORT.md:260`

### 4.3 Router (`router/src/trie.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:271`

- Fixed 405 `Allow` generation: the method bitmask now accumulates across **all**
  path-matching branches (static, param, catch-all), not just the first. - `framework/docs/PRODUCTION_READINESS_REPORT.md:273`

- Retained duplicate-route detection (panic with diagnostic), catch-all full-path capture, and
  static > param > catch-all backtracking. 24 tests (re-counted 2026-10-26 from the
  `aether-router` lib `test result:` line). - `framework/docs/PRODUCTION_READINESS_REPORT.md:275`

- Fixed the shared-`Param`-level name collapse (PROB-0031, 2026-10-26): a radix dynamic level is
  shared by sibling routes, so `/users/{user}/edit` and `/users/{id}` both descend through one
  `Param` child, and `RouteNode::param_names` keyed the declared name by *method* alone — each
  handler therefore read the other route's capture key, because `reject_duplicate` compares
  method+path at the leaf and the two paths differ. The node now stores the matched route's
  ordered dynamic names where its handler lives and `RadixRouter::resolve_keys` restamps the
  borrowed capture keys at the two `Search::Found` sites; the placeholder pushed while descending
  is the node's own first name, which only the leaf can correct. - `framework/docs/PRODUCTION_READINESS_REPORT.md:278`

### 4.4 Static files (`http/src/static_files.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:287`

- Strong, syntactically valid ETag (`"len-hash"`); removed the invalid embedded `W/`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:289`

- `If-None-Match` supports lists, `*`, and weak comparison per RFC 9110 §13.1.2. - `framework/docs/PRODUCTION_READINESS_REPORT.md:290`

- Hardened `safe_resolve_path`: traversal, backslashes, drive letters, percent/backslash
  escapes; Windows alternate data streams (`:`), reserved device names (CON/PRN/AUX/NUL/
  COM1-9/LPT1-9), and trailing dots/spaces are rejected. - `framework/docs/PRODUCTION_READINESS_REPORT.md:291`

- Added negative and conditional-GET tests. - `framework/docs/PRODUCTION_READINESS_REPORT.md:294`

### 4.5 Panic isolation (`framework/Cargo.toml`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:296`

- Release profile changed from `panic = "abort"` to `"unwind"`, with a comment explaining why:
  a panicking handler must cost one response (500), not the whole process. Verified on the release
  probe: `/panic` returns 500 and the server keeps serving. Track 157 moved the mechanism from a
  spawned task's `JoinError` to a `catch_unwind` around the inline handler run; `unwind` is
  load-bearing either way. - `framework/docs/PRODUCTION_READINESS_REPORT.md:298`

### 4.6 WebSocket (`websocket/src/{lib,handshake,connection}.rs`, `aether/src/app.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:304`

- Strict frame validation: RSV bits must be zero; only defined opcodes; control frames must be
  FIN and ≤125 bytes; minimal length encodings enforced; checked length arithmetic. - `framework/docs/PRODUCTION_READINESS_REPORT.md:306`

- Added `ClientFrame`/`parse_client_frame` requiring the client mask and unmasking correctly.
  Public `WsFrameView` layout preserved. 8 parser tests. - `framework/docs/PRODUCTION_READINESS_REPORT.md:308`

- Added RFC 6455 opening handshake validation: GET only, `Upgrade: websocket` and
  `Connection: Upgrade` token matching (case-insensitive, comma lists), version 13 only, and a
  canonical base64 key that decodes to exactly 16 bytes. The accept value uses `ring`'s
  legacy SHA-1; the RFC sample vector is tested. - `framework/docs/PRODUCTION_READINESS_REPORT.md:310`

- Added a bounded connection driver: fragmentation assembly, interleaved control frames,
  automatic pong, close echo/status validation, UTF-8 validation, 16 MiB default message and
  frame caps, and header-first rejection of oversized frames before buffering their payloads. - `framework/docs/PRODUCTION_READINESS_REPORT.md:314`

### 4.7 JWT (`security/src/jwt.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:335`

- Signature check now uses `ring::hmac::verify` (constant time). - `framework/docs/PRODUCTION_READINESS_REPORT.md:337`

- Added `JwtValidationOptions` and `verify`: algorithm pinning (`HS256`), `exp`/`nbf`/`iat`
  with leeway and saturating arithmetic, exact `iss`, and `aud` as string or array. - `framework/docs/PRODUCTION_READINESS_REPORT.md:338`

- `decode_base64url` rejects impossible lengths, non-zero trailing bits, and the standard
  alphabet. Original `verify_signature` retained. 7 tests. - `framework/docs/PRODUCTION_READINESS_REPORT.md:340`

- Added `serde_json` to `aether-security` (already present in the workspace lockfile). - `framework/docs/PRODUCTION_READINESS_REPORT.md:342`

### 4.8 Diagnostics and docs - `framework/docs/PRODUCTION_READINESS_REPORT.md:344`

- Startup banner now states the real engine/allocator: Tokio work-stealing, system allocator,
  configured worker count (not applied). - `framework/docs/PRODUCTION_READINESS_REPORT.md:346`

- Crate docs state HTTP/1.1-only, body copies, and unused arena. - `framework/docs/PRODUCTION_READINESS_REPORT.md:348`

- Root README replaced (it was an unrelated AI Studio template); `framework/README.md` created
  (the manifest referenced a missing README). - `framework/docs/PRODUCTION_READINESS_REPORT.md:349`

- Feature matrix rewritten. Old reports/marketing docs now carry explicit
  SUPERSEDED/NOT-VERIFIED banners: `FINAL_REPORT.md`, `CONSOLIDATED_FINAL_REPORT.md`,
  `BENCHMARKS.md`, `BASELINE_MEASUREMENTS.md`, `ARCHITECTURE.md`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:351`

### 4.9 Multipart form data (`http/src/multipart.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:357`

- New RFC 7578 parser exposed as `RequestContext::multipart()`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:359`

- Parts borrow the request body (no file-content copy) and expose name, filename,
  content type, part headers, and bytes. - `framework/docs/PRODUCTION_READINESS_REPORT.md:360`

- Strict grammar: line-start delimiters, closing `--`, transport padding, preamble/epilogue,
  quoted-string parameter unescaping, folded/bare-LF header rejection, and `form-data`
  disposition validation. Filenames are metadata only and never touch the filesystem. - `framework/docs/PRODUCTION_READINESS_REPORT.md:362`

- Bounds: 1024 parts, 16 KiB of headers per part, 64 headers per part, 70-byte boundary (the
  RFC limit). 11 unit tests plus an end-to-end upload test. - `framework/docs/PRODUCTION_READINESS_REPORT.md:365`

### 4.10 Range requests (`http/src/static_files.rs`, `aether/src/static_dir.rs`) - `framework/docs/PRODUCTION_READINESS_REPORT.md:368`

- Added `parse_range_header`, strong-only `if_range_matches`, and
  `serve_static_with_range`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:370`

- Supports one byte range (closed, open-ended, and suffix forms), `206 Partial Content`,
  `416 Range Not Satisfiable` with `Content-Range: bytes */len`, and `Accept-Ranges: bytes`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:372`

- Malformed or multiple ranges are ignored (full 200 response); weak `If-Range` validators
  never match, so a changed representation is never sliced under a stale validator. - `framework/docs/PRODUCTION_READINESS_REPORT.md:374`

- A streamed file answer now plans its status and headers from metadata (`plan_file`), opens
  the payload only for a `200`/`206`, and reads it in 64 KiB chunks (`FileBody`); `HEAD`, `304` and
  `416` never read the file. The validator is weak (`W/"len-mtime"`) and published with
  `Last-Modified`, so `If-Range` matches the date and never the weak tag. 7 `static_files.rs`
  tests plus E2E checks for 206/304/416/If-Range and a live range resume. - `framework/docs/PRODUCTION_READINESS_REPORT.md:376`

### 4.11 Duplicate headers and checked-in end-to-end tests - `framework/docs/PRODUCTION_READINESS_REPORT.md:382`

- `RequestContext` keeps one private store: every field line of the request, keyed by the
  ASCII-lowercase field name and held in wire order. `header_values()` returns every line of
  a name, `header()` returns the first, and `headers()` enumerates one `(lowercase name,
  first line)` pair per field. No public map remains, so there is nothing a middleware can
  rewrite into a second view of the request. - `framework/docs/PRODUCTION_READINESS_REPORT.md:384`

- `Accept-Encoding` is negotiated across repeated field lines per RFC 9110 §5.3. - `framework/docs/PRODUCTION_READINESS_REPORT.md:389`

- Added `framework/tests/tests/http_e2e.rs`: 13 raw-TCP tests that bind port 0, read the real
  address, and exercise the wire protocol, including multipart, ranges, CORS, limits, 408,
  graceful shutdown, and WebSocket. These run in `cargo test --workspace`, so the claims no
  longer depend on an external harness. - `framework/docs/PRODUCTION_READINESS_REPORT.md:390`

### Commands and results - `framework/docs/PRODUCTION_READINESS_REPORT.md:399`

Re-measured a twenty-fifth time 2026-11-04, same method, on the tree that carries track 118's
diagnostic corrections: unit **463** over 19 unit runs, integration **410** across 30 targets,
doc **19** over 14 doc
runs, 63 `test result:` lines, total **892 passed / 0 failed / 1 ignored**.
The cross-check agrees: the 63 `running N tests` lines sum to **893**, which is 892 plus the
single ignored
test. Unit grew 450 -> 463 in exactly two crates: `aether-core`'s lib line 8 -> 20
(eight `error.rs` tests and four `diagnostic.rs` tests over every variant and every code) and
`aether`'s lib line 96 -> 97 (the twelve-row status, code, detail and redaction cross-product).
Integration held at 410 because the only wire change adds assertions inside an existing test,
and the doc lane held because the change writes no example. Every prior figure was re-derived by
counting `#[test]` attributes at the committed tree and the same count on this one reproduces the
log's numbers — `error.rs` 0 -> 8, `diagnostic.rs` 0 -> 4, `app.rs` 21 -> 22, `http_e2e.rs`
93 -> 93. This described the tree until track 123; the twenty-sixth reading below supersedes it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:726`

Re-measured a twenty-sixth time 2026-11-05, same method, on the tree that carries track 123's content-negotiation and CORS-cache corrections: unit **478** over 19 unit runs, integration **414** across 30 targets, doc **19** over 14 doc runs in that lane, 63 `test result:` lines, total **911 passed / 0 failed / 1 ignored**. The cross-check agrees: the 63 `running N tests` lines sum to **912**, which is 911 plus the one ignored test. Unit grew 463 -> 478 in exactly one crate: `aether-middleware`'s lib line 76 -> 91 (the content-negotiation cases — identity refused with no coding and with `*;q=0`, a selected coding larger than the original, a body below the size floor, a range, a streamed body, a handler-chosen coding, an empty body and a bodyless status, plus the metadata a refusal strips — and the three CORS refusal variances). Integration grew 410 -> 414 in exactly one target — `tests/http_e2e.rs` 93 -> 97 — the four wire pins this track added: a denied origin still varying on `Origin`, a refused preflight varying on the fields that decided it, an approved preflight for an unroutable method answered without CORS headers, and a refused identity answered `406` on the wire beside the coded answer that replaces a larger-but-acceptable body. No lane entered or left the census, and the doc lane held because no example changed. Every prior figure was re-derived by counting `#[test]` attributes at the committed tree and the same count on this one reproduces the log's numbers — `http_e2e.rs` 93 -> 97, and the fifteen in `middleware/src/compression.rs` and `cors.rs` take the middleware lib line 76 -> 91. This reading describes the tree that carried track 123; the twenty-eighth reading below supersedes it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:741`

Re-measured a twenty-seventh time 2026-11-05, same method, on the tree that carries track 125's five HTTP/2 wire pins: unit **478** over 19 unit runs, integration **419** across 30 targets, doc **19** over 14 doc runs in that lane, 63 `test result:` lines, total **916 passed / 0 failed / 1 ignored**. The cross-check agrees: the 63 `running N tests` lines sum to **917**, which is 916 plus the one ignored test. Integration grew 414 -> 419 in exactly one target — `tests/http2_e2e.rs` 80 -> 85 — the five wire pins this track added: a denied origin still varying on `Origin` over h2, a refused preflight varying on the three fields that decided it, an approved preflight for an unroutable method answered without CORS headers, a refused identity answered `406` while the coded answer that replaces a larger-but-acceptable body stays `200` and starts with a complete gzip member, and an approved preflight answered `204` with its allow fields beside a refused origin on the same connection. No lane entered or left the census, and the doc lane held because no example changed. Every prior figure was re-derived from this run's per-target `test result:` lines; this reading describes the tree that carries track 125, and the twenty-eighth reading below supersedes it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:743`

Re-measured a fifty-second time 2026-11-09, same method, on the track-177 working tree: unit **510** over 19 unit runs, integration **435** across 30 targets, doc **21** over 15 doc runs in that lane, 64 `test result:` lines, total **966 passed / 0 failed / 1 ignored**. The cross-check agrees: the 64 `running N tests` lines summed to 967, one more than the total above for the single ignored test. Integration grew 433 -> 435 in one target - `scheduling` 19 -> 21 - and both tests drive the shed path: with the memory budget below the connection's own charge, admission refuses every socket, and the two tests pin what a refusal must do. A plaintext HTTP/1 client is still answered `503` with `Retry-After` and `Connection: close`, without the handler running; a socket that says nothing is closed inside the shed grace (250 ms) rather than held for the 5 s read deadline, because under scheduling the connection semaphore is effectively unbounded and a refused connection's task has no other cap. Restoring the read deadline as the wait, dropping either header, or dropping the protocol classification each makes one of them fail. Unit and doc totals held; no target entered or left the census. Track 176's 432 -> 433 growth in `scheduling` (the queue-wait expiry test) was the earlier reading of this sentence and is recorded in the register. This reading describes the combined local working tree, not isolated intermediate commit trees, and makes no Linux or performance claim. This historical reading is superseded by the fifty-third reading below. - `framework/docs/PRODUCTION_READINESS_REPORT.md:787`

### 6.1 Release build, keep-alive hello-world - `framework/docs/PRODUCTION_READINESS_REPORT.md:859`

At concurrency 8 the server used ~2.8 cores; at concurrency 64 the Python client is visibly
the bottleneck (throughput fell and variance rose). Idle RSS was 6.85 MiB; final working set
after load was 7.8 MiB. Startup was ~77–83 ms. - `framework/docs/PRODUCTION_READINESS_REPORT.md:877`

### 6.2 Three-framework comparison (earlier run in this audit) - `framework/docs/PRODUCTION_READINESS_REPORT.md:881`

Run-to-run variance was **33–59 %**, so these medians do not establish a winner in either
direction. The Aether build used for that run predates the final deadline/parser edits; those
edits do not touch the normal hello-world path except for one `Option<Instant>` check per
read. Wire-size observation from that run: Aether responses carried ~+25 % (plaintext) to
~+35 % (JSON) more bytes than the reference apps because of `X-Request-ID` (+32 B) and
`application/json; charset=utf-8`. This is a concrete, measurable disadvantage and a candidate
for optimization. - `framework/docs/PRODUCTION_READINESS_REPORT.md:889`

### 6.3 Interpretation and rejected optimizations - `framework/docs/PRODUCTION_READINESS_REPORT.md:897`

- **The server is CPU-bound before the client at c=8.** ~0.13 ms of server CPU per hello-world
  request is high; the per-request handler task box (removed in track 157, measured at one
  allocation and 640 bytes per request), request-id formatting, header `HashMap` allocation,
  param map, and body copy are the structural costs. The remaining items were
  identified but **not** optimized further because no isolated before/after measurement was
  available and a late restructuring would risk correctness. - `framework/docs/PRODUCTION_READINESS_REPORT.md:899`

- **`panic = "abort"` was rejected** despite saving 266–333 KB: it sacrifices per-request
  panic isolation. - `framework/docs/PRODUCTION_READINESS_REPORT.md:905`

- **`http.client`-based benchmarks were discarded** as client-bound and not representative. - `framework/docs/PRODUCTION_READINESS_REPORT.md:907`

- **Automated Ctrl+C shutdown tests were unreliable** on this Windows environment (process
  exit `0xC000013A`, signal occasionally not delivered). The added programmatic
  `serve_with_shutdown` API and E2E test now verify the drain path without depending on
  console signals. - `framework/docs/PRODUCTION_READINESS_REPORT.md:908`

### 7. Binary and artifact size - `framework/docs/PRODUCTION_READINESS_REPORT.md:917`

The previous "1.4–1.5 GB" figure was the build directory, not an executable. No framework
features were removed to reduce size. Growth versus older reports (~1.56–1.62 MB) comes from
`panic = "unwind"` plus new code (chunked decoding, static_dir, JWT claims, deadline,
multipart, ranges, WebSocket) and `serde_json` use in examples. The final incremental release
build took 44.26 s. - `framework/docs/PRODUCTION_READINESS_REPORT.md:930`

### Security fixes verified - `framework/docs/PRODUCTION_READINESS_REPORT.md:940`

- Request smuggling: dual CL, CL+TE, unsupported TE, HTTP/1.0 chunked, malformed/overflowing
  lengths are rejected (400); header/body budgets return 431/413. - `framework/docs/PRODUCTION_READINESS_REPORT.md:942`

- Trickle slow clients are bounded by a total receive deadline and receive 408. - `framework/docs/PRODUCTION_READINESS_REPORT.md:944`

- Static-file traversal, Windows ADS/device names, and encoded traversal are blocked. - `framework/docs/PRODUCTION_READINESS_REPORT.md:945`

- Panic isolation returns 500 without terminating the process. - `framework/docs/PRODUCTION_READINESS_REPORT.md:946`

### Remaining security gaps - `framework/docs/PRODUCTION_READINESS_REPORT.md:961`

2. **`Host` allow-list is opt-in, not on by default** (`enable_host_validation`). A deployment
   that never calls it still answers any `Host`, which is what every other framework here does
   too — but the redirect/cache decisions that trust this header are then unprotected. - `framework/docs/PRODUCTION_READINESS_REPORT.md:972`

3. ~~**No CSRF protection.**~~ **Closed 2026-10-29 (track 98c).** `AetherApp::enable_csrf`
   takes a `CsrfTokens` built from a shared secret: [redacted]
   `nonce.mac` cookie and hands the same value to the handler as `CsrfToken`, an unsafe
   method must echo it in one header, and every failure is one empty-bodied `403` refused
   before the handler. Stated limits: expiry is the browser's cookie lifetime (the MAC
   proves issuance, not freshness), and an exempt prefix is unprotected by design. - `framework/docs/PRODUCTION_READINESS_REPORT.md:975`

7. **~~Cookies are parsed but not signed/encrypted~~ — the signed half closed 2026-11-02
   (track 114).** `aether_security::CookieSigner` issues
   `base64url(payload).base64url(HMAC-SHA256)` and binds the cookie **name** into the tag, so a
   value this server signed for `theme` cannot be presented as `session`;
   `RequestContext::signed_cookie` answers `Present`, `Absent`, `Invalid` or `Ambiguous`, and a name
   carried twice — on one `Cookie` line or across two — is refused instead of resolved by taking
   one. Fifteen unit tests in `security/src/cookie.rs`, eleven wire tests in
   `tests/tests/signed_cookies.rs` and five more over the HTTP/2 frontend in `tests/tests/http2_e2e.rs`
   (track 115, 2026-11-03: that frontend builds its own header store, so these are what prove the value it
   hands the accessor is the value the peer sent — a `session` whose separator arrived as `%2E` is refused,
   not decoded — that a name carried twice is still refused when the two halves come as two separate fields,
   and that four streams in flight on one connection each answer for their own cookie. Four of the five run
   on cleartext prior-knowledge h2c; the fifth round-trips the issued cookie and refuses a foreign MAC on TLS
   with ALPN `h2`, and the duplicate shapes are not claimed over TLS), two doctests, and one `compile_fail`
   assertion that the signer never gains a `Debug`. **Encryption is still not implemented:** the payload is base64url, so the
   browser reads it — this is integrity, not confidentiality, and anything the client must not see
   belongs in server state behind an opaque id. - `framework/docs/PRODUCTION_READINESS_REPORT.md:998`

9. **The receive deadline covers body upload** — by design, and it is its own setting. A body that
   has not finished arriving inside `ServerLimits::receive_timeout` is refused: on a buffered
   route the server answers `408` itself — from the parser's need-more-data branch while bytes
   keep arriving, and since track 117 also from the read that times out, whose wait is capped by
   `min(read_timeout, what is left of the budget)` — on a streamed one the deadline fails the
   lane and `BodyError::Timeout` reaches the handler's read (which is what track 100 bounds a
   slow upload with). Before track 117 a buffered body that stopped arriving at the socket
   entirely was closed at the 5 s per-read timeout with no answer (measured 2026-11-04: EOF at
   5.005 s with no body byte sent, 5.003 s with three of five, 5.002 s even at the default 30 s
   budget); PROB-0034 recorded that, and track 117 answered it. An idle keep-alive socket has no
   request to answer and is still closed silently. A legitimately slow large upload needs a
   larger `AETHER_MAX_RECEIVE_TIME_SECS`, and the second clause as this list used to state it —
   "configurable only through the shared request-timeout setting" — is false:
   `AetherConfig::max_receive_time` is separate from `max_request_time`, which bounds handler
   execution (the two were split in track 84), and a `0` receive window is refused at parse time
   because no request could finish arriving. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1025`

### Public API compatibility - `framework/docs/PRODUCTION_READINESS_REPORT.md:1053`

No public function signature was removed in the 0.1 line. 0.2 changed two surfaces on purpose, both
tabulated in `docs/11_migration_0_1_to_0_2.md`: the 38 `AetherApp` registration methods take `self`
and return `Self` so calls chain, and `RequestContext`'s public `headers` map was removed in favour
of one private store read through `header`, `header_values` and `headers`. Preserved:
`RequestView::parse`, `WsFrameView` layout, `JwtValidator::verify_signature`,
`ServerLimits`, `AetherConfig`, and every `RequestContext` accessor. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1055`

Behavioral changes (not signature breaks) that embedders must know: - `framework/docs/PRODUCTION_READINESS_REPORT.md:1071`

- `RequestContext::header()` returns the first field line; `header_values()` returns every line
  of a name in wire order, and `headers()` (new in 0.2) enumerates one lowercase `(name, first
  line)` pair per field. The 0.1 public map is gone — wire-cased on HTTP/1, lowercase over HTTP/2;
  a middleware hands a decision to the handler via `extensions_mut()`, which no framework check reads. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1085`

- `framework/middleware/src/timeout.rs` (unreferenced, uncompilable dead file) was deleted
  with owner approval; no module or API referenced it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1091`

### 9. Remaining work (priority order) - `framework/docs/PRODUCTION_READINESS_REPORT.md:1100`

1. ~~Typed error mapping (`IntoResponse for AetherError`, 500 for internal errors).~~
   **Delivered 2026-10-24 (D9), in the framework's own shape.** The bound is a local trait,
   `E: IntoResponseError` (`framework/aether/src/app.rs:156-199`), not `IntoResponse for
   AetherError`:
   re-bounding the blanket to `E: IntoResponse` was measured to answer an `Err` with **200**,
   because the same blanket serves `&'static str`, whose response is a successful plain-text one.
   The error type declares its status — `&'static str`/`String` at
   `framework/aether/src/app.rs:201-219`, `AetherError` at `framework/aether/src/app.rs:221-236`
   (`Io`/`DependencyCycleDetected` 500, `Timeout` 504) — the blanket impl at
   `framework/aether/src/app.rs:257-298` builds the JSON body with its `code` derived from the status class, and a 5xx redacts its
   message while handing it to the reporter (PROB-0009). Pinned by
   `a_handler_error_answers_400_and_says_so_in_the_body` and
   `typed_handler_errors_answer_their_own_class`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1102`

2. ~~Separate receive/upload timeout from the handler timeout; client-disconnect cancellation.~~
   **Delivered in two halves.** The receive deadline became its own setting on 2026-10-27
   (`max_receive_time`, track 84); a running handler is cancelled when its client is observably
   gone as of 2026-10-27 (track 85): HTTP/1 on a read error — an RST, or rustls's
   end-without-`close_notify` — and HTTP/2 on a per-stream `RST_STREAM` or a dead connection.
   A clean HTTP/1 EOF stays answerable by design (RFC 8446 half-close) and is still caught at
   write time. Pinned by `client_disconnect_cancels_the_running_handler`,
   `a_stream_reset_cancels_the_running_handler_and_keeps_the_session`,
   `a_dropped_h2_connection_cancels_its_running_handlers`,
   `a_tls_client_that_leaves_cancels_the_running_handler`, and in the not-gone direction by
   `a_pipelined_request_does_not_look_like_a_disconnect`,
   `a_client_that_stays_connected_is_not_cancelled` and
   `a_tls_client_that_half_closes_still_gets_its_response`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1115`

5. ~~Typed extractors and request extensions.~~ **Delivered.** Extractors 2026-10-18
   (`Path`/`Query`/`Json`/`Form`/`State`); request-scoped extensions landed 2026-10-21
   (`aether/src/extensions.rs` + `RequestContext` accessors + the `Extension<T>` argument,
   17 unit + 8 HTTP/1.1 wire + 4 HTTP/2 wire tests — the HTTP/2 half is what proves the state is
   per stream and not per connection). Since 2026-10-26 the map is priced by the scheduler's memory
   budget: every entry costs `EXTENSION_ENTRY_MEMORY` plus its inline size, and an inserter that
   holds a heap allocation declares it with `insert_extension_sized` so the budget registers that
   too (PROB-0016, closed 2026-10-26). What that pricing still cannot see is stated in §12 and in remaining-work item
   17 — a value grown in place through `get_mut`, and a heap payload nobody declared.
   `Extension<T>` still requires `Clone` because the map has
   one owner (Axum's `Extension<T>` has the same bound). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1153`

7. WebSocket permessage-deflate (owner-deferred) and subprotocol negotiation — **negotiation
   delivered 2026-10-29** (track 95: `ws_subprotocols` on the app and group, RFC 6455 §4.2.2
   selection, the echoed `Sec-WebSocket-Protocol` line, `400` when a declared route cannot meet
   the offer; five wire tests). The graceful
   close on shutdown was delivered 2026-10-27 (see §4.6). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1167`

### 10. Evidence and cleanup - `framework/docs/PRODUCTION_READINESS_REPORT.md:1191`

**What is checked in is the evidence.** Everything below is in the repository and survives any
cleanup of scratch files: - `framework/docs/PRODUCTION_READINESS_REPORT.md:1193`

- `framework/tests/tests/http_e2e.rs` — 109 raw-socket HTTP/1.1 end-to-end tests (recounted
  2026-11-05 on the track-132 tree from the target's `test result:` line; 52 after track 75 added the wire-budget boundary
  test that serves a 1-byte-chunk upload at 350,879 payload bytes and refuses it at 350,880, then 53
  after track 84's receive-budget test that trickles a body past the handler timeout, then 73 across
  tracks 86–108, 78 after track 110's five declared-length tests, 89 after track 116's `Expect` shapes, 93 after tracks 117 and 118's receive-budget and diagnostic wire tests, 97 after track 123's four cache and negotiation pins, 98 after track 126's split-`Cookie`-field read, 99 after track 127's form-rule key decoding, 100 after track 128's out-of-root link pin, 101 after track 131's compressed-static validator pin, and 103 on the track-156 tree with track 156's upgrade-answered-`101`-with-request-logging-on pin, 104 with track 199's buffered-close pin, and 106 with track 203's two drain-window probes);
  15 of them register a
  WebSocket route *and* install middleware (re-counted mechanically from the file on 2026-10-31 by the
  rule the root README states — a test counts when its own body, or a same-file builder it calls,
  registers a chain through `use_middleware`, `route_sync_with`, `route_async_with` or `ws_with`
  *and* a WebSocket route: the §13 upgrade-inside-the-chain cases, the behaviour tests this audit
  opened in §14, the two the `101` fix produced in §15, and the two per-route cases track 94 added,
  which reach the route through `ws_with` rather than `use_middleware`. The 13 this bullet carried
  pre-dated those two). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1196`

- `framework/tests/tests/http2_e2e.rs` — 90 HTTP/2 wire tests (recounted 2026-11-10 from this run's per-target result line; test
  history: 40 on 2026-10-27, three added by tracks 86–99, track 100b's six request-streaming
  tests, six request-target tests in track 106, one mounted-sub-app test in track 107 and eleven
  declared-length tests in track 110, 72 after track 115's five signed-cookie reads, 80 after track 116's `Expect` shapes 85 after track 125's five CORS and identity pins and 86 after track 126's split-`Cookie`-field read 87 after track 163's Json media-type refusal and acceptance test on both h2 transports and 88 after track 180's panicking body-source reset and 90 after track 181's two declared-length response pins), over TLS with ALPN `h2`, over
  cleartext `h2c` through the `h2` client, and over connections written as raw frames where a library
  client cannot produce the input the server must survive. A grep of the file on 2026-11-10 counts 40
  `H2Client::connect` call sites over TLS, 40 `H2Client::connect_plain` over cleartext, 4
  `handframed` call sites (three tests, plus the shared `lying_length_is_reset` helper that eight
  tests call) and 6 `TcpStream::connect` sites inside tests, one of them a reconnect — connection
  set-ups, not a per-test split, because several tests open more than one client. Several
  hand-frame HEADERS/DATA/SETTINGS at the byte level, several also send a plaintext HTTP/1.1
  request to show the same port is still served, and one holds four streams on one connection with
  three inside the middleware's hold at once. Earlier versions of this bullet said 27, then 29,
  then 49, then "30 / 26 / 12" with a per-transport split; the last of those could not be
  reproduced from the file on 2026-11-10, so this bullet states the counts it was recounted from. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1215`

- `framework/tests/tests/extensions_e2e.rs` — 8 wire tests for request-scoped extensions over
  HTTP/1.1, including the keep-alive case where a second request on one connection must not see the
  first request's values, and, since the budget priced extensions, one that asserts a declared
  payload's registration grows by exactly its container plus its declared heap and one that shows an
  undeclared value is still charged its container while the answer keeps being served. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1230`

### 11. Addendum — the HTTP/2 verification round, 2026-10-21 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1274`

The fix is the release call itself. The regression evidence is
`a_body_larger_than_the_receive_window_arrives_whole` (256 KiB in, echoed byte-for-byte) and
`a_body_over_the_limit_is_413_when_the_limit_is_crossed_mid_stream` (256 KiB against a 128 KiB
budget, refused at the crossing and the connection then serving the next request). The pre-existing
413 test used a 16-byte limit and a 64-byte body — the limit is crossed inside the first window, so
that path never needed a credit. Stated as a rule for the next round: a body test that stays inside
one receive window does not test flow control at all. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1288`

**Two probe corrections, recorded because both were nearly believed.** - `framework/docs/PRODUCTION_READINESS_REPORT.md:1296`

Committing the two client scripts under `framework/tests/examples/` — which would turn this section
from "recorded from one machine, re-runnable only by whoever still has the scratch" into a gate —
is registered as **B8's open decision** and has not been done here. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1393`

**What is still not verified, stated plainly.** Linux and macOS have never run this suite
(`PROB-0012` stays open). `max_concurrent_streams` and `max_headers_count` were advertised and
enforced but not settable; as of 2026-10-22 they are `AetherConfig` fields and environment
variables, and both bounds are now pinned at a configured value as well as at the default
(`PROB-0014` closed). Receive
window sizes are left at `h2`'s 64 KiB defaults: no measurement justifies changing them, so they were
not changed. Server push and the `Upgrade: h2c` exchange remain deliberate non-goals. No performance
claim is made in this addendum — the flow-control fix changes what is servable, not a measured
throughput number, and no before/after benchmark was run for it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1409`

### 12. Addendum — request-scoped extensions, 2026-10-21 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1421`

**Why this was the next item.** With the protocol stage closed, the parity gaps were re-derived from
the code rather than from the stale "remaining work" lists: `AetherApp::use_middleware` and the typed
extractors already existed, and the one genuinely missing Axum/Actix-parity mechanism was a place for
a middleware to hand a per-request value to the handler. Until now the only shared mutable surface was
`manage`/`state`, which is process-wide — correct for a pool, wrong for a principal. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1423`

**What was built.** `framework/aether/src/extensions.rs`: a `TypeId`-keyed map, boxed on first insert
so an unused request allocates nothing, holding non-`Clone` `Send + Sync + 'static` values, reachable
through `RequestContext::{extensions, extensions_mut, extension, insert_extension}` and as the
`Extension<T>` handler argument. It rides `RequestParts` into `RequestContext`, so both frontends
populate it the same way — `http2.rs` and the HTTP/1.1 path each construct one `RequestContext`, and
extraction happens inside the shared core, which is why no separate HTTP/2 extractor test was needed
(the HTTP/2 tests below do exercise the map on that frontend). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1429`

**Review method, stated as §6 requires.** No independent agent was used for this slice. It was
self-reviewed against the two designs it imitates (`http::Extensions`, Actix's `req.extensions()`) and
against the coherence constraint that decides the framework's version of "typed error mapping" —
neither needs a second implementation's opinion, and the falsification attempts that matter here are
in the tests: the non-`Clone` value kills a cloning context, the 280 ms bound kills a sequential
"concurrency" test, and the unmarked fourth stream kills a connection-scoped map. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1452`

**Limits recorded, not hidden.** `Extension<T>` requires `Clone` (Axum's does too) because the map has
one owner; a non-`Clone` value is still reachable by borrow through `req.extension::<T>()`. Extension
payloads **are** priced by the scheduler memory budget since 2026-10-26 — each entry its container and
inline size, plus the heap an inserter declares — and the residue that pricing still cannot see is
listed in §16 and in remaining-work item 17 of `FEATURE_COMPLETENESS_MATRIX.md`. No performance claim is made: the map is not allocated for requests
that never insert, which is the only cost statement this addendum supports, and it comes from
`a_fresh_map_holds_nothing_and_has_not_allocated`, not from a benchmark. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1459`

### 13. Addendum — WebSocket upgrade requests inside the middleware chain (PROB-0017), 2026-10-21 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1469`

**Measured before it was changed.** A characterization wire test was written first and run against
the unmodified tree: with one middleware that inserts an extension and one HTTP route on the same
server reading it, the HTTP route answered `stamped` and the upgraded handler reported `absent`. That
test is not in the tree any more — it was inverted into the seven tests below once the chain was
wired in — but it is the evidence that PROB-0017 was real rather than inferred from reading. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1482`

**Evidence (10 wire tests, 445 → 450 → 452 → 455).** In `tests/tests/http_e2e.rs`:
`a_websocket_upgrade_runs_the_app_middleware_chain` (control HTTP route and upgraded handler read the
same stamped value), `a_middleware_can_refuse_a_websocket_upgrade` (401 instead of 101, the handler's
counter stays 0, and the same connection then serves the next request — a refusal must not damage the
socket), `a_panicking_middleware_answers_the_upgrade_request_with_500` (panic before **and** after
`next`, both 500, while the same server still upgrades a request whose chain completed),
`a_middleware_that_answers_after_next_refuses_the_upgrade` (403 after `await`ing the chain, handler
counter stays 0, connection still serves), `a_middleware_hanging_after_next_times_the_upgrade_request_out`
(`max_request_time` 150 ms → 504 with `Connection: close`, no `101`, no orphaned socket),
`group_middleware_wraps_the_upgrade_request_of_a_group_websocket_route`, and
`middleware_registered_after_a_websocket_route_does_not_wrap_it`, which pins snapshot-at-registration
semantics rather than a live list. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1502`

2. **A chain run in a separate task, and a chain future dropped.** Both are now wire tests, and the
   supported behaviour is stated in the `ws` docs and on `RequestContext::headers`: what the client
   receives is *the response the guard returns*, and nothing else.
   `a_middleware_that_forks_the_chain_still_answers_the_upgrade_request` spawns `next(req)`, lets it
   complete with the terminal's `101`, and returns 202 — the client gets 202 and the handler never
   starts. `a_middleware_that_abandons_the_chain_future_refuses_the_upgrade` builds the chain future
   and drops it: the client gets the guard's 503 and no session starts. Measuring that case corrected
   the explanation this round would otherwise have shipped with — the handover slot is filled
   *synchronously when `next` is called* (the terminal's closure body records the request before
   returning its future), so an abandoned chain does reach the terminal. The refusal comes from the
   status identity, not from the terminal being unreachable, which is exactly why the guard compares
   statuses instead of flagging that the terminal ran. Falsified: with the status guard
   replaced by `.filter(|_| true)` (the old always-hand-off behaviour), the fork test fails
   `left: 101, right: 202` and the abandoned test fails `left: 101, right: 503`; both pass again once
   the guard is restored. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1564`

3. **The header store.** Settled as a contract, not as an accident: what a guard reads is the store
   the handshake validator is fed from, and a guard cannot rewrite it — refusal has to be a returned
   response. At the time the map itself was public and writes to it were handler-visible but not
   framework-visible; the two directions are now pinned by
   `a_middleware_cannot_grant_or_revoke_a_websocket_upgrade` (renamed from the header-map test when
   the map was deleted). Making the map write-through to the parsed store was the alternative, with
   a real cost — it would let a guard revoke an upgrade by mutation, which is the behaviour the
   review found surprising. That was exactly the open owner decision `PROB-0005`; 0.2 closed it the
   other way (2026-11-06), by deleting the public map and reading one store through
   `header`/`header_values`/`headers`.
   Writing this test also corrected a wrong belief carried in the earlier docs: `allows_upgrade` is a
   **transport capability flag**, not a header scan, so a plain non-upgrade `GET` on a WS route does
   run the chain and the `400` comes from the validator afterwards; only the HTTP/2 transport case and
   a non-`GET` method are refused before the chain. §14 measured *which* component refuses the
   non-`GET` case, and it is the router, not the WebSocket branch. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1579`

### 14. Addendum — the four behaviour tests this audit opened, 2026-10-22 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1615`

Gate 5 found four behaviours the documentation asserted that no test exercised: two pre-chain
WebSocket refusals, the hand-built-`101` edge, and shutdown-abort of a live session. The owner
approved writing them before any commit was pinned, with the condition that each test assert the
behaviour rather than a status code, and fail when the fault it targets is present. All four are in
now, and each was falsified by introducing its target fault in a scratch build and reading the
failure. Nothing here changed framework code: every patch below was reverted and the restored files
were checked (`cmp` against a pre-falsification copy, then a full re-run). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1617`

| `a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain` | WS branch made reachable for `POST` (register the route for `Post` as well as `Get` in `app.ws`) **and** the `method_enum != Method::Get` gate in the WebSocket branch (`aether/src/serve.rs`) changed to `if false` | `left: 101, right: 405` — the framework upgraded a `POST`. With the same route registration and the guard restored, the test passes on `405` with the chain counter at `0` | - `framework/docs/PRODUCTION_READINESS_REPORT.md:1627`

Two claims the falsification corrected, rather than confirmed: - `framework/docs/PRODUCTION_READINESS_REPORT.md:1633`

**Still open after this section.** The behaviour decision for the hand-built `101` (this section
reproduced it; the owner ruled the fix must be a separate, reviewable change, not something folded
into documentation or commit-splitting work) — **taken and implemented in §15**. The duplicate method
gate is documented as defence in depth, and the owner ruled on 2026-10-22 to **keep** it, each layer
owning its stated responsibility (§15). Shutdown still aborts without a close frame — tested, not
improved: a conformant client sees a TCP
FIN where RFC 6455 §7.1.2 would prefer a `/close`, and changing that is a protocol-behaviour
decision of its own. **Closed 2026-10-27 (track 86):** that decision was taken and implemented — a
session now sends `1001` and ends on it (§4.6, known gap 6). - `framework/docs/PRODUCTION_READINESS_REPORT.md:1661`

## 15. Addendum — the hand-built `101` is refused: the protocol-correctness fix, 2026-10-22 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1671`

§14 reproduced a fault and deliberately stopped there, because the owner ruled that the behaviour
decision had to be its own reviewable change: *"إذا كان إصلاحه ضروريًا لصحة البروتوكول، فلا تصفه
بأنه مجرد تحسين تجميلي"* — and, rejecting my earlier inference, that a test which moves when a
candidate patch is injected proves **the test's sensitivity, not the correctness of the patch's
consequences**. This section is that change. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1673`

**The decision (owner, 2026-10-22).** `101 Switching Protocols` asserts that a protocol transition
happened. A middleware that returns one while the terminal never ran performed no transition, so it
must not be allowed to announce one: the claim is refused with `500 Internal Server Error`. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1679`

**One deliberate deviation from the drafted option.** The register's candidate (a) read "downgrade …
**and log it**". There is no extra log line, and not for lack of a place to put one: the response
post-pass in `aether/src/serve.rs` already records `response.status` per request through
`LoggerMiddleware` (`if self.logger.enabled { self.logger.log(…, response.status, …) }`, disabled by
default on the hot path), so the fabricated upgrade reaches the access log as the `500` the client
gets. A separate `eprintln!` — the only other diagnostics surface in this crate — would write to
stderr once per request on a path a client drives through an application-owned guard, which is an
unbounded-write risk rather than a diagnostic gain. A distinct signal (once-per-route, or a counter)
is its own decision with its own measurement. Recorded as a deviation rather than dropped silently. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1722`

### 16. Addendum — extension payloads priced, and the owner-backed residue (PROB-0016, PROB-0027), 2026-10-26 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1775`

The roadmap asked for track 74 to close these two *by measurement, not argument*. Both closed, and
the measurement is what decided the shape of the first one. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1777`

**What was measured.** `framework/docs/perf-baseline/extensions_pricing-2026-10-26.rs` is the probe
that produced every number below; it is a standalone crate (`cargo run --release`) whose map shapes are
the ones `extensions.rs` builds, and it prices each case with a wrapper allocator that tags every block
with the epoch that allocated it. Frees of blocks belonging to another epoch — this run excluded
16 777 472 B of them, mostly the JSON fixtures the probe builds between cases and the runtime's own lazy
work — are counted separately and never enter a row, which is what a raw before/after counter cannot
do: it charges whichever case happens to trigger the foreign free. Integrity of the run: 0 full probe
chains, and every case freed everything it allocated. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1780`

| Question | Reading | - `framework/docs/PRODUCTION_READINESS_REPORT.md:1789`

**The option that measurement refused.** The roadmap's cheaper alternative was to charge the map's
*capacity* and document the values as unpriced. Capacity is 264 B for a map's first entry and ~148 B per
further entry; the retained payload reachable through one middleware is 6.78–8.00× the body it parsed, so
at the default 2 MiB `max_body_bytes` a single request can keep ~14 MB alive in the map. Charging capacity
would have registered a number two orders of magnitude off while letting the docs claim the gap was closed
— a fake closure, refused on the numbers rather than on taste. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1807`

### 17. Addendum — the body limit is enforced twice, on two quantities, and only one of them was named (PROB-0028), 2026-10-26 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1859`

PROB-0028 read as: `max_body_bytes` is advertised as a 2 MiB body cap, while what HTTP/1.1 actually
applies first is a budget over the **wire** bytes a connection has buffered. The measurement confirmed
the mismatch and the reason for it, and located the two enforcements: - `framework/docs/PRODUCTION_READINESS_REPORT.md:1861`

Only HTTP/1.1 has both, because only HTTP/1.1 buffers framing and the decoded copy at the same time;
on HTTP/2 the advertised number *is* the decoded cap. A chunked body pays six wire bytes per payload
byte (`1\r\nx\r\n`) plus a fixed 62-byte head, so the reachable payload ceiling is arithmetic the test
measured rather than derived: **350,879 payload bytes served with 2,105,341 on the wire, 350,880
refused with 2,105,347** — 16.7 % of the 2 MiB the field is named after, and a fifth of what the
parser would have accepted. `a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes`
([framework/tests/tests/http_e2e.rs](../tests/tests/http_e2e.rs):1654)
holds both halves on two live connections and asserts the served one reaches the handler whole. Three
mutants were run against it, each with its red pre-declared: disabling the guard's wire comparison
answers the refused request 200 — so the refusal is the guard's, not the parser's, which would have
taken that body; `FITS` at 350 880 fails the served half with a 413; `FITS` at 350 873 fails the
refused half with a 200, so the boundary is that byte and not something earlier. Both files were
restored from backups and the diff re-read as 8/3 and 63/0, which is the check that the mutations left. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1874`

**Two changes refused, with reasons.** Moving the bound from wire to decoded bytes was refused: the
wire bound is the memory price — every buffered wire byte is resident next to the decoder's copy until
the request completes (that is how PROB-0008 prices connection memory) — and a decoded-only check
would let a framing-heavy request hold more than the budget registers. Renaming the field to say
"wire" was refused too, because it is one field read as two quantities on two frontends; and adding a
separate framing-overhead cap was refused because the wire bound already prices framing, so a second
cap would refuse legitimate clients for a cost the budget has already taken. The follow-up that would
still be worth having is a knob that lets an operator name the two budgets separately instead of only
as a sum; it is not registered as a defect, since nothing measured here shows the sum being wrong. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1896`

### 18. Addendum — a memory-release test that measured the harness instead of the server (PROB-0033), 2026-10-27 - `framework/docs/PRODUCTION_READINESS_REPORT.md:1930`

§17's green count came from the tree before its own commits. Re-running the same ladder on the
committed tree returned `TEST=101`: `a_declared_extension_is_priced_on_the_http_2_path_and_released_with_the_stream`
failed at line 1487 of `framework/tests/tests/http2_e2e.rs` on `e81efed` — the assertion sits at line 1502 after
this section's own edits — with `a declared extension outlived its HTTP/2 stream` (`left: 32768,
right: 0`) while passing 3/3 run alone: a load-only failure, and the report keeps it red rather than
folding it into the 527. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1932`

The cause was the test, not the server. Both memory-release tests cited as evidence in this report —
the §16-era extension-pricing test and the older finished-stream test, in
`framework/tests/tests/http2_e2e.rs` — took their baseline as `layer.resources().registered_memory_bytes`
immediately after the client handshake. The connection's own charge — `CONN_BASE_MEMORY`, 32 KiB,
line 61 of `framework/aether/src/scheduling.rs` — is admitted by the server's accept task, not by the client's
handshake, so under suite load the sample read 0 and the settle assertion then waited for a stream's
charge to fall to a baseline that never included the connection. The third test of that shape in the
same file (line 888) already did it correctly: wait for `CONN_BASE_MEMORY`, then assert it. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1939`

Both raced sites now wait and assert the same way. The assertions are shown to have teeth rather than
assumed to: with the handler's admission guard deliberately leaked in `serve.rs`'s `dispatch`
(`std::mem::forget`), both tests fail at the settle assertion (65552 vs 32768, and 540856 vs 524472) —
so the baseline is exactly the connection's charge and a leaked stream registration is caught. After
the fix, three consecutive `cargo test --workspace` runs each read **527 passed / 0 failed / 1
ignored** over 50 `test result:` lines, and `cargo fmt --all -- --check` / `cargo clippy --workspace
--all-targets -- -D warnings` remain clean (0 bytes / 0 warnings). One fixed-pause wait of the same
class remains in that file — line 1531, a `150 ms` sleep before the stream's charges are read — and is
recorded as unverified rather than rewritten on suspicion; the file's other two `150 ms` occurrences
are an elapsed-time assertion (line 1251) and a sleep inside a bounded poll loop (line 841). Nothing in
this section is a rate or latency result. - `framework/docs/PRODUCTION_READINESS_REPORT.md:1948`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Production-Readiness Report | 1 | 21 |
| 1. Environment | 29 | 2 |
| 2. Executive summary | 45 | 37 |
| 3. Feature completeness | 106 | 5 |
| 4. Changes made | 171 | 0 |
| 4.1 HTTP framing and parser (`http/src/parser.rs`) | 173 | 42 |
| 4.2 Server (`aether/src/app.rs`, new `aether/src/static_dir.rs`) | 234 | 16 |
| 4.3 Router (`router/src/trie.rs`) | 271 | 13 |
| 4.4 Static files (`http/src/static_files.rs`) | 287 | 6 |
| 4.5 Panic isolation (`framework/Cargo.toml`) | 296 | 5 |
| 4.6 WebSocket (`websocket/src/{lib,handshake,connection}.rs`, `aether/src/app.rs`) | 304 | 11 |
| 4.7 JWT (`security/src/jwt.rs`) | 335 | 6 |
| 4.8 Diagnostics and docs | 344 | 8 |
| 4.9 Multipart form data (`http/src/multipart.rs`) | 357 | 8 |
| 4.10 Range requests (`http/src/static_files.rs`, `aether/src/static_dir.rs`) | 368 | 11 |
| 4.11 Duplicate headers and checked-in end-to-end tests | 382 | 10 |
| 5. Tests and build | 397 | 0 |
| Commands and results | 399 | 17 |
| 6. Performance measurements | 857 | 0 |
| 6.1 Release build, keep-alive hello-world | 859 | 3 |
| 6.2 Three-framework comparison (earlier run in this audit) | 881 | 7 |
| 6.3 Interpretation and rejected optimizations | 897 | 13 |
| 7. Binary and artifact size | 917 | 5 |
| 8. Security and compatibility findings | 938 | 0 |
| Security fixes verified | 940 | 5 |
| Remaining security gaps | 961 | 42 |
| Public API compatibility | 1053 | 13 |
| 9. Remaining work (priority order) | 1100 | 42 |
| 10. Evidence and cleanup | 1191 | 35 |
| 11. Addendum — the HTTP/2 verification round, 2026-10-21 | 1274 | 20 |
| 12. Addendum — request-scoped extensions, 2026-10-21 | 1421 | 25 |
| 13. Addendum — WebSocket upgrade requests inside the middleware chain (PROB-0017), 2026-10-21 | 1469 | 47 |
| 14. Addendum — the four behaviour tests this audit opened, 2026-10-22 | 1615 | 18 |
| 15. Addendum — the hand-built `101` is refused: the protocol-correctness fix, 2026-10-22 | 1671 | 17 |
| 16. Addendum — extension payloads priced, and the owner-backed residue (PROB-0016, PROB-0027), 2026-10-26 | 1775 | 17 |
| 17. Addendum — the body limit is enforced twice, on two quantities, and only one of them was named (PROB-0028), 2026-10-26 | 1859 | 25 |
| 18. Addendum — a memory-release test that measured the harness instead of the server (PROB-0033), 2026-10-27 | 1930 | 25 |

per-file cap: 577 quoted decision lines
omitted by cap: 1034
omitted markers: :421, :427, :454, :464, :535, :543, :552, :561, :569, :577, :597, :610, :620, :629, :640, :663, :681, :692, :700, :713, :745, :747, :749, :751 (+31 more)

