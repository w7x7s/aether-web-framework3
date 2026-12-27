# Fourth review of the noise-control tools — record and disposition

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/review_2026-11-15_tools_prerun.md`
- role: external-profgen / kind: markdown / status: external
- size: 31.6 KiB, 445 line(s), sha256 `3ddaf135afb1`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Author: the agent that wrote the tools (not the reviewer). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:3`

## Headings

- # Fourth review of the noise-control tools — record and disposition
- ## 1. The review, verbatim
- ## 2. What I checked before changing anything
- ## 3. What changed
- ## 4. How the fixes were proven
- ## 5. What this does and does not establish
- ## 6. Disposition
- ## 7. Confirmation pass
- ## 8. Revision 3: what changed and the delta checks
- ### The second delta check

## Key lines (verbatim)

- [decision] VERDICT: SHOULD-FIX — no path to a false RESOLVED or a false causal claim was found, but four functional defects plus record overstatements can waste the single run or truncate retained evidence, so they should be fixed and re-frozen before the block is started; the three verifiers passed (`_verify_tables` all 8 cells, worst 0.823 of the last digit; `_verify_fixtures` 23/23; `_verify_manifest` 9/9), `--plan` printed 216 rows and created no `pair_noise` directory, and I did not run the block or edit any frozen file or the product tree. **1. Plan vs design §4 — FAIL (the built plan is exact; the only guard is not).** I recomputed `build_plan()` in memory and it reproduces §4 exactly: 216 rows, 36 reps, 6 rows/rep, 12/12/12 positions per label per shape and 24/24/24 over both, `first_in_rep` 12 each, c8 first/second 18/18, F/R 18/18, 12 rotation×shape cells ×3, within-shape predecessor 0 self / 12 other, and 35 cross-rep boundaries with pair counts 11/12/12 by previous label (`aether_self` never follows itself). The generator is `run_pair_noise.py:96-99`: `j = (rep - 1) % 12; order = ORDERS[j // 2]; shape_order = 'F' if j % 2 == 0 else 'R'`, with `ORDERS` at 59-66 the six permutations. But `validate_plan` (108-127) checks only row count, per-rep size, label multiset, and two same-`conns` blocks of three: lines 122-124 `expect = [rows[0]['conns']] * block + [rows[block]['conns']] * block; if [r['conns'] for r in rows] != expect or rows[0]['conns'] == rows[block]['conns']`. I mutated the plan in memory: it accepted (a) a reversed block order, (b) a rep-1 `aether`↔`actix` swap, (c) a rep-2 F↔R reversal, and (d) a rep-3 c8 label rotation; only a `conns` flip was rejected. The docstring at 109 claims it refuses "unless the plan is the 36 x 6 rotation of section 4" — it does not. The plan actually run is correct, so this is guard strength, not a wrong rotation. **2. Estimator vs §3 — PASS.** `report_noise.py:177-198` computes `bar = t * s_used / math.sqrt(n)` with `s_used = max(sd(deltas), sd(nulls))`, n=36, `t_crit(0.00625, 35) = 2.909696873389284`; the null gate is `invalid = abs(nbar) >= RULE['null_gate_fraction'] * bar` (187) and the verdict needs `abs(dbar) = bar`, `math.copysign(1.0, med) == math.copysign(1.0, dbar)` and `abs(med) >= 0.5 * bar` (190-191). `RULE` (38-47) has `family_tests: 8`, `alpha: 0.05`, `alpha_prime: 0.05/8`; the runner's `RULE` (68-77) compared equal in memory. `_verify_tables.py` reproduces §2 and §7 for all 8 cells, worst 0.823 of the last printed digit, with the t constant exact. **3. Gate ordering and honesty — PASS.** `report_noise.py:398` prints "G3 null gate ... runs before any effect is shown" and 416 prints "G4 effect ... the only place a cell gets a verdict"; the G3 loop is 386-412 and G4 is 424-434. INVALID cells are never called "no difference": 604-606 prints `Not "no difference".`, and 607-609 prints `unknown, not zero`. Section 3 (596-597) says "Nothing. No intervention was run in this block, so no difference here is causal." The G0 line `verdict : PASS` at 330 covers only the identity block (all identity refusals precede it at 242-283); caveat: the G1 table can crash before any gate (point 5/F2), so a bad retry row yields no verdict, not a false one. **4. Refusal chain — PASS.** `report_noise.py:242-297` refuses in order: no rows/identity/identity_after; frozen rule differs; block size not 36/216; `identity_unchanged is not True` or `moved`; `valid_rows != 216`; `reps_complete != 36`; report-generator hash moved; tree HEAD or `git diff -- framework` hash moved; each `frozen_files` entry re-hashed; each arm re-hashed; loadgen hash; runner-flag/G1 disagreement; `len(accepted) != 216`; `rows.jsonl` hash differs from `identity_after.rows_sha256`. `_verify_fixtures.py` passed 23/23, including every refusal branch, and a real `--plan` leaves no directory. Caveats: the per-row exe check is tautological (runner:314 stamps `arm_hashes[label]`; report:160 compares to the same dict), and the report never re-hashes `frozen['harness']` or `expect.txt` (F5 below). **5. Retry / resume / append-only — PASS with three defects.** `append_row` (442-446) appends one line then flushes and fsyncs; there is no rewrite path. In-session retry (521-536) is `used = len(state.get(rep, {}))`, `for attempt in range(used + 1, 3)`; two invalid attempts write `halt.json` and exit 3 (537-544). `load_state` (422-433) re-groups all attempts from disk; resume starts at the first rep without a valid attempt (495-496), refuses a moved identity (490-493) and a rep that already spent both attempts (502-504). Defects: state is updated only on a valid attempt (534), so on a fresh run `halt.json`'s `attempts` is `{}` (539) and `identity_after['raw_rows']` (555) undercounts the invalid rows already on disk; the resume-complete branch (497-501) prints and returns **without** writing `identity_after`, so a crash after the 216th append but before line 563 leaves the block permanently unreportable (report:246-248); pre-row failures in `wait_ready` (193-207) and the pre-row port check (246-247) raise SystemExit and abort with no halt record, and a later `--resume` restarts that rep at attempt 1 (the retry is not consumed). **6. Unit costs — PASS.** The round2 copies require `--out` (`switch_repeat.py:25`, `unitcost_run.py:89`), contain no hard-coded retained path, and write only the `--out` file; a no-argument run exits 2, and the retained `unitcost.json`/`switch_repeat.json` hashes were unchanged. The freeze §1 hashes for both copies, the exes, the arms, loadgen, expect and MANIFEST match the files. Caveat: freeze §2.6 says both copies carry "a `sys.path` insert that reuses the unedited `unitcost_run.drive_ctx`"; only `switch_repeat.py:19-20` does — `unitcost/round2/unitcost_run.py:65` defines its own `drive_ctx`. **7. Manifest branch — PASS except the flag form.** `noise_section` (146-207) refuses with exit 2 if `pair_noise/identity.json` or `identity_after.json` is missing, prints the section to stdout, and lists `pair_noise/*` as retained; `_verify_manifest.py` passed 9/9 with `ROOT` redirected and the retained `MANIFEST.txt` unchanged (`eaa7382b…`). But the dispatch (314-326) tests only the literal `"--round" in sys.argv`: `--round=noise` or `--rounds noise` falls to `default_section` (326), which opens `OUT = C:\tmp\profgen\MANIFEST.txt` (lines 4, 305) with mode `'w'` and truncates the retained manifest. I did not execute that form (it would edit the retained file); the path is from the code. Freeze §2.5's claim that "a typo cannot truncate `MANIFEST.txt`" is therefore false. **8. Freeze-record honesty — FAIL.** The §1 hashes verify (runner `beead9a2…`, report `4fb581e9…`, gen_manifest `bd7760e0…`, design `249c2c5f…`, arms, loadgen, expect, MANIFEST `eaa7382b…`), but the record overstates. §1 line 31 lists `unitcost/unitcost_run.py` (`9e06270c…`), which does not exist; the hashed file is `C:\tmp\profgen\unitcost_run.py` (same hash). §2.6 claims a `sys.path` insert for both round2 copies; only `switch_repeat` has one. §2.5 says `default_section` "does not touch the retained manifest" and that the dispatch makes a typo safe; the default `OUT` is `MANIFEST.txt` and `--round=noise` reaches it. §3.6 says "Any edit to a frozen file changes its sha256, and the report refuses"; the report re-hashes `frozen_files`, arms and loadgen (266-283) but not `harness` or `expect.txt`, and it prints `plan_sha256` (322) without re-deriving the plan. **9. Scope and isolation — PASS.** Writes are confined: `run_pair_noise.py` creates only `OUT` (479 `os.makedirs(OUT)`), then logs/rows/identity/halt/identity_after; `report_noise.py` writes nothing (prints and hashes only); `gen_manifest.py` writes only `OUT` (305) or prints. `--plan` returns at 475-478 before `makedirs`; `C:\tmp\profgen\pair_noise` did not exist before or after, and no `rows.jsonl`/`halt.json`/`identity*.json` was written. The three verifiers wrote only under `C:\tmp\profgen\_verify\`. No product-tree or git writes were made; HEAD and `git diff` were only read. **Extra checks.** - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:18`
- [decision] Degenerate sd / false RESOLVED: PASS. Zero sd gives `bar = 0`, so `abs(nbar) >= 0` is true and   the cell is INVALID, never RESOLVED; n=1 gives nan and NOT RESOLVED; I found no false RESOLVED   path. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:124`
- [decision] Identity snapshot timing: PASS for the block window. `now = current_identity(...)` at 483,   `identity.json` written at 511-514 before the loop; the after-snapshot at 547-548 compares via   `moved_fields` (404-419); the report refuses if `identity_unchanged` is not true or `moved` is   non-empty (259-260) and re-hashes frozen files, arms and loadgen (266-283). Gap: the window   between 483 and 511 is unguarded (tiny), and the report does not re-hash harness/expect. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:127`
- [decision] Crash between run and append: PASS for that specific window. The row is appended immediately   after `run_row` returns (531); a crash before it loses the row, leaves the attempt incomplete,   and a later `--resume` either completes attempt 2 or refuses because both attempts are spent   (502-504). Adjacent windows are worse: a crash after the last append before `identity_after` is   the F10 gap; a crash during `append_row` can leave a truncated JSON line that `load_state`   (426-431) and the report (286) do not catch. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:132`
- [verdict] 8-test family count: PASS. `CELL_METRICS` is 4 metrics × 2 shapes = 8 cells, `alpha_prime =   0.05/8 = 0.00625`, `t(0.996875, 35) = 2.909696873389284`; each cell uses n=36. **Required fixes (before the first run; re-freeze the edited files and update the record).** - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:138`
- [verdict] `report_noise.py:342-349`: make the G1 formatter None-safe for `failed` (index 8, `{8:>5}`),    because `run_pair_noise.py:323` writes `failed=None` whenever the loadgen exits before    printing its summary. The table prints every raw row, so a transient exit-2 that the retry    recovers leaves a completed block whose report dies with `TypeError` — after it has already    printed `verdict : PASS` at 330. Re-freeze the report hash. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:142`
- [verdict] Rename the G0 line `verdict : PASS` (330) to `G0 identity: PASS` and point at G4.   Accepted-anyway: the line is inside G0 and G4 is labeled "the only place a cell gets a verdict"   (416), but after the F2 crash it is the last "verdict" a reader sees. **Residual risks even under PASS.** - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:181`
- [number] No row has ever run. The live path — server start, `/health` readiness, LISTEN ownership,   psutil counters, the 15.625 ms CPU quantum — is exercised only by synthetic fixtures and the   retained 90 pair rows; a host-specific surprise can invalidate rows or the retry path on the   first night (freeze §3.1-3.3 says the same). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:186`
- [number] The post-run unit-cost measurement is the next dependency: the smoke price is 9.996-12.016 us at   61.5/67.8% host CPU versus 2.032-3.674 us retained; if the real switch price is near 12 us, G5   bounds scale roughly 3.3x and fewer mechanisms are excluded, and fault pricing is UNPRICED   until measured around the block. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:202`
- [verdict] **The G0 line no longer says `verdict`** (`report_noise.py:343`): it reads `G0 identity gate : PASS (cell verdicts are issued only in G4)`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:254`

## Decision coverage (verbatim)

### Fourth review of the noise-control tools — record and disposition - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:1`

