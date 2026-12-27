# Independent review - causal phase #364, pre-registration v3.1

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/review_causal_364_v31.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 22.4 KiB, 377 line(s), sha256 `8af70f9a9323`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- Reviewer: independent; has not seen the discussion that produced v3.1. Subject: `C:/tmp/profgen/causal/design_causal_364_v31.md` (1,438 lines, sha256 `1f177d4c…c8110`, verified), `verification_causal_364_v31.md`, the three tools, the three dry-run sheets, the frozen noise block, and the repository coordinates the design cites. Nothing was built, no server started, no benchmark run. Only `python -B` on the three tools, plus one tamper experiment on a **copy** of `rows.jsonl` in `C:/tmp/revtmp/` (original untouched, hash re-verified after the experiment). - `C:/tmp/profgen/causal/review_causal_364_v31.md:3`

## Headings

- ## Verdict
- ## 1. The decision structure
- ## 2. Can an assumed / planned / reference quantity move a pass/fail outcome?
- ## 3. Independent arithmetic (the four chains asked for, plus six)
- ## 4. The frozen-data guard
- ## 5. Reproduction of the verification record
- ## 6. Executability
- ## 7. Inverse risk: could a defect exonerate Aether?
- ## 8. The four owner points, and withdrawn v3 material
- ## Findings
- ### Critical
- ### Major
- ### Minor
- ## Claims verified as true

## Key lines (verbatim)

- [decision] So the file is accepted and its estimates move (c8 `d` lag-1 0.324 → 0.336, ICC 0.458 → 0.487). The claim in `12.2:1325-1326` ("refusing the file if its sha256 moved") and in the verification record (`verification…v31.md:27`, "`icc_check.py` refuses the file if that hash moves") is false. **No other tool reads `rows.jsonl`** (`grep -rln "rows.jsonl" *.py` → `icc_check.py` only), so there is no second unguarded reader — there is exactly one reader, and it is unguarded. - `C:/tmp/profgen/causal/review_causal_364_v31.md:156`
- [decision] **The halt is the soft exit.** `n_select.py` exits 3 when `pred(48) > 120`, and it does so on the *worst* of the four clean cells. The design argues a halt "requires rho > 0.78" (0.6:202-208), but that argument is conditional on the frozen block's rep sd (154) via `sd_pair = sd_rep*sqrt((1+rho)/2)`. P4 measures `sd_u` directly, in two conditions this box has never measured (1000 req/s; 3000 req/s pinned). If either is intrinsically noisier than the frozen 3000 req/s unpinned block, the halt can fire with no correlation involved — after ~70 min, with no causal answer and no run. The design prices only the n = 48 branch, not this one. That is the largest unquantified outcome in the plan. - `C:/tmp/profgen/causal/review_causal_364_v31.md:225`
- [decision] **P4 and df — answered in structure, overstated in prose.** 8 sub-blocks x 3 reps x 1 excluded → 8 unit values → df 7 is arithmetically right and `n_select.py` refuses df < 7 (verified). But 6.1:686-688 ("the same quantity the block's K unit values measure") is not literally true: P4's unit is a *within-condition* mean of 2 `d` values, the block's is a *cross-condition* mean of 2 `g` values, and 6.2:744 itself calls `X_u` "a planning bound, not an exact planning sd" because `Cov_process` is unmeasured. Two sections of the same document disagree about the central claim of the revision. - `C:/tmp/profgen/causal/review_causal_364_v31.md:257`
- [decision] **Withdrawn v3 material driving a live number: no.** `RHO_MAX`, `c`, `101.7`, `127.2`, `256.9` do not appear in any executable path. The only assumed correlations that still produce printed `n` values are 6.2's rows 6-8 (`n_rule.py:239-241`, via `unit_sd_from_rep`, docstring "Display only"), which are labelled descriptive and consumed by nothing. - `C:/tmp/profgen/causal/review_causal_364_v31.md:268`
- [number] **m2 - `K` denotes both the test count and the unit count.** `9.1:1102` (K = 2 tests), `9.2:1115` (K = 6 tests *and* 6 units), `9.3:1133` (K = 2), vs `9.1:1082` (K = 18 units). *Fix:* rename the family count. - `C:/tmp/profgen/causal/review_causal_364_v31.md:315`
- [verdict] `n_select.py --selftest`: 12 checks, exit 0. All three dry-run sheets produce the claimed exits (0 / 3 / 4) and the claimed numbers; a clean-only sheet exits 2, not 0. - `C:/tmp/profgen/causal/review_causal_364_v31.md:358`

