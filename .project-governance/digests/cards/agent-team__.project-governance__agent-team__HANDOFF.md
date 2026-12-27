# Team handoff

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/agent-team/HANDOFF.md`
- role: agent-team / kind: markdown / status: live
- size: 14.4 KiB, 174 line(s), sha256 `8761899dc7d3`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- Current state only. Rewrite it after each milestone; history and evidence live in `.project-governance/TRACK_INDEX.md` and the improvement register, not here. - `.project-governance/agent-team/HANDOFF.md:3`

## Headings

- # Team handoff
- ## Now
- ## Track 213 - repaired and audited to "no critical decision lost" (2026-11-18)
- ## Running jobs
- ## Open work
- ## Next command

## Key lines (verbatim)

- [decision] Governing prompt: `.project-governance/SYSTEM_PROMPT.md` (read it first). For a condensed view of the ledger, rules and notes, read `.project-governance/WISDOM.md` - derived, rebuilt by `summarize`, never edited. - `.project-governance/agent-team/HANDOFF.md:10`
- [number] Track 205 bounded the last close path that could wait on a peer with no deadline. Measured first: on TLS the shutdown is a `close_notify` write, so a peer with a 4 KiB receive window that stopped reading took 128 KiB and then left `shutdown()` pending past two seconds, while a plaintext socket's shutdown is one syscall that returns. `Stream::shutdown_within` bounds the TLS arm with `write_timeout`, every established-transport close site in `app.rs` calls it, and the WebSocket going-away FIN gets its own `write_timeout` interval; the shed admission FIN stays a raw `TcpStream` and is documented as unable to pend. Three transport tests and one WebSocket test pin it, and three mutants - unbounded TLS arm, unconditional give-up, unbounded WS FIN - each killed their intended test. - `.project-governance/agent-team/HANDOFF.md:13`
- [number] Track 206 probed that close contract on a real TLS listener with hostile peers, then pinned what the probes verified: a completed response ends with a `close_notify` (a truncated record leaves a ragged EOF the client can see instead), and a peer that stops reading is released within its write budget. The probe's stalled client had a 4 KiB receive window, absorbed 128 KiB, and was released 1.52 s into a 2 s budget while a second client was answered 200; an abandoned 32 MiB body ended raggedly, and the same body finished with a clean `close_notify` under a 30 s budget. Two `tls_e2e` tests pin both, and `AetherConfig::max_response_time` now documents what its budget covers on each frontend instead of only its default. - `.project-governance/agent-team/HANDOFF.md:22`
- [verdict] Track 207 extended the in-repo fuzz campaign to the last byte-parsing surface it did not drive: `multipart/form-data`. `exercise` now runs both `MultipartForm` entry points on the same bytes, with the boundary recovered from the body's own opening delimiter line so a mutated form keeps reaching the part loop; four `aether-fuzz` tests (4 -> 8) make the branch's outcome observable and pin the oracle, and five committed seeds (12 -> 17) carry the adjacent-delimiter, escaped-filename, truncated and empty-name shapes. Two mutants - removing the track-130 clamp and relaxing the empty-name guard - each make a committed seed fail at replay with exit 1. No production code changed. A 120 s campaign made 6 000 640 executions (2 600 buckets, 0 crashes) and a 60 s run at seed 9001 made 3 391 488 (0 crashes); the wall-clock rate is under half 2026-10-30's because the multipart passes scan the body three times, and no performance claim is made. - `.project-governance/agent-team/HANDOFF.md:30`
- [decision] Track 209 re-derived the five stale test counts Track 208 had left, each with the command its own document names: `framework/README.md` now prints 108 raw-socket, 15 TLS and 90 HTTP/2 wire tests (`grep -c '#\[\(tokio::\)\?test'`, re-run 2026-11-13); `DEPLOYMENT.md` and `FULL_FRAMEWORK_DOCUMENTATION_AR.md` print 26 TLS unit tests (15 revocation: six CRL, nine OCSP) and 15 wire tests, with the `Debug` pin named; the matrix's TLS row prints 26/15 and its per-file paragraph the 112-test split (`app.rs` 31, `tls.rs` 26, `http2.rs` 17, `extensions.rs` 17, `static_dir.rs` 8, `transport.rs` 6, `request_body.rs` 5, `serve.rs` 1, `auth.rs` 1), matching `cargo test -p aether --lib -- --list` module for module. Dropping two code spans from the rewritten grouping moved the name census 1480 -> 1478 bare, so the three current copies were re-pinned, and Track 208's note was corrected where it had recorded the README's TLS count as 15 and a `tls_e2e` 11 claim the matrix never made. - `.project-governance/agent-team/HANDOFF.md:52`
- [decision] Track 210 ran the certified comparison matrix the owner asked for and drew the line around what it may become: round 1 was refused by `check_arms_run.ps1` (the 8-connection block carried two `NOT-DELIVERED` `aether_self` rows, the block's 3rd and 11th quietest of 25 at 3.1% and 6.4% HostCpu against a 1.7% minimum and an 11.3% median, so the cause was the generator's 2.67 ms slot against the Windows 1 ms timer, not CPU contention), the whole round was re-run under a new label with the same rate and the same six binary fingerprints, and that rerun certified 50 rows with no rejection in either block. The figures stay session-local under `framework/target/`: the 2026-10-24 ruling and the 2026-11-05 principal directive make the owner's own run the thing that turns them into a result, so no median or delta was written into the register or a document. - `.project-governance/agent-team/HANDOFF.md:63`
- [decision] Track 211 recorded the certified round's medians after the owner delegated the decision, quoting that delegation as the one-round exception to the 2026-10-24 ruling and leaving the ruling in force. Two deltas clear the identical-binary band in both shapes: Actix's median latency is 421 vs 491 us at 8 connections and 427 vs 500 us at 64 (14-15% below Aether, with Aether's default headers included by the owner's option (a) decision), and Axum's peak working set is 0.7 MB and 1.5 MB lower. p99, cpu/req and Actix's RSS are inside the band and are recorded as no reproducible direction. The box was not idle (HostCpu medians 36.2% and 31.6%), fixed mode ranks nothing about throughput, and the next work is the declared normalized-header experiment that separates the product's path from the two headers it emits - attribution before tuning. - `.project-governance/agent-team/HANDOFF.md:72`
- [verdict] 2026-11-16 campaign: a snapshot of the uncommitted tree was hashed (`C:/tmp/aether-audit/tree-2026-11-16.tar.gz`, sha256 `2997729e...f345b`; HEAD `9ba90f7` plus 67 porcelain entries), a nine-gate ladder on that tree returned nine green (`validate` exit 1 with exactly its four pinned findings), and the census was recorded in `.project-governance/notes/2026-11-16-census-and-retention.md`: suite 990/0/1 over 64 lines, harness 69 PASS / 0 FAIL (52 + 17 cases), govtests 219 + 98, cite 123 in 17 documents (86 spans, 0 findings; 395 qualified / 1478 bare names), evidence 36 and counts 6 documents at 0 findings. - `.project-governance/agent-team/HANDOFF.md:81`
- [number] A consultation on the Actix gap is complete (`20261116-184723-ec8dc1`): three opencode roles (architect, critic, pragmatist) answered read-only, the lead checked every load-bearing claim on the 2026-11-16 snapshot, and an adversarial cross-review (`20261116-185837-6ff415`) returned SURVIVES-WITH-FIXES for the merged position and BLOCKED for the proposed round as written. The report is `C:/tmp/aether-audit/CONSULTATION_2026-11-16.md` (sections I-IX plus X, which records the review's ten defects, the six adopted, the four refuted on the tree, and the two refusals). The decision is recorded in `consults/20261116-184723-ec8dc1/decision.md`: no code change this cycle; the next spend is the owner-run three-rung ladder (8w@3000 anchor, 8w@375, 1w@375; arms aether,aether_self,actix; 7 reps; per-rung sigma <= 30 us gate on the paired p50 delta; c8 primary), pending the owner's approval and one further independent reviewer. The lead's three read-only findings are in it as established code facts: one buffer + one `write_all` with a no-op plaintext flush, every request arming a `ReadAheadWatch` that issues an extra read, and no scheduling layer on the certified arm. - `.project-governance/agent-team/HANDOFF.md:94`
- [verdict] `python -B .project-governance/tools/digest_corpus.py check` # exit 0 only while the digests still describe the tree; rebuild after any source edit - `.project-governance/agent-team/HANDOFF.md:173`

## Decision coverage (verbatim)

### Team handoff - `.project-governance/agent-team/HANDOFF.md:1`

Current state only. Rewrite it after each milestone; history and evidence live in
`.project-governance/TRACK_INDEX.md` and the improvement register, not here. - `.project-governance/agent-team/HANDOFF.md:3`

### Now - `.project-governance/agent-team/HANDOFF.md:6`

- Goal: this folder is real background automation for the framework's work; the lead stays in
  Qoder, and a worker edits its own worktree that the lead applies. A hard question can open a
  consultation (`consult start`). - `.project-governance/agent-team/HANDOFF.md:7`

- Governing prompt: `.project-governance/SYSTEM_PROMPT.md` (read it first). For a condensed view of
  the ledger, rules and notes, read `.project-governance/WISDOM.md` - derived, rebuilt by
  `summarize`, never edited. - `.project-governance/agent-team/HANDOFF.md:10`

- Track 205 bounded the last close path that could wait on a peer with no deadline. Measured
  first: on TLS the shutdown is a `close_notify` write, so a peer with a 4 KiB receive window that
  stopped reading took 128 KiB and then left `shutdown()` pending past two seconds, while a
  plaintext socket's shutdown is one syscall that returns. `Stream::shutdown_within` bounds the
  TLS arm with `write_timeout`, every established-transport close site in `app.rs` calls it, and
  the WebSocket going-away FIN gets its own `write_timeout` interval; the shed admission FIN stays
  a raw `TcpStream` and is documented as unable to pend. Three transport tests and one WebSocket
  test pin it, and three mutants - unbounded TLS arm, unconditional give-up, unbounded WS FIN -
  each killed their intended test. - `.project-governance/agent-team/HANDOFF.md:13`

- Track 206 probed that close contract on a real TLS listener with hostile peers, then pinned what
  the probes verified: a completed response ends with a `close_notify` (a truncated record leaves a
  ragged EOF the client can see instead), and a peer that stops reading is released within its
  write budget. The probe's stalled client had a 4 KiB receive window, absorbed 128 KiB, and was
  released 1.52 s into a 2 s budget while a second client was answered 200; an abandoned 32 MiB
  body ended raggedly, and the same body finished with a clean `close_notify` under a 30 s budget.
  Two `tls_e2e` tests pin both, and `AetherConfig::max_response_time` now documents what its budget
  covers on each frontend instead of only its default. - `.project-governance/agent-team/HANDOFF.md:22`

- Track 207 extended the in-repo fuzz campaign to the last byte-parsing surface it did not drive:
  `multipart/form-data`. `exercise` now runs both `MultipartForm` entry points on the same bytes,
  with the boundary recovered from the body's own opening delimiter line so a mutated form keeps
  reaching the part loop; four `aether-fuzz` tests (4 -> 8) make the branch's outcome observable and
  pin the oracle, and five committed seeds (12 -> 17) carry the adjacent-delimiter,
  escaped-filename, truncated and empty-name shapes. Two mutants - removing the track-130 clamp and
  relaxing the empty-name guard - each make a committed seed fail at replay with exit 1. No
  production code changed. A 120 s campaign made 6 000 640 executions (2 600 buckets, 0 crashes)
  and a 60 s run at seed 9001 made 3 391 488 (0 crashes); the wall-clock rate is under half
  2026-10-30's because the multipart passes scan the body three times, and no performance claim is
  made. - `.project-governance/agent-team/HANDOFF.md:30`

- Track 208 applied a documentation language pass that a worker (opencode, job
  `20261113-203835-7a8d0b`) prepared in its own worktree: 14 dead table-of-contents anchors in three
  documents retargeted to the headings' real slugs (12 of them in
  `FULL_FRAMEWORK_DOCUMENTATION_AR.md`, whose table also gained the missing §16 and §19 and lost a
  mislabelled entry 16), and 19 Arabic wording places corrected (`تعداد`, `ترويسَتين`, `تُفوِّض`,
  `بين 6 و25`, `تدفّق`, `تبعيّتَي`, `البايتات`, `الضغط (permessage-deflate)`, `الوسيط`,
  `المجموعة`, `البادئة`, `يُصرِّف`, `مُخزَّن`). The lead reviewed the diff hunk by hunk, corrected one
  number in the worker's own report (12 dead anchors, not 13), applied the two `docs/06` edits on
  the CRLF file rather than the worker's LF copy, and kept a report at
  `.project-governance/notes/2026-11-13-doc-language-report.md`. No code, test, number or citation
  changed. - `.project-governance/agent-team/HANDOFF.md:41`

- Track 209 re-derived the five stale test counts Track 208 had left, each with the command its own
  document names: `framework/README.md` now prints 108 raw-socket, 15 TLS and 90 HTTP/2 wire tests
  (`grep -c '#\[\(tokio::\)\?test'`, re-run 2026-11-13); `DEPLOYMENT.md` and
  `FULL_FRAMEWORK_DOCUMENTATION_AR.md` print 26 TLS unit tests (15 revocation: six CRL, nine OCSP)
  and 15 wire tests, with the `Debug` pin named; the matrix's TLS row prints 26/15 and its per-file
  paragraph the 112-test split (`app.rs` 31, `tls.rs` 26, `http2.rs` 17, `extensions.rs` 17,
  `static_dir.rs` 8, `transport.rs` 6, `request_body.rs` 5, `serve.rs` 1, `auth.rs` 1), matching
  `cargo test -p aether --lib -- --list` module for module. Dropping two code spans from the
  rewritten grouping moved the name census 1480 -> 1478 bare, so the three current copies were
  re-pinned, and Track 208's note was corrected where it had recorded the README's TLS count as 15
  and a `tls_e2e` 11 claim the matrix never made. - `.project-governance/agent-team/HANDOFF.md:52`

- Track 210 ran the certified comparison matrix the owner asked for and drew the line around what
  it may become: round 1 was refused by `check_arms_run.ps1` (the 8-connection block carried two
  `NOT-DELIVERED` `aether_self` rows, the block's 3rd and 11th quietest of 25 at 3.1% and 6.4%
  HostCpu against a 1.7% minimum and an 11.3% median, so the cause was the generator's
  2.67 ms slot against the Windows 1 ms timer, not CPU contention), the whole round was re-run under
  a new label with the same rate and the same six binary fingerprints, and that rerun certified 50
  rows with no rejection in either block. The figures stay session-local under `framework/target/`:
  the 2026-10-24 ruling and the 2026-11-05 principal directive make the owner's own run the thing
  that turns them into a result, so no median or delta was written into the register or a document. - `.project-governance/agent-team/HANDOFF.md:63`

- Track 211 recorded the certified round's medians after the owner delegated the decision, quoting that
  delegation as the one-round exception to the 2026-10-24 ruling and leaving the ruling in force. Two
  deltas clear the identical-binary band in both shapes: Actix's median latency is 421 vs 491 us at 8
  connections and 427 vs 500 us at 64 (14-15% below Aether, with Aether's default headers included by
  the owner's option (a) decision), and Axum's peak working set is 0.7 MB and 1.5 MB lower. p99,
  cpu/req and Actix's RSS are inside the band and are recorded as no reproducible direction. The box
  was not idle (HostCpu medians 36.2% and 31.6%), fixed mode ranks nothing about throughput, and the
  next work is the declared normalized-header experiment that separates the product's path from the
  two headers it emits - attribution before tuning. - `.project-governance/agent-team/HANDOFF.md:72`

- 2026-11-16 campaign: a snapshot of the uncommitted tree was hashed
  (`C:/tmp/aether-audit/tree-2026-11-16.tar.gz`, sha256 `2997729e...f345b`; HEAD `9ba90f7` plus 67
  porcelain entries), a nine-gate ladder on that tree returned nine green (`validate` exit 1 with
  exactly its four pinned findings), and the census was recorded in
  `.project-governance/notes/2026-11-16-census-and-retention.md`: suite 990/0/1 over 64 lines,
  harness 69 PASS / 0 FAIL (52 + 17 cases), govtests 219 + 98, cite 123 in 17 documents (86 spans,
  0 findings; 395 qualified / 1478 bare names), evidence 36 and counts 6 documents at 0 findings. - `.project-governance/agent-team/HANDOFF.md:81`

- Retention pass the same day: `summarize` rebuilt `WISDOM.md` (18 KiB, current), `consolidate`
  found no pair at or above 0.55, `clean --apply` folded Track 208's job into `jobs/digest.md`, and
  the finished-track scratch was deleted from `C:/tmp` (aether-clean, aether-clean-arm, armcheck,
  t207-t209 scripts, robocopy logs; about 670 MB) plus `framework/target/compare-arms-pilot*`. Kept:
  `C:/tmp/profgen` (causal #364 inputs), `C:/tmp/aether-diag*` (L2 instrument), `fnscan`,
  `aether-audit`, and the certified 2026-11-13 evidence directories. - `.project-governance/agent-team/HANDOFF.md:88`

- A consultation on the Actix gap is complete (`20261116-184723-ec8dc1`): three opencode roles
  (architect, critic, pragmatist) answered read-only, the lead checked every load-bearing claim on
  the 2026-11-16 snapshot, and an adversarial cross-review (`20261116-185837-6ff415`) returned
  SURVIVES-WITH-FIXES for the merged position and BLOCKED for the proposed round as written. The
  report is `C:/tmp/aether-audit/CONSULTATION_2026-11-16.md` (sections I-IX plus X, which records the
  review's ten defects, the six adopted, the four refuted on the tree, and the two refusals). The
  decision is recorded in `consults/20261116-184723-ec8dc1/decision.md`: no code change this cycle;
  the next spend is the owner-run three-rung ladder (8w@3000 anchor, 8w@375, 1w@375; arms
  aether,aether_self,actix; 7 reps; per-rung sigma <= 30 us gate on the paired p50 delta; c8
  primary), pending the owner's approval and one further independent reviewer. The lead's three
  read-only findings are in it as established code facts: one buffer + one `write_all` with a no-op
  plaintext flush, every request arming a `ReadAheadWatch` that issues an extra read, and no
  scheduling layer on the certified arm. - `.project-governance/agent-team/HANDOFF.md:94`

- Track 212 made the record readable instead of merely stored: `.project-governance/digests/` now
  holds a derived, extractive index of every declared project text file - inside the repository and
  in the six external roots - built by `python -B .project-governance/tools/digest_corpus.py
  build` and verified by `check`. Every line in it is a quotation with a `path:line` coordinate, so
  the digests navigate the past and the present without inventing a claim. Read `digests/SECTIONS.md`
  first for the passages that matter now, then `INDEX.md`; `WISDOM.md` keeps its own job of
  condensing the ledger and rules. The policy is `notes/2026-11-16-summarization-policy.md`: sources
  are never moved, identical files are one source under `alias_of`, a file above 100 KiB contributes
  only its newest 8 sections with their real coordinates, data files are counted rather than
  interpreted, a credential is redacted before extraction, an absent or changed external root is a
  warning, a missing in-repo root refuses the build (exit 2), and a missing in-repo source fails
  `check` (exit 1); `manifest.json` hashes every derived file so a hand-edited digest is caught too.
  The live `agent-team/jobs/` spool is excluded and the condensed `jobs/digest.md` is indexed in its
  place. 161 sources, 119 unique, 42 mirrors, 116 cards; twenty tests pin the rules and the exit
  codes. Rebuild it after any source edit; a stale digest is worse than none. - `.project-governance/agent-team/HANDOFF.md:107`

## Track 213 - repaired and audited to "no critical decision lost" (2026-11-18) - `.project-governance/agent-team/HANDOFF.md:123`

- The owner's criterion is met on the r4 snapshot: an independent judge read the ten-source layer
  and returned SHOULD-FIX with zero critical-loss groups - all 217 reader entries preserved (91
  critical), 224 digest records exact, 0 wrong references among the 215 whose original was in the
  snapshot, 0 fabricated claims. The two earlier rounds were BLOCKED (C2: 44 critical groups; C3:
  one critical loss, roadmap `:33-34`) and their defects were repaired, never relabelled. - `.project-governance/agent-team/HANDOFF.md:124`

- The three alterations the r4 judge found are repaired with a red-first test and a mutant each:
  the redactor no longer eats the policy's own `` `password:[redacted]
  its read window, and WISDOM prints `__pycache__/` again. Mutants 7/7 (round 4) and 3/3 (round
  4b), all restored; digest tests 76, team library 22; `check` green on 161 sources and 120
  derived artifacts. Rebuild the digests after any source edit. - `.project-governance/agent-team/HANDOFF.md:129`