Date: 2026-11-15. Author: the agent that wrote the tools (not the reviewer). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:3`

Object reviewed: revision 1 of the frozen artifacts — `run_pair_noise.py` `beead9a2…`,
`report_noise.py` `4fb581e9…`, `gen_manifest.py` `bd7760e0…`, and the revision-1 freeze record.
Reviewer: a fresh-context, read-only subagent with no access to my reasoning and no write
permission. It did not start the block, did not edit a frozen file, and did not touch the product
tree. Verdict: **SHOULD-FIX** — no path to a false RESOLVED or a false causal claim, but four
functional defects plus record overstatements worth fixing before the single run. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:5`

That verdict is what stopped the block. This record does three things: it quotes the review in
full, it records what I verified before changing anything, and it records what changed and how the
change was proven. It is not a verdict on the fixes; the confirmation pass (section 9) is. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:12`

### 1. The review, verbatim - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:16`

> VERDICT: SHOULD-FIX — no path to a false RESOLVED or a false causal claim was found, but four
> functional defects plus record overstatements can waste the single run or truncate retained
> evidence, so they should be fixed and re-frozen before the block is started; the three verifiers
> passed (`_verify_tables` all 8 cells, worst 0.823 of the last digit; `_verify_fixtures` 23/23;
> `_verify_manifest` 9/9), `--plan` printed 216 rows and created no `pair_noise` directory, and I
> did not run the block or edit any frozen file or the product tree.
>
> **1. Plan vs design §4 — FAIL (the built plan is exact; the only guard is not).**
> I recomputed `build_plan()` in memory and it reproduces §4 exactly: 216 rows, 36 reps, 6
> rows/rep, 12/12/12 positions per label per shape and 24/24/24 over both, `first_in_rep` 12 each,
> c8 first/second 18/18, F/R 18/18, 12 rotation×shape cells ×3, within-shape predecessor 0 self /
> 12 other, and 35 cross-rep boundaries with pair counts 11/12/12 by previous label (`aether_self`
> never follows itself). The generator is `run_pair_noise.py:96-99`: `j = (rep - 1) % 12; order =
> ORDERS[j // 2]; shape_order = 'F' if j % 2 == 0 else 'R'`, with `ORDERS` at 59-66 the six
> permutations. But `validate_plan` (108-127) checks only row count, per-rep size, label multiset,
> and two same-`conns` blocks of three: lines 122-124 `expect = [rows[0]['conns']] * block +
> [rows[block]['conns']] * block; if [r['conns'] for r in rows] != expect or
> rows[0]['conns'] == rows[block]['conns']`. I mutated the plan in memory: it accepted (a) a
> reversed block order, (b) a rep-1 `aether`↔`actix` swap, (c) a rep-2 F↔R reversal, and (d) a
> rep-3 c8 label rotation; only a `conns` flip was rejected. The docstring at 109 claims it refuses
> "unless the plan is the 36 x 6 rotation of section 4" — it does not. The plan actually run is
> correct, so this is guard strength, not a wrong rotation.
>
> **2. Estimator vs §3 — PASS.**
> `report_noise.py:177-198` computes `bar = t * s_used / math.sqrt(n)` with `s_used =
> max(sd(deltas), sd(nulls))`, n=36, `t_crit(0.00625, 35) = 2.909696873389284`; the null gate is
> `invalid = abs(nbar) >= RULE['null_gate_fraction'] * bar` (187) and the verdict needs `abs(dbar)
> >= bar`, `math.copysign(1.0, med) == math.copysign(1.0, dbar)` and `abs(med) >= 0.5 * bar`
> (190-191). `RULE` (38-47) has `family_tests: 8`, `alpha: 0.05`, `alpha_prime: 0.05/8`; the
> runner's `RULE` (68-77) compared equal in memory. `_verify_tables.py` reproduces §2 and §7 for
> all 8 cells, worst 0.823 of the last printed digit, with the t constant exact.
>
> **3. Gate ordering and honesty — PASS.**
> `report_noise.py:398` prints "G3 null gate ... runs before any effect is shown" and 416 prints
> "G4 effect ... the only place a cell gets a verdict"; the G3 loop is 386-412 and G4 is 424-434.
> INVALID cells are never called "no difference": 604-606 prints `Not "no difference".`, and
> 607-609 prints `unknown, not zero`. Section 3 (596-597) says "Nothing. No intervention was run in
> this block, so no difference here is causal." The G0 line `verdict : PASS` at 330 covers only the
> identity block (all identity refusals precede it at 242-283); caveat: the G1 table can crash
> before any gate (point 5/F2), so a bad retry row yields no verdict, not a false one.
>
> **4. Refusal chain — PASS.**
> `report_noise.py:242-297` refuses in order: no rows/identity/identity_after; frozen rule differs;
> block size not 36/216; `identity_unchanged is not True` or `moved`; `valid_rows != 216`;
> `reps_complete != 36`; report-generator hash moved; tree HEAD or `git diff -- framework` hash
> moved; each `frozen_files` entry re-hashed; each arm re-hashed; loadgen hash; runner-flag/G1
> disagreement; `len(accepted) != 216`; `rows.jsonl` hash differs from
> `identity_after.rows_sha256`. `_verify_fixtures.py` passed 23/23, including every refusal branch,
> and a real `--plan` leaves no directory. Caveats: the per-row exe check is tautological
> (runner:314 stamps `arm_hashes[label]`; report:160 compares to the same dict), and the report
> never re-hashes `frozen['harness']` or `expect.txt` (F5 below).
>
> **5. Retry / resume / append-only — PASS with three defects.**
> `append_row` (442-446) appends one line then flushes and fsyncs; there is no rewrite path.
> In-session retry (521-536) is `used = len(state.get(rep, {}))`, `for attempt in range(used + 1,
> 3)`; two invalid attempts write `halt.json` and exit 3 (537-544). `load_state` (422-433)
> re-groups all attempts from disk; resume starts at the first rep without a valid attempt
> (495-496), refuses a moved identity (490-493) and a rep that already spent both attempts
> (502-504). Defects: state is updated only on a valid attempt (534), so on a fresh run
> `halt.json`'s `attempts` is `{}` (539) and `identity_after['raw_rows']` (555) undercounts the
> invalid rows already on disk; the resume-complete branch (497-501) prints and returns **without**
> writing `identity_after`, so a crash after the 216th append but before line 563 leaves the block
> permanently unreportable (report:246-248); pre-row failures in `wait_ready` (193-207) and the
> pre-row port check (246-247) raise SystemExit and abort with no halt record, and a later
> `--resume` restarts that rep at attempt 1 (the retry is not consumed).
>
> **6. Unit costs — PASS.**
> The round2 copies require `--out` (`switch_repeat.py:25`, `unitcost_run.py:89`), contain no
> hard-coded retained path, and write only the `--out` file; a no-argument run exits 2, and the
> retained `unitcost.json`/`switch_repeat.json` hashes were unchanged. The freeze §1 hashes for
> both copies, the exes, the arms, loadgen, expect and MANIFEST match the files. Caveat: freeze
> §2.6 says both copies carry "a `sys.path` insert that reuses the unedited
> `unitcost_run.drive_ctx`"; only `switch_repeat.py:19-20` does — `unitcost/round2/unitcost_run.py:65`
> defines its own `drive_ctx`.
>
> **7. Manifest branch — PASS except the flag form.**
> `noise_section` (146-207) refuses with exit 2 if `pair_noise/identity.json` or
> `identity_after.json` is missing, prints the section to stdout, and lists `pair_noise/*` as
> retained; `_verify_manifest.py` passed 9/9 with `ROOT` redirected and the retained `MANIFEST.txt`
> unchanged (`eaa7382b…`). But the dispatch (314-326) tests only the literal `"--round" in
> sys.argv`: `--round=noise` or `--rounds noise` falls to `default_section` (326), which opens `OUT
> = C:\tmp\profgen\MANIFEST.txt` (lines 4, 305) with mode `'w'` and truncates the retained
> manifest. I did not execute that form (it would edit the retained file); the path is from the
> code. Freeze §2.5's claim that "a typo cannot truncate `MANIFEST.txt`" is therefore false.
>
> **8. Freeze-record honesty — FAIL.**
> The §1 hashes verify (runner `beead9a2…`, report `4fb581e9…`, gen_manifest `bd7760e0…`, design
> `249c2c5f…`, arms, loadgen, expect, MANIFEST `eaa7382b…`), but the record overstates. §1 line 31
> lists `unitcost/unitcost_run.py` (`9e06270c…`), which does not exist; the hashed file is
> `C:\tmp\profgen\unitcost_run.py` (same hash). §2.6 claims a `sys.path` insert for both round2
> copies; only `switch_repeat` has one. §2.5 says `default_section` "does not touch the retained
> manifest" and that the dispatch makes a typo safe; the default `OUT` is `MANIFEST.txt` and
> `--round=noise` reaches it. §3.6 says "Any edit to a frozen file changes its sha256, and the
> report refuses"; the report re-hashes `frozen_files`, arms and loadgen (266-283) but not
> `harness` or `expect.txt`, and it prints `plan_sha256` (322) without re-deriving the plan.
>
> **9. Scope and isolation — PASS.**
> Writes are confined: `run_pair_noise.py` creates only `OUT` (479 `os.makedirs(OUT)`), then
> logs/rows/identity/halt/identity_after; `report_noise.py` writes nothing (prints and hashes
> only); `gen_manifest.py` writes only `OUT` (305) or prints. `--plan` returns at 475-478 before
> `makedirs`; `C:\tmp\profgen\pair_noise` did not exist before or after, and no
> `rows.jsonl`/`halt.json`/`identity*.json` was written. The three verifiers wrote only under
> `C:\tmp\profgen\_verify\`. No product-tree or git writes were made; HEAD and `git diff` were only
> read.
>
> **Extra checks.**
> - Degenerate sd / false RESOLVED: PASS. Zero sd gives `bar = 0`, so `abs(nbar) >= 0` is true and
>   the cell is INVALID, never RESOLVED; n=1 gives nan and NOT RESOLVED; I found no false RESOLVED
>   path.
> - Identity snapshot timing: PASS for the block window. `now = current_identity(...)` at 483,
>   `identity.json` written at 511-514 before the loop; the after-snapshot at 547-548 compares via
>   `moved_fields` (404-419); the report refuses if `identity_unchanged` is not true or `moved` is
>   non-empty (259-260) and re-hashes frozen files, arms and loadgen (266-283). Gap: the window
>   between 483 and 511 is unguarded (tiny), and the report does not re-hash harness/expect.
> - Crash between run and append: PASS for that specific window. The row is appended immediately
>   after `run_row` returns (531); a crash before it loses the row, leaves the attempt incomplete,
>   and a later `--resume` either completes attempt 2 or refuses because both attempts are spent
>   (502-504). Adjacent windows are worse: a crash after the last append before `identity_after` is
>   the F10 gap; a crash during `append_row` can leave a truncated JSON line that `load_state`
>   (426-431) and the report (286) do not catch.
> - 8-test family count: PASS. `CELL_METRICS` is 4 metrics × 2 shapes = 8 cells, `alpha_prime =
>   0.05/8 = 0.00625`, `t(0.996875, 35) = 2.909696873389284`; each cell uses n=36.
>
> **Required fixes (before the first run; re-freeze the edited files and update the record).**
> 1. `report_noise.py:342-349`: make the G1 formatter None-safe for `failed` (index 8, `{8:>5}`),
>    because `run_pair_noise.py:323` writes `failed=None` whenever the loadgen exits before
>    printing its summary. The table prints every raw row, so a transient exit-2 that the retry
>    recovers leaves a completed block whose report dies with `TypeError` — after it has already
>    printed `verdict : PASS` at 330. Re-freeze the report hash.
> 2. `run_pair_noise.py:534`: record every attempt in state (or a separate attempts log) so
>    `halt.json`'s `attempts` (539) and `identity_after['raw_rows']` (555) match the append-only
>    file. In the resume-complete branch (497-501), if all 36 reps have a valid attempt and the
>    identity is unchanged, write `identity_after.json` with the same record as 546-564; otherwise
>    a crash between the 216th append and line 563 makes the block permanently unreportable.
>    Re-freeze the runner hash.
> 3. `gen_manifest.py:314-326`: parse the round selector with argparse (or accept `--round=value`)
>    and refuse any invocation that requests a round but does not match exactly; currently
>    `--round=noise`/`--rounds noise` fall to `default_section` (326), which rewrites the retained
>    `MANIFEST.txt` (4, 305). Correct the freeze §2.5 claim.
> 4. `run_pair_noise.py:108-127`: assert the §4 rotation fully (shape order from `j`, `rot =
>    j//2 + 1`, the six ORDERS in order, first-in-rep, c8 18/18, the boundary matrix) or narrow
>    the docstring at 109 and the freeze §2.1 claim; the current guard accepts a reversed block, a
>    label swap, a shape reversal and a c8 rotation. The built plan is correct today, so this is a
>    guard-strength fix, not a change to the rotation.
> 5. Correct the freeze record: §1's `unitcost/unitcost_run.py` path, §2.6's `sys.path` claim,
>    §2.5's manifest claim, and §3.6's "any frozen file" claim; the report's actual re-hash set is
>    `frozen_files` + arms + loadgen (266-283), not harness/expect, and it does not re-derive the
>    plan.
>
> **Optional suggestions (all accepted-anyway; none is a condition for the run).**
> - Make the per-row `exe_sha256` check real (hash `row['exe']` or drop the reason). Accepted-anyway:
>   G0 hashes the arms at start and after, and the per-row value is stamped from `arm_hashes[label]`
>   (runner:314) and compared to the same dict (report:160), so it cannot fail but also cannot lie.
> - Add `harness_sha256` and `expect_sha256` to the report's re-hash set, or narrow §3.6.
>   Accepted-anyway: the rows are already produced, and a post-run harness edit cannot change them.
> - Re-derive `build_plan()` inside `report_noise.py` and compare each accepted row's `(rep, conns,
>   label, rot, shape_pos, pos)` to it. Accepted-anyway: the plan is verified here and
>   `plan_sha256` is printed; the 216 unique-key check (292) catches duplicates/missing combinations
>   but not a balanced permutation.
> - Record pre-row aborts (`wait_ready` 193-207, port-owned 246-247/361-363) in a distinct file or
>   halt reason. Accepted-anyway: a server that never starts is a host fault; the block aborts
>   loudly and a later `--resume` restarts the rep at attempt 1, which is the right recovery, but
>   no halt record is left.
> - Rename the G0 line `verdict : PASS` (330) to `G0 identity: PASS` and point at G4.
>   Accepted-anyway: the line is inside G0 and G4 is labeled "the only place a cell gets a verdict"
>   (416), but after the F2 crash it is the last "verdict" a reader sees.
>
> **Residual risks even under PASS.**
> - No row has ever run. The live path — server start, `/health` readiness, LISTEN ownership,
>   psutil counters, the 15.625 ms CPU quantum — is exercised only by synthetic fixtures and the
>   retained 90 pair rows; a host-specific surprise can invalidate rows or the retry path on the
>   first night (freeze §3.1-3.3 says the same).
> - Cross-rep carryover is not counterbalanced: over 35 boundaries the pair counts are 11/12/12 by
>   previous label, and `aether_self` never follows itself (0). A drift that persists across a
>   boundary can still bias a cell even with the within-rep rotation; the null gate prices
>   run-to-run noise, not a rotation-correlated drift.
> - `identity_after` is self-reported by the runner: the report trusts `identity_unchanged`/`moved`
>   (259-260) and G6 only hashes the file, so a runner bug or a hand-edited record with a matching
>   `rows_sha256` is not independently detectable; the harness and expect.txt are also not re-hashed
>   by the report.
> - Crash windows not closed by these fixes: a crash mid-attempt-2 leaves a partial attempt and
>   `--resume` refuses (`len(state[start]) >= 2`, 502-504); a crash during an append can leave a
>   truncated JSON line that `load_state` and the report do not catch (JSONDecodeError), requiring
>   a manual edit of the append-only file.
> - The post-run unit-cost measurement is the next dependency: the smoke price is 9.996-12.016 us at
>   61.5/67.8% host CPU versus 2.032-3.674 us retained; if the real switch price is near 12 us, G5
>   bounds scale roughly 3.3x and fewer mechanisms are excluded, and fault pricing is UNPRICED
>   until measured around the block. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:18`

