# Verification record - causal phase #364, pre-registration v3.1

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v31.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 18.3 KiB, 330 line(s), sha256 `14a965f2d1a2`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: tool-level verification of `design_causal_364_v31.md`, run on this box on 2026-11-16. **No hardware measurement was performed and nothing was built.** Every number below is either printed by one of the four hashed tools or is hand arithmetic on those printed numbers. The phase is not frozen, and no row may run before the owner's separate execution order. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:3`

## Headings

- # Verification record - causal phase #364, pre-registration v3.1
- ## 1. Artifacts, as verified
- ## 2. Reproduction
- ## 3. Point 1 - ICC and `c`
- ## 4. Point 2 - P4 and the degrees of freedom
- ## 5. Point 3 - 0.75, the 120 cap, and 150
- ## 6. Point 4 - the review request
- ## 7. The rule, end to end
- ## 8. Rows and cost, re-derived
- ## 9. What v3 stated and v3.1 withdraws
- ## 10. Twin audit - where a planning input could still reach a verdict
- ## 11. What this verification does not establish

## Key lines (verbatim)

- [decision] Frozen input, read only: `C:/tmp/profgen/pair_noise/rows.jsonl`, sha256 `9a0f9635a8fd63ff421bfc9942be416f8fb6468f5bc4c3bd224c72ecaf9d0746` (221 rows written, 216 enter). `icc_check.py` refuses the file if that hash moves; the run below printed MATCHES. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:25`
- [decision] python n_rule.py                     # the rule, the reference table, the boundaries python n_select.py --selftest        # 12 assertions, exit 0 on pass python n_select.py dryrun/sheet_ref.csv    # exit 0  -> n_clean 36, n_internal 12 python n_select.py dryrun/sheet_halt.csv   # exit 3  -> halt python n_select.py dryrun/sheet_lowdf.csv  # exit 4  -> df below 7 refused python icc_check.py                  # sha256 guard + the frozen-data tables - `C:/tmp/profgen/causal/verification_causal_364_v31.md:39`
- [decision] **Source.** The schedule itself (6.1, 8.2) and `n_select.py`'s sheet contract, which carries one row per condition x quantity with that condition's own `df`; `MIN_DF = 7` refuses anything lower. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:112`
- [decision] P4 totals: **384 recorded / 256 usable / 128 excluded / 64 restarts**, 384 x 9.45 s = 60.5 min. The refuses-df-below-7 path was exercised live: - `C:/tmp/profgen/causal/verification_causal_364_v31.md:124`
- [verdict] `n_select.py --selftest` (12 assertions, exit 0): - `C:/tmp/profgen/causal/verification_causal_364_v31.md:222`
- [verdict] `sheet_ref.csv` (sd 102.3, df 7 in every row) -> `n_clean = 36`, `bar_g_plan = 118.8`, `n_internal = 12`, exit 0. Note that the clean step decides over **all four** cells (d and n for J3 and J4): the rule is applied to the block, not to the median cell. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:243`

## Decision coverage (verbatim)

### Verification record - causal phase #364, pre-registration v3.1 - `C:/tmp/profgen/causal/verification_causal_364_v31.md:1`

Status: tool-level verification of `design_causal_364_v31.md`, run on this box on 2026-11-16.
**No hardware measurement was performed and nothing was built.** Every number below is either
printed by one of the four hashed tools or is hand arithmetic on those printed numbers. The phase
is not frozen, and no row may run before the owner's separate execution order. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:3`

This file is the long form of the design's 0.6: for each of the owner's four points, the claim,
the equation, the data source, the calculation and the result, with the tool output quoted. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:8`

### 1. Artifacts, as verified - `C:/tmp/profgen/causal/verification_causal_364_v31.md:13`

| artifact | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:15`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v31.md:16`

| `design_causal_364_v31.md` | 1,438 | 97,948 | `1f177d4c98e106553f4598e4b4521c1aa87321f76183eed40d2ad2332d7c8110` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:17`

