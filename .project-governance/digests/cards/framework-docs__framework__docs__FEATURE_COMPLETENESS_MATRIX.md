# Aether Feature-Completeness Matrix

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/FEATURE_COMPLETENESS_MATRIX.md`
- role: framework-docs / kind: markdown / status: live
- size: 155.1 KiB, 822 line(s), sha256 `cb503de2cd3c`
- modified: 2026-12-19

## Gist (first paragraph of the read window, verbatim)

- The current reading, re-derived from the rows above by the `counts` gate: **123 / 3 / 8 / 0 / 0 / 0 / 2 = 136 rows**. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:513`

## Headings (newest 8 of a chronology)

- ## Performance features
- ## Status count (Aether only)
- ## Highest-priority remaining work
- ### Correctness / security
- ### Feature completeness
- ### Performance (only after measurement)
- ### HTTP/2 follow-ups (found while verifying the protocol stage, 2026-10-21)
- ### WebSocket (found while wiring middleware into the upgrade request, 2026-10-21)

## Key lines (verbatim)

- [decision] The totals are the literal row counts in the table above — every five-column `| Feature | Aether | … |` row, with `cells[1]` taken as the status word before its first parenthesis. Recounted 2026-10-29 by stripping only the outer pipes and requiring exactly five cells, skipping the header and separator rows. **The first recount of this ticket read 104 / 9 / 19 / 0 / 0 / 0 / 2 = 134 at `f3b1e02` and `cba12f1`, and that was a tool artifact, not a drift in the table.** The `awk` used required exactly seven pipe-delimited fields, and one table row — *HTTP/2 over TLS* — had lost its closing `|`, so it split into six fields and was silently dropped; 134 was one row short. The same day's second pass, run in Python against the rule stated above, reads **105 / 9 / 19 / 0 / 0 / 0 / 2 = 135** on `f3b1e02`, on `cba12f1` and on the commit before this track, and 134 rows (100 / 10 / 19 / 3 / 2) on `e60eca7` and 135 (102 / 8 / 19 / 4 / 2) on `72459e6`, so the published table was right and no track-88/91 arithmetic is implicated. The row has been given its closing pipe in this track so both parsers agree. Track 94's changes are two rows moved from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — *Per-route middleware/guards* and *Per-route middleware*, now that `route_sync_with`, `route_async_with` and `ws_with` exist with wire tests — so 105 / 9 becomes 107 / 7 and the total stays 135. Track 95 moves one more row the same way — *Subprotocol negotiation*, now that `ws_subprotocols`, `select_subprotocol` and the echoed `101` line exist — taking it to 108 / 6 / 19. Track 96 moved *Automatic OPTIONS / CORS preflight* and *CSP* the same way in code and in `.project-governance/notes/2026-10-21-improvement-register.md`, but this count was left at 108 / 6 / 19, so for one track the section and the table it summarises disagreed — the same defect class the register's B11 records, found here while recounting (the file itself read 110 / 5 / 18 at track 96's tree). Track 97 moves the two rows it implemented — *Directory listing* and *Pre-compressed `.gz`/`.br` assets* — from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`, so the table read **112 / 5 / 16 / 0 / 0 / 0 / 2 = 135**, recounted mechanically from the file with the rule above on the track-97 tree. Track 98a adds a row rather than moving one — *Forwarded client identity* — so the total grows to 136 and the first cell to 113: **113 / 5 / 16 / 0 / 0 / 0 / 2 = 136**, recounted the same way on the track-98a tree. Track 98b moves one row — *Authentication middleware* — from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`. It published **114 / 4 / 16** here and in the table above, but that arithmetic decrements `PARTIALLY_IMPLEMENTED` instead of `NOT_IMPLEMENTED`; recounting the same file against the rule here reads 114 / 5 / 15 — the section-versus-table disagreement this paragraph already records for track 96, found again and corrected now rather than carried forward. Track 98c moves one row — *CSRF protection* — the same way, taking it to **115 / 5 / 14 / 0 / 0 / 0 / 2 = 136**, recounted mechanically from the file on the track-98c tree. Tracks 99 and 100 moved three rows under this section without it following: *Response body streaming* and *Streaming / `sendfile`* left `NOT_IMPLEMENTED` for `VERIFIED_IMPLEMENTED` in track 99 (the status table above read 117 / 5 / 12 while this section still said 115 / 5 / 14), and *Streaming request bodies* left `NOT_IMPLEMENTED` for `PARTIALLY_IMPLEMENTED` in track 100. Track 100b carries the last one to `VERIFIED_IMPLEMENTED` now that the HTTP/2 frontend streams too, and the section is recounted from the rows again: **118 / 5 / 11 / 0 / 0 / 0 / 2 = 136** on the track-100b tree. This is the third appearance of the section-versus-table drift (tracks 96, 98b, and now 99–100), always the same way: a row is flipped in the table and this summary is not re-run. Track 101 moved *OCSP stapling / revocation* from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` (the offline CRL and OCSP enforcement of 101a/101b), and this section was re-run with the flip in the same commit. Track 102 did not move a status for *Fuzz target* (it was already verified) but replaced its "compiles" evidence with a sustained campaign, and flipped *Property-based tests* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`; this section was re-run in the same commit: **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136** on the track-102 tree. Track 103 moved no status — the *Secret management* row stays `NOT_IMPLEMENTED` because the track's answer is a documented non-goal — so a re-run of the same rules gives the same **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136** on the track-103 tree; only that row's evidence cell changed. Tracks 104–106 moved no status either (104 made the readiness report a checked live document, 105 and 106 rewrote evidence cells for rows already `VERIFIED_IMPLEMENTED`), and the recount on the track-106 tree still gave **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136**. Track 107 moves *Nested routers / independent sub-apps* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — group-scoped state and a mountable `Router` — so this section was re-run with the flip in the same commit: **121 / 4 / 9 / 0 / 0 / 0 / 2 = 136** on the track-107 tree. Track 108 moves *OpenAPI generation* from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — the document is derived from the registered routes now, not built by hand — so this section was re-run with the flip in the same commit: **122 / 3 / 9 / 0 / 0 / 0 / 2 = 136** on the track-108 tree. Tracks 109–116 moved no status — 109 added the name-resolution gate, 110 and 116 pinned wire contracts on rows already verified, 111 deleted scaffold, 112 and 113 and 114 and 115 changed documents, tools or evidence cells — so the recount on the track-116 tree is the same **122 / 3 / 9 / 0 / 0 / 0 / 2 = 136**, re-derived here by two independent parsers that agree on the same line set, and the claim is checked rather than asserted by diffing every (feature, status) pair in this table against commit 9329a19 (track 108): the pair set was unchanged through track 116. Track 120 moves *Bounded response memory* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — the row's evidence had described the priced answer and named its tests since tracks 74–75, while its status cell was never moved — so this section was re-run with the flip in the same commit: **123 / 3 / 8 / 0 / 0 / 0 / 2 = 136** on the track-120 tree. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:515`
- [decision] ~~**Error detail is dropped, not logged.**~~ **Closed 2026-10-27.** A 5xx still keeps its message off the wire (`aether/src/app.rs:242-247`), but the redacted detail now reaches an optional process-wide reporter — `aether::set_error_reporter`, given `aether::ErrorReport { request_id, status, code, detail }` — under the response's own `X-Request-ID`. The request serial is carried as a task-local around the handler run (`aether/src/serve.rs:990-1001`), so the hot path allocates nothing; the id string is formatted only on the failure path. A type that redacts stays silent until it opts in via `redacted_detail`, and a 4xx is never reported. Pinned by `a_redacted_5xx_detail_reaches_the_reporter_under_the_response_request_id`. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:573`
- [decision] ~~**CSRF middleware.**~~ **Closed 2026-10-29 (track 98c).** Signed double-submit, app-wide: a safe response issues a token the handler renders, an unsafe method must echo it in one header, and every failure is one empty-bodied `403` refused before the handler. A verified bearer token travels in a header and is still not an ambient credential; the cookie-authenticated form is now covered too. What remains absent is binding the token to a server-side session — there is no session store to bind it to, and the HMAC secret is process-wide by design. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:600`
- [decision] WebSocket permessage-deflate (compression is owner-deferred) and subprotocol negotiation — negotiation delivered 2026-10-29 (track 95: `ws_subprotocols`, RFC 6455 §4.2.2 selection, the echoed `Sec-WebSocket-Protocol` line, and `400` when a declared-protocol route cannot meet the client's offer). The graceful close frame on server shutdown was delivered 2026-10-27: a session gets one `1001` going-away frame and ends on it, and only a handler that never returns to `recv` is aborted at a 1 s grace. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:627`

## Decision coverage (verbatim)

### Aether Feature-Completeness Matrix - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:1`