## Decision coverage (verbatim)

### Independent review - causal phase #364, pre-registration v3.1 - `C:/tmp/profgen/causal/review_causal_364_v31.md:1`

Reviewer: independent; has not seen the discussion that produced v3.1.
Subject: `C:/tmp/profgen/causal/design_causal_364_v31.md` (1,438 lines, sha256
`1f177d4c…c8110`, verified), `verification_causal_364_v31.md`, the three tools, the three dry-run
sheets, the frozen noise block, and the repository coordinates the design cites.
Nothing was built, no server started, no benchmark run. Only `python -B` on the three tools, plus
one tamper experiment on a **copy** of `rows.jsonl` in `C:/tmp/revtmp/` (original untouched,
hash re-verified after the experiment). - `C:/tmp/profgen/causal/review_causal_364_v31.md:3`

### Verdict - `C:/tmp/profgen/causal/review_causal_364_v31.md:13`

**SHOULD-FIX.** - `C:/tmp/profgen/causal/review_causal_364_v31.md:15`

The core of the v3.1 answer holds: I could not find a pass/fail rule whose *value* is an assumed
or reference quantity. Every bar that decides anything is computed from the block's own unit
values, and the only planning channel that survives is the sample size `K`. But freezing today
would freeze three defects that matter: a frozen-data guard the record says exists and does not
(`icc_check.py` prints a mismatch and carries on), a realized-bar formula stated two incompatible
ways in the two sections that define it (9.1 omits the only serial-dependence guard that 6.2 and
12.2 require), and a safety factor that is off by default in code (`realized_bar(..., lag1=0.0)`).
Each is a one-line fix and none requires redesign or re-measurement. With those three closed the
design is safe to execute; without them the frozen artifact contains a false control claim and an
ambiguous verdict threshold. - `C:/tmp/profgen/causal/review_causal_364_v31.md:17`

## 1. The decision structure - `C:/tmp/profgen/causal/review_causal_364_v31.md:30`

| rule | decides | consumes | executable? | - `C:/tmp/profgen/causal/review_causal_364_v31.md:32`

|---|---|---|---| - `C:/tmp/profgen/causal/review_causal_364_v31.md:33`

| **P4 screen** (6.1) | 20 per-condition unit sds, df 7 | 384 rows, 8 sub-blocks x 3 reps per condition | schedule only; the tool that reduces the dump to the sheet does not exist | - `C:/tmp/profgen/causal/review_causal_364_v31.md:34`

| **n choice** (6.2) | `n_clean` in {36, 48, halt}, `n_internal` in {12, 24, halt}, `bar_g_plan` | sheet `probe,condition,quantity,sd_us,df`; `LAG1_REF`, `DF_SCREEN`, `BAR_G_MAX`, `BAR_Q_FRACTION` | yes: `n_rule.py` + `n_select.py`, exit 0/3/4 verified | - `C:/tmp/profgen/causal/review_causal_364_v31.md:35`

| **null gate** (9.1) | cell/contrast INVALID | `mean_u h`, realized `bar_g` | prose only | - `C:/tmp/profgen/causal/review_causal_364_v31.md:36`

| **F1** (9.1) | RESOLVED+ / RESOLVED- / NOT RESOLVED | block's own `g_u`, `h_u`, lag-1, K | prose only | - `C:/tmp/profgen/causal/review_causal_364_v31.md:37`

| **F1b** (9.1) | same for cpu/switch/fault, 6 tests, a' = 0.00833 | same | prose only | - `C:/tmp/profgen/causal/review_causal_364_v31.md:38`

| **F2** (9.2) | `bar_Q` per ledger term, 6 tests | block's own paired `delta_Q_u`, K = 6/12 | prose only | - `C:/tmp/profgen/causal/review_causal_364_v31.md:39`

| **co-movement** (9.3) | CONSISTENT-X (one term) / UNRESOLVED / VOID | realized `bar_g`, realized `bar_Q` | prose only | - `C:/tmp/profgen/causal/review_causal_364_v31.md:40`