| `n_rule.py` | 278 | 11,536 | `426df3e9f623890a0931f17838da24b278ee770ff9d580f3b6e503506845e5a0` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:18`

| `n_select.py` | 219 | 9,755 | `435f49d35e0187b310c1cd9abcb59f36d032891b2c46e169817e8703acd9fdb8` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:19`

| `icc_check.py` | 133 | 6,715 | `55b2d0ca3464c6e0b1f582aa3910ba6863a66fa109dd42d417c805fae5254975` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:20`

| `dryrun/sheet_ref.csv` | - | 468 | `9d9ce0ece6715adf78662c9520fb3cd26ad87ad1903c539024b106702c48cd3b` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:21`

| `dryrun/sheet_halt.csv` | - | 468 | `81e8ff91ac3218813853423e2bb305515cb1f651152a9e34f62602212d179371` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:22`

| `dryrun/sheet_lowdf.csv` | - | 198 | `023a2bba0b480df0df32822dea0973d19e981af8c5019fc869350056f7025f25` | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:23`

Frozen input, read only: `C:/tmp/profgen/pair_noise/rows.jsonl`,
sha256 `9a0f9635a8fd63ff421bfc9942be416f8fb6468f5bc4c3bd224c72ecaf9d0746` (221 rows written,
216 enter). `icc_check.py` refuses the file if that hash moves; the run below printed MATCHES. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:25`

Superseded, untouched, on disk: `design_causal_364.md` (502 lines, 31,608 bytes,
`5b6d1c6c…`), `design_causal_364_v2.md` (1,007 / 65,754, `8dc1e9f0…`), `design_causal_364_v3.md`
(1,225 / 81,416, `d46e4b85975d58d1f693e13d2afe6f1c515261f0ddfbf03303d6fbf599ab7a34`),
`review_causal_364.md` (429 / 25,499, `732f2308…`), `verification_causal_364_v2.md`
(288 / 17,019, `8cdbda7b…`), `verification_causal_364_v3.md` (400 / 24,353, `26402736…`). - `C:/tmp/profgen/causal/verification_causal_364_v31.md:29`

### 2. Reproduction - `C:/tmp/profgen/causal/verification_causal_364_v31.md:35`

Four commands, in `C:/tmp/profgen/causal/`, Python 3 only (no third-party packages): - `C:/tmp/profgen/causal/verification_causal_364_v31.md:37`

    python n_rule.py                     # the rule, the reference table, the boundaries
    python n_select.py --selftest        # 12 assertions, exit 0 on pass
    python n_select.py dryrun/sheet_ref.csv    # exit 0  -> n_clean 36, n_internal 12
    python n_select.py dryrun/sheet_halt.csv   # exit 3  -> halt
    python n_select.py dryrun/sheet_lowdf.csv  # exit 4  -> df below 7 refused
    python icc_check.py                  # sha256 guard + the frozen-data tables - `C:/tmp/profgen/causal/verification_causal_364_v31.md:39`

Expected output of each is quoted in sections 3-7. Any difference from this file is a defect in
one of the two, and the review should treat it as one. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:46`

### 3. Point 1 - ICC and `c` - `C:/tmp/profgen/causal/verification_causal_364_v31.md:51`

**Claim.** In v3 an assumed within-pair correlation entered the choice of n through
`c = sqrt((RHO_MAX + (1-RHO_MAX)/m))`. In v3.1 no correlation estimate enters the rule at all:
P4 measures the sd of the analysis unit, and the fallback guard is a drift factor that can only
widen a bar. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:53`

**Equation.** v3: `sd_u <= c * sd_rep`, m = 2, RHO_MAX = 0.30 -> c = 0.8062. v3.1:
`X_u = sqrt(sd_u,J^2 + sd_u,0^2)` with both terms measured at the unit level;
`RSE = sqrt(sd_J^4 + sd_0^4) / (sqrt(2*7) * X_u^2)`; `X_hi = X_u (1 + RSE)`;
`pred(n,x) = t(1 - 0.0125, K-1) * x * D / sqrt(K)`; `D = sqrt(1 + 2*0.21) = 1.1916`. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:58`

