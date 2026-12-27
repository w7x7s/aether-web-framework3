# Hashes

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/review_causal_364_v33.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 20.0 KiB, 291 line(s), sha256 `e47dfdc14a47`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- Scope. I read `design_causal_364_v33.md` (1,608 lines, every section cited below), the record on trial `verification_causal_364_v33.md` (317 lines), the previous review `review_causal_364_v32.md` (114 lines), the superseded `design_causal_364_v32.md` and `verification_causal_364_v32.md`, all seven tools (`n_rule.py`, `n_select.py`, `icc_check.py`, `join_ledger.py`, `report_causal.py`, `run_causal.py`, `mutants_causal.py`), `_mutants_report.py`, and every file under `dryrun/`. I re-ran the six selftests, `run_causal.py --plan` and all three sample-size variants, `run_causal.py --check`, the mutation sweep, `report_causal.py` on the eleven shipped fixtures, and `join_ledger.py --dump`, all under Python 3.14.7 on this box on 2026-11-18. I built my own adversarial inputs under `C:\tmp\review-causal-v33\` using byte-identical copies of the four tools their selftests need (sha256 of each copy equals the record's row). Offline throughout: no build, no server, no loader, no network, no phase row; `run_causal.py` was executed only with `--selftest`, `--plan`, `--rows` and `--check`, never `--execute`. Nothing under `C:\tmp\profgen\causal` was created, modified or deleted except this file; I did not read or touch any repository under `C:\Users\hamza\Desktop`. One caveat stated plainly: the first selftest invocations ran without `PYTHONDONTWRITEBYTECODE`, so Python may have refreshed its own bytecode cache under `C:\tmp\profgen\causal\__pycache__\`. No source file, record, fixture or tool was modified - every artifact hash in this review equals its §1 row - and every later run, including all scratch work, used `PYTHONDONTWRITEBYTECODE=1`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:3`

## Headings

- ## Hashes
- ## Previous review: disposition of N1-N9
- ## New findings
- ### F1 - Major: G0 binds the superseded design, and no check can see it
- ### F2 - Minor: a resolved cell with no internal counterpart crashes the whole report
- ### F3 - Minor: K is pinned; the identity of the K units is not
- ### F4 - Minor: "every cell prints bar@18 / bar@6" is not implemented
- ### F5 - Minor: 6.2 claims the padding label on "every verdict", and the co-movement decision has no label
- ### F6 - Minor: `moved_fields` never reports a name deleted from the current identity
- ### F7 - Minor: the mutation sweep does not target `report_causal.py`
- ## Arithmetic
- ## Tools and selftests
- ## What this review does not establish

## Key lines (verbatim)