- What the verdict does not certify: the other 106 cards, nine reader records whose originals were
  outside the snapshot, and the post-verdict repaired state - it is not itself re-audited, and the
  verdict names the r4 snapshot. No commit; no performance or Causal #364 work. - `.project-governance/agent-team/HANDOFF.md:134`

### Running jobs - `.project-governance/agent-team/HANDOFF.md:138`

- None. The last routine passed the governance and dispatcher suites; validation itself exits 1
  with exactly its four pinned findings. - `.project-governance/agent-team/HANDOFF.md:139`

## Open work - `.project-governance/agent-team/HANDOFF.md:142`

- Nothing from Track 208's count list remains open. The claims that track left in place on purpose -
  `docs/06`'s `~1,635 RPS`/`~10ms`, the competition table, the 100,000-sockets claim, and the
  matrix's older per-target snapshot - stay as dated readings, not as current claims. - `.project-governance/agent-team/HANDOFF.md:143`

- The fuzz campaign's rate is a third of the pre-207 run (49 988/s vs 134 069/s on 2026-10-30)
  because the multipart branch scans each body three times. That is recorded, not scheduled: a
  faster design would need a measurement to justify it, and no sanitizer or coverage
  instrumentation exists yet, so memory-unsafety still needs an ASan run on a Linux host. - `.project-governance/agent-team/HANDOFF.md:146`

