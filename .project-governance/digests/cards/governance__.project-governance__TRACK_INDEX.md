# Track index

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/TRACK_INDEX.md`
- role: governance / kind: markdown / status: live
- size: 62.7 KiB, 194 line(s), sha256 `3cc674c8e394`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- Added 2026-10-27. Start here instead of reading `WORKING_CONTEXT.md` end to end: that file is more than 4,300 lines and its headings stop at `## Last Update`, after which it is one append-only section. The index below names, for every track, the file and section that actually records it. - `.project-governance/TRACK_INDEX.md:3`

## Headings

- # Track index
- ## Current state, in reading order
- ## Where each track is recorded
- ## Rule from 2026-10-27

## Key lines (verbatim)

- [decision] Pointer rule (track 95): a growing file is pointed at by quoting its heading, never by a line number. `test_track_index.py` reads this table against the three files and fails on a quoted heading that is absent or ambiguous, on an unindexed `## Track`, and on a line-number pointer. `WORKING_CONTEXT.md` is frozen, so its rows keep numeric ranges — and both ends of each range are checked against the heading the row says sits there. The consequence, learned the hard way in track 107: an edit to `WORKING_CONTEXT.md` must not change its line count — one pointer sentence that wrapped from one line to two moved `## Active Track 10` off line 268 and failed `gates.sh`. - `.project-governance/TRACK_INDEX.md:27`

## Decision coverage (verbatim)

### Track index - `.project-governance/TRACK_INDEX.md:1`

Added 2026-10-27. Start here instead of reading `WORKING_CONTEXT.md` end to end: that file is more
than 4,300 lines and its headings stop at `## Last Update`, after which it is one append-only
section. The index below names, for every track, the file and section that actually records it. - `.project-governance/TRACK_INDEX.md:3`

### Current state, in reading order - `.project-governance/TRACK_INDEX.md:7`

0. `bash gates.sh` — one command runs all eight gates and exits with the truth; run it before
   believing anything below. The gate logs it writes are the only figures this index trusts. - `.project-governance/TRACK_INDEX.md:9`

1. `problems.json` — the open set, each item carrying the evidence that keeps it open. As of
   2026-11-06 (track 144) it holds PROB-0004 (the owner-paused comparison sweep) and PROB-0012 (no
   Linux/macOS run); PROB-0005 and PROB-0011 were closed by the 0.2 release, and PROB-0009's
   residual was closed by track 83. Read the file, not this sentence, when the sets disagree. - `.project-governance/TRACK_INDEX.md:11`

2. `notes/2026-10-26-remediation-roadmap.md` — the sequenced plan and the gate table (§0). - `.project-governance/TRACK_INDEX.md:15`

3. `notes/2026-10-21-improvement-register.md` — the per-track record (`## Track N`) and the
   concern register (A–G). - `.project-governance/TRACK_INDEX.md:16`

4. `WORKING_CONTEXT.md` — the historical log. The early headings run to `## Active Track 15`;
   `## Last Update` is the last heading, and everything after it is one append-only section. - `.project-governance/TRACK_INDEX.md:18`

A stage is finished when it has all four: the ladder run recorded in that section, one
`## Track N` section in the register, one row in the table below, and — if it closed a problem —
`done PROB-XXXX`. A stage that skips one of the four is not a stage; it is a note. - `.project-governance/TRACK_INDEX.md:21`

### Where each track is recorded - `.project-governance/TRACK_INDEX.md:25`

Pointer rule (track 95): a growing file is pointed at by quoting its heading, never by a line
number. `test_track_index.py` reads this table against the three files and fails on a quoted
heading that is absent or ambiguous, on an unindexed `## Track`, and on a line-number pointer.
`WORKING_CONTEXT.md` is frozen, so its rows keep numeric ranges — and both ends of each range are
checked against the heading the row says sits there. The consequence, learned the hard way in
track 107: an edit to `WORKING_CONTEXT.md` must not change its line count — one pointer sentence
that wrapped from one line to two moved `## Active Track 10` off line 268 and failed `gates.sh`. - `.project-governance/TRACK_INDEX.md:27`

| Tracks | Where | How to find it | - `.project-governance/TRACK_INDEX.md:35`

|---|---|---| - `.project-governance/TRACK_INDEX.md:36`

| 1–10 | `WORKING_CONTEXT.md` headings | lines 6–268 (`## Active Track` … `## Active Track 10`) | - `.project-governance/TRACK_INDEX.md:37`

| 11–15 | `WORKING_CONTEXT.md` headings | lines 332–553 (`## Track 11` … `## Active Track 15`) | - `.project-governance/TRACK_INDEX.md:38`

| 16–68 | `WORKING_CONTEXT.md`, `## Last Update` | one dated paragraph per track; `grep -n "(track N)" WORKING_CONTEXT.md` | - `.project-governance/TRACK_INDEX.md:39`

| 69 | register heading | `## Track 69` | - `.project-governance/TRACK_INDEX.md:40`

| 70 | register heading | `## Track 70` | - `.project-governance/TRACK_INDEX.md:41`

| 71 | register heading | `## Track 71` | - `.project-governance/TRACK_INDEX.md:42`

| 72 | register heading | `## Track 72` | - `.project-governance/TRACK_INDEX.md:43`

| 73 | register headings | `## Track 73, slice 1`, `## Track 73, slice 2`, `## Track 73, slice 3` | - `.project-governance/TRACK_INDEX.md:44`

| 74–75 | roadmap §3–§4 plus the dated paragraphs in `WORKING_CONTEXT.md` | no register heading of their own | - `.project-governance/TRACK_INDEX.md:45`

| 76–78 | not executed | roadmap §5–§7 | - `.project-governance/TRACK_INDEX.md:46`

| 79 | register heading | `## Track 79`; roadmap §12 mirrors it | - `.project-governance/TRACK_INDEX.md:47`

| 80 | register heading | `## Track 80`; roadmap §11 mirrors it | - `.project-governance/TRACK_INDEX.md:48`

| 81 | register heading | `## Track 81`; roadmap §10 mirrors it | - `.project-governance/TRACK_INDEX.md:49`

| 82 | register heading | `## Track 82`; roadmap §13 mirrors it | - `.project-governance/TRACK_INDEX.md:50`

| 83 | register heading | `## Track 83`; roadmap §14 mirrors it | - `.project-governance/TRACK_INDEX.md:51`

| 84 | register heading | `## Track 84`; roadmap §15 mirrors it | - `.project-governance/TRACK_INDEX.md:52`

| 85 | register heading | `## Track 85`; roadmap §16 mirrors it | - `.project-governance/TRACK_INDEX.md:53`

| 86 | register heading | `## Track 86`; roadmap §17 mirrors it | - `.project-governance/TRACK_INDEX.md:54`

| 87 | register heading | `## Track 87`; roadmap §18 mirrors it | - `.project-governance/TRACK_INDEX.md:55`

| plan 88–109 | roadmap heading | `## 19.` — the open-problem inventory; each row becomes a register heading when executed | - `.project-governance/TRACK_INDEX.md:56`

| 88 | register heading | `## Track 88`; roadmap §19 D-01…D-06, D-14…D-17 | - `.project-governance/TRACK_INDEX.md:57`

| 89 | register heading | `## Track 89`; roadmap §19 D-07…D-10, D-18 | - `.project-governance/TRACK_INDEX.md:58`

| 90 | register heading | `## Track 90`; roadmap §19 D-11 | - `.project-governance/TRACK_INDEX.md:59`

| 91 | register heading | `## Track 91`; roadmap §19 F-01, F-02, D-19 | - `.project-governance/TRACK_INDEX.md:60`

| 92 | register heading | `## Track 92`; roadmap §19 D-12 | - `.project-governance/TRACK_INDEX.md:61`

| 93 | register heading | `## Track 93`; roadmap §19 D-13 | - `.project-governance/TRACK_INDEX.md:62`

| 94 | register heading | `## Track 94`; roadmap §19 F-03 | - `.project-governance/TRACK_INDEX.md:63`

| 95 | register heading | `## Track 95`; roadmap §19 F-04 | - `.project-governance/TRACK_INDEX.md:64`

| 96 | register heading | `## Track 96`; roadmap §19 F-05, F-06 | - `.project-governance/TRACK_INDEX.md:65`

| 97 | register heading | `## Track 97`; roadmap §19 F-07, F-08 | - `.project-governance/TRACK_INDEX.md:66`

| 98a | register heading | `## Track 98a`; roadmap §19 F-14 (row 98, F-12 still open as 98c) | - `.project-governance/TRACK_INDEX.md:67`

| 98b | register heading | `## Track 98b`; roadmap §19 F-13 (row 98, F-12 still open as 98c) | - `.project-governance/TRACK_INDEX.md:68`