- [decision] Scope. I read `design_causal_364_v33.md` (1,608 lines, every section cited below), the record on trial `verification_causal_364_v33.md` (317 lines), the previous review `review_causal_364_v32.md` (114 lines), the superseded `design_causal_364_v32.md` and `verification_causal_364_v32.md`, all seven tools (`n_rule.py`, `n_select.py`, `icc_check.py`, `join_ledger.py`, `report_causal.py`, `run_causal.py`, `mutants_causal.py`), `_mutants_report.py`, and every file under `dryrun/`. I re-ran the six selftests, `run_causal.py --plan` and all three sample-size variants, `run_causal.py --check`, the mutation sweep, `report_causal.py` on the eleven shipped fixtures, and `join_ledger.py --dump`, all under Python 3.14.7 on this box on 2026-11-18. I built my own adversarial inputs under `C:\tmp\review-causal-v33\` using byte-identical copies of the four tools their selftests need (sha256 of each copy equals the record's row). Offline throughout: no build, no server, no loader, no network, no phase row; `run_causal.py` was executed only with `--selftest`, `--plan`, `--rows` and `--check`, never `--execute`. Nothing under `C:\tmp\profgen\causal` was created, modified or deleted except this file; I did not read or touch any repository under `C:\Users\hamza\Desktop`. One caveat stated plainly: the first selftest invocations ran without `PYTHONDONTWRITEBYTECODE`, so Python may have refreshed its own bytecode cache under `C:\tmp\profgen\causal\__pycache__\`. No source file, record, fixture or tool was modified - every artifact hash in this review equals its §1 row - and every later run, including all scratch work, used `PYTHONDONTWRITEBYTECODE=1`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:3`
- [decision] Consequences, each checked: `--check` exits 2 naming only the six missing binaries (v3.2 is present on disk, so the design artifact is never "missing"); no selftest names the design file (grep of `run_causal.py` finds `design` at `:183`, `:453`, `:458`, `:488`, `:1291` only); and a run and its resume would agree on the wrong hash because both are computed from `now`. A block frozen and executed under v3.3 would therefore record, as its G0 provenance, the hash of the document v3.3 supersedes. The one gate whose purpose is "this file" is bound to the wrong file, and it survived a full version bump because nothing reads the filename. Fix is one line plus a pin (`ARTIFACTS['design']` must end in the v3.3 name, or better, derive it from the header's own hash). - `C:/tmp/profgen/causal/review_causal_364_v33.md:101`
- [decision] A bad K is refused with a clean exit 3; a bad label produces a traceback and no report at all - not even the clean cells already formatted. 9.3:1222 and 10.2 expect the F2 term rows to print and the decision to be withheld, and here nothing prints. This is a unit-file inconsistency the freeze cannot rule out (the runner writes the labels), so the failure mode should be `refused: ...` exit 3, not a stack trace. - `C:/tmp/profgen/causal/review_causal_364_v33.md:127`
- [verdict] `fix/labswap_all.jsonl` - J3 and J4 labels swapped in all four sessions: exit 0, J3's numbers printed under `J4` and J4's under `J3`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:140`
- [verdict] `gate_g0` (`:165-171`) checks that every unit carries the same binary `sha`, which these do; the header line "G0 identity: PASS (one sha set over 48 units)" is true as worded but is not an assurance about unit identity. The design does not claim units are independently identified (10.1 names arms, generators, binaries and tools), so this is a limitation rather than a broken promise - but it means a duplicated or mislabelled unit file is indistinguishable from a clean one, and a duplicated unit narrows the bar exactly like padding, with no label. - `C:/tmp/profgen/causal/review_causal_364_v33.md:143`
- [decision] Same for every K = 18 cell (`bar_under`, `bar_over`, `come_notresolved`: all `-`) and every K = 6 internal cell. For a K = 18 cell the recomputed bar equals the printed one, so `-` is defensible as a display choice; for a K = 24 cell that is NOT RESOLVED or INVALID it is not, because that is exactly the cell whose relationship to the baseline bar the column exists to show. Either the sentence should be narrowed to "a resolved cell above the baseline K", or the column should always be filled. - `C:/tmp/profgen/causal/review_causal_364_v33.md:162`

## Decision coverage (verbatim)

### preamble - `C:/tmp/profgen/causal/review_causal_364_v33.md:1`

Verdict: SHOULD-FIX - `C:/tmp/profgen/causal/review_causal_364_v33.md:1`

Scope. I read `design_causal_364_v33.md` (1,608 lines, every section cited below), the record on trial
`verification_causal_364_v33.md` (317 lines), the previous review `review_causal_364_v32.md` (114
lines), the superseded `design_causal_364_v32.md` and `verification_causal_364_v32.md`, all seven
tools (`n_rule.py`, `n_select.py`, `icc_check.py`, `join_ledger.py`, `report_causal.py`,
`run_causal.py`, `mutants_causal.py`), `_mutants_report.py`, and every file under `dryrun/`. I
re-ran the six selftests, `run_causal.py --plan` and all three sample-size variants,
`run_causal.py --check`, the mutation sweep, `report_causal.py` on the eleven shipped fixtures, and
`join_ledger.py --dump`, all under Python 3.14.7 on this box on 2026-11-18. I built my own
adversarial inputs under `C:\tmp\review-causal-v33\` using byte-identical copies of the four tools
their selftests need (sha256 of each copy equals the record's row). Offline throughout: no build,
no server, no loader, no network, no phase row; `run_causal.py` was executed only with `--selftest`,
`--plan`, `--rows` and `--check`, never `--execute`. Nothing under `C:\tmp\profgen\causal` was
created, modified or deleted except this file; I did not read or touch any repository under
`C:\Users\hamza\Desktop`. One caveat stated plainly: the first selftest invocations ran without
`PYTHONDONTWRITEBYTECODE`, so Python may have refreshed its own bytecode cache under
`C:\tmp\profgen\causal\__pycache__\`. No source file, record, fixture or tool was modified - every
artifact hash in this review equals its §1 row - and every later run, including all scratch work,
used `PYTHONDONTWRITEBYTECODE=1`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:3`

### Hashes - `C:/tmp/profgen/causal/review_causal_364_v33.md:22`

The design header's chain (v3.2 1,569 / 108,773 / `7c6f95a5…`; v3.1 1,438 / 97,948 /
`1f177d4c…`; review v3.1 377 / 22,958 / `8af70f9a…`) reproduces, and verification:4-5's row for
`review_causal_364_v32.md` reproduces. One hash in the system does not match, and it is the one the
run would record: - `C:/tmp/profgen/causal/review_causal_364_v33.md:60`