- The latest `doctor --probe` failed for both installed engines: Qoder refuses headless workers
  (`sdk_worker_removed`); opencode exits 1 (the preceding direct diagnostic reported
  `provider.free-limit`, HTTP 429). Do not dispatch until a fresh probe succeeds, and do not change
  credentials, subscriptions or engine settings to bypass the block. Desktop Team discovery also
  returned no configured teams. Deterministic routines need no model and remain usable. - `.project-governance/agent-team/HANDOFF.md:150`

- No worker has yet run against a model the provider retired: the fallback path is pinned by unit
  tests and injections only, so the first real retirement is the round that proves the phrasing
  match. - `.project-governance/agent-team/HANDOFF.md:155`

- The `agent-team/` folder is untracked; committing it needs the owner's explicit approval. - `.project-governance/agent-team/HANDOFF.md:158`

- No refusal path is known to write and then close without a drain any more (Track 204), and no
  close path is known to wait on a peer without a deadline (Track 205). What the admission drain's
  shed-grace bound buys is argued from the uncapped task class, not measured, and no test samples
  how long a refused admission task lives. - `.project-governance/agent-team/HANDOFF.md:159`

- The TLS shutdown bound's cost is not measured: a peer that stops reading now costs at most
  `write_timeout` before the connection is dropped. Track 206 pins that release end to end over TLS,
  but how often a real deployment spends the interval is still unsampled, and the fraction of the
  budget a release consumes is not observable from the client. - `.project-governance/agent-team/HANDOFF.md:163`

### Next command - `.project-governance/agent-team/HANDOFF.md:168`

- Collect the two internal reviews when completion is reported; verify their findings against the
  saved inputs before accepting or rejecting the repair. Preserve the snapshot and reader outputs. - `.project-governance/agent-team/HANDOFF.md:169`

- When local model access recovers, run
  `python -B .project-governance/agent-team/agent_dispatch.py doctor --probe` before dispatcher jobs. - `.project-governance/agent-team/HANDOFF.md:171`

- `python -B .project-governance/tools/digest_corpus.py check`
  # exit 0 only while the digests still describe the tree; rebuild after any source edit - `.project-governance/agent-team/HANDOFF.md:173`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Team handoff | 1 | 2 |
| Now | 6 | 115 |
| Track 213 - repaired and audited to "no critical decision lost" (2026-11-18) | 123 | 13 |
| Running jobs | 138 | 2 |
| Open work | 142 | 24 |
| Next command | 168 | 6 |

per-file cap: 577 quoted decision lines