### 2. What I checked before changing anything - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:207`

Each finding was reproduced against the code before a line was edited, because a fix for a
mis-read finding is a regression with a test. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:209`

| finding | reproduced? | how | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:212`

|---|---|---| - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:213`

| F1 G1 formatter crashes on `failed=None` | yes | the expression `'{8:>5}'.format(*([0]*8+[None]))` raises `TypeError`; the runner writes `failed=None` when the loadgen exits before printing a summary | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:214`

| F2 halted attempts are not recorded | yes | `state[...]` was assigned only inside the `attempt_valid` branch; a halted block's `halt.json` carried `attempts={}` | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:215`

| F3 resume-complete leaves the block unreportable | yes | the branch printed and returned before any write; the report refuses when `identity_after.json` is absent | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:216`

| F4 `--round=noise` truncates `MANIFEST.txt` | yes (by reading, not by running it) | the dispatch tested `"--round" in sys.argv`; the fallback opens `OUT` in mode `'w'` | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:217`

| F5 the freeze record overstates | yes | `C:\tmp\profgen\unitcost\unitcost_run.py` does not exist; `unitcost_run.py` at the profgen root carries the cited hash; only `switch_repeat.py` inserts `sys.path`; the report did not re-hash the harness or `expect.txt` | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:218`

| F6 `validate_plan` accepts a permuted rep | yes | the four mutations (reversed block, label swap, shape reversal, c8 rotation) passed the old counts and are refused now | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:219`