### Previous review: disposition of N1-N9 - `C:/tmp/profgen/causal/review_causal_364_v33.md:69`

| id | class | disposition | evidence | - `C:/tmp/profgen/causal/review_causal_364_v33.md:71`

|---|---|---|---| - `C:/tmp/profgen/causal/review_causal_364_v33.md:72`

| N1 | critical | CLOSED | `report_causal.py:96-100` returns `NOT RESOLVED (cap)` before any label; `:205` and `:245` pass `BAR_G_CAP`; `:213-215` prints a note that agrees. My `bar_over.jsonl` (bar 120.1) prints `NOT RESOLVED (cap)` and `no decision`; my `bar_under.jsonl` (119.9) still resolves. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:73`

| N2 | major | PARTLY CLOSED | The old sentences are gone: 6.2:910-913 and 11.4:1363-1369 now state the padding path; verification §4 records the v3.2 claim as false. But the replacement sentence overclaims the label ("every verdict"), and the code labels only cell verdicts - F5. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:74`

| N3 | major | CLOSED | One rule in one place: `run_causal.py:262-278` (`pressure += 2` per pressure restart row), `:281-302`, `:92-95` (`EXPECTED_RESTART`), `:321-333` (refusal), `:419-427` (`block_time`). `--plan` prints 173 / 80 / 253 / 63.25 / 343.4 and design 12.1:1396-1412 states the same; my two off-by-one schedule mutants are refused by name. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:75`

| N4 | major | CLOSED | `comove_gate` (`:117-119`) admits only `RESOLVED*`; `:245-249` prints `no decision (10.2; F1 is %s)`. `units_invalid_g.jsonl` prints no decision (INVALID); my `come_notresolved.jsonl` prints no decision (NOT RESOLVED); design 9.3:1222 states the precondition. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:76`

| N5 | minor | CLOSED | Label condition includes the median clause (`report_causal.py:107-113`); `k24_median` reproduces `RESOLVED+ (padding-dependent)` with bar 2.5 and bar@18 2.9; 9.5:1257-1261 states both clauses. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:77`

| N6 | minor | CLOSED | `REGISTERED_K` and `registered_K` (`:122-127`); clean `:198-201`, internal `:224-227`; `units_badk_*` exit 3 before any verdict. K is pinned. That the *units* behind K are not verified is a separate defect (F3), not a survival of N6. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:78`

| N7 | minor | CLOSED | 12.1:1440-1442 names all four components; 205 = 203 + 2 session starts, and 203 + 44 + 6 = 253. My re-derivation agrees. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:79`

| N8 | minor | CLOSED | `moved_fields` (`:486-502`) reports a name absent from the frozen identity; selftest `:1300-1303` pins it; my rename repro returns `['tools/new_tool absent from the frozen identity']`. A *deletion* is still invisible - F6, a new defect. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:80`

| N9 | minor | CLOSED | 12.2:1514-1515 says "4 sheet-shape refusals plus the one accepted sheet"; `n_select.py`'s 18 = 13 decisions + 4 refusals + 1 acceptance. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:81`

### F1 - Major: G0 binds the superseded design, and no check can see it - `C:/tmp/profgen/causal/review_causal_364_v33.md:85`

`run_causal.py:183` sets the design artifact to
`os.path.join(TOOLS, 'design_causal_364_v32.md')`. `current_identity` (`:476-483`) hashes every
`ARTIFACTS` entry and `identity` (`:451-468`) writes that hash as `design_sha256`, the field G0
freezes and `moved_fields` (`:488-491`) later compares. Design 10.1:1276-1278 says the identity is
"sha256 of the three arms, the two generators, each binary, each tool, the build **and this file**",
and "this file" is v3.3 (header line 2). Repro, on a byte-identical copy: - `C:/tmp/profgen/causal/review_causal_364_v33.md:87`

