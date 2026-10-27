# Remediation & improvement roadmap — drafted 2026-10-26

Derived from the live ledger (`problems.json`, `requirements.json`, `proposals.json` — 8 open problems,
1 requirement, 1 proposal, 0 criticisms, after track 72 closed PROB-0030), the improvement register's
D/E sections, and the standing gate readings. Each track keeps the house definition of done: reproduce
first, fix, mutate the fix and show a named test rejects it, recount the suite mechanically, record,
commit locally (no push).

## 0. The frame: the gates that are red, and stay red until they are not

At drafting: format, lints and the ledger. After track 73 slice 2 the lints row is green; after slice 3
(seven per-crate `fmt` batches, `63b6326..e7644b9`) the format row is green too. One red gate remains:
the permanent, now-ratcheted ledger line.

| gate | exact command | reading on the track-73 slice-3 tree |
| --- | --- | --- |
| format | `cargo fmt --all -- --check` | 0 hunks / 0 files, exit **0** (was 560 / 65 on slice 2 and 570 / 65 before it — the chain is in `FEATURE_COMPLETENESS_MATRIX.md` item 16) |
| lints | `cargo clippy --workspace --all-targets -- -D warnings` | 0 warnings, exit 0 (track 73 slice 2; replaces the scoped per-crate readings listed below the table) |
| ledger | `python .project-governance/tools/project_governance_bootstrap.py validate` | exit 1: 3 `[RECYCLED ID]` + `[OPEN VS HISTORY] REQ-0001` — permanent, and now ratcheted (track 73 slice 1) |
| ledger tests | `python -B -m unittest discover -s .project-governance/tools/tests` | 42 / 0, exit 0 (track 73 slice 1; was 37) |
| suite | `cargo test --workspace`, per-target `test result:` lines | 513 / 0 / 1 (50 lines) |

All six rows were re-executed on the slice-3 tree, plus `cargo build --workspace --examples` (exit 0).
The `fmt` half of this track also owed the docs a coordinate sweep, because reformatting moves line
numbers: see §2's slice-3 record for what was re-derived and what was left as a dated reading.

The readings the workspace `-D warnings` row replaces, kept so the replacement is checkable: 13 lib + 16
lib-test for `-p aether --all-targets`, 3 + 3 for `-p aether-router`, 9 for `http/src`, 7 for
`middleware/src`, 2 for `scheduler/src`, 0 for `-p aether-websocket --all-targets`. Every one of them was
scoped to one crate or one target, which is why none of them listed the `security` (8), `validation` (2)
or `aether-tests` (23) records that closing the workspace run found and fixed.

No track below may add a hunk or a warning of its own, and the project is not described as green while
these read red. The numbers are gate identities, not targets to be quietly redefined.

## 1. Track 72 (closed, committed with this note) — PROB-0030: a stalled WS peer costs one interval

Reproduced before fixed, at both levels. Driver level: `send_text` on a transport whose peer never
reads stays pending while `read_timeout` is 40 ms (`C:/tmp/t72/probe_a.log`). Wire level: with
`read_timeout` at 300 ms, a session parked in a write still held `active_connections=1` and
`registered_memory_bytes=33,603,584` six seconds later (`C:/tmp/t72/probe_b.log`) — the registration's
"read from the code, not reproduced" clause is now a measurement.

Fix: `WebSocketLimits::write_timeout` (`connection.rs:39`, default 10 s at `:54`, matching
`ServerLimits::write_timeout`), and `write_frame` (`:380`, routed at `:406`) hands the frame over in
pieces under `timeout_at` (`write_bounded` `:481`, `flush_bounded` `:502`) with renewal **earned** by
`MIN_PROGRESS_FOR_RENEWAL = 1024` bytes per interval (`:449`) — the PROB-0022/track-67 rule, applied
to the socket that had no bound at all. `WsError::WriteTimeout` names it.

Three tests, one per shape, and each mutant is caught by a different one:

| mutant | what it is | test that rejects it |
| --- | --- | --- |
| M1 | behaviour reverted (no deadline) | `a_peer_that_stops_consuming_costs_the_session_one_write_interval`, `a_peer_that_trickles_one_byte_per_interval_is_shed`, and the wire test (fails holding 33,603,584 B) |
| M2 | absolute per-frame cap (deadline never renews) | `a_peer_that_reads_slowly_gets_the_whole_frame` |
| M3 | renewal on any progress (no floor) | `a_peer_that_trickles_one_byte_per_interval_is_shed` |