I did not attempt to "reproduce" F4 by executing it: running that form would have truncated the
retained manifest, which is exactly the damage the finding describes. The path is visible in the
code and is now covered by a fixture that runs the *refusing* form. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:221`

### 3. What changed - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:225`

Five required fixes, applied as the review specified, plus the two optional suggestions that cost
nothing and close a real gap. Line numbers below are revision 2's. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:227`

1. **G1 formatter** (`report_noise.py:353-363`): `failed` prints `-` when `None`; every other field
   was already printed through a `None`-safe `fmt` (`report_noise.py:201-204`) and
   `row_reasons` reads with `.get` (`140-164`), so `failed` was the only exposed field. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:230`

2. **Every attempt enters state** (`run_pair_noise.py:570-585`): the state assignment precedes the
   validity test; `after_record` (`459-476`) now derives `valid_rows`, `raw_rows` and `attempts`
   from the whole state. The **resume-complete branch** (`536-550`) writes `identity_after.json`
   when it is missing, prints `moved`, and exits 4 if the identity moved; when the file is present
   it prints `already present; left as recorded` and does not rewrite it. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:233`

3. **Strict round dispatch** (`gen_manifest.py:312-331`): no argument → `default_section()`;
   `--round pair|noise` in either the two-token or the `=` form → that section; anything else
   writes a stderr note and exits 2 **before** any write. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:238`

4. **Canonical plan equality** (`run_pair_noise.py:112-116`): the plan is compared to
   `build_plan(reps, shapes)` row by row, and the first differing row is named. This is stronger
   than enumerating the individual §4 assertions and cannot drift from the generator, because it
   *is* the generator. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:241`