Consequences, each checked: `--check` exits 2 naming only the six missing binaries (v3.2 is present
on disk, so the design artifact is never "missing"); no selftest names the design file (grep of
`run_causal.py` finds `design` at `:183`, `:453`, `:458`, `:488`, `:1291` only); and a run and its
resume would agree on the wrong hash because both are computed from `now`. A block frozen and
executed under v3.3 would therefore record, as its G0 provenance, the hash of the document v3.3
supersedes. The one gate whose purpose is "this file" is bound to the wrong file, and it survived a
full version bump because nothing reads the filename. Fix is one line plus a pin (`ARTIFACTS['design']`
must end in the v3.3 name, or better, derive it from the header's own hash). - `C:/tmp/profgen/causal/review_causal_364_v33.md:101`

### F2 - Minor: a resolved cell with no internal counterpart crashes the whole report - `C:/tmp/profgen/causal/review_causal_364_v33.md:110`

`report_causal.py:250-257` matches the co-movement cell to I2/I3 units by pair label; if a resolved
S2/S3 cell has no internal counterpart the series is empty, and `verdict([], [], ...)` calls
`bar([], [])` with `K=0`, so `t_ppf(..., -1)` reaches `n_rule.py:98` and divides by zero. Repro
(`fix/labswap.jsonl`: only the S2/S3 labels swapped, every cell still has K = 18 or 6): - `C:/tmp/profgen/causal/review_causal_364_v33.md:112`

A bad K is refused with a clean exit 3; a bad label produces a traceback and no report at all - not
even the clean cells already formatted. 9.3:1222 and 10.2 expect the F2 term rows to print and the
decision to be withheld, and here nothing prints. This is a unit-file inconsistency the freeze
cannot rule out (the runner writes the labels), so the failure mode should be `refused: ...` exit 3,
not a stack trace. - `C:/tmp/profgen/causal/review_causal_364_v33.md:127`

### F3 - Minor: K is pinned; the identity of the K units is not - `C:/tmp/profgen/causal/review_causal_364_v33.md:133`

- `fix/dup9.jsonl` - nine S2 J3 units duplicated to eighteen: `J3 p50 18 40.9 48.0 ... 4.7 - RESOLVED+`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:138`

- `fix/flat18.jsonl` - eighteen copies of one `g = 60`, `h = ±1`: `J3 p50 18 60.0 ... 0.6 - RESOLVED+`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:139`

- `fix/labswap_all.jsonl` - J3 and J4 labels swapped in all four sessions: exit 0, J3's numbers
  printed under `J4` and J4's under `J3`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:140`

`gate_g0` (`:165-171`) checks that every unit carries the same binary `sha`, which these do; the
header line "G0 identity: PASS (one sha set over 48 units)" is true as worded but is not an
assurance about unit identity. The design does not claim units are independently identified (10.1
names arms, generators, binaries and tools), so this is a limitation rather than a broken promise -
but it means a duplicated or mislabelled unit file is indistinguishable from a clean one, and a
duplicated unit narrows the bar exactly like padding, with no label. - `C:/tmp/profgen/causal/review_causal_364_v33.md:143`

### F4 - Minor: "every cell prints bar@18 / bar@6" is not implemented - `C:/tmp/profgen/causal/review_causal_364_v33.md:150`

9.5:1256-1257: "Every F1 cell prints, next to its verdict, the same bar recomputed at the
pre-registered K_u = 18"; 9.5:1265 says the same for every F2 cell and `bar@6`; the module docstring
(`report_causal.py:20-23`) repeats it. The code populates `bar_plan` only when the status starts with
`RESOLVED` **and** K exceeds the plan (`:107-109`); the print sites (`:211`, `:236`) otherwise emit
`-`. Live: in `fix/k24_notres.jsonl` the boundary cell that needs the baseline bar most prints none: - `C:/tmp/profgen/causal/review_causal_364_v33.md:152`

Same for every K = 18 cell (`bar_under`, `bar_over`, `come_notresolved`: all `-`) and every K = 6
internal cell. For a K = 18 cell the recomputed bar equals the printed one, so `-` is defensible as
a display choice; for a K = 24 cell that is NOT RESOLVED or INVALID it is not, because that is
exactly the cell whose relationship to the baseline bar the column exists to show. Either the
sentence should be narrowed to "a resolved cell above the baseline K", or the column should always
be filled. - `C:/tmp/profgen/causal/review_causal_364_v33.md:162`

### F5 - Minor: 6.2 claims the padding label on "every verdict", and the co-movement decision has no label - `C:/tmp/profgen/causal/review_causal_364_v33.md:169`

6.2:911-913: "That is the one path by which padding can turn a boundary cell into RESOLVED, and 9.5
labels **every verdict it decided** (`padding-dependent`)." The only label site is `verdict()`
(`report_causal.py:107-113`); the co-movement decision is printed from `comove()` at `:266-269`,
which has no status string to label. Live in `fix/k24_median.jsonl`: - `C:/tmp/profgen/causal/review_causal_364_v33.md:171`

The cell is labelled; the decision taken from that cell's padded `bar_g` is not, and `bar_mix` is
also built from the padded `bar_Q`. The decision is a verdict in the design's own vocabulary (9.3
calls it "one decision per intervention"), so the sentence is false as written. 9.5 itself is
narrower ("Every F1 cell ...", "every F2 cell ..."); it is 6.2's cross-reference that overreaches,
and this is the only part of N2 that did not close. - `C:/tmp/profgen/causal/review_causal_364_v33.md:184`

