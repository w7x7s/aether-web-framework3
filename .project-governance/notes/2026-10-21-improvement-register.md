# Improvement register — 2026-10-21 (pre-commit audit, Gates 4–6)

Scope rule in force while this register is written: **no performance work and no code changes**
until Gates 5 and 6 are finished. Every entry below is a *record*, not an authorized change. Each
entry names the action type so the next round can decide separately:
`DOCUMENT` (wording only), `FIX-DECISION` (code change needing the owner's go-ahead),
`MEASURE` (must be measured before any claim), `DECISION` (owner's open choice).

All measurements below are **Windows 10.0.26200 x64 (MSVC) only**. Nothing here has been built or
run on Linux or macOS (`PROB-0012` stays open), and nothing here is a performance result.

Commands used for the measurements are recorded inline so each number can be re-derived rather
than trusted.

---

## A. Gate-4 findings — WebSocket handoff edges (accepted as DOCUMENT-only)

### A1. `handed_off.lock().unwrap()` is the only panic path that escapes handler isolation
`framework/aether/src/serve.rs:278-282` (and the terminal write at `:257`) unwraps a `Mutex`
guard. The lock is per-request (`Arc::new(Mutex::new(None::<RequestContext>))`, `:249`), held only
inside this branch, and every holder returns without panicking while holding it — the terminal's
body writes then returns a future; the take-and-filter is a single statement. So a poison can only
be produced by a panic *inside* the guard body, which today cannot happen.
- Worst case if it ever fired: the connection task panics and the socket is dropped — the client
  loses the connection, not the process. There is no `catch_unwind` anywhere around `serve`, so
  this panic is not mapped to a 500 the way a handler panic is.
- Impact limit: per-connection, not per-listener; no shared state is corrupted, because the mutex
  is not shared between requests.
- Action: **DOCUMENT**. If it is ever changed, the replacement is `expect("uncontended per-request
  handoff slot")` or `unwrap_or_else(PoisonError::into_inner)` — a *decision*, not a default.

### A2. A chain run in a separate task is not cancelled by a refusal
`tokio::spawn(next(req))` detaches work. If the guard answers 202 while the forked chain is still
running, the refusal is served, but the spawned chain keeps executing until it finishes on its own;
dropping the `JoinHandle` does not abort it. The same applies to a `select!` where the guard wins.
- Safety property that *does* hold: a detached chain cannot start a session, because the session is
  only started by the frontend on a handoff the status guard authorises. Verified by
  `a_middleware_that_forks_the_chain_still_answers_the_upgrade_request`
  (`framework/tests/tests/http_e2e.rs:1767`) — the handler never starts.
- No readiness doc currently describes a refusal as full cancellation. Checked by grep over
  `framework/README.md`, `framework/docs/*.md` and the `ws` doc block in
  `framework/aether/src/app.rs:876-911`; the only "cancel" hits are about the scheduler tallying a
  panicking session (`PRODUCTION_READINESS_REPORT.md:717-719`), which is a different thing.
- Action: **DOCUMENT** — add the explicit sentence "a refusal does not cancel work the guard already
  spawned" to `AetherApp::ws`, so nobody reads status-authorisation as task cancellation.

### A3. `101` is the handover *authorisation*, not proof the chain completed
`serve.rs:282` filters the recorded request by `chain_response.status == 101`. The status identity
check was chosen over a flag because a flag would upgrade the socket and throw away the guard's own
answer. This was falsified, not assumed: replacing the guard with `.filter(|_| true)` makes the fork
test fail `left: 101, right: 202` and the abandoned test fail `left: 101, right: 503`.
- Measured causal detail that the obvious explanation gets wrong: the terminal records the
  `RequestContext` **synchronously when `next` is called**, so a dropped chain future still fills the
  slot. What refuses the upgrade is the returned status, never unreachability.
- Remaining sharp edge: see A4.
- Action: **DOCUMENT** (done in `app.rs:885-911`, `README.md`, matrix item 18). Changing the shape —
  a `101` as an ordinary `Response` that owns the socket, Axum's design — is a `ServeOutcome`
  redesign and a separate decision, recorded as such in
  `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:484-486`.

### A4. A middleware could return a hand-built `101` and get it served with no protocol switch — FIXED 2026-10-22
Discovered while classifying claims in Gate 5, so it is listed here too.
When the slot is empty (the terminal never ran) but the chain still returned status `101` —
`Response::status(101, ..)` is a public constructor — `serve.rs` returned `chain_response` on the (`None => chain_response`)
**ordinary** response path. That path applies the CORS / security-header / compression post-pass and
wrote a generic status line, so the client received `HTTP/1.1 101 …` while the server kept parsing
HTTP/1 framing on the same socket. The client believed the protocol had switched; the server had not.
- Evidence (then): the `None => chain_response` arm of `aether/src/serve.rs` plus the ordinary serializer in
  `framework/http/src/response.rs:196` (formats the status line from the response's own status).
- Coverage (reproduction, before the fix): `a_hand_built_101_from_a_middleware_is_not_an_upgrade`
  (`framework/tests/tests/http_e2e.rs`). Measured wire shape — and one prediction here was wrong:
  the response arrived as `HTTP/1.1 101` with `Date` and `X-Request-ID`, **no**
  `Sec-WebSocket-Accept`, **no body and no `Content-Length`** (the HTTP layer already sends every 1xx
  body-less, `http/src/response.rs:269,279`, unit-tested at `:697`), no session started, and the same
  connection answered a following `GET` with `200`. So the draft's "post-pass and body and all"
  over-stated the damage: a client that checks the accept token (RFC 6455 §4.1) rejects this answer,
  and a client that reads the status alone is the one that switches framing into an HTTP parser.
- Doc accuracy: `FEATURE_COMPLETENESS_MATRIX.md` said the post-processing "does not touch it
  either". That was true of the *synthesized* handshake and **false** of this path. Narrowed in the
  same round, then superseded by the fix.
- **Decision (owner, 2026-10-22): candidate (a) — refuse the claim.** `101` means the protocol
  transition happened, and a middleware that never let the terminal run did not perform it, so it
  must not be allowed to announce it. Implemented as one arm in the serving core:
  `None if chain_response.status == 101 => Response::status(500, "Internal Server Error")`, placed
  after the handoff is taken and before the fall-through `None => chain_response`, so the only
  response it can touch is a `101` that has no recorded handoff behind it.
- The four conditions the owner attached, each measured rather than argued:
  1. *Scoped to a middleware `101` with no upgrade path.* The arm sits inside the WS-route branch and
     keys on the exact status. A guard that **does** call `next` records the context, so its handoff
     still takes the `Some(ctx)` arm and upgrades — proven by the positive control in
     `a_hand_built_101_from_a_middleware_is_refused_with_500` (`101` + the RFC 6455 accept token
     `s3pPLMBiTxaQ9kYGzzhZRbK+xOo=` + session started + echo frame received).
     `the_101_refusal_is_scoped_to_websocket_upgrade_handoffs` pins the two boundaries: a hand-built
     `101` on a route that is **not** a WS route is still served as `101` (body-less, no
     `Content-Length`, connection stays HTTP/1), and a `103` or a `418` returned on a WS route is
     still served as itself. Falsified so that this test is not vacuous: widening the arm to
     `chain_response.status < 200` makes it fail `left: 500, right: 103`.
  2. *HTTP/2 and h2c unaffected.* Over h2 a WS route is refused `400` before the chain
     (`allows_upgrade` is false), so this arm is unreachable there; measured by the whole
     `http2_e2e` target staying at **27 passed** across the change, including
     `a_websocket_route_reached_over_h2_answers_400` and `..._over_h2c_answers_400`.
  3. *No body, no contradictory headers on the `500`.* The refusal is a freshly built response, so the
     claim is dropped with the guard's own answer. Measured shape:
     `HTTP/1.1 500 Internal Server Error` with exactly `X-Request-ID`, `Date`, `Content-Length: 0`
     and an empty body — no `Upgrade`, no `Connection`, no `Sec-WebSocket-Accept`, no `Content-Type`,
     even though the injected guard put all four plus a JSON body on the `101` it returned.
  4. *The test fails without the fix.* Restoring `None => chain_response` for the `101` case makes
     `a_hand_built_101_from_a_middleware_is_refused_with_500` fail `left: 101, right: 500`; with the
     arm in place it passes. Both were run, not inferred.
- Deliberate deviation from the draft: **no extra log line.** Option (a) as first written said "downgrade
  and log it". The refusal does not need its own diagnostic: the response post-pass in
  `aether/src/serve.rs` already records `response.status` per request through `LoggerMiddleware`
  (`if self.logger.enabled { self.logger.log(.., response.status, ..) }`), so the fabricated upgrade
  arrives in the access log as the `500` the client sees. Adding a separate `eprintln!` — the only
  other diagnostics surface in this crate — would write to stderr once per request on a path a client
  can influence through an application-owned guard, which is an unbounded-write risk rather than a
  diagnostic improvement. If a distinct signal is wanted (once-per-route, or a metric), that is a
  separate decision with its own cost measurement.
- Still open, deliberately out of this scope: a hand-built `101` returned by a middleware on a
  **non-WebSocket** route is still served as `101`. Fixing that would mean deciding how *all*
  server-generated `1xx` (e.g. `103 Early Hints`) may be produced, which is a wider contract than
  the WebSocket-handoff decision the owner approved. Registered as A6.

### A5. The `405` for a non-`GET` on a WS route comes from the router, not from `serve.rs` — NEW, from falsification (2026-10-22)
`app.ws` registers the path for `GET` only (`aether/src/app.rs`, the `add_route(Method::Get, ..)`
call in `ws`), the router has no HEAD→GET fallback (`router/src/node.rs::RouteNode::get_handler`),
and a method mismatch on a matched path is `MatchResult::MethodNotAllowed`
(`router/src/trie.rs::RadixRouter::leaf_result`), answered in the `MethodNotAllowed` arm of
`aether/src/serve.rs` without dispatching. Consequence: **the WebSocket branch's own method gate is
unreachable through the public API** — the earlier
draft attributed the pre-chain `405` to it, which was wrong.
- Measured, three ways: (1) disabling the branch's method gate alone left the new test **green** (the router
  still answered `405`, `chain_runs == 0`) — a fault that a status-only reading would have missed
  entirely in the other direction; (2) with the route also registered for `POST`, the guard answered
  `405` and the chain stayed at `0`; (3) with that registration *and* the guard removed, the framework
  handed a `POST` a `101`. So the branch is genuine defence in depth, not dead weight, and it is
  commented as such in `aether/src/serve.rs`.
- Action: **DOCUMENT** (done: README, both Arabic docs, `serve.rs` comment, PRR §14). **DECISION**
  (resolved 2026-10-22 by the owner): **keep** the duplicate guard, and document each layer's own
  responsibility — the router decides which methods a registered route accepts and answers the rest
  with `405` + `Allow`; the service core guarantees that nothing which slipped past an earlier check
  can reach the upgrade path. Unifying them was explicitly rejected unless a flow analysis showed the
  guard adds no independent protection; measurement (3) above shows it does.

### A6. A hand-built `101` on a **non-WebSocket** route is still served as `101` — NEW, found while scoping A4
The A4 refusal lives in the WS-handoff arm, so a middleware on an ordinary route can still return
`Response::status(101, ..)` and get `HTTP/1.1 101` on the wire (body-less, no `Content-Length`, the
connection stays HTTP/1). Measured by `the_101_refusal_is_scoped_to_websocket_upgrade_handoffs`, which
asserts this as the boundary of the approved fix rather than as desired behaviour.
- Why it was not folded into A4: refusing every middleware-authored `1xx` would decide the contract
  for informational responses in general (`103 Early Hints` is the legitimate case), which is wider
  than the WebSocket-handoff decision the owner approved. Scope was not to be extended without a
  decision.
- Action: **FIX-DECISION** (open): either (a) keep `101`-only refusals and additionally reject a
  middleware `101` on any route — `101` is the one informational status that always means a protocol
  switch — while leaving `10x` alone, or (b) leave as is and document that a middleware must not
  return `101` anywhere. Option (a) is a one-line scope change at the ordinary response path and
  needs its own test.

---

## B. Gate-5 claim audit — findings that are CONTRADICTED or UNVERIFIED

Each row states the measurement that produced the classification, so a repeat can confirm or refute.

### B1. `cargo clippy --workspace --all-targets` does **not** pass — CLOSED 2026-10-22 (track 23)
```
$ cargo clippy --workspace --all-targets          # exit 101
tests\tests\tls_e2e.rs:452:9: error: read amount is not handled
    = note: `#[deny(clippy::unused_io_amount)]` on by default
error: could not compile `aether-tests` (test "tls_e2e") due to 1 previous error
```
`clippy::unused_io_amount` is a **correctness** lint, deny-by-default. It is **pre-existing at HEAD**
(confirmed with `git show HEAD:framework/tests/tests/tls_e2e.rs`, same `tls.read(&mut byte)` loop),
so this session did not introduce it — but the readiness docs describe clippy output as
style-only warnings, and at `--all-targets` scope that is false.
- Library scope is clean of it: `cargo clippy --workspace` → exit 0, 39 tagged warnings,
  families `19 collapsible_if, 3 unnecessary_map_or, 2 type_complexity, 2 needless_borrow,
  2 large_enum_variant, 1 each of while_let_loop, too_many_arguments, sliced_string_as_bytes,
  should_implement_trait, result_unit_err, manual_strip, implicit_saturating_sub,
  field_reassign_with_default, empty_line_after_doc_comments, derivable_impls,
  chunks_exact_to_as_chunks`. **None** in the correctness group → the existing "39 warnings, none
  correctness-class" claim is VERIFIED *for lib scope only*.
- Whole-tree scope: 55 tagged diagnostics (`--all-targets`), adding `7 field_reassign_with_default,
  5 needless_borrows_for_generic_args, 2 needless_borrow, 2 large_enum_variant, 1 unused_io_amount,
  1 needless_range_loop, 1 manual_div_ceil, 1 chunks_exact_to_as_chunks` … across test targets.
- Action: **DOCUMENT** (state the two scopes separately) + **FIX-DECISION** for `tls_e2e.rs:452`
  (`read_exact(&mut byte)`, a one-line test change). Nothing else in the tree blocks pinning.
- **Closure, 2026-10-22:** the action was taken. `tls_e2e.rs:452` now reads
  `tls.read_exact(&mut byte)`, matching the four uses already in the same file (402, 406, 410, 414),
  and the EOF case that used to spin the `while !head.ends_with(b"\r\n\r\n")` loop forever now fails.
  Re-measured: `cargo clippy --workspace --all-targets` exits **0** with **0** `^error` lines, and
  `cargo clippy --workspace` (lib scope) is unchanged at **39** warnings. `--all-targets` is now a
  usable gate.

### B2. "HTTP/2 and HTTP/3 are not implemented and are not claimed" — CONTRADICTED as written — **CLOSED 2026-10-22**
`PRODUCTION_READINESS_REPORT.md:78-79` (§2) and `:294-296` (§5 "Not verified") still say HTTP/2 is
not implemented. HTTP/2 shipped in the same tree: `framework/aether/src/http2.rs` (untracked, ~660
lines), 27 wire tests in `framework/tests/tests/http2_e2e.rs`, `h2 = "0.4.20"` in
`framework/aether/Cargo.toml`, and `FEATURE_COMPLETENESS_MATRIX.md:134` states "Aether speaks
HTTP/1.1 and HTTP/2". §11 is the correct record; the body sections were never amended, and the
"report body is the 2026-10-18 record and is not edited" policy does not hold for the *executive
summary*, which is what a reader reads first.
- Action: **DOCUMENT** — either amend §2/§5 or put an explicit pointer to §11 in them.
- Action taken: §2's protocol bullet and §5's "Not verified" list both amended in place; §5 now
  points at §11 and at §10 for the composition.
- Re-measured this round, the same sentence carried a *stale count*: it said "27 wire tests on the
  final tree" while the file holds 29 (`grep -c tokio::test tests/tests/http2_e2e.rs` → 29,
  2026-10-22). Corrected to 29 on the current tree with the command attached. That is B7 again —
  closing the claim is not closing the number.

### B3. Status counts in §3 are stale — CONTRADICTED — **CLOSED 2026-10-22**
```
$ awk -F'|' '/^\|/ && NF>3 {gsub(/^ +| +$/,"",$3); print "["$3"]"}' docs/FEATURE_COMPLETENESS_MATRIX.md | sort | uniq -c
97 VERIFIED_IMPLEMENTED / 20 NOT_IMPLEMENTED / 12 PARTIALLY_IMPLEMENTED / 3 UNWIRED_IMPLEMENTATION / 2 NOT_APPLICABLE  (= 134)
```
`PRODUCTION_READINESS_REPORT.md:87-98` claims 94 / 22 / 11 / 3 / 2 = 133 rows. The matrix's own
tally (`:349`, `:357` "Total: 134 rows") matches the measurement; §3 does not.
This is the recurring doc-drift failure mode — re-derive from the file, never from another doc.
- Action: **DOCUMENT** (§3 recount) and keep the mechanical command in the doc so the next round
  re-measures instead of re-copying.
- Action taken: §3 was rewritten to 97 / 12 / 20 / 3 / 2 over 134 with the `awk` line kept beside it.
  Re-run on 2026-10-22, after this round's row edits, the tally is unchanged
  (97/20/12/3/2 = 134), so the doc and the file still agree.

### B4. "Doc tests contain no runnable examples" — CONTRADICTED — **CLOSED 2026-10-22**
`PRODUCTION_READINESS_REPORT.md:285`. Measured on the final tree: `Doc-tests aether … 5 passed`.
The `Extensions` examples are the runnable ones (`§12` claims 2; the crate total is 5).
- Action: **DOCUMENT** (correct the line and state the per-crate doc count).
- Action taken: §5 now states doc **5** and says in terms that the earlier line was stale; the
  per-target split in the same paragraph carries the 263/194/5 chain that §2 and §10 repeat.

### B5. "Only two refusals skip the chain" — the 405 half is UNVERIFIED by tests — **CLOSED 2026-10-22**
The WebSocket branch in `aether/src/serve.rs` answers `405 + Allow: GET` for a non-`GET` on a WS
route and `400` when `!allows_upgrade`, both before the chain. Framework/README and matrix item 18
state this as behaviour.
```
$ grep -rn "POST /ws" tests/tests/     → (no matches)
$ grep -rn "405" tests/tests/*.rs | grep -iE "ws|websocket|upgrade"   → (no matches)
```
No test sent any non-`GET` to a WS route. The 405-on-a-WS-route claim rested on reading code only.
- Action taken: `a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain` now sends a
  `POST` **with a complete handshake** and asserts `405` + `Allow: GET` + a middleware counter still
  at `0` + no session started + the connection still serving `GET /ping`, then flips that counter to
  `1` on the ordinary request as a positive control.
- The falsification reclassified the claim: see **A5**. The refusal is real and pre-chain, but the
  component answering it is the router, and the branch's own gate is the normally-unreachable second
  line.

### B6. HTTP/2 → 400 on a WS route is asserted as a status, not as a chain skip — **CLOSED 2026-10-22**
`framework/tests/tests/http2_e2e.rs` asserted `status == 400` and that the connection keeps serving.
Neither test carried a middleware counter, so neither pinned the stronger claim in
`framework/README.md` ("only two refusals skip the chain") — they would still pass if the chain ran
and every middleware answered 400.
- Action taken: both the TLS (`a_websocket_route_reached_over_h2_answers_400`) and cleartext
  (`a_websocket_route_reached_over_h2c_answers_400`) tests now register a counting middleware and
  assert `chain_runs == 0`.
- Falsified: with `!allows_upgrade` replaced by `false`, **both** fail `left: 1, right: 0` while the
  status stays `400` — which is the exact blindness this row complained about, demonstrated rather
  than asserted.

### B7. The HTTP/2 matrix row cites "16 wire tests" — stale — **CLOSED 2026-10-21**
`FEATURE_COMPLETENESS_MATRIX.md:164` said "Verified by 16 wire tests (`tests/http2_e2e.rs`)" while
the file had 27. Rewritten to cite the recount command and to label the row as evidence rather than a
re-runnable gate.

### B8. §11's external-client table is not reproducible from the repository — PARTIALLY_VERIFIED
The Node.js/python-h2/hand-framed rows were run from scratch scripts. `framework/tests/examples/`
holds only `h2_interop_server.rs` (tracked-to-be, 151 lines); the client scripts live in `C:\tmp` and
`%LOCALAPPDATA%\Temp`, which the owner deletes. The checked-in suite now covers the same behaviours
with our own `h2` client, but "independent implementation" evidence cannot be re-run by a reviewer.
- Action: **DECISION** — either commit the client scripts under `framework/tests/examples/` or
  record the exact reproduction commands in §11. Do not re-claim these rows as current until re-run
  against a tree that also contains the WS-middleware change.

### B9. Per-round clippy line numbers in the governance log drift — keep only the stable form — **CLOSED 2026-10-22**
`WORKING_CONTEXT.md` records `serve.rs` clippy locations as (87, 192, 429, 445) in one entry and
(87, 192, 432, 448) in the next; today the same command reports **87, 192, 428, 444**. Each entry was
true when written — the file moved between rounds — so neither is an error, but a reader comparing
two snapshots will find a mismatch. The only statement worth carrying forward is the invariant:
**no `serve.rs` lint location falls inside the upgrade branch (`245`-`330`)**, which is true in all
three snapshots and true now.
- Action: **DOCUMENT** — record invariants, not coordinates.
- Action taken: the invariant is now stated against source anchors instead of numbers. The branch is
  the arm that opens with `if let Some(ws_handler_ref) = self.ws_handlers.get(&handler_id)` and ends
  where `else if let Some(handler_ref) = self.handlers.get(&handler_id)` begins — on the current tree
  those two lines are `serve.rs:239` and `serve.rs:347`, and that span is what the sentence means,
  not those numbers.
- Re-measured 2026-10-22 on the post-track-23 tree:
  `cargo clippy -p aether 2>&1 | grep -oE 'serve\.rs:[0-9]+' | sort -u` → **87, 192, 445, 461**
  (`aether` (lib) generated 13 warnings). The coordinates moved again — the `101` fix inserted code
  above them — and the invariant still holds: none of the four falls between the `ws_handlers.get`
  arm and the `handlers.get` arm. A fourth snapshot would have been meaningless; the anchor is not.
- Reusable form of the check, so a future round measures instead of re-copying:
  `grep -n 'ws_handlers.get(&handler_id)\|self.handlers.get(&handler_id)' framework/aether/src/serve.rs`
  bounds the branch; the clippy line above filters the lint locations.

### B11. The stale-count class B7 described is repo-wide, not one row — **CLOSED 2026-10-22**
Sweeping current-tense test counts after PROB-0014 added three tests, five documents carried a
number the tree no longer supported:
- `framework/README.md:53` — "31 checked-in raw-socket end-to-end tests" (`http_e2e.rs` holds 45) and
  "27 HTTP/2 wire tests … 8 over cleartext … 4 hand-frame"; measured: 29 = 17 TLS + 9 cleartext
  through the `h2` client + 2 hand-framed-only + 1 preface-only, 3 hand-frame HEADERS/DATA/SETTINGS,
  4 also send a plaintext HTTP/1.1 request.
- `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:169` — "Verified by 27 wire tests" → 29 with the
  `grep -c tokio::test` command attached (this is B7's row drifting a second time).
- `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:281-282` — "9 wire tests in `scheduling.rs`" (14) and
  "27 crate tests (17 engine, 8 simulator, 2 stress)" → 57 = 11 unit (`baseline` 3, `engine` 6,
  `policy` 2) + 46 in `scheduler/tests/` (`engine` 21, `sim` 9, `pump_head_of_line` 8,
  `memory_reprice` 4, `policy_extension` 2, `stress` 2).
- `framework/docs/adr/ADR-001-algorithm-strategy.md:22` — "41 `http_e2e` wire tests, 18 middleware
  wire tests (8 + 10 around a WebSocket upgrade)" → 45 and 21 (8 + 13).
- `framework/docs/PRODUCTION_READINESS_REPORT.md` §10 — "27 HTTP/2 wire tests … 6 also assert that a
  plaintext HTTP/1.1 peer … is still served" → 29 and 4, with the composition written out and the
  superseded numbers named in place.
- Root `README.md:20` — "Verified in the current tree (2026-10-21): 455 … 41 … 27" → the tree it
  claims to describe: 462 / 45 / 29, dated to the run.
- One claim could not be settled by measurement and was rewritten rather than re-numbered:
  framework/README said "27 tests that register middleware — 13 + 8 + 3 + 3". Neither the 3 in
  `http2_e2e.rs` nor the 3 in `extensions_e2e.rs` is reproducible: counting the tests whose app ends
  up with a middleware in its chain, whether the `use_middleware` call is inline or in that file's
  own builder (`ext_app`, `marked_app`, `extractor_app`), gives 13 + 8 + 5 + 6 = **32**. The rule is
  now written next to the number. Note the rule is name-sensitive: `extractor_app` also exists in
  `extractors.rs`, where it installs no middleware, so a repo-wide grep for that helper name reports
  15 false positives.
- Method: per-file `grep -c` of the test attributes, then a body slice at column-0 `}` to attribute
  each `use_middleware` call to its test. A naive slice that ends at the *next* attribute silently
  swallowed the file-local helpers and mislabelled the preface test; the corrected slice is what the
  numbers above come from.
- Re-derived again 2026-10-23 after PROB-0008, same method (per-target `test result:` lines of
  `C:/tmp/t25/test5.log`, cross-checked against `grep -c` on the two changed files): **466 = 266 unit
  + 195 integration + 5 doc**, `scheduling.rs` 14 → **15**, `aether` lib 30 → **33** with `app.rs`
  7 → **10**, `http2_e2e` **held at 29** (the 27-vs-29 question this note raised is settled: 29 is
  what the run reports and what the file's attributes count). Five documents updated in that pass:
  root `README.md`, `framework/README.md`, `BASELINE_MEASUREMENTS.md`, `FEATURE_COMPLETENESS_MATRIX.md`,
  `PRODUCTION_READINESS_REPORT.md` — where §5's 2026-10-22 per-target split (262/192/5, `http2_e2e`
  27) is a *different run on an earlier tree* from §2's 462, which is why that section now carries
  both readings instead of one number copied twice.

### B12. The user-facing docs taught an API that does not exist — **CLOSED 2026-10-22**
B11 fixed *counts*; the same class existed one level down in the *code examples*. Four docs
(`docs/00_framework_specification_en.md`, `docs/00_framework_specification_ar.md`,
`docs/06_middleware_and_performance.md`, `docs/08_getting_started_and_examples.md`) showed calls that
cannot compile against the crate they document:
- `use aether::context::RequestContext` / `use aether_http::response::Response` — no `aether::context`
  module exists; both types come from `aether::prelude::*` (`framework/aether/src/lib.rs:56-75`).
- `Response::json(&serializable)` and `Response::ok(body)` — `Response::json` takes `Bytes` and
  serializes nothing; `Response::ok()` takes no body (`framework/http/src/response.rs:49-136`).
  There is no `.with_json`.
- `app.state_container.insert(..)` and `AetherApp::with_state(..)` — neither is public; state is
  `app.manage::<T>(state)` plus `ctx.state::<T>() -> Option<Arc<T>>` (`framework/aether/src/app.rs:626`,
  `:484`), and `ctx.state.counter` is wrong because the handle is an `Option<Arc<_>>`.
- `app.with_logger(LoggerMiddleware::new().enabled(true))` — no `with_logger`; the switch is
  `app.enable_request_logging(bool)` (`framework/aether/src/app.rs:694-700`).
- `app.get("/x", |ctx| async move { .. })` — the sync `get` requires a non-async handler taking one
  argument (E0593); async closures belong to `get_async`/`post_async` (`:703`, `:735`).
- `/users/:id` — the router only treats `{name}` as a parameter (`framework/router/src/trie.rs:84`).
- `fn main() -> Result<(), Box<dyn std::error::Error>>` — `listen` returns a
  `Box<dyn Error + Send + Sync>` (E0277).
- Method (this is why the item is closed and not merely edited): each example block was extracted
  *from the markdown file itself*, not retyped, into a scratch crate that depends on `aether` by
  path, then `cargo check`-ed (`CARGO_TARGET_DIR` pointed at the gitignored `framework/target`).
  Failures were fixed in the doc, and the block was re-extracted and re-checked, so the committed
  text is the text that compiled — exit 0, no warnings. Three fixes came from the compiler, not from
  reading: `|_ctx|` arity, `String`-based `serde_json::to_string(..)` instead of `.into()` on
  `Vec<u8>` (E0283 — `bytes`, `rustls` and `rustls_pki_types` all impl `From<Vec<u8>>`), and avoiding
  `bytes::Bytes::from` so the example needs no extra dependency (E0433). One pre-existing example
  added in the C1 commit emitted `unused_mut`; its `let mut app` became `let app`.
- Scope limits, stated so this is not read as more than it is: only blocks that form a whole
  `fn main` program were compiled. Non-`fn main` fragments and the two large Arabic docs
  (`FULL_FRAMEWORK_DOCUMENTATION_AR.md`, `GETTING_STARTED_AR.md`) were only scanned for the phantom
  names above; they use `Response::ok()` and `{id}` correctly but were not extract-and-compiled.
  A repo-wide grep for those phantom names now returns only standard-library and `bytes` helper
  names (`acquire_owned`, `from_utf8`, `split_to`, `writer`, …) plus my own "this does not exist"
  sentences. `cargo test --workspace` after the edits: 462 passed / 0 failed / 1 ignored across
  50 `test result:` lines, exit 0. No independent agent was used; no code, test, or configuration
  file was touched — the four changed files are all markdown.

### B13. B12's declared scope limit was the next batch of phantom APIs — **CLOSED 2026-10-22**
B12 stopped at whole-`fn main` blocks in `docs/00/06/08`. The remaining four example-heavy docs
(`framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`, `framework/docs/GETTING_STARTED_AR.md`,
`framework/README.md`, `docs/09_api_reference.md`) held 9 `fn main` programs and 60 other blocks.
Seven of the nine programs did not compile; the method was extended to fragments: a statement block
is embedded in `async fn frag(app: &mut AetherApp, req: RequestContext, body: Bytes) -> Result<…>`
so `app`/`req` are the real types, and `cargo check` runs against path dependencies.
- `framework/README.md`: **all 7 blocks compile** (verified in a scratch crate whose deps match the
  `Cargo.toml` the README itself shows, including `bytes = "1"`). Correction to the record: my first
  probe reported `bytes::Bytes::from` as E0433 — that was my scratch crate missing a dependency the
  README does declare, not a doc defect. Verified true in that file: the env-var table, the
  `from_env`-is-the-only-zero-guard paragraph, the single-derivation claim, `static_asset`,
  `static_dir_with_cache`, `TestClient`, `use_middleware`, `insert_extension`/`Extension<T>`, `ws`.
- `docs/09_api_reference.md` (the API reference — the file a reader copies from): fixed `Json<T>`
  being listed as a returnable `IntoResponse` (the six impls are `Response`, `&'static str`,
  `String`, `(u16, &'static str)`, `(u16, String)`, `Result<T, E: Display + Send>`; `Json` is an
  extractor), the "`{id}` أو `:id`" claim, four unannotated `get_async`/`post_async` closures
  (E0282 — `Handler<Args>` cannot infer the argument list from the call site), the partial
  `CorsConfig` literal, the missing prelude in the §8 program, and `with_config`'s description, which
  promised workers and "runtime paths" while §6 of the same file says `workers` is parsed and
  displayed but not applied. Verified accurate: every `RequestContext` field and method signature,
  `Response::{ok,text,html,json,json_status,bytes,html_dynamic,text_dynamic,status,redirect,file,header,set_cookie}`,
  `group`, `static_asset`, both `ServerLimits` (10 fields) and `AetherConfig` field lists, and the
  documented `Err` → 400 + `{"error":…,"code":"E5002"}` behaviour.
- `FULL_FRAMEWORK_DOCUMENTATION_AR.md`: `ServerLimits { max_headers: 64, …}` (the type is not
  re-exported from `aether` at all, the field is `max_headers_count`, the literal lacked seven
  fields, and the value was never passed to anything) → `AetherConfig` + `with_config`;
  `aether_dependency::DependencyContainer::register/add_dependency/resolve_build_order` and
  `DependencyScope::Scoped` are all fictional — the crate exports `DependencyGraph::add_node` +
  `compile_execution_plan` and `Singleton`/`RequestScoped`/`Transient`; `let arena = …` then
  `arena.reset()` (E0596, `reset` takes `&mut self`); `let trace_id = req.request_id;` and
  `let raw_bytes = req.body;` inside a handler that keeps using `req` (E0382 partial move);
  `-> Result<&'static str, (u16, &'static str)>` (E0277: the tuple is not `Display`, and the impl
  calls `err.to_string()`); a `Response` catalogue block that used `username`/`image_bytes` never
  defined anywhere in the doc; `include_bytes!("../static/css/learning.css")` — no such file exists
  in this repo, so the block only compiles in a project that owns it; and `tera`, which is in no
  `Cargo.toml` in the workspace, now says so explicitly.
- `GETTING_STARTED_AR.md`: the logger was documented as printing timings "تلقائياً" — it is opt-in
  (`enable_request_logging(bool)`, `app.rs:694`), and the shown line format
  `⚡ [Aether] {METHOD} {path} -> {status} ({n}µs)` was verified against `middleware/src/logger.rs:44`;
  `let raw_bytes: &[u8] = req.body;` (E0308 — `body` is `Bytes`; the borrow is `&req.body`); the same
  partial `CorsConfig` literal and the same missing prelude.
- Unmeasured timing magnitudes were removed rather than re-numbered: "تعمل في أقل من 20 نانوثانية"
  (sync handlers), "تصفير فوري في أقل من 1 نانوثانية" (arena reset) and the example page's
  "استجابة بأقل من 1 ميكروثانية". Each site now states the structural guarantee instead, and the one
  real measurement command is named where it applies:
  `cargo bench -p aether-benchmarks --bench router_bench` — which measures the trie, not handler
  execution. The `6 إلى 25 ميكروثانية` figure in `docs/06` stayed: it is a dated past-tense record of
  a specific earlier run, not a current claim.
- Final state: 9/9 `fn main` blocks compile verbatim from the doc text (exit 0, no warnings);
  52/60 other blocks compile in the harness; the remaining 8 are 4 declaration listings copied from
  source (not statements) and 4 that fail only for the documented external reasons above.
- Method limits, stated as run: the harness carries `#[allow(dead_code, unused_variables, unused_mut)]`
  so it proves *type correctness of the documented calls*, not warning-freedom; fragments were
  embedded rather than executed, so nothing here is a runtime verification; and `Cargo.toml`/`toml`
  fences and shell snippets were not compiled at all.
- Prose carry-over the harness cannot see (same class, found by grepping `:id` across all docs after
  the block check): `docs/03_routing_and_radix_trie.md` taught both forms in its precedence list and
  drew `:id (Param)` in its trie diagram, and `docs/00_framework_specification_{ar,en}.md` did the
  same in §4 and in the `param` table row. All five sites now say braces are the only parameter form
  and cite `router/src/trie.rs:84` (`if seg.starts_with('{') && seg.ends_with('}')`), which was
  re-read for this edit, not inherited from the earlier note. The two places that already used `:id`
  as a *counter-example* (`docs/00` ar line ~269, en line ~262) were left alone.
- Re-extraction after every edit: the 69 blocks were re-pulled from the committed markdown and
  re-checked serially (`C:/tmp/t25/run5c.out`) — 9/9 programs and 52/60 fragments, same 4 declaration
  listings and same 4 external-reason failures. A first attempt at this run raced with a background
  copy of itself over one scratch `src/bin/probe.rs` and printed a spurious program failure; the
  numbers above come from the clean serial run, not from the racing one.
- Gate: `cargo test --workspace` exit 0, 50 `test result:` lines, 462 passed / 0 failed / 1 ignored,
  re-run from the final text of all eight files (`C:/tmp/t25/test2.log`; `C:/tmp/t25/test.log` is the
  same command against the first five). Markdown only; no code, test or config file touched; no
  independent agent used. Linux and macOS remain untested — **PROB-0012 stays open**.

### B14. B13 compiled the docs it had already touched and left the architecture pages unchecked — **CLOSED 2026-10-23**
B12/B13 covered the four example-heavy docs plus `docs/00/06/08`. Thirteen markdown files were edited
here: the architecture/specification pages `docs/00_framework_specification_{ar,en}.md`, `docs/02`,
`docs/03`, `docs/04`, `docs/05`, `docs/07`, `docs/10_competitive_engineering_report_{ar,en}.md`, plus
`framework/docs/DEPLOYMENT.md`, `framework/docs/AETHER_CORE_CAPABILITIES.md`, and the two stale
`http2_e2e` wire counts in `framework/docs/GETTING_STARTED_AR.md` /
`framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`. Five files in the same sweep needed no
correction — `docs/06_middleware_and_performance.md` and `docs/08_getting_started_and_examples.md`
compile as written, and `framework/README.md`, `framework/docs/ERROR_HANDLING_GUIDE_AR.md` and
`framework/docs/09_api_reference.md` fail only on the reader-owned fences listed below.

- Harness (same shape as B13, `C:/tmp/t26` then `C:/tmp/t27`): a scratch crate with path deps on
  `aether` + the eight `aether_*` crates + `bytes`/`serde`/`serde_json`/`tokio`/`smallvec`/`tera`.
  Three passes — whole `fn main` programs verbatim; statement blocks embedded in
  `async fn frag(app: &mut AetherApp, req: RequestContext, body: Bytes) -> Result<…>`; declaration
  listings embedded in `#[allow(…)] mod doc { … }` with a `fn main(){}`, retried through the fragment
  harness when the body turned out to contain statements.
- Final tree, serial run `C:/tmp/t27/run11.out`: **95 rust blocks** across the tracked markdown
  (14 programs, 62 fragments, 19 declaration listings) → **14/14, 48/62, 17/19 compile**.
  Markdown is not a build or doc-test input here (`grep` for `include_str!`/`include!` across
  `framework/*/src` and the test trees returns nothing), so none of this can move a test outcome;
  the 466-test suite from track 27 described the tree as it stood at that commit. Track 29 added
  two `aether-websocket` unit tests, taking the current tree to **468 = 268 unit + 195 integration
  across 15 targets + 5 doc**, 0 failed, 1 ignored (2026-10-23, `C:/tmp/t27/test_ws_467.log`, same
  per-target `test result:` parser that reproduces **466 = 266 + 195 + 5** on `C:/tmp/t25/test5.log`).
  The fence sweep re-run over the tree as B14 left it, `C:/tmp/t27/run12.out`, is byte-identical to
  `run11.out`: **14/14, 48/62, 17/19**. B15 then changed markdown again, so that tally was taken a
  third and fourth time — see B15's sweep bullet, `C:/tmp/t27/run14.log`.
- The 16 blocks that do not compile are two named classes, not an unknown remainder:
  1. **crate-internal excerpt (10)** — `00_ar_1`, `00_en_1`, `03_1`, `03_2` (the one-line body of
     `RouteNode::supports_method`, lifted out of its `impl`; `03_1` additionally is an inherent
     `impl` on a foreign type ⇒ E0116), `02_1`, `04_1`, `05_1`, `05_2`, `07_2`, `07_3`. They fail on
     private names (`ows_trim`, `HeaderLines`, `lines_for`, `status_forbids_body`,
     `write_http_date_now`, `write_sanitized_field_value`), on locals owned by the surrounding source
     (`conn_buf`, `limits_clone`, `chunked_body`, `recv_started`, `conn_semaphore`, `shutdown_rx`), or
     on a `break` whose loop was elided (E0267). Each now carries the `file:line` it was copied from
     and says it is read, not translated.
  2. **reader-owned types or asset (6)** — `00_ar_2`, `00_en_2`, `09_3`, `09_5`,
     `ERROR_HANDLING_GUIDE_AR_2` (`DatabasePool`, `RedisCache`, `CreateItemDto`, `CheckoutDto` are the
     reader's application, not framework API) and `FULL_FRAMEWORK_DOCUMENTATION_AR_24`
     (`include_bytes!("../static/css/learning.css")`; no such file exists in this repo).
- Second method, for the class the compiler cannot price: every one of the 10 crate-internal excerpts
  was re-read against its cited source lines rather than inherited — `parser.rs:129-184` and
  `:594`, `node.rs:41-43`, `method.rs:25-43`, `trie.rs:24-26` and `:38`, `response.rs:206-236` and
  `:238` and `:287`, `app.rs:1377-1384`, `1530-1542`, `1811-1825`, `1936-1951`, `1954`, `1969`,
  `2196`, `app.rs:191-228`, `limits.rs:28-50`, `jwt.rs:82`, `constant_time.rs:6`,
  `runtime/src/worker.rs:133`, `runtime/src/lib.rs:3-9`. Two citations were corrected during this
  check (`app.rs:1934-1947`→`1936-1951`, `response.rs:227-233`→`227-235`) and one merged `if` in the
  `docs/05` §3 excerpt was split back into the two guards the source actually has.
- Phantom APIs found by compiling, all replaced with the code's real shape:
  - `docs/03` §3 taught `pub const METHOD_GET: u64 = 1 << 0; …` and
    `node.allowed_methods_mask & (1 << method_id)`. Neither exists: bits come from
    `Method::bit()`/`bitmask()` and the test is `self.allowed_methods & method.bitmask()`
    (`AETHER_CORE_CAPABILITIES.md` carried the same wrong expression and got the same fix).
  - `docs/04` §2 taught four error variants that are not in `AetherError`
    (`MultipleContentLength`, `InvalidHeader`, `InvalidContentLength`,
    `ConflictingLengthHeaders`) and a boolean `has_transfer_encoding` where the code counts
    (`te_count`). There are no smuggling-specific variants at all (`core/src/error.rs:5-16`).
  - `docs/04` §3 and `docs/10_{ar,en}` credited `subtle::ConstantTimeEq`; `subtle` is not a
    dependency of any crate here (`grep` over `framework/**/Cargo.toml` + `*.rs` returns nothing).
    The real constant-time path is `ring::hmac::verify` plus the project's own `constant_time_eq`.
  - `docs/05` §2 listed 10 of the 12 `RequestContext` fields (`peer_addr`, `extensions` were missing)
    and §3 showed a `format!`-free serializer that is not the shipped one — the public entry delegates
    to `write_http1_response`, which skips caller `Content-Length`/`Transfer-Encoding`, injects `Date`,
    suppresses both header and payload for 1xx/204/304, and sanitises every field value.
  - `docs/07` §2 claimed "كل عملية قراءة" is wrapped in `read_timeout`; the served path picks
    `read_timeout` vs `keep_alive_timeout` first, and §3's `acquire().await.unwrap()` is not what runs
    (a `select!` with a shutdown arm and an explicit `Err(_) => break`, because a closed semaphore is
    a reason to stop accepting, not a panic).
  - `docs/02` §3 attributed the live serving loop to `RequestView::parse`; the serving loop calls
    `parse_request_incremental`, and `RequestView::parse` belongs to the legacy `runtime/worker.rs`.
  - `framework/docs/DEPLOYMENT.md` §4 showed `app.get("/", |_| async { "hello" })`, which does not
    compile — `get` requires `R: IntoResponse` on the *return value*, and an `async` block is a future,
    so an async handler goes through `get_async`. Verified: that fence
    (`DEPLOYMENT_1`) compiles in the fragment harness after the fix.
- Counts re-derived, not copied: `http2_e2e` is **29** `#[tokio::test]` functions — 17 negotiate ALPN
  `h2` over TLS, 9 drive cleartext prior-knowledge h2 through the `h2` client, 3 are raw-frame-only
  (one of which stops at the preface); 4 of the 29 hand-arrange bytes on the wire. Both files that
  said 27 were corrected, and the "لم يغيّر ذلك الإصلاح العدد" sentence in
  `FULL_FRAMEWORK_DOCUMENTATION_AR.md` replaced the stale count with the current one. A first
  classifier returned 0 because it matched only the bare `#[tokio::test]` attribute; the numbers above
  come from matching `^#\[tokio::test` and slicing to the column-0 `}`.
- Not done here, and not claimed: `toml`/shell fences were never executed, fragments were type-checked
  rather than run, and the harness carries `#[allow(dead_code, unused_variables, unused_mut)]` so it
  proves type correctness of the documented calls, not warning-freedom.
- Gate: markdown only — 13 files, +255/−82; no code, test or config file touched; `git status`
  confirms the file list. No independent agent was used. Linux and macOS remain untested —
  **PROB-0012 stays open**.


The same WS sentence appears in `framework/README.md`, root `README.md`, `ARCHITECTURE.md` §5,
`AETHER_CORE_CAPABILITIES.md`, `GETTING_STARTED_AR.md`, `FULL_FRAMEWORK_DOCUMENTATION_AR.md`,
`ADR-001` and the matrix. Counting them as eight verifications is exactly the anti-pattern the
owner named; each was classified from the test/code evidence, once, and the doc copies inherit that
one verdict. B3 is what happens when a copy is trusted instead.

### B15. B14 left two doc classes unverified — non-`rust` fences and line citations — and the citations were hiding four stale findings plus a fifth in this register's own table — **CLOSED 2026-10-23**

- Scope: the classes B14 named as unchecked. (1) non-`rust`-tagged fences, (2) every `file.rs:line`
  citation in tracked markdown, (3) the status tables those citations live in.
- **Citation method.** `C:/tmp/t27/citecheck2.py` walks `git ls-files *.md`, extracts
  `path.rs[:a][-b]`, resolves repo-relative suffix first and basename second over `git ls-files *.rs`,
  and calls a citation suspect only when **every** candidate fails (no such file, out of range, or the
  span holds no identifier). Result: **181 citations across 22 files → 11 suspects**. The first
  version, `citecheck.py`, resolved an ambiguous basename to whichever copy `os.walk` reached first
  and produced four false alarms that way — replaced, not tuned.
- **Re-run over the tree B15 leaves behind: 259 citations across 22 files → 26 suspect lines, which
  are 9 distinct targets** (`C:/tmp/t27/citecheck2.out`). The count is not stable and that is worth
  saying: it passed through 181 → 239 → 248 → 259 across the slice, because the bullet that
  *classifies* a suspect re-quotes the coordinate and so re-raises it. 19 of the 26 lines are in the
  two governance files (15 here, 4 in `WORKING_CONTEXT.md`) and 7 in the five docs files; the 9
  distinct targets fall in two classes and none is an unresolved defect:
  - **out-of-tree, 5 targets** — the four actix dependency-source coordinates, now written
    crate-qualified (`actix-http-3.19.0/src/config.rs:207`, `actix-web-4.17.0/src/server.rs:126`,
    `:665-667`, `actix-http-3.19.0/src/service.rs:28-30`) in `BASELINE-2026-10-19.md` and the register:
    9 suspect lines between the qualified and the older bare form. The checker walks
    `git ls-files` and cannot see the registry. The 5th is `../aether-probe/src/main.rs:98` (4 lines,
    one of them bare `src/main.rs:98` at `WORKING_CONTEXT.md:1213`, whose sentence names
    `aether-probe` immediately before it). Re-read on 2026-10-23: line 98 still is
    `app.get_async("/slow", |_| async {`, exactly the unannotated closure the note claims, so that
    dated claim holds.
  - **kept on purpose as the historical reading, 4 targets** — `app.rs:1507` and `engine.rs:403`,
    each quoted twice inside the sentences that record them as drift, plus `connection.rs:305-307`
    in the F7 Evidence cell and the four `app.rs` coordinates in the design doc's §1, all of which
    the row text and the §1 header now state are the 2026-10-18/pre-fix view. That the §1 disclaimer
    is *true* was checked, not assumed: `app.rs:847` is `&mut self,`, `:848` `method: Method,`,
    `:873` a doc-comment line and `:1157` empty — none is the semaphore, the spawn or the watch.
- **The class citecheck cannot see, and the one it hid.** A citation is two claims — the line is
  alive, and it holds what is named. `citecheck2.py` verifies only the first. The §C table row that
  named the WebSocket setter `with_websocket_limits`, and this register cited it at
  `framework/aether/src/app.rs:1041`, passed every dead-citation test the checker has, while 1041 is
  an argument in the *static-asset* closure several functions earlier and the setter is at `:1056`.
  Found by hand, not by tooling, while checking the F7 wiring claim.
  `C:/tmp/t27/symcheck.py` now closes that gap: where a `file.rs:LINE` sits within two characters of
  a snake_case/camelCase item name, that name must occur within ±8 lines of LINE. Run over this tree
  it reports **0** repo findings; the run that led to the fix reported **1**, and it was this row.
  Non-vacuity proven on a four-row fixture (`C:/tmp/t27/fixture.md`) carrying both the dead
  coordinate and the live one: the dead rows report, the live rows stay silent. The tool also needs a
  second tier — a 34-char window produces **17** further pairings, 4 of them raised by these two
  governance bullets quoting the row they describe — and all 17 were read. None is a defect: the name
  belongs to a *different* citation
  in the same sentence (`lines_for` beside
  `HeaderLines` at `app.rs:145`, `static_dir` beside the `static_file` span at `app.rs:989`,
  `keep_alive_timeout` beside the `connection_tokens_…` test at `app.rs:2484`) or the preserved
  2026-10-18 Evidence cells (`app.rs:1336/1311/1170/678`). Every one of those was re-opened at its
  cited line and says what the sentence claims: `HeaderLines` is the `pub(crate) type` at `app.rs:145`,
  `write_http1_response` is at `response.rs:238`, `allowed_methods & method.bitmask()` at
  `node.rs:42`, `hmac::verify` at `jwt.rs:82`, `tokio::fs::metadata`/`tokio::fs::read` at
  `static_dir.rs:30`/`:38`. One file is deliberately not cleaned: `notes/2026-10-20-chat-paste.md`
  is the owner's pasted transcript, kept locally and never published, so its two stale coordinates
  stay as received.
- **Six of the eleven were checker artifacts, and naming them is the point.** Four
  (`config.rs:207`, `server.rs:126`, `server.rs:665`, `service.rs:28-30` in
  `framework/docs/perf-baseline/BASELINE-2026-10-19.md`) are **actix dependency sources**, not repo
  paths: read from the registry copies (`actix-http-3.19.0`, `actix-web-4.17.0`) all four still say
  exactly what the baseline claims — `tcp_nodelay: None` defaults, the `if let Some(enabled)` gate,
  the `desired_nodelay` passthrough — so the ruling "symmetric, cannot explain the p50 gap" stands.
  They are now written as `actix-http-3.19.0/src/config.rs:207` etc. so the next reader does not have
  to re-derive that they are outside this repo. `../aether-probe/src/main.rs:98` points at the
  sibling downstream crate by design. The `lib.rs`/`engine.rs`/`config.rs`/`scheduling.rs` AMBIGUOUS
  lines are basename collisions in this workspace, not doc defects.
- **Five real drifts, fixed:**
  - `.project-governance/WORKING_CONTEXT.md` Track-12 wiring note cited `app.rs:1507`/`app.rs:1295`;
    both now sit in unrelated code. Per **B9** the numbers were *replaced by symbol anchors* (the
    `ServeOutcome::Response` arm and the `conn_buffer_charge` rejection, both calling
    `write_http1_to_for_request_version`) plus the one grep that re-derives them, rather than
    re-numbered into the next round of rot.
  - `framework/docs/ADAPTIVE_TREE_SCHEDULING_DESIGN.md` §1 is headed "Current serve path" and cites
    four `app.rs` coordinates that no longer point at those constructs — and its "no bounded queue,
    no rejection" bullet describes the *pre-scheduler* tree this design removed. Relabelled as the
    2026-10-18 audit snapshot with a pointer to `framework/aether/src/scheduling.rs`.
  - `framework/docs/perf-baseline/BASELINE-2026-10-20-SCHED-ROTATION.md` §1 cited
    `engine.rs:403 promote_active(id)`; `promote_active` no longer exists (the fix this baseline
    documents renamed it) and 403 is a brace. Now anchored to `Engine::pump` + `promote_divisible`.
  - `framework/docs/ACTIX_FAIR_COMPARISON.md` F7 cited `connection.rs:305-307` for a recv path; that
    span is now the tail of `accept_data_frame` and the `complete_message` header.
  - `docs/02`, `docs/00_{ar,en}`, `docs/01`, `AETHER_CORE_CAPABILITIES.md`: the live serving loop was
    still drawn as `RequestView::parse`. `RequestView::parse` (`framework/http/src/parser.rs:44`) is
    the `Content-Length`-only variant and is called only by the unused `framework/runtime/src/worker.rs:34`;
    the loop calls `parse_request_incremental` (`parser.rs:262`, `app.rs:1537`). Diagram boxes and
    bullets corrected (the Arabic boxes needed re-padding twice — the content rows are 42 columns).
- **What the citations were hiding — the real finding.** §6 of `ACTIX_FAIR_COMPARISON.md` is a
  "findings and status" table, and re-checking each row against the code showed **four of its seven
  rows describing defects that current code fixes**:
  - **F4** "admit not cancellation-safe" — the exact mitigation the row asks for exists:
    `QueueToken` (`framework/aether/src/scheduling.rs:352-366`), armed at `:226` to cover the
    pre-guard window, disarmed on every normal exit, and the row's own "Required test" is checked in
    as `aborting_a_queued_admit_leaves_no_stranded_job` (`framework/tests/tests/scheduling.rs:228`).
  - **F5** "`static_file` reads with `std::fs::read` on the worker" — it is now an async route using
    `tokio::fs::read` (`framework/aether/src/app.rs:989-994`), tested at
    `static_file_serves_disk_content_over_async_route` (`framework/tests/tests/http_e2e.rs:674`).
  - **F6** keep-alive conformance — three of four sub-claims closed: per-`Version`
    `close_after_response` (`framework/aether/src/serve.rs:134-145`), the frontend stating the
    socket's fate (`app.rs:1660-1663`), comma-tokenised `Connection`
    (`app.rs:2250-2262`, unit test `app.rs:2484`), `keep_alive_timeout` as the between-request idle
    deadline (`app.rs:1936-1940`). Wire tests `http10_requests_close_after_one_response_by_default`
    (`:703`) and `http10_explicit_keepalive_persists_and_is_advertised` (`:756`). The fourth is
    registered as **D7**.
  - **F7** "WebSocket session has no recv timeout" — `WebSocketLimits::read_timeout`
    (`framework/websocket/src/connection.rs:30-42`, 120 s) bounds each socket wait in `recv`
    (`:146-149`), is handed to every upgraded session (`app.rs:1771-1775`) and is operator-tunable
    (`app.rs:1053-1056`). **Nothing proved it**, so the row was not just rewritten: two tests were
    added (see the code slice), and F1's "(259 tests)" was dated as the 2026-10-18 reading.
  - The Finding and Evidence columns stay verbatim as the 2026-10-18 record; only Classification and
    Status moved, and §6 now says so above the table.
- Non-`rust` fences: `C:/tmp/t27/otherlang.py` listed every tag in tracked markdown; 4 `text` fences
  hold rust-like bodies and all four are explicitly labelled excerpts or reader-owned sketches, so no
  change. The 9 toml/bash fences were read line by line against the tree for the first time:
  `docs/DEPLOYMENT.md`'s `[profile.release]` matches `framework/Cargo.toml:47-55` (incl. `panic =
  "unwind"`, whose cited test `handler_panics_are_isolated_to_one_response` exists at
  `framework/tests/tests/http_e2e.rs:943`); `basic_api` and `scheduling_demo` are real `[[bin]]`
  targets (`framework/examples/Cargo.toml:14-24`); the `h2_interop_server` command was actually run
  here (`cargo build --release -p aether-tests --example h2_interop_server`, 2m36s, artifact
  3,958,784 B) and that build is what surfaced D6's live cost — `Compiling aether-runtime` on every
  build; `BASELINE-2026-10-20-SCHED-ROTATION.md`'s `git revert f909c78` names a real commit.
- **What the docs promise about tooling — registered as D8, not fixed.** Sweeping the toolchain
  sentences turned up no MSRV anywhere: `git ls-files "*Cargo.toml" | xargs grep -c rust-version`
  reports 0 for all 19 tracked manifests, while `framework/README.md:185` says the verified toolchain
  is rustc 1.98.1 (matching `rustc --version` here). The sentence is accurate as a record; it is not
  a floor, and declaring one across 19 crates plus downstream `my_cool_site` is an owner call.
- **Code slice**: `framework/websocket/src/connection.rs` +37 lines inside `#[cfg(test)] mod tests`
  only — `silent_peer_is_failed_by_the_idle_deadline` and `a_ping_resets_the_idle_deadline`. The
  second one is the load-bearing half: it asserts a ping resets the deadline, so a future change to a
  session-wide deadline fails it instead of silently killing heartbeats. Non-vacuity argument rather
  than a mutation run: `WsError::IdleTimeout` is constructed at exactly one place
  (`connection.rs:149`) and `grep` shows no other producer.
- Verification, as run: `cargo test -p aether-websocket` ×3 → 25 passed each, and the two new tests
  appeared in both orders across the repeats; then each test **alone**, which is where the handover
  command I first wrote turned out to be wrong. `--exact <bare function name>` matches nothing —
  `--exact` compares against the full `connection::tests::…` path — and libtest prints
  `test result: ok. 0 passed; 24 filtered out` with exit 0 anyway, so the command I handed the owner
  would have looked like a pass while running zero tests. Fixed at the source, not in the claim: the
  full paths were re-listed with `--list` and each test re-ran alone (1 passed each), then five
  repeats of the crate with alternating order for the two timing assertions. `cargo test --workspace` → **468 passed / 0 failed /
  1 ignored** = 268 unit + 195 integration across 15 targets + 5 doc; the parser
  (`C:/tmp/t27/counts.py`) reproduces **466 = 266 + 195 + 5** on `C:/tmp/t25/test5.log`, so the split
  is the same method, not a new one. `cargo check --workspace --all-targets` → exit 0, 0 warning
  lines. `cargo clippy --workspace` → exit 0, 46 `^warning` lines, 16 distinct lints, none in the
  `correctness` group, 0 errors; `--all-targets` → exit 0, 0 errors, 97 top-level warning lines
  (114 by the per-target summaries), `aether-websocket` contributing none. `cargo fmt` not run — D4
  records it as a non-gate and the websocket crate alone already had pre-existing diffs. The doc
  fence harness was re-run over this tree too (`C:/tmp/t27/run14.log`, after `run12`/`run13`): still
  **95** rust blocks, **14/14** programs, **48/62** fragments, **17/19** declaration listings, and the
  failure *name list* is set-identical to `run11.out` — the same 16, none added by B15.
- Count sweep: 466 → 468 updated in root `README.md`, `framework/README.md`, `BASELINE_MEASUREMENTS.md`
  (its `aether-websocket` row 23 → 25), `FEATURE_COMPLETENESS_MATRIX.md` (×2), `PRODUCTION_READINESS_REPORT.md`
  (×4) and the WORKING_CONTEXT status line. Every older figure in those same sentences is kept and
  labelled as its own reading — 455/458/459/462/466 — because they are history, not errors.
- Limits: no runtime verification of docs (B14's same limit); the new tests exercise
  `WebSocket::recv` over a `DuplexStream`, not a real socket and not the app-level upgrade path, so
  "wired into every session" rests on reading `app.rs:1771-1775`, not on a wire test; the F4/F6 rows
  inherit tests that already existed rather than new ones. Windows/MSVC only — **PROB-0012 stays
  open**, and no independent agent was used for this slice.

---

## C. Gate-5 claims that held up (with the measurement, so they can be re-checked)

| Claim | Verdict | Evidence |
|---|---|---|
| 455 passed / 0 failed / 1 ignored on the final tree | VERIFIED | `cargo test --workspace` after the `touch`-forced recompile; per-target sum 262 unit + 188 integration + 5 doc = 455, matching §2's split |
| the 1 ignored is the `http/src/response.rs:584` perf microbench | VERIFIED | `#[ignore = "perf microbench; …"]` |
| `cargo build --workspace --release` with no warnings | VERIFIED | 2026-10-21 run, `Finished release … in 2m 38s`, zero `warning` lines in the log |
| `cargo check --workspace --all-targets` clean, exit 0 | VERIFIED | 2026-10-21 run on the final tree: exit 0, zero `warning`/`error` lines. Note this is *not* the clippy scope of B1: rustc does not run the `deny`-by-default clippy correctness lint, so `tls_e2e.rs:452` passes `check` and fails `clippy --all-targets` |
| clippy, lib scope: 39 warnings, none correctness-class | VERIFIED | `cargo clippy --workspace` → exit 0, family list in B1 |
| WS defaults 16 MiB message / 16 MiB frame | VERIFIED | `websocket/src/connection.rs:38-39`; re-priced into the scheduler at `serve.rs:306-308` |
| `max_concurrent_streams` (100) and `max_headers_count` (100) enforced but not operator-configurable | CLOSED 2026-10-22 | was `http/src/limits.rs:15,42` vs `app.rs:567-572` (only 5 fields mapped from `AetherConfig`); now both are `AetherConfig` fields + `AETHER_*` env vars, and `with_config`/`apply_config` share one `AetherApp::limits_for` derivation. `max_connections`, `read_timeout` and `tls_handshake_timeout` still have no public setter |
| `WebSocketLimits` **is** operator-configurable | VERIFIED | `AetherApp::with_websocket_limits` — locate with `grep -n "fn with_websocket_limits" aether/src/app.rs` (this row cited `app.rs:1041` until 2026-10-23, when a hand check showed 1041 is an argument in the static-asset closure several functions earlier; the real signature is at `:1056`, doc comment from `:1053`. Per **B9** the row now carries a symbol anchor instead of a fresh coordinate) |
| subprotocol negotiation / permessage-deflate not implemented | VERIFIED | `websocket/src/lib.rs:6`; no `sec-websocket-protocol` reference anywhere in `websocket/src` or `aether/src` |
| TLS: OCSP attach-only, no revocation enforced | VERIFIED | `aether/src/tls.rs:19-20, 156-159`; `DEPLOYMENT.md:115` and matrix `:256` state the limit |
| JWT not reachable from `aether` | VERIFIED | `aether/Cargo.toml` dependencies list has no `aether-security` |
| fuzz target compiles, was never fuzzed | VERIFIED | `tests fuzz_targets\http_parse_fuzz.rs … 0 passed` in the test run; no `cargo-fuzz` corpus in the repo |
| extension payloads are not priced by the scheduler memory budget (PROB-0016) | VERIFIED | `grep -rn "extension" scheduler/src/*.rs` → no matches |
| the read buffer's reserved block, not its length, is the memory a large upload really holds (PROB-0008) | VERIFIED by falsification, 2026-10-23 | with the read site temporarily on `conn_buf.len() as u64`, `buffered_body_is_priced_by_the_block_the_allocator_handed_out` failed and its `--nocapture` poll trace held `registered_memory_bytes` at **1,474,617 B** for **1,441,792 B** uploaded; on the capacity charge the same test passes (`scheduling` target 15/15). The companion release policy is equally measured: replacing only its `if` condition with `if false` makes the pre-existing `idle_sockets_are_charged_what_they_hold_not_what_they_could_reach` fail at `registered_memory_bytes: 1073031`. Both temporary edits were reverted and the revert confirmed by `grep` before the gate run |
| extensions slice test counts (8 unit / 6 wire / 3 over h2 / fresh-map non-alloc) | VERIFIED | `grep -c` on `aether/src/extensions.rs` → 8; `tests/tests/extensions_e2e.rs` → 6; `http2_e2e.rs:1399,1423,1460`; test at `extensions.rs:148` |
| live WS session at shutdown is aborted, no close frame | VERIFIED as code, **tested on the wire since 2026-10-22** | `tokio::spawn(handler(...))` in the WS handoff arm of `aether/src/app.rs`, and `session.abort()` (= `JoinHandle::abort`) in its `conn_shutdown` branch — locate with `grep -n "session.abort()" aether/src/app.rs` rather than a line number, which drifts (B9). Pinned by `shutdown_aborts_a_live_websocket_session_without_a_close_frame` (echo round-trip proves the session is live, then EOF with zero bytes and the handler's post-loop counter still `0`). Falsified by detaching instead of aborting: the client's post-shutdown read timed out. §3 still counts "graceful close on shutdown" as missing, and that is unchanged |
| Linux/macOS | UNVERIFIED, environmentally blocked | `PROB-0012` open; no WSL, no container runtime on this host |

---

## D. Open gaps that are not defects (keep visible, don't re-litigate)

D1. `PROB-0012` — no Linux/macOS run of any kind. Every number in this file is Windows-only.
D2. ~~No wire test for: 405-before-chain on a WS route (B5), chain-skip assertion on the h2 `400`
    (B6), a hand-built `101` with no handoff (A4), shutdown-abort of a live session (C, last row).~~
    **All four closed 2026-10-22**, each falsified against its own target fault — see A4/A5, B5/B6
    and `PRODUCTION_READINESS_REPORT.md` §14 for the transcripts. The suite moved 455 → 458.
D2b. New decisions opened by that work: whether to keep the WebSocket branch's duplicate
    method guard (A5) — **decided 2026-10-22: keep it, each layer documented**; the behaviour choice
    for a hand-built `101` (A4, candidate (a) measured surgical) — **decided 2026-10-22: refuse with
    `500`, implemented and tested, suite 458 → 459**; and whether graceful shutdown should send a WS
    close frame instead of aborting the task — still open, and the new test pins it as *current*
    behaviour, which is not the same as being right.
D2c. Opened while implementing A4: a middleware-authored `101` on a **non-WebSocket** route is still
    served (A6), and the A4 refusal adds no extra log line — `LoggerMiddleware` already records the
    `500` as the response status, and a per-request `eprintln!` there would be an unbounded
    client-influenced stderr write.
D3. Owner decisions still unmade: PROB-0004, PROB-0005 (two header stores),
    PROB-0009, PROB-0011, PROB-0015, PROB-0016 (extension pricing), PROB-0017 and PROB-0018 (see D5),
    PROP-0001, and the `enable_h2c` naming. (PROB-0014 was decided and closed 2026-10-22: the configuration object was
    chosen over a new `AetherApp::with_limits` setter. PROB-0008 was decided and closed 2026-10-23:
    the connection charge follows the allocator's block, and the idle-socket price is untouched
    because the initial 8 KiB sits inside `CONN_BASE_MEMORY`, so no admitted-connection count moves.)
D4. `cargo fmt` is not a gate: `cargo fmt --all --check` reports 567 diff blocks across 66 files
    (recounted 2026-10-22; 558 before the behaviour-test and `101` slices), all in the
    hand-formatted style the tree already uses; deliberately not run as part of any round.
    Re-run as a measurement on 2026-10-23: **574 hunks, still 66 files** — the file set has not
    grown, so the +7 sits in code tracks 26-28 added to already-deviating files. B15's one `.rs`
    change was attributed rather than assumed: rustfmt over the HEAD blob and over the working
    `framework/websocket/src/connection.rs` both give 8 hunks at identical lines (8, 67, 169, 203,
    263, 286, 720, 727), none inside the 604-641 region added there, so the new tests are fmt-clean
    and the pre-existing deviations are untouched.
D5. Two gaps found while closing PROB-0008 and registered instead of fixed, because each changes
    when work is shed and neither has a test that reads the value today:
    **PROB-0017** — the HTTP/1 `write_buf` is the response-side mirror of the read buffer: the whole
    response is serialised into a per-connection `BytesMut`, `clear()` between requests never shrinks
    the block, and the registration does not include it at all, so a large response leaves ~its size
    in reserved memory on an idle socket for the life of the connection.
    **PROB-0018** — `http2.rs::read_body` re-prices with a per-DATA-frame `chunk.len()` delta
    (`StreamCharge::buffer_grow`), so the HTTP/2 path still prices length where HTTP/1 now prices the
    block; `Vec::reserve` grows to `max(2*capacity, needed)`, so the first frame lands exactly and
    later ones can double it.
D6. `framework/aether/Cargo.toml:12` declares `aether-runtime = { path = "../runtime" }`, and nothing
    in the shipped crate references it: `grep -rn "aether_runtime" --include=*.rs framework` returns
    nothing at all (not even inside `framework/runtime/` itself), and `cargo tree -p aether
    -i aether-runtime` shows exactly one edge (`aether` → `aether-runtime`). That crate's own
    `lib.rs:3-9` says it is a legacy prototype that nothing uses and that its `handle_connection`
    drops split requests, never enforces `Host` and applies no I/O timeouts. So every downstream
    install of `aether` today pulls a crate whose lib doc says "Do not treat it as supported API".
    Registered, not removed: deleting a manifest line is a publish-payload change and the owner's
    `2026-10-22` ruling keeps that decision separate from doc work. Found while verifying the
    `docs/02` §2 claim about `RequestArena` (its only live-looking use is in this dead crate).

D7. No `max_requests_per_connection` cap anywhere in the workspace — surfaced 2026-10-23 while
    re-checking `ACTIX_FAIR_COMPARISON.md` F6, whose four sub-claims turned out to be three fixes
    plus this one absence (`grep -rn "max_requests|requests_per_connection" --include=*.rs framework`
    returns nothing). This is a missing operator knob, not a conformance break — RFC 9112 does not
    require a per-connection request cap. Registered as an owner decision alongside `enable_h2c`
    naming, not fixed here: adding a cap changes the keep-alive contract every benchmark measures.

D8. No MSRV is declared anywhere, while `framework/README.md:185` states "the verified toolchain is
    rustc 1.98.1". Checked 2026-10-23 over all 19 tracked manifests
    (`git ls-files "*Cargo.toml" | xargs grep -c rust-version`): every count is 0. The README sentence
    is true as a record of what this workspace was built with — it is not a floor, and nothing makes
    it one, so a consumer on an older 1.85-plus toolchain gets a resolution or compile failure rather
    than a Cargo error. Registered, not fixed: adding `rust-version` is a public compatibility
    promise across 19 crates and downstream `my_cool_site`, and choosing the floor is an owner call.

---

## E. Improvement backlog — structure and efficiency (registered, NOT authorized)

The owner's standing rule applies to every line: feature parity first, efficiency second; never
weaken a required feature to save RAM/CPU; **the owner runs the benchmarks** — the agent hands over
the command, it does not report a speed claim. Nothing below has a measurement behind it, so nothing
below may be described as an improvement.

| # | Item | Why it is plausible | What must be measured first | Gate |
|---|---|---|---|---|
| E1 | Route/matcher lookup shape: radix trie vs alternatives for the hot prefix set | The trie already exists; a different structure only pays if lookups show up in a profile | allocations/req **at 8 connections** (deltas scale with connection count) + CPU/req | parity exists → needs a profile, not a refactor |
| E2 | Header storage: the public `HashMap` + private multi store (two stores) | Merging them removes one copy per request **and** settles PROB-0005 — the correctness argument is stronger than the memory one | cost of a write-through single store on the request path; must not break `header_values()` ordering | blocked on PROB-0005 (owner decision) |
| E3 | Per-request allocations: `Bytes`/buffer reuse for the read buffer and response write | `BytesMut::with_capacity(8192)` per connection exists; response formatting pre-formats into one buffer | allocations/req at 8 conns; keep-alive vs one-shot shape | no claim without a same-session A/B |
| E4 | Mutex on the handoff slot (A1) | The slot is per-request and uncontended; an `UnsafeCell`/`Cell` with a `Send` wrapper would remove one lock pair per upgrade | the lock-HOLD cost measured at the instrument floor, on the upgrade path only — not on HTTP | parity is fine today; only worth it if upgrades become hot |
| E5 | `Arc<Mutex<…>>` scheduler admission (admit + pump) | Project memory says the HOLD cost is ~0.9 µs/req, half of it in admit+pump; sharding was previously *refuted* as a fix | do not re-propose sharding; any change needs a new measurement, same-session A/B, rotated order | refuted once — reopen only with evidence |
| E6 | WS frame path: copy-free reassembly, bounded pooling/arena for message buffers | 16 MiB + 16 MiB re-pricing per session is a large nominal charge | live CPU/req on an echo workload; peak RSS with N sessions; bounded pool vs unbounded | no WS benchmark exists at all |
| E7 | Sort/index by search key vs memory layout (AoS vs SoA) | Ordering data by the lookup key is not the same as ordering it in memory; relevant to the route table and header lines only if a profile shows cache misses | cache-level measurement this laptop cannot produce reliably | not actionable on this host |
| E8 | Response-body streaming / `sendfile` | Listed as missing parity, not as an optimization | n/a — it is a feature gap, so parity-first says do it before tuning | parity gap, not perf work |
| E9 | Separate receive vs upload timeout; client-disconnect cancellation; typed error mapping | Named repeatedly as next parity candidates | error mapping is coherence-blocked in Rust; cancellation needs a wire test to mean anything | parity work, then measure |

Standing guardrails to respect when any E item is picked up: closed-loop p50 against concurrency is
Little's law, not a server property; client shape flips results on this 8-core box (a withdrawn
topology claim proved that); release-vs-release, identical work, repeats, CPU/RAM, confirmed vs
possible only.

---

## F. Gate-6 split constraints (measured, plan only — nothing executed)

### F1. File-level stage attribution (29 modified + 5 untracked)
- **HTTP/2 + transport stage**: `aether/src/transport.rs`, `aether/src/tls.rs` (ALPN offer),
  `aether/src/lib.rs` (doc), `http/src/limits.rs` (`max_concurrent_streams`),
  `http/src/response.rs` (`sanitize_field_value` shared with h2), `aether/Cargo.toml`,
  `Cargo.lock`, `tests/Cargo.toml`, untracked `aether/src/http2.rs`, untracked
  `tests/tests/http2_e2e.rs`, untracked `tests/examples/h2_interop_server.rs`,
  `tests/tests/tls_e2e.rs` (ALPN order), app.rs hunks `-28, -130, -468, -509, -914, -964, -1261,
  -1282, -1389` and one line of `-1117`.
- **Extensions stage**: untracked `aether/src/extensions.rs`, untracked
  `tests/tests/extensions_e2e.rs`, `aether/src/extract.rs` (`Extension<T>`), app.rs hunks
  `-153, -170, -195, -215, -1404`.
- **WS middleware stage**: `aether/src/serve.rs` (all 4 hunks), `tests/tests/http_e2e.rs` (all 10
  added tests are WS), `tests/tests/scheduling.rs` (the completion tally changed *because* the
  upgrade request now dispatches), app.rs hunks `-182, -435, -454, -495, -794, -803, -1804, -1926`
  plus one line of `-1117`.
- **TLS polish**: app.rs hunk `-1100` (`(tls required)` banner) belongs to no stage above; it is a
  TLS follow-up and can ride the HTTP/2 commit or stand alone.
- **Docs**: every doc file touched carries edits from all three stages.

### F2. Dependency edges found in the code (these force the order)
1. `aether/src/http2.rs:264` constructs `extensions: crate::extensions::Extensions::new()` →
   **HTTP/2 cannot be committed before Extensions** (compile error, not a style preference).
2. `tests/tests/http2_e2e.rs` contains 3 extension-over-h2 wire tests → same edge, also at test
   level.
3. `tests/tests/http_e2e.rs::a_websocket_upgrade_runs_the_app_middleware_chain` uses
   `insert_extension`/`extension::<WsMarker>()` → **WS tests depend on Extensions**.
4. WS does **not** depend on HTTP/2: `allows_upgrade` and the `WebSocketUpgrade` outcome already
   exist at HEAD (`git show HEAD:framework/aether/src/serve.rs` → 3 hits), so the WS patch applies
   to the HEAD core.
5. Extensions depends on neither: `extensions.rs` is self-contained and the app.rs EXT hunks touch
   no h2c/WS lines.
6. `tests/tests/scheduling.rs` must move **with** the WS commit: at HEAD it asserts
   `completed == 0`, and that assertion is only correct while the upgrade request still skips the
   chain. Shipping it in the HTTP/2 commit would make that commit's own suite fail.

Net: **Extensions → HTTP/2 → WS middleware** is the only order that compiles and stays green at
each step. The order the owner suggested (TLS/HTTP-2 first) is blocked by edges 1–3.

### F3. The one genuinely mixed hunk
`app.rs @@ -1117,16 +1290,21` adds `let h2c = app.h2c;` (HTTP/2) and
`ws_middleware: app.ws_middleware,` (WS) inside the same `ServiceCore` construction. They are
separated by more than three context lines, so `git add -p` → `s` can split them, and the doc
comment lines in between must be assigned to whichever commit takes them. **This has to be verified
by building each intermediate tree, not assumed.** Same caution for the small comment-only edits in
`-1100`/`-1261`.

### F4. Test command per commit (to run before each `git commit`, all Windows-only)
Expected counts are deliberately **not** predicted here. HEAD's own suite total was not measured in
this round — measuring it means a clean tree or a second worktree, and the working tree must stay
untouched until the split is executed. Each commit must therefore record the number it actually
prints, and the delta against the previous commit is the stage's own test count.
- Extensions commit: `cargo test --workspace`, then targeted
  `cargo test -p aether --lib extensions` and `cargo test -p aether-tests --test extensions_e2e`.
- HTTP/2 commit: `cargo test -p aether-tests --test http2_e2e --test tls_e2e` plus the workspace
  run; `cargo check --workspace --all-targets` must stay exit 0.
- WS commit: `cargo test -p aether-tests --test http_e2e --test scheduling` plus the workspace run;
  re-run the two falsification checks if the status guard is touched (`left: 101, right: 202` /
  `left: 101, right: 503`).
- Any commit: `cargo build --workspace --release` clean, and `cargo clippy --workspace` (lib scope)
  clean of correctness lints. `--all-targets` is usable as a gate since B1 closed (2026-10-22).
- Docs/governance: one final commit (`WORKING_CONTEXT.md`, `problems.json`, `event_log.jsonl`,
  `PROJECT_MAP.md`, all `docs/*`) rather than hand-splitting doc paragraphs, because F1 shows every
  doc file mixes stages; splitting them line-by-line buys review granularity nobody can verify.

### F5. Honest verdict on separability
The **code** splits into three reviewable commits along stage lines with one hand-split hunk (F3)
and a forced order (F2). The **docs do not** split cleanly by stage, and the governance files
(`problems.json`, `event_log.jsonl`, `WORKING_CONTEXT.md`) are append-only histories of all three
rounds. So the plan is 3 code commits + 1 docs/governance commit, and the claim "each commit is
independently reviewable and testable" is true for the code and **not** true for the documentation.