Logs: `C:/tmp/t72/mutants.log`, `mutants_m23.log`, `mutants_m1m3.log`. Two lessons kept in the record:
a detector that **hangs** instead of failing is worthless (M2 hung until the drain loop learned to exit
on EOF), and a trickle test that stops trickling before it asserts lets M3 survive (it did, once).

## 2. Track 73 (closed 2026-10-26, three slices) — make the red gates honest rather than permanent

Order matters: ledger → lints → format.
- **`validate` — done, and not by ledger repair.** The draft of this note said the recycled rows were
  "a few lines of ledger repair"; that was wrong and the ledger says so. The three recycles live in the
  append-only `event_log.jsonl` and can only disappear by rewriting history, which the rules refuse;
  renumbering the one open item (`REQ-0001` → the genuinely free `REQ-0003`, since `REQ-0002` is a real
  closed allocation) would clear 1 of 4 lines and still leave exit 1, at the cost of falsifying 20+
  dated citations in the notes. What was actually broken is that a permanently-red check reports the
  same four lines whether nothing happened or a new ID was recycled. Closed with a ratchet instead:
  `.project-governance/tools/tests/test_recycling_ratchet.py` (5 cases) pins the standing sets by exact
  equality, recomputes them from the ledger rather than trusting the printed line, fires on two forged
  new reuses, and shows that pruning history is the only way to green the command. Track 73's first
  slice; full record in `WORKING_CONTEXT.md`'s Last Update.
- **clippy — done, in three file-locus batches, and the gate is now stricter than the debt list it
  removed.** The inventory this note started from (13 lib + 16 lib-test `aether`, 3+3 `aether-router`,
  9 `http`, 7 `middleware`, 2 `scheduler` — every one of those rows lib-or-target-scoped, so none of them
  was the workspace total) is closed: `cargo clippy --workspace --all-targets
  -- -D warnings` exits 0, which also covers the `security`, `validation` and `aether-tests` warnings
  that no per-crate row had ever listed. Where the lint asks for a change the code refuses, the refusal
  is annotated with the cost rather than silenced: `Stream`'s and `ServeOutcome`'s
  `large_enum_variant` (boxing costs an allocation per connection / per upgrade), `safe_resolve_path`'s
  `Result<_, ()>` (a named error type is a break for every caller — a track-76-shaped decision, not a
  lint one), and the router's 8-argument `search` (a per-call aggregate would not remove any state).
  The rest is fixed: let-chains, `strip_prefix`, struct literals instead of default-then-reassign, one
  `is_ok_and`/two `is_none_or`, `as_chunks::<8>`, `div_ceil`, `impl Default` in place of an inherent
  `default()` (every existing `::default()` call site keeps compiling), and a named
  `parser::ParsedRequest` alias for the `(RequestView, Option<Vec<u8>>, usize)` tuple repeated in two
  public signatures — additive, no caller changed. `fmt` came back by hand: 570 → 560 hunks, still the
  same 65 files, and rustfmt's 2024 shape for a let-chain was derived by checking each collapsed site
  against `rustfmt --edition 2024 --check` rather than by eye — a chain that *starts* with a `let` is
  split one term per line, a chain that starts with a bool expression may stay inline.