**Status codes** - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:9`

- `cargo test --workspace` — **991 tests, 0 failed, 1 ignored** on the current tree (re-measured
  2026-11-13 on the track-207 tree: 518 in-crate, 452 integration across 30 targets, 21 doc over 15 doc
  runs; the same per-target recount was 474 on 2026-10-23, twice, identical, and the 517 tests added
  since are the slices recorded per track on the map in
  `.project-governance/TRACK_INDEX.md`. The
  2026-10-21 tree measured 455, the four behaviour tests took it to 458, the `101` fix — which
  replaced one pin with a contract test and added a scope test — took it to 459, PROB-0014's
  three tests (two `http2_e2e` wire tests, one `aether` derivation unit test) took it to 462,
  PROB-0008's capacity pricing — three `app.rs` unit tests plus one `scheduling` wire test — took
  it to 466, the two `aether-websocket` idle-deadline tests
  (`silent_peer_is_failed_by_the_idle_deadline`, `a_ping_resets_the_idle_deadline`) took it to
  468, and the response-block price plus the h2 block price plus the handler-error body test —
  three `app.rs` unit tests, one `scheduling`, one `http2_e2e` and one `http_e2e` wire test — took
  it to 474. The recount track 60 published was 488, track 62's three `app.rs` worker-count tests took it to
  491 and track 65's one `app.rs` bind-advice test took it to 492; track 67's one `http2_e2e`
  paced-reader test took it to 493, track 68's four `http2.rs` unit tests — the response-block
  pricing shapes and the refused-upload registration — took it to 497, track 69's six — three
  `transport.rs` classifier tests, two `trie.rs` catch-all-position tests and one `http_e2e`
  HTTP/1.0-upgrade wire test — took it to 503, and track 70's three — two `http_e2e` wire tests and
  one `scheduling` wire test, each driving an over-budget chunked upload over a live socket so the
  413 must arrive rather than merely be written — took it to 506, and track 71's three — two
  `trie.rs` unit tests and one `extractors` wire test, each pinning that a radix `Param` level
  shared by two sibling routes reports each route's own capture name, in declaration order — took it
  to 509, and track 72's four — three `aether-websocket` unit tests and one `scheduling` wire test,
  each driving a session whose peer stops consuming so the write side, not the read side, is what
  releases the slot and the registered buffers — took it to 513, track 73 added none (its work was
  lint-shaped rewrites and markdown), and track 74's thirteen — nine `extensions.rs` unit tests for the
  priced map, one `http2.rs` unit test that calls every body producer this framework has, two
  `extensions_e2e` wire tests that park a live request and read its registration back, one `http2_e2e`
  wire test for the same over h2c — took it to 526, and track 75's one — a `http_e2e` wire test that
  uploads a 1-byte-chunk body up to one payload byte below the connection's wire budget and one byte
  past it, so the served half and the refused half are both measured rather than derived — took it to
  527, and track 83's two — one `error_reporting` wire test that drives four handlers over a live
  socket and proves a redacted 5xx detail reaches the installed reporter under the response's own
  `X-Request-ID`, plus one `diagnostics.rs` doctest that installs a reporter — took it to
  529, and track 84's one — an `http_e2e` wire test that trickles a 4-byte body past a 100 ms
  handler timeout and is served because the receive budget is its own setting — took it to
  530, and track 85's six — two `handler_exec_semantics` wire tests (one cancelling a handler whose
  client earned an RST, one holding a handler that a keep-alive client sits on) plus two
  `http2_e2e` h2c wire tests (a per-stream `RST_STREAM` and a dropped connection) plus two
  `tls_e2e` wire tests (an abrupt TLS departure cancels, a `close_notify` half-close is still
  answered) — took it to 536, and track 86's four — three `aether-websocket` unit tests (a waiting
  session closed with 1001 and its write half shut down, a shutdown that started before the
  upgrade still seen, and a shutdown-closed socket refusing later sends) plus one `http_e2e` wire
  test added alongside the one it rewrote — took it to 540, and track 89's six — five `response_exit`
  wire tests (an error status outside `400..=599` answering `500`, a handler's `X-Request-ID` not
  surviving beside the framework's, every 1xx from a handler refused, the canonical `413` phrase on
  both the handler-error and the head-refusal path, and the config flag gating the header) plus one
  `http2` unit test that names the same `413` phrase — took it to 546, and track 90's three —
  the `aether-runtime` crate's first tests, over a real socket: a request split across two
  reads answered once, two pipelined requests in one read answered twice, and a malformed
  request answered `400` with `Connection: close` — took it to 549, and track 91's five — one
  `aether-openapi` unit test that pins the document's spec-named keys (`operationId`, not the
  Rust field name `operation_id`, which is what the generator emitted until the facade test read
  its own output) plus four `facade_wiring` tests that reach the security and OpenAPI crates
  only through `aether::` (a precomputed HS256 token verified, a token signed with another key
  rejected, the constant-time comparison, the desync audit on an ambiguous and an unambiguous
  head, and a generated OpenAPI document) — took it to 554, track 93 added none (its work was a
  serial guard inside `tests/scheduling.rs`, a test-side change that introduces no test), and
  track 94's eight — five `user_middleware` wire tests (a per-route chain covering one registration
  only, the same chain running inside the app stack and inside its group, a guard whose handler
  never runs, composition with extractors, and a per-route chain agreeing with an empty-prefix
  group) plus two `http_e2e` WebSocket wire tests (a per-route middleware wrapping the upgrade
  request, and a per-route guard refusing the upgrade before any socket is handed over) plus one
  `app.rs` doc test that compiles the guard example — took it to 562, and track 95's nine — four
  `aether-websocket` handshake unit tests (the route's declared order beating the client's, OWS and
  case sensitivity, "no offer" kept distinct from "no match", and a name being echoed only when the
  route declared it) plus five `http_e2e` wire tests (a negotiated name echoed from the route's
  declaration over two connections, a route without a declaration ignoring the offer, an unmatched
  offer refused with `400` while the socket keeps serving HTTP, a client that offers nothing still
  upgraded, and the group registration path negotiating too) — took it to 571, and track 96's
  twenty-one — one `trie.rs` unit test pinning the `Allow` value a target really answers (a `GET`
  route's `HEAD`, a `POST` route's absence of it, `OPTIONS` always, no duplication), seven `csp.rs`
  unit tests for the nonce and hash primitives (a generated token's shape, two draws never equal, a
  clone surviving the original, the source expression carrying its quotes, a token that would break
  out of those quotes refused, and the known SHA-256 of the empty source), six `security.rs` unit
  tests for the policy renderer (a policy without the placeholder emitted verbatim, the placeholder
  substituted, and the expression removed rather than emitted empty when there is no nonce), four
  `http_e2e` wire tests for the generic `OPTIONS` answer and the `Allow` on both a `405` and a
  WebSocket route's refusal, two `http_e2e` wire tests for the nonce (the header and the handler
  rendering the same value, a second response drawing a different one, and no nonce attached when
  the policy names none) and one `app.rs` doc test — took it to 592, and track 97's twelve — seven
  `static_dir` unit tests (a name the resolver would refuse is never listed, the `.br`/`.gz`
  siblings are not entries of their own, a path segment escapes every non-unreserved byte, a
  hostile file name is rendered as text, directories list with a trailing slash and a parent link,
  the root listing has no parent link, and a redirect names the directory once) plus one
  `accepts_identity` unit test (only an explicit `identity;q=0` or a bare `*;q=0` refuses the
  stored representation) plus three `http_e2e` wire tests (`directory_listing_is_opt_in_and_never_widens_the_resolver`,
  `a_directory_with_an_index_page_is_still_that_page`, `precompressed_variants_are_selected_by_accept_encoding`)
  plus one `app.rs` doc test for `static_dir_with_options` — took it to 604, and track 98a's ten
  `forwarded` unit tests plus three `http_e2e` wire tests took it to 617, and track 98b's eight
  `aether-security/src/auth.rs` unit tests, one facade unit test, three `bearer_auth` wire tests
  and two doc tests took it to 631, and track 98c's twenty `csrf.rs` unit tests plus nine
  `csrf` wire tests plus one `enable_csrf` doc test took it to 661. Every
  number comes from the same per-target `test result:` recount, not from a doc; the chain above is
  history). On the track-107 tree the split is
  **420 unit tests** in the crates (four of them the `aether-fuzz` campaign's own tests), **340 integration tests
  across 28 checked-in targets** (`http_e2e` 73 raw-socket wire tests — the
  WebSocket-middleware/upgrade-gate family, which now covers a non-`GET` refused before the chain, a
  hand-built `101` refused with `500`, that refusal's scope, an `HTTP/1.0` upgrade refused with `400`
  before any session starts, a per-route chain on a WS route, a per-route guard refusing the upgrade,
  subprotocol negotiation and its `400` refusal, shutdown sending a 1001 going-away close frame,
  the generic `OPTIONS` answer with its `Allow`, and a CSP nonce reaching both the header and the
  handler; plus the two
  buffer-limit-413
  delivery tests, one where the client half-closes after uploading and one where it neither shuts
  down nor drops its write half, plus one that pins the wire boundary itself — the same 1-byte-chunk
  framing served at 350,879 payload bytes and refused with `413` at 350,880;
  `http2_e2e` 56 (40 when this breakdown was taken, plus three streaming tests in track 99, six
  streamed-request tests in track 100b, six request-target tests in track 106 and one mounted-sub-app state
  test in track 107), whose connections are built three ways — 30 `H2Client::connect` over TLS with ALPN
  `h2`, 22 `H2Client::connect_plain` over cleartext h2c (including the two disconnect-cancellation
  tests), and 4 that hand-frame the socket: the
  preface-only close, the two concurrency-cap tests that share one overflow helper and the
  malformed-`:path` reset test, which reads the raw frame stream for its `RST_STREAM` —
  `scheduler/tests/engine.rs` 21, `extractors` 19, `scheduling` 18, **`nested_routers` 14** (new target,
  track 107), `test_client` 12, `tls_e2e` 12, `streaming` 11, `streaming_request` 8, `csrf` 9,
  `bearer_auth` 3, `sim` 9, `user_middleware` 13, `pump_head_of_line` 8, `handler_exec_semantics` 9,
  **`response_exit` 5**, **`extensions_e2e` 8**, **`facade_wiring` 4**, `memory_reprice` 4,
  `stress` 2,
  `policy_extension` 2, `error_reporting` 1, `connection` 3 in the `aether-runtime` crate, the two property suites — `http/tests/parser_properties.rs` 4 and `router/tests/router_properties.rs` 4 — `secret_rendering` 2 in `aether-security`, and `http_conformance` 7 in track 105)
  and **16 doc tests** over 14 doc runs. Track 102 took the total from 718 to 730: eight property tests in two new targets and four `aether-fuzz` unit tests. Track 103 took it from 730 to 736: one `tls.rs` unit test, two `secret_rendering` integration tests in a new target, and three `compile_fail` doc tests in `aether-security`. Track 105 took it from 736 to 750: five `aether-http` parser unit tests, one `trie.rs` unit test for `for_each_route`, seven raw-socket tests in the new `http_conformance` target, and two `aether/src/http2.rs` host-precedence unit tests replacing the one that pinned the opposite precedence (5 + 1 + 7 + 2 - 1 = 14). Track 106 took it from 750 to 756: six `http2_e2e` wire tests — the server-wide `OPTIONS *` answer over h2, a `*` on a method that is not `OPTIONS`, a `:path` outside the forms RFC 9113 allows, a `CONNECT` answered from the head, and the two `:authority`-over-`Host` tests (6, all integration; the in-crate total is unchanged). Track 107 took it from 756 to 776: four `app.rs` unit tests (the overlay answers its own type and the app the rest, one chain entry for a scope and none for an empty one, the overlay's position in the chain, the copy-on-write container), fourteen `nested_routers` wire tests in a new target, one `http2_e2e` cleartext-h2c mount test and one `Router` doctest (4 + 15 + 1 = 20). Track 108 took it from 776 to 795: four `trie.rs` unit tests for the route listing, six `aether-openapi` unit tests for the derived document, one `router_properties` property test, and eight app-level tests in the new `tests/openapi_derivation.rs` target (4 + 6 + 1 + 8 = 19). Track 109 moved no cargo count at all — its work was a governance tool and the documents it corrected. Track 110 took it from 795 to 814: eleven `http2_e2e` wire tests pinning RFC 9113 §8.1.1 on the request side (eight `RST_STREAM(PROTOCOL_ERROR)` resets for a body that does not match its `content-length`, plus a served pair of agreeing repeats, a served body with no declared length at all, and the streaming-ceiling `413` answered before dispatch), five `http_e2e` raw-socket tests pinning the HTTP/1 half of the same rule (surplus past the declared length framed as the next request, surplus that is not a request refused `400` then closed, OWS padding served, a non-ASCII-padded length refused, a repeated length refused even when it agrees), two `streaming_request` lane tests for the streamed HTTP/1 path, and one `parser.rs` unit test that the buffered body is the promise and not the buffer (11 + 5 + 2 + 1 = 19). At that reading `http_e2e` was 78, `http2_e2e` 67 — the same three ways, 30 `H2Client::connect` over TLS with ALPN `h2`, 25 `connect_plain` over cleartext h2c, and 12 that frame the socket themselves (9 through `handframed`, of which 8 are track 110's shared `lying_length_is_reset` helper, plus the 3 that write raw bytes or share the concurrency-cap helper) — and `streaming_request` 10. That reading supersedes the per-target breakdown above it, which is the
  older one its own parenthesis says so. Track 111 moved no cargo count at all: the two crates it
  deleted carried no `#[test]`, no test target and no doc example, so the totals above are unchanged
  and only the doc-test lane shrank, from 16 runs to 14, because those two crates no longer ask for a
  run. Track 112 moved no cargo count: its work is a PowerShell sweep tool and the two documents
  that name it. Track 113 moved none: prose only. Track 114 took the total from 814 to 843: fifteen unit
  tests in `security/src/cookie.rs` (the name-bound tag, the four refusal shapes, a payload that is not
  UTF-8, an empty secret, a `Debug` that prints no payload), eleven wire tests in a new target,
  `tests/signed_cookies.rs`, and three doctests — two in `aether/src/cookie.rs` and one `compile_fail`
  in `security/src/cookie.rs` (15 + 11 + 2 + 1 = 29). Track 115 took the total from 843 to 848:
  five wire tests appended to `tests/http2_e2e.rs`, which read that same accessor through the HTTP/2
  frontend's own header store — one target's line moved (67 → 72), no target was added, and no unit or
  doc test changed, because track 115 wrote no production code.
  Inside the 112-test `aether` lib total, the per-file split recounted from the files (`cargo test -p
  aether --lib -- --list`, re-run 2026-11-13) is `tls.rs` 26 TLS unit tests (15 of them revocation, and
  one pinning that the derived `Debug` renders no private-key bytes), `app.rs` 31, `extensions.rs` 17,
  `request_body.rs` 5, `transport.rs` 6, `static_dir.rs` 8, `auth.rs` 1, `serve.rs` 1 and `http2.rs` 17
  HTTP/2 unit tests (26 + 31 + 17 + 5 + 6 + 8 + 1 + 1 + 17 = 112). The `http2.rs` seventeen are two
  that pin the header-count clamp at its ceiling, five that translate a request head into the names a
  policy reads (repeated field lines sharing one lowercase key, `:authority` becoming the host, the
  authority beating an explicit `Host`, a host with no authority standing, and a head with neither
  inventing neither), one that refuses a head past the line budget, one drain deadline, six that price
  a response body and its producers (registration by block, the over-budget body sent anyway, sole
  ownership priced by allocation, a slice priced only up to its end, the static/shared/owner-backed
  bodies left unpriced, and `every_body_this_framework_produces_is_a_block_the_budget_can_name`), and
  two refusal-side pins (a dropped upload buffer that stops being registered, and the canonical `413`
  phrase a refusal carries) — 2 + 5 + 1 + 1 + 6 + 2 = 17. Earlier versions of this line said 9 TLS
  unit tests, then 5 `http2.rs` tests, then 10 TLS tests and a 68-test lib total at track 100b, then a
  96-test total reading `app.rs` 21, `transport.rs` 3 and `http2.rs` 15 — each stale when read, not a
  different definition. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:23`

- An independent-client run, 2026-10-20: `cargo run -p aether-tests --example h2_interop_server`
  (certificate minted in memory, nothing written to disk) served to **Node.js 24.18's built-in
  `http2`** (nghttp2 stack, not rustls/h2). Observed: ALPN `h2`, GET/HEAD/POST with body+header+query
  all answered correctly, 4 streams on one connection served concurrently (318 ms wall for one 300 ms
  handler plus three fast ones), a 5 MiB response transferred intact (flow control), 60 field lines
  in one head decoded (HPACK dynamic table), a request head over `max_header_bytes` answered **431**
  while the connection kept serving, and 120 concurrent slow streams all completed — the client
  queued at the advertised stream limit rather than being reset.
  The **SETTINGS** frame is read off the wire, not from a client API: it advertises
  `MAX_CONCURRENT_STREAMS=100` and `MAX_HEADER_LIST_SIZE=8192` and nothing else. `headerTableSize`,
  `maxFrameSize` and `initialWindowSize` reported by an earlier version of this document were that
  client's *assumed protocol defaults*, not values this server sent, and they are recorded here as a
  correction rather than silently dropped. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:174`

  * Raw sockets against the strict port — **3/3 refused**: a cleartext HTTP/1.1 request, a cleartext
    `PRI * HTTP/2.0` preface followed by SETTINGS, and a cleartext connection that says nothing each
    read **0 bytes**, i.e. closed without an answer. The same build on the permissive port answered
    the identical plaintext HTTP/1.1 request with `200 pong`, so the refusal is `require_tls`, not a
    probe artefact. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:199`

  * Hand-framed concurrency check against the cleartext port (python, raw frames — a well-behaved
    client obeys the advertised cap, so this is the only way to test it): 110 HEADERS opened on one
    connection → **100 answered, 10 RST_STREAM with error code 7 (`REFUSED_STREAM`), no GOAWAY**,
    i.e. the overflow is shed per stream and the connection is not punished.
    Re-run notes: the binary is rebuilt from the final tree and each listener mints its own
    in-memory CA, so every run above re-extracts the CA from that process's stdout rather than
    reusing a previous one. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:209`

- **Byte-level bounds (2026-10-21).** Three assertions no well-behaved client can produce, because
  each of them requires the client to ignore what the server advertised, so they are hand-framed:
  opening 105 streams against the advertised `MAX_CONCURRENT_STREAMS=100` answers 100 and resets the
  overflow with `REFUSED_STREAM` (code 7) and no GOAWAY, and the connection still serves the next
  stream (`streams_over_the_advertised_concurrency_cap_are_reset_not_silently_dropped`); 120 field
  lines, small enough to pass the byte bound `h2` enforces, are answered **431** by this frontend's
  own per-line budget and the connection survives
  (`a_header_list_over_the_field_line_budget_is_431`); a POST that stops mid-body and loses its
  peer at the transport leaves **0** bytes of scheduler registration behind
  (`a_peer_that_vanishes_mid_body_leaves_no_registration_behind`). A panicking handler costs one
  stream — 500 on that stream, 200 on the next, same connection
  (`a_panicking_handler_costs_one_stream_and_not_the_connection`). - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:247`

- An earlier raw-socket end-to-end probe against a release build: 86/86 checks covering framing,
  HEAD, routing, 405/Allow, Arabic percent-decoding, JSON errors, compression, CORS,
  chunked uploads, pipelining, panic isolation, static files, conditional GET, oversized and
  malformed requests, and slow-client timeout. The probe lives outside the repository; the
  checked-in suite supersedes it for regression evidence. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:274`