**Source.** `icc_check.py` on the frozen block; `n_rule.py` for the constants, the t quantiles,
`rse_x`, `x_padded`, `bar_plan`. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:63`

**Calculation - what 0.458 would do.** If the within-pair correlation were the c8 reading 0.458,
the c64 pair sd would be `154.0 * sqrt(1.458/2) = 131.5` (equivalently `c = sqrt((1+0.458)/2) =
0.8538`), `X_u = sqrt(2)*131.5 = 186.0`, and `pred(48) = 0.58333 * 186.0 = 108.5`, inside the
120 cap. Printed by `n_rule.py`'s last three rows: - `C:/tmp/profgen/causal/verification_causal_364_v31.md:66`

**Result.** The worst correlation this box has shown (0.458) costs the block 12 more units
(n = 48) and about 18 minutes; it does not cost capability, because pred(48) = 108.5 is inside
the cap. The only way the correlation can make the *plan* pessimistic enough to halt is
`X_u > 205.7`, i.e. `sd_pair > 145.5`, i.e. `c > 0.9445`, i.e. **rho > 0.78** at the frozen c64
rep sd - 1.7x the worst measured value. And because no gate, null test or decision reads `c`,
`X_u` or the padded input, even that halt would be a lost phase, not a false claim. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:77`

**ICC's role and its limits.** Its role: it is the measurement that found the v2 defect (36 rows
counted as 36 units), and it remains a descriptive reference. Its limits: one frozen block, 36
reps, one restart, no per-pair restarts; c8 reads 0.458 while c64 reads 0.000, so a single value
does not characterise "the box"; and the pair-scale lag-1 has se ~0.24 at 18 pairs, which is why
the realized guard is `sqrt(max(1, 1 + 2*rho1))` - a factor that cannot shrink a bar. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:84`

The frozen pair-scale table, as printed (`icc_check.py`): - `C:/tmp/profgen/causal/verification_causal_364_v31.md:90`

### 4. Point 2 - P4 and the degrees of freedom - `C:/tmp/profgen/causal/verification_causal_364_v31.md:103`

**Result.** df 7 is now 8 unit values minus 1, and each value comes from its own restart. The
scope is stated in 6.1: this is the df of the *screen's own* sampling error (8 restarts inside one
session are separable but not independent), used only to pad `X_u` upward; it is not a
certificate for the block's df, which is K - 1 on the block's own 18 or 24 unit values (9.1).
v3's defect was a nominal df; v3.1's is a measured one with a stated purpose. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:133`

### 5. Point 3 - 0.75, the 120 cap, and 150 - `C:/tmp/profgen/causal/verification_causal_364_v31.md:139`

**Result, and each condition's job.** 120 (`BAR_G_MAX`) is the F1 capability cap: the widest
contrast bar at which an intervention's response is still readable against the effect class; it is
enforced on the padded planning bar and again on every realized cell (9.1), and it is the halt
threshold. 0.75 (`BAR_Q_FRACTION`) is the F2 sizing rule: it keeps the internal bar from
dominating the co-movement threshold; it is enforced on the planned internal bar (6.2) and never
on the gap. 150 is the realized ceiling on `bar_mix` and the reason 120 rather than a wish: with
120 and no 0.75 a 120/120 mix would reach 170; with 0.75 and no 120 the mix would be unbounded.
140.85 appears in no tool and no table. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:166`

### 6. Point 4 - the review request - `C:/tmp/profgen/causal/verification_causal_364_v31.md:177`

Answered in 0.6 and 13. The brief is written there, and this file is the material it asks the
reviewer to check: the tool output of sections 3-5 and 7, the row and cost arithmetic of section
8, and the withdrawal list of section 9. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:179`

### 7. The rule, end to end - `C:/tmp/profgen/causal/verification_causal_364_v31.md:185`

The three dry-run sheets, verbatim results: - `C:/tmp/profgen/causal/verification_causal_364_v31.md:241`