5. **Freeze record**: rewritten as revision 2 with the corrected path, the corrected `sys.path`
   claim, the corrected manifest claim and the corrected re-hash statement
   (`FREEZE_PRERUN_2026-11-15.md`). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:245`

Two hardening changes, both from the optional list: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:249`

- **The report re-hashes the runner and `expect.txt`** (`report_noise.py:284-287`). A post-run edit
  to either cannot change the rows, but it can change what the record claims was frozen, and the
  cost of the check is two file hashes. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:251`

- **The G0 line no longer says `verdict`** (`report_noise.py:343`): it reads
  `G0 identity gate : PASS (cell verdicts are issued only in G4)`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:254`

Three optional suggestions were **not** implemented, and the review's own reasoning is why:
the per-row `exe_sha256` check (tautological but harmless — G0 hashes the arms around the block),
re-deriving the plan inside the report (the runner validates it before row 1 and every row carries
its own coordinates), and a separate pre-row abort record (a server that never starts aborts
loudly and `--resume` restarts that rep at attempt 1). At revision 2 only the plan's
non-re-derivation was written down as a limit (freeze §3.4); the confirmation pass in §7 showed
the other two were implied rather than recorded, and revision 3 adds them as freeze §3.5 instead
of leaving the claim vague. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:257`

One defect the review did not list, found while writing the resume-complete path: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:266`