- **format — done, in seven per-crate commits, and for the same reason the ledger was ratcheted rather
  than excused.** The two honest shapes this note offered were ~8 per-crate commits or one dated sentence
  accepting the debt. The debt sentence was refused: track 73 slice 1 had just established that a
  permanently-red check carries no marginal information — it prints the same thing whether the tree got
  worse or not — and a `fmt` row deliberately left red is that same failure wearing a decision. So the
  batches went in along crate boundaries, largest-diff-file last: `63b6326` leaf crates (core, dependency,
  security, validation, runtime, benchmarks, examples), `a46f6f4` router + websocket, `dbc3b78` http,
  `aec827b` middleware, `018b5a5` `aether`, `3506038` scheduler, `e7644b9` the e2e test package. What is
  checkable about the split is its shape: `git show --name-only` on each of the seven lists `framework/`
  directories the subject line already names — one crate for batches two to seven, and the seven leaf
  crates (core, dependency, security, validation, runtime, benchmarks, examples) for batch one — so no
  commit is a repo-wide sweep and each is reviewable on its own, and the workspace gates re-executed on
  the finished tree (the §0 table) are what say the last batch did not break something an earlier one
  depended on. `cargo fmt --all -- --check` now exits **0** with zero diff blocks.
  The cost the sweep imposed is the part worth recording: reformatting moves line numbers, so every doc
  coordinate naming current code had to be re-read against the new tree. The re-derived set is
  `ACTIX_FAIR_COMPARISON.md` F1 (`tests/http_e2e.rs:1527`) and F4–F7 (scheduling `:376-383`/`:234-238`/
  `:391-397`/disarms `:240,:253,:257,:264,:269`, `QueueToken` test `:284`, `static_file` `app.rs:1121-1126`,
  `http_e2e.rs:725`, `serve.rs:158-169`, `app.rs:1853-1864`, `connection_has_token` `app.rs:2610-2622`,
  its unit test `app.rs:2965`, `read_limit` `app.rs:2183-2188`, `http_e2e.rs:770`/`:826`, WS `:168-172`,
  `app.rs:2013-2017`/`:1188-1191`, WS tests `:721`/`:734`/`:862`/`:902`/`:959`, `MIN_PROGRESS_FOR_RENEWAL`
  `:452`), `FEATURE_COMPLETENESS_MATRIX.md` (`price_response_body` `http2.rs:662`,
  `MIN_PROGRESS_FOR_RENEWAL` `http2.rs:525`), `AETHER_CORE_CAPABILITIES.md` (`parser.rs:338`),
  `ERROR_HANDLING_GUIDE_AR.md` (`app.rs:101-129`/`131-149`/`151-177`/`171-176`/`179-204`,
  `http_e2e.rs:2830`/`:2866`) and `PRODUCTION_READINESS_REPORT.md` (bodyless-`1xx` guards
  `response.rs:292-294,302-304`, `status_forbids_body` `:338`, its test `:730-748`). Coordinates inside
  dated records — the `.project-governance` track entries, the perf-baseline snapshots, the
  `git show 907dfcd^:` pins, and the rows that already say "no longer describes" — were left holding the
  coordinates of the trees they measured, which is the rule, not an oversight.

## 3. Track 74 (closed 2026-10-26) — the two memory-pricing holes that are still open (PROB-0016, PROB-0027)

Closed as written above, on the measurement it asked for: the priced container is
`EXTENSION_ENTRY_MEMORY = 160` (measured 264 B for a map's first entry and ~148 B marginal against the
shape that ships — the 128 first drafted from the *pre-pricing* shape was re-derived, see
`framework/docs/perf-baseline/extensions_pricing-2026-10-26.rs`), the opt-in declaration shipped as
`insert_sized`/`insert_extension_sized`, the capacity-only option was refused because a parsed payload
retains 6.78–8.00x its wire bytes, and the PROB-0027 rule test covers five producers rather than three.
Landed as `d681956` (code + tests), `725a6d5` (the probe), `e2fddeb` (docs), `d1eb68d` (governance), and
re-measured on that tree: 526 / 0 / 1 over 50 result lines, clippy and `fmt` exit 0, examples build 0,
`validate` still the same four permanent findings at exit 1.

- **PROB-0016** — extension payloads ride `RequestContext` and are never reported to the budget, which
  prices connections, streams, socket buffers and bodies. Shape exists already: an absolute re-price on
  change (`AdmissionGuard::buffer_set`), charged on insert, released with the request. The hard part is
  sizing an arbitrary `TypeId` value, so the two honest options are an opt-in `ExtensionSized` trait
  (additive) or charging the map's own capacity and documenting that the values inside it are unpriced.
  Pick with a measurement of what a real payload costs, not by arguing.
- **PROB-0027** — `bytes` 1.12.1 answers `owned_is_unique` false even for the allocation's sole handle,
  so a `Bytes::from_owner` body's heap cannot be named zero-copy. No client can reach it today
  (compression, `static_dir`, embedded assets all yield uniquely-owned VEC blocks). Every close costs an
  API break, a copy on the hot path, or a rule. Recommendation: the rule — a documented "h2 response
  bodies must not wrap foreign owners" plus a test that the three real producers stay priceable. A
  per-response copy to buy an unreachable case is the wrong trade.

## 4. Track 75 (closed 2026-10-26) — stop advertising one quantity and enforcing another (PROB-0028)

Measured: chunked bodies cost ~6 wire bytes per payload byte at 1-byte chunks, so the reachable decoded
body is far under the advertised `max_body_bytes`. Track 70 settled that the *wire* bound is correct
memory pricing — the enforced number is right, the label is wrong. Close in two parts: (a) name the
enforced quantity everywhere it is advertised (`ServerLimits`, `DEPLOYMENT.md`, the `AETHER_*` key), and
state the decoded ceiling the wire bound actually permits; (b) then decide whether a framing-overhead
cap belongs in the API at all. Do not move the bound from wire to decoded bytes — that is a memory
regression dressed as a correctness fix.