| **halt** (6.2 | 5.3) | phase stops, no verdict | sheet (planning only) | yes, exit 3 | - `C:/tmp/profgen/causal/review_causal_364_v31.md:41`

So: the two rules that are implemented (n choice, halt) are the two that consume planning inputs
and can only size or stop the work; the three rules that issue verdicts have no implementation. - `C:/tmp/profgen/causal/review_causal_364_v31.md:43`

### 2. Can an assumed / planned / reference quantity move a pass/fail outcome? - `C:/tmp/profgen/causal/review_causal_364_v31.md:48`

**Answer: yes, exactly one, and only through the sample size.** - `C:/tmp/profgen/causal/review_causal_364_v31.md:50`

**2.1 The channel.** `K` is chosen by `n_select.py` from the screen's *padded* unit sds (measured)
plus three constants that are not measured inside the block being judged: - `C:/tmp/profgen/causal/review_causal_364_v31.md:52`

* `n_rule.py:124` `LAG1_REF = 0.21` (measured on the frozen 2026-11-16 block, not on this phase); - `C:/tmp/profgen/causal/review_causal_364_v31.md:55`

* `n_rule.py:123` `DF_SCREEN = 7` (structural, fine); - `C:/tmp/profgen/causal/review_causal_364_v31.md:56`

* `n_rule.py:121` `BAR_G_MAX = 120.0` (pre-registered effect class, fine). - `C:/tmp/profgen/causal/review_causal_364_v31.md:57`

`K` then enters every realized bar through `t(1-a'/2, K-1)/sqrt(K)`: - `C:/tmp/profgen/causal/review_causal_364_v31.md:59`

```
design 9.1:1082   bar_g = t(1 - a'/2, K-1) * max(sd(g_u), sd(h_u)) / sqrt(K)      K = 18
design 9.2:1112   bar_Q = t(1-a'/2, K-1) * sd(delta_Q_u) / sqrt(K)                K = 6
design 9.3:1124   bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)                             -> decision
```

- source: `C:/tmp/profgen/causal/review_causal_364_v31.md:61`

At the design's own reference scale (`X_u = 144.7`), K = 18 gives 99.9 us and K = 24 gives
84.4 us — a **15.5 %** difference in the threshold that separates RESOLVED from NOT RESOLVED
(`n_rule.py` prints both: `99.9` and `84.4`). The screen's RSE padding (18.9 %) is designed to
push 36 to 48, i.e. to *narrow* the realized bar. So a planning quantity does reach a verdict, and
in the direction of more resolutions. - `C:/tmp/profgen/causal/review_causal_364_v31.md:67`

The design's own sentences are therefore wrong as written: - `C:/tmp/profgen/causal/review_causal_364_v31.md:73`

> 6.2:861 "too large, it costs time and nothing else."
> 11.4:1251-1254 "The converse error ... costs rows and nothing else. Neither direction can
> manufacture a verdict, because no gate, null test or decision in 9.1-9.3 reads `X_u` ..." - `C:/tmp/profgen/causal/review_causal_364_v31.md:75`

Nothing reads `X_u` as a *value* — that part is true and is the real improvement over v3 — but `K`
is read, and larger `K` buys power. The smallest fix is to replace those two sentences with the
quantified statement above. This is not a redesign: any fixed-n design has this property, and the
design is entitled to say so plainly. - `C:/tmp/profgen/causal/review_causal_364_v31.md:79`

**2.2 Everything else in the verdict formulas is measured.** `sd(g_u)`, `sd(h_u)`,
`sd(delta_Q_u)`, `mean_u g`, `mean_u h`, and the drift guard's lag-1 are all computed from the
block's own units. `X_u`, `X_hi`, `D`, `c`, `RHO_MAX`, `C64_SD_PAIR` appear in no verdict path.
`icc_check.py` is imported by nothing (`grep -rln "rows.jsonl"` → only `icc_check.py`). - `C:/tmp/profgen/causal/review_causal_364_v31.md:84`

**2.3 But the formula that every verdict uses is stated twice, differently.** - `C:/tmp/profgen/causal/review_causal_364_v31.md:89`

An implementer who follows 9.1 (the section titled "Estimators and families") gets 83.8 where 6.2
requires 99.9 — a 19 % narrower bar, i.e. an anti-conservative threshold on the one quantity that
decides RESOLVED. And the code makes the omission the default path: - `C:/tmp/profgen/causal/review_causal_364_v31.md:98`