**Aether speaks HTTP/1.1 and HTTP/2, and no HTTP/3.** HTTP/1.1 runs over plaintext and over TLS on
one port; HTTP/2 runs **inside TLS, selected by ALPN `h2`**, on that same port, and **over cleartext
only when the application opts in** with `AetherApp::enable_h2c` (RFC 9113 §3.3 prior knowledge — the
same `ServiceCore`, the same limits, the same memory accounting). Off by default, so an h2c preface
against a server that has not opted in is closed rather than answered in HTTP/1.1 framing.
`Upgrade: h2c` is **not** implemented and is a deliberate non-goal, documented under its own row.
ALPN advertises `h2` then `http/1.1`, so a client that offers only HTTP/1.1 is still served by the
HTTP/1.1 loop. Server push is not implemented. Windows-only verification — see the Linux row in
`PROB-0012`. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:284`

### HTTP/1.1 and framing - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:296`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:298`

| Reject dual `Content-Length` | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Parser tests and live smuggling probes. The two frontends differ on purpose, and track 110 pinned both. HTTP/1 refuses **any** second `Content-Length` line, even one that agrees (`a_repeated_content_length_is_refused_on_http_1_even_when_it_agrees` → `400` and the connection closes), which is stricter than the RFC 9110 §6.3.2.2 "same value is fine" rule and is what keeps a front-ending proxy from ever having a different reading than this server. HTTP/2 follows RFC 9113 §8.2.1: agreeing repeats are served with both values intact (`matching_repeated_content_lengths_are_served_over_h2` reads back `values=["5", "5"]` on a 5-byte body) and a disagreeing pair never reaches the handler — the `h2` crate resets it (`conflicting_repeated_content_lengths_are_reset_over_h2`). That reset is what makes the frontend's own ceiling check safe: it reads the *first* line only, and after the library is done with a request, the first line is the only line a multi-valued one can have | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:306`