Closed as (a) + (b), with the ceiling measured rather than computed on paper. The boundary is
`a_chunked_upload_crosses_the_connection_budget_on_its_wire_bytes` (`http_e2e.rs:1654`): a 62-byte
head plus one-byte chunks at six wire bytes each, so 350,879 payload bytes are 2,105,341 on the wire
and served with the whole decoded body in the handler's hands, while 350,880 are 2,105,347 and are
refused 413 — 16.7 % of the advertised 2 MiB. Falsified in both directions on the guard itself: +6
bytes there fails the served half by name, −6 fails the refused half; the file was restored and the
tree re-tested. Both quantities are now stated together at every site that advertises one:
`ServerLimits::max_body_bytes` and `AetherConfig::max_body_bytes`, the guard's own comment, the
`AETHER_MAX_BODY_BYTES` row and security bullet in `framework/README.md`, the matrix's Body-budget row,
and `docs/07` §4, both `docs/09` struct blocks, `docs/00`'s RFC-9112 items in each language, and
`docs/04`'s CL branch. `framework/docs/DEPLOYMENT.md` was checked and names no body-size number, so it
had no site to rename. (b) is a refusal, not an omission: a separate framing-overhead cap would refuse
legitimate clients for a cost the wire bound has already priced, and moving the bound to decoded bytes
would break the memory registration track 32 and track 70 built. What an operator still cannot do —
name the two budgets separately rather than only as their sum — is written into the improvement
register as an open idea, not a defect, because nothing measured shows the sum being wrong.
Re-deriving the citations around these sites found six pointing at code that no longer holds the
quoted snippet; they are fixed with this track and the rest of the class is PROB-0032 (track 80).
The `cargo doc --workspace --no-deps` run went from seven phantom links to none: four in the crates
this track touched, three in crates it did not (`benchmarks`, `runtime`, `scheduler`).

## 5. Track 76 — API coherence: four items whose cost is user-visible churn

Grouped deliberately, because three are breaking and should ship as one documented pass, not three
surprises:
- **PROB-0011** — `&mut self` route registration versus by-value builders means `AetherApp::new().get(..).tls_from_files(..)`
  cannot compile (E0507). Unifying is breaking.
- **PROB-0005** — `RequestContext` owns header lines twice (public `HashMap` + private multi store).
  True single ownership means replacing the public field with an accessor: breaking for readers. Note
  this also settles register item E2, whose performance argument is weaker than the ownership one.
- **PROB-0009** (remaining half) — a handler `Err` answers 400 even for internal failures; actix/hyper
  answer 500. Status-semantics change, user-visible.
- **PROP-0001** — `aether-security` (JWT, constant-time compare) is not reachable from the facade.
  Additive; no owner decision needed, and it can land before the other three.
Decision the owner owns: the release shape (one 0.2 API pass with a migration note, or leave the API
frozen). Everything after that is mine to implement.

## 6. Track 77 — verification breadth (PROB-0012) without waiting for a Linux box

Every green number here is Windows 10.0.26200 x64 MSVC; there is no WSL or container runtime on this
host. Achievable without a second machine: `cargo check --target x86_64-unknown-linux-gnu` and
`--target aarch64-apple-darwin` (type-level parity, catches `cfg` and dependency breakage), plus a
`cfg(unix)`/`cfg(windows)` audit of `transport.rs`/`tls.rs` where the platform assumptions would live.
Real runtime parity needs either a hosted CI runner or the owner's Linux machine — that is the ask.
Until one of those exists, every doc claim stays worded as "verified on Windows".

2026-10-27 reading: eleven of the thirteen library crates type-check for `x86_64-unknown-linux-gnu`;
`security` and `websocket` stop inside `ring`'s build script for want of `x86_64-linux-gnu-gcc`, the
same with `--no-default-features`, and this host still has no docker, podman or WSL (PROB-0012 carries
the command and the crate list). Nothing executed on Linux, so the wording above does not change.

## 7. Track 78 — performance: blocked on measurement, not on ideas

Still open: the p50 gap vs Actix remains unattributed (the topology claim was withdrawn after it died
against a compiled client), no rps ceiling has been measured, and the `num_cpus` default has never been
swept with the workers pinned. Register items E1–E9 stay registered-but-unauthorized until a profile
names the stage; E5 (sharding the scheduler mutex) is already refuted and must not be re-proposed.
The protocol does not change: the owner measures, release-vs-release, same session, repeated, rotated
order, with a null arm that prices the harness's own zero. Track 61's in-repo load generator and track
62's worker knob exist for exactly this. No improvement is published before that.

