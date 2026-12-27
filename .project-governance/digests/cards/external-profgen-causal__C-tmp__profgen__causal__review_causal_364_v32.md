# Hashes

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/review_causal_364_v32.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 14.7 KiB, 114 line(s), sha256 `662e998b0426`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- Scope. I read the design (1,569 lines; every section cited below), `verification_causal_364_v32.md` (311 lines), `review_causal_364_v31.md` (377 lines) and the six tools. I re-ran every selftest, every shipped dry run, `run_causal.py --check`, and built my own adversarial inputs under `C:\tmp\review-causal-v32\`. Date 2026-11-18, offline: no build, no server, no loader, no phase row, and `run_causal.py` was executed only with `--selftest` and `--check`. Nothing under `C:\tmp\profgen\causal` was created, modified or deleted except this file; I did not inspect any repository under `C:\Users\hamza\Desktop`. - `C:/tmp/profgen/causal/review_causal_364_v32.md:3`

## Headings

- ## Findings from the first review
- ## New findings
- ### N1 - Critical: the 120 us realized cap is a note, not a verdict
- ### N2 - Major: M4 survives verbatim, and the record says it was fixed
- ### N3 - Major: 12.1's restart count is not the one the runner prices
- ### N4 - Major: a co-movement decision is printed on an INVALID cell
- ### N5 - Minor: the padding label is not the honest condition for the median clause
- ### N6 - Minor: `report_causal` pins no unit count per family
- ### N7 - Minor: the 205 -> 247 revision arithmetic does not add up
- ### N8 - Minor: a changed tool set crashes `moved_fields`
- ### N9 - Minor: "five sheet-shape refusals" is four refusals and one acceptance
- ## Arithmetic
- ## Tools and selftests
- ## What this review does not establish

## Key lines (verbatim)

- [number] `report_causal.py:188-190` prints "bar_g %.1f > 120: the cell could not have resolved (6.2)" and leaves the status alone. Design 9.1:1151 is mandatory: "realized cap: bar_g > 120 us -> NOT RESOLVED whatever the contrast". Repro: `python report_causal.py units_bar292.jsonl` (18 S2 units, p50 g = 0/600 split, h = ±1) exits 0 and prints `J3 p50 18 300.0 300.0 308.7 ... 292.1 - RESOLVED+` with the "could not have resolved" note underneath. A report can therefore record a status the pre-registration forbids, and the two lines contradict each other. Fix: after `verdict()`, if `v["bar"] > BAR_G_CAP` set `status = "NOT RESOLVED (cap)"` before any padding label; add a selftest with `g = [0,600]*9`. - `C:/tmp/profgen/causal/review_causal_364_v32.md:49`
- [decision] 12.1:1373-1384 defines one event as "one server start, one pressure start, or one pressure stop" and lands at 247 = 2+36+72+3+12+24+2+96 (S3 36 pressure, I3 12, P4 32). `run_causal.py:289` gives P4 `pressure: 16`; `counts_table` (`run_causal.py:400-414`) prices `events = starts + pressure` and prints "pressure starts", so its base is 173 + 40 = 213 events, 53.25 min, 333.4 min = 5 h 33 - pinned in the selftest at `run_causal.py:1059-1063`. The design's own rule applied to that schedule gives 173 starts + 80 pressure events = 253, 63.25 min, 343.4 min = 5 h 43; excluding the pilot's six server starts gives exactly 247 and 341.9 min = 5 h 42, but 12.1's row budget includes the pilot's 58 rows, so excluding its restarts is inconsistent. The variants diverge the same way: +36 events in 12.1 versus +30 in the runner (S3/I3 pressure rises by `n//2`, not `2*(n//2)`), so 6 h 02 / 6 h 25 / 6 h 45 in the design versus 5 h 52 / 6 h 15 / 6 h 34 from `counts_table`. `validate_plan` (`run_causal.py:295-330`) never checks events or minutes, so the design's cost line is unenforced. Fix: choose one event definition; make 12.1 and `counts_table` print the same total and the same variant increments, and have `validate_plan` compare them. - `C:/tmp/profgen/causal/review_causal_364_v32.md:57`
- [decision] `report_causal.py:142-155` takes `K = len(g)` and never checks it against 9.1's K_u = 18/24 or 9.2's K_Q = 6/12. Repro: `python report_causal.py units_unequalK.jsonl` (one S3 unit removed) exits 0 and prints `J4 p50 17 ... RESOLVED+` with no refusal. `join_ledger` refuses a short rep set inside a sub-block (`join_ledger.py:233-237`) but cannot know that a whole sub-block pair is missing, so nothing in the chain catches a lost cell. A short K widens the bar (conservative), but a file with extra or mismatched units narrows it. Fix: refuse a clean cell whose K is not 18 or 24, and an internal cell whose K is not 6 or 12. - `C:/tmp/profgen/causal/review_causal_364_v32.md:69`
- [verdict] `run_causal.py:461-469` indexes `frozen[group][name]` for every current name. A tool added to `ARTIFACTS` after freeze raises `KeyError` instead of a labelled refusal. Scratch repro (copy of the module imported, synthetic dicts): `moved_fields(base, now_with_extra_tool)` -> `KeyError 'z'`, exit 1 traceback. The same call with one changed hash correctly returns `['tools/x sha256 moved']`. Fix: treat a name absent from the frozen identity as moved. - `C:/tmp/profgen/causal/review_causal_364_v32.md:77`
- [decision] Leftover v3.1 figures: "5 h 35", "6 h 18" and "18 minutes" do not occur. "205" occurs only at 176 as a labelled v3.1 history and at 205.7 as a switch point; "221" only as the frozen block's 221 written rows and as table values 221.8/221.1; "51 min" only as the per-session row time and as the labelled v3.1 history. Formula restatements: 0.6:215 writes `pred(n,x) = t(K-1) x D / sqrt(K)` without the alpha argument; 6.2:800 writes it in full. Same form, no conflict. `K` is no longer overloaded in the design (9.1 `K_u`, 9.2 `K_Q`, 826 `K_f`), but see N6 for the tools. The padding label is worded identically in 9.5, the `report_causal` docstring and verification §4 - and is not the honest condition (N5). - `C:/tmp/profgen/causal/review_causal_364_v32.md:104`
- [verdict] All six selftests exit 0 with the claimed counts: n_rule 56, n_select 18, icc_check 10, join_ledger 25, report_causal 20, run_causal 66. Shipped dry runs: `n_select sheet_ref` exit 0 (n = 36, bar_g_plan 118.8); `sheet_halt` exit 3 (`X_u 226.3, pred(48) 132.0 > 120`); `sheet_lowdf` exit 4; `--expect-sha` wrong exits 2; `join_ledger` good dump exit 0, `dump_server_desync` exit 3 (`closure 500.0 ns > 100`); `report_causal units_ref` exit 0; `icc_check` prints `MATCHES`, 221 written / 216 entering; `run_causal --check` exit 2 naming six missing binaries. - `C:/tmp/profgen/causal/review_causal_364_v32.md:108`
- [decision] My adversarial inputs (`C:\tmp\review-causal-v32\`, tools unmodified): (a) 20-row sheet with one duplicate and one missing condition -> exit 2, `duplicate row: (0, 'J3@1000', 'd')`; (b) dump with `rw_mismatch` removed -> exit 3, `(3902, 7): no rw_mismatch counter`, `r12.ok false`; (c) units with unequal K -> accepted, N6; (d) units with bar 292.1 -> RESOLVED+, N1; (e) median-edge units -> unlabelled, N5; (f) INVALID g -> CONSISTENT printed, N4. Scratch mutant: `n_rule_mut.py` with `lag1=0.0` defaulted on `realized_bar` -> `--selftest` exit 5, one MISMATCH, `realized_bar refuses an omitted lag-1 -> False (want True)`. The pinnings I attacked are therefore real, not prose. - `C:/tmp/profgen/causal/review_causal_364_v32.md:110`

## Decision coverage (verbatim)

### preamble - `C:/tmp/profgen/causal/review_causal_364_v32.md:1`

Verdict: SHOULD-FIX - `C:/tmp/profgen/causal/review_causal_364_v32.md:1`

Scope. I read the design (1,569 lines; every section cited below), `verification_causal_364_v32.md` (311 lines), `review_causal_364_v31.md` (377 lines) and the six tools. I re-ran every selftest, every shipped dry run, `run_causal.py --check`, and built my own adversarial inputs under `C:\tmp\review-causal-v32\`. Date 2026-11-18, offline: no build, no server, no loader, no phase row, and `run_causal.py` was executed only with `--selftest` and `--check`. Nothing under `C:\tmp\profgen\causal` was created, modified or deleted except this file; I did not inspect any repository under `C:\Users\hamza\Desktop`. - `C:/tmp/profgen/causal/review_causal_364_v32.md:3`

### Hashes - `C:/tmp/profgen/causal/review_causal_364_v32.md:5`

All seven dry-run inputs match their §1 rows (`sheet_ref` `9d9ce0ec…`, `sheet_halt` `81e8ff91…`, `sheet_lowdf` `023a2bba…`, `units_ref` `a78adf67…`, three dumps `e7b4b2df…` / `5b684cc2…` / `41041ba6…`, 21/21/9/48/4/2/4 lines, 468/468/198/14,443/216/48/216 bytes). `C:/tmp/profgen/pair_noise/rows.jsonl` is `9a0f9635…`, 221 lines, 229,254 bytes, as `icc_check.py` prints. No hash in the design, the verification or §1 points at a missing file; the six missing binaries are named as missing by `--check` (exit 2), which matches 12.2. - `C:/tmp/profgen/causal/review_causal_364_v32.md:24`

### Findings from the first review - `C:/tmp/profgen/causal/review_causal_364_v32.md:26`

| id | claim in v3.2 | class | evidence | - `C:/tmp/profgen/causal/review_causal_364_v32.md:28`

|---|---|---|---| - `C:/tmp/profgen/causal/review_causal_364_v32.md:29`

| M1 | `icc_check` refuses a moved frozen hash, exit 2, no estimate | CLOSED | `icc_check.py:31,51-57`; selftest includes a subprocess tamper case | - `C:/tmp/profgen/causal/review_causal_364_v32.md:30`

| M2 | one realized-bar formula, drift guard mandatory | CLOSED | 9.1:1147-1148; `n_rule.py:228-235` (no default); selftest pin `n_rule.py:342` | - `C:/tmp/profgen/causal/review_causal_364_v32.md:31`

| M3 | the three report tools exist; missing artifacts named | CLOSED | 12.2:1412-1427; `run_causal.py --check` exit 2, six binaries; all three tools hashed | - `C:/tmp/profgen/causal/review_causal_364_v32.md:32`

| M4 | "costs time/rows and nothing else" gone everywhere | OPEN | 6.2:901 and 11.4:1343-1346 still say it; verification:195-198 says "Both occurrences ... are replaced" — false; 9.5:1235-1240 says the opposite. See N2 | - `C:/tmp/profgen/causal/review_causal_364_v32.md:33`

| m1 | the 0.458 case costs 43 min, not 18 | CLOSED | 0.6:225-226; 12.1:1387-1388 (+216 rows = 34 min, +36 events = 9 min) | - `C:/tmp/profgen/causal/review_causal_364_v32.md:34`

| m2 | `K` split into test and unit counts | CLOSED | 9.1:1147 `K_u`; 9.3:1208 `K_f`; 9.2:1184 `K_Q`; table 826 | - `C:/tmp/profgen/causal/review_causal_364_v32.md:35`

| m3 | I3 has a rate and a pinning | CLOSED | 8.2:1046 (3000 req/s, workers pinned 0-7) | - `C:/tmp/profgen/causal/review_causal_364_v32.md:36`

| m4 | one restart rule and a 247 total | PARTLY CLOSED | 12.1:1373-1384 states the rule, but 247 is not the total the named runner computes (213); N3 | - `C:/tmp/profgen/causal/review_causal_364_v32.md:37`

| m5 | median sign rule replaces "same sign over units" | CLOSED | 9.1:1150 | - `C:/tmp/profgen/causal/review_causal_364_v32.md:38`

| m6 | 150 us ceiling stated in 9.3 | CLOSED | 9.3:1199-1200; `report_causal` returns UNRESOLVED with `ceiling` | - `C:/tmp/profgen/causal/review_causal_364_v32.md:39`

| m7 | 6.1 does not overstate the screen | CLOSED | 6.1:780 ("a planning bound, not an exact planning sd") | - `C:/tmp/profgen/causal/review_causal_364_v32.md:40`

| m8 | internal worst cell selected on the padded value | CLOSED | `n_select.py:185,188`; selftest cross-condition case | - `C:/tmp/profgen/causal/review_causal_364_v32.md:41`

| m9 | v3 residue withdrawn from `icc_check` and 8.2 | CLOSED | no `RHO_MAX` in `icc_check.py`; 8.2:1053-1056 states m = 2 structurally | - `C:/tmp/profgen/causal/review_causal_364_v32.md:42`

| m10 | 20 rows, df 7, `--expect-sha` refusal | CLOSED | `n_select.py:57,82-92,125-140`; my 20-row duplicate sheet exits 2 | - `C:/tmp/profgen/causal/review_causal_364_v32.md:43`

### N1 - Critical: the 120 us realized cap is a note, not a verdict - `C:/tmp/profgen/causal/review_causal_364_v32.md:47`

`report_causal.py:188-190` prints "bar_g %.1f > 120: the cell could not have resolved (6.2)" and leaves the status alone. Design 9.1:1151 is mandatory: "realized cap: bar_g > 120 us -> NOT RESOLVED whatever the contrast". Repro: `python report_causal.py units_bar292.jsonl` (18 S2 units, p50 g = 0/600 split, h = ±1) exits 0 and prints `J3 p50 18 300.0 300.0 308.7 ... 292.1 - RESOLVED+` with the "could not have resolved" note underneath. A report can therefore record a status the pre-registration forbids, and the two lines contradict each other. Fix: after `verdict()`, if `v["bar"] > BAR_G_CAP` set `status = "NOT RESOLVED (cap)"` before any padding label; add a selftest with `g = [0,600]*9`. - `C:/tmp/profgen/causal/review_causal_364_v32.md:49`

### N2 - Major: M4 survives verbatim, and the record says it was fixed - `C:/tmp/profgen/causal/review_causal_364_v32.md:51`

Design 6.2:901: "too large, it costs time and nothing else." Design 11.4:1343-1346: "The converse error ... costs rows and nothing else. Neither direction can manufacture a verdict..." Both are false once K is the screen's choice: 9.5:1235-1240 says "a narrower bar can turn a boundary cell into RESOLVED" and 9.1:1159-1161 says the planning rule chooses `K_u`. Verification:195-198 claims "FIXED. Both occurrences 6.2 and 11.4 are replaced"; the text at both coordinates is the v3.1 text (review v3.1:75-77 quotes the same sentences). This is a false claim in the record plus a self-contradiction inside the design. Fix: replace both sentences with 9.5's statement, and correct verification §3. - `C:/tmp/profgen/causal/review_causal_364_v32.md:53`

### N3 - Major: 12.1's restart count is not the one the runner prices - `C:/tmp/profgen/causal/review_causal_364_v32.md:55`

12.1:1373-1384 defines one event as "one server start, one pressure start, or one pressure stop" and lands at 247 = 2+36+72+3+12+24+2+96 (S3 36 pressure, I3 12, P4 32). `run_causal.py:289` gives P4 `pressure: 16`; `counts_table` (`run_causal.py:400-414`) prices `events = starts + pressure` and prints "pressure starts", so its base is 173 + 40 = 213 events, 53.25 min, 333.4 min = 5 h 33 - pinned in the selftest at `run_causal.py:1059-1063`. The design's own rule applied to that schedule gives 173 starts + 80 pressure events = 253, 63.25 min, 343.4 min = 5 h 43; excluding the pilot's six server starts gives exactly 247 and 341.9 min = 5 h 42, but 12.1's row budget includes the pilot's 58 rows, so excluding its restarts is inconsistent. The variants diverge the same way: +36 events in 12.1 versus +30 in the runner (S3/I3 pressure rises by `n//2`, not `2*(n//2)`), so 6 h 02 / 6 h 25 / 6 h 45 in the design versus 5 h 52 / 6 h 15 / 6 h 34 from `counts_table`. `validate_plan` (`run_causal.py:295-330`) never checks events or minutes, so the design's cost line is unenforced. Fix: choose one event definition; make 12.1 and `counts_table` print the same total and the same variant increments, and have `validate_plan` compare them. - `C:/tmp/profgen/causal/review_causal_364_v32.md:57`

### N4 - Major: a co-movement decision is printed on an INVALID cell - `C:/tmp/profgen/causal/review_causal_364_v32.md:59`

10.2:1274 says a failed null gate may not yield "a verdict with a caveat". `report_causal.py:226-238` computes `comove()` regardless of `v["status"]` and then appends "g is INVALID at the null gate; the decision takes no verdict (10.2)". Repro: `python report_causal.py units_invalid_g2.jsonl` exits 0 and prints `-> CONSISTENT-C_out` followed by that note. The decision line is the machine-readable claim; the note contradicts it. Fix: when the g cell is INVALID, print "no decision (10.2)" and skip `comove`, as 9.3 does for VOID. - `C:/tmp/profgen/causal/review_causal_364_v32.md:61`

### N5 - Minor: the padding label is not the honest condition for the median clause - `C:/tmp/profgen/causal/review_causal_364_v32.md:63`

`report_causal.py:102-106` labels a resolution only when `abs(mean_g) < bar@K_plan`. Design 9.5:1238-1240 and verification:218-224 call that "the honest condition" ("one that would not have resolved at the baseline"). It is not: a cell can fail the median clause at K = 18 and pass it at K = 24 with `|mean| >= bar18`, so padding caused the resolution and no label is printed. Repro: `python report_causal.py units_median_edge.jsonl` (24 S2 units: 13 at 1.35, 11 at 11.35, h = ±1) exits 0 with `J3 p50 24 5.9 1.4 5.1 1.0 ... 2.5 2.9 RESOLVED+`; at K = 18 the same sd/median gives `bar18/2 = 1.474` and median 1.35, so the baseline would be NOT RESOLVED. The selftest (report_causal.py:302-315) pins only mean-margin cases. Fix: label when `abs(mean_g) < b18 or abs(median_g) < b18/2`, and pin this case. - `C:/tmp/profgen/causal/review_causal_364_v32.md:65`

### N6 - Minor: `report_causal` pins no unit count per family - `C:/tmp/profgen/causal/review_causal_364_v32.md:67`

`report_causal.py:142-155` takes `K = len(g)` and never checks it against 9.1's K_u = 18/24 or 9.2's K_Q = 6/12. Repro: `python report_causal.py units_unequalK.jsonl` (one S3 unit removed) exits 0 and prints `J4 p50 17 ... RESOLVED+` with no refusal. `join_ledger` refuses a short rep set inside a sub-block (`join_ledger.py:233-237`) but cannot know that a whole sub-block pair is missing, so nothing in the chain catches a lost cell. A short K widens the bar (conservative), but a file with extra or mismatched units narrows it. Fix: refuse a clean cell whose K is not 18 or 24, and an internal cell whose K is not 6 or 12. - `C:/tmp/profgen/causal/review_causal_364_v32.md:69`

### N7 - Minor: the 205 -> 247 revision arithmetic does not add up - `C:/tmp/profgen/causal/review_causal_364_v32.md:71`

12.1:1383-1384 says v3.1 "priced P4's 16 J4 sub-blocks as 16 events and I3's as none; the 26 events v3.2 adds are exactly that shortfall". v3.1's own itemisation (v31:1274) prices P4 at 64 (no pressure) and I3 at 12 (server starts only, no pressure), plus two "session starts". 205 = 2+36+72+3+12+12+2+64+2 and 247 = 2+36+72+3+12+24+2+96, so v3.2 adds 42 (P4 +32, I3 +12, session starts -2), not 26. Verification §4 m4 says 205 was short by "P4's 16 x 2 and I3's 6 x 2" = 44, which would give 249. Fix: state the delta as +42 and name the removed two session starts; correct verification §4. - `C:/tmp/profgen/causal/review_causal_364_v32.md:73`

### N8 - Minor: a changed tool set crashes `moved_fields` - `C:/tmp/profgen/causal/review_causal_364_v32.md:75`

`run_causal.py:461-469` indexes `frozen[group][name]` for every current name. A tool added to `ARTIFACTS` after freeze raises `KeyError` instead of a labelled refusal. Scratch repro (copy of the module imported, synthetic dicts): `moved_fields(base, now_with_extra_tool)` -> `KeyError 'z'`, exit 1 traceback. The same call with one changed hash correctly returns `['tools/x sha256 moved']`. Fix: treat a name absent from the frozen identity as moved. - `C:/tmp/profgen/causal/review_causal_364_v32.md:77`

### N9 - Minor: "five sheet-shape refusals" is four refusals and one acceptance - `C:/tmp/profgen/causal/review_causal_364_v32.md:79`

Verification:73 and design:1476 both say the selftest has "five sheet-shape refusals". `n_select.py:283-303` runs four `_refusal` cases (19 rows, unexpected row, df 6, df 8) plus one successful parse. The total 18 is correct; the composition sentence is not. Fix the wording to "four refusals and one acceptance". - `C:/tmp/profgen/causal/review_causal_364_v32.md:81`

### Arithmetic - `C:/tmp/profgen/causal/review_causal_364_v32.md:83`

Leftover v3.1 figures: "5 h 35", "6 h 18" and "18 minutes" do not occur. "205" occurs only at 176 as a labelled v3.1 history and at 205.7 as a switch point; "221" only as the frozen block's 221 written rows and as table values 221.8/221.1; "51 min" only as the per-session row time and as the labelled v3.1 history. Formula restatements: 0.6:215 writes `pred(n,x) = t(K-1) x D / sqrt(K)` without the alpha argument; 6.2:800 writes it in full. Same form, no conflict. `K` is no longer overloaded in the design (9.1 `K_u`, 9.2 `K_Q`, 826 `K_f`), but see N6 for the tools. The padding label is worded identically in 9.5, the `report_causal` docstring and verification §4 - and is not the honest condition (N5). - `C:/tmp/profgen/causal/review_causal_364_v32.md:104`

### Tools and selftests - `C:/tmp/profgen/causal/review_causal_364_v32.md:106`

All six selftests exit 0 with the claimed counts: n_rule 56, n_select 18, icc_check 10, join_ledger 25, report_causal 20, run_causal 66. Shipped dry runs: `n_select sheet_ref` exit 0 (n = 36, bar_g_plan 118.8); `sheet_halt` exit 3 (`X_u 226.3, pred(48) 132.0 > 120`); `sheet_lowdf` exit 4; `--expect-sha` wrong exits 2; `join_ledger` good dump exit 0, `dump_server_desync` exit 3 (`closure 500.0 ns > 100`); `report_causal units_ref` exit 0; `icc_check` prints `MATCHES`, 221 written / 216 entering; `run_causal --check` exit 2 naming six missing binaries. - `C:/tmp/profgen/causal/review_causal_364_v32.md:108`

My adversarial inputs (`C:\tmp\review-causal-v32\`, tools unmodified): (a) 20-row sheet with one duplicate and one missing condition -> exit 2, `duplicate row: (0, 'J3@1000', 'd')`; (b) dump with `rw_mismatch` removed -> exit 3, `(3902, 7): no rw_mismatch counter`, `r12.ok false`; (c) units with unequal K -> accepted, N6; (d) units with bar 292.1 -> RESOLVED+, N1; (e) median-edge units -> unlabelled, N5; (f) INVALID g -> CONSISTENT printed, N4. Scratch mutant: `n_rule_mut.py` with `lag1=0.0` defaulted on `realized_bar` -> `--selftest` exit 5, one MISMATCH, `realized_bar refuses an omitted lag-1 -> False (want True)`. The pinnings I attacked are therefore real, not prose. - `C:/tmp/profgen/causal/review_causal_364_v32.md:110`

### What this review does not establish - `C:/tmp/profgen/causal/review_causal_364_v32.md:112`

No phase row, build, server, loader or resume was run, so nothing here is a measurement of Aether or Actix, and the cost figures remain estimates. I did not run the author's 56-mutant sweep (`mutants_causal.py`) or `run_causal.py --plan`/`--resume`; the resume/identity finding (N8) is a scratch import of a copy, not a resumed block. Repository coordinates under `C:\Users\hamza\Desktop` (for example design 1.1's `app.rs` references) were not inspected, so I cannot confirm or refute them. I read the frozen noise data only through `icc_check`; I did not re-derive its 216-row selection. The findings above are read-only defects in the design and tools; whether the fixed design would attribute the observed p50 gap is outside this review. - `C:/tmp/profgen/causal/review_causal_364_v32.md:114`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 2 |
| Hashes | 5 | 1 |
| Findings from the first review | 26 | 16 |
| New findings | 45 | 0 |
| N1 - Critical: the 120 us realized cap is a note, not a verdict | 47 | 1 |
| N2 - Major: M4 survives verbatim, and the record says it was fixed | 51 | 1 |
| N3 - Major: 12.1's restart count is not the one the runner prices | 55 | 1 |
| N4 - Major: a co-movement decision is printed on an INVALID cell | 59 | 1 |
| N5 - Minor: the padding label is not the honest condition for the median clause | 63 | 1 |
| N6 - Minor: `report_causal` pins no unit count per family | 67 | 1 |
| N7 - Minor: the 205 -> 247 revision arithmetic does not add up | 71 | 1 |
| N8 - Minor: a changed tool set crashes `moved_fields` | 75 | 1 |
| N9 - Minor: "five sheet-shape refusals" is four refusals and one acceptance | 79 | 1 |
| Arithmetic | 83 | 1 |
| Tools and selftests | 106 | 2 |
| What this review does not establish | 112 | 1 |

per-file cap: 577 quoted decision lines

