# Improvement register — 2026-10-21 (pre-commit audit, Gates 4–6)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-10-21-improvement-register.md`
- role: governance-notes / kind: markdown / status: live
- size: 1237.6 KiB, 11856 line(s), sha256 `38fd9a597482`
- modified: 2026-11-18

## Gist (first paragraph of the read window, verbatim)

- **Problem and scope.** Tracks 203-205 bounded and drained every close path, and each test they added pins one mechanism where it fires. None answered the question a client actually asks: can it tell a complete response from a truncated one, and does a peer that stops reading cost the server a bounded interval rather than a task? This track answers that with hostile-peer probes against a real TLS listener and then pins what the probes verified. The probe was a scratch crate in `C:/tmp/t206-probe` depending on this tree: an rcgen CA and leaf for `localhost`, `workers = 2`, a configurable `max_response_time`, `/health`, and `/big` answering 32 MiB of `x`. The clients were Python `ssl` sockets with `suppress_ragged_eofs=False`, a `set_recv_buffer_size(4096)` window on the stalled one, and `netstat -ano` rows to see the server side of each connection. No production code changed: every observation matched what the earlier tracks installed. - `.project-governance/notes/2026-10-21-improvement-register.md:11227`

## Headings (newest 8 of a chronology)

- ## Track 206 - The close contract the 203-205 fixes installed, probed on a live TLS listener and pinned (2026-11-13)
- ## Track 207 - The multipart body parser joins the fuzz campaign, and the coverage is shown to bite (2026-11-13)
- ## Track 208 - Nine documents lose their dead anchors and their mis-worded Arabic, and nothing else moves (2026-11-13)
- ## Track 209 - Five stale test counts in three live documents are re-derived, and the name census is re-pinned (2026-11-13)
- ## Track 210 - the comparison matrix runs on the delivered tree, and no figure from it is promoted into a record (2026-11-13)
- ## Track 211 - the certified comparison round enters the record with its provenance, its band and its limits stated (2026-11-13)
- ## Track 212 - every project text file becomes a quotation index instead of prose to be re-read (2026-11-16)
- ## Track 213 - the digest layer is repaired against independent audit rounds until no critical decision is lost (2026-11-18)

## Key lines (verbatim)

- [number] **Problem and scope.** Tracks 203-205 bounded and drained every close path, and each test they added pins one mechanism where it fires. None answered the question a client actually asks: can it tell a complete response from a truncated one, and does a peer that stops reading cost the server a bounded interval rather than a task? This track answers that with hostile-peer probes against a real TLS listener and then pins what the probes verified. The probe was a scratch crate in `C:/tmp/t206-probe` depending on this tree: an rcgen CA and leaf for `localhost`, `workers = 2`, a configurable `max_response_time`, `/health`, and `/big` answering 32 MiB of `x`. The clients were Python `ssl` sockets with `suppress_ragged_eofs=False`, a `set_recv_buffer_size(4096)` window on the stalled one, and `netstat -ano` rows to see the server side of each connection. No production code changed: every observation matched what the earlier tracks installed. - `.project-governance/notes/2026-10-21-improvement-register.md:11227`
- [decision] A client with a 4 KiB receive window that never read after its request absorbed 131,072 bytes (128 KiB) and was released 1.52 s into a 2 s `max_response_time`: the server-side `netstat` row disappeared while the client-side row stayed ESTABLISHED, which is the peer's own socket and not evidence against the release. - `.project-governance/notes/2026-10-21-improvement-register.md:11243`
- [decision] **Tests added.** Two `tls_e2e` tests (13 -> 15) and two helpers: `client_config`, so the connector is built once and can be handed a receive window, and `tls_connect_with_window`, which sets `set_recv_buffer_size` on a `TcpSocket` before connecting. `a_complete_response_over_tls_ends_with_close_notify` asserts 200 and `pong`, then requires a second read to return 0 within 2 s - a truncated record would surface as an error instead. `a_peer_that_stops_reading_is_released_within_the_write_budget` sends `/big` (64 MiB) from a 4 KiB window, proves a second client is answered while the first is stalled, and then awaits `server.stop()`: the graceful drain joins the connection tasks and the harness panics after 10 s, so that call only returns once the write path gave the stalled peer up. The body must outgrow loopback's buffering (8 MiB fit with no reader; 64 MiB does not), and the release is observed through the drain rather than by reading the socket, because reading lets the writer make progress and hides the defect; both reasons are in the test's doc comment. - `.project-governance/notes/2026-10-21-improvement-register.md:11253`
- [number] **Sensitivity.** Three mutants, each reverted from a sha-checked copy and the hashes re-verified afterwards (`app.rs` `dba2af0ac09ddd7af04dac02e88a2af31c821710b76e7edd780f54e0d2b1b2ab`, `transport.rs` `e9e006d0057212654990a7235df38805832765e7ebf0be7d7155dfd8efdb816c`). (A) the `tokio::time::timeout` around the response write removed: the stalled-reader test goes red after 10.22 s with the harness's "server did not finish graceful shutdown within 10s". (B) `write_timeout` set to `max_response_time + 3600 s`: red after 10.07 s - the test measures the bound, not the particular number. (C) `Stream::Tls(_) => true` in `shutdown_within`: the close_notify test goes red in 1.02 s with rustls's "peer closed connection without sending TLS close_notify", and the existing 408 test goes red with it, because that refusal now shares the helper - recorded, not "fixed". On the restored tree both new tests are green (0.73 s and 1.02 s, the target 15/15 in 6.02 s). - `.project-governance/notes/2026-10-21-improvement-register.md:11273`
- [number] **Evidence and limits.** Windows loopback only, a 4 KiB client receive window, and the probe lived in scratch (`C:/tmp/t206-probe`, deleted after the track); what it observed is recorded above and every behaviour it produced is now a checked-in test. No benchmark ran and nothing here is a performance number. The fraction of the budget a release consumes is not observable from the client, and the tests pin the bound, not how often a real deployment spends it. - `.project-governance/notes/2026-10-21-improvement-register.md:11285`
- [verdict] **Census.** Suite 986 passed / 0 failed / 1 ignored over 64 `test result:` lines (http_e2e 108, scheduling 24, integration 451 across 30 targets, unit 514 over 19 runs, doc 21 over 15 doc runs; running sum 987); citations 123 in 17 live documents, 86 distinct spans, 0 findings, names 393 qualified / 1477 bare (36 sheltered, 10 other-crate, 1 proposal); evidence 36 documents, 0 findings; counts 6 documents, 0 findings; govtests 219 + 98 = 317; harness 45 PASS / 0 FAIL; validate exit 1 with exactly its four pinned findings. `config.rs` is 251 lines (sha `44e2031bc18d27542c7a6fb8b99dcdbc006b8ecd7670ebe3c83600b680e8849b`), `tls_e2e.rs` 926 lines (sha `cb55ce5f17da1c8893412db4889bfd3b4c292562d5a063b2bfe065254530bb7b`). - `.project-governance/notes/2026-10-21-improvement-register.md:11291`
- [verdict] **Gates (2026-11-13).** The first ladder on this tree failed `counts` and `govtests` on five findings, all in this track's own document edits: the bare-name figure had moved 1476 -> 1477 in three documents, two current-tense counts still held the track-205 reading (integration 449, passed 984), and the newest reading duplicated the older one's cross-check wording so a one-sentence pin matched twice. The fix reworded the older reading into the historical form and moved every current-tense figure to this run's. Two ladders then ran back to back on the changed tree with no edit between them and reproduced the same nine green - fmt, clippy, tests, cite, evidence, counts, govtests, harness and validate - with `validate` at exit 1 carrying only its four pinned findings, and the same census. - `.project-governance/notes/2026-10-21-improvement-register.md:11300`
- [decision] **Implementation.** `exercise` is now a thin wrapper over a new `exercise_with_outcome`, which returns the old hash plus a `MultipartOutcome` so a test can assert what the branch actually parsed instead of only that nothing panicked. `exercise_multipart` recovers the boundary from the body's own opening delimiter line (strip `--`, cut at CR/LF, strip trailing space/tab, refuse empty, longer than `MAX_BOUNDARY_LEN`, or any CR/LF/NUL/byte >= 0x80), so a mutated but still well-formed form keeps reaching the part loop instead of failing the same content-type check every time; a body with no recoverable line gets a derived ASCII boundary that cannot occur in it. Both entry points then run on the same bytes: `parse_with_boundary`, and `parse` through a synthesized `multipart/form-data; boundary="..."` header built by `quote_parameter`, so the quoted-string parameter path is exercised too. `mix_multipart` folds the boundary's origin and length, the deep parse's part count or error code, and the content-type entry's own result into the campaign hash; the four branch tests prove that fold is injective over part count and refusal kind. The oracle asserts, for any input: consumed bytes never exceed the input; a part list never exceeds `MAX_PARTS` or `MAX_PART_HEADERS`; no part reports an empty name and no header an empty name; and the track-130 multi-byte parameter (`name="x\é"`) parses and then stops at the empty body with `MalformedBody` - the regression is now driven from the parameter path on every input rather than assumed. A pointer-containment oracle was considered and dropped: safe Rust's borrow type already carries it, so it would have been a vacuous assertion. - `.project-governance/notes/2026-10-21-improvement-register.md:11321`
- [decision] **Tests added.** Four `aether-fuzz` tests (4 -> 8): `the_boundary_is_recovered_from_the_body_only_when_it_can_be`; `the_multipart_branch_reaches_the_part_loop`, which asserts a two-part body yields `deep == Ok(2)` and `content_type == Ok(2)` and that a GET body yields `MalformedBody` with no recovered boundary; `an_empty_name_is_refused_rather_than_reported_as_present`; and `the_multipart_outcome_feeds_the_campaign_hash`. The first draft of the empty-name test asserted a successful parse with the part dropped and panicked instead: the parser refuses `name=""` with `InvalidContentDisposition` rather than dropping the part, so the test became a refusal pin and seed 17 an empty-name body - recorded because it changed what the oracle claims. - `.project-governance/notes/2026-10-21-improvement-register.md:11340`
- [verdict] **Sensitivity.** Two mutants, each reverted afterwards; `git status` shows `multipart.rs` unmodified at sha `b4f388971a60136a1276e614f87499ffd5e3bc397bcf9f0296472fb9fa690aca`. (A) removing the track-130 clamp (`next.delimiter_start.max(cursor)`, `multipart.rs:117`) makes seed 14 panic at seed replay with `slice index starts at 5 but ends at 3`, exit 1, artifact saved - the artifact is exactly the seed that is now committed. (B) relaxing the empty-name guard (`multipart.rs:309`) makes the oracle's own assert fire at seed replay with `parse_with_boundary: an empty part name was reported as present`, exit 1. Both are caught before a single mutation runs, which is the point of committing the shapes. - `.project-governance/notes/2026-10-21-improvement-register.md:11356`

## Decision coverage (verbatim)

### Improvement register — 2026-10-21 (pre-commit audit, Gates 4–6) - `.project-governance/notes/2026-10-21-improvement-register.md:1`