* `sheet_ref.csv` (sd 102.3, df 7 in every row) -> `n_clean = 36`, `bar_g_plan = 118.8`,
  `n_internal = 12`, exit 0. Note that the clean step decides over **all four** cells (d and n for
  J3 and J4): the rule is applied to the block, not to the median cell. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:243`

* `sheet_halt.csv` (sd 160.0) -> `X_u = 226.3`, `pred(48) = 132.0 > 120`, exit 3, and no
  internal n is issued. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:246`

* `sheet_lowdf.csv` (one df = 6) -> exit 4 before any choice is printed. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:248`

### 8. Rows and cost, re-derived - `C:/tmp/profgen/causal/verification_causal_364_v31.md:252`

Phase rows (8.2): family block 924 recorded / 673 usable; P4 384 / 256; **phase 1,308 / 929**;
plus pilot 58 -> **1,366 / 987**. Exclusions 1,308 - 929 = **379** = 6 + 108 + 108 + 3 + 12 + 12 - `C:/tmp/profgen/causal/verification_causal_364_v31.md:254`

+ 2 + 96 + 32. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:256`

Restarts: 2 (S1) + 36 (S2) + 36 + 36 (S3) + 3 (I1) + 12 (I2) + 12 (I3) + 2 (I4) + 64 (P4) + 2
session starts = **205** at ~15 s = 51.3 min. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:258`

Cost at 9.45 s/row and a 65 min ruler phase: - `C:/tmp/profgen/causal/verification_causal_364_v31.md:261`

| case | rows | row time | restarts | total | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:263`

|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v31.md:264`

| base | 1,366 | 215.1 min | 51.3 | 331.4 min = **5 h 31** | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:265`

| n_internal 24 | 1,438 | 226.5 | 57.3 (229) | 348.8 = **5 h 49** | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:266`

| n_clean 48 | 1,582 | 249.2 | 60.3 (241) | 374.5 = **6 h 14** | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:267`

| both | 1,654 | 260.5 | 66.3 (265) | 391.8 = **6 h 32** | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:268`

The delta against v3 (1,174 rows, 4 h 53) is 192 rows and 38 min: 192 x 9.45 = 30.2 min plus
32 additional restarts at 15 s = 8 min. Against v2's 960 block rows the v3.1 block is +348 =
+192 (P4) + 108 (S2/S3) + 36 (I2/I3) + 12 (P2's corrected 20 rows), and the pilot's 58 rows sit
inside the total where v2 left 52 outside. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:270`

## 9. What v3 stated and v3.1 withdraws - `C:/tmp/profgen/causal/verification_causal_364_v31.md:277`

| v3 | why it was wrong | v3.1 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:279`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v31.md:280`

| `RHO_MAX = 0.30` with `c = 0.8062` | a planning correlation below a measured value on the same box (0.458 at c8) is not a bound, and P4's df 7 was nominal | withdrawn; P4 measures the unit sd (8 values, df 7); no correlation estimate in the rule | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:281`

| 10% tie-break between n = 36 and 48 | an arbitrary constant standing in for the screen's own precision | replaced by the screen's delta-method RSE at df 7, applied asymmetrically (padding may add rows, never halt) | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:282`

| P4 = 4 sub-blocks x 3 reps, 192 rows | 4 unit values, df 3, and the screen's unit differed from the block's | P4 = 8 sub-blocks x 3 reps, 384 rows, 8 unit values, df 7, the same unit as the block | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:283`

| reference bar 101.7 us at K = 18 | built on `c` at `RHO_MAX` | 99.9 us realized projection at K = 18 (measured pair sd + drift guard); 118.8 planned (padded) | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:284`

| bar_mix 127.2 us at the reference | followed from 101.7 | 148.4 us at the screened bar, 150.0 at the cap; the realized value at the measured scale is ~124.9, but the ceiling is 150 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:285`

| `X` switch points 256.9 / 304.1 (231.2 / 273.7 with the tie-break) | computed on the v3 formula | `X_u` 146.2 (n 36 -> 48) and 205.7 (halt) | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:286`

| phase 1,116 / 801, exclusions 315, P4 192 / 128, restarts 173 | P4 at half the sub-blocks | 1,308 / 929, exclusions 379, P4 384 / 256, restarts 205 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:287`