Callers that omit `lag1` silently get `infl = 1.0` — the guard disappears. **Fix:** put the guard
into 9.1's printed formula and make `lag1` a required argument. - `C:/tmp/profgen/causal/review_causal_364_v31.md:107`

### 3. Independent arithmetic (the four chains asked for, plus six) - `C:/tmp/profgen/causal/review_causal_364_v31.md:112`

`D = sqrt(1.42) = 1.1916`, the t quantiles (2.4581 / 2.3979 / 4.2193 / 3.2081) and the RSE
identity `1/sqrt(14) = 0.1890` all reproduce. The delta-method RSE is correct as derived
(`SE(X) = sqrt(sJ^4+s0^4)/(sqrt(14) X)`, so `RSE = .../(sqrt(14) X^2)`), i.e. the design is right
and the second reviewer's 13.4 % was wrong. - `C:/tmp/profgen/causal/review_causal_364_v31.md:132`

### 4. The frozen-data guard - `C:/tmp/profgen/causal/review_causal_364_v31.md:139`

Verdict impact: none directly, because `icc_check.py` feeds no rule (verified: `n_rule.py` and
`n_select.py` share no import with it and its constants are duplicated, not imported). Audit
impact: the one integrity control the record asserts does not exist, and the reference table that
0.5, 6.2 and 6.4 all quote can be recomputed from a changed file without the run noticing. - `C:/tmp/profgen/causal/review_causal_364_v31.md:162`

### 5. Reproduction of the verification record - `C:/tmp/profgen/causal/review_causal_364_v31.md:169`

One claim the record does not make but the design does (0.5 item 5, "missing internal rows exit 2"
— the v3 defect) also reproduces: a clean-only sheet prints a header and dies with exit 2. - `C:/tmp/profgen/causal/review_causal_364_v31.md:185`

### 6. Executability - `C:/tmp/profgen/causal/review_causal_364_v31.md:190`

The *decisions* are complete: every row count, exclusion, warm-up and restart is derivable by rule,
and I could re-derive all of them. What a runner cannot do without inventing something: - `C:/tmp/profgen/causal/review_causal_364_v31.md:192`

1. **No verdict tool exists.** `report_causal.py`, `join_ledger.py`, `run_causal.py`,
   `loadgen_ts.rs`, `instrument_causal.py`, `pressure.rs`, `echo_probe.rs`, `spin_arm.patch` are
   named as artifacts (12.2) and none is present. §2's analysis of F1/F2/co-movement is therefore
   an analysis of prose. The design already forbids measuring before they are frozen, so this is a
   precondition, not a hidden gap — but the owner's criterion cannot be certified from code for
   three of the eight rules. - `C:/tmp/profgen/causal/review_causal_364_v31.md:195`

2. **`K` is overloaded.** 9.1:1102 "F1 ... K = 2", 9.3:1133 "K = 2" mean *tests*; 9.1:1082 and
   9.2:1112 mean *units* (18 / 6). In F2 the two collide at the same numeral (6), which hides the
   bug: an implementer who writes `t(1-a'/2, K-1)` from 9.1:1102 computes df 1 for F1. - `C:/tmp/profgen/causal/review_causal_364_v31.md:201`

3. **I3 has no condition qualifier.** 8.2:1002 gives I3 as "instrumented J0@c64, J4@c64" with no
   rate and no pinning, while 6.1:681 screens `J4@3000p` and 7.3 pins only S3. A runner cannot
   tell whether I3 is 1000 or 3000, pinned or not; run unpinned and the F2 J4 bar is sized against
   a condition the block does not measure. - `C:/tmp/profgen/causal/review_causal_364_v31.md:204`

4. **The dump/sheet schema has no producer.** 4.6 lists per-row fields but not the container, the
   file naming, the resume marker, or how the 20-row sheet is emitted from 384 rows. `n_select.py`
   validates shape only (`n_select.py:57-77`): no row count, no hash, no cross-check against the
   P4 dump, so a mis-derived sheet decides `n` silently. - `C:/tmp/profgen/causal/review_causal_364_v31.md:208`