## 8. Track 79 — make the evidence outlive the scratch directory

Docs and governance notes cite measurements by path (`C:/tmp/t70_suite_final.log`,
`C:/tmp/t72/probe_b.log`). That directory gets deleted — by the owner, routinely, and it is not
malice. Fix is structural, not clerical: every probe that a claim rests on becomes a committed,
re-runnable artifact (a `framework/tests/probes/` binary, or the test itself with the number written
into its doc comment the way track 70 wrote a 3-of-4 flake rate into one). Where a probe cannot be
committed, the doc must carry the reading, the exact command, and the date it was taken.

## 9. Sequencing

| track | items | owner decision needed? | first evidence step |
| --- | --- | --- | --- |
| 72 | PROB-0030 | no | done — reproduced, fixed, three mutants caught |
| 73 | fmt / clippy / validate | one: repair vs accepted-debt (the `fmt` half only) | validate half ratcheted (slice 1); clippy half closed — `--workspace --all-targets -- -D warnings` exits 0 (slice 2); only the `fmt` decision is left |
| 74 | PROB-0016, PROB-0027 | no (PROB-0027 close is a rule) | done — priced on a live server, both on HTTP/1.1 and h2c; 513 -> 526 |
| 75 | PROB-0028 | no — the label was the defect, and the cap was refused on evidence | done — ceiling re-measured (350,879 served / 350,880 refused, 16.7 %), both quantities named at every advertised site, one wire test added; 526 -> 527 |
| 76 | PROB-0005/0009/0011, PROP-0001 | **yes** (three breaking) | nothing until the release shape is chosen; PROP-0001 can go now |
| 77 | PROB-0012 | **yes** (CI runner or a Linux host) | first step taken 2026-10-27 — the target installs and `cargo check --workspace --target x86_64-unknown-linux-gnu` fails only in `ring`'s build script (`x86_64-linux-gnu-gcc` missing; no gcc/clang/zig and no WSL here); `aether-http`, `aether-router`, `aether-core` and the `#[cfg(unix)]` shutdown block check clean for Linux; the whole workspace still needs the owner's host or cross compiler |
| 78 | perf, E1–E9 | **yes** (owner measures) | pinned worker sweep, task #69 |
| 79 | evidence durability | no | done 2026-10-27 — six scratch pointers in the readiness report now state method instead of a directory, the four raw logs `SUMMARY.md` already indexed are committed (12 -> 16 files), and `evidence_check.py` fails on the next absolute path that leaves the repository; see §12 |
| 80 | PROB-0032 | no | done 2026-10-27 — 36 of the 61 citations in the `docs/` human set named a span that did not hold the prose; all re-derived, and `cite_check.py` now fails on the next one; see §11 |
| 81 | PROB-0033 | no | done 2026-10-27 — baselines taken with `wait_for_registration`; three full-suite runs 527 / 0 / 1; a leaked handler guard caught by both fixed tests; see §10 |

I will take 73, 74, 75 and 79 as far as the evidence allows without asking again; 80 is done (§11);
79 is done (§12); 76, 77 and 78 are stopped on the owner's decisions and machine, not on analysis.

## 10. Track 81 (executed 2026-10-27, unplanned) — a test baseline that measured the harness's own scheduling