| base cost 4 h 53 | same | 5 h 31; n = 48 costs 6 h 14 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:288`

None of the withdrawn items is deleted from the record: v3 and its verification stay on disk with
their hashes, and 0.5 states that they were superseded. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:290`

### 10. Twin audit - where a planning input could still reach a verdict - `C:/tmp/profgen/causal/verification_causal_364_v31.md:295`

The owner's warning was that a fix in one place can leave the same defect in another. Each place
a number enters a decision was checked against v3.1: - `C:/tmp/profgen/causal/verification_causal_364_v31.md:297`

| place | reads a planning input? | evidence | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:300`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v31.md:301`

| F1 verdict (9.1) | no - `bar_g` is `t(K-1) * sd(g_u)/sqrt(K)` on the block's own units | 9.1, and the null gate uses the same realized bar | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:302`

| F2 verdict (9.2) | no - `bar_Q` from the block's own paired differences | 9.2 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:303`

| co-movement (9.3) | no - `bar_mix` composes the two realized bars | 9.3 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:304`

| realized drift guard (9.1, 9.2) | no - it reads the block's own lag-1 and `max(1, ...)` cannot shrink | `realized_bar` in n_rule.py | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:305`

| n choice (6.2) | yes, by design - the screen's padded input, and only it | n_select.py; the padded input can add rows, never halt | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:306`

| internal n (6.2) | yes - conditioned on the planned `bar_g`, and only for sizing rows | n_select.py's `requires` line | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:307`

| halt (6.2) | yes - a point estimate whose n = 48 bar exceeds 120 | sheet_halt.csv, exit 3 | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:308`

| ICC (`icc_check.py`) | no - it is not read by any tool that decides | 12.2; no import of it in n_rule/n_select | - `C:/tmp/profgen/causal/verification_causal_364_v31.md:309`

Two residual exposures, stated rather than fixed: `D` uses the reference lag-1 0.21 rather than a
measured-at-block value (the realized guard uses the block's own), and the switch point at 146.2
is close enough to the measured scale that a one-sigma screen can move the choice from 36 to 48 -
which is why 6.2 prices 48 as the planning expectation. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:311`

### 11. What this verification does not establish - `C:/tmp/profgen/causal/verification_causal_364_v31.md:318`

* No measurement. P4's sds are unknown; every figure here is arithmetic on a frozen *reference*
  block, and 6.2's table is a capability statement, not a prediction of this phase's numbers. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:320`

* The screen's df 7 describes 8 restarts inside one session; it is not evidence that the block's
  18 or 24 units are free of longer-period drift. 11.4 states the consequence (a wider realized
  bar, never a false resolution). - `C:/tmp/profgen/causal/verification_causal_364_v31.md:322`

* The pair-scale lag-1 has se ~0.24 at 18 pairs. The guard is one-sided by construction, so a
  wrong value costs rows, not truth. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:325`

* `icc_check.py` reads a block with one restart; it cannot reproduce this phase's per-pair
  schedule, and it is not used as if it could. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:327`

* Gates R0-R15, G8 and the ledger tiling are design text only; none of them was executed here.
  The phase remains unfrozen and unbuilt, and no row is authorised by this file. - `C:/tmp/profgen/causal/verification_causal_364_v31.md:329`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification record - causal phase #364, pre-registration v3.1 | 1 | 6 |
| 1. Artifacts, as verified | 13 | 17 |
| 2. Reproduction | 35 | 9 |
| 3. Point 1 - ICC and `c` | 51 | 26 |
| 4. Point 2 - P4 and the degrees of freedom | 103 | 5 |
| 5. Point 3 - 0.75, the 120 cap, and 150 | 139 | 8 |
| 6. Point 4 - the review request | 177 | 3 |
| 7. The rule, end to end | 185 | 7 |
| 8. Rows and cost, re-derived | 252 | 16 |
| 9. What v3 stated and v3.1 withdraws | 277 | 12 |
| 10. Twin audit - where a planning input could still reach a verdict | 295 | 16 |
| 11. What this verification does not establish | 318 | 11 |

per-file cap: 577 quoted decision lines