| 98c | register heading | `## Track 98c`; roadmap §19 F-12 (row 98, closes the row) | - `.project-governance/TRACK_INDEX.md:69`

| 99 | register heading | `## Track 99`; roadmap §19 F-09, F-10 (row 99, closes the row) | - `.project-governance/TRACK_INDEX.md:70`

| 100 | register heading | `## Track 100 — a body`; roadmap §19 F-11 (row 100, closes the HTTP/1.1 half; the h2 half is 100b) | - `.project-governance/TRACK_INDEX.md:71`

| 100b | register heading | `## Track 100b`; roadmap §19 F-11 (row 100b, closes the HTTP/2 half and the F-11 row) | - `.project-governance/TRACK_INDEX.md:72`

| 101a | register heading | `## Track 101a`; roadmap §19 F-15 (row 101, closes the CRL half) | - `.project-governance/TRACK_INDEX.md:73`

| 101b | register heading | `## Track 101b`; roadmap §19 F-15 (row 101, closes the OCSP half and the F-15 row) | - `.project-governance/TRACK_INDEX.md:74`

| 102a | register heading | `## Track 102a`; roadmap §19 F-16 (row 102, closes the property-test half) | - `.project-governance/TRACK_INDEX.md:75`

| 102b | register heading | `## Track 102b`; roadmap §19 F-17 (row 102, closes the fuzz half and the row) | - `.project-governance/TRACK_INDEX.md:76`

| 103 | register heading | `## Track 103`; roadmap §19 F-18 (row 103, closes the row) | - `.project-governance/TRACK_INDEX.md:77`

| 104 | register heading | `## Track 104`; register B22 (closed) | - `.project-governance/TRACK_INDEX.md:78`

| 105 | register heading | `## Track 105`; no register item and no roadmap F-item named this defect | - `.project-governance/TRACK_INDEX.md:79`

| 106 | register heading | `## Track 106`; closes what `## Track 105` named unverified — the four request-target forms over HTTP/2, the `:authority`-over-`Host` fold on the wire — and re-runs the F-17 fuzz figure over `classify_target` | - `.project-governance/TRACK_INDEX.md:80`

| 107 | register heading | `## Track 107`; roadmap §19 D-15's follow-through — closes the matrix *Nested routers / independent sub-apps* row | - `.project-governance/TRACK_INDEX.md:81`

| 108 | register heading | `## Track 108`; roadmap §19 — closes the *OpenAPI generation* row track 91 left partial (derive the document from `RadixRouter::route_listing`) | - `.project-governance/TRACK_INDEX.md:82`

| 109 | register heading | `## Track 109`; roadmap §19 row 109 (no F-item and no register B-item named this defect - the defect was that nothing could name it) | - `.project-governance/TRACK_INDEX.md:83`

| 110 | register heading | `## Track 110`; roadmap §19 row 110 — the request `content-length` promise over both frontends, the body rule that tracks 105 and 106 left unexamined | - `.project-governance/TRACK_INDEX.md:84`

| 111 | register heading | `## Track 111`; roadmap §19 row 111 — the AI-generated site, the two zero-dependent crates and the twelve unused dependency declarations removed from the tree | - `.project-governance/TRACK_INDEX.md:85`

| 112 | register heading | `## Track 112`; roadmap §19 row 112 — the measurement path the owner had to walk by hand: the shared arm-identity rules, the worker-count sweep, and the two documented commands that could not run as written | - `.project-governance/TRACK_INDEX.md:86`

| 113 | register heading | `## Track 113`; roadmap §19 row 113 — live documents that named a mechanism the tree does not have: static-file `sendfile`, SIMD instructions, io_uring/epoll and a `SO_REUSEPORT` run environment | - `.project-governance/TRACK_INDEX.md:87`

| 114 | register heading | `## Track 114`; roadmap §19.4 F-21 (new row), §19.7 row 114 - signed cookie values, the *Cookies* row's integrity half | - `.project-governance/TRACK_INDEX.md:88`

| 115 | register heading | `## Track 115`; roadmap §19.7 row 115 - the signed cookie read over the second frontend: five HTTP/2 wire tests for `RequestContext::signed_cookie`, on cleartext h2c and on TLS with ALPN `h2` | - `.project-governance/TRACK_INDEX.md:89`

| 116 | register heading | `## Track 116`; roadmap §19.7 row 116 - `Expect` honoured on both frontends, plus PROB-0034 (a paused buffered body earns no `408`) registered out of the track's own probe | - `.project-governance/TRACK_INDEX.md:90`

| 117 | register heading | `## Track 117`; roadmap §19.7 row 117 - the receive budget answers a buffered body that stops arriving: two clocks, one `408` helper, four wire tests, six mutants killed, PROB-0034 closed | - `.project-governance/TRACK_INDEX.md:91`

| 118 | register heading | `## Track 118`; roadmap §19.7 row 118 - the developer-facing diagnostic stopped describing a runtime `Io` as a bind failure: four arms corrected, twelve variants cross-checked against the wire contract, eleven mutants killed | - `.project-governance/TRACK_INDEX.md:92`

| 119 | register heading | `## Track 119`; roadmap §19.7 row 119 - every printed suite and citation count checked against the run that produced it: 31 number-free pins over the five live documents, a stale `app.rs` count corrected by the recount, 18 mutants caught, one SHOULD-FIX review applied, the ladder now eight gates | - `.project-governance/TRACK_INDEX.md:93`

| 120 | register heading | `## Track 120`; roadmap §19.7 row 120 - the completeness matrix's *Bounded response memory* cell contradicted its own evidence cell: row flipped to `VERIFIED_IMPLEMENTED`, every printed count re-derived (123 / 3 / 8 = 136), `count_check.py` extended to recount the matrix's own status rows and pin the summary in three documents (52 pins over six documents), 48 tests, 18 document mutants plus three code mutants killed, one SHOULD-FIX review applied | - `.project-governance/TRACK_INDEX.md:94`

| 121 | register heading | `## Track 121`; roadmap §19.7 row 121 - the crate count, the evidence corpus and the running-lines cross-check pinned to their sources: two new pin kinds, five pins (52 -> 57), 60 tests, fourteen mutants killed | - `.project-governance/TRACK_INDEX.md:95`

| 122 | register heading | `## Track 122`; roadmap §19.7 row 122 - the admission double lock and the Date-cache mutex removed, four A/B arms built for the owner, and `gates.sh` now refuses a concurrent run after a spliced log produced 22 false findings | - `.project-governance/TRACK_INDEX.md:96`

| 123 | register heading | `## Track 123`; roadmap §19.7 row 123 - content negotiation answers `406` when identity is refused, every CORS refusal carries `Vary`, and `serve.rs` keeps the preflight middleware's `Vary` on a rebuilt `403` | - `.project-governance/TRACK_INDEX.md:97`

| 124 | register heading | `## Track 124`; roadmap §19.7 row 124 - the stage ladder rebuilt on this tree: every rung re-priced (parser +0.00 after G15, header materialization +18.00 still the largest, route lookup +0.00), the scheduling rung matching the production mirror at +2.00 allocs / +64 B, a runner denominator that had inflated every production arm by 6.67 %, and a decision of no framework change because no stage was named | - `.project-governance/TRACK_INDEX.md:98`

| 125 | register heading | `## Track 125`; roadmap §19.7 row 125 - five HTTP/2 wire pins for track 123's CORS-refusal and identity answers, the approval side included, with six injected mutants | - `.project-governance/TRACK_INDEX.md:99`

| 126 | register heading | `## Track 126`; roadmap §19.7 row 126 - the plain `cookie()` accessor reads every `Cookie` field line instead of the first, two wire pins (HTTP/1.1 and h2c) red before the fix, three injected mutants, case sensitivity pinned on HTTP/1.1 only | - `.project-governance/TRACK_INDEX.md:100`

| 127 | register heading | `## Track 127`; roadmap §19.7 row 127 - the decoded query lookup applies the form rule to the key as well as the value, so a browser-encoded name (`first+name`) is found; a borrowing `form_decode_cow` added, one wire pin and one unit pin red before the fix, three injected mutants killed, and the `+`-before-percent order pinned with `%2B` | - `.project-governance/TRACK_INDEX.md:101`