Not in this roadmap when it was drafted: track 75's final re-verify, run on the tree it had just
committed rather than on the tree its own readings came from, returned `TEST=101`. Two `http2_e2e`
tests sampled `registered_memory_bytes` immediately after the client handshake, but the connection's
own `CONN_BASE_MEMORY` (32 KiB) is admitted by the server's accept task — so under suite load the
sample read 0 and the settle assertion then asked whether a stream's charge had fallen to a baseline
that never included the connection. Production was correct; the test measured the harness. Both sites
now take the baseline with `wait_for_registration(&layer, CONN_BASE_MEMORY)` and assert it — the
pattern the same file already carried at `:888` — and a deliberately leaked handler guard
(`std::mem::forget`) makes both tests fail at their settle assertion (65552 vs 32768, 540856 vs
524472), so the assertions are shown to have teeth. Called 81, not 76, only because 76–80 are
reserved above: one number, one meaning. One fixed-pause wait of the same class remains in that file
(`:1531`, a `150 ms` sleep before reading the stream's charges); it is recorded as unverified rather
than rewritten on suspicion, and the file's other two `150 ms` occurrences are not this class
(`:1251` asserts on elapsed time, `:841` sleeps inside a bounded poll loop).

## 11. Track 80 (executed 2026-10-27) — the citations checked against the code they name

The plan was one sentence: read each cited span and require it to hold what the prose claims. The
measurement made it worth writing a gate rather than fixing a list. At `e81efed` the `docs/` human set
carried 61 citations over 40 distinct spans, and **36** coordinates — in 8 of the 14 documents —
named a span that did not hold the prose. Every one resolved to an existing file and an in-bounds
span, so an existence check had passed them all; `app.rs:1946-1950` pointed at another branch of the
same `conn_buf` loop, and `response.rs:287` at a date write beside the header emitter. The last seven
were found only by reading every pin: `docs/02` quoted a parse-loop excerpt at the accept arm and the
write deadline rather than at the loop it pastes, `docs/09` started an `IntoResponseError` span inside
the doc comment above it, and `node.rs:41-43` stopped one line short of the function's closing brace.

`.project-governance/tools/cite_check.py` now reads both citation forms, resolves exact path then
unique basename, and fails on nine conditions including a missing file, an ambiguous basename, an
out-of-bounds span, an unpinned span, a pin whose shape disagrees with the span, and a first or last
line that moved or was replaced. Pins are `(file, first line, last line) -> regex |
(first regex, last regex)`, 45 for 45 spans; both ends are in the key because a pin that proves one
anchor line is blind to an insertion *inside* the span — the same off-by-one that had shipped in
`docs/02` survived the first version of the gate because a 3-line span tolerates a one-line shift.
Four mutants on the real tree, a fixture that moves the span's end without touching its start, 19
unittests, and a repository test that asserts `>= 50` citations and that every pin is used, so an
emptied corpus fails instead of passing.

The notes corpus was measured too: 268 citations, 32 unresolvable (external crates, other projects,
sentence-local short forms), so it is not mechanically gate-able at a prize worth paying. The seven
coordinates PROB-0032 named were re-derived by hand and are recorded in the register; the residual is
said to be unverified rather than implied to be clean.

## 12. Track 79 (executed 2026-10-27) — evidence that survives the directory it was taken in

§8 asked for one thing: every probe a claim rests on becomes a committed, re-runnable artifact, and
where a probe cannot be committed the document carries the reading, the command and the date. Measured
first, across the whole committed tree: the two user-facing globs held 5 machine-absolute paths in 2
files; the four governance notes hold 118 mentions over 71 distinct paths and survive their own
subject because each line states its reading; `AGENTS.md` holds the `C:/tmp` isolation rule (outside
the repository by design) and `framework/tests/tests/scheduling.rs` held one doc comment pointing at a
deleted probe log. Every failing user-facing path was a `PRODUCTION_READINESS_REPORT.md` scratch
pointer — and the archive those sections rest on was itself half missing: `SUMMARY.md` indexes six raw
lock-split logs and four of them existed only in the owner's scratch directory, including
`run4_pacer_control.txt`, the record of the withdrawn first paced run. `cmp` showed the tree's `run5`
and `run6` are byte-identical to the copies beside them, so the four logs were committed (12 -> 16
files; the baseline had said 11), the index became whole, and the external path left
`BASELINE-2026-10-20-SCHED-ROTATION.md` with its count corrected to 16.

The report now states method where it used to state a directory: `cargo test --workspace` and a date
at `:431`/`:441`, an explicit "the log is not preserved, here is what the number stands on" at `:449`,
portable notation for the temp directory at `:765-767`, and `aether-probe` named as a sibling
directory at `:781`. The four `file:///c/Users/...` links stay because they resolve inside the
repository, which is the only test that matters.

`.project-governance/tools/evidence_check.py` enforces that test: a machine-absolute path in a
user-facing document must resolve inside the repository, over `docs/**/*.md` and
`framework/docs/**/*.md`; `~`, `$TMPDIR` and `%TEMP%` are exempt because they resolve per reader, and
the rule fails closed — a legitimately external path is a finding whose fix is portable notation or a
reasoned exemption here. 16 unittests pin the refusals; the first version read every `http://` as
drive `p:`, missed that `file:///etc/x` was being read as the *relative* path `etc/x` (so every
POSIX-spelled link passed as inside), and is falsified against the tree it was written for: on
`3c838e3`'s readiness report it returns 6 findings at `:431`, `:441`, `:449`, `:766` (twice) and
`:781`, none missed. Two lines outside the globs were fixed by hand — the `scheduling.rs` doc comment
that cited a deleted probe log, and `code-hashes-2026-10-19.txt`, which listed `response.rs` twice
with two hashes and one absolute spelling; three of its six hashes reproduce from `1116e1a`, the
first commit, while `app.rs` and both response.rs lines were taken on a working tree that changed
before that commit, and the file carries a dated header saying which pair disagrees with itself.

An independent reviewer read the two commits (read-only, one verdict: SHOULD-FIX) and refuted two
numbers in the first draft of this section: the hash archaeology above — my scan had iterated the
table's short paths instead of the full ones, so every lookup missed, and a second scan tested only
CRLF variants — and the archive count, since `git ls-tree 3c838e3` shows 12 entries, not 11. It also
showed the POSIX test passed under the old `as_path`, because the finding echoes the token the
assertion searched for. All three are corrected, and both tests now fail under the old code (2
failures under the old `as_path`, 7 fixture tests under the old regex) instead of merely counting.

The same pass took the cheap half of PROB-0012: the Linux target installs and
`cargo check --workspace --target x86_64-unknown-linux-gnu` fails only in `ring`'s build script
(`x86_64-linux-gnu-gcc` absent; no gcc/clang/zig and no WSL on this box), while `aether-http`,
`aether-router`, `aether-core` and the one `#[cfg(unix)]` shutdown block check clean for Linux. A
suspected shadowing defect in `use tokio::signal::unix::signal` was refuted by compiling, so it is not
in the record as a defect. The full workspace still waits on the owner's Linux host or cross C
toolchain.

## 13. Track 82 (executed 2026-10-27, governance) — one command, and a red line that cannot grow

§0's table states the gates; from track 82 one command runs them: `bash gates.sh` at the repository
root. It prints one line per gate and exits non-zero if any failed. `validate` is the exception that
needed a decision, not a workaround: its exit 1 is pinned to exactly the four standing findings, the
same set the recycling ratchet test guards, so a fifth finding fails the run and a missing one fails
it too. Register: `2026-10-21-improvement-register.md`, `## Track 82`. The four earlier hygiene
commits of the same pass (map, PROB-0009 retitle, track index) are recorded there as well. Nothing in
this track changes what any gate checks; it changes who has to remember to run them.

## 14. Track 83 (executed 2026-10-27, framework) — the dropped 5xx detail now has somewhere to go

PROB-0009's residual is closed: a 5xx still redacts its message from the body, but the message is
handed to an optional process-wide reporter (`aether::set_error_reporter`, `ErrorReport { request_id,
status, code, detail }`) under the same `X-Request-ID` the client receives. The request serial is a
task-local inside the spawned handler task, so the success path allocates no id string. A user error
type opts in through `redacted_detail`; a 4xx is never reported, and a 5xx that publishes its detail
is not reported twice. One new integration target (`tests/tests/error_reporting.rs`) and one
doctest take the suite to 529 / 0 / 1 over 51 `test result:` lines. Register:
`2026-10-21-improvement-register.md`, `## Track 83`. Commits `a0c1b94` (framework) and `1f01275`
(docs, which also re-derived 30 citations after the code moved lines). Nothing in this track changes
a protocol or adds a wire field; it changes where an operator can look when a 500 has no body.

## 15. Track 84 (executed 2026-10-27, framework) — the receive deadline stands on its own

Every request used to be received under `max_request_time`, the same number that bounds handler
execution, so a slow-but-legitimate upload could only be admitted by giving every handler the same
extension. The receive phase (HTTP/1 head and body, HTTP/2 body) is now bounded by
`max_receive_time` / `AETHER_MAX_RECEIVE_TIME_SECS`, and `max_request_time` bounds only the handler.
Defaults are unchanged (30 s each), so no deployed behaviour moves unless an operator sets the new
knob. Two wire tests pin the independence in both directions, and the HTTP/2 stalled-body test moved
to the new setting. Register: `2026-10-21-improvement-register.md`, `## Track 84`. The suite reads
530 / 0 / 1 over 51 `test result:` lines. Nothing pushed.

## 16. Track 85 (executed 2026-10-27, framework) — a handler stops when its client is gone

The matrix's remaining-work item 3. Dispatch parks the connection task inside
`timeout(request_timeout, join_handle)`, so a client that walked away mid-handler was learned only
at write time and the handler ran to completion for a socket nobody was reading. The fix is a
`PeerWatch` arm raced against the handler in a `biased` select: when it resolves, the handler is
aborted exactly as the deadline aborts it and the core returns `ServeOutcome::ClientGone`, which
the frontend turns into a close with no bytes. HTTP/1 reads ahead through the transport (the only
observation that works for TLS) into the connection's own buffer, and treats only a read **error**
as departure — an RST on plaintext, rustls's end-without-`close_notify` on TLS; a clean EOF is a
half-close that the framework must still answer, so it settles to `Pending` and the write path
remains the detector. HTTP/2 watches `SendResponse::poll_reset`, which covers a per-stream
`RST_STREAM` and the failure h2 reports for every stream when the connection dies. Six wire tests
pin the cancelling direction in all three protocols and the not-gone direction (pipelined request,
connected keep-alive client, `close_notify` half-close); three mutations (watch never fires, EOF
treated as gone, `ResetWatch` never fires) each fail the intended tests and were reverted.
Register: `2026-10-21-improvement-register.md`, `## Track 85`. Nothing pushed.
The suite reads 536 / 0 / 1 over 51 `test result:` lines.

## 17. Track 86 (executed 2026-10-27, framework) — a server that is going away says so

The matrix's remaining-work item 9. `AetherApp::shutdown` dropped every WebSocket session on the
floor: the connection task sat inside `WebSocket::recv`, so a client saw the TCP close with no
closing handshake, which RFC 6455 §7.4.1.1 has a status code for — 1001, "going away". The
transport now owns the signal rather than the runtime: `WebSocket::from_parts_with_shutdown` takes
the `watch::Receiver<bool>` the app already uses for HTTP/1 and HTTP/2 drains, and `recv` races it
(`biased`) against the pending read. The receiver is pre-checked with `borrow_and_update` because a
clone made after the flag flipped inherits the seen version and `changed()` alone would go quiet
forever — a mutation that removed the pre-check hung the upgraded-during-shutdown test, which is
how that hazard was found and pinned. Dispatch gives the session a bounded grace
(`WS_SHUTDOWN_GRACE`, 1 s) inside `tokio::time::timeout`: a session that returns within it has
completed its closing handshake and the connection guard is marked complete, while one that is
stuck in a handler is aborted exactly as before, so the HTTP drain's "grace then cancel" shape now
covers WebSockets too. Four alternatives were rejected on evidence (writing the frame from the
connection task, which no longer owns the transport; keeping the abort and documenting it; waiting
for the handler without a bound, which one stuck handler would turn into a hung shutdown; reusing
`write_timeout` as the grace, three orders of magnitude too long and measuring something else), and
four mutations were run — three decisive, one (abort immediately, no grace) honestly recorded as
not decisive because the wire test cannot distinguish it. The code insertion above the connection loop
moved 22 pinned `app.rs` coordinates; all 28 inline citations in six root `docs/` files were
re-derived, so `cite_check.py` reads 66 citations over 45 spans and 0 findings. Register:
`2026-10-21-improvement-register.md`, `## Track 86`. The suite reads 540 / 0 / 1 over 51
`test result:` lines (308 unit + 226 integration + 6 doc). Nothing pushed.

## 18. Track 87 (executed 2026-10-27, docs) — the error contract exists; the papers said it did not

The readiness report's §9 item 1 and register row E9 both still presented "typed error mapping"
(`IntoResponse for AetherError`, 500 for internal errors) as open, six days after D9 delivered the
contract as a local `IntoResponseError` trait with a blanket `Result` impl and two wire tests. Both
now say delivered and name the shape the code actually has: the trait at `app.rs:121-159`, the
message impls at `:161-179`, `AetherError`'s statuses at `:181-214`, the response at `:216-249`,
and the reason the bound is a local trait rather than `IntoResponse` — the latter was measured to
answer an `Err` with 200, because the same blanket serves `&'static str`.

Verifying the claim against the source also found 15 dead coordinates in the documents that teach
the error contract: 8 in `ERROR_HANDLING_GUIDE_AR.md` (six `app.rs` spans and the two `http_e2e`
test lines, which had been dead since before track 86), 2 in `FULL_FRAMEWORK_DOCUMENTATION_AR.md`,
4 in the matrix's two error rows, and 1 in the readiness report's wire-budget link. All are
re-derived from the code; historical documents that declare themselves snapshots are untouched, and
the measured coverage boundary of `cite_check.py` (root `docs/` only: 66 citations / 45 spans
against 67 citations in `framework/docs/`, 21 of which sit in unpinned teaching documents) is
recorded with the follow-up to extend the glob to that teaching subset. Register:
`2026-10-21-improvement-register.md`, `## Track 87`. No code or test changed, so the suite still
reads 540 / 0 / 1. Nothing pushed.