5. **The 150 us realized ceiling is in the wrong section.** 6.2:852 says "a co-movement decision
   whose realized `bar_mix` would exceed 150 us is not issued (9.3)", but 9.3's rule block
   (1126-1133) contains no such clause. An implementer working from 9.3 will not apply it. - `C:/tmp/profgen/causal/review_causal_364_v31.md:212`

No gap forces the *runner* to invent a row count, an exclusion or a warm-up rule. - `C:/tmp/profgen/causal/review_causal_364_v31.md:216`

### 7. Inverse risk: could a defect exonerate Aether? - `C:/tmp/profgen/causal/review_causal_364_v31.md:220`

Yes, and it is structural rather than accidental. Nothing here can manufacture a claim *against*
Actix; several choices can only suppress the causal reading: - `C:/tmp/profgen/causal/review_causal_364_v31.md:222`

* **The halt is the soft exit.** `n_select.py` exits 3 when `pred(48) > 120`, and it does so on the
  *worst* of the four clean cells. The design argues a halt "requires rho > 0.78" (0.6:202-208),
  but that argument is conditional on the frozen block's rep sd (154) via `sd_pair = sd_rep*sqrt((1+rho)/2)`.
  P4 measures `sd_u` directly, in two conditions this box has never measured (1000 req/s; 3000
  req/s pinned). If either is intrinsically noisier than the frozen 3000 req/s unpinned block, the
  halt can fire with no correlation involved — after ~70 min, with no causal answer and no run.
  The design prices only the n = 48 branch, not this one. That is the largest unquantified outcome
  in the plan. - `C:/tmp/profgen/causal/review_causal_364_v31.md:225`

* **`bar_g` uses `max(sd(g_u), sd(h_u))`** (9.1:1082). `h` is the byte-identical-binary contrast, so
  in any cell where the null contrast is noisier than the treatment contrast the bar is set by the
  noise. That can only widen it, and it is why 6.4's "resolves 53 % of the gap" is an upper bound. - `C:/tmp/profgen/causal/review_causal_364_v31.md:233`

* **`|mean_u h| >= 0.5*bar_g` → INVALID** deletes the contrast. The only measured precedent is at
  92 % of that threshold in the frozen block (`report_noise.txt:281`, `-34.361 / 74.673 = 0.460` of
  0.50). Under 9.1's `max()` bar the ratio becomes 0.386 of 0.50 (77 %), i.e. more margin, but the
  new conditions have no margin estimate anywhere in the design. - `C:/tmp/profgen/causal/review_causal_364_v31.md:236`

* **"same sign over units"** (9.1:1084) is undefined. Read literally (all 18 units share a sign) it
  is an undisclosed extra filter: at exactly `|mean| = bar` (z = 2.46) the probability that all 18
  units agree is 0.993^18 = 0.88, so it removes ~12 % of the verdicts that pass the main test and
  adds nothing to the error control. It is one-directional. - `C:/tmp/profgen/causal/review_causal_364_v31.md:240`

None of these can produce a *false* claim; they can produce "no attribution", which for a framework
under suspicion is the exonerating direction. - `C:/tmp/profgen/causal/review_causal_364_v31.md:245`

## 8. The four owner points, and withdrawn v3 material - `C:/tmp/profgen/causal/review_causal_364_v31.md:250`

1. **ICC and `c` — answered.** `c`, `RHO_MAX` are absent from the rule and from every constant in
   `n_rule.py`'s live path. Residual: `icc_check.py:8` still says "the m = 2 row is the number
   `n_rule.py`'s RHO_MAX is read against" — a stale reference inside a tool that will be hashed and
   frozen; and 8.2:1058 justifies `m = 2` by the 0.458 ICC when `m = 2` is structural (3 reps, first
   excluded). Neither reaches a number. - `C:/tmp/profgen/causal/review_causal_364_v31.md:252`

2. **P4 and df — answered in structure, overstated in prose.** 8 sub-blocks x 3 reps x 1 excluded →
   8 unit values → df 7 is arithmetically right and `n_select.py` refuses df < 7 (verified). But
   6.1:686-688 ("the same quantity the block's K unit values measure") is not literally true: P4's
   unit is a *within-condition* mean of 2 `d` values, the block's is a *cross-condition* mean of 2
   `g` values, and 6.2:744 itself calls `X_u` "a planning bound, not an exact planning sd" because
   `Cov_process` is unmeasured. Two sections of the same document disagree about the central claim
   of the revision. - `C:/tmp/profgen/causal/review_causal_364_v31.md:257`