| 128 | register heading | `## Track 128`; roadmap §19.7 row 128 - the static root already refused a junction that leaves it; a wire pin now proves it (out -> 404 empty body, the link's directory -> 404, a link that stays inside -> 200), with two injected mutants of the containment check killed and no production change | - `.project-governance/TRACK_INDEX.md:102`

| 129 | register heading | `## Track 129`; roadmap §19.7 row 129 - track 117's TLS `408` gap closed by one wire pin: two stopped shapes answered at the budget, `Connection: close` and a clean `close_notify`; four mutants, one of them TLS-only | - `.project-governance/TRACK_INDEX.md:103`

| 130 | register heading | `## Track 130`; roadmap §19.7 row 130 - adjacent multipart delimiter lines panicked the handler on a 10-byte body; the part end is clamped at the cursor so the empty part takes the existing header-block refusal, with a four-shape unit pin, a wire 400 pin, two mutants and a limited independent PASS review | - `.project-governance/TRACK_INDEX.md:104`

| 131 | register heading | `## Track 131`; roadmap §19.7 row 131 - a compressed body kept the identity representation's `ETag`, integrity digests and `Accept-Ranges`; one helper strips them on the transform path and the bodyless `406`, `Last-Modified` stays, three unit pins + one wire pin, five mutants killed, a limited independent PASS review and a repaired vacuous incompressible fixture | - `.project-governance/TRACK_INDEX.md:105`

| 132 | register heading | `## Track 132`; roadmap §19.7 row 132 - an empty JWT signing secret was accepted by `JwtValidator::new` and verified every token minted under the same empty key; the constructor now panics on emptiness (not length), `BearerAuth::new` inherits it, three unit pins, three mutants killed, a limited independent PASS review, and the six count documents plus three teaching docs re-derived | - `.project-governance/TRACK_INDEX.md:106`

| 133 | register heading | `## Track 133`; roadmap §19.7 row 133 - the `Json` extractor compared the `+json` suffix case-sensitively while comparing the exact type case-insensitively, so `application/vnd.api+JSON` was answered `415`; an allocation-free case-insensitive suffix check, two new pins, four widened rejection rows, seven mutants killed, a SHOULD-FIX review applied, and the six count documents re-derived | - `.project-governance/TRACK_INDEX.md:107`

| 134 | register heading | `## Track 134`; roadmap §19.7 row 134 - the h2 header-list cap truncated a configured budget above 2^32 (4 GiB became 0, so `h2` answered 431 to every request while HTTP/1 accepted the same heads); `header_list_cap` saturates at `u32::MAX`, two unit pins and two mutants, no independent review, and the six count documents re-derived | - `.project-governance/TRACK_INDEX.md:108`

| 135 | register heading | `## Track 135`; roadmap §19.7 row 135 - the h2 graceful-drain test slept instead of synchronizing with the server having received the request, so `GOAWAY`/`NO_ERROR` could fail it; it now waits for the handler to start, no production line changed, and the flake could not be reproduced on demand | - `.project-governance/TRACK_INDEX.md:109`

| 136 | register heading | `## Track 136`; roadmap §19.7 row 136 - the desync audit refused a repeated `Transfer-Encoding` and any coding that is not exactly one `chunked`, though the parser refuses both: the rule set aligned with `body_framing`, six unit pins (three red first), two more facade shapes, five killed mutants | - `.project-governance/TRACK_INDEX.md:110`

| 137 | register heading | `## Track 137`; roadmap §19.7 row 137 - a padded JWT signature segment verified as a second spelling of the same token; a canonical 43-character tag length is enforced before decoding, one unit pin + one facade assertion, three killed variants and two surviving-by-equivalence, and the six count documents plus the moved `jwt.rs` citation re-derived | - `.project-governance/TRACK_INDEX.md:111`

| 138 | register heading | `## Track 138`; roadmap §19.7 row 138 - the h2 mid-stream ceiling test expected every client write to succeed, though a server reset after the read fails legitimately refuses one; it now stops at the first refusal and requires more than 64 bytes enqueued, so the crossing precedes any reset | - `.project-governance/TRACK_INDEX.md:112`

| 139 | register heading | `## Track 139`; roadmap §19.7 row 139 - the CSRF gate ran above the host allow-list and the rate limiter although it is the only one of the three doing cryptographic work; host and rate rejections now fold into one `rejection` the CSRF block is skipped on, the 403 chained after them, the false step-3 comment corrected, one wire pin (csrf target 9 -> 10) whose combined mutant proves precedence, and the seven moved coordinates plus five pins re-derived | - `.project-governance/TRACK_INDEX.md:113`

| 140 | register heading | `## Track 140`; roadmap §19.7 row 140 - the CSP nonce was drawn in the request prologue, so every framework answer paid an OS-entropy draw and an entropy failure turned a 429/400/403/404 into a 500; the draw now happens only in `MatchResult::Found` behind a reachability predicate, framework answers carry the policy with the nonce expression removed, two existing tests extended (h1 404/429, h2 upgrade 400), two killed mutants, five coordinates and their pins re-derived, census unchanged | - `.project-governance/TRACK_INDEX.md:114`

| 141 | register heading | `## Track 141`; roadmap §19.7 row 141 - a default `static_dir` answered `404` for a directory holding `index.html` because the lookup sat inside the listing branch, and the tree root had no route unless listings were on; the index is served in either mode from the directory resolution, the prefix route now exists when the listing is on or the root ships an index at registration, one wire pin (http_e2e 101 -> 102) red first at `/assets/`, two mutants killed on distinct paths, 21 coordinates and their pins re-derived, census 942 passed / 0 failed / 1 ignored with integration 429 | - `.project-governance/TRACK_INDEX.md:115`

| 142 | register heading | `## Track 142`; roadmap §19.7 row 142 - the HTTP/1 head parser applied the buffered `max_body_bytes` ceiling to a declared `Content-Length` before routing, so a streaming route refused every declared upload over 2 MiB although the h2 frontend and the config both say `max_stream_body_bytes` governs it; the ceiling is now the caller's parameter, the streaming head passes none, and the route's pre-dispatch refusal remains; one unit + one wire pin red first, three killed mutants, nine coordinates re-derived, census 944 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:116`

| 143 | register heading | `## Track 143`; roadmap §19.7 row 143 - the 0.2 bounded breaking pass closed PROB-0011 (38 `AetherApp` builders now take `self` and return `Self`) and PROB-0005 (one private header store behind `header`, `header_values` and `headers`, the public map removed, both frontends built from it), bumped the workspace to 0.2.0 with all 16 members inheriting it, and added `docs/11_migration_0_1_to_0_2.md`; one `compile_fail,E0609` doctest plus a `no_run` example took the doc lane 19 -> 21 over 15 runs, the count gate learned cargo's merged `compile_fail` doctest binary, 35 citations and 27 pins moved, and the census is 946 passed / 0 failed / 1 ignored with integration 430 and doc 21 | - `.project-governance/TRACK_INDEX.md:117`

| 144 | register heading | `## Track 144`; roadmap §19.7 row 144 - the post-release audit found four live documents still teaching the 0.1 public header map, all four were corrected against `app.rs:394-428`, no code or test changed, the suite held at 946 passed / 0 failed / 1 ignored, and the name pass re-derived to 390 qualified / 1455 bare names | - `.project-governance/TRACK_INDEX.md:118`

| 145 | register heading | `## Track 145`; roadmap §19.7 row 145 - a live count was still written as today: the full documentation ended the `http2_e2e` history at 49 (a 2026-10-30 reading) while the target measures 86, and track 144's record stated a final 1453 where it derives 1455; both corrected, the remaining اليوم claim verified against `PathItem`, `cargo test -p aether-tests --test http2_e2e` = 86 passed, suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:119`

| 146 | register heading | `## Track 146`; roadmap §19.7 row 146 - the English today in `SCHEDULING_COMPARISON.md` still claimed 50 `test result:` lines / 474 tests for the current tree while dating that reading 2026-10-23; the sentence now dates 50 / 474 and 64 / 946, `cargo test -p aether-scheduler` = 57 passed, suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:120`

| 147 | register heading | `## Track 147`; roadmap §19.7 row 147 - the migration note described 0.1's public `headers` map as wire-cased although only HTTP/1 was (HTTP/2 lowercased, so `get("X-Id")` diverged) and never marked `headers()` as new; both fixed in the note and the readiness report, every other member's public-signature lines compared clean, the note's examples compile and its 0.1 statement form fails with E0382, suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:121`

| 148 | register heading | `## Track 148`; roadmap §19.7 row 148 - two live documents still taught the dead `aether-runtime` as the worker loop, `BASELINE_MEASUREMENTS.md` printed both 0 and 4 tests for it, and the register's D2c/D3/D6/D8 plus §19.1 described the pre-0.2 tree; documentation only, suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:122`

| 149 | register heading | `## Track 149`; roadmap §19.7 row 149 - a directory's `index.html` was served at the slashless URL too, so every relative reference in the page resolved beside the directory; the page is now answered at the slash form and the slashless form `301`s to it (a directory with no answer stays `404`), with three killed mutants and the suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:123`

| 150 | register heading | `## Track 150`; roadmap §19.7 row 150 - a directory's trailing-slash redirect rebuilt `Location` from the prefix and segments and dropped the request's query, so `/assets/guide?page=2` was sent to `/assets/guide/`; the query is now appended after the slash exactly as it arrived (an empty query publishes no `?`), three killed mutants and the suite unchanged at 946 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:124`

| 151 | register heading | `## Track 151`; roadmap §19.7 row 151 - the request path lowercased a `String` for every field-name key and grew the request id from an empty `String`, five allocations per benchmark request; the store now keys `Cow<'static, str>` interned against a 27-entry table and the id writes into a pre-sized buffer, measured 21.008 -> 16.008 allocs/req, and G16 was re-priced to zero allocations on idle keep-alive sockets and closed (see the register for the bytes and the mutant runs) | - `.project-governance/TRACK_INDEX.md:125`

| 152 | register heading | `## Track 152`; roadmap §19.7 row 152 - the plan still waited for a 0.2 release decision that shipped in track 143: register G14 read as open work, roadmap §5 listed PROB-0011/PROB-0005 as unshipped and closed on "Decision the owner owns: the release shape", §9 row 76 said "nothing until the release shape is chosen", and §19.5 listed all three as blocked; all five passages now say delivered, dated 2026-11-06 | - `.project-governance/TRACK_INDEX.md:126`

| 153 | register heading | `## Track 153`; roadmap §19.7 row 153 - every complete-body response stored a `Content-Length` both writers discard and recompute, one `String` per response with no reader (and a stale length if a stream was attached to a body-built response); the five body constructors now store none and `stream_with_length` keeps the stream declaration, measured 16.0080 -> 15.0072 allocs/req and 2119.87 -> 2117.87 B/req with Actix unchanged at 10.0375, four tests and four killed mutants (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:127`

| 154 | register heading | `## Track 154`; roadmap §19.7 row 154 - the two stored `Content-Length` producers track 153 named as follow-ups (the static `RangeDecision::Ignore` arm and the compression middleware's strip-then-rewrite) now store none, `FilePlan`'s stream declarations stay, three compression tests plus two static-file assertions pin it, three mutants killed, and the counted route unchanged at 15.0081 allocs/req because it traverses neither path (see the register) | - `.project-governance/TRACK_INDEX.md:128`

| 155 | register heading | `## Track 155`; roadmap §19.7 row 155 - the router's borrowed `MatchResult` forced a `String` copy of the request path on every request to end the borrow before `parts` moved into the dispatch, although only the access log reads the path after that point and it is off by default; `OwnedRoute::from_match` copies the captures into the map the arm already built, the path is borrowed otherwise, and `log_path_copy` gates the one post-move copy on `LoggerMiddleware::enabled`, measured 15.0072-15.0082 -> 14.0072-14.0082 allocs/req and 2117.87 -> 2107.88 B/req with Actix unchanged at 10.0375, one test and three killed mutants (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:129`

| 156 | register heading | `## Track 156`; roadmap §19.7 row 156 - the HTTP/1 buffered loop in `app.rs` cloned the request path into `RequestParts` while the WebSocket upgrade's `101` access-log line read the old `path_str`, the same copy track 155 removed one function away, though the line is off by default; the arm takes its copy through `log_path_copy(logger_clone.enabled, &path_str)` before the move, the `101` log site reads the gated copy, and `log_path_copy` is `pub(crate)` with one rule for both sites, measured 14.0081 -> 13.0072 allocs/req and 2107.88 -> 2097.88 B/req with Actix unchanged at 10.0375, one wire test and three killed mutants (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:130`

| 157 | register heading | `## Track 157`; roadmap §19.7 row 157 - `ServiceCore::dispatch` spawned a task per handler and kept its `JoinHandle` to abort, so every request paid one 640-byte task box and a scheduling hop for panic isolation, cancellation and a task-local scope the connection task already provides; the handler future is now pinned and polled inline under `catch_unwind` in the same `biased` select, a panic still answers 500, the deadline and peer departure still drop the future, a drain now cancels the handler with its connection (test re-pinned) and a blocking sync handler deterministically answers its late 200, measured 13.0081 -> 12.0081 allocs/req and 2097.88 -> 1457.88 B/req with Actix unchanged at 10.0375, two re-pinned tests and five killed mutants (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:131`

| 158 | register heading | `## Track 158`; roadmap §19.7 row 158 - the request header store was a `HashMap<HeaderName, SmallVec<[String; 2]>>`, so every request paid the map's table plus a `String` per field line and another per non-interned name; it is now one inline entry array over one reserved value buffer with `Range<u32>` lines and a borrowed `HeaderLines` view, the CSRF gate materialises its own `Vec<String>`, one spill test was added and four mutants killed, measured 12.008125 -> 8.008125 allocs/req and 1457.89875 -> 1171.54875 B/req with Actix at 10.0375 / 681.5475 in the same session (2.03 allocs/req below) (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:132`

| 159 | register heading | `## Track 159`; roadmap §19.7 row 159 - every sync route was erased into a boxed future that captured the whole `RequestContext`, one 792-byte block per request and the largest row in the histogram; the body is now kept as `HandlerEntry::Sync` when its chain is empty and called on the dispatch future's first poll (an eager call would sit outside the request scope, the panic guard and the deadline), two tests added and two mutants killed, measured 8.008125 -> 7.0118 allocs/req and 1171.54875 -> 380.51 B/req with Actix at 10.0375 / 681.5475 in the same session (3.03 allocs/req and 301.05 B/req below), census 962 passed / 0 failed / 1 ignored (see the register for the coordinates and the refused alternatives) | - `.project-governance/TRACK_INDEX.md:133`

| 160 | register heading | `## Track 160`; roadmap §19.7 row 160 - four live comments still taught the spawned handler task and `JoinError` that track 157 retired: the `panic = "unwind"` justification in `framework/Cargo.toml`, the cross-reference at `app.rs:3087`, and the doc comments of the panicking-handler test in `http2_e2e.rs` and the panicking-session test in `scheduling.rs`; each corrected against the code it names, the dated snapshot and the historical records left alone, twelve comment-only lines in four line-neutral files, no behaviour change and no new measurement, census re-measured unchanged at 962 passed / 0 failed / 1 ignored (see the register for the refused alternatives) | - `.project-governance/TRACK_INDEX.md:134`

| 161 | register heading | `## Track 161`; roadmap §19.7 row 161 - the matrix printed a derived delta (474 + 467 = 941) under a total that had moved to 962, and two live pointers named `WORKING_CONTEXT.md` for slices and tracks its frozen log stops holding; a new `delta_from` pin kind reads the baseline and the delta out of the sentence, both documents point at `TRACK_INDEX.md`, two tests and three injections, no Rust source touched | - `.project-governance/TRACK_INDEX.md:135`

| 162 | register heading | `## Track 162`; roadmap §19.7 row 162 - PROB-0035: Json accepted malformed strings ending +json; validate type/subtype tokens, widen two existing wire tests, three killed mutants and independent PASS review; no performance claim | - `.project-governance/TRACK_INDEX.md:136`

| 163 | register heading | `## Track 163`; roadmap §19.7 row 163 - Json media-type refusal and positive controls on real h2c and TLS/ALPN h2; old extractor fails independently on each transport, independent PASS, live census 963; no production or performance change | - `.project-governance/TRACK_INDEX.md:137`

| 164 | register heading | `## Track 164`; roadmap §19.7 row 164 - unsigned primitive/struct Path boundaries: 400 before handler, u32 maximum accepted; existing wire test widened, four killed wrong-variant runs, independent PASS; no production defect or performance claim | - `.project-governance/TRACK_INDEX.md:138`

| 165 | register heading | `## Track 165`; roadmap section 19.7 row 165 - PROB-0036 static HEAD ignores Range, preserves conditional 304 and selected variant metadata; real HTTP/1, h2c and TLS tests, five killed wrong variants, independent PASS; no performance claim | - `.project-governance/TRACK_INDEX.md:139`

| 166 | register heading | `## Track 166`; roadmap section 19.7 row 166 - maintenance cycle: release examples run live with real requests and adversarial socket probes, all refusals correct; Linux re-verified blocked (no WSL/Docker/cross-gcc, ring build fails), PROB-0012 stays open; no code change | - `.project-governance/TRACK_INDEX.md:140`

| 167 | register heading | `## Track 167`; roadmap section 19.7 row 167 - scheduling demo live (ping 200 beside active divisible job), my_cool_site cargo check green, fresh 120s fuzz seed 20261107: 6.19M executions, zero crashes; no code change | - `.project-governance/TRACK_INDEX.md:141`

| 168 | register heading | `## Track 168`; roadmap section 19.7 row 168 - live h2c prior-knowledge GET 200/pong and RFC6455 WebSocket handshake/text/binary/close on one real listener; scratch probe recipe recorded; no code change | - `.project-governance/TRACK_INDEX.md:142`

| 169 | register heading | `## Track 169`; roadmap section 19.7 row 169 - panic-site audit (network-facing sites guarded, none reachable), 20,000-request keep-alive soak zero mismatches, 200 aborted connections leave server live; no code change | - `.project-governance/TRACK_INDEX.md:143`

| 170 | register heading | `## Track 170`; roadmap section 19.7 row 170 - live static traversal matrix (dotdot, double-encoded, backslash, drive, UNC, NUL), NTFS junction refused, listing/index/precompressed correct, marker never leaked; no code change | - `.project-governance/TRACK_INDEX.md:144`

| 171 | register heading | `## Track 171`; roadmap section 19.7 row 171 - PROB-0004 closed: the published comparison tables predated the bounded admission walk, so the benchmark gained a 12-seed aggregate and a head-to-head W/T/L section, the document was rewritten current-first with the 2026-10-18/19 reading preserved verbatim, and the regime change was attributed by bisection (the unbounded tree reproduces the old rows exactly, `ADMISSION_SCAN_WINDOW = 32` at engine.rs:204 is the only difference); the 12-seed sweep shows p99 roughly doubling in every scenario and every policy while TAT mean moves -17..+3 ms, and AdaptiveTree's uniform lead over RoundRobin does not survive it, so the constant was left alone and the trade-off registered as PROB-0037 with CONFIRM/REFUTE criteria; two coordinates pinned in cite_check.py, census re-derived 116 citations / 80 spans / 17 live documents / 1457 bare names, suite unchanged 963 passed / 0 failed / 1 ignored | - `.project-governance/TRACK_INDEX.md:145`

| 172 | register heading | `## Track 172`; roadmap section 19.7 row 172 - PROB-0037's serve-path A/B built and mechanically verified: two-tree export with a one-file patch guard, distinct binary hashes, each arm reporting its own constant, a `/tail` load shape that fills the queue past the 32-job window, a regime gate in both directions plus a re-run bar of at most one rejected rep per arm, an `-Self` noise floor at the same shape, and an agent-run five-rep block on the re-derived defaults (queue 42-44 > 32, 1149-2057 halts vs 0, ten of ten reps delivered) whose latency delta stayed inside the same-binary floor; no constant changed and no serve-path number published; PROB-0037 stays open for the owner run and PROB-0038 records the unattributed deep-queue shortfall ; the simulator/serve-path divergence is explained from the code: only the simulator carries divisible jobs of sharply varying cost, so a job the rotating cursor skips waits behind hundreds of milliseconds of other work, while the serve path's indivisible uniform handlers and slot-blocked queue leave the window nothing to choose between (unfittable examinations outnumbered admissions about ten to one and both arms admitted identical totals), so the null scopes the criteria to a capable shape instead of refuting them | - `.project-governance/TRACK_INDEX.md:146`

| 173 | register heading | `## Track 173`; roadmap section 19.7 row 173 - the serve fixture's heavy cost class is now the request's own URL (`/tail?slow=1`, one in twenty at 30 ms) so both arms get the same schedule and only admission order varies; the generator takes a repeated `--url` list; the tool's cycle was one URL too long (1-in-21, 571 of 600 heavies) and is rebuilt to exactly `HeavyEvery` entries with an invariant check and a derived count tolerance, the occupancy bar is 0.6 after a 0.685 pilot lost one unbounded rep, and the `-Self` pairing rule is scoped to `-Self`; an agent-run floor (queue 52-59 > 32, 2067-7093 halts, 600 heavies) and a five-rep A/B (ten of ten delivered, patched arm reads `usize::MAX / 2` with 0 halts, p99 negative in 5/5 pairs) stay non-citable and inside/at the floor; no constant changed, PROB-0037 open for the owner | - `.project-governance/TRACK_INDEX.md:147`

| 174 | register heading | `## Track 174`; roadmap section 19.7 row 174 - the occupancy model omitted the request's own service time, so the PROB-0038 shape passed at 0.60 and holds 1.07; a stall-free run measured the term (20000 of 20000 at p50 328-401 us, queue depth 1, 0 halts), the tool adds 0.31 ms and refuses the shape at startup, and the certified heavy shape still models 0.51; one binary, four reps delivered three at 2993-3000/s (p50 307-317 us) and rejected one at 2483.5/s (p50 1501 us), ruling out client/server contention and leaving the per-release walk as an amplifier only; PROB-0038 stays open on its off-box test, no scheduler change, no throughput published | - `.project-governance/TRACK_INDEX.md:148`

| 175 | register heading | `## Track 175`; roadmap section 19.7 row 175 - the occupancy bar had no fixture holding it and no run recorded the model that admitted it; `admission_ab.ps1 -CheckShape` stops after the last shape guard (skipping the load-generator check only under the switch) and prints the modelled occupancy, every banner and `setup.txt` now record handler/mean-hold/occupancy/bar, and a 17-case fixture suite pins 0.29/0.51 accepted, 0.62/0.73/1.07 and eleven guard refusals, the bar line and the scoped bypass; gates.sh runs both fixture suites and reports the first failure; five pre-review injections killed, then an independent review's five defects fixed and killed by three more, each restored byte-exactly; no engine change, no constant moved, PROB-0038 still open | - `.project-governance/TRACK_INDEX.md:149`

| 176 | register heading | `## Track 176`; roadmap section 19.7 row 176 - the queue-wait expiry of `SchedulingLayer::admit` was the one advertised exit no test drove; `an_expired_queue_wait_cancels_the_job_and_frees_its_place` pins `TimedOut` after the configured 150 ms, the released queue place, one cancellation and reusable capacity; two injections (no cancel, 5 s deadline) kill it; live census 964 / 433 / 19 | - `.project-governance/TRACK_INDEX.md:150`

| 177 | register heading | `## Track 177`; roadmap section 19.7 row 177 - the shed path's classify wait ran on `read_timeout`, so a refused connection's uncapped task lived 5 s; `SHED_CLASSIFY_GRACE` (250 ms) bounds it at `app.rs:2549`, two `scheduling` wire tests pin the 503 answer and the silent close, four injections kill them; live census 966 / 435 / 21 | - `.project-governance/TRACK_INDEX.md:151`

| 178 | register heading | `## Track 178`; roadmap section 19.7 row 178 - the shed-grace test pinned only a one-second ceiling; a two-sided window (200 ms floor, 700 ms ceiling) now rejects a grace at the classifier's 100 ms bound or at 900 ms, proven by both injections; no production change | - `.project-governance/TRACK_INDEX.md:152`

| 179 | register heading | `## Track 179`; roadmap section 19.7 row 179 - the shed path was never driven against the classifier's own retry fallback; a lone `P` must still be answered `503` after that fallback (at least 80 ms measured), a 60 ms grace and a shed path that skips classification both kill it; live census 967 / 436 / 22 | - `.project-governance/TRACK_INDEX.md:153`

| 180 | register heading | `## Track 180`; roadmap section 19.7 row 180 - a panicking user `BodySource` costs its connection on HTTP/1 (the chunked body is left unterminated) and its stream on HTTP/2 (a reset, never `END_STREAM`), while the server keeps serving; four injections kill both pins; live census 969 / 438, with `streaming` at 12 and `http2_e2e` at 88 | - `.project-governance/TRACK_INDEX.md:154`

| 181 | register heading | `## Track 181`; roadmap section 19.7 row 181 - the h2 writer advertised a streamed response's declared `content-length` without enforcing it, while the HTTP/1 writer cut at the boundary; `write_stream` now slices the crossing chunk, stops at the promise, and resets a short source with `RST_STREAM(CANCEL)` instead of ending it with `END_STREAM`; two `http2_e2e` wire tests and three injections; live census 971 / 440, with `http2_e2e` at 90 | - `.project-governance/TRACK_INDEX.md:155`

| 182 | register heading | `## Track 182` - parallel automation for the agent team, no roadmap row (unplanned tooling): the dispatcher's liveness probe was `os.kill(pid, 0)` (a `TerminateProcess` on Windows, proved live), cleanup gated on `git status` (clean after a worker commits), stop had no pid-identity check, worktrees were seeded from HEAD and captured raw line endings, `collect` printed a diff without binary payloads, and status writes lost each other; each is fixed, twelve tests and five injections pin them, the worktree seed is a private-index normalized tree, and `report`/`routine` give the manager a table and an AI-free lane; live census unchanged 971 / 440, govtests 175 -> 187 | - `.project-governance/TRACK_INDEX.md:156`

| 183 | register heading | `## Track 183` - one neutral governance starter, no roadmap row (unplanned tooling): `init` now creates the whole tree for any repository including the agent team (dispatcher copy, neutral README, config and handoff, one ignore block, a map row), with `--no-agent-team` and `--team-source`; the dispatcher's hard-coded presets moved to each project's `dispatcher.json` (`steps`, `okExit`, `summary`, `{python}`), and `.aether-worktrees`/`aether-seed-` became `.governance-worktrees`/`governance-seed-`; 8 bootstrap tests and 3 dispatcher tests added, five injections, govtests 187 -> 198; live census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:158`

| 184 | register heading | `## Track 184` - the governance starter repairs an incomplete tree and asks for the folder when run with no command, no roadmap row (unplanned tooling): `init` writes only missing files and keeps every existing one (owner rules, ledger JSONs, the project's own tool and dispatcher copies), refusing only a ledger in a parent directory; no command prompts for the folder (Enter = cwd, quotes and `~` accepted, a missing path exits 2); 4 new bootstrap tests and 2 rewritten ledger tests, 7 injections, govtests 187 -> 202; live census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:159`

| 185 | register heading | `## Track 185` - the live governance prompt no longer refuses the repair its own tool performs: step 7 of `.project-governance/SYSTEM_PROMPT.md` now states create-or-complete and the parent-ledger refusal (PROB-0025) while keeping PROB-0026, matching the tool template and `init --help`; executed by an `opencode` worker in a worktree (job 20261111-184445-028f3f), patch applied as 3/3, worktree discarded after apply; no roadmap row (unplanned tooling), census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:160`

| 186 | register heading | `## Track 186` - the team is used in four commands and can clean up after itself: `start --prompt` picks the first installed engine and a worktree by default, `status` names the next step, `clean` is a dry-run sweep / `--apply` / one job / `--keep-record` / `--discard`; `worktree_changes` now sees untracked files (a new file could read as nothing to apply and be swept), `remove_worktree` forces only after the seed-content check; `doctor --probe` and the `sdk_worker_removed` diagnosis; HANDOFF and both READMEs are current-state only; dispatcher tests 15 -> 28, 14 mutants rejected, live opencode round on C:/tmp/t186-live, govtests 187 + 28 = 215; no roadmap row (tooling), census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:161`

| 187 | register heading | `## Track 187` - the engine seam is usable instead of implied: `dispatcher.json` `type`/`template` engines gain `{bin}`, expand `{prompt}` last, drop an empty part (including a whole `flag=`), refuse an empty template, are auto-selected by `choose_engine`/`suggested_engine` when installed, and `start --engine <name>` no longer rejects them; a Python library was refused because the bootstrap installs one copied file and a package would double the staleness, so the config is the extension point; dispatcher tests 28 -> 34, 11 mutants rejected, live fake-CLI round on C:/tmp/t187/live, govtests 187 + 34 = 221; no roadmap row (tooling), census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:162`

| 188 | register heading | `## Track 188` - the team condenses its own leftovers instead of accumulating them: `clean` writes one row per deleted job to `jobs/digest.md` (state, engine, exit, changed paths, worktree fate, the worker's first line) before deleting the folder and `--keep-record` keeps it, `routine` keeps the newest five logs per routine, and `clean` prints the bytes it frees; the only measured near-duplicate pair (two team instruction files) was merged into `agent-team/README.md` and deleted, while the append-only records were left alone on evidence; the live sweep condensed ten job folders (226.7 KB -> 1.9 KB), a scratch round caught a missing worktree reading as `none` (now `-`), dispatcher tests 34 -> 41, 7 mutants rejected, govtests 187 + 41 = 228; no roadmap row (tooling), census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:163`

| 189 | register heading | `## Track 189` - a consultation is an on-demand council, not a standing team: `consult start` opens one read-only worker per role through the existing `start_job` path (tagged with the consult and role), `show` captures the answers into `opinions/`, `synthesize` has the declared chair weigh at least two of them, the lead records the decision and `--start` launches its implementation, and `close` sweeps the advisory folders into the digest with the fate `consultant` while keeping the record (`clean` protects an open consultation); a live round caught that close swept before capturing and a later show overwrote kept files with `(no opinion: ?)`, now pinned by two tests and four mutations; dispatcher tests 41 -> 65, 15 mutants rejected, govtests 187 + 65 = 252; no roadmap row (tooling), census unchanged 971 / 440 | - `.project-governance/TRACK_INDEX.md:164`

| 190 | register heading | `## Track 190` - the team gets a real library and survives a retired model: `agent_team_lib` (stdlib-only `text.py` and `models.py`) is installed by `init` and restored by a repair, reversing track 187's refusal on the one-installer argument; `worker_main` and `doctor --probe` walk the configured candidates and move on only when the diagnostic blames the model, `modelAttempts` records each try, `set-model` edits the config atomically, and `consult prune` condenses closed consultations oldest-first into `consults/digest.md`; dispatcher tests 65 -> 77 plus 21 library tests, 13 injections (a digest-order mutant first survived a one-line fixture and was killed after the fixture closed three consults), govtests 187 + 98 = 285; no roadmap row (tooling), no Rust line moved | - `.project-governance/TRACK_INDEX.md:165`

| 191 | register heading | `## Track 191` - governance condenses its own records into wisdom instead of piling files: `summarize` builds a derived `WISDOM.md` (ledger counts, open IDs, newest tracks, rules quoted from the governing documents, two sentences per newest register section, three per other note, a Sources table) under a hard `--max-kb` budget that drops whole trailing sections, and `status` reports it not built / stale / current; `consolidate` folds a near-duplicate note (>= 0.55) into the larger one under a dated `Merged from` section, writes one `notes/MERGES.md` audit line, and names any chronology above the cap without touching it; 10 new bootstrap tests (187 -> 197) and six injections, two fixtures corrected first (the budget never fired on deduplicated filler; the chronology notice printed only when no pair matched); census 971 / 0 / 1, cite 123/17/86/0, evidence 36/0, counts 6/0, govtests 197 + 98 = 295, harness 17/17, validate exit 1 with four findings; no roadmap row (tooling) | - `.project-governance/TRACK_INDEX.md:166`

| 192 | register heading | `## Track 192` - governance reports its own size and the starter teaches the retention loop: `status` ends with a `[SIZE]` census (note count and bytes, the WISDOM page's size or not built, then job folders, consult folders and nested routine logs with the bytes their folders hold; a loose file is bytes, not a job, and no team line appears without a team), `_size_label` prints whole KiB below a MiB, the SYSTEM_PROMPT and init template name the line, and the starter README gains a Keep the record small section (`summarize --max-kb/--dry-run`, `consolidate --threshold/--apply/--max-file-kb`, the `notes/MERGES.md` audit, chronologies left alone) with its five tool copies re-synced hash-identical; three SizeTests (tools 197 -> 200, test_wisdom 13) and four injections killed; live scratch init/consolidate/summarize/status from the starter copy; census 971 / 0 / 1, cite 123/17/86/0, evidence 36/0, counts 6/0, govtests 200 + 98 = 298, harness 17/17, validate exit 1 with four findings; no roadmap row (tooling) | - `.project-governance/TRACK_INDEX.md:167`

| 193 | register heading | `## Track 193` - the installable management layer is complete and project-neutral: `install_agent_team` now copies `tests/*.py` missing-only, so a project can verify the team it runs; the shipped suite stops naming this repository's presets (the routine test checks the shape of whatever the project declared) and the repo pin moves to the repository-only `tools/tests/test_team_config.py` a live round caught the pin after a first too-narrow smoke test ran one file; `remove_tree` is guarded to NT; the installed team README and the starter README state that the folder is the management layer of whatever repository contains it and map each record to its condensed form; seven starter copies re-synced hash-identical; tools 200 -> 203, dispatcher 98, four injections killed, live scratch installed suite 98 OK; census 971 / 0 / 1, cite 123/17/86/0, evidence 36/0, counts 6/0, govtests 203 + 98 = 301, harness 17/17, validate exit 1 with four findings; no roadmap row (tooling) | - `.project-governance/TRACK_INDEX.md:168`

| 194 | register heading | `## Track 194` - the routine-elimination policy ships in the prompt every project installs: the starter holds no prompt of its own, so the policy went into the `init` template in `project_governance_bootstrap.py` and nowhere else; it states the principle, the three classes (programmable, needs judgement, hybrid) and the cost gate (automate only repeated work whose measured saving beats its upkeep, never for a one-off), reuses the existing `routines` seam, and keeps automation below approval, review and gates; two tests pin the section and that the installed sentence is the bootstrap's own, re-init keeps it byte-identical; tools 203 -> 205, dispatcher 98, three injections killed, live scratch init from the starter installs it once and the installed team suite is 98 OK; census 971 / 0 / 1, cite 123/17/86/0, evidence 36/0, counts 6/0, govtests 205 + 98 = 303, harness 17/17, validate exit 1 with four findings; no roadmap row (tooling) | - `.project-governance/TRACK_INDEX.md:169`

| 195 | register heading | `## Track 195` - PROB-0039: atomic same-directory list/log replacement; completion_intent saves the full item before removal, done_and_deleted retains its current title; 13 persistence tests, eight synchronized process kills, independent PASS and five rejected negative controls; Downloads Starter and installed copy hash-identical, fresh-project lifecycle plus 98 team/13 persistence tests pass; single writer and per-file atomicity only, no power-loss or automatic-recovery claim; govtests 218 + 98 = 316; Rust 971/0/1, cite 123/17/86/0, evidence 36/0, counts 6/0, harness 28/28 + 17/17, validate exit 1 with four findings | - `.project-governance/TRACK_INDEX.md:170`

| 196 | register heading | `## Track 196` - PROB-0040: restore the deleted Downloads Starter README and two team tests; five existing Python files left unchanged, all seven shipped files match sources; README recovered from the prior transcript; fresh install, Unicode ledger lifecycle, missing-only repair and 98 team + 13 persistence tests pass; independent PASS with 92 team + 13 persistence tests; restoration only, no code change | - `.project-governance/TRACK_INDEX.md:171`

| 197 | register heading | `## Track 197` - PROB-0041: a chunked stream that ended normally lost its last-chunk when the connection was closing, because the writer used connection reuse as a proxy for source completion; `source_completed` now decides the terminator and every incomplete exit leaves it false; two `streaming` tests became 8 + 6 wire shapes (handler-set close and the exactly-1024-empty-frame boundary included), six mutants killed, two independent SHOULD-FIX reviews; live census 971 / 0 / 1, no performance claim | - `.project-governance/TRACK_INDEX.md:172`

| 198 | register heading | `## Track 198` - the Track 197 chunked terminator is pinned through the TLS record layer: a streamed response whose handler sets `Connection: close` reaches a rustls client as the same chunked bytes the plaintext suite pins, `3\r\nabc\r\n0\r\n\r\n` with nothing after it, and the connection then ends; the pre-197 condition kills the pin, the buffered-`Answered::Close` discard asymmetry stays recorded unfixed on evidence, and the census moves to 972 / 441 with `tls_e2e` at 13; no performance claim | - `.project-governance/TRACK_INDEX.md:173`

| 199 | register heading | `## Track 199` - the buffered `Answered::Close` exit lost its response when the pipelined tail was still arriving after its FIN (os error 10053, red 3/3), so it now runs the refusal paths' bounded `discard_after_close` after the FIN; the deterministic test keeps the tail in flight across the answer and the mutant matrix reads no-drain RED 10053, zero-linger drop RED 10054, drain-only and zero-linger+FIN+drain GREEN, so the pin is the drain and not the half-close; a one-write first version had passed by winning a race and was replaced; census 973 / 442 with `http_e2e` at 104 and 1472 bare names; no performance claim | - `.project-governance/TRACK_INDEX.md:174`

| 200 | register heading | `## Track 200` - the owner asked that continuous agent-team use live in the system prompt: the `Parallel Work` section now opens "The team is the default execution path" with seven rules (doctor/status and a current HANDOFF, bounded jobs in worktrees at most three at a time with the lead applying and cleaning, a separate read-only review with one verdict, consult for contested decisions, routines for deterministic checks, a cost-gate escape said in the handoff, and worker output as evidence and never authority); the installed prompt carries the same rules with the dispatcher named and the template stays project-neutral; a govtests test pins the four rule sentences and the gate limit in the template and in `init`, and two mutants (a dropped job cap, and a verdict raised beside the ladder) each turn it red; the Downloads starter was resynced to the tested tool; govtests 219 + 98 = 317, census unchanged at 973 / 442 | - `.project-governance/TRACK_INDEX.md:175`

| 201 | register heading | `## Track 201` - the HEAD over a stream with no declared length is pinned on the wire: status 200 and HTTP/1.1, the GET's `Transfer-Encoding: chunked` with no `Content-Length`, no `Connection` field, no payload, no poll, and two follow-up GETs on the same socket (handler body `pong`, route body `hello world`); a pin, not a fix - the unchanged tree passed - proved by three mutants red at distinct assertions; an independent opencode review returned PASS after Qoder's headless refusal was caught by `doctor --probe`; census 974 / 0 / 1 with `streaming` at 13; no performance claim | - `.project-governance/TRACK_INDEX.md:176`

| 202 | register heading | `## Track 202` - continuous team use is written into the text a project installs: the session opens with `doctor --probe`, then `status`, then `HANDOFF.md`; every stage is routed (routine / worker job / consult); the lead runs the check itself; and a worker's exit code means its process ended, so its message is evidence and never authority; `TEAM_RULES` pins the new sentences; starter tests 98 OK, govtests 219 OK, `init` on this repository repaired without overwriting a file; no framework census change | - `.project-governance/TRACK_INDEX.md:177`

| 203 | register heading | `## Track 203` - the post-response drain was bounded only by `read_timeout`, so a peer that went silent after its answer pinned a task and its 8 KiB buffer for 5 s after the connection was counted complete; each pass now waits a one-second quiet window (RFC 6298's initial RTO) under the same total, the 413 refusal shares that drain instead of its own loop, and two wire probes bracket the value (red 3/3 before the fix; `no_quiet`, `tiny_grace` and `no_drain` each red at a different test) | - `.project-governance/TRACK_INDEX.md:178`

| 204 | register heading | `## Track 204` - four refusal paths wrote an answer and then closed over bytes the client had already sent, so on Windows the answer was reset away (`os error 10053`): the shed `503`, the WebSocket memory re-price `503`, the parse-error `400`/`413`/`417`/`431` and the `408` now write, FIN, then run the bounded `discard_after_close`, which takes its budget as an argument and reads through a generic transport (the admission path keeps the shed grace); four wire probes red 3/3 on the unchanged tree and green after, each drain proved load-bearing by removing only its own (3/3 red); census 980 / 0 / 1 with `http_e2e` at 108 and `scheduling` at 24; no performance claim | - `.project-governance/TRACK_INDEX.md:179`

| 205 | register heading | `## Track 205` - the last unbounded close path measured and bounded: a TLS shutdown is a `close_notify` write, so a peer with a 4 KiB receive window that stopped reading took 128 KiB and then left `shutdown()` pending past 2 s (the plaintext arm is one syscall that cannot pend); `Stream::shutdown_within` bounds the TLS arm with `write_timeout`, all twelve established-transport close sites in `app.rs` call it, the WebSocket going-away FIN gets its own interval, and the shed admission FIN stays raw with the reason recorded; three transport tests and one WebSocket test, three mutants each killed; census 984 / 0 / 1 with unit 514 (transport 3 -> 6, websocket 35 -> 36); no performance claim | - `.project-governance/TRACK_INDEX.md:181`

| 206 | register heading | `## Track 206` - the 203-205 close contract probed on a live TLS listener and pinned: a completed response ends with a `close_notify` and a truncated one with a ragged EOF, a 4 KiB-window peer that stopped reading absorbed 128 KiB and was released 1.52 s into a 2 s budget while a second client was answered 200, and the same 32 MiB body that closed cleanly at a 30 s budget was cut at 13,434,880 bytes under 2 s; two `tls_e2e` tests (13 -> 15) and two helpers pin both shapes, three mutants killed (unbounded write, an inflated budget, an unconditional give-up in `shutdown_within`), and the undocumented public `max_response_time` now says what its budget covers per frontend; census 986 / 0 / 1 with integration 451; no production-code change and no performance claim | - `.project-governance/TRACK_INDEX.md:182`

| 207 | register heading | `## Track 207` - the multipart body parser joins the fuzz campaign: `exercise` now drives `MultipartForm::parse_with_boundary` and `parse` on the same bytes, with the boundary recovered from the body's own opening delimiter line, so a mutated form keeps reaching the part loop; the oracle asserts the part-list invariants and drives the track-130 multi-byte parameter on every input, four `aether-fuzz` tests (4 -> 8) make the branch outcome observable, and five seeds (12 -> 17) carry the adjacent-delimiter, escaped-filename, truncated and empty-name shapes; two mutants - the clamp removal and the empty-name guard - each kill a committed seed at replay; campaign 6 000 640 executions in 120.042 s (49 988/s, under half the 2026-10-30 rate because the body is scanned three times), 2 600 buckets, 0 crashes; census 990 / 0 / 1 with unit 518; no production-code change and no performance claim | - `.project-governance/TRACK_INDEX.md:183`

| 208 | register heading | `## Track 208` - nine documents lose 14 dead table-of-contents anchors and 19 mis-worded Arabic places: 12 of `FULL_FRAMEWORK_DOCUMENTATION_AR.md`'s 17 entries were dead because headings carry backticked names, its table was missing §16 and §19 and mislabelled §16 as the production blueprint, and the two specification TOCs pointed at section-8 slugs the headings do not have; all 19 targets now resolve under GitHub's slug rule; wording fixes only (`تعداد`, `ترويسَتين`, `تُفوِّض`, `بين 6 و25`, `القيمة true`, `تدفّق`, `تبعيّتَي`, `البايتات`, `الضغط (permessage-deflate)`, `الوسيط`, `المجموعة`, `البادئة`, `يُصرِّف`, `مُخزَّن`); worker job `20261113-203835-7a8d0b` reviewed hunk by hunk, its report's "13 of 17" corrected to 12; no code, no test, no number changed; census unchanged 990 / 0 / 1 with unit 518; three stale count claims found and left for the next track with their re-derived values (108/90, 26, 31/6/17/15) | - `.project-governance/TRACK_INDEX.md:184`

| 209 | register heading | `## Track 209` - five stale test counts in three live documents re-derived from the tree and re-pinned: `framework/README.md` 73 -> 108 raw-socket, 12 -> 15 TLS and 49 -> 90 HTTP/2 wire tests (same `grep -c '#\[\(tokio::\)\?test'`, date 2026-11-13); `DEPLOYMENT.md` and `FULL_FRAMEWORK_DOCUMENTATION_AR.md` 25 -> 26 TLS unit tests (15 revocation: six CRL, nine OCSP, plus the `Debug` pin named) with the 15 wire tests; the matrix's TLS row 25/12 -> 26/15; the matrix's per-file paragraph 96 -> 112 (`app.rs` 31, `tls.rs` 26, `http2.rs` 17, `extensions.rs` 17, `static_dir.rs` 8, `transport.rs` 6, `request_body.rs` 5, `serve.rs` 1, `auth.rs` 1) with the seventeen `http2.rs` tests regrouped 2 + 5 + 1 + 1 + 6 + 2; dropping two code spans from that grouping moved the name census 1480 -> 1478 bare (395 qualified unchanged) and the three current copies were re-pinned; Track 208's own "tls_e2e 11 / readme 15" note corrected to what the documents printed (12); no code, no test, no gate touched; census 990 / 0 / 1 with unit 518 | - `.project-governance/TRACK_INDEX.md:185`

| 210 | register heading | `## Track 210` - the certified comparison matrix runs on the delivered tree and its figures are deliberately kept out of every record: round 1 (`compare-arms-certified-2026-11-13`) was refused by `check_arms_run.ps1` because the 8-connection block carried two `NOT-DELIVERED` `aether_self` rows at 2908.2 and 2907.4 of 3000/s with the box at 6.4% and 3.1% CPU, so not CPU contention; the labelled whole-round rerun (`...-rerun`, same rate, same shapes, identical six binary fingerprints) certified 50 rows, 5/5 usable per arm x shape, 0/25 rejected per block, checker exit 0; the 8-connection shape's 2.67 ms slot against a 1 ms Windows timer is now a measured harness boundary; per the 2026-10-24 ruling and the 2026-11-05 principal directive no median, delta or candidate from either round enters the register or a live document, and the evidence stays session-local under `framework/target/`; no code, test, harness script or document changed | - `.project-governance/TRACK_INDEX.md:186`

| 211 | register heading | `## Track 211` - the certified round's medians enter the record, with the exemption's basis quoted: the owner ordered the measurement and then delegated its disposition, so the 2026-10-24 ruling is applied as a one-round exception, stated as such; 5 labels x 2 shapes x 5 reps at 3000/s, checker exit 0, 5/5 usable per block, 0 rejections, six fingerprints matched, aether/aether_self a median 11 s and 12 s apart; two deltas clear the identical-binary band with the same sign in both shapes - Actix's p50 421 vs 491 us at 8 connections and 427 vs 500 us at 64 (14-15% below, header asymmetry included by the owner's option (a)), and Axum's peak RSS 0.7 MB and 1.5 MB lower (10-16%); p99, cpu/req and Actix's RSS stay inside the band and are recorded as no reproducible direction, not as a tie; box not idle (HostCpu medians 36.2% and 31.6%); fixed mode ranks nothing about throughput; the attribution of the p50 gap via the declared normalized-header experiment is the next work, no optimization scheduled | - `.project-governance/TRACK_INDEX.md:187`

| 212 | register heading | `## Track 212` - every project text file becomes a quotation index rather than prose re-read per session: a derived digest layer (`digests/`) built by `.project-governance/tools/digest_corpus.py build` over a declared scope (eight in-repo roots, six external ones covering the consultation, profgen, the diagnostic trees and the fuzzer; the live `agent-team/jobs/` spool is excluded per root and the condensed `jobs/digest.md` is indexed instead), extractive only with a `path:line` coordinate on every line, 161 sources / 119 unique / 42 mirrors / 116 cards in 0.7 MiB for 4.8 MiB of indexed text, `check` green with 120 derived files re-hashed, 0 warnings, 0 stale; the policy is `notes/2026-11-16-summarization-policy.md` (four layers, eleven rules, an explicit refusal list), mirror collapse proved `C:/tmp/aether-diag`'s docs are byte-identical to their repository source, chronologies above 100 KiB contribute only their newest 8 sections with the source's own line numbers even past the read window, facts and gist come from that same window, data are counted not summarized, credential assignments are redacted before extraction everywhere including section quotes, an absent/new/changed external root is a warning while a missing in-repo root refuses `build` (exit 2) and a missing or changed in-repo source or a hand-edited/deleted derived file fails `check` (exit 1); an independent `opencode` review returned BLOCKED with ten findings, all true in the code and all adopted (head-window quoting, uncoordinated facts/gist, coordinate-less gist, unredacted sections and a narrow credential pattern, unverified artifacts, downgraded in-repo root, manifest-shape crash, truncated line counts, absolute-path exclusion, a phantom `source-missing` status); twenty tests pin the rules and the exit codes and nine injections on scratch copies killed 9/9 mutants; no Rust line or gate-scanned document changed, govtests tools 219 -> 239 + dispatcher 98 = 337; no roadmap row (tooling) | - `.project-governance/TRACK_INDEX.md:188`

| 213 | register heading | `## Track 213` - the digest layer is repaired against independent audit rounds until no critical decision is lost: C2 (snapshot 2026-11-17) adjudicated 169 preserved / 80 partial / 55 lost entries and 92 critical items in 44 remediation groups with 196/196 quotations exact, then C3 left one critical loss (roadmap `:33-34`, gate identities read red) with 4 altered claims, 31 wrong references (29 of them a three-line snapshot drift of the policy note) and 1 fabricated line; the repairs quote every list item, quote a short section whole, own headings to six levels, keep a long unmarked section's closing paragraph, refuse a wrapped numbered line as a list item, treat `…` as a placeholder, give every section that quotes anything a Coverage row and make a SECTIONS coordinate name the first line it quotes, with the cap measured over the ten sources at 577; the fresh r4 judge returned SHOULD-FIX with 0 critical-loss groups (217/217 reader entries preserved, 91 critical), 224 records exact, 0 wrong references among the 215 against supplied originals, 0 fabricated claims, and 3 alterations, all three repaired with a red-first test and a mutant: a credential label closing its own code span, a chronology gist labelled by its read window, and emphasis stripping that no longer rewrites `__pycache__`; digest tests 76, team library 22, mutants 7/7 then 3/3 restored; 106 other cards, nine out-of-snapshot records and the post-verdict repaired state are explicitly not certified; no Rust line changed; no commit | - `.project-governance/TRACK_INDEX.md:189`

### Rule from 2026-10-27 - `.project-governance/TRACK_INDEX.md:190`

A track is recorded **once**: a `## Track N` section in the improvement register. The roadmap row is
the plan, and the index above is the pointer. No new narrative is added to `WORKING_CONTEXT.md`; it
stays frozen as the historical log, which is why its line numbers are quoted above and not rewritten. - `.project-governance/TRACK_INDEX.md:192`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Track index | 1 | 3 |
| Current state, in reading order | 7 | 14 |
| Where each track is recorded | 25 | 160 |
| Rule from 2026-10-27 | 190 | 3 |

per-file cap: 577 quoted decision lines