- The branch's `valid_rows` was `sum(len(v) for v in state.values() if attempt_valid(v, ...))`.
  `state` maps rep → {attempt → rows}, so `v` is the attempt mapping, not a list of rows:
  `attempt_valid` was handed a dict, never a list, and returned False every time. The count was
  therefore always 0, and the repaired record would have said 0 valid rows for a complete block,
  so the report would have refused the block as incomplete. Fixed to sum `len(rows)` over the
  valid attempt lists (`run_pair_noise.py:537-538`), and pinned by the fixture
  `a complete block writes a missing identity_after`, which asserts `valid_rows=216`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:268`

### 4. How the fixes were proven - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:276`

The claim a fix has to survive is not "the new test passes" but "the new check fails without the
fix". `_verify_sensitivity.py` builds the pre-fix runner by reversing the five fixes in memory and
builds four report variants by deleting one guard each, then runs every cell against both and
compares to a recorded outcome. As of revision 2 it matched 13 of 13; 11 flipped; 2 were pins that
must not flip. The script also asserts the cell-name set equals the recorded set, so a cell that
never executed cannot pass silently. The current table (14 cells after the revision-3 halt-field
cell) is freeze §2.6. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:278`

The regression suites were re-run after every edit and are green. On the revision-2 files: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:286`