3. **0.75 and 150 — answered and verified.** `1.25 x 118.8 = 148.5` (design 148.4), `1.25 x 120 =
   150.0`, and 140.85 appears only as a quantity the design says it does not use. Correct. - `C:/tmp/profgen/causal/review_causal_364_v31.md:264`

4. **Independent review — this file.** - `C:/tmp/profgen/causal/review_causal_364_v31.md:266`

**Withdrawn v3 material driving a live number: no.** `RHO_MAX`, `c`, `101.7`, `127.2`, `256.9` do
not appear in any executable path. The only assumed correlations that still produce printed `n`
values are 6.2's rows 6-8 (`n_rule.py:239-241`, via `unit_sd_from_rep`, docstring "Display only"),
which are labelled descriptive and consumed by nothing. - `C:/tmp/profgen/causal/review_causal_364_v31.md:268`

### Critical - `C:/tmp/profgen/causal/review_causal_364_v31.md:277`

None. No single defect makes a measured verdict wrong once 6.2/12.2 govern the realized bar. - `C:/tmp/profgen/causal/review_causal_364_v31.md:278`

### Major - `C:/tmp/profgen/causal/review_causal_364_v31.md:280`

**M1 - `icc_check.py` does not enforce its own recorded hash.** `icc_check.py:42-46` prints the
verdict and `:47` proceeds; exit 0 on a tampered copy (§4 output). Design `12.2:1325` and
`verification…v31.md:27` both claim it refuses. *Why it matters for a 5.5 h run:* the reference
scales that 0.5, 6.2 and 6.4 quote (102.3, 154.0, 0.21) can be regenerated from a changed file and
the record will still say "MATCHES". *Fix:* `if sha != EXPECTED_SHA: sys.stderr.write(...); sys.exit(2)`
immediately after line 46, with an explicit `--allow-unverified` flag for the copy experiment. - `C:/tmp/profgen/causal/review_causal_364_v31.md:282`

**M2 - the realized bar is specified twice, one version without the drift guard, and the guard is
optional in code.** Design `9.1:1082` vs `6.2:780` / `12.2:1336`; `n_rule.py:214` defaults
`lag1=0.0`. *Why it matters:* 83.8 vs 99.9 us is the difference between RESOLVED and NOT RESOLVED on
a true 100 us effect; the run would print a resolution at a bar 19 % narrower than the design
promises. *Fix:* write `bar_g = t(1-a'/2, K-1) * max(sd(g_u), sd(h_u)) * sqrt(max(1, 1+2*rho1_u)) / sqrt(K)`
into 9.1, and make `lag1` required. - `C:/tmp/profgen/causal/review_causal_364_v31.md:289`

**M3 - the three verdict tools do not exist.** `report_causal.py`, `join_ledger.py`, `run_causal.py`
(12.2) are absent from `C:/tmp/profgen/causal/` (`ls *.py` → `icc_check.py`, `n_rule.py`,
`n_select.py`). *Why it matters:* the owner's decisive criterion is checkable in code for the n
choice and halt only; F1, F2 and co-movement are prose, and the design's own freeze rule forbids
measuring before they are hashed. *Fix:* deliver and hash them, with the same `--selftest` pattern
`n_select.py` uses, before the freeze, not after. - `C:/tmp/profgen/causal/review_causal_364_v31.md:296`

**M4 - "a planning miss costs time and nothing else" is false; `K` carries the screen into every
verdict.** `6.2:861`, `11.4:1251-1254`; quantified in §2.1 (99.9 → 84.4, 15.5 %). *Why it matters:*
the sentence is the design's headline defence of the owner's criterion, and it is wrong in the
direction that buys resolutions. *Fix:* replace both sentences with the measured statement. - `C:/tmp/profgen/causal/review_causal_364_v31.md:303`

### Minor - `C:/tmp/profgen/causal/review_causal_364_v31.md:308`

**m10 - the sheet has no provenance.** `n_select.py:57-77` validates shape only; no row count, no
hash, no tie to the P4 dump. *Fix:* require exactly 20 rows and `df == 7` for every row. - `C:/tmp/profgen/causal/review_causal_364_v31.md:346`

### Claims verified as true - `C:/tmp/profgen/causal/review_causal_364_v31.md:351`