| Reject `Content-Length` + `Transfer-Encoding` | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Parser tests; unsupported codings rejected. Over HTTP/1 a `content-length` beside a `transfer-encoding` is a `400`; over HTTP/2 the same combination is a reset stream (`a_content_length_beside_transfer_encoding_is_reset_over_h2`), and a body that overgrows or underfills its declared length is reset whether the promise was digits (`a_non_numeric_content_length_is_reset_over_h2` for `abc`), padded (`a_padded_content_length_is_reset_over_h2` for `" 5 "` — HTTP/1 accepts ASCII padding because httparse trims it, `an_ows_padded_content_length_is_served_on_http_1`, and refuses a non-ASCII one, `a_non_ascii_padded_content_length_is_refused_on_http_1`), or unparseably large (`an_unparseably_large_content_length_is_reset_over_h2`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:307`

| `Expect: 100-continue` | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `HTTP/1.1 100 Continue` written on a complete head with the body still pending; refused for HTTP/1.0; one interim response per request. Track 116 made the field's *list* semantics and the refusal the same on both frontends: commas and repeated field lines are one list (RFC 9110 §5.5), empty elements drop, OWS is trimmed, and the element must equal `100-continue` case-insensitively — `100-continue-x` or a quoted `"100-continue"` is a different expectation, and a list that mixes a supported and an unsupported element is one promise that cannot be met, so it is refused `417` (`E3003`) from the head, above the `max_body_bytes` check it would otherwise trip and before dispatch, so no body byte is ever asked for. `an_unsupported_expectation_is_refused_before_the_body_is_sent`, `a_mixed_expectation_list_is_refused_rather_than_half_answered`, `repeated_expectation_fields_are_one_list`, `an_unmet_expectation_outranks_the_body_budget_it_would_have_breached`, `an_empty_expectation_list_owes_neither_an_interim_nor_a_refusal`, `an_unsupported_expectation_is_refused_on_http_10_too`, `an_expectation_token_that_merely_contains_the_supported_one_is_refused`, `a_websocket_upgrade_cannot_be_built_on_an_unmet_expectation`, `expect_100_continue_is_not_sent_for_10_or_a_complete_request`, `expect_100_continue_is_answered_before_the_body_arrives`, `a_supported_expectation_is_answered_even_on_a_path_with_no_route` on HTTP/1, the same three shapes over HTTP/2 (`an_unsupported_expectation_is_refused_over_http2_from_the_head`, `a_mixed_expectation_list_is_refused_over_http2_too`, `repeated_expectation_fields_are_one_list_over_http2_too`, `a_supported_expectation_earns_an_informational_response_over_http2`, `a_stream_that_already_ended_its_body_earns_no_informational_over_http2`, `an_empty_expectation_list_owes_nothing_over_http2`) because RFC 9110 puts `Expect` in message semantics and RFC 9113 §8.2.3 allows a `1xx` frame, the streamed lane on each frontend (`a_streaming_route_refuses_an_unsupported_expectation_before_dispatch` on HTTP/1, `a_streamed_h2_route_answers_its_expectation_before_it_dispatches` over HTTP/2 — the latter also pinning that a streamed route earns exactly one interim before its first DATA frame) and the legacy runtime loop (`an_unsupported_expectation_is_refused_by_the_legacy_loop`), since a rule that answers `417` on one frontend and `400` on another is two rules. The interim is per request, not per partial read: `a_body_that_arrives_in_pieces_earns_one_interim_not_one_per_piece` sends a head, then three of its ten body bytes, then the rest, and requires one `100` across the three reads that see the same complete head. Capacity still outranks the promise — a head carrying an unsupported expectation whose field count passes `max_headers_count` answers `431`, not `417` (`test_header_count_refusal_outranks_the_expectation_refusal`, whose doc comment names which of the two refusals the shipped sizing actually reaches) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:308`

| HTTP/1.0 request handling | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 1.0 requests parse; close-by-default, explicit keep-alive opt-in (advertised on the response), chunked-on-1.0 rejection and a status line that echoes `HTTP/1.0` are all implemented and wire-tested (including HEAD over 1.0: version echoed, `Content-Length` kept, no payload). The deviation this row used to carry — a WebSocket `101` claiming `HTTP/1.1` to a 1.0 client, "unreachable in practice" — is closed: `allows_upgrade` is a `Version::Http11` test, so a 1.0 upgrade request is refused with `400` framed as `HTTP/1.0` and no session starts (`an_http10_upgrade_request_is_refused_instead_of_switching_protocols`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:311`

| HTTP/2 over TLS | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `aether/src/http2.rs` bridges `h2` 0.4.20 onto the same `ServiceCore` HTTP/1.1 uses (`serve.rs`), reached only when ALPN negotiates `h2`. Ours: the head→`RequestParts` translation (`:authority` folded into `host`, and preferred over a `Host` the client sent), lowercase dedup, per-line budget, one task per stream because `h2::server::Connection` is neither `Clone` nor a `Future` and the accept loop must never await a handler, per-stream memory re-pricing through the scheduler, **releasing receive flow-control credit for every body byte it consumes** (see the defect above: `h2` does not credit a peer when a stream is dropped), response writing with connection-specific fields stripped, `keep_alive_timeout`/`read_timeout`/`receive_timeout`/`request_timeout` enforcement, a handshake bounded by `read_timeout`, and GOAWAY-drain shutdown. Left to `h2`: framing, HPACK, the stream state machine, flow-control *accounting*, PING/SETTINGS, and refusing connection-specific fields on the way in. Verified by 80 tests (`tests/http2_e2e.rs`, the target's `running N tests` and `test result:` lines on 2026-11-04 — the row said 16, then 27, then 29, then 36, then 37, then 40, then 49, then 55, then 56, then 67, then 78, then 79, then 80 as the file grew; the count is re-derived from the target's own `test result:` line, not carried forward). The forms RFC 9112 §3.2 allows a request-target are enforced here too, not only on the HTTP/1 request line: `:path` `*` is the server-wide `OPTIONS` and answers `204` + `Allow`, a `*` on any other method is answered `400` instead of routed, an empty or absolute or slash-less `:path` costs only its stream a `PROTOCOL_ERROR` reset, and a `CONNECT` — which carries no `:scheme`/`:path` at all — is answered `501` from the head, before any wait for a body a conformant client does not send (RFC 9113 §8.3.1, §8.1.1, §8.5). Track 110 made the §8.1.1 half of that sentence measured rather than assumed, and named the division: the request `content-length` promise is enforced by the `h2` receive path before the head reaches this framework — a body whose DATA frames do not sum to the declared length, a non-numeric value, a padded value, two lengths that disagree, a head that ends on `END_STREAM` while its length still promises bytes, an unparseably large length and a `content-length` beside `transfer-encoding` each cost the stream a reset with `PROTOCOL_ERROR`, the connection stays up, and the connection's next request is served — while what this frontend owns is the answer to a length over `max_stream_body_bytes`, which is a `413` before dispatch, and the body it hands the handler. Two served shapes are pinned beside the resets: agreeing repeats, which reach the handler as two values, and a streamed body with no declared length at all and by the independent clients above, which now live in the repository | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:314`

| HTTP/2 over cleartext (h2c), prior knowledge | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED | `AetherApp::enable_h2c` opts the listener into RFC 9113 §3.3 prior-knowledge HTTP/2 over the same port as HTTP/1.1: `transport::establish` recognises the 24-byte preface and returns `Frontend::Http2`, and the identical `ServiceCore` serves it — identical limits, host policy, rate limiting, memory accounting and shutdown. Off by default, and a preface against a server that has not opted in is closed rather than answered in HTTP/1.1 framing, because an h2 client cannot parse a status line (`h2c_answers_a_post_on_a_plaintext_socket_when_enabled`, `h2c_multiplexes_without_stealing_the_port_from_http1`, `a_websocket_route_reached_over_h2c_answers_400`, `h2c_is_still_refused_when_tls_is_required`, `a_cleartext_connection_that_stops_at_the_preface_is_closed`, `streams_over_the_advertised_concurrency_cap_are_reset_not_silently_dropped`, `a_header_list_over_the_field_line_budget_is_431`, `a_peer_that_vanishes_mid_body_leaves_no_registration_behind`; then 20/20 live checks from python-h2, 8/8 from a hand-framed HEADERS probe, and the 2026-10-21 run against the final release binary — 3/3 cleartext connections refused on a `require_tls` port that had `enable_h2c` on, and 1 MiB / 3 MiB flow-controlled uploads answered 200 / 413 — the python-h2 and HEADERS probes there were scratch scripts, not committed and not re-run since 2026-10-21, while the committed `node_h2_interop.cjs` was re-run over cleartext on 2026-10-25). The name is prior-knowledge-only: turning this on cannot open a cleartext door on a port that requires TLS, and it never answers an `Upgrade: h2c` request. **Not implemented and deliberately not planned:** the `Upgrade: h2c` exchange itself — see the next row | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:317`

| HTTP/2 upgrade over cleartext (`Upgrade: h2c`) | NOT_IMPLEMENTED | NOT_IMPLEMENTED | NOT_IMPLEMENTED | A deliberate non-goal, not a gap. RFC 9113 §3.1 deprecates the `h2c` upgrade token and the `HTTP2-Settings` header outright, and RFC 7540 §3.2 requires the *request that asked for the upgrade* to be answered as an implicitly half-closed stream 1 — a state the `h2` 0.4 server does not synthesise, so implementing it means hand-writing the switch over from the HTTP/1 loop. Clients that still send it (old curl, old okhttp) are served cleartext HTTP/2 by prior knowledge instead, which is the path the spec kept | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:318`

### Routing - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:321`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:323`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:324`

| Static routes | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Radix trie tests | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:325`

| Path parameters (`{id}`) | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Param nodes, percent-decoded, tested | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:326`

| Catch-all (`/*filepath`) | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Full-path capture via pointer offset; tests. A catch-all declared before the last segment is refused **at registration** with a panic (`a_non_terminal_catchall_panics_at_registration`): it consumes the rest of the path, so anything declared after it can never match, and the handler would silently run for the whole prefix instead | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:327`

| Precedence: static > param > catch-all | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Backtracking tests | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:328`

| 404 handling | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Unit + live checks | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:329`

| Nested routers / independent sub-apps | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Prefix grouping (`RouteGroup`) plus group-scoped middleware, and — since 2026-10-30 (track 107) — the two halves this row said were missing: a scope of its own state and a mountable sub-app. `RouteGroup::manage` and `Router::manage` register values into the scope's own `AppStateContainer`, which `RequestContext::state::<T>` consults **before** the app container for exactly the types that scope registered and never for the rest (`a_scope_that_does_not_register_a_type_keeps_the_app_value`, `two_groups_can_register_the_same_type_and_answer_for_their_own_routes`), and `Router::new()` collects registrations that `app.mount("/api", router)` or `group.mount("/v1", router)` replays into a scope, so a sub-app carries its own guards, state, `route_stream`, `ws`, `static_dir` and nested `group`/`mount` without knowing where it will be mounted. The scope travels as one synthetic `MiddlewareEntry` at the head of the route's scoped chain, so `serve.rs` is unchanged and a route registered outside any scope pays nothing (`RequestContext::scoped_state` is `None`). Order is app middleware → scope state → scope middleware → handler (`the_chain_order_is_app_then_group_then_router_then_handler`), a nested child shadows its parent per type and keeps the parent's other types (`a_nested_group_shadows_its_parent_and_keeps_its_other_types`, copy-on-write container), `State<T>` resolves the scoped value (`the_state_extractor_resolves_the_scoped_value`), and the same overlay answers over cleartext HTTP/2 (`a_mounted_router_answers_with_its_own_state_over_h2c`). Evidence: 4 unit tests in `aether/src/app.rs`, 14 wire tests in `framework/tests/tests/nested_routers.rs`, 1 in `http2_e2e.rs`, plus a live `Router` doctest; ten injected mutations (overlay ignored, app container consulted first, overlay hiding unregistered types, overlay behind the scope's middleware, child starting a fresh container, scoped chain ahead of the app stack, router actions replayed reversed, `static_dir` dropping the chain, `ws` dropping the chain, a mounted route registered buffered instead of streamed) were each killed by a named test — `a_route_stream_in_a_mounted_router_streams_and_sees_its_state` only joined that list after it was rewritten to assert the streaming shape, because its first version passed with the mutation in place. This row said "no nested state or middleware" while the next row delivered the group middleware — corrected 2026-10-27 (track 88) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:334`

### Request extraction - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:338`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:340`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:341`

| Path parameters | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `param`, `param_parse` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:342`

| Query parameters (raw) | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `query`, `queries` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:343`

| Cookies | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED | VERIFIED_IMPLEMENTED | `cookie()` parser for the raw value; `aether_security::CookieSigner` (2026-11-02, track 114) issues and verifies `base64url(payload).base64url(HMAC-SHA256)` with the cookie name bound into the tag, and `RequestContext::signed_cookie` separates `Present` from `Absent`, `Invalid` and `Ambiguous` (a name carried twice is refused, never resolved by taking one). Proven on both frontends (2026-11-03, track 115): eleven wire tests over HTTP/1.1 in `tests/signed_cookies.rs` and five over HTTP/2 in `tests/http2_e2e.rs` — four of those on cleartext prior-knowledge h2c, one on TLS with ALPN `h2`, and the duplicate-name shapes and the four-stream overlap are h2c-only, so nothing here claims them over TLS. What the HTTP/2 half adds is that frontend's own header store: the issued value must arrive byte for byte as the peer sent it (a separator written `%2E` is refused, not percent-decoded) and a name carried twice must stay refused whichever field shape it arrived in, which is what a store that coalesced repeated fields with a comma breaks — it answers 403 where the accessor must answer 409. **Not encrypted:** the payload is base64url and the client reads it, so this row's remaining half is confidentiality, which signed cookies deliberately do not provide | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:347`

| Streaming request bodies | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | **Both frontends stream** since 2026-10-30 (track 100 for HTTP/1.1 on 2026-10-29, track 100b for HTTP/2 on 2026-10-30): `AetherApp::route_stream` marks a route's handler id in `ServiceCore.streaming_routes`, so each frontend dispatches from the head — before any body byte is needed — into a one-slot lane (`aether/src/request_body.rs`) that `RequestContext::body_stream()` pulls from, while `read_body(max)` reads the lane on a streamed route and the buffered copy everywhere else. HTTP/1.1 (`aether/src/body_pump.rs`) decodes both framings through the one `ChunkedBodyDecoder::stream_feed`, enforces `max_stream_body_bytes` on the whole body (a declared `Content-Length` over it is `413` **before** dispatch, while a declared length over the *buffered* ceiling is not refused on the way - the head applies no ceiling and leaves that decision to the route; a chunked body that crosses it mid-stream fails the read with `BodyError::TooLarge`), bounds the body by `receive_timeout` counted from the head (`BodyError::Timeout`), re-prices the connection's registration at every chunk so the lane's held bytes are charged as they arrive, and answers `Expect: 100-continue` before the body. After the answer `settle()` decides the socket: a body that finished its framing keeps the connection, a finished-with-error or unfinished one closes it (response → FIN → bounded discard) so its unread tail cannot be parsed as a next request. HTTP/2 (`serve_request` branches on the same route set into `serve_streamed` + `Http2Body`) pulls DATA through `RecvStream::poll_data` into the same lane, stops when the lane is full so a handler that stops reading stops crediting the peer, returns capacity with `flow_control().release_capacity` at every frame (so a 256 KiB body crosses the 65,535-byte default window whole), enforces `max_stream_body_bytes` on cumulative payload (a declared `content-length` over it is `413` before dispatch, handler never dispatched), bounds the body by `receive_timeout` (the deadline fails the lane: `BodyError::Timeout` reaches the handler's read, which answers), and re-prices the stream's registration at each chunk. An answered request whose body was not finished is abandoned by dropping the `RecvStream`: `h2` ignores further DATA and returns the capacity to the connection, so the connection serves the next stream — `RST_STREAM(NO_ERROR)` is deliberately **not** sent, because `h2` implements a reset by dropping the stream's queued frames and so destroys the response it is meant to follow. Thirteen socket tests in `tests/tests/streaming_request.rs` (eight when this row was written; track 110 added the pair that stops the lane at its declared length and frames the surplus as the next request, tracks 116-117 added the `100-continue` and receive-timeout lanes, and track 142 added the case where a declared `Content-Length` over the buffered ceiling streams to a route whose streaming ceiling allows it) and six in `tests/tests/http2_e2e.rs` (dispatch before the body, chunked decoded, `413` pre-dispatch, mid-stream `TooLarge`, unread body closes/keeps its stream, small early-answered body keeps the connection, receive timeout `408`, `100`-continue; over h2: dispatch before DATA, whole body across receive windows, pre-dispatch `413`, mid-stream `TooLarge`, unread body keeps the connection, timeout reaching the handler). **Remaining:** `Json<T>`/`Form<T>` read the buffered copy and therefore do not work on a streamed route | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:353`

| Request-scoped extensions/state | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `aether/src/extensions.rs`: a `TypeId`-keyed map boxed on first insert (an unused request allocates nothing — `a_fresh_map_holds_nothing_and_has_not_allocated`), `insert`/`get`/`get_mut`/`remove`, values need not be `Clone` and are not shared (one request has one owner, so nothing is locked). Reached as `RequestContext::{extension, insert_extension, extensions, extensions_mut}` or as the `Extension<T>` argument (which clones, the same constraint Axum's `Extension<T>` carries; a missing value is a 500 rejection, not a handler that runs anyway). 17 unit tests + 8 HTTP/1.1 wire (`tests/extensions_e2e.rs`: middleware→handler, two middlewares on one map, group scoping, no leak between keep-alive requests, and since the pricing track one that registers a declared payload against a live request and releases it, plus one that charges an undeclared value its container while the answer still serves) + 4 HTTP/2 wire (`http2_e2e.rs`: middleware→handler over TLS `h2`, **per-stream** isolation proved with 4 concurrent streams that each hold the chain for 100 ms and must not see each other's value, one-port HTTP/1.1-vs-h2c identical answers, and the same declared megabyte priced against the stream's registration). **Since 2026-10-26 the map is priced** (PROB-0016, item 17): `EXTENSION_ENTRY_MEMORY` + `size_of::<T>()` for every entry, plus the declared heap for those inserted through `insert_extension_sized`, charged against the request's own handler registration. **Remaining limit:** a heap payload nobody declared, one grown in place through `get_mut`, and a `Vec`'s reserved tail stay invisible — the budget cannot see inside an arbitrary `Send + Sync` value unless the inserter says how much it owns. A `WebSocket` handler reads the same map: since PROB-0017 the upgrade request runs its middleware chain before the handshake is validated, so a middleware-stamped value is present in the context handed to the session (`a_websocket_upgrade_runs_the_app_middleware_chain`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:354`

### Error handling - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:365`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:367`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:368`

| Structured error type | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `AetherError` with diagnostics | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:369`

| JSON error responses, escaped | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `serde_json` escaping; live quote/newline check | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:370`

| Canonical reason phrases | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 418 "I'm a Teapot" live check | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:371`

| Panic isolation → 500 | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Handler run inline under `catch_unwind`; `panic = "unwind"`; live panic check, server survives | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:372`

| Access logging | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Opt-in `AetherApp::enable_request_logging(show_timing)` installs the wired `LoggerMiddleware`; it is disabled by default so benchmarks and hot paths stay silent, and `show_timing` appends the handler latency. This row said "`AetherApp` exposes no enable method" while the method and its read site (the `logger.enabled` gate in the response post-process) both existed — corrected 2026-10-27 (track 88). Stated limit: no test captures the logger's stdout; the gate and its formatting are read from code, not asserted on the wire. Track 89 wired the previously dead `AetherConfig::x_request_id` into the response post-process, where the framework's id now displaces any handler-written `x-request-id` instead of appending a second one, and `false` drops the header (`the_request_id_header_follows_the_config_flag`; pinned also by `a_handler_cannot_publish_a_second_x_request_id`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:375`

### Middleware - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:377`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:379`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:380`

| CORS allow-list + preflight | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Origin allow-list, credentials, `Vary: Origin`, preflight validation; live checks | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:381`

| Request logging | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Same feature as the "Access logging" row: opt-in `AetherApp::enable_request_logging(show_timing)`, off by default. This row's "see above" pointed at a finding that was itself stale — corrected 2026-10-27 (track 88) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:384`

| User-defined middleware | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `AetherApp::use_middleware` / `RouteGroup::use_middleware`: `Fn(RequestContext, Next) -> Future<Response>`; registration-order execution, short-circuit support; 13 wire tests in `tests/tests/user_middleware.rs` (eight app-wide/group, five per-route since track 94). Chain composes at registration time, so it wraps routes added afterwards only if they are added afterwards. Since PROB-0017 it also wraps a WebSocket route's **upgrade request** (see the WebSocket section) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:386`

| Host validation | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED (ecosystem) | Opt-in `AetherApp::enable_host_validation(&[…])`: allow-list where `*.example.com` is sub-at-any-depth and never the apex, ports/trailing root dot normalised, scheme/path/userinfo refused, 400 with a body that never echoes the host, applied before routing. Panics on an unparsable entry so a typo cannot silently widen the list. 7 unit + 1 wire test | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:390`

| Authentication middleware | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED (ecosystem) | Opt-in layer `require_bearer(&BearerAuth)`, registered per route, per group or app-wide (delivered 2026-10-29, track 98b): reads every `Authorization` field line and requires exactly one, the `Bearer` scheme case-insensitively (RFC 9110 §11.1) and a `token68` credential (RFC 7235 §2.1); verifies signature and claims with `JwtValidator` and attaches the verified `Principal` (subject plus claims, the claims' heap priced into the request's memory registration) before the handler runs. Zero lines, two lines, another scheme, a malformed credential, a bad signature, an expired token and an `alg` mismatch are one refusal: `401` with `WWW-Authenticate: Bearer error="invalid_token"` and an empty body. 8 unit tests in `aether-security/src/auth.rs`, 1 facade unit test, and 3 wire tests in `tests/tests/bearer_auth.rs` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:391`

### Security - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:393`

| Body budget | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Two quantities, both enforced and both now named on the field (PROB-0028, closed 2026-10-26): the parser bounds the **decoded** body by `max_body_bytes` on both frontends, and HTTP/1.1 refuses earlier against a **wire** budget of `max_header_bytes + max_body_bytes`, because a request's framing and the decoder's copy are both resident until it completes. Declared, chunked cumulative, and exact-limit tests; `a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes` pins the wire boundary with one payload byte of slack (on the defaults, 350 879 served and 350 880 refused), and moves when the guard moves — ±6 bytes on it flips each half of the pair | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:399`

| Slow-client protection | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 5 s per-read idle timeout **and** a total receive deadline set by `max_receive_time`, a setting separate from the handler timeout (`max_request_time`); a trickle client receives 408 and is closed (verified live at an 8 s configured deadline, when the receive budget still reused the handler knob). The same deadline covers body upload, so a very slow large upload is refused only when it exceeds the receive budget. Three shapes, measured on this tree on 2026-11-04: a head or body that keeps arriving is answered 408 inside the budget; a streamed body that stops gets its lane deadline and 408; and a buffered request that stops — a head never finished, a body never started, a body stopped part way, a chunk never closed — is answered `408` with `Connection: close` by the shorter of the 5 s per-read idle timeout and what is left of the receive budget. PROB-0034 recorded the same shapes before the fix as EOFs at 5.005 s with no body byte sent, 5.003 s with three of five, and 5.002 s even at the default 30 s budget; track 117 closed it, and the late-byte shape pins the arithmetic (one byte at 1.1 s of a 1.5 s budget answers at the budget, not after a fresh 1.5 s). An idle keep-alive socket still closes silently because it has no request to answer. Pinned by `a_request_that_stops_arriving_is_answered_408_by_the_receive_budget`, `a_stopped_body_waits_no_longer_than_the_budget_it_started_with` and `an_idle_keep_alive_connection_is_closed_without_an_answer` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:400`

| CSRF protection | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED (ecosystem) | Opt-in app-wide `AetherApp::enable_csrf(CsrfTokens::new(secret, CsrfConfig))`: signed double-submit. A safe response (GET/HEAD/OPTIONS/TRACE, RFC 9110 §9.2.1) that does not already carry a cookie this secret signed issues `aether_csrf=nonce.mac` — 16 random bytes, HMAC-SHA256 over their base64url text, `SameSite=Lax`, `Secure` by default, `Path=/`, no `Domain`, not `HttpOnly` — and puts the same string in the `CsrfToken` extension the handler renders. An unsafe method must echo it in exactly one `x-csrf-token` field; every missing, mismatched, unsigned, duplicated or doubled credential is one `403` with an empty body, refused before the handler runs and without issuing a token. A valid cookie is reused rather than rotated so an already-rendered form keeps working, a planted one is replaced by a freshly signed one, `exempt_prefixes` skips machine endpoints, and no token is issued on a preflight or on a response ≥ 400. 20 unit tests in `aether-security/src/csrf.rs` and 9 wire tests in `tests/tests/csrf.rs` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:403`

| TLS termination | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED | VERIFIED_IMPLEMENTED | `aether/src/tls.rs` on `rustls` + `tokio-rustls`, pinned to the **ring** provider (aws-lc-rs compiles C through cmake and would make Windows support depend on an external toolchain); TLS 1.3 + TLS 1.2, no client auth. `AetherApp::tls` / `tls_from_files` / `tls_from_pem`, optional `require_tls(true)` which closes a plaintext connection instead of answering it. PEM loading rejects an absent key, an encrypted key, and a key that does not match the chain (`CertifiedKey::from_der` SPKI comparison, so `KeyMismatch` is its own error, not a string match). 26 unit tests in `aether/src/tls.rs` (15 of them revocation: six CRL, nine OCSP, and one pinning that the derived `Debug` renders no private-key bytes) + the 15 wire tests in `tests/tls_e2e.rs`, plus live runs against clients that are not rustls: Windows curl/Schannel (built **without** HTTP/2 — `--http2` is refused by that binary) negotiated ALPN `http/1.1` and received `HTTP/1.1 200 OK` through the TLS record on the same port an `h2` client was using, and Python/OpenSSL did the same. Node.js `http2` negotiated `h2` and completed the HTTP/2 exchange over **both TLS 1.3 (`TLS_AES_128_GCM_SHA256`) and TLS 1.2 (`ECDHE-ECDSA-AES128-GCM-SHA256`)** (`examples/h2_interop_server`). Untrusted CA ⇒ curl exit 60; a h2c preface ⇒ immediate EOF until `enable_h2c` opts that listener in | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:406`

| SNI / multiple certificates on one port | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED | VERIFIED_IMPLEMENTED | A `ResolvesServerCert` picks the identity per handshake from a name table; names are normalised (lowercase, trailing root dot, length, IP literals refused) and a hello with an unknown or absent name gets the catch-all rather than a failed handshake. Exactly one catch-all is required at build time, so a table that cannot answer every client hello is refused with an error instead of silently aborting. webpki exposes no public SAN accessor, so names are operator-supplied, never parsed out of the DER (`sni_chooses_the_named_identity_and_unknown_names_use_the_default`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:407`

| OCSP stapling / revocation | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED (ecosystem) | PARTIALLY_IMPLEMENTED (ecosystem) | Offline by design and enforced at load time. `TlsCertSet::with_crl` accepts PEM or DER, verifies the signature with the chain's issuer (the second certificate, or the leaf when self-signed), refuses a stale or not-yet-valid list, and refuses the set when the leaf's serial is listed. `TlsCertSet::with_ocsp` staples a *basic* OCSP response only after proving: the envelope answered `successful`; one `SingleResponse` carries this leaf's serial and this issuer's name and key hashes (SHA-1 or SHA-256, recomputed with ring); that status is `good`; `thisUpdate` is not in the future and a present `nextUpdate` is still ahead; every time field is a GeneralizedTime, never read through asn1-rs' tag-blind accessors; and the signature verifies under the issuer's key or under an issuer-signed responder certificate carrying `id-kp-OCSPSigning`, named by `ResponderID` byKey or byName. Refused material is never stapled. 15 unit tests across both halves (`tls::`: six CRL, nine OCSP); 13 OCSP mutants and five CRL mutants, each rejected by a named test. Not implemented: fetching the response (the operator supplies it) and any refresh task beyond reloading the set | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:409`

| Secret management | NOT_IMPLEMENTED | NOT_IMPLEMENTED | NOT_IMPLEMENTED | **Deliberate non-goal (track 103, 2026-10-30): no wrapper type.** Secrets are constructor arguments — the deployment docs' environment variables — and never fields of `AetherConfig`. What is enforced instead is that the framework never renders one: `JwtValidator`, `BearerAuth` and `CsrfTokens` implement no `Debug` (a `compile_fail,E0277` doc test on each fails if one is added), `CsrfToken`'s `Debug` prints `CsrfToken(<redacted>)`, the request-extension map prints its count and charged bytes but never a value, `BearerError` carries neither a reason nor the credential, and the TLS types' derived `Debug` renders the public chain plus rustls' signing key — whose own `Debug` prints the algorithm only, re-checked from `rustls` 0.23.46's source — pinned by a test that searches the rendering for key-unique windows of the private key in PEM text, DER hex and decimal byte form. Redacting an application's own secret stays the application's job: a wrapper nobody is required to use would be API surface with no guarantee behind it | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:414`

### Timeouts, resources, lifecycle - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:416`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:418`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:419`

| Read timeout | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 5 s default; live slowloris check | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:420`

| Write timeout | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 10 s default around response write | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:421`

| Keep-alive timeout | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 60 s default | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:422`

| Per-handler timeout | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED (ecosystem) | PARTIALLY_IMPLEMENTED (ecosystem) | The handler future is polled inline under a `request_timeout` deadline in a `biased` select; 504 + `Connection: close` on expiry, and the future is dropped at its next await point | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:423`

| Bounded response memory | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | A buffered answer is priced by the block it reserves and released when the write is done; a streamed answer is priced one chunk at a time, so the budget covers what a response actually holds and never its whole length. Since 2026-10-23 the block a serialized answer reserves is charged to the scheduler memory budget before the bytes go to the socket and handed back after the write, so an idle keep-alive socket that once served a 5 MiB answer no longer carries it (three `app.rs` unit tests plus `a_large_answer_is_priced_against_the_memory_budget_without_being_withheld`; the charge is best-effort — a refused budget never withholds an answer the handler already produced). Scope: since 2026-10-24 both emitters price the block behind the answer they write. HTTP/1 charges the buffer the framework owns; HTTP/2 charges the allocation behind the body it hands to the `h2` crate (`price_response_body`, `framework/aether/src/http2.rs:1100`, registered before the response head is queued) and releases it with the stream — pinned by `a_response_body_is_registered_by_its_block_while_the_stream_holds_it`, `a_response_body_over_the_budget_is_sent_anyway` and the wire test `a_reader_that_stops_gets_a_stream_reset_without_killing_the_connection`. The charge is one block per stream and covers only what the stream can be handed back without a copy — measured 2026-10-26 against `price_response_body` on each body shape: a body this stream owns alone is priced by its allocation's `capacity()` and is never copied, a `&'static` body and a block another handle still retains stay at the stream's base (correctly: static bytes are not per-stream heap, and a retained block belongs to its holder's accounting, so pricing it per stream would price one cached allocation once per reader), and a body sliced out of a larger buffer is priced from its first byte to the end of that buffer, so a dropped prefix is the bound that remains. `Bytes::from_owner` is the one real gap in that list: `bytes` reports an owner-backed block as never recoverable, even for its sole handle, so a handler that wraps its own buffer that way keeps heap this budget cannot see and no zero-copy change here can price it (PROB-0027, closed 2026-10-26 on the rule that replaces it — **an HTTP/2 response body is built with `Bytes::from`, never `Bytes::from_owner`**, stated on `IntoResponse` and on `price_response_body`; the framework's own producers — `IntoResponse for String`, `IntoResponse for (u16, String)`, `Response::text_dynamic`, `Response::html_dynamic`, `Response::file`, and the same shape `static_dir`, the embedded-asset route and the compression middleware emit — are pinned priceable by `every_body_this_framework_produces_is_a_block_the_budget_can_name`). `StreamCharge::buffer_set` is set-semantics, so a stream that holds both a request and a response block is priced by the response alone — a deliberate approximation, not a leak. The framework's own error answers no longer keep a dropped request buffer registered: `read_body` re-prices the stream down to its base on every refusal path, where the refused buffer dies. Pinned by `a_body_the_stream_solely_owns_is_priced_by_its_allocation_not_by_a_copy`, `a_body_sliced_from_a_larger_block_is_priced_only_up_to_its_end`, `the_bodies_left_unpriced_are_the_static_shared_and_owner_backed_ones` and `a_refused_upload_stops_registering_the_buffer_it_dropped` (PROB-0023, closed 2026-10-26). A peer that trickles flow-control credit no longer keeps its stream alive for free: a write interval renews the deadline only once it has moved [`MIN_PROGRESS_FOR_RENEWAL`] = 1024 B (`framework/aether/src/http2.rs:980`), so `max_response_time` is also a floor on how slowly a client may consume — ≈102 B/s at the 10 s default — and a trickler is cut with `RST_STREAM(CANCEL)` while the connection survives. Pinned by `a_trickling_reader_is_cut_at_the_deadline_it_cannot_earn`, and by its pair `a_slow_reader_that_earns_every_deadline_finishes_the_whole_body`, which is the half that keeps a legitimately slow long download uncut (PROB-0022, closed 2026-10-25). A stream is priced chunk by chunk and never by its length: HTTP/1 re-prices the connection after every chunk with `reprice_conn_memory` and hands the oversized write buffer back once it is drained (`release_stream_write_buf`), and HTTP/2 sets `StreamCharge` to the block of the chunk in hand and clears it as soon as that chunk is queued (`price_stream_chunk`), so a pause between chunks holds no budget. A static file therefore costs one 64 KiB read, not its size, and the `HEAD`/`304`/`416` answers above cost none. | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:427`

### Static files - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:431`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:433`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:434`

| Serve a byte buffer with MIME type | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `static_file`/`static_asset` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:435`

| Serve from a directory at runtime | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `static_dir`/`static_dir_with_cache`, plus `static_dir_with_options` for the opt-in listing and pre-compressed selection; live checks | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:436`

| MIME detection | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Extension table; tests | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:437`

| Directory listing | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | PARTIALLY_IMPLEMENTED (ecosystem) | Opt-in through `StaticDirOptions::directory_listing` on `static_dir_with_options`; a bare `static_dir` keeps answering `404` for a directory that holds no page, which is what an application that never asked for a listing must keep doing. A directory that holds an `index.html` is that page in either mode — since track 141 from the moment the path resolves to a directory rather than from inside the listing branch, which is where the lookup sat until then and why a default `static_dir` answered `404` for a site's home page; the page is answered at the directory's slash form — since track 149 the slashless form is `301`-ed to it, because a relative reference in `/app` resolves beside the directory while the same reference in `/app/` resolves inside it — and the tree's own root is reachable through a prefix route registered when listing is on or the root holds `index.html` at registration (the catch-all needs one character after the prefix). A directory the tree answers at — with a page or with a listing — reached without its trailing slash is `301`-ed with a `Location` rebuilt from the prefix and percent-encoded segments, and the request's query string is appended after the directory's slash exactly as it arrived (since track 150: decoding then re-encoding it would change what it means, and an empty query publishes no bare `?`); a directory the tree answers nothing at stays `404` rather than redirecting to one, and a listing is `Cache-Control: no-cache`. Entries are filtered to names the resolver will actually serve (no leading dot, no `\`, no `:`, no trailing dot or space, UTF-8) with symlinks skipped and the `.br`/`.gz` siblings folded into their base file; names are HTML-escaped as text and href-escaped so `rock&roll.txt` is both readable and requestable; a listing stops at 10 000 entries and says so. Traversal is unchanged — the listing renders only what `safe_resolve_path` would serve — and the wire test proves `../`, `%2e%2e` and `..%2f` still answer `404`. Pinned by `directory_listing_is_opt_in_and_never_widens_the_resolver`, `a_directory_with_an_index_page_is_still_that_page`, `an_index_page_is_served_when_listings_are_off`, and six `static_dir` unit tests (`a_name_that_cannot_be_served_is_never_listed`, `a_hostile_name_is_rendered_as_text`, `a_segment_escapes_every_byte_that_is_not_unreserved`, `directories_are_listed_with_a_trailing_slash_and_a_parent_link`, `the_root_listing_has_no_parent_link`, `a_redirect_names_the_directory_once`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:442`

| Pre-compressed `.gz`/`.br` assets | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED (ecosystem) | Opt-in through `StaticDirOptions::precompressed`: a request for `app.js` is answered from `app.js.br` or `app.js.gz` when the sibling exists and the client's `Accept-Encoding` selects that coding, with `Content-Encoding` naming it, the base file's MIME type, an `ETag` computed over the bytes actually sent and `Vary: Accept-Encoding` on every answer — the plain one and the `304` included, so a cache never replays one encoding as another. Selection reuses the middleware's single `Accept-Encoding` authority (`select_encoding`, q-values and wildcard, tie to Brotli) rather than a second parser, and `accepts_identity` is its companion: `identity;q=0` or a bare `*;q=0` is answered `406` (with `Vary`) instead of a body the client refused, while naming only other codings still permits the plain file. The sibling is canonicalised and re-checked against the root — a symlinked `app.js.br` cannot point out of the tree — and when listing is on the variants are folded into their base entry. Off by default, so nothing changes for a tree whose siblings are not deliberate. Pinned by `precompressed_variants_are_selected_by_accept_encoding`, `test_accepts_identity_only_refuses_explicit_zero` and the existing `select_encoding` suite | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:444`

### Testing utilities - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:448`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:450`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:451`

| Unit tests | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 518 in-crate tests, re-measured 2026-11-13 on the track-207 tree (`cargo test --workspace`: 991 passed / 0 failed / 1 ignored, incl. 452 integration across 30 targets + 21 doc over 15 doc runs) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:452`

| Integration tests | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | 452 tests across 30 checked-in targets (counted from the per-target `test result:` lines, 2026-11-13, track-207 tree), largest being `tests/http_e2e.rs` (109 raw-socket wire tests), `tests/http2_e2e.rs` (90, five of them the signed cookie read over this frontend, five added by track 125 for the CORS and identity refusals, one added by track 126 for the plain `cookie()` accessor reading a jar a client split across fields, and one added by track 180 for a body source that panics mid-stream and must reset its own stream rather than end it, and two added by track 181 for a streamed body that ends early of, or overruns, the length its head promised), `tests/nested_routers.rs` (14), `scheduler/tests/engine.rs` (21), `tests/scheduling.rs` (24), `tests/extractors.rs` (21), the two property suites (`http/tests/parser_properties.rs` 4, `router/tests/router_properties.rs` 5), `security/tests/secret_rendering.rs` (2), `tests/http_conformance.rs` (7 request-target wire tests), `tests/streaming_request.rs` (13, three of them the streamed declared-length lane), `tests/openapi_derivation.rs` (8 tests reading the document an `AetherApp` derives from its own route table) and `tests/signed_cookies.rs` (11 tests that a cookie the client wrote is not a cookie this server issued, mirrored by five HTTP/2 wire tests inside `tests/http2_e2e.rs`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:453`

| End-to-end wire tests | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `framework/tests/tests/http_e2e.rs`: routing, pipelining, chunked bodies (including one split across reads and one answered by `Expect: 100-continue`), duplicate headers, multipart, static ranges, the opt-in directory listing and pre-compressed static selection, CORS, limits, HTTP/1.0 close-by-default with the version echoed, Host allow-list refusing before routing, 429 + `Retry-After`, panic isolation, timeout, shutdown, WebSocket upgrade/echo/close, and fifteen tests that register a WebSocket route (by `app.ws` or a group `.ws`) *and* install middleware (recounted mechanically from the file: chain runs, refusal before `next` answers, refusal after `next` answers, a post-`next` stall times out at 504, panic maps to 500, a chain forked into `tokio::spawn` still gets the guard's own answer and no handover, an abandoned chain future never starts a session, a guard can neither grant an upgrade by adding headers nor revoke one by removing them (the request header store is read-only), group middleware wraps a group WS route, middleware registered after the route does not wrap it, a non-`GET` refused before the chain (counter, not just `405`), a hand-built `101` refused with `500`, that refusal's scope, a per-route chain wrapping one WS route's upgrade request, and a per-route guard refusing one upgrade), plus shutdown sending a `1001` going-away close frame and the receive loop returning on it, plus a handler that never returns to `recv` still aborted at the shutdown grace | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:454`

| Fuzz target | VERIFIED_IMPLEMENTED | NOT_APPLICABLE | NOT_APPLICABLE | `fuzz/fuzz_targets/http_parse_fuzz.rs` drives a deterministic mutation campaign over `RequestView::parse`, `parse_request_head`, `parse_request`, `awaits_100_continue`, the incremental chunked decoder and both `multipart/form-data` entry points (`MultipartForm::parse_with_boundary`, with the boundary recovered from the body's own opening delimiter line so a mutated form keeps reaching the part loop, and `MultipartForm::parse` through a synthesized `Content-Type`), from 17 committed seeds under `fuzz/corpus/http_parse/`; a panic is saved under `fuzz/artifacts/` and exits non-zero. Run on 2026-11-13 over the track-207 tree (release, seed 20261113): **6 000 640 executions in 120.042 s** (49 988/s), corpus grown from its 17 committed seeds to 2 600 inputs, 2 600 outcome buckets, **0 crashes**; a second run at seed 9001 made 3 391 488 executions in 60.062 s (56 467/s) with 0 crashes; the rate is under half the 2026-10-30 run's because the multipart passes scan the same body three times, which is the cost of the coverage. Run on 2026-10-30 (release, seed 20261030): **16 089 088 executions in 120.006 s** (134 069/s), corpus grown from its 12 committed seeds to 711 inputs, 709 outcome buckets, **0 crashes**. That is the re-run over the track-106 parser, which changed how a request-target is classified; the track-102b run that first closed this row made 15 843 328 executions in 120.011 s, corpus 719 and 717 buckets, also 0 crashes. The oracle was proved to fire: a one-line chunk-boundary mutant (`data.len() - self.pos < 2` dropped) was caught at execution 6 507 with an 8 192-byte artifact; removing the track-130 clamp (`next.delimiter_start.max(cursor)`) makes the committed adjacent-delimiter seed panic at seed replay with `slice index starts at 5 but ends at 3` (exit 1, 0 iterations, artifact saved); and relaxing the empty-name guard makes the oracle's own assert fire at seed replay (`parse_with_boundary: an empty part name was reported as present`). Stated limits: no `cargo-fuzz`, no sanitizer and no coverage instrumentation (buckets hash parse outcomes, not edges), so memory-unsafety still needs ASan on a Linux host | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:455`

| Test client / request builder | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | `aether::test_client::{TestClient, TestRequest, TestResponse}`: real HTTP/1.1 over loopback, request builder, JSON/form helpers, graceful shutdown; 12 wire tests in `tests/tests/test_client.rs` | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:456`

### WebSocket - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:459`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:461`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:462`

| Frame parser | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | RSV/opcode/control-frame/minimal-length rules; 8 parser tests | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:463`

| Client-frame unmasking | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Mask requirement + unmask tests; unmasked client frame gets close 1002 in E2E | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:464`

| User middleware around the upgrade request | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | The upgrade request is dispatched through the route's middleware chain before the handshake is validated, so an app guard stamps `Extensions` the handler reads and a guard's response wins over the upgrade. Fifteen wire tests in `tests/tests/http_e2e.rs` (recounted from the file): `a_websocket_upgrade_runs_the_app_middleware_chain`, `a_middleware_can_refuse_a_websocket_upgrade` (401 + handler never starts + the socket still serves the next request), `a_middleware_that_answers_after_next_refuses_the_upgrade` (403 returned *after* awaiting `next`), `a_middleware_hanging_after_next_times_the_upgrade_request_out` (504 + close, no `101`), `a_panicking_middleware_answers_the_upgrade_request_with_500` (panic before *and* after `next`, both 500), `a_middleware_that_forks_the_chain_still_answers_the_upgrade_request` (the chain is `tokio::spawn`ed and completes with `101` while the guard returns 202 — the client gets 202, no handover), `a_middleware_that_abandons_the_chain_future_refuses_the_upgrade` (dropped future, no session started), `a_middleware_cannot_grant_or_revoke_a_websocket_upgrade` (a guard reads the same store the validator later reads and sees the real handshake fields; a plain `GET` carries none, so it still answers `400`; passing the request through still upgrades), `group_middleware_wraps_the_upgrade_request_of_a_group_websocket_route`, `middleware_registered_after_a_websocket_route_does_not_wrap_it`, `per_route_middleware_wraps_the_upgrade_request_of_its_websocket_route` (a chain bound to one registration, with a sibling route as the control), `a_per_route_guard_refuses_a_websocket_upgrade_before_the_handover` (401 and the handler never starts, then the same route upgrades when the guard is satisfied), `a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain` (`405` + `Allow: GET` with the chain counter still at 0, and a positive control showing an ordinary request does run the chain), `a_hand_built_101_from_a_middleware_is_refused_with_500` (item 18), `a_101_without_a_handoff_is_never_served` (item 18; since track 58 the refusal covers a handler's `101` on an ordinary route too, over both protocols, and track 89 widened it from `101` to the whole informational class at the shared response exit — `every_1xx_from_a_handler_is_refused_not_only_101` pins `103` and `199` answering `500`). This closes PROB-0017, where `app.ws` bypassed the chain and `RouteGroup::ws` dropped the group's own middleware. **Stated limits:** the upgrade proceeds only when the chain hands back the terminal's `101` untouched, so middleware cannot edit that response (item 18), it cannot grant or revoke an upgrade by mutating headers — there is no mutable header store at all (PROB-0005, closed in 0.2: one store behind read-only accessors), so a returned response is the only lever, a guard cannot call `next` twice because `RequestContext` is not `Clone` and `next` consumes it (verified from the type signatures, not from a test — the second call does not compile), and the session after handover is not wrapped by anything | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:466`

| TLS transport (WSS) | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED (ecosystem) | VERIFIED_IMPLEMENTED | `WebSocket<S>` is generic over the transport and the server hands it the type-erased `aether::transport::Stream`, so an upgraded session runs over a rustls socket: TLS handshake, `101`, the RFC accept vector, an echoed frame and a close frame are all verified on one live WSS connection (`websocket_upgrade_and_echo_run_over_tls`). **Breaking API consequence:** the handler signature changed from `WebSocket<tokio::net::TcpStream>` to `WebSocket<aether::transport::Stream>` — explicit annotations are rare and nothing in-workspace or in the downstream probe annotates it, but embedders that do must update the type | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:469`

| Subprotocol negotiation | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED (ecosystem) | PARTIALLY_IMPLEMENTED | `AetherApp::ws_subprotocols` (and `RouteGroup::ws_subprotocols`) declare a route's protocols in its own preference order; `select_subprotocol` applies RFC 6455 §4.2.2 — the first declared name the client also offered is echoed in the `101`, whatever order the client listed it in — and only a declared name is ever echoed, so a client's bytes cannot reach a response header. A client that offers nothing gets the plain upgrade; one that offers protocols and matches none is answered `400` before any session starts, because a client that asked for a subprotocol is required to fail the connection when the `101` names none, so a `101` would only relocate that failure. Routes registered with `ws` declare nothing and ignore any offer, which is the pre-negotiation behaviour. **Stated limits:** the session is not told the selection (the handler knows its route; the raw offer is still in `RequestContext::header`), and a route declares its protocols through `ws_subprotocols` only — there is no separate `ws_with` + protocols combination. Pinned by four unit tests in `websocket/src/handshake.rs` (`selection_prefers_the_routes_declared_order`, `selection_ignores_ows_and_is_case_sensitive`, `no_offer_is_distinct_from_no_match`, `only_a_declared_name_is_ever_echoed`) and five wire tests (`an_offered_subprotocol_is_echoed_from_the_route_declaration`, `a_route_without_a_protocol_declaration_ignores_the_offer`, `an_offer_that_matches_no_declared_protocol_is_refused`, `a_client_that_offers_no_subprotocol_still_gets_the_route`, `a_group_websocket_route_negotiates_its_subprotocol`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:470`

### Developer experience - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:474`

| Feature | Aether | Axum | Actix Web | Evidence | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:476`

|---|---|---|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:477`

| Typed route registration | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Method-specific builders; PATCH supported | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:478`

| Handler macros | NOT_IMPLEMENTED | NOT_IMPLEMENTED | VERIFIED_IMPLEMENTED | Manual closures | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:479`

| OpenAPI generation | VERIFIED_IMPLEMENTED | NOT_IMPLEMENTED (ecosystem) | NOT_IMPLEMENTED (ecosystem) | Reachable at `aether::openapi` since track 91 (2026-10-28) and **derived from the route table** since track 108 (2026-10-31): `AetherApp::openapi_spec(title, version)` enumerates every registration the application carries through `RadixRouter::route_listing`, which rebuilds each declared template with that route's own capture names, and `OpenApiSpec::from_routes` emits an OpenAPI 3.1.0 document — one path item per path with a lowercase verb key per method, a `required` path parameter for every `{slot}` and every `*catch-all`, and `operationId`s that stay unique when two paths sanitise alike. A `RouteGroup` or an `AetherApp::mount` contributes its prefixed routes, a `static_dir` appears as the catch-all it registers (plus the `{prefix}` route the tree also registers when it lists or its root ships an `index.html`), and a `ws` registration carries the `101` plus the `400`/`426` refusals the framework actually answers instead of a `200` it never sends. The output is a function of the route table, not of the order it was written in: the listing sorts and the generator sorts again. **Stated limits:** the document claims only what a registration proves — a registration records a method, a path template and a handler id, no request or response type, so an operation carries a status and no schema; `HEAD` and the generic `OPTIONS` answer are produced by the framework without a registration, so they are not listed; and two `Method::Custom` routes on one path collapse into one operation, because the verb map keys by method name. Pinned by seven `aether-openapi` unit tests (`the_document_uses_the_specs_field_names`, `a_catch_all_is_derived_as_a_path_parameter`, `the_derived_document_does_not_depend_on_input_order`, `operation_ids_are_unique_when_two_paths_sanitise_alike`, `a_websocket_registration_answers_the_upgrade_and_its_refusals`, `nothing_in_a_derived_document_claims_a_body_schema`, `a_malformed_slot_declares_no_parameter`) and eight app-level tests in `framework/tests/tests/openapi_derivation.rs` (`the_document_covers_every_route_the_app_registered`, `a_shared_dynamic_level_is_named_per_route`, `a_group_and_a_mount_contribute_their_prefixed_routes`, `a_static_dir_is_listed_as_the_catch_all_it_registers`, `a_websocket_route_carries_the_upgrade_instead_of_a_twenty`, `the_document_omits_the_answers_that_have_no_registration`, `the_document_is_the_same_whatever_order_the_routes_were_registered_in`, `the_derived_json_carries_the_specs_keys`) | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:480`

| Environment configuration | VERIFIED_IMPLEMENTED | PARTIALLY_IMPLEMENTED | PARTIALLY_IMPLEMENTED | Seven `AETHER_*` variables, strict parsing; `workers` sizes the runtime when `AetherApp::run` builds it (track 62), and the banner prints the active count, not the requested one | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:481`

| README / docs accuracy | PARTIALLY_IMPLEMENTED | VERIFIED_IMPLEMENTED | VERIFIED_IMPLEMENTED | Root README was an unrelated AI Studio template; corrected during this audit. The live set is now checked mechanically on four axes. `cite_check.py` pins 123 citations over 71 spans in 17 live documents across root `docs/` and the teaching set in `framework/docs/` (track 92 extended it: 27 citations over 24 spans, 10 coordinates corrected and a comma-separated pair of error-code lines in `core/src/error.rs` rewritten as two citations; track 98c added the five CSRF spans its two sections name; track 104 made `PRODUCTION_READINESS_REPORT.md` a live document and pinned the five spans its maintained sections name), and since track 109 (2026-10-31) the same gate also reads the names those documents assert: it indexes the product's own sources and resolves every code span in all 28 live documents — re-counted 2026-12-19 on this tree at 395 qualified and 1491 bare names, 39 mentions sheltered by 32 per-document reasons, 10 attributed to another crate, 1 design document exempted as a proposal, 0 findings. It found one real phantom the coordinates could not see: the Arabic error-handling guide promised a production answer carrying code and error_id, while the answer this tree builds carries error and code and the workspace declares no error_id anywhere — and that sentence's own citation was green the whole time. Neither README was read by any gate before track 109; both are now, but its loudest claims re-measured true here: 991 / 0 / 1, 16 workspace crates, and the per-suite breakdown the root page prints. `evidence_check.py` fails a document that cites a path outside the repository, and a test asserts the two document gates read an identical corpus (33 → 37 documents). The `counts` gate (tracks 119-120) holds every printed suite, citation and status figure to the run that wrote the log, in six live documents with this matrix among them. The gate cannot shelter itself: only sources under `framework/` are API evidence, because the first version harvested the tool's own comments and turned six genuine review records into false stale-exception findings. Still `PARTIALLY_IMPLEMENTED`, for two stated reasons: the eight dated records keep their wrong numbers behind a `cite-check: snapshot` marker and a superseded banner on purpose, because rewriting a historical report makes it a different report; and a name that exists is not a claim that is true — the pass proves a document does not invent an API, not that its prose describes behaviour. Measured and re-worded 2026-10-27 (track 88), coverage extended 2026-10-28 (track 92), names added 2026-10-31 (track 109), counts added 2026-11-04 (track 119), and since 2026-11-07 (track 161) the figure a sentence derives is read beside the total it derives from, so a delta that is no longer true is a finding and not a silent survivor | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:485`

### Status count (Aether only) - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:499`

| Status | Rows | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:501`

|---|---| - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:502`

| VERIFIED_IMPLEMENTED | 123 | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:503`

| PARTIALLY_IMPLEMENTED | 3 | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:504`

| NOT_IMPLEMENTED | 8 | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:505`

| BROKEN | 0 | - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:506`

The totals are the literal row counts in the table above — every five-column `| Feature | Aether | … |`
row, with `cells[1]` taken as the status word before its first parenthesis. Recounted 2026-10-29 by
stripping only the outer pipes and requiring exactly five cells, skipping the header and separator
rows. **The first recount of this ticket read 104 / 9 / 19 / 0 / 0 / 0 / 2 = 134 at `f3b1e02` and
`cba12f1`, and that was a tool artifact, not a drift in the table.** The `awk` used required exactly
seven pipe-delimited fields, and one table row — *HTTP/2 over TLS* — had lost its closing `|`, so it
split into six fields and was silently dropped; 134 was one row short. The same day's second pass,
run in Python against the rule stated above, reads **105 / 9 / 19 / 0 / 0 / 0 / 2 = 135** on
`f3b1e02`, on `cba12f1` and on the commit before this track, and 134 rows (100 / 10 / 19 / 3 / 2) on
`e60eca7` and 135 (102 / 8 / 19 / 4 / 2) on `72459e6`, so the published table was right and no
track-88/91 arithmetic is implicated. The row has been given its closing pipe in this track so both
parsers agree. Track 94's changes are two rows moved from `PARTIALLY_IMPLEMENTED` to
`VERIFIED_IMPLEMENTED` — *Per-route middleware/guards* and *Per-route middleware*, now that
`route_sync_with`, `route_async_with` and `ws_with` exist with wire tests — so 105 / 9 becomes
107 / 7 and the total stays 135. Track 95 moves one more row the same way — *Subprotocol
negotiation*, now that `ws_subprotocols`, `select_subprotocol` and the echoed `101` line exist —
taking it to 108 / 6 / 19. Track 96 moved *Automatic OPTIONS / CORS preflight* and *CSP* the same
way in code and in `.project-governance/notes/2026-10-21-improvement-register.md`, but this count
was left at 108 / 6 / 19, so for one track the section and the table it summarises disagreed — the
same defect class the register's B11 records, found here while recounting (the file itself read
110 / 5 / 18 at track 96's tree). Track 97 moves the two rows it implemented — *Directory listing*
and *Pre-compressed `.gz`/`.br` assets* — from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`, so the
table read **112 / 5 / 16 / 0 / 0 / 0 / 2 = 135**, recounted mechanically from the file with
the rule above on the track-97 tree. Track 98a adds a row rather than moving one — *Forwarded
client identity* — so the total grows to 136 and the first cell to 113: **113 / 5 / 16 / 0 / 0 /
0 / 2 = 136**, recounted the same way on the track-98a tree. Track 98b moves one row —
*Authentication middleware* — from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`. It published
**114 / 4 / 16** here and in the table above, but that arithmetic decrements
`PARTIALLY_IMPLEMENTED` instead of `NOT_IMPLEMENTED`; recounting the same file against the rule
here reads 114 / 5 / 15 — the section-versus-table disagreement this paragraph already records
for track 96, found again and corrected now rather than carried forward. Track 98c moves one row —
*CSRF protection* — the same way, taking it to **115 / 5 / 14 / 0 / 0 / 0 / 2 = 136**, recounted
mechanically from the file on the track-98c tree. Tracks 99 and 100 moved three rows under this
section without it following: *Response body streaming* and *Streaming / `sendfile`* left
`NOT_IMPLEMENTED` for `VERIFIED_IMPLEMENTED` in track 99 (the status table above read 117 / 5 / 12
while this section still said 115 / 5 / 14), and *Streaming request bodies* left
`NOT_IMPLEMENTED` for `PARTIALLY_IMPLEMENTED` in track 100. Track 100b carries the last one to
`VERIFIED_IMPLEMENTED` now that the HTTP/2 frontend streams too, and the section is recounted from
the rows again: **118 / 5 / 11 / 0 / 0 / 0 / 2 = 136** on the track-100b tree. This is the third
appearance of the section-versus-table drift (tracks 96, 98b, and now 99–100), always the same
way: a row is flipped in the table and this summary is not re-run. Track 101 moved *OCSP stapling /
revocation* from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` (the offline CRL and OCSP
enforcement of 101a/101b), and this section was re-run with the flip in the same commit.
Track 102 did not move a status for *Fuzz target* (it was already verified) but replaced
its "compiles" evidence with a sustained campaign, and flipped *Property-based tests*
from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED`; this section was re-run in the same
commit: **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136** on the track-102 tree. Track 103 moved no status — the *Secret management* row stays `NOT_IMPLEMENTED` because the track's answer is a documented non-goal — so a re-run of the same rules gives the same **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136** on the track-103 tree; only that row's evidence cell changed. Tracks 104–106 moved no status either (104 made the readiness report a checked live document, 105 and 106 rewrote evidence cells for rows already `VERIFIED_IMPLEMENTED`), and the recount on the track-106 tree still gave **120 / 4 / 10 / 0 / 0 / 0 / 2 = 136**. Track 107 moves *Nested routers / independent sub-apps* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — group-scoped state and a mountable `Router` — so this section was re-run with the flip in the same commit: **121 / 4 / 9 / 0 / 0 / 0 / 2 = 136** on the track-107 tree. Track 108 moves *OpenAPI generation* from `PARTIALLY_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — the document is derived from the registered routes now, not built by hand — so this section was re-run with the flip in the same commit: **122 / 3 / 9 / 0 / 0 / 0 / 2 = 136** on the track-108 tree. Tracks 109–116 moved no status — 109 added the name-resolution gate, 110 and 116 pinned wire contracts on rows already verified, 111 deleted scaffold, 112 and 113 and 114 and 115 changed documents, tools or evidence cells — so the recount on the track-116 tree is the same **122 / 3 / 9 / 0 / 0 / 0 / 2 = 136**, re-derived here by two independent parsers that agree on the same line set, and the claim is checked rather than asserted by diffing every (feature, status) pair in this table against commit 9329a19 (track 108): the pair set was unchanged through track 116. Track 120 moves *Bounded response memory* from `NOT_IMPLEMENTED` to `VERIFIED_IMPLEMENTED` — the row's evidence had described the priced answer and named its tests since tracks 74–75, while its status cell was never moved — so this section was re-run with the flip in the same commit: **123 / 3 / 8 / 0 / 0 / 0 / 2 = 136** on the track-120 tree. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:515`

### Correctness / security - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:572`

1. ~~**Error detail is dropped, not logged.**~~ **Closed 2026-10-27.** A 5xx still keeps its
   message off the wire (`aether/src/app.rs:242-247`), but the redacted detail now reaches an
   optional process-wide reporter — `aether::set_error_reporter`, given
   `aether::ErrorReport { request_id, status, code, detail }` — under the response's own
   `X-Request-ID`. The request serial is carried as a task-local around the handler run
   (`aether/src/serve.rs:990-1001`), so the hot path allocates nothing; the id string is formatted only
   on the failure path. A type that redacts stays silent until it opts in via `redacted_detail`,
   and a 4xx is never reported. Pinned by
   `a_redacted_5xx_detail_reaches_the_reporter_under_the_response_request_id`. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:573`

2. ~~**Separate receive deadlines.** The total receive deadline currently reuses
   `max_request_time` (also the handler timeout), so a legitimately slow large upload and a
   slow handler share one budget. A dedicated header/body timeout setting is preferable.~~
   **Closed 2026-10-27 (track 84).** `max_receive_time` (`AETHER_MAX_RECEIVE_TIME_SECS`) now
   bounds the HTTP/1 receive phase and the HTTP/2 body deadline, while `max_request_time` bounds
   handler execution only. Pinned in both directions by
   `slow_trickle_receives_408_within_the_total_receive_deadline` and
   `a_slow_upload_is_not_bounded_by_the_handler_timeout`. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:582`

3. ~~**Client-disconnect cancellation.** A handler is not cancelled when its client goes away.~~
   **Closed 2026-10-27 (track 85).** A running handler is now aborted when its peer is observably
   gone: HTTP/1 on an RST (plaintext) or rustls's end-without-`close_notify` (TLS), HTTP/2 on a
   per-stream `RST_STREAM` or a dead connection. A clean EOF/half-close stays answerable by design
   (RFC 8446; `a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes` is the contract),
   and is still detected at write time. Pinned in all three protocols by
   `client_disconnect_cancels_the_running_handler`, `a_stream_reset_cancels_the_running_handler_and_keeps_the_session`,
   `a_dropped_h2_connection_cancels_its_running_handlers`, `a_tls_client_that_leaves_cancels_the_running_handler`,
   and in the not-gone direction by `a_pipelined_request_does_not_look_like_a_disconnect`,
   `a_client_that_stays_connected_is_not_cancelled` and `a_tls_client_that_half_closes_still_gets_its_response`. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:590`

4. ~~**CSRF middleware.**~~ **Closed 2026-10-29 (track 98c).** Signed double-submit, app-wide: a
   safe response issues a token the handler renders, an unsafe method must echo it in one header,
   and every failure is one empty-bodied `403` refused before the handler. A verified bearer token
   travels in a header and is still not an ambient credential; the cookie-authenticated form is now
   covered too. What remains absent is binding the token to a server-side session — there is no
   session store to bind it to, and the HMAC secret is process-wide by design. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:600`

### Feature completeness - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:607`

5. HTTP/3 (a new connection engine: QUIC + `quinn`, no TLS-in-crate path applies). HTTP/2 is
   delivered over TLS by ALPN (2026-10-20) and over cleartext by opt-in prior knowledge
   (2026-10-21, `AetherApp::enable_h2c`); what remains inside HTTP/2 is server push, which RFC 9113
   §10.8 deprecates, and the `Upgrade: h2c` exchange, which RFC 9113 §3.1 deprecates and this
   project declines for the reasons on its row. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:608`

6. ~~HTTP/2 request-body streaming.~~ **Delivered on both frontends** (2026-10-29 HTTP/1.1,
   2026-10-30 HTTP/2): HTTP/1.1 in
   track 100 (`route_stream`, `RequestContext::read_body`, a per-chunk memory registration,
   `max_stream_body_bytes`, a receive deadline and the close-on-unread rule), HTTP/2 in track
   100b (`serve_streamed` + `Http2Body`: dispatch from HEADERS, DATA pulled into the same lane,
   flow-control credit per frame, the same ceiling and deadline, and an unread body abandoned by
   dropping the `RecvStream` so the connection survives). - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:613`

7. Custom and per-route middleware API (**delivered** 2026-10-18: app-wide and group-scoped
   `use_middleware` with `Next`-continuation composition; the dedicated single-route form —
   `route_sync_with`, `route_async_with`, `ws_with` — delivered 2026-10-29, track 94). - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:620`

8. Typed extractors (delivered 2026-10-18: `Path`/`Query`/`Json`/`Form`/`State`) and
   request-scoped extensions (delivered 2026-10-21: `Extensions` type-map, `RequestContext`
   accessors, `Extension<T>` extractor, proven per-stream over HTTP/2 and non-leaking across
   keep-alive requests). - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:623`

9. WebSocket permessage-deflate (compression is owner-deferred) and subprotocol negotiation —
   negotiation delivered 2026-10-29 (track 95: `ws_subprotocols`, RFC 6455 §4.2.2 selection, the
   echoed `Sec-WebSocket-Protocol` line, and `400` when a declared-protocol route cannot meet the
   client's offer). The graceful close frame on server shutdown was
   delivered 2026-10-27: a session gets one `1001` going-away frame and ends on it, and only a
   handler that never returns to `recv` is aborted at a 1 s grace. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:627`

### Performance (only after measurement) - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:634`

10. Remove per-request header `HashMap` construction and body copy where handlers do not need
    them; re-measure before/after at several concurrency levels. Do not assume zero-copy wins
    end-to-end. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:635`

11. Arena integration, *if* profiling shows allocator time in the request path. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:638`

12. ~~Run the fuzz target for a sustained period.~~ **Closed 2026-10-30 (track 102b).**
    The in-repo runner completed 15 843 328 executions in 120.011 s at seed 20261030
    (12 seeds, corpus 719, 717 outcome buckets, 0 crashes) and caught a deliberately
    injected chunk-boundary panic at execution 6 507. Track 106 re-ran it over its own
    parser change: 16 089 088 executions in 120.006 s, corpus 711, 709 outcome buckets,
    0 crashes. It is outcome-guided, not coverage-guided, and it does not replace ASan on
    a host that has one. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:639`

### HTTP/2 follow-ups (found while verifying the protocol stage, 2026-10-21) - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:647`

13. ~~**Two enforced limits are not operator-configurable.**~~ **Closed 2026-10-22.**
    `max_concurrent_streams` and `max_headers_count` are fields of `AetherConfig` (and env
    variables `AETHER_MAX_CONCURRENT_STREAMS` / `AETHER_MAX_HEADERS_COUNT`), and
    `with_config`/`apply_config` now derive `ServerLimits` from one shared function instead of two
    hand-written field copies. The wire tests pin each bound twice: once as the default it
    produces and once as a number only a configured field can produce
    (`a_concurrency_cap_set_through_the_config_is_advertised_and_enforced` reads the advertised
    `SETTINGS_MAX_CONCURRENT_STREAMS` off the wire, `a_field_line_budget_set_through_the_config_is_the_number_it_counts`
    checks the 431 boundary at the configured line count). `AetherApp::with_limits` was not added:
    the configuration object already is that setter, and a second one would be a second
    derivation to keep in sync. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:648`

14. **This server advertises receive windows and does not tune them.** `http2::builder` sets
    `MAX_CONCURRENT_STREAMS` and `MAX_HEADER_LIST_SIZE` only, so `h2`'s defaults apply: a 64 KiB
    stream window and a 64 KiB connection window. Credits are now released as bytes arrive, so
    uploads of any size work; a larger advertised window would trade memory (each stream may hold
    that much unacknowledged data) for fewer round trips. No measurement of that trade exists yet,
    which is why the numbers were not changed. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:659`

15. **A connection whose peer goes silent after GOAWAY costs the drain bound.** Graceful shutdown
    sends GOAWAY and `h2` closes the connection once its streams end, but a hand-framed client that
    neither closes nor resets its refused streams keeps the accept future pending until the 30 s
    drain bound fires. Bounded, not a hang, and it is why `streams_over_the_advertised_concurrency_cap_…`
    ends its own connection before stopping the server. A per-peer connection bound does not exist
    either: `max_connections` is global, and no code counts connections per address. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:665`

16. **Lints and format are both gated as of 2026-10-26.**
    The two sentences this item used to lead and close with — "the build is not warning-gated" and
    "there is no `-D warnings` gate, so 'clippy clean' is not a claim this matrix makes" — are retired.
    `cargo clippy --workspace --all-targets -- -D warnings` exits **0** on the 2026-10-26 tree
    (track 73 slice 2, three commits, 28 files). Five lints were refused rather than fixed, each as
    `#[expect(lint, reason = …)]` naming its cost: `ServeOutcome`'s and `Stream`'s
    `large_enum_variant` (boxing costs an allocation per upgrade / per connection), the CORS preflight
    `collapsible_if` (a 30-line commented block re-indented for style), the router's 8-argument
    `search`, and `safe_resolve_path`'s `Result<_, ()>` — the last one is the only refusal whose
    alternative is user-visible, so it is on the breaking-changes list, not in a lint commit. Because an
    unfulfilled `#[expect]` is itself a warning, the green run proves all five are still earned; the
    gate is green *with* its exceptions named, not silenced.
    History, kept because the method is the point: the 2026-10-21 lib-scope reading was 39 warnings
    (13 `aether`, 9 `aether-http`, 7 `aether-middleware`, 4 `aether-security`, 3 `aether-router`,
    2 `aether-scheduler`, 1 `aether-validation`), counted from the per-target `generated N warnings`
    summaries — counting `warning:` lines over-counts (46) because each summary is itself a `warning:`
    line, and `cargo clippy -p aether --all-targets` printed 41 for 34 unique warnings because lib and
    lib-test duplicate sites. Those two figures were both real, of differently scoped runs; that was
    the whole of the earlier "41 could not be reproduced" note. Scope cut both ways: until 2026-10-22
    `--all-targets` did not merely warn, it **failed** on
    `clippy::unused_io_amount` at [`framework/tests/tests/tls_e2e.rs`](../tests/tests/tls_e2e.rs) — a
    deny-by-default *correctness* lint, because a single-byte TLS read loop discarded the returned count.
    Pinned as `git show 907dfcd^:framework/tests/tests/tls_e2e.rs`, whose line 452 reads
    `tls.read(&mut byte)` (the bare `git show HEAD:` form stopped reproducing once `907dfcd` landed the
    `read_exact` fix; replaced 2026-10-23), it was test code only and `cargo test` passed regardless
    because rustc does not run the lint. And every per-crate row above was scoped to one crate or one
    target, which is why none of them listed the `security` (8), `validation` (2) or `aether-tests` (23)
    records that the workspace `-D warnings` run found and closed.
    The invariant-not-a-coordinate rule still holds, and here it bit: `cargo clippy -p aether 2>&1 |
    grep "serve.rs"` was the re-runnable check that no lint fell in the WebSocket upgrade branch. On the
    2026-10-26 tree it prints nothing, because the crate has no warnings left — the answer that claim
    kept converging on, reached by removing the warnings rather than by re-checking their coordinates.
    The line numbers cited for it (87/192/445/461, branch spanning 239–346) are dated readings of a tree
    that no longer exists; none of the shifts they tracked ever changed the answer, which is exactly why
    this matrix does not treat a coordinate as evidence.
    Format is gated now too, and not by a sweep. `cargo fmt --all -- --check` exits **0** with zero
    diff blocks on the 2026-10-26 tree, after seven per-crate batches (leaf crates, router +
    websocket, http, middleware, `aether`, scheduler, the e2e test package — `63b6326..e7644b9`)
    instead of the one unreviewable repo-wide commit this item refused. The readings it closed are
    kept as the dated readings they are: 574 hunks across 66 files on 2026-10-23, 567 on 2026-10-22,
    558 before the behaviour-test and `101` slices, 570 / 65 after track 72, 560 / 65 after track 73
    slice 2. Two things the green run does **not** buy. There is no CI in this repository, so the gate
    is a command, not an enforcement: the next slice can re-introduce drift and only a re-run finds it,
    and the reading is rustfmt-version-dependent (`rustfmt 1.9.0-stable`, no `rustfmt.toml`, so every
    default is this toolchain's). And reformatting moves line numbers: every coordinate the batches
    shifted had to be re-derived in the docs that cite them as current code — `ACTIX_FAIR_COMPARISON.md`
    F1 and F4–F7, this matrix's `price_response_body` / `MIN_PROGRESS_FOR_RENEWAL` row, and
    `PRODUCTION_READINESS_REPORT.md`'s bodyless-`1xx` row — while the dated records in
    `.project-governance/` and the perf-baseline snapshots were deliberately left holding the
    coordinates of the trees they measured. That is the invariant-not-a-coordinate rule applied to the
    docs themselves: a coordinate says when it was true, and after a formatting change "when" moved. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:671`

17. ~~Extension payloads are not priced by the memory budget.~~ **Closed 2026-10-26 (PROB-0016).**
    The scheduler already accounted for a connection, its streams, socket buffers, request bodies and
    the block a response reserves; a value a middleware inserted was not counted, so a request could
    hold unreported memory. It is now: every entry costs
    `EXTENSION_ENTRY_MEMORY` (160 B) plus `size_of::<T>()` unconditionally, and an inserter that holds
    a heap allocation declares it with `Extensions::insert_sized` /
    `RequestContext::insert_extension_sized(value, owned_heap)` so the budget registers that too. The
    charge rides the request's own handler registration (attached in `dispatch`, released with the
    request), and a refused grow registers nothing while the answer is still served — best-effort, like
    `price_response_body`, and counted in `metrics.memory_shed`. The 160 B is measured, not chosen:
    `framework/docs/perf-baseline/extensions_pricing-2026-10-26.rs` reports the map the framework builds
    (`Entry` = boxed value + two `u64` price fields, 32 B) at 264 B for its first entry (48 B boxed map +
    table + slot) and ~148 B marginal per further entry (16 entries 2 492 B). It reports the pre-pricing
    shape (200 B first, 1 724 B at 16, ~101 B marginal) in the same run because that is where the draft
    constant — 128 B — came from, and the draft under-priced the shape that actually shipped: the entry
    gained its price fields in the same track that measured them, so the constant was re-derived before
    it was committed. The same probe is why the cheaper "charge the map's capacity" option was refused —
    capacity is ~148–264 B/entry while one parsed JSON document retains 6.78–8.00× the bytes it was
    parsed from (2 MiB in, ~14 MB held).
    What stays unpriced, stated: heap nobody declared, growth through `get_mut`, and a `Vec`'s reserved
    tail beyond its length. See the "Request-scoped extensions/state" row and
    `PRODUCTION_READINESS_REPORT.md` §16. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:722`

### WebSocket (found while wiring middleware into the upgrade request, 2026-10-21) - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:745`

18. **A `101` is outside the response pipeline.** The upgrade request now runs its middleware
    chain, and the chain's *status* decides what happens: only the terminal's `101` handed back
    untouched proceeds to the handshake, so a guard that refuses before `next` or replaces the
    answer after awaiting it gets that response served (403, 500, 504 — all wire-tested). The same
    rule is the whole story for exotic chain shapes: a guard that moves `next(req)` into
    `tokio::spawn` (or races it with `select!`) can let the chain complete with `101` internally and
    still answer the client with its own 202, and a guard that builds the chain future and drops it
    is answered with its own 503 — both pinned by
    `a_middleware_that_forks_the_chain_still_answers_the_upgrade_request` and
    `a_middleware_that_abandons_the_chain_future_refuses_the_upgrade`. The mechanism behind both is
    worth stating exactly, because the obvious explanation is wrong: calling `next` records the
    request *synchronously* (the terminal's closure body does it before returning its future), so a
    dropped chain future still fills the handover slot. What authorizes a handover is not reachability
    of the terminal but the **status the chain returns**, and that is why the guard is a status
    identity check rather than a flag. It was measured, not assumed: replacing it with
    `.filter(|_| true)` makes the fork test fail `left: 101, right: 202` and the abandoned test fail
    `left: 101, right: 503`. A guard cannot run `next`
    twice, and that was measured rather than read off the signatures: a scratch middleware that calls
    `next(req)` twice on the same request fails to compile with `error[E0382]: use of moved value:
    req` and the note that `RequestContext` does not implement `Copy`. So the double-handover case is
    unexpressible, not merely untested.
    There are two different `101`s here, and the sentence this section used to carry covered only one
    of them. The handshake the client receives on a **granted** upgrade is synthesized by the protocol
    frontend after the core returns, and CORS/security-header/compression post-processing does not
    touch it. A `101` a middleware **returns itself**, with the terminal never reached, is a different
    thing: `101` means the protocol transition happened, and that guard performed none. As of
    2026-10-22 the core refuses the claim with `500 Internal Server Error` rather than sending it
    (`None if chain_response.status == 101 => Response::status(500, ..)`), because serving it would put
    the client into WebSocket framing on a socket the server still parses as HTTP/1. Measured shape of
    the refusal — the injected guard was given a `101` carrying `Upgrade`, `Connection`,
    `Sec-WebSocket-Accept` and a JSON body, and none of it survives: the client receives
    `HTTP/1.1 500` with `X-Request-ID`, `Date` and `Content-Length: 0` only, no body, no session
    started, and the same socket still answers a following `GET` with `200`
    (`a_hand_built_101_from_a_middleware_is_refused_with_500`, which also proves the granted path is
    untouched by upgrading through the same middleware to the RFC accept vector and reading back the
    echoed frame).
    The refusal is a rule about the informational class, not about the arm it was first written in
    (track 58, widened in track 89): the core's single response exit replaces **any** `1xx` it did
    not synthesize for a handoff — `100 Continue` is written straight to the stream by the read
    loop, so no informational status reaching that exit has a transition behind it — so a guard's
    claim and a handler's on an ordinary route get the same `500`, and `http2_e2e`'s
    `a_101_from_a_middleware_is_refused_over_h2` shows the same answer over HTTP/2, where the
    alternative was a stream reset. What the original test still pins is the boundary of the class:
    a `418` returned on a WS route stays itself, while
    `every_1xx_from_a_handler_is_refused_not_only_101` pins the widened half (`103` and `199`
    answer `500`). Both directions were falsified: removing the core check puts
    `left: 101, right: 500` back, and narrowing the check to `status == 101` makes
    `a_101_without_a_handoff_is_never_served` fail `left: 103, right: 500` (measured on the
    track-89 tree). Over h2c the arm remains unreachable for a WebSocket route (refused
    `400` before the chain). The wider `1xx` question — whether a middleware may generate an
    informational response at all — was registered as A6 in
    `.project-governance/notes/2026-10-21-improvement-register.md`; track 89's answer is that it
    may not, on either protocol or for either author.
    A second, independent limit: middleware cannot grant or revoke an upgrade by mutating headers,
    because there is no mutable header store on `RequestContext` at all — one store, read through
    `header`/`header_values`/`headers`, and the handshake validator is fed from that same store. A
    refusal has to be a returned response, and
    `a_middleware_cannot_grant_or_revoke_a_websocket_upgrade` pins both directions. PROB-0005 was
    closed in 0.2 (2026-11-06) by removing the public map, not by making the two stores
    write-through.
    Making a `101` an ordinary `Response` (and the session an ordinary handler that owns it) is
    the shape Axum uses; here it would move socket handover and the memory re-pricing into the
    response path, which is a redesign of `ServeOutcome`, not a patch.
    Related, and still open: the upgraded session is not wrapped by anything after handover (item 9).
    The two pre-chain refusals, on the other hand, are now settled by wire tests rather than by
    reading (2026-10-22): a WS route reached over HTTP/2 answers `400` before middleware and a
    non-`GET` on a WS route answers `405`, both with a
    middleware counter pinned at `0`
    (`a_websocket_route_reached_over_h2_answers_400`, `a_websocket_route_reached_over_h2c_answers_400`,
    `a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain`). Both refusals were
    falsified by disabling their gate; the counter is what fails, not the status. The re-run also
    corrected **which** component answers the `405`: `app.ws` registers `GET` only, so the router's
    `MethodNotAllowed` arm serves it and the WebSocket branch's own method gate is unreachable through
    the public API (it is kept as defence in depth, commented where it sits). `allows_upgrade`
    is a *transport capability* flag, not a per-request header scan, so a well-formed-looking plain
    `GET` on a WS route does run the chain and the handshake failure (400, or 426 for an unsupported
    version) is decided by the validator afterwards. - `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:746`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Aether Feature-Completeness Matrix | 1 | 203 |
| HTTP/1.1 and framing | 296 | 8 |
| Routing | 321 | 8 |
| Request extraction | 338 | 7 |
| State and dependency injection | 356 | 0 |
| Error handling | 365 | 7 |
| Middleware | 377 | 7 |
| Security | 393 | 7 |
| Timeouts, resources, lifecycle | 416 | 7 |
| Static files | 431 | 7 |
| Testing utilities | 448 | 7 |
| WebSocket | 459 | 7 |
| Developer experience | 474 | 7 |
| Performance features | 487 | 0 |
| Status count (Aether only) | 499 | 53 |
| Highest-priority remaining work | 570 | 0 |
| Correctness / security | 572 | 33 |
| Feature completeness | 607 | 25 |
| Performance (only after measurement) | 634 | 11 |
| HTTP/2 follow-ups (found while verifying the protocol stage, 2026-10-21) | 647 | 96 |
| WebSocket (found while wiring middleware into the upgrade request, 2026-10-21) | 745 | 77 |

per-file cap: 577 quoted decision lines
omitted by cap: 161
omitted markers: :227, :259, :404, :410, :411