### F6 - Minor: `moved_fields` never reports a name deleted from the current identity - `C:/tmp/profgen/causal/review_causal_364_v33.md:190`

`run_causal.py:486-502` iterates `now[group].items()` only. A name present in the frozen identity and
absent from `now` is never visited, so a tool or program that disappears from `ARTIFACTS` is
invisible to G0. Repro with the real function and synthetic dicts: - `C:/tmp/profgen/causal/review_causal_364_v33.md:192`

A rename is caught (as the required fixture shows), a deletion is not. If a future edit drops an
entry from `ARTIFACTS` - the very change G0 exists to catch - the resume and after-state comparisons
both pass. Iterate the union of frozen and current names. - `C:/tmp/profgen/causal/review_causal_364_v33.md:202`

### F7 - Minor: the mutation sweep does not target `report_causal.py` - `C:/tmp/profgen/causal/review_causal_364_v33.md:206`

`mutants_causal.py:137-139` names three targets: `run_causal.py`, `n_rule.py`, `icc_check.py`. Every
behavioural change v3.3 asks the reader to trust - the cap verdict, the median clause, the K refusal,
the co-movement gate - lives in `report_causal.py`, which the 56 mutants never touch. The sweep is
reproduced faithfully (55 caught, 1 refused, 0 survived) and verification §6 correctly says a
selftest is a pin its author wrote; but the one tool the revision rewrote is the one tool the sweep
does not exercise. This is a coverage gap in the evidence the record offers, not a false statement. - `C:/tmp/profgen/causal/review_causal_364_v33.md:208`

### Arithmetic - `C:/tmp/profgen/causal/review_causal_364_v33.md:215`