- `_verify_tables.py` — all 16 printed rows reproduce §2 and §7. (At revision 3 this script also
  gates: it exits 1 on any column outside tolerance, and a mutant ideal value is shown to make it
  fail. Before that it only printed a worst difference.) - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:288`

- `_verify_fixtures.py` — 34 of 34 (19 report, 15 runner), up from 23. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:291`

- `_verify_manifest.py` — 15 of 15, up from 9; `MANIFEST.txt` still `eaa7382b…`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:292`

- `_verify_sensitivity.py` — 13 of 13 (five runner fixes reversed). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:293`

Revision 3 adds one reverse-edit and one cell for the halt field; the current tallies are 35/35
and 14 of 14 as recorded in §8. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:295`

### 5. What this does and does not establish - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:298`

It establishes that the five required fixes are implemented, that each is load-bearing (delete it
and a check changes behaviour), and that the records that described them are corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:300`

It does **not** establish that the block will isolate noise, that any Aether/Actix difference is
measurable, or that the live path works. No row has run. The reviewer's residual risks stand
unchanged, including the two it says these fixes do not close — a rotation-correlated drift that
the null gate does not price, and the self-reported `identity_after` — and the truncated-line crash
window, which revision 2 now refuses cleanly instead of raising `JSONDecodeError` but still cannot
repair. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:303`

### 6. Disposition - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:310`

- Review verdict: SHOULD-FIX, five required fixes, all applied; two optional suggestions taken,
  three declined with the reviewer's own reasoning recorded. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:312`

- Revision 1 was never used to run a row; its hashes are superseded in freeze §5. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:314`

- The block remains **not started**. The next step is the confirmation pass: the same read-only
  constraint, a fresh reviewer, the revision-2 hashes, and the question "do the five fixes hold,
  and is the verdict still SHOULD-FIX?" Its answer is appended below as §7 and then goes to the
  owner. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:315`

### 7. Confirmation pass - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:320`

A separate read-only run against the revision-2 hashes, briefed to the four verifier scripts, the
`--plan` path and in-memory mutations only: no server, no block, no edit of a frozen file, the
product tree or `C:/tmp/profgen/pair_noise`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:322`

What it reproduced independently: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:326`

- The built plan is the §4 rotation, and each of the five mutations the old `validate_plan`
  accepted (reversed block, label swap, c8 rotation, shape-order flip; a `conns` flip was already
  refused) is refused by the current one. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:328`

- `halt.json` records both attempts of the rep that exhausted its retry, and a fresh run's halt
  now carries the rows already on disk rather than an empty map. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:331`

- A complete block resumed without `identity_after.json` writes it with `valid_rows = 216`; a
  recorded one is left untouched. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:333`

- A truncated rows line refuses in both tools instead of raising `JSONDecodeError`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:335`

- Each report guard (harness hash, expect hash, truncated line, `failed=None` formatter) refuses
  or reports as recorded when its counterpart guard is deleted. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:336`

Its verdicts on the five required fixes: five PASS — implementation matches the review's text,
each is load-bearing, and none was validated only by a test that would pass without it. On the
question the owner asked — can this run without wasting the block — its answer was that no
run-wasting or evidence-corrupting defect was found. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:339`

It also reported five discrepancies, none of which changes a row or a verdict: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:344`

1. Freeze §3.4 said the report checks each row's coordinates "against the frozen arm set and the
   frozen rotation". It checks the arm set; it does not re-check `rot`/`shape_order`/`shape_pos`/
   `pos` against the plan. Fixed by narrowing §3.4 in revision 3. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:346`

2. The freeze did not record, as limits, that the per-row `exe_sha256`/label guards are
   tautological and that a pre-row abort leaves no `halt.json`. Fixed by adding freeze §3.5. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:349`

3. This file said the declined suggestions were "recorded in freeze §3.4"; only the plan item was.
   Corrected in §3 above. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:351`

4. This file described the `valid_rows` defect as `len(v)` counting "attributes of one row"; the
   accurate description is that `v` is the attempt mapping and `attempt_valid` never received a
   row list. Corrected in §3 above. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:353`

5. Design §5 names the halt field `halt_reason`; the runner wrote `reason`. Renamed in the runner,
   pinned by a new fixture (`halt.json` carries `halt_reason`) and by a new sensitivity cell that
   reconstructs the pre-rename runner and shows the field differs. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:356`

One thing it flagged that was left as a limitation rather than changed: `report_noise.py:250`
loads `identity_after.json` with a bare `json.load`, so a hand-truncated after-record would raise
`JSONDecodeError` instead of a clean refusal. The file is written once, by the runner, with
`fsync`, and the report refuses when it is missing; a malformed after-record therefore aborts the
report before any verdict, which is the safe direction. It is recorded here so the owner is not
told the report handles every malformed input gracefully. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:360`

### 8. Revision 3: what changed and the delta checks - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:367`

Revision 3 of the freeze record changes no metric, plan, gate or estimate. Changes to the files
it governs: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:369`

| file | change | reason | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:372`

|---|---|---| - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:373`

| `run_pair_noise.py` | halt field `reason` → `halt_reason` (one line) | design §5 names the field | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:374`

| `FREEZE_PRERUN_2026-11-15.md` | revision-3 header, runner hash, narrowed §3.4 and §3.5, renumbered limits, three-row history, corrected §2.2-§2.4 wording | confirmation findings and both delta checks below | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:375`

| `review_2026-11-15_tools_prerun.md` | corrected §3 wording, §7 confirmation, this section | findings 3-4 | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:376`