* `n_rule.py` output, all 8 rows, all four t quantiles, `D = 1.1916`, `X_u = 144.7`, `X_hi = 172.0`,
  `pred_hi(36) = 118.8`, `pred(48) = 84.4`, switch points 146.2 / 205.7, internal 36.5 / 80.7 and
  36.9 / 81.6, `bar_mix` 148.4 / 150.0, realized 83.8 / 99.9. - `C:/tmp/profgen/causal/review_causal_364_v31.md:353`

* The reference clears the cap by 1.24 us (1.03 %) - the design's "1 %" is right, so "n = 48 is the
  honest expectation" follows. - `C:/tmp/profgen/causal/review_causal_364_v31.md:356`

* `n_select.py --selftest`: 12 checks, exit 0. All three dry-run sheets produce the claimed exits
  (0 / 3 / 4) and the claimed numbers; a clean-only sheet exits 2, not 0. - `C:/tmp/profgen/causal/review_causal_364_v31.md:358`

* Rows: family 924 / 673, P4 384 / 256 / 128, phase 1,308 / 929, exclusions 379 = 6+108+108+3+12+
  12+2+96+32, total 1,366 / 987, variants 1,380 / 1,524 / 1,596 and 5:49 / 6:14 / 6:32. - `C:/tmp/profgen/causal/review_causal_364_v31.md:360`

* Restarts 205 (the itemization sums), 51.25 min; row time 215.14 min; total 5.52 h. - `C:/tmp/profgen/causal/review_causal_364_v31.md:362`

* `icc_check.py` reproduces 0.5's ICC/DE table (`c8 d` 0.458/1.46, 0.275/1.82, 0.223/3.45; `c64 d`
  0.000/1.00, 0.050/1.15, 0.012/1.14; both `n` rows) and the pair-scale table (154.0 / 102.3 /
  -0.117 / +0.207) exactly; 221 rows written, 216 enter, 36 reps. - `C:/tmp/profgen/causal/review_causal_364_v31.md:363`

* All eight artifact sha256 match the verification record. - `C:/tmp/profgen/causal/review_causal_364_v31.md:366`

* The delta-method RSE is correct; the second reviewer's 13.4 %/15.8 % was wrong, as 0.5 says. - `C:/tmp/profgen/causal/review_causal_364_v31.md:367`

* Repository coordinates: `app.rs:3337` is the `select!`, `:4332/:4333` the `write_all`/`flush`,
  `:3179` the HTTP `split_to`, `serve.rs:943-977` the inline handler poll; the comparator arm calls
  `AetherApp::run` (`app.rs:2219`) and never `with_scheduling`; `openloop_loadgen.rs` is 728 lines,
  has one in-flight request per connection and stamps `begun`/`end` around `write_all`…
  `read_response`, so 3.1's tiling and R15's equivalence base are buildable as described. - `C:/tmp/profgen/causal/review_causal_364_v31.md:368`

* One transport write per request: `app.rs:4331-4333` is a single `write_all` + `flush`, which is
  the premise of 0.3's exclusion of #365 (the call count itself is from the frozen io dump and was
  not re-derived here). - `C:/tmp/profgen/causal/review_causal_364_v31.md:373`

* The frozen null gate passed 8/8 with the ratio 0.460 of 0.50 (`report_noise.txt:281`) - 1.1
  quotes it faithfully. - `C:/tmp/profgen/causal/review_causal_364_v31.md:376`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Independent review - causal phase #364, pre-registration v3.1 | 1 | 7 |
| Verdict | 13 | 11 |
| 1. The decision structure | 30 | 12 |
| 2. Can an assumed / planned / reference quantity move a pass/fail outcome? | 48 | 35 |
| 3. Independent arithmetic (the four chains asked for, plus six) | 112 | 4 |
| 4. The frozen-data guard | 139 | 4 |
| 5. Reproduction of the verification record | 169 | 2 |
| 6. Executability | 190 | 23 |
| 7. Inverse risk: could a defect exonerate Aether? | 220 | 23 |
| 8. The four owner points, and withdrawn v3 material | 250 | 19 |
| Findings | 275 | 0 |
| Critical | 277 | 1 |
| Major | 280 | 22 |
| Minor | 308 | 2 |
| Claims verified as true | 351 | 25 |

per-file cap: 577 quoted decision lines