The per-part column sums to 217 while the total uses 215.1; that is independent rounding of each
line up, and the total is computed from rows, not from the column. No delta in 12.1 fails to close.
The 43/63 history sentence at 12.1:1408 ("v2 priced 6 min for a line that was already 43 and is now
63") closes on 173 x 15 = 43.25 and 253 x 15 = 63.25. - `C:/tmp/profgen/causal/review_causal_364_v33.md:241`

### Tools and selftests - `C:/tmp/profgen/causal/review_causal_364_v33.md:246`

All six selftests reproduce with the claimed counts and exit 0: `n_rule` 56, `n_select` 18,
`icc_check` 10, `join_ledger` 25, `report_causal` 27, `run_causal` 67. `run_causal.py --plan`
reproduces §2.2 line for line (1,366 / 379 / 987 / 173 / 80 / 253 / 343.4). The three variants print
289 / 386.4, 289 / 363.7 and 325 / 406.8 as claimed. `--check` names the same six missing binaries
and exits 2. `join_ledger.py --dump` on the shipped dumps exits 0; on `dump_server_desync.txt` it
exits 3. `report_causal.py` reproduces §2.4-§2.6 verbatim, including `NOT RESOLVED (cap)`, the absent
co-movement decision, and both exit-3 K refusals. The mutation sweep reproduces 22/26/8 for 56
mutants, 55 caught, 1 refused before a check, none survived, and the two retargeted sites are where
§2.7 says they are. - `C:/tmp/profgen/causal/review_causal_364_v33.md:248`

My own fixtures (`C:\tmp\review-causal-v33\fix\`, tools byte-identical to the audited copies): - `C:/tmp/profgen/causal/review_causal_364_v33.md:258`

| fixture | built to test | observed | - `C:/tmp/profgen/causal/review_causal_364_v33.md:260`

|---|---|---| - `C:/tmp/profgen/causal/review_causal_364_v33.md:261`

| `bar_under.jsonl` / `bar_over.jsonl` | bar just under / over 120 us | 119.9 -> `RESOLVED+`; 120.1 -> `NOT RESOLVED (cap)` with the note agreeing; co-movement: `UNRESOLVED` vs `no decision`. Correct. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:262`

| `come_notresolved.jsonl` | co-movement when F1 is NOT RESOLVED, not INVALID | `-> no decision (10.2; F1 is NOT RESOLVED)`; J4's decision still printed. Correct. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:263`

| `dup9.jsonl` | K = 18, units repeated | accepted, `RESOLVED+` - F3 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:264`

| `flat18.jsonl` | K = 18, one value repeated 18 times | accepted, `RESOLVED+` at bar 0.6 - F3 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:265`

| `labswap_all.jsonl` | K = 18, labels swapped consistently | accepted, names swapped in the report - F3 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:266`

| `labswap.jsonl` | labels inconsistent across S/I sessions | `ZeroDivisionError`, exit 1 - F2 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:267`

| `k24_median.jsonl` | median clause of the padding label | `RESOLVED+ (padding-dependent)`, bar 2.5, bar@18 2.9; co-movement unlabelled - F5 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:268`

| `k24_notres.jsonl` | K = 24, NOT RESOLVED near the baseline | `at K=18` prints `-` - F4 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:269`

| `rc_off_drop.py` / `rc_off_extra.py` | schedule with the restart ledger off by one event | `--plan` refuses: `restart ledger (172, 80, 252) != (173, 80, 253)`, `block minutes 343.1 != 343.4`, plus the row line `469 restart False at S3 rep 0 pos 0`; the extra-restart variant refuses symmetrically. Correct. | - `C:/tmp/profgen/causal/review_causal_364_v33.md:270`

| imported `moved_fields` | tool renamed rather than added | rename reported as `tools/new_tool absent from the frozen identity`; a deletion returns `[]` - F6 | - `C:/tmp/profgen/causal/review_causal_364_v33.md:271`

`PYTHONDONTWRITEBYTECODE=1` was set for every run to avoid writing `__pycache__` beside the audited
tools; all scratch work used the copies. - `C:/tmp/profgen/causal/review_causal_364_v33.md:273`

### What this review does not establish - `C:/tmp/profgen/causal/review_causal_364_v33.md:276`

- It does not freeze, build or run anything, so it says nothing about Aether, Actix or any
  measurement; 5 h 43 remains an arithmetic projection at 9.45 s/row and 15 s/event. - `C:/tmp/profgen/causal/review_causal_364_v33.md:278`

- It does not prove the tools correct. It shows the selftests pass, that the shipped fixtures
  reproduce, and that specific adversarial files behave as reported; the 56-mutant sweep does not
  cover `report_causal.py` (F7), and the mutations I added were of the schedule, not of the
  analysis code. - `C:/tmp/profgen/causal/review_causal_364_v33.md:280`

- It does not test a real P4 sheet, a real two-dump pair, a real block or a resume; F1 is a reading
  of the artifact table plus a hash comparison, not an executed block, and F6 is a scratch import of
  the shipped function. - `C:/tmp/profgen/causal/review_causal_364_v33.md:284`

- It does not re-derive the frozen noise selection behind `icc_check`'s 216 entering rows, and it does
  not verify any coordinate under `C:\Users\hamza\Desktop`. - `C:/tmp/profgen/causal/review_causal_364_v33.md:287`

- Whether the padded-unit path can flip a co-movement decision in a real block is not measured here;
  F5 is about the label's absence on that line, not about a demonstrated flip. If any file above
  changes, the rows it supports are void and the affected section must be re-derived. - `C:/tmp/profgen/causal/review_causal_364_v33.md:289`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 19 |
| Hashes | 22 | 4 |
| Previous review: disposition of N1-N9 | 69 | 11 |
| New findings | 83 | 0 |
| F1 - Major: G0 binds the superseded design, and no check can see it | 85 | 14 |
| F2 - Minor: a resolved cell with no internal counterpart crashes the whole report | 110 | 9 |
| F3 - Minor: K is pinned; the identity of the K units is not | 133 | 10 |
| F4 - Minor: "every cell prints bar@18 / bar@6" is not implemented | 150 | 11 |
| F5 - Minor: 6.2 claims the padding label on "every verdict", and the co-movement decision has no label | 169 | 9 |
| F6 - Minor: `moved_fields` never reports a name deleted from the current identity | 190 | 6 |
| F7 - Minor: the mutation sweep does not target `report_causal.py` | 206 | 6 |
| Arithmetic | 215 | 4 |
| Tools and selftests | 246 | 24 |
| What this review does not establish | 276 | 14 |

per-file cap: 577 quoted decision lines