| `_verify_fixtures.py` | one check: halt record carries `halt_reason`; the five `validate_plan` rows report problem counts, not exit codes | pins finding 5; corrects a mislabel | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:377`

| `_verify_sensitivity.py` | one reverse-edit and one cell for the same field | proves the check is sensitive | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:378`

| `_verify_tables.py` | gates: failure tally, non-zero exit, worst absolute difference printed | the delta check showed it could not fail | - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:379`

The delta check itself — a second read-only pass, this time over the revision-3 record, the two
changed verifiers and the review record, with the four suites re-run — returned SHOULD-FIX on
documentation, no code defect. It found: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:381`

1. §3.4's "it prints them in the G1 table": only `rot` is printed; the report never reads
   `shape_order`, `shape_pos` or `pos`. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:385`

2. §3.4's "exactly one accepted attempt per rep": the report takes the first valid attempt and
   does not refuse a second. Corrected, with the rows-sha backstop named. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:387`

3. §3.4's "the plan's shape is enforced by the runner's canonical validate_plan": in the live path
   that call compares `build_plan()` with `build_plan()`, so it can only catch a corrupted
   generator. Corrected to say the rotation rests on the generator plus the mutation tests. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:389`

4. §3.5's "a later `--resume` restarts that rep at attempt 1": true only when the abort precedes
   the rep's first appended row; after a partial attempt the resume starts at attempt 2 and
   consumes the retry. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:392`

5. §2.4's "`default_section()` ... does not touch the retained manifest": its `OUT` *is* the
   retained manifest; the fixture only avoids that by reassigning `OUT`. Corrected, and the
   dispatch coverage recounted (six CLI checks, `pair` not re-run). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:395`

6. §2.3 labelled five `validate_plan` results as exit codes; the printed value is the number of
   problems. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:398`

7. §2.2's "0.823 of the last printed digit": that is the ratio to the script's tolerance
   (0.0006 x max(1,|value|)); the worst absolute difference is 4.94e-4. Corrected, and the script
   now exits non-zero on a miss, with a mutant ideal shown to fail it. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:400`

Post-change state, all re-measured on the revision-3 files: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:404`

- `run_pair_noise.py` — 27854 bytes, `d252def7c64a971a104a617facf8f0c5005d3cef4c960304a953fa24c1bd0096`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:406`

- `report_noise.py` — unchanged, `1cff21f4…`; `gen_manifest.py` — unchanged, `289346fc…`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:407`

- `_verify_tables.py` — 16 printed rows reproduce §2 and §7; worst absolute difference 4.94e-4;
  exits 0 here and 1 on a mutated ideal value (both shown). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:408`

- `_verify_fixtures.py` — 35 of 35 (19 report, 16 runner). - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:410`

- `_verify_manifest.py` — 15 of 15; `MANIFEST.txt` still `eaa7382b…`, 16596 bytes. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:411`

- `_verify_sensitivity.py` — 14 of 14; 12 flip; 2 pins; name-set equality holds. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:412`

- No `pair_noise/` directory exists; no row has run. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:413`

### The second delta check - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:415`

A third read-only pass, this time over the revised sections 2.2-5 of the freeze record, returned
SHOULD-FIX again on documentation only, with no code defect. It found: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:417`

1. §3.4 put `plan_sha256` and the rotation orders "in the G1 table". They are in the G0 block; G1
   prints only each row's `rot`. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:420`

2. §2.2 said the reproduction script uses "`cell_stats` and `t_crit` only". It also calls `t_sf`
   (line 106) for the §7 p column. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:422`

3. §3.5's rep-1 case: an abort before rep 1's first append leaves no `rows.jsonl`, because the file
   is only created by `append_row`. `--resume` therefore refuses (`run_pair_noise.py:524-526`)
   instead of restarting at attempt 1, and a fresh run is required. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:424`

4. §2.4's "reassigns `OUT`/`ROOT` to a fake root": `ROOT` is restored before `default_section()`
   runs, so only `OUT` is redirected for that call. Corrected. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:427`

5. §5 row 3 still read "awaiting the delta check". Both checks have now run, both returned
   SHOULD-FIX on documentation, and the row says so. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:429`

Re-measured after these edits: - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:432`

- `run_pair_noise.py` — untouched by them, 27854 bytes,
  `d252def7c64a971a104a617facf8f0c5005d3cef4c960304a953fa24c1bd0096`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:434`

- `report_noise.py` — 31803 bytes, `1cff21f4…`; `gen_manifest.py` — 18769 bytes, `289346fc…`. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:436`

- `_verify_tables.py` — exit 0, section 2 within tolerance (worst absolute difference 4.94e-4,
  ratio 0.823), section 7 rows 8 of 8; still exit 1 on both injected mutants. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:437`

- `_verify_fixtures.py` — 35 of 35. `_verify_manifest.py` — 15 of 15.
  `_verify_sensitivity.py` — 14 of 14, 12 cells flip, 2 regression pins hold. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:439`

- No `pair_noise/` directory exists; no row has run. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:441`

Nothing in this file should be read as a second verdict; this record is the author's account, and
the author is not the reviewer. The block remains **not started**; the owner decides whether it
runs. - `C:/tmp/profgen/review_2026-11-15_tools_prerun.md:443`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Fourth review of the noise-control tools — record and disposition | 1 | 10 |
| 1. The review, verbatim | 16 | 188 |
| 2. What I checked before changing anything | 207 | 13 |
| 3. What changed | 225 | 42 |
| 4. How the fixes were proven | 276 | 16 |
| 5. What this does and does not establish | 298 | 8 |
| 6. Disposition | 310 | 7 |
| 7. Confirmation pass | 320 | 38 |
| 8. Revision 3: what changed and the delta checks | 367 | 40 |
| The second delta check | 415 | 25 |

per-file cap: 577 quoted decision lines