Scope rule in force while this register is written: **no performance work and no code changes**
until Gates 5 and 6 are finished. Every entry below is a *record*, not an authorized change. Each
entry names the action type so the next round can decide separately:
`DOCUMENT` (wording only), `FIX-DECISION` (code change needing the owner's go-ahead),
`MEASURE` (must be measured before any claim), `DECISION` (owner's open choice). - `.project-governance/notes/2026-10-21-improvement-register.md:3`

### A1. `handed_off.lock().unwrap()` is the only panic path that escapes handler isolation - `.project-governance/notes/2026-10-21-improvement-register.md:19`

- Action: **DOCUMENT**. If it is ever changed, the replacement is `expect("uncontended per-request
  handoff slot")` or `unwrap_or_else(PoisonError::into_inner)` — a *decision*, not a default. - `.project-governance/notes/2026-10-21-improvement-register.md:30`

### A2. A chain run in a separate task is not cancelled by a refusal - `.project-governance/notes/2026-10-21-improvement-register.md:33`

`tokio::spawn(next(req))` detaches work. If the guard answers 202 while the forked chain is still
running, the refusal is served, but the spawned chain keeps executing until it finishes on its own;
dropping the `JoinHandle` does not abort it. The same applies to a `select!` where the guard wins. - `.project-governance/notes/2026-10-21-improvement-register.md:34`

### A3. `101` is the handover *authorisation*, not proof the chain completed - `.project-governance/notes/2026-10-21-improvement-register.md:48`

- Action: **DOCUMENT** (done in `app.rs:885-911`, `README.md`, matrix item 18). Changing the shape —
  a `101` as an ordinary `Response` that owns the socket, Axum's design — is a `ServeOutcome`
  redesign and a separate decision, recorded as such in
  `framework/docs/FEATURE_COMPLETENESS_MATRIX.md:484-486`. - `.project-governance/notes/2026-10-21-improvement-register.md:57`

### A4. A middleware could return a hand-built `101` and get it served with no protocol switch — FIXED 2026-10-22 - `.project-governance/notes/2026-10-21-improvement-register.md:62`

  1. *Scoped to a middleware `101` with no upgrade path.* The arm sits inside the WS-route branch and
     keys on the exact status. A guard that **does** call `next` records the context, so its handoff
     still takes the `Some(ctx)` arm and upgrades — proven by the positive control in
     `a_hand_built_101_from_a_middleware_is_refused_with_500` (`101` + the RFC 6455 accept token
     `s3pPLMBiTxaQ9kYGzzhZRbK+xOo=` + session started + echo frame received).
     `the_101_refusal_is_scoped_to_websocket_upgrade_handoffs` pinned the two boundaries as they stood
     on 2026-10-22: a hand-built `101` on a route that is **not** a WS route was still served as `101`
     (body-less, no `Content-Length`, connection stays HTTP/1), and a `103` or a `418` returned on a WS
     route was still served as itself; widening the arm to `chain_response.status < 200` made it fail
     `left: 500, right: 103`. **Superseded for the first boundary by track 58 (A6, 2026-10-25):** the
     test is now named `a_101_without_a_handoff_is_never_served`, a `101` outside a handoff is refused
     on every route and both protocols, and the `1xx`/non-`101` half is unchanged and still pinned. - `.project-governance/notes/2026-10-21-improvement-register.md:89`

### A5. The `405` for a non-`GET` on a WS route comes from the router, not from `serve.rs` — NEW, from falsification (2026-10-22) - `.project-governance/notes/2026-10-21-improvement-register.md:127`

- Action: **DOCUMENT** (done: README, both Arabic docs, `serve.rs` comment, PRR §14). **DECISION**
  (resolved 2026-10-22 by the owner): **keep** the duplicate guard, and document each layer's own
  responsibility — the router decides which methods a registered route accepts and answers the rest
  with `405` + `Allow`; the service core guarantees that nothing which slipped past an earlier check
  can reach the upgrade path. Unifying them was explicitly rejected unless a flow analysis showed the
  guard adds no independent protection; measurement (3) above shows it does. - `.project-governance/notes/2026-10-21-improvement-register.md:141`

### A6. A hand-built `101` on a **non-WebSocket** route is still served as `101` — NEW, found while scoping A4 — **FIXED 2026-10-25 (track 58)** - `.project-governance/notes/2026-10-21-improvement-register.md:148`

- Action: **FIX-DECISION** — **DECIDED AND IMPLEMENTED 2026-10-25 (track 58), option (a).** The agent
  took the decision under the owner's *Decision independence* policy (`AGENTS.md`) rather than leaving
  it queued for an approval turn; nothing about the informational class beyond `101` was decided. - `.project-governance/notes/2026-10-21-improvement-register.md:159`

### B. Gate-5 claim audit — findings that are CONTRADICTED or UNVERIFIED - `.project-governance/notes/2026-10-21-improvement-register.md:189`

Each row states the measurement that produced the classification, so a repeat can confirm or refute. - `.project-governance/notes/2026-10-21-improvement-register.md:191`

### B1. `cargo clippy --workspace --all-targets` does **not** pass — CLOSED 2026-10-22 (track 23) - `.project-governance/notes/2026-10-21-improvement-register.md:193`

- Action: **DOCUMENT** (state the two scopes separately) + **FIX-DECISION** for `tls_e2e.rs:452`
  (`read_exact(&mut byte)`, a one-line test change). Nothing else in the tree blocks pinning. - `.project-governance/notes/2026-10-21-improvement-register.md:219`

### B2. "HTTP/2 and HTTP/3 are not implemented and are not claimed" — CONTRADICTED as written — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:228`

- Re-measured this round, the same sentence carried a *stale count*: it said "27 wire tests on the
  final tree" while the file holds 29 (`grep -c tokio::test tests/tests/http2_e2e.rs` → 29,
  2026-10-22). Corrected to 29 on the current tree with the command attached. That is B7 again —
  closing the claim is not closing the number. - `.project-governance/notes/2026-10-21-improvement-register.md:239`

### B3. Status counts in §3 are stale — CONTRADICTED — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:244`

`PRODUCTION_READINESS_REPORT.md:87-98` claims 94 / 22 / 11 / 3 / 2 = 133 rows. The matrix's own
tally (`:349`, `:357` "Total: 134 rows") matches the measurement; §3 does not.
This is the recurring doc-drift failure mode — re-derive from the file, never from another doc. - `.project-governance/notes/2026-10-21-improvement-register.md:249`

### B4. "Doc tests contain no runnable examples" — CONTRADICTED — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:258`

`PRODUCTION_READINESS_REPORT.md:285`. Measured on the final tree: `Doc-tests aether … 5 passed`.
The `Extensions` examples are the runnable ones (`§12` claims 2; the crate total is 5). - `.project-governance/notes/2026-10-21-improvement-register.md:259`

### B5. "Only two refusals skip the chain" — the 405 half is UNVERIFIED by tests — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:265`

- Action taken: `a_non_get_on_a_websocket_route_is_refused_before_the_middleware_chain` now sends a
  `POST` **with a complete handshake** and asserts `405` + `Allow: GET` + a middleware counter still
  at `0` + no session started + the connection still serving `GET /ping`, then flips that counter to
  `1` on the ordinary request as a positive control. - `.project-governance/notes/2026-10-21-improvement-register.md:274`

### B6. HTTP/2 → 400 on a WS route is asserted as a status, not as a chain skip — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:282`

`framework/tests/tests/http2_e2e.rs` asserted `status == 400` and that the connection keeps serving.
Neither test carried a middleware counter, so neither pinned the stronger claim in
`framework/README.md` ("only two refusals skip the chain") — they would still pass if the chain ran
and every middleware answered 400. - `.project-governance/notes/2026-10-21-improvement-register.md:283`

### B7. The HTTP/2 matrix row cites "16 wire tests" — stale — **CLOSED 2026-10-21** - `.project-governance/notes/2026-10-21-improvement-register.md:294`

`FEATURE_COMPLETENESS_MATRIX.md:164` said "Verified by 16 wire tests (`tests/http2_e2e.rs`)" while
the file had 27. Rewritten to cite the recount command and to label the row as evidence rather than a
re-runnable gate. - `.project-governance/notes/2026-10-21-improvement-register.md:295`

### B8. §11's external-client table is not reproducible from the repository — **CLOSED 2026-10-25 (track 59)** - `.project-governance/notes/2026-10-21-improvement-register.md:299`

- **Re-run done 2026-10-23; commands recorded; the commit decision is still the owner's.** Against
  `cargo build --release -p aether-tests --example h2_interop_server` on the current tree (WS
  middleware, `101` refusal, PROB-0008 pricing and the two idle-deadline tests all present):
  a freshly written Node client — `node C:/tmp/t30/node_h2_interop.js <exe>` — passed **24/24 twice**
  (22/22 on the first pass, before the cleartext-WS and `Upgrade: h2c` probes were added), and the
  hand-framed cap probe — `python C:/tmp/t30/h2_handframed_cap.py <exe> 18976` — passed three times:
  110 `HEADERS` frames at once → 100 × `200`, 10 × `RST_STREAM(7 REFUSED_STREAM)`, 0 `GOAWAY`, next
  request `200 pong`. §11's table now carries a per-row re-run column and the reproduction commands. - `.project-governance/notes/2026-10-21-improvement-register.md:307`

### B9. Per-round clippy line numbers in the governance log drift — keep only the stable form — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:354`

`WORKING_CONTEXT.md` records `serve.rs` clippy locations as (87, 192, 429, 445) in one entry and
(87, 192, 432, 448) in the next; today the same command reports **87, 192, 428, 444**. Each entry was
true when written — the file moved between rounds — so neither is an error, but a reader comparing
two snapshots will find a mismatch. The only statement worth carrying forward is the invariant:
**no `serve.rs` lint location falls inside the upgrade branch (`245`-`330`)**, which is true in all
three snapshots and true now. - `.project-governance/notes/2026-10-21-improvement-register.md:355`

### B11. The stale-count class B7 described is repo-wide, not one row — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:376`

- Re-derived again 2026-10-25 (track 60), this time from `cargo test --workspace` on the current tree
  rather than from a scratch log (50 `test result:` lines): **488 = 277 unit + 206 integration + 5
  doc**, `http2_e2e` 29 → **36** (19 `H2Client::connect` / 14 `connect_plain` / 3 hand-framed,
  classified per brace-matched test body), `http_e2e` 45 → **48**, `scheduling.rs` 15 → **16**,
  `aether` lib 33 → **39** with `http2.rs` 5 → **8**, and the middleware count 32 → **34**
  (13 + 8 + **7** + 6 — the rule is unchanged; `http2_e2e` grew by two). Seven files updated: root
  `README.md`, `framework/README.md`, `FEATURE_COMPLETENESS_MATRIX.md` (evidence bullet, unit row,
  HTTP/2 and h2c rows), `PRODUCTION_READINESS_REPORT.md` §7/§10, `BASELINE_MEASUREMENTS.md` (its
  per-target table, the one table in that otherwise superseded doc that is kept current),
  `GETTING_STARTED_AR.md`, `FULL_FRAMEWORK_DOCUMENTATION_AR.md`. The drift is structural, not careless: each slice added
  tests and edited its own prose, and no slice owned the aggregate paragraphs. The mitigation this
  item already states now has a companion rule — a slice that adds tests re-runs the count, and a
  corrected count is never published without the command that re-derives it. - `.project-governance/notes/2026-10-21-improvement-register.md:417`

### B12. The user-facing docs taught an API that does not exist — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:450`

- `app.get("/x", |ctx| async move { .. })` — the sync `get` requires a non-async handler taking one
  argument (E0593); async closures belong to `get_async`/`post_async` (`:703`, `:735`). - `.project-governance/notes/2026-10-21-improvement-register.md:465`

### B13. B12's declared scope limit was the next batch of phantom APIs — **CLOSED 2026-10-22** - `.project-governance/notes/2026-10-21-improvement-register.md:489`

- `framework/README.md`: **all 7 blocks compile** (verified in a scratch crate whose deps match the
  `Cargo.toml` the README itself shows, including `bytes = "1"`). Correction to the record: my first
  probe reported `bytes::Bytes::from` as E0433 — that was my scratch crate missing a dependency the
  README does declare, not a doc defect. Verified true in that file: the env-var table, the
  `from_env`-is-the-only-zero-guard paragraph, the single-derivation claim, `static_asset`,
  `static_dir_with_cache`, `TestClient`, `use_middleware`, `insert_extension`/`Extension<T>`, `ws`. - `.project-governance/notes/2026-10-21-improvement-register.md:496`

### B14. B13 compiled the docs it had already touched and left the architecture pages unchecked — **CLOSED 2026-10-23** - `.project-governance/notes/2026-10-21-improvement-register.md:566`

B12/B13 covered the four example-heavy docs plus `docs/00/06/08`. Thirteen markdown files were edited
here: the architecture/specification pages `docs/00_framework_specification_{ar,en}.md`, `docs/02`,
`docs/03`, `docs/04`, `docs/05`, `docs/07`, `docs/10_competitive_engineering_report_{ar,en}.md`, plus
`framework/docs/DEPLOYMENT.md`, `framework/docs/AETHER_CORE_CAPABILITIES.md`, and the two stale
`http2_e2e` wire counts in `framework/docs/GETTING_STARTED_AR.md` /
`framework/docs/FULL_FRAMEWORK_DOCUMENTATION_AR.md`. Five files in the same sweep needed no
correction — `docs/06_middleware_and_performance.md` and `docs/08_getting_started_and_examples.md`
compile as written, and `framework/README.md`, `framework/docs/ERROR_HANDLING_GUIDE_AR.md` and
`framework/docs/09_api_reference.md` fail only on the reader-owned fences listed below. - `.project-governance/notes/2026-10-21-improvement-register.md:567`

### B15. B14 left two doc classes unverified — non-`rust` fences and line citations — and the citations were hiding four stale findings plus a fifth in this register's own table — **CLOSED 2026-10-23** - `.project-governance/notes/2026-10-21-improvement-register.md:662`

  - `docs/02`, `docs/00_{ar,en}`, `docs/01`, `AETHER_CORE_CAPABILITIES.md`: the live serving loop was
    still drawn as `RequestView::parse`. `RequestView::parse` (`framework/http/src/parser.rs:44`) is
    the `Content-Length`-only variant and is called only by the unused `framework/runtime/src/worker.rs:34`;
    the loop calls `parse_request_incremental` (`parser.rs:262`, `app.rs:1631`). Diagram boxes and
    bullets corrected (the Arabic boxes needed re-padding twice — the content rows are 42 columns). - `.project-governance/notes/2026-10-21-improvement-register.md:748`

### B16. A citation that resolves through a moving ref stops reproducing the moment that ref moves — **CLOSED 2026-10-23** - `.project-governance/notes/2026-10-21-improvement-register.md:826`

- Sweep as run: `git grep -n "git show HEAD:" -- '*.md'` → **5** sentences that used a past state as if
  HEAD still pointed at it (the three `tls_e2e.rs` ones plus `WORKING_CONTEXT.md`'s scheduler
  falsifiability line and this register's own §F item 4). All five now carry their pinned SHA and the
  measurement that shows the bare form no longer reproduces; after the edits the same `git grep`
  returns **9** lines, of which **4** are these corrections talking about the retired form and **2**
  are the two stale originals sitting directly above their own correction block. A count of a *search
  for text I had just written* is not a property of the tree — the stable statement is the five
  sentences and their SHAs, not the hit count.
  `git grep -nE "git (checkout |reset --hard|rebase |stash)" -- '*.md'` → 2 lines, both governance
  records of what was *not* done, not instructions. The two `rev-list` rows that tell the reader to
  re-run rather than trust the number are the acceptable shape: a moving ref cited for a current fact. - `.project-governance/notes/2026-10-21-improvement-register.md:843`

### B17. Several documented verification commands are true but not reproducible as written — **CLOSED 2026-10-23 (for the ones this round could price)** - `.project-governance/notes/2026-10-21-improvement-register.md:855`

- Reproduced exactly as documented on the current tree: `grep -c tokio::test tests/tests/http2_e2e.rs`
  → **29**; `… tests/tests/scheduling.rs` → **15** (both superseded later the same day by this
  slice's wire tests: `http2_e2e` is **30** and `scheduling` **16** by the identical command);
  `git ls-files "*Cargo.toml" | xargs grep -c
  rust-version` → **0 for all 19** manifests (D8; note the pipeline exits **123**, which is xargs
  reporting grep's misses, not a failed check); `git ls-tree -r --name-only main | grep -c
  '^framework/target/'` → **0**, and the same on `origin/main` → **0**;
  `grep -rn "aether_runtime" --include=*.rs framework` → **nothing** (D6 — the only `aether-runtime`
  edges are the `aether/Cargo.toml:12` declaration and the crate's own `runtime/Cargo.toml:2` name);
  `grep -rn "extension" scheduler/src/*.rs` → **nothing** (PROB-0016);
  `grep -n "session.abort()" aether/src/app.rs` → one site; `grep -n "fn with_websocket_limits"
  aether/src/app.rs` → **1056**, the anchor B9's §C row now carries; `grep -n "conn_buf.len() as u64"
  aether/src/app.rs` → nothing, all three sites use `conn_buffer_charge`;
  `grep -n write_http1_to_for_request_version aether/src/app.rs` → **1675, 1763** (re-run 2026-10-23;
  the second site was 1732 before this slice moved it), the two sites
  `WORKING_CONTEXT.md` names. - `.project-governance/notes/2026-10-21-improvement-register.md:871`

### B18. `cargo clippy --workspace` reports a different lint count depending on the build cache — **CLOSED 2026-10-23** - `.project-governance/notes/2026-10-21-improvement-register.md:902`

Now documented where it can mislead: the gate table in
`framework/docs/PRODUCTION_READINESS_REPORT.md` carries the caveat under the two clippy rows. Any
future "no new lints" claim must state that the cache was forced cold, and a handover command must
include the `touch` step or it is not the measurement the doc describes. Same class as **B16/B17**:
the sentence is true, the instruction is not executable as written. Windows/MSVC only — **PROB-0012
stays open**; no independent agent was used. - `.project-governance/notes/2026-10-21-improvement-register.md:921`

### B19. The phantom-API method cannot see a phantom *output sample* — FIXED 2026-10-25 (track 64) - `.project-governance/notes/2026-10-21-improvement-register.md:928`

- **Method, since the fence cannot be compiled:** re-run the command that would have produced it and
  paste what comes out. Both samples were replaced with captures taken during the track-64 ladder from
  the checked-in binary (`AETHER_PORT=3211 AETHER_WORKERS=1 framework\target\release\basic_api.exe` for
  the banner; the same binary given a second listener on 3212 for E1001 → `os error 10048`, exit 1), and
  the three refuted
  claims are named in Arabic next to the replacement so the correction is legible in the doc's own
  language rather than only in this register. (Those two captures are track-64's; §2b has since been
  re-captured again on 2026-10-25 after the PROB-0024 fix changed the message itself — see the last
  bullet.) - `.project-governance/notes/2026-10-21-improvement-register.md:942`

### B20. A banner that promises "current coordinates" is itself a coordinate claim, and it went stale silently — FIXED 2026-10-25 (track 65) - `.project-governance/notes/2026-10-21-improvement-register.md:967`

- **The generalisation this track should not quietly drop:** a doc that separates "historical, allowed
  dead" from "current" columns has created a claim about its own freshness, and that claim needs a
  re-check the same way a count does. B11's rule (a slice that changes a number re-runs the count)
  extends to: **a track that inserts into a file cited by a table re-derives that table, or the table's
  freshness banner must stop asserting currency.** Tracks 24 through 64 all inserted into `app.rs`. - `.project-governance/notes/2026-10-21-improvement-register.md:986`

### B21. A gate reading taken from a command that aborted early is not a reading — `cargo clippy --workspace --all-targets` never reaches `aether` — CLOSED 2026-10-27 (the condition ended with track 73 slice 2; recorded by track 88) - `.project-governance/notes/2026-10-21-improvement-register.md:996`

- **Not verified, stated:** the pre-existing count of 4 was established by comparing the constructs at
  HEAD, not by running clippy over an exported HEAD tree. The rule this item registers is the one worth
  keeping: **a per-file "no finding names X" claim must come from a command whose own output shows X's
  crate being checked**, and a workspace command that stops early should be reported as "did not reach
  the crate", never as "clean there". - `.project-governance/notes/2026-10-21-improvement-register.md:1016`

### B22. A dated-record marker exempted a document that later tracks kept editing — CLOSED 2026-10-30 (track 104) - `.project-governance/notes/2026-10-21-improvement-register.md:1031`

- **What track 98c did, and did not do.** It annotated the CSRF statements with the document's own
  "Superseded …" pattern rather than rewriting history, corrected the two status counts to 136 rows /
  115 / 5 / 14 as recounted from the matrix's own rows, and left the marker in place. Removing it now
  would turn 22 citations red, most of them historical ones whose "correct" span no longer exists. - `.project-governance/notes/2026-10-21-improvement-register.md:1044`

### C. Gate-5 claims that held up (with the measurement, so they can be re-checked) - `.project-governance/notes/2026-10-21-improvement-register.md:1063`

| subprotocol negotiation / permessage-deflate not implemented | **HALF-CLOSED 2026-10-29 (track 95)** | negotiation delivered: `ws_subprotocols` on `AetherApp`/`RouteGroup`, `websocket/src/handshake.rs::select_subprotocol` (RFC 6455 §4.2.2, the route's declaration order is the preference), the echoed line written by the `101` in `aether/src/app.rs`, and `400` on an unmatched offer. Permessage-deflate stays open (owner-deferred), so `websocket/src/lib.rs` now says only that | - `.project-governance/notes/2026-10-21-improvement-register.md:1075`

### D. Open gaps that are not defects (keep visible, don't re-litigate) - `.project-governance/notes/2026-10-21-improvement-register.md:1087`

D9. **PROB-0009's decision half executed 2026-10-24 — option C′, a dedicated `IntoResponseError`
    trait.** The owner chose C′ over the two alternatives this register put forward: flipping the
    blanket's status to 500, which would rewrite the published contract for every error that is a
    genuine client mistake, and re-bounding `E: IntoResponse`, which the (ii) measurement above shows
    answers `Err` with **200**. C′ is a third thing: a *local* trait that carries a status and nothing
    else, so the 200 path cannot open and the orphan rule still lets the framework implement it for
    `aether_core`'s `AetherError` — the door D5a's (iii) said had no additive opening.
    **What shipped, with the coordinates as they read on this tree.** `framework/aether/src/app.rs`:
    doc comment **83-98** (states both deliberate omissions), trait **99-127** — required
    `error_status()` at 101, `error_code()` default at **105-116** deriving the code from the status
    class (`>= 500` → `E5002`; 404/405/413|431 → `E2002`/`E2003`/`E3002`; anything else 4xx → `E4003`),
    `error_detail()` default at **124-126** returning `None`. Impls: `&'static str` **129-137** and
    `String` **139-147** (400 + their own message), `AetherError` **149-175** (the per-variant status
    match at 151-162: 404, 405, 413, 431, 504, 500×2, 400×4; the code delegated to
    `AetherError::error_code` at **165-167**; the 5xx redaction at **169-174**). The blanket
    `impl<T, E> IntoResponse for Result<T, E>` **177-202** now bounds `E: IntoResponseError` and builds
    `Response::json_status(status, canonical_reason(status), {"error": …, "code": …})`. Re-exported at
    `framework/aether/src/lib.rs:42-45` and in the prelude at `:60-63`.
    **The rule that makes the wire self-consistent:** the `code` in the body comes from the *class of
    the status*, never from a separate guess, so a 4xx cannot carry `E5002` and a 5xx cannot carry
    `E4003`; and a 5xx body reads `"Internal Server Error"` instead of the internal message, because
    an `Io` detail can name a table, a path or a port. `to_diagnostic()`'s redaction note says the
    same thing from the other side.
    **Three supporting changes the decision forced, each measured before it was made.**
    (a) `framework/core/src/error.rs`: `error_code()` **23-43** gained a doc comment at **20-22**
    recording the cross-crate invariant (the arms must agree with the statuses `app.rs:151-162` picks),
    `Io` moved `E1001ServerStartupFailed` → `E5002` at **:37** (`E1001` means *startup failed* and is
    still built where a bind fails) and `Custom` moved `E5002` → `E4003` at **:42** (its `Display` is
    the caller's message and answers 400).
    (b) `framework/core/src/diagnostic.rs`: `E4003`'s doc rewritten at **29-31**, `E5002`'s at **35-36**
    to name what sends it, and the `title()` arm at **:71** changed from "Internal handler error" to
    "Internal server error" — it sat three lines under a doc comment that says "Internal server
    failure", and `E4003` at :69 already owns the handler wording. `grep` for the old string across
    `framework`, `docs` and `.project-governance` found only its own definition and D5a's citation of
    it, and **no test asserts `title()`** — `title()` has exactly one consumer, `format_terminal()` at
    `diagnostic.rs:118`, and the wire body text comes from `canonical_reason`, which is a different
    function (`http/src/response.rs:320`, asserted at `:831`).
    (c) `framework/tests/tests/http_e2e.rs`: `a_handler_error_answers_400_and_says_so_in_the_body`
    **:2460** rewritten to name the trait it now pins, and one new wire test
    `typed_handler_errors_answer_their_own_class` **:2496** registers four routes on a real TCP server
    and asserts status *and* `code` *and* body text for each — `ValidationFailed` 400/`E4002`/message
    shown, `BodyLimitExceeded` 413/`E3002`, `Io` 500/`E5002`/`"Internal Server Error"` (detail
    redacted), `Timeout` 504/`E5002`.
    **The breaking edge, measured rather than asserted.** Four handler shapes compiled against this
    tree in a scratch crate (`C:/tmp/t43/probe`, one `Display`-only type `DbFailure`):
    `-> Result<&'static str, &'static str>` **compiles** (exit 0 — proof the 200 trap stayed shut: the
    `&'static str` `IntoResponse` impl is still there and the blanket still answers it 400),
    `-> Result<&'static str, AetherError>` **compiles** (exit 0), `app.get` with a declared
    `-> Result<&'static str, DbFailure>` **fails** `E0277: DbFailure: IntoResponseError is not
    satisfied`, and `app.get_async` with `Err::<&'static str, DbFailure>` inside an inferred
    `async move` **fails** `E0277: {closure}: Handler<_> is not satisfied` — that diagnostic does not
    name the trait (the string `IntoResponseError` appears 6× in the first log and **0×** in the
    second), so `get_async` users find the trait in `aether::IntoResponseError`, not in the error text.
    Both shapes are written into `ERROR_HANDLING_GUIDE_AR.md` §1أ and `FEATURE_COMPLETENESS_MATRIX.md:235`.
    **The live consumer still builds.** `my_cool_site` (package `threekway`) `cargo check` with
    `framework/aether/src/app.rs` and `framework/core/src/diagnostic.rs` touched first so nothing could
    be served from cache: **9 `Checking aether…`/`Checking threekway` lines, exit 0, 0 warning lines**.
    Its 43 `_async` handlers return no `Result`, which is why D5a's (iv) predicted zero blast radius —
    and the prediction was tested, not trusted.
    **Gates, all re-run on the final tree after the `title()` edit, so every number here belongs to the
    tree this record describes.** `cargo test --workspace`: **475 passed / 0 failed / 1 ignored**, 50
    `test result:` lines, exit 0 — unit 271, integration 199, doc 5; `http_e2e` moved 46 → 47 with the
    new test, both named tests `ok` in the log. `cargo check --workspace --all-targets`: exit 0, **0**
    warning lines. Force-cold `cargo clippy --workspace --all-targets` (every `.rs` touched first): 18
    `Checking` lines, **97** warning lines, **35** `clippy::` instances across **22** distinct lints,
    **0** errors, exit 0 — byte-for-byte the same aggregates as the pre-slice baseline log
    `C:/tmp/clippy31-alltargets.txt`, so nothing in this slice added a lint. `cargo fmt --all --check`:
    **576 hunks across 66 files** vs the HEAD tree's **574 / 66** (HEAD measured from a `git archive`
    export at `C:/tmp/t43/headtree`); the whole +2 is `framework/aether/src/lib.rs` **5 → 7**, because
    the re-export I added made rustfmt re-wrap two import blocks that were already dirty — 66 files on
    both sides, and `app.rs` 40, `http_e2e.rs` 49, `error.rs` 2, `diagnostic.rs` 1 unchanged.
    `C:/tmp/fmt_probe.py` on the final tree reports `inside-my-additions=[]` for all five changed `.rs`
    files: **fmt is still not a gate (D4), but no line this slice wrote is a hunk.** The doc fences were
    re-compiled too (`C:/tmp/t43/doccheck.py`, one scratch crate over the workspace path deps): **66
    fences → 45 compiled, 34 passed, 21 skipped as declarations, 11 failed**, and all 11 sit in the four
    classes that run has always had — 3 harness preamble re-imports (`E0252` on `Duration`/`Serialize`/
    `Deserialize`), 4 `?` conversions the harness declares against `AetherError` (`E0277`, fences in
    `FULL_FRAMEWORK_DOCUMENTATION_AR.md` §TLS and `GETTING_STARTED_AR.md`), 3 snippets that reference
    the reader's own undeclared types (`CheckoutDto`, `DatabasePool`, `CreateItemDto`) and 1 `include_str!`
    resolved from the scratch crate instead of the site root. **None of them is a fence this slice
    wrote**: the new `ERROR_HANDLING_GUIDE_AR.md` example (§1أ, the `ValidationFailed` → 400/`E4002`
    handler) compiled and passed.
    **Not done, and registered as such.** The redacted 5xx detail is *dropped*, not logged:
    `into_response()` has no request in scope, so there is no logger handle and no `X-Request-ID` to
    attach. `PROB-0009` therefore stays **open** with that residual, and `LoggerMiddleware` remains
    println-based in the connection loop (`framework/middleware`) — turning the drop into a log is a
    request-context change, not an error-contract one. Six documents carry the new contract:
    `ERROR_HANDLING_GUIDE_AR.md` (rows :37/:38/:39 + the §1أ table and example),
    `FEATURE_COMPLETENESS_MATRIX.md:235`, `FULL_FRAMEWORK_DOCUMENTATION_AR.md` (the blockquote and code
    comment), `GETTING_STARTED_AR.md:362`, `PRODUCTION_READINESS_REPORT.md` §12 item 5, and
    `docs/09_api_reference.md` (:62 and item 6). - `.project-governance/notes/2026-10-21-improvement-register.md:1745`

### E. Improvement backlog — structure and efficiency (registered, NOT authorized) - `.project-governance/notes/2026-10-21-improvement-register.md:1839`

| E9 | Separate receive vs upload timeout; client-disconnect cancellation; typed error mapping | Named repeatedly as next parity candidates | error mapping is coherence-blocked in Rust; cancellation now has wire tests in all three protocols | all three delivered — typed error mapping on 2026-10-24 (D9, the local `IntoResponseError` trait), the receive deadline (track 84) and disconnect cancellation (track 85) on 2026-10-27. The "remains open" this row carried after D9 was stale; corrected 2026-10-27 (track 87) | - `.project-governance/notes/2026-10-21-improvement-register.md:1856`

## F. Gate-6 split constraints (measured, plan only — nothing executed) - `.project-governance/notes/2026-10-21-improvement-register.md:1865`

### F1. File-level stage attribution (29 modified + 5 untracked) - `.project-governance/notes/2026-10-21-improvement-register.md:1867`

- **TLS polish**: app.rs hunk `-1100` (`(tls required)` banner) belongs to no stage above; it is a
  TLS follow-up and can ride the HTTP/2 commit or stand alone. - `.project-governance/notes/2026-10-21-improvement-register.md:1882`

### F2. Dependency edges found in the code (these force the order) - `.project-governance/notes/2026-10-21-improvement-register.md:1886`

Net: **Extensions → HTTP/2 → WS middleware** is the only order that compiles and stays green at
each step. The order the owner suggested (TLS/HTTP-2 first) is blocked by edges 1–3. - `.project-governance/notes/2026-10-21-improvement-register.md:1909`

### F3. The one genuinely mixed hunk - `.project-governance/notes/2026-10-21-improvement-register.md:1912`

`app.rs @@ -1117,16 +1290,21` adds `let h2c = app.h2c;` (HTTP/2) and
`ws_middleware: app.ws_middleware,` (WS) inside the same `ServiceCore` construction. They are
separated by more than three context lines, so `git add -p` → `s` can split them, and the doc
comment lines in between must be assigned to whichever commit takes them. **This has to be verified
by building each intermediate tree, not assumed.** Same caution for the small comment-only edits in
`-1100`/`-1261`. - `.project-governance/notes/2026-10-21-improvement-register.md:1913`

### F4. Test command per commit (to run before each `git commit`, all Windows-only) - `.project-governance/notes/2026-10-21-improvement-register.md:1920`

Expected counts are deliberately **not** predicted here. HEAD's own suite total was not measured in
this round — measuring it means a clean tree or a second worktree, and the working tree must stay
untouched until the split is executed. Each commit must therefore record the number it actually
prints, and the delta against the previous commit is the stage's own test count. - `.project-governance/notes/2026-10-21-improvement-register.md:1921`

### F5. Honest verdict on separability - `.project-governance/notes/2026-10-21-improvement-register.md:1938`

The **code** splits into three reviewable commits along stage lines with one hand-split hunk (F3)
and a forced order (F2). The **docs do not** split cleanly by stage, and the governance files
(`problems.json`, `event_log.jsonl`, `WORKING_CONTEXT.md`) are append-only histories of all three
rounds. So the plan is 3 code commits + 1 docs/governance commit, and the claim "each commit is
independently reviewable and testable" is true for the code and **not** true for the documentation. - `.project-governance/notes/2026-10-21-improvement-register.md:1939`

## Allocations-per-request: what is closed and what is a decision (2026-10-24, track 45) - `.project-governance/notes/2026-10-21-improvement-register.md:1945`

- **G14 — CLOSED 2026-11-06 by the 0.2 release (track 143): the double header store is gone, and the largest measured site became one map per request.** `RequestContext` owned both the
  public `headers: HashMap<String, String>` and the private `header_multi: HashMap<String, HeaderLines>`, which
  cost two key Strings plus two value Strings per field line and two table allocations per request; a
  3-line request could not fall below ~14 allocations while both existed. Closing it was **PROB-0005**
  (remove or merge a public field), an API break deliberately left open for the owner; the owner took the
  0.2 pass, and track 143 shipped one private `header_multi` store behind `header`/`header_values`/`headers`
  with no write surface. **Priced after the fact (track 151):** the request path read 31.00 allocs/req on the
  pre-0.2 tree under track 124's corrected denominator and 21.008 on the shipped 0.2 tree, a 9.99 drop where
  the stage ladder had predicted +18.00 for the second store; that 9.99 is the whole 0.2 request-path delta
  rather than the store alone, and the remaining 16.008 allocs/req is attributed site by site in the
  track-151 record. Register item E2 was settled by the same change, so G14 leaves nothing open. - `.project-governance/notes/2026-10-21-improvement-register.md:1954`

### Track 69 — read the logic, fixed what the logic actually gets wrong (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2036`

Owner's instruction for this track: «اتخذ قرار بنفسك وحل مشاكل لو في شوف منطق الكود» — decide
yourself and fix problems if there are any, look at the code logic. Scope: correctness of the
serving path (transport classification, upgrade, refusal accounting, route registration), **no
performance claim of any kind** and nothing here is a speed result. All seven mutants below were
re-run against the final tree (`C:/tmp/t69_mutants_final.log`, `t69_mutants_final2.log`,
`t69_mutants_final3.log`), so each fix has a first-hand reading of its own test failing on the fault
it exists to catch, on the tree being committed. - `.project-governance/notes/2026-10-21-improvement-register.md:2038`

### Fixed - `.project-governance/notes/2026-10-21-improvement-register.md:2046`

**T69-2 — an HTTP/1.0 request could switch protocols, and the answer claimed 1.1.**
The parsed head set `allows_upgrade` unconditionally, so a `GET /ws HTTP/1.0` carrying the upgrade
headers reached the WebSocket arm and the framework wrote its hardcoded `HTTP/1.1 101 Switching
Protocols` line to a client that never spoke 1.1. HTTP/1.0 has no `Upgrade` mechanism at all
(RFC 9110 §6.7). It is now `allows_upgrade: version == crate::serve::Version::Http11`
(`framework/aether/src/app.rs:1784`), and the gate that reads it (`serve.rs:280`) answers 400.
Test `an_http10_upgrade_request_is_refused_instead_of_switching_protocols`
(`framework/tests/tests/http_e2e.rs:1342`) frames the request by hand and asserts the answer is
`HTTP/1.0` **400**, that zero sessions started, and that the socket closes; the same head over 1.1 in
the same test must still produce `101` and one session. Mutant `allows_upgrade: true` → FAILED at
`http_e2e.rs:1363`: `assertion left == right failed: the rejection must be framed for the version
the client used, left: "HTTP/1.1", right: "HTTP/1.0"`. - `.project-governance/notes/2026-10-21-improvement-register.md:2079`

### Registered instead of patched, because each close changes something the ledger settled - `.project-governance/notes/2026-10-21-improvement-register.md:2125`

- **PROB-0028 — chunked bodies are refused by a *wire*-byte budget while the advertised limit counts
  *decoded* bytes.** Measured on a live server with the default limits (`max_header_bytes` 8192,
  `max_body_bytes` 2,097,152): the connection bound at `app.rs:2148` compares
  `conn_buf.len() + n` against header+body in wire bytes, while `framework/http/src/parser.rs:623`
  and `:635-643` enforce the *same* `max_body_bytes` against the decoded body. A 1-byte-chunk body
  pays 6 wire bytes per payload byte, so a 380,000-byte payload (2,280,063 wire) is answered 413
  although the parser would have accepted it — the effective ceiling for such a client is about
  **18 %** of the 2 MB the configuration advertises. Decode cost stayed linear (50,000 → 23 ms,
  100,000 → 45 ms, 200,000 → 120 ms, 300,000 → 171 ms), so this is a pricing mismatch and **not**
  the quadratic-decode item already on this register. Not patched because connection memory is
  priced by header+body *capacity* (PROB-0008, track 32); letting wire exceed that budget makes the
  registered number false.
  **Closed 2026-10-26 (track 75) as the naming decision this entry said it was.** The quantities are now
  named where a user reads them (`ServerLimits::max_body_bytes`, `AetherConfig::max_body_bytes`, the
  guard's own comment, `framework/README.md`'s `AETHER_MAX_BODY_BYTES` row, the matrix's Body-budget
  row, and the human-facing set — `docs/07` §4, both `docs/09` struct blocks, `docs/00`'s RFC-9112
  items in both languages, `docs/04`'s CL branch), the boundary was
  re-measured rather than carried: with the same defaults and the same 6-wire-bytes-per-payload-byte
  framing, 350 879 payload bytes are served and 350 880 are refused — **16.7 %** of the advertised
  2 MiB, which is the exact ceiling where this entry's "about 18 %" was one sampled upload. No
  framing cap was added: the wire bound already prices framing, and a second cap would refuse
  legitimate clients for a cost the memory budget has already taken. Naming the limit in `docs/`
  meant reading the citations beside it, and seven of those pointed at code that no longer holds the
  snippet the prose claimed; the seven are re-derived with this track and the rest of the set —
  `docs/05`'s response-emit coordinates and the same class in these notes — was registered as
  PROB-0032 and closed by track 80 on 2026-10-27: 29 of the 61 citations in the human set named a
  span that did not hold the prose, all 29 were re-derived, and
  `.project-governance/tools/cite_check.py` now fails on the next one. What an operator still cannot
  do is name the two budgets separately — the wire budget is only ever the sum — so a per-request
  framing allowance beside `max_body_bytes` is an open *idea*, not a defect: nothing measured here
  shows the sum being the wrong number, which is why it is written here rather than in the ledger. - `.project-governance/notes/2026-10-21-improvement-register.md:2127`

### Minor findings from the same read (DOCUMENT-class; none is authorized work) - `.project-governance/notes/2026-10-21-improvement-register.md:2190`

- `AetherConfig::x_request_id` was declared, documented and **never read** — `grep` found the field
  only in `framework/aether/src/config.rs`, so setting it `false` changed nothing while its doc
  claimed the header was under the app's control. **Closed 2026-10-27 (track 89):** the flag is
  carried into `ServiceCore` and gates the header in `post_process`; the doc was corrected too —
  disabling drops the field, not the id, which is still generated for the request context and the
  error reporter. Pinned by `the_request_id_header_follows_the_config_flag`. - `.project-governance/notes/2026-10-21-improvement-register.md:2233`

### Gates on the final tree (all re-measured after the last edit, Windows 10.0.26200 MSVC) - `.project-governance/notes/2026-10-21-improvement-register.md:2264`

- `cargo test --workspace` exit **0** — **503 passed / 0 failed / 1 ignored** over 50 `test result:`
  lines = 290 unit + 208 integration + 5 doc. From track 68's 497: `aether` lib 47 → **50**
  (three in `transport.rs`; per file `tls.rs` 10, `app.rs` 17, `extensions.rs` 8, `http2.rs` 12,
  `transport.rs` 3), `aether-router` lib 20 → **22** (both in `trie.rs`, which now holds all 22 of the
  crate's tests), `http_e2e` 48 → **49**; `scheduling` stayed at 16 — that test was rewritten, not
  added. - `.project-governance/notes/2026-10-21-improvement-register.md:2266`

### The defect, re-measured before it was touched - `.project-governance/notes/2026-10-21-improvement-register.md:2290`

That reproduction corrected PROB-0029's own diagnosis in one respect. The registered text said the
buffer-limit path "writes the response and breaks, leaving the socket to Drop", as if no FIN were
sent. It is sent: `break` falls to the loop tail, and `framework/aether/src/app.rs:2206` shuts the
stream down before the guard completes. So a graceful FIN alone was never the missing piece — what
is missing is the **discard of the bytes the peer already queued**. Windows aborts a socket that is
closed with received data still unread, however politely it was shut down first, and that abort
takes the just-written response with it. Track 69's own hedge ("a graceful FIN is not obviously
sufficient here either") was the right instinct, and it is why `error_responses_survive_unread_pipelined_bytes`
(still green) survives at 20 KB of unread header and this fails at 2.4 MB of unread body. - `.project-governance/notes/2026-10-21-improvement-register.md:2300`

### Fixed - `.project-governance/notes/2026-10-21-improvement-register.md:2310`

- `refuse_over_budget` — `framework/aether/src/app.rs:2466`. Serializes the 413 + `Connection: close`,
  releases the refused request's blocks, writes the answer under `write_timeout`, shuts the write half
  down (FIN), then reads the peer's queued bytes into the caller's 8 KiB buffer and throws them away
  until EOF or error, bounded by `read_timeout`. - `.project-governance/notes/2026-10-21-improvement-register.md:2314`

### Tests, and what each one actually pins - `.project-governance/notes/2026-10-21-improvement-register.md:2340`

**Stated as unverified, not silently claimed:** M3 — removing the release of the refused blocks
before the drain — left all three tests green. No test samples RSS, so "those megabytes stop being
resident immediately" is argued from dropping a `BytesMut`, not measured. And the re-price site
failed M1 only in 3 of 4 repeats: the delivery claim rests on the static-site test. - `.project-governance/notes/2026-10-21-improvement-register.md:2352`

### Still open, with the reason sharpened - `.project-governance/notes/2026-10-21-improvement-register.md:2357`

- **PROB-0028 stays open, and is now a naming/doc decision rather than a pricing bug.** Reading
  where `consumed` is applied: `parse_request_incremental` returns it only with a *completed* request
  (`framework/aether/src/app.rs:1685-1690`), and the only `split_to(consumed)` calls are at `:1966`
  and `:2009`. So while a body is incomplete, every wire byte really is resident in `conn_buf`
  (and the chunked decoder's copy alongside it, which `:2185` already charges). The static bound
  therefore prices memory **correctly**; what is wrong is that `max_body_bytes` is advertised as a
  body limit while the enforced ceiling for a chunked client is a wire budget — 18 % of the
  advertised 2 MiB at one-byte chunks. Fix options: cap the framing overhead (chunk count / max
  chunk size), or say in the docs and the config field that the read path bounds wire bytes. - `.project-governance/notes/2026-10-21-improvement-register.md:2359`

### Gates on the final tree (all re-measured after the last edit, Windows 10.0.26200 MSVC) - `.project-governance/notes/2026-10-21-improvement-register.md:2372`

- `.project-governance/tools/project_governance_bootstrap.py validate` exit **1** — the same four
  lines (`C:/tmp/t70_validate.log`): three pre-existing `[RECYCLED ID]` rows plus
  `[OPEN VS HISTORY] REQ-0001`. `status` after closing PROB-0029: Requirements 1 | Problems **10** |
  Proposals 1 | Criticisms 0.
  `fmt`, `clippy` and `validate` are **still red** for these recorded reasons; the project is not
  green overall. - `.project-governance/notes/2026-10-21-improvement-register.md:2387`

### The count sweep this track owed the live docs - `.project-governance/notes/2026-10-21-improvement-register.md:2394`

Every current-tense count claim re-derived from the same 50 `test result:` lines, not copied from an
older doc: `README.md` (503 → **506**, raw-socket 49 → **51**, scheduling wire 16 → **17**),
`framework/README.md` (503 → **506**, 208 → **211** integration, `http_e2e` 49 → **51**, `scheduling`
16 → **17**), `framework/docs/BASELINE_MEASUREMENTS.md` (provenance chain extended with track 70, the
per-target integration row and the total row), and `framework/docs/FEATURE_COMPLETENESS_MATRIX.md`
(total, the 474-since-delta line 29 → **32**, `http_e2e`, `scheduling`, the shedding row's "16 wire
tests" → **17** and its "recounted 2026-10-23 by grep" method replaced with the `test result:` line it
should have used, and the `aether` lib split — that line still said "the 47-test `aether` lib total"
while the same paragraph counted `tls.rs` 10 + `app.rs` 17 + `extensions.rs` 8 + `http2.rs` 12 = 47 and
omitted `transport.rs` 3; recounted from the attributes it is 10 + 17 + 8 + 3 + 12 = **50**).
`framework/docs/PRODUCTION_READINESS_REPORT.md` had no current total at all: its re-measurement chain
ended at "the sixth describes the tree in the repository" (**474**, 2026-10-23) and §10 claimed 49
raw-socket tests. A seventh reading was added from this track's log (unit **290** = 92 + 59 + 50 + 25 +
22 + 12 + 11 + 8 + 7 + 4, integration **211** over the same 15 targets, doc **5**, 50 result lines,
**506 / 0 / 1**) and the stale "sixth describes the repository" sentence was marked as superseded
in-place rather than deleted; §10's `http_e2e` line went 49 → **51**. Dated historical counts (the PRR
banner, track 69's own gates paragraph, the register's earlier track entries) were left exactly as
written — they describe the trees they measured. - `.project-governance/notes/2026-10-21-improvement-register.md:2396`

### Re-verified on the committed tree - `.project-governance/notes/2026-10-21-improvement-register.md:2427`

`git status` clean after the three commits, and no Rust file was edited between the measured 506-run
and the code commit, so the committed tree is the measured one: `cargo test --workspace` re-run on it →
exit **0**, 50 `test result:` lines, **506 passed / 0 failed / 1 ignored**
(`C:/tmp/t70_head_suite.log`). `validate` re-run after the markdown edits: exit **1**, the same four
lines, `status` still Requirements 1 | Problems **10** | Proposals 1 | Criticisms 0
(`C:/tmp/t70_validate3.log`). The fmt (**570** hunks / **65** files) and clippy (**13** lib + **16**
lib-test for `aether`, **3** for `aether-router`) readings above were taken on this same Rust source
and are quoted from `C:/tmp/t70_fmt3.log` / `C:/tmp/t70_clippy_aether.log` rather than re-run, because
the only later edits were markdown. - `.project-governance/notes/2026-10-21-improvement-register.md:2429`

### Two things left as found, stated rather than implied - `.project-governance/notes/2026-10-21-improvement-register.md:2439`

- **The drain went only where a failure was measured.** The WebSocket memory-reprice 503
  (`framework/aether/src/app.rs:1914`) and the parse-error 400/413/431 path still write, shut the write
  half and close without discarding. Both have the same *shape* as the site this track fixed, and both
  have a backlog bounded by a parsed request head rather than a body the client is still pushing, so
  `error_responses_survive_unread_pipelined_bytes` covers them at 20 KB. Nothing was measured failing at
  either, so nothing was added — the same rule B21 registers, applied in the other direction: a site is
  not fixed because its neighbour needed fixing. - `.project-governance/notes/2026-10-21-improvement-register.md:2441`

## Track 71 — PROB-0031 closed: a shared `Param` level must report each route's own name (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2455`

- **Count sweep this track owed the live docs** (all re-derived from the 50 `test result:` lines, not
  copied from a doc): total **509** = 292 unit + 212 integration + 5 doc; `aether-router` lib 22 →
  **24**; `extractors` 18 → **19**. Updated: `README.md`, `framework/README.md`,
  `framework/docs/BASELINE_MEASUREMENTS.md` (provenance chain + router row + integration row + total
  row + the 292 note at the Unit Tests snapshot), `framework/docs/FEATURE_COMPLETENESS_MATRIX.md`
  (evidence block, per-target list, Typed-extractors row, Unit + Integration rows, "35 tests added
  since"), `framework/docs/PRODUCTION_READINESS_REPORT.md` (new eighth reading, the seventh marked
  superseded in place, §4.3 router entry + its stale "16 tests"),
  `.project-governance/WORKING_CONTEXT.md` (counts paragraph + this track's entry). - `.project-governance/notes/2026-10-21-improvement-register.md:2493`

### Track 72 — PROB-0030 closed: the write side of a WebSocket session gets a deadline (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2508`

- **Count and coordinate sweep this track owed the live docs** (every figure re-derived from the run
  above or from the file it describes): `README.md`, `framework/README.md` (total, split, `scheduling`
  18), `framework/docs/BASELINE_MEASUREMENTS.md` (provenance chain, `aether-websocket` row,
  integration row, total row, and the Unit-Tests snapshot note, which read **268** while the table
  beside it read 292 — a self-contradiction in one sentence, now both 295),
  `framework/docs/FEATURE_COMPLETENESS_MATRIX.md` (evidence header, its dated chain and its "35 tests
  added since" figure, which is 39, per-target list, `http2_e2e` 36 → 37 re-confirmed by `grep -c
  tokio::test`, the WebSocket driver row, Unit + Integration rows),
  `framework/docs/PRODUCTION_READINESS_REPORT.md` (a ninth dated reading, the eighth superseded in
  place), `framework/docs/ACTIX_FAIR_COMPARISON.md` (F7 rewritten: its coordinates were dead —
  `connection.rs:30-42`/`146-149`/`604`/`617` and `app.rs:1148-1152`/`1940-1944` — and the row claimed
  F7 was closed when only the *read* half ever was), and `.project-governance/WORKING_CONTEXT.md`
  (counts paragraph + this track's entry). - `.project-governance/notes/2026-10-21-improvement-register.md:2565`

### Track 73, slice 1 — the `validate` gate cannot detect anything any more, and the ratchet that fixes it (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2593`

- **Renumbering the live requirement was evaluated and refused on evidence.** `REQ-0002` is a real
  closed allocation (log lines 5 and 7), so `REQ-0003` is genuinely never-used and `next_id()` proves
  it; one `renumber` action plus 20+ citation edits across `WORKING_CONTEXT.md`, this register, the
  roadmap and `ADAPTIVE_TREE_SCHEDULING_DESIGN.md` would clear `[OPEN VS HISTORY]` — and `validate`
  would still exit 1 on the three historical rows. The edit would also rewrite dated records of what
  earlier tracks measured, so those records would name a number that did not exist when they were
  written. Tracks 53/54 already reached the same conclusion in-repo ("No shipped doc is renumbered"). - `.project-governance/notes/2026-10-21-improvement-register.md:2603`

### Track 73, slice 2 — the clippy debt closed, by a gate stricter than the debt it removed (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2642`

- **Next in this track.** Slice 3, the `fmt` decision: 560 hunks over 65 files, unreviewable as one
  commit and forbidden as a repo-wide sweep, so it is either ~8 per-crate commits or one dated sentence
  in `PRODUCTION_READINESS_REPORT` accepting the debt. Tracks 74 (PROB-0016 pricing, PROB-0027 as a
  documented rule), 75 (PROB-0028's label) and 79 (evidence durability) proceed without asking; 76, 77
  and 78 stay blocked on the owner. - `.project-governance/notes/2026-10-21-improvement-register.md:2711`

### Track 73, slice 3 — the `fmt` gate goes green, and the documentation pays for it (2026-10-26) - `.project-governance/notes/2026-10-21-improvement-register.md:2717`

- **What the sweep rewrote, counted by a rule instead of by hand.** `dc5203a` changes **41 attached
  `foo.rs:NNN[-MMM]` citations** (`ACTIX_FAIR_COMPARISON` 24, `ERROR_HANDLING_GUIDE_AR` 6,
  `FEATURE_COMPLETENESS_MATRIX` 4, `PRODUCTION_READINESS_REPORT` 4, `FULL_FRAMEWORK_DOCUMENTATION_AR` 2,
  `AETHER_CORE_CAPABILITIES` 1) and **21 more bare `` `:NNN` `` continuations** of a file already named on
  the line (17 in `ACTIX_FAIR_COMPARISON`, 2 in `FEATURE_COMPLETENESS_MATRIX`, 1 each in
  `ERROR_HANDLING_GUIDE_AR` and `PRODUCTION_READINESS_REPORT`) — **62 coordinate readings**, counted by
  regex over `git show -U0 dc5203a`, which is the checkable statement. Two honest notes on the arithmetic.
  The first draft of this record and the `docs:` commit message both said "46 (28/6/5/4/2/1)", a hand
  count no rule reproduces; it is superseded by the figures above, and neither the commit message nor this
  line is being rewritten to hide that. And the map flagged 55 carried numbers (deduped), of which this
  sweep resolved 29 (ACTIX 13, ERROR 5, PRR 4, MATRIX 4, FULL 2, CORE 1) and left 26 — every one of them
  in the dated records the rule protects (ACTIX 10, the design doc 3, PRR's four `tls_e2e.rs:452` pins,
  the three perf-baseline snapshots 9). That the sweep rewrote 41 attached readings to resolve 29 flags is
  the map's own admission: **12 coordinates it declared unmoved had in fact moved** — 11 of them in
  `ACTIX` (24 rewrites against 13 flags) and 1 in `ERROR_HANDLING_GUIDE_AR` — and one, F1's
  `tests/http_e2e.rs:1336`, was
  **already dead before the batches landed**: it names a `client.expect_closed()` line in a different test
  even at `7bb4356`, while the test itself was at 1412 there and 1527 here. The drift detector cannot see
  either class (it only reports numbers that moved); only re-reading the source did. - `.project-governance/notes/2026-10-21-improvement-register.md:2760`

### Track 81 — a memory-release test sampled the harness's own scheduling (PROB-0033, 2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:2816`

- **Residual, named not fixed.** `http2_e2e.rs:1531` sleeps a fixed `150 ms` "for the admitted stream
  to be holding its charges inside the handler". None of it was observed failing, so it was not
  rewritten on suspicion; a fixed pause is the same bet this track lost, and a bounded poll is the
  replacement once one is shown to flake. The file's other two `150 ms` occurrences are not this
  class and were checked: `:1251` asserts on elapsed time (the idle connection must not close before
  its keep-alive timeout) and `:841` sleeps inside a bounded loop that re-checks its condition. - `.project-governance/notes/2026-10-21-improvement-register.md:2839`

### Track 80 — every `path:line` in `docs/` checked against the code it names (PROB-0032, 2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:2850`

- **The notes corpus was measured and left un-gated, with the residue named.** PROB-0032 also ordered
  `.project-governance/notes/`. It holds **268** citations, **32** of which do not resolve to a unique
  in-tree file — external crates (`actix-http-3.19.0/src/config.rs:207`), other projects
  (`rust_aether/src/main.rs:71`), short forms whose file is the sentence (`scheduling.rs:489`). A gate
  there would need a hand-authored exclusion list larger than the finding set, so only the seven
  coordinates the problem named were re-derived by hand: `app.rs:190`→`:201` (with
  `canonical_reason` and `Response::json_status` read to confirm neither clamps — the finding stands),
  `serve.rs:481`→`:508`, `response.rs:357`→`:383`, its assertion `:829`→`:877`,
  `status_forbids_body` `312-314`→`338-339`, and the `Payload Too Large` sites, four in the register
  and **three** in code today (`app.rs:2187`, `:2573`, `http2.rs:372`). The same block's claim that
  no doc asserts the phrase was false — `docs/00:204` says it in both languages — corrected in place
  with a dated marker rather than deleted. What stayed unverified there is said so, not implied. - `.project-governance/notes/2026-10-21-improvement-register.md:2913`

### Track 79 — the numbers now point at something a reader can open (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:2934`

- **A committed archive that was only half indexed.** `perf-baseline/lock-split-2026-10-20/SUMMARY.md`
  names six raw logs and four of them existed only in the owner's scratch directory — including
  `run4_pacer_control.txt`, the record of the withdrawn first paced run. `cmp` proved the tree's
  `run5`/`run6` are byte-identical to the copies beside them, so the four missing logs were copied in:
  the directory held 12 entries while the baseline said 11, and with the four it holds 16, so
  `SUMMARY.md`'s index is whole and the external path is gone from
  `BASELINE-2026-10-20-SCHED-ROTATION.md` along with its count, corrected to 16. - `.project-governance/notes/2026-10-21-improvement-register.md:2945`

### Track 82 — one command runs every gate, and the red ledger line is pinned, not hidden (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3009`

`gates.sh` (`17f1e80`, repo root, executable) runs format, lints, suite, governance tests,
`cite_check.py`, `evidence_check.py` and `validate`, prints one PASS/FAIL line each, logs to
`target/gates/*.log`, and exits non-zero if any line failed. The hard part is validate: it exits 1 by
design on four findings that are permanent history (PROB-0007 ×2, PROB-0017 ×2, REQ-0001 ×3, and
REQ-0001 open under the reused ID). The script pins exactly those four prefixes, requires each once
and no other finding line, and then calls the gate passed. A fifth finding fails the run; a missing
one fails it too, because a permanent-history line can only disappear through a ledger rewrite. That
pin is the same standing set `test_recycling_ratchet.py` guards, so the test and the script cannot
drift apart silently. - `.project-governance/notes/2026-10-21-improvement-register.md:3018`

### Track 83 — the redacted 5xx detail reaches a reporter under the response's own request id (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3041`

PROB-0009's last residual: a 5xx body redacted an internal message and the message then went
nowhere, because `into_response` ran with no request in scope. Closed by an opt-in diagnostics
channel, not by a wire change and not by a log the framework writes on its own. - `.project-governance/notes/2026-10-21-improvement-register.md:3043`

### Track 84 — the receive deadline is its own budget, not the handler's (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3083`

- **Docs.** docs/07 (struct + a paragraph that names the split and both tests), docs/09 (both
  structs), docs/08 and `FULL_FRAMEWORK_DOCUMENTATION_AR.md` samples, both READMEs (env table; the
  receive-deadline gap bullet is now the resolved statement), the matrix (slow-client row, HTTP/2
  row, item 2 closed, counts), the PRR (§4.2 marked superseded, the trickle-probe row annotated,
  a thirteenth reading). The insert moved every `docs/*.md` app.rs coordinate below it by one:
  four abbreviated `:N` citations and 18 pins were re-derived, and `cite_check.py` now reports
  66 citations / 45 spans / 0 findings. The sweep also caught a link that was already dead at
  HEAD — the PRR pointed the wire-budget check at `app.rs:2247`, which is a bare `return;`; it now
  points at 2285, where the check is. - `.project-governance/notes/2026-10-21-improvement-register.md:3104`

### Track 85 — a handler stops when its client is gone (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3118`

The matrix's remaining-work item 3: "A handler is not cancelled when its client goes away."
`dispatch` parked the connection task inside `timeout(request_timeout, join_handle)`, so the only
place a departed peer surfaced was the response write — after the handler had already spent its
whole budget producing bytes for a socket nobody was reading. - `.project-governance/notes/2026-10-21-improvement-register.md:3120`

### Track 86 — a server that is going away says so (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3176`

- **Docs.** The matrix (row 381 `VERIFIED_IMPLEMENTED` with the mechanism and its five pins, row 334
  and the e2e description, the driver-test count 16 → 19, item 9, counts), the PRR (§4.6 bullet, a
  fifteenth reading, known-gap 6 closed, remaining-work 7), `BASELINE_MEASUREMENTS.md` (counts),
  both READMEs (counts and the "sessions are aborted" sentence, which §Status of
  `framework/README.md` stated as current). The matrix's own *status count* table did not
  reproduce: it said 98 / 11 / 20 / 3 / 2 = 134, and the same literal count over the commit that
  first wrote it (`aca3df7`) gives 97 / 11 / 18 / 3 / 2 = 131 — it was wrong when it was written.
  The table now reads 99 / 10 / 17 / 3 / 2 = 131 (this track's flip is the only change on top of
  the corrected base) and the definition is stated beside it. A stale `tls_e2e` count (9 for 11)
  in row 316 was corrected in the same pass. - `.project-governance/notes/2026-10-21-improvement-register.md:3244`

### Track 87 — the error contract is delivered, and the documents that teach it said otherwise (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3272`

- **Both claims corrected where they stood.** §9 item 1 is struck through with the delivery, the
  shape and the pins, following the convention item 2 already used; E9 now reads "all three
  delivered" and names the date each one landed. §12's sentence about "the coherence constraint
  that decides the framework's version of typed error mapping" was already right and is unchanged. - `.project-governance/notes/2026-10-21-improvement-register.md:3293`

### Track 88 — the open-problem inventory, and the first batch of claims it falsified (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3333`

- **The *README / docs accuracy* row named no document.** It now names the two pre-audit reports
  behind their `SUPERSEDED — 2026-10-18` banners and why they stay, the live-set gates
  (`cite_check.py`: 66 citations / 45 spans; `evidence_check.py`: 33 documents) and the unpinned
  teaching set track 92 will cover. - `.project-governance/notes/2026-10-21-improvement-register.md:3354`

### Track 89 — the response exit stops publishing what a client cannot place (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3383`

Interface text corrected with the behaviour: the trait's `error_status` doc states the
`400..=599` boundary and what a value outside it costs; `AetherApp::ws` says the refusal covers the
informational class and names the three tests, including why `100 Continue` is exempt; the config
field's doc says what disabling a header does and does not save. - `.project-governance/notes/2026-10-21-improvement-register.md:3427`

### Track 90 — the prototype loop learns what a byte stream is (2026-10-27) - `.project-governance/notes/2026-10-21-improvement-register.md:3457`

One shape constraint is worth recording: a `RequestView` borrows `conn_buf`, and the tuple holding
it has a destructor, so `split_to` cannot follow a still-live parse result. The router match moved
into `fn respond(&RadixRouter, &RequestView) -> Response`, which ends the borrow before the buffer
is advanced. The alternative — `unsafe` or an index arithmetic dance — buys nothing here. - `.project-governance/notes/2026-10-21-improvement-register.md:3474`

### Track 91 — the facade learns to carry security and OpenAPI (2026-10-28) - `.project-governance/notes/2026-10-21-improvement-register.md:3499`

Docs were corrected rather than left to drift: the matrix's four rows and its status table
(**105 / 9 / 19 / 0 / 0 / 0 / 2 = 135**, mechanically recounted), the header headline (540 → 554,
so the chain ends where the recount does), `AETHER_CORE_CAPABILITIES.md`'s wiring note, the
Arabic full documentation's crate table, wiring note and two examples, and the readiness report's
dated banner (its body stays frozen). The zero-dependent crates that remain are
`aether-observability` and `aether-serialization`. PROP-0001 is closed in the ledger with `done`,
and the proposal's 2026-10-20 caveat that `-openapi` stays out is superseded by F-02, which the
owner's plan authorized. - `.project-governance/notes/2026-10-21-improvement-register.md:3536`

### Track 92 — the teaching documents enter the citation gate (2026-10-28) - `.project-governance/notes/2026-10-21-improvement-register.md:3554`

`cite_check.py` read `docs/*.md` only. `DOC_GLOBS` now also reads `framework/docs/**/*.md`, so the
teaching set is held to the same resolution, bounds and both-ends pin rules as the root set.
Correcting the live coordinates came first, because a gate added over wrong coordinates would have
had to be born red. The sweep corrected 10: `worker.rs:34` → `:32` (the `RequestView::parse` call,
not the match arm below it); `node.rs:41-43` → `:43` (the bitmask expression, not the attribute and
signature above it); the error guide's four `app.rs` spans (`121-214`→`121-218`,
`181-195`→`185-199`, `121-159`→`121-163`, `161-249`→`165-261`); its two test coordinates
(`http_e2e.rs:3012`→`:3016`, `:3048`→`:3052`); and the two in the Arabic full documentation
(`216-249`→`220-261`, `121-159`→`121-163`). The error guide also wrote
`` `core/src/error.rs:33,37` `` — a comma-separated pair neither citation form could see, so both
codes were unchecked; it is now two citations. - `.project-governance/notes/2026-10-21-improvement-register.md:3561`

### Track 93 — the scheduling binary stops competing with itself (2026-10-29) - `.project-governance/notes/2026-10-21-improvement-register.md:3604`

Gates on the final tree (`bash gates.sh`, Windows 10.0.26200 x64 MSVC): fmt exit 0; clippy
`--workspace --all-targets -- -D warnings` exit 0; tests **554 / 0 / 1** over 54 `test result:`
lines; govtests 84 / 0; cite 93 / 66 / 0 plus the 61-citation snapshot line; evidence 33 documents /
0; validate exit 1 with exactly the four pinned findings. Nothing pushed. - `.project-governance/notes/2026-10-21-improvement-register.md:3642`

### Track 94 — per-route middleware without a second router (2026-10-29) - `.project-governance/notes/2026-10-21-improvement-register.md:3647`

Roadmap §19.7 row 94 (F-03). The matrix's two per-route rows were `PARTIALLY_IMPLEMENTED` because
the only way to scope a chain was a `RouteGroup` with a prefix: an empty prefix (`app.group("", …)`)
produced the right wire result and the wrong contract — it also carried the group's state and could
not be attached to a route registered directly on `AetherApp`. The row's constraint was to preserve
the empty-prefix group's behaviour, not to replace it, and it is the control in one of the new
tests. - `.project-governance/notes/2026-10-21-improvement-register.md:3649`

### Track 95 — the upgrade learns to name a subprotocol (2026-10-29) - `.project-governance/notes/2026-10-21-improvement-register.md:3728`

- **Only a name the route declared can ever be echoed.** The selected string is not a slice of the
  request: the returned variant borrows from the *supported* slice, and the `101` is formatted from
  that. Client-controlled bytes reach the response only if they are byte-equal to a server constant,
  so header injection through the offer is not a category that needs sanitising. - `.project-governance/notes/2026-10-21-improvement-register.md:3742`

### Track 96 — the OPTIONS answer and the nonce a page and its policy share (2026-10-29) - `.project-governance/notes/2026-10-21-improvement-register.md:3831`

**F-05, three decisions.** - `.project-governance/notes/2026-10-21-improvement-register.md:3840`

## Track 101a — a revoked certificate is refused before it is served (2026-10-30) - `.project-governance/notes/2026-10-21-improvement-register.md:4757`

## Track 123 - two request-dependent answers that omitted `Vary`, and an identity body sent to a client that refused identity (2026-11-05) - `.project-governance/notes/2026-10-21-improvement-register.md:8056`

## Track 128 - the static root already refused a reparse point that leaves it; the boundary had no wire pin, so track 128 adds one (2026-11-05) - `.project-governance/notes/2026-10-21-improvement-register.md:8362`

## Track 133 - the Json extractor refused a legal +JSON media type (2026-11-06) - `.project-governance/notes/2026-10-21-improvement-register.md:8512`

## Track 142 - a streaming route refused a declared upload larger than the buffered ceiling (2026-11-06) - `.project-governance/notes/2026-10-21-improvement-register.md:8783`

## Track 152 - the plan still waited for a release decision that had already shipped (2026-11-06) - `.project-governance/notes/2026-10-21-improvement-register.md:9036`

## Track 177 - A refused connection could pin a task for five seconds: bound the shed classify wait and pin both answers (2026-11-09) - `.project-governance/notes/2026-10-21-improvement-register.md:9822`

## Track 179 - The shed path was never tested against a classifier that must wait (2026-11-10) - `.project-governance/notes/2026-10-21-improvement-register.md:9852`

## Track 185 - The live governance prompt still refused the repair its own tool performs (2026-11-11) - `.project-governance/notes/2026-10-21-improvement-register.md:9961`

## Track 213 - the digest layer is repaired against independent audit rounds until no critical decision is lost (2026-11-18) - `.project-governance/notes/2026-10-21-improvement-register.md:11799`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Improvement register — 2026-10-21 (pre-commit audit, Gates 4–6) | 1 | 5 |
| A. Gate-4 findings — WebSocket handoff edges (accepted as DOCUMENT-only) | 17 | 0 |
| A1. `handed_off.lock().unwrap()` is the only panic path that escapes handler isolation | 19 | 2 |
| A2. A chain run in a separate task is not cancelled by a refusal | 33 | 3 |
| A3. `101` is the handover *authorisation*, not proof the chain completed | 48 | 4 |
| A4. A middleware could return a hand-built `101` and get it served with no protocol switch — FIXED 2026-10-22 | 62 | 12 |
| A5. The `405` for a non-`GET` on a WS route comes from the router, not from `serve.rs` — NEW, from falsification (2026-10-22) | 127 | 6 |
| A6. A hand-built `101` on a **non-WebSocket** route is still served as `101` — NEW, found while scoping A4 — **FIXED 2026-10-25 (track 58)** | 148 | 3 |
| B. Gate-5 claim audit — findings that are CONTRADICTED or UNVERIFIED | 189 | 1 |
| B1. `cargo clippy --workspace --all-targets` does **not** pass — CLOSED 2026-10-22 (track 23) | 193 | 2 |
| B2. "HTTP/2 and HTTP/3 are not implemented and are not claimed" — CONTRADICTED as written — **CLOSED 2026-10-22** | 228 | 4 |
| B3. Status counts in §3 are stale — CONTRADICTED — **CLOSED 2026-10-22** | 244 | 3 |
| B4. "Doc tests contain no runnable examples" — CONTRADICTED — **CLOSED 2026-10-22** | 258 | 2 |
| B5. "Only two refusals skip the chain" — the 405 half is UNVERIFIED by tests — **CLOSED 2026-10-22** | 265 | 4 |
| B6. HTTP/2 → 400 on a WS route is asserted as a status, not as a chain skip — **CLOSED 2026-10-22** | 282 | 4 |
| B7. The HTTP/2 matrix row cites "16 wire tests" — stale — **CLOSED 2026-10-21** | 294 | 3 |
| B8. §11's external-client table is not reproducible from the repository — **CLOSED 2026-10-25 (track 59)** | 299 | 8 |
| B9. Per-round clippy line numbers in the governance log drift — keep only the stable form — **CLOSED 2026-10-22** | 354 | 6 |
| B11. The stale-count class B7 described is repo-wide, not one row — **CLOSED 2026-10-22** | 376 | 13 |
| B12. The user-facing docs taught an API that does not exist — **CLOSED 2026-10-22** | 450 | 2 |
| B13. B12's declared scope limit was the next batch of phantom APIs — **CLOSED 2026-10-22** | 489 | 6 |
| B14. B13 compiled the docs it had already touched and left the architecture pages unchecked — **CLOSED 2026-10-23** | 566 | 9 |
| B15. B14 left two doc classes unverified — non-`rust` fences and line citations — and the citations were hiding four stale findings plus a fifth in this register's own table — **CLOSED 2026-10-23** | 662 | 5 |
| B16. A citation that resolves through a moving ref stops reproducing the moment that ref moves — **CLOSED 2026-10-23** | 826 | 11 |
| B17. Several documented verification commands are true but not reproducible as written — **CLOSED 2026-10-23 (for the ones this round could price)** | 855 | 16 |
| B18. `cargo clippy --workspace` reports a different lint count depending on the build cache — **CLOSED 2026-10-23** | 902 | 6 |
| B19. The phantom-API method cannot see a phantom *output sample* — FIXED 2026-10-25 (track 64) | 928 | 9 |
| B20. A banner that promises "current coordinates" is itself a coordinate claim, and it went stale silently — FIXED 2026-10-25 (track 65) | 967 | 5 |
| B21. A gate reading taken from a command that aborted early is not a reading — `cargo clippy --workspace --all-targets` never reaches `aether` — CLOSED 2026-10-27 (the condition ended with track 73 slice 2; recorded by track 88) | 996 | 5 |
| B22. A dated-record marker exempted a document that later tracks kept editing — CLOSED 2026-10-30 (track 104) | 1031 | 4 |
| C. Gate-5 claims that held up (with the measurement, so they can be re-checked) | 1063 | 1 |
| D. Open gaps that are not defects (keep visible, don't re-litigate) | 1087 | 91 |
| E. Improvement backlog — structure and efficiency (registered, NOT authorized) | 1839 | 1 |
| F. Gate-6 split constraints (measured, plan only — nothing executed) | 1865 | 0 |
| F1. File-level stage attribution (29 modified + 5 untracked) | 1867 | 2 |
| F2. Dependency edges found in the code (these force the order) | 1886 | 2 |
| F3. The one genuinely mixed hunk | 1912 | 6 |
| F4. Test command per commit (to run before each `git commit`, all Windows-only) | 1920 | 4 |
| F5. Honest verdict on separability | 1938 | 5 |
| Allocations-per-request: what is closed and what is a decision (2026-10-24, track 45) | 1945 | 11 |
| Track 69 — read the logic, fixed what the logic actually gets wrong (2026-10-26) | 2036 | 7 |
| Fixed | 2046 | 12 |
| Registered instead of patched, because each close changes something the ledger settled | 2125 | 31 |
| Minor findings from the same read (DOCUMENT-class; none is authorized work) | 2190 | 6 |
| Gates on the final tree (all re-measured after the last edit, Windows 10.0.26200 MSVC) | 2264 | 6 |
| Track 70 — PROB-0029 closed: a refusal has to reach the client (2026-10-26) | 2288 | 0 |
| The defect, re-measured before it was touched | 2290 | 9 |
| Fixed | 2310 | 4 |
| Tests, and what each one actually pins | 2340 | 4 |
| Still open, with the reason sharpened | 2357 | 9 |
| Gates on the final tree (all re-measured after the last edit, Windows 10.0.26200 MSVC) | 2372 | 6 |
| The count sweep this track owed the live docs | 2394 | 18 |
| Re-verified on the committed tree | 2427 | 9 |
| Two things left as found, stated rather than implied | 2439 | 7 |
| Track 71 — PROB-0031 closed: a shared `Param` level must report each route's own name (2026-10-26) | 2455 | 9 |
| Track 72 — PROB-0030 closed: the write side of a WebSocket session gets a deadline (2026-10-26) | 2508 | 13 |
| Track 73, slice 1 — the `validate` gate cannot detect anything any more, and the ratchet that fixes it (2026-10-26) | 2593 | 7 |
| Track 73, slice 2 — the clippy debt closed, by a gate stricter than the debt it removed (2026-10-26) | 2642 | 5 |
| Track 73, slice 3 — the `fmt` gate goes green, and the documentation pays for it (2026-10-26) | 2717 | 19 |
| Track 81 — a memory-release test sampled the harness's own scheduling (PROB-0033, 2026-10-27) | 2816 | 6 |
| Track 80 — every `path:line` in `docs/` checked against the code it names (PROB-0032, 2026-10-27) | 2850 | 12 |
| Track 79 — the numbers now point at something a reader can open (2026-10-27) | 2934 | 7 |
| Track 82 — one command runs every gate, and the red ledger line is pinned, not hidden (2026-10-27) | 3009 | 9 |
| Track 83 — the redacted 5xx detail reaches a reporter under the response's own request id (2026-10-27) | 3041 | 3 |
| Track 84 — the receive deadline is its own budget, not the handler's (2026-10-27) | 3083 | 9 |
| Track 85 — a handler stops when its client is gone (2026-10-27) | 3118 | 4 |
| Track 86 — a server that is going away says so (2026-10-27) | 3176 | 10 |
| Track 87 — the error contract is delivered, and the documents that teach it said otherwise (2026-10-27) | 3272 | 4 |
| Track 88 — the open-problem inventory, and the first batch of claims it falsified (2026-10-27) | 3333 | 4 |
| Track 89 — the response exit stops publishing what a client cannot place (2026-10-27) | 3383 | 4 |
| Track 90 — the prototype loop learns what a byte stream is (2026-10-27) | 3457 | 4 |
| Track 91 — the facade learns to carry security and OpenAPI (2026-10-28) | 3499 | 8 |
| Track 92 — the teaching documents enter the citation gate (2026-10-28) | 3554 | 11 |
| Track 93 — the scheduling binary stops competing with itself (2026-10-29) | 3604 | 4 |
| Track 94 — per-route middleware without a second router (2026-10-29) | 3647 | 6 |
| Track 95 — the upgrade learns to name a subprotocol (2026-10-29) | 3728 | 4 |
| Track 96 — the OPTIONS answer and the nonce a page and its policy share (2026-10-29) | 3831 | 1 |
| Track 97 — a directory a server will list, and the compressed sibling a client asked for (2026-10-29) | 3940 | 0 |
| Track 98a — the caller behind the proxy, and the line a client plants (2026-10-29) | 4044 | 0 |
| Track 98b — a token a browser does not send on its own (2026-10-29) | 4141 | 0 |
| Track 98c — a token the browser sends twice, one half a page cannot forge (2026-10-29) | 4251 | 0 |
| Track 99 — a body that is still arriving, and a file the disk keeps feeding (2026-10-29) | 4360 | 0 |
| Track 100 — a body the handler starts reading before it lands (2026-10-29) | 4468 | 0 |
| Track 100b — the HTTP/2 handler is handed its body while it arrives (2026-10-30) | 4608 | 0 |
| Track 101a — a revoked certificate is refused before it is served (2026-10-30) | 4757 | 0 |
| Track 101b — a staple is checked before it can vouch for the chain (2026-10-30) | 4812 | 0 |
| Track 102a — eight properties, and the eleven mutants that had to break them (2026-10-30) | 4931 | 0 |
| Track 102b — a fuzz run whose oracle was proved to fire (2026-10-30) | 5013 | 0 |
| Track 103 — secrets stay arguments, and no type renders one (2026-10-30) | 5088 | 0 |
| Track 104 — the readiness report becomes a checked live document (2026-10-30) | 5184 | 0 |
| Track 105 — the request-target means what RFC 9112 §3.2 says it means (2026-10-30) | 5257 | 0 |
| Track 106 — HTTP/2 reads the same request-target set (2026-10-30) | 5380 | 0 |
| Track 107 — group-scoped state and a mountable sub-app (2026-10-30) | 5538 | 0 |
| Track 108 — the document is derived from the table that answers (2026-10-31) | 5827 | 0 |
| Track 109 — a green citation can still teach an API that does not exist (2026-10-31) | 6114 | 0 |
| Track 110 — the request `content-length` promise, audited on both frontends (2026-10-31) | 6244 | 0 |
| Track 111 — the artifacts an app-generator left inside the repository (2026-11-02) | 6447 | 0 |
| Track 112 — the measurement path the owner was supposed to walk by hand (2026-11-02) | 6611 | 0 |
| Track 113 — live documents that named a mechanism the tree does not have (2026-11-02) | 6748 | 0 |
| Track 114 - a cookie the client wrote is not a cookie this server issued (2026-11-02) | 6859 | 0 |
| Track 115 - the signed cookie read over the second frontend (2026-11-03) | 7008 | 0 |
| Track 116 - `Expect` honoured on both frontends (2026-11-04) | 7201 | 0 |
| Track 117 - the receive budget answers a body that stops arriving (2026-11-04) | 7371 | 0 |
| Track 118 - the developer-facing diagnostic stops describing a runtime failure as a bind failure (2026-11-04) | 7493 | 0 |
| Track 119 - every printed count is checked against the run that produced it (2026-11-04) | 7636 | 0 |
| Track 120 - the matrix row that contradicted its own evidence cell (2026-11-04) | 7811 | 0 |
| Track 121 - the figures around the figures are pinned too (2026-11-05) | 7931 | 0 |
| Track 122 - the locks on the request path, and the false red that produced a guard (2026-11-05) | 7978 | 0 |
| Track 123 - two request-dependent answers that omitted `Vary`, and an identity body sent to a client that refused identity (2026-11-05) | 8056 | 0 |
| Track 124 - the stage ladder rebuilt on this tree, and the harness that had been inflating every production figure (2026-11-05) | 8159 | 0 |
| Track 125 - track 123's two answers on the multiplexed frontend (2026-11-05) | 8274 | 0 |
| Track 126 - the plain `cookie()` accessor read one `Cookie` line and answered "absent" for a jar a client split across fields (2026-11-05) | 8308 | 0 |
| Track 127 - the decoded query lookup applied the form rule to the value and not to the key, so a browser-encoded parameter name was "absent" (2026-11-05) | 8335 | 0 |
| Track 128 - the static root already refused a reparse point that leaves it; the boundary had no wire pin, so track 128 adds one (2026-11-05) | 8362 | 0 |
| Track 129 - track 117 left the delivery of its 408 over TLS unverified; track 129 pins it (2026-11-05) | 8388 | 0 |
| Track 130 - two adjacent multipart delimiter lines panicked the handler (2026-11-05) | 8416 | 0 |
| Track 131 - a compressed body kept the validator and the range promise of the bytes it replaced (2026-11-05) | 8449 | 0 |
| Track 132 - an empty JWT signing secret verified every token minted under it (2026-11-05) | 8481 | 0 |
| Track 133 - the Json extractor refused a legal +JSON media type (2026-11-06) | 8512 | 0 |
| Track 134 - the h2 header budget wrapped when it was configured above the SETTINGS ceiling (2026-11-06) | 8548 | 0 |
| Track 135 - the graceful-drain test called an unread request an in-flight stream (2026-11-06) | 8579 | 0 |
| Track 136 - the desync audit accepted framings the parser refuses (2026-11-06) | 8600 | 0 |
| Track 137 - a padded JWT signature was a second spelling of the same token (2026-11-06) | 8638 | 0 |
| Track 138 - the h2 mid-stream ceiling test asserted a scheduling order (2026-11-06) | 8671 | 0 |
| Track 139 - the CSRF gate ran above the refusals that are cheaper than it (2026-11-06) | 8699 | 0 |
| Track 140 - the CSP nonce was drawn before a refusal could be decided (2026-11-06) | 8726 | 0 |
| Track 141 - a static site's index page was reachable only when directory listing was on (2026-11-06) | 8755 | 0 |
| Track 142 - a streaming route refused a declared upload larger than the buffered ceiling (2026-11-06) | 8783 | 0 |
| Track 143 - release 0.2.0: by-value builders and one private header store (2026-11-06) | 8811 | 0 |
| Track 144 - the 0.2 header-store pass left four live documents teaching the removed public map (2026-11-06) | 8841 | 0 |
| Track 145 - a live count was still written as "today" seven test tracks after its reading (2026-11-06) | 8862 | 0 |
| Track 146 - the same audit's English "today" was a stale workspace count (2026-11-06) | 8883 | 0 |
| Track 147 - the migration note described 0.1's public header map with the wrong key rule (2026-11-06) | 8904 | 0 |
| Track 148 - two live documents still taught the dead runtime crate as the worker loop, and the gap register still read the pre-0.2 tree (2026-11-06) | 8926 | 0 |
| Track 149 - a directory's index page was served at the slashless URL too, so every relative reference in it resolved beside the directory (2026-11-06) | 8948 | 0 |
| Track 150 - a directory's trailing-slash redirect dropped the request's query string (2026-11-06) | 8973 | 0 |
| Track 151 - the request path allocated a name it already knew, five times per request (2026-11-06) | 9001 | 0 |
| Track 152 - the plan still waited for a release decision that had already shipped (2026-11-06) | 9036 | 0 |
| Track 153 - every response stored a length its own writer recomputes (2026-11-06) | 9064 | 0 |
| Track 154 - the two stored lengths track 153 named as follow-ups (2026-11-06) | 9100 | 0 |
| Track 155 - copy the request path only when request logging is on | 9133 | 0 |
| Track 156 - the second path copy, in the HTTP/1 buffered loop (2026-11-06) | 9171 | 0 |
| Track 157 - the per-request handler task box, removed by running the handler inside the dispatch (2026-11-06) | 9209 | 0 |
| Track 158 - the request header store allocated a String per field line and a map per request (2026-11-06) | 9251 | 0 |
| Track 159 - a sync route was erased into a boxed future that captured the whole request (2026-11-06) | 9290 | 0 |
| Track 160 - four live comments still named the handler task track 157 deleted (2026-11-07) | 9329 | 0 |
| Track 161 - a derived delta and two dead pointers survived the tracks that moved the figures (2026-11-07) | 9355 | 0 |
| Track 162 - Json accepted a suffix without a media type (2026-11-07) | 9435 | 0 |
| Track 163 - Json media-type validation on both HTTP/2 transports (2026-11-07) | 9485 | 0 |
| Track 164 - Unsigned path extraction rejects overflow before the handler (2026-11-07) | 9536 | 0 |
| Track 165 - Static HEAD ignores Range without losing conditional metadata (2026-11-07) | 9587 | 0 |
| Track 166 - Maintenance cycle: live run, live security probes, Linux blocker evidence (2026-11-07) | 9601 | 0 |
| Track 167 - Maintenance cycle: scheduler demo live, downstream build, fresh fuzz campaign (2026-11-07) | 9615 | 0 |
| Track 168 - Live h2c and WebSocket verification on a real listener (2026-11-07) | 9627 | 0 |
| Track 169 - Panic-path audit and live stability soak (2026-11-07) | 9639 | 0 |
| Track 170 - Live static-directory and Windows path-traversal verification (2026-11-07) | 9651 | 0 |
| Track 171 - Regenerate the scheduler comparison on the current engine, and attribute the regime change (2026-11-08) | 9663 | 0 |
| Track 172 - Build the serve-path A/B for the bounded admission walk (2026-11-09) | 9685 | 0 |
| Track 173 - Make handler cost a property of the request, so the admission window has something to choose between (2026-11-09) | 9732 | 0 |
| Track 174 - Name the PROB-0038 shortfall's cause: the shape's capacity, and the term the occupancy model was missing (2026-11-09) | 9769 | 0 |
| Track 175 - Make the occupancy bar bite: a fixture seam for the shape guards, and the model in every run's evidence (2026-11-09) | 9788 | 0 |
| Track 176 - The queue-wait expiry was advertised and never driven: pin it, and prove the release it performs (2026-11-09) | 9806 | 0 |
| Track 177 - A refused connection could pin a task for five seconds: bound the shed classify wait and pin both answers (2026-11-09) | 9822 | 0 |
| Track 178 - The shed-grace test accepted any wait under a second: pin the constant from both sides (2026-11-09) | 9838 | 0 |
| Track 179 - The shed path was never tested against a classifier that must wait (2026-11-10) | 9852 | 0 |
| Track 180 - A user body source is the one callback polled outside the panic guard (2026-11-10) | 9866 | 0 |
| Track 181 - A streamed response's declared length was framing on HTTP/1 and a label on HTTP/2 (2026-11-10) | 9880 | 0 |
| Track 182 - The background dispatcher could kill a live worker, delete its only copy, and leak the lead's line endings (2026-11-11) | 9902 | 0 |
| Track 183 - The governance starter carried one project's routines and could not create the agent team (2026-11-11) | 9926 | 0 |
| Track 184 - The governance starter repairs an incomplete tree and asks for the folder (2026-11-11) | 9944 | 0 |
| Track 185 - The live governance prompt still refused the repair its own tool performs (2026-11-11) | 9961 | 0 |
| Track 186 - The team was hard to use, and its own cleanup could delete unapplied work (2026-11-11) | 9975 | 0 |
| Track 187 - The engine seam was real but unusable: no flag, no test, no doc (2026-11-11) | 10003 | 0 |
| Track 188 - The team condenses its own leftovers instead of accumulating them (2026-11-11) | 10021 | 0 |
| Track 189 - A consultation is an on-demand council, not a standing team (2026-11-11) | 10124 | 0 |
| Track 190 - The team gets a real library and survives a retired model (2026-11-11) | 10206 | 0 |
| Track 191 - Governance condenses its records into wisdom instead of piling files (2026-11-11) | 10281 | 0 |
| Track 192 - Governance reports its own size, and the starter teaches the retention loop (2026-11-11) | 10341 | 0 |
| Track 193 - The installable management layer is complete and project-neutral (2026-11-11) | 10400 | 0 |
| Track 194 - The routine-elimination policy ships in the prompt every project installs (2026-11-11) | 10477 | 0 |
| Track 195 - Atomic ledger files and recoverable completion evidence (2026-11-12) | 10552 | 0 |
| Track 196 - Restore the damaged Downloads Starter package (2026-11-12) | 10617 | 0 |
| Track 197 - A successful chunked stream keeps its terminator when the connection closes (2026-11-12) | 10646 | 0 |
| Track 198 - The Track 197 terminator is pinned through the TLS record layer (2026-11-12) | 10705 | 0 |
| Track 199 - The buffered close lost its answer to a late tail, and now drains after the FIN (2026-11-12) | 10765 | 0 |
| Track 200 - The governance prompt makes the agent team the default path (2026-11-13) | 10861 | 0 |
| Track 201 - The HEAD shape nobody drove: a stream with no declared length (2026-11-13) | 10906 | 0 |
| Track 202 - The starter's policy writes continuous team use into the text a project receives (2026-11-13) | 10977 | 0 |
| Track 203 - The close-path drain releases a silent peer on its own quiet window (2026-11-13) | 11016 | 0 |
| Track 204 - Every answer written before a close now survives the bytes the client already sent (2026-11-13) | 11101 | 0 |
| Track 205 - Every established-transport close now has a deadline, including the TLS `close_notify` (2026-11-13) | 11172 | 0 |
| Track 206 - The close contract the 203-205 fixes installed, probed on a live TLS listener and pinned (2026-11-13) | 11225 | 0 |
| Track 207 - The multipart body parser joins the fuzz campaign, and the coverage is shown to bite (2026-11-13) | 11311 | 0 |
| Track 208 - Nine documents lose their dead anchors and their mis-worded Arabic, and nothing else moves (2026-11-13) | 11404 | 0 |
| Track 209 - Five stale test counts in three live documents are re-derived, and the name census is re-pinned (2026-11-13) | 11486 | 0 |
| Track 210 - the comparison matrix runs on the delivered tree, and no figure from it is promoted into a record (2026-11-13) | 11552 | 0 |
| Track 211 - the certified comparison round enters the record with its provenance, its band and its limits stated (2026-11-13) | 11617 | 0 |
| Track 212 - every project text file becomes a quotation index instead of prose to be re-read (2026-11-16) | 11699 | 0 |
| Track 213 - the digest layer is repaired against independent audit rounds until no critical decision is lost (2026-11-18) | 11799 | 0 |

per-file cap: 577 quoted decision lines
omitted by cap: 9398
omitted markers: :79, :82, :101, :110, :113, :122, :149, :155, :162, :173, :304, :315, :322, :326, :391, :404, :607, :637, :641, :693, :723, :756, :887, :1054 (+764 more)

