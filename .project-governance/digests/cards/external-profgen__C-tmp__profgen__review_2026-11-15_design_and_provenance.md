# Independent review record: unit-cost provenance and the next-phase noise-control design

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md`
- role: external-profgen / kind: markdown / status: external
- size: 26.1 KiB, 224 line(s), sha256 `540ee563592d`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Scope: `unitcost/PROVENANCE.md` and `design_noise_control.md`, reviewed before any row of the new round is run. This file records the three review passes, their verdicts, and the disposition of every finding. Nothing here is owner-measured; all figures remain diagnostic scratch under `C:/tmp`. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:3`

## Headings

- # Independent review record: unit-cost provenance and the next-phase noise-control design
- ## 1. Pins
- ## 2. Pass 1 - full review (verbatim)
- ## 3. Pass 2 - delta review of the fixes (verbatim)
- ## 4. Pass 3 - confirmation of the residuals (verbatim)
- ## 5. Disposition of every finding
- ## 6. One item deliberately left unchanged
- ## 7. What this review chain does and does not establish

## Key lines (verbatim)

- [decision] No finding was refused. No optional suggestion was dropped silently: P1-12a is a disclosure rather than a change (there is no artifact to recover), and P2-12's caveat (G0 proves within-block invariance, not the absence of pre-block edits) is not closing work — §15 states exactly that enforcement and claims nothing more. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:195`
- [decision] Does not establish: that the new rotation will centre the null, that 216 rows are affordable on the day, that the price measured around the block matches the kind of switches the arms accumulate (bounded, not proved), or anything about Aether's performance. No reviewer ran a build, a server or the harness, and nothing here is owner-measured. The harness and the generator named in §14 do not exist yet; they are subject to a further review before row 1, per the design's own §10 and §15. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:220`

## Decision coverage (verbatim)

### Independent review record: unit-cost provenance and the next-phase noise-control design - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:1`

Date: 2026-11-15. Scope: `unitcost/PROVENANCE.md` and `design_noise_control.md`, reviewed before any
row of the new round is run. This file records the three review passes, their verdicts, and the
disposition of every finding. Nothing here is owner-measured; all figures remain diagnostic scratch
under `C:/tmp`. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:3`

### 1. Pins - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:8`

| document | sha256 (final, after all fixes) | lines | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:10`

|---|---|---| - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:11`

| `design_noise_control.md` | `249c2c5fcfe505b5986941f21d9f93da9e6a7bdc041d4c290c36297fb64e64d6` | 368 | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:12`

| `unitcost/PROVENANCE.md` | `0c02a58b305872f8c7ba568b64cd70562f9168e4415e7e739601b61abd21b2d8` | 188 | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:13`

Versions each pass saw: - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:15`

| pass | design hash | provenance hash | verdict | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:17`

|---|---|---|---| - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:18`

| 1 (full review) | not pinned by the reviewer (the brief pinned the 14 evidence files instead) | not pinned | SHOULD-FIX | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:19`

| 2 (delta review of the fixes) | `955234c7...` | `d9c2f061...` | SHOULD-FIX | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:20`

| 3 (confirmation of residuals) | `249c2c5f...` | `0c02a58b...` | PASS | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:21`

Three separate read-only reviewer agents; the author made no edit between a pass starting and its
verdict returning. Pass 1's unreviewed-versions gap is disclosed rather than reconstructed: its
report verified the 14 pinned evidence hashes and both documents' content, but did not record the
documents' own hashes. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:23`

The design's status line reads "revised after two independent review passes". Pass 3 was a
confirmation pass over the residuals and required no edit, so that count remains exact and the file
is byte-identical to the version pass 3 saw. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:28`

Reviewer reports 1 and 2 were returned in-session and were not written to disk at the time; they are
reproduced below verbatim from the session transcript
(`9fbd894a-4bd4-4c5b-83f8-b472c3710750.jsonl`, tool-result records at lines 191711 and 191873,
sha256 of each extracted text `ffbfb93948f0...` and `7076f8f8a207...`). Report 3 is reproduced
verbatim as returned. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:32`

### 2. Pass 1 - full review (verbatim) - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:38`

```
**VERDICT: SHOULD-FIX** — every number I could recompute from raw artifacts reproduces; no blocking defect, but several runbook and record-accuracy defects must be fixed before the round, and one claim is stronger than its data.

All 14 pinned sha256 values match (and the 8 unreviewed extras named in the brief also match).

## Findings

**1. SHOULD-FIX — the "exact commands" destroy or cannot produce the artifacts they cite.** `design_noise_control.md:280` runs `unitcost_run.py`, whose `OUT` is hard-coded to `unitcost/unitcost.json` (`unitcost_run.py:16`) with no argument parsing; that is the price-of-record `ec5c26b3…` cited at `PROVENANCE.md:175` and report G5. Step 3 (`design:286`) promises "separate output names", but both drivers write fixed paths (`unitcost_run.py:135`, `unitcost/switch_repeat.py:46`). Step 5 (`design:292`) `gen_manifest.py --round pair` prints a section hard-wired to `pair/`, `pair_ext/`, `design_pair_round.md` (`gen_manifest.py:107-128`) and appends to `MANIFEST.txt`, so it cannot manifest the new round's files and does not recreate `PAIR_MANIFEST.txt`.

**2. SHOULD-FIX — rejected-row recovery is undefined and self-contradictory.** `design:143` says a crash "may be resumed by appending rows"; `design:227` says the runner refuses to start if `rows.jsonl` exists, which is what `run_pair.py:226-227` implements (identity is written once at start, `run_pair.py:245`). G1 (`design:157-159`) rejects "the row and its rep" with no pre-declared consequence, while `design:143-144` refuses fewer than 36 reps and `design:141-142` forbids extension. A single G1 failure therefore leaves no defined path, and re-running the rep would be chosen after seeing data.

**3. SHOULD-FIX — false quantity in the provenance record.** `PROVENANCE.md:133` says "512 MiB touched (524,288 pages)". `unitcost/unitcost.rs:99-100` allocates `2048*1024*1024` bytes → 524,288 pages → **2 GiB**. 524,288 × 4 KiB = 2 GiB. The fault price (0.8626 us) is unaffected, but the record is wrong by 4×.

**4. SHOULD-FIX — two different values called the same resolution.** Report:183, `design_pair_round.md` §3/item 8 and `PROVENANCE.md:76` call ±0.078 us "resolution" of the switch price; `PROVENANCE.md:72-73` itself says "a pair's delta carries at most ±2 quanta = ±0.156 us/switch". Recomputing: 0.015625e6/199929 = 0.07815 per quantum; the price is a difference of two quantized CPU readings, so the delta's resolution component is 0.156, not 0.078. Both records cannot be right.

**5. SHOULD-FIX — the cost estimate is ~2× the harness's actual pacing.** `design:146-147` asserts ~20 s/row and 75-85 min for 216 rows. From the row timestamps: `pair/rows.jsonl` 54 rows, 14:02:32→14:10:55 (503 s); `pair_ext/rows.jsonl` 36 rows, 14:16:50→14:22:19 (329 s); median gap 9.0 s. 90 rows ≈ 832 s (9.2 s/row); 216 rows ≈ 34 min. Conservative, but it is a claim contradicted by the retained artifacts.

**6. SHOULD-FIX — "the null was not centered" is stronger than the data.** `design:18-19,53-57,60-61` asserts the null "carried a systematic term" and "moved with position/carryover". I recomputed t = 1.471/1.629/−1.893/−2.185, two-sided p = 0.1633/0.1255/0.0793/0.0464 (§7's own numbers); three of four cells are not distinguishable from zero at 5%. What the data support is the pre-registered gate outcome (|n̄| = 0.68-0.84 of bar36, so INVALID under the new rule, as `design:323-325` correctly states). The causal wording should be reduced to that.

**7. OPTIONAL — the §2 table cannot be reproduced from its own columns.** bar36 uses `max(s_eff,s_null)`, but only "sd null" is printed: 2.9097×46.331/√36 = 22.47, not the table's 23.449 (which needs s_eff = 48.354). Show the s used.

**8. OPTIONAL — "at n=36 the same offsets would all be 'significant'" (`design:189-190`)** holds at uncorrected 5% (p = 0.0287/0.0161/0.0059/0.0017) but not at the design's α′ = 0.00625, where only the two c64 cells cross.

**9. OPTIONAL — cross-rep adjacency is unbalanced and unrandomised.** I enumerated the 36-rep table: positions 12/12/12, within-rep predecessors 12 each, firsts 12 each, 18 F/18 R, c8 first/second 18/18 — all as claimed. But the predecessor of a rep's *first* row (the previous rep's last row) is not balanced per label: aether's first rows follow aether 2(+1 wrap), actix 3, aether_self 6; actix: 3/3/6; aether_self: 6/6. Marginal counts are balanced, so additive effects still cancel; a predecessor-specific carryover across rep boundaries does not. The "cancels exactly" claim covers within-rep adjacency only.

**10. OPTIONAL — "about 1.28-1.57 switches/req (c8/c64)" (`PROVENANCE.md:117`)** is not a statistic of the rows: all rows span 1.08-1.67, means 1.335 (c8)/1.374 (c64); aether means 1.410/1.470; 1.28 is the minimum aether c8 row, and no row is 1.57. The conclusion (≫1/req) still holds.

**11. OPTIONAL — "no interim look" (`design:141-142`) is not enforced**: `run_pair.py:257` prints every row (p50, cpu/req, ctx/req) to stdout as the block runs. What is enforced is that no decision occurs before row 216.

**12. OPTIONAL — unretained/overstated trivia:** execution A's figures (199,931/53/1.125/0.5625) have no artifact; `PROVENANCE.md:13`'s "4 s after the exe build" is 3 s by its own times (14:13:24→14:13:27; exe mtime 17:13:24.788+0300 = 14:13:24.788Z). `design:305-306`'s "no speculative optimization" row is a promise, not an enforcement (G0's diff hash is the actual enforcement).

## Checked and correct (recomputed, not accepted)

- **A1/A2:** A 562500/199878 = 2.81422, B 625000/199929 = 3.12611; deltas 199,878/199,929 (0.0255%); quanta 72/36/77/37/36/40; switch_repeat five pairs median 2.81382, mean 2.76700, sd 0.61198, range 2.0322-3.6738; seven executions median 2.81422, mean 2.82505, sd 0.51731, range 2.0322-3.6738; bound multipliers 0.450334/0.423125 exactly equal |median|+edge recomputed from raw; margins 4.27/3.08/2.77/2.36× and 35.6/25.7/23.1/19.7×; break-evens 8.674/72.32. Exe mtime precedes both runs; both use `unitcost_run.counters()` (19-25); `run_pair.py:109-139` citation exact.
- **A3:** `psutil/_pswindows.py:1093-1096` quoted verbatim (total under `voluntary`, `involuntary 0`), psutil 7.2.2.
- **B1-B5:** all eight cells of §2 reproduce (mean/sd/median d, mean/sd n, max|n|, bar36, ratios); t(0.996875,35) = 2.90970, t(0.996875,14) = 3.21354, t(0.975,35) = 2.03011, +43.3%; edge ratios 3.465/2.614 and 5.928/4.472; §7 t/p reproduce to display precision; drift 64.9/80.1, 71.5/88.7, 65.9/78.3, 30.9/-2.6 (clipped 0.0), r(A,S) 0.620-0.904.
- **C1/C2/C4:** rotation counts and the additive-effect algebra verified; §11 restates the report's verdicts exactly (c64 switch/fault resolved+, c8 fault resolved-, rest not resolved) and issues none.
- **D1:** all three cargo targets/binaries exist; port 3901 is `run_pair.py:29`.
- **D2:** both noise scripts are absent and `design:295-299` says so and requires hash review/freeze.
- **E1/E2/E3:** manifest 293 entries, 0 missing, 0 hash/size mismatches, "missing patterns: none"; `design_pair_round.md` §3 and §12.8 carry 1,226/2,374, 199,981/52/199,929, ≥3.126, ±0.078-labelled-resolution; report item 8 matches PROVENANCE; report timestamp 14:56:05Z equals its mtime.

## Could not verify (evidence not retained / not readable)
Execution A's raw numbers (no JSON kept); psutil's C-level origin from `NtQuerySystemInformation` (only the compiled `_psutil_windows.pyd` ships; the strings are present but no C source); "only the timestamp and item 8 changed" in `report_pair_n15.txt` (no prior hash is stored in `PAIR_MANIFEST.txt`; only the timestamp↔mtime and PROVENANCE-before-report ordering support it); conformance of `run_pair_noise.py`/`report_noise.py` to §3 (they do not exist).

## What this review does not establish
I read and recomputed; I did not run the harness, a server or a build, so nothing here confirms that a new rotation will behave as the retained rows suggest, that the null will centre under it, or that 216 rows is affordable on the day. The arithmetic of the estimator and rotation is sound, but it rests on 15 reps from one afternoon on one box; the sds, the 0.68-0.84 null offsets and the drift shares are all properties of that sample and are not evidence about the new round's dispersion. I also cannot certify that the price measured immediately before and after the block will match the kind of switches the arms actually accumulate — the record bounds that mismatch rather than proving kind identity, and no Windows counter available here can split the kinds. Nothing in this review makes any Aether-Actix difference causal, and none of the numbers above is owner-measured.
```

- source: `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:40`

### 3. Pass 2 - delta review of the fixes (verbatim) - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:88`

```
VERDICT: SHOULD-FIX

Pins: both hashes match (`sha256sum`: `955234c7...` for `design_noise_control.md`, `d9c2f061...` for `unitcost/PROVENANCE.md`). Read-only; no file changed. Paths below are under `C:\tmp\profgen\`.

1. **CLOSED**, with NEW residuals. Design 14:306-315 sends both unit-cost outputs to `pair_noise/unitcost_pre|post` via `round2` copies; 9:240-241 and 14:306 explicitly protect the retained JSONs; 14:324-329 says the copies/runner/report/noise section do not exist yet. But (a) 9:238-239 says "byte-identical copies ... the only change being an `--out` argument" while 327-328 says the copies differ in output path. The current drivers hardcode outputs (`unitcost_run.py:15`, `switch_repeat.py:52`) and parse no `--out`, so a literal byte-identical copy would overwrite the retained files. (b) The `unitcost_run.py` copy still runs the switch and channel-hop phases (`unitcost_run.py:88-117`), so "five pairs, then the fault phase" and "only `--out`" do not describe the command. (c) `gen_manifest.py` has no `noise` branch; an unknown `--round` falls through to `default_section()`, which opens `MANIFEST.txt` for writing (`gen_manifest.py:4,211,217-220`). The design should name that edit/guard.

2. **CLOSED**, with NEW inconsistency. 5:157-163 pre-registers one retry per slot, halt on a second invalidity, append-only rows, and `--resume` from the first rep without a valid attempt; 10:251-254 refuses without `--resume` and requires exactly 216 *valid* rows; G1 6:178-180 points to section 5. The rule is mandatory, not data-selectable. However retries make raw rows exceed 216 while 6:171, 9:237 and 14:317 still say "after row 216"; those must be "after the 216th valid row"/"36th valid rep", or the after-block hash and unit-cost session can run before the block ends. Also 5:153-155's "only pre-report artifact that reads `rows.jsonl` is the identity check" is false: `--resume` reads it (10:252-254).

3. **CLOSED**. PROVENANCE 6:137 now says 2 GiB (524,288 × 4 KiB); `unitcost.rs:99-100` allocates 2048 MiB = 524,288 pages; `unitcost.json` confirms 524,288 pages, 525,316/0 faults, 0.8626 us/fault.

4. **CLOSED**. PROVENANCE 3:72-78 and 7.4:158-161 say one pair carries ±1 quantum (0.078 us/switch), ±2 only when two prices are compared; grep finds no `0.156`. Minor: 3:76 says "+-0.078 quantum", should be us/switch.

5. **CLOSED**. Design 5:165-167. From the row `utc` fields: pair 503 s / 53 gaps = 9.49 s; extension 329/35 = 9.40 s. 216 rows ≈ 215 × 9.45 ≈ 2032 s ≈ 33.9 min; 36-40 min with two unit-cost sessions is sound.

6. **CLOSED**. Design 1:18-20, 2:54-61 and 16:352-355 give the 0.676-0.836 fractions, the p values (recomputed 0.1633/0.1255/0.0793/0.0464), call the cells INVALID, and label the adjacency imbalance "the candidate explanation this design tests; not an established cause". Minor residual: 2:35 "two of its three possible predecessors" conflicts with three labels and 4:135 "the other two labels"; with three labels there are only two non-self predecessors.

7. **CLOSED**. "s used" is the max of the effect and null sds; for all eight rows 2.9097 × s_used / 6 reproduces bar36 within display precision (48.354→23.449; 43.150→20.9256; 51.643→25.044; 38.633→18.735). `design_sizing.py` output matches the table.

8. **CLOSED numerically, wording gap**. 0.029/0.016/0.006/0.002 reproduce exactly as two-sided df=35 tests of the null mean using `s_null` (0.0289/0.0163/0.0059/0.0018). They are not the p values of the pre-registered effect test, which uses `max(s_eff,s_null)` (0.036/0.036/0.057/0.020). The text should state that the projection tests the null offset with `s_null`; otherwise "all four would cross" is misleading.

9. **CLOSED**. Design 4:142-147 counts recomputed over 35 boundaries from the six orders: aether 2/3/6, actix 3/3/6, aether_self 6/6/0. 12:284-285 adds the boundary-carryover limit.

10. **CLOSED**. PROVENANCE 5:119-124 recomputed from both files: c8 1.0835-1.5445 (mean 1.335), c64 1.0837-1.6695 (mean 1.374); aether means 1.410/1.470; 32,041/32,966 switches per row; range 26,004-40,067; median deltas 0.2115/0.2657 ≈ 5,076/6,378.

11. **CLOSED**. Design 5:151-155 now says "no interim decision", describes stdout progress monitoring and one report after the 36th valid rep; no "interim look" remains in grep. The false "only artifact" sentence is noted under finding 2.

12. **CLOSED**. PROVENANCE 1:13 now says 3 s (exe 14:13:24Z, A printed 14:13:27Z). Design 15:335-336 cites G0's tree/diff hash. Caveat: G0 proves within-block invariance, not absence of pre-block edits; the before-row-1 hash is only as good as the reviewer's comparison.

**Status line**: NEW. Design 3 still reads "awaiting independent review"; a review has happened. Should be "revised after independent review; awaiting owner approval".

**Could not verify**: execution A's inline Python (not retained); the future `round2` drivers, `run_pair_noise.py`, `report_noise.py` and `--round noise` branch (do not exist); the report's PROTOCOL HISTORY item 8 / "causally supported" section (not read); I did not run builds, servers or the harness.
```

- source: `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:90`

### 4. Pass 3 - confirmation of the residuals (verbatim) - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:124`

```
## Confirmation review

Both files match the stated hashes (368 / 188 lines). `design_sizing.py` reproduces the tables; `gen_manifest.py` fall-through confirmed.

**Arithmetic re-check** (script output vs document, section 2 table): bar36 c8 p50 23.449 / cpu 20.925 / c64 p50 25.044 / cpu 18.735 — identical; null/bar36 0.75/0.75/0.68/0.84 (doc 0.751/0.749/0.676/0.836). Section 7 p-values recomputed: with s_null 0.0289/0.0163/0.0059/0.0018 (doc 0.029/0.016/0.006/0.002), with max(s_eff,s_null) 0.0358/0.0362/0.0571/0.0202 (doc 0.036/0.036/0.057/0.020); none ≤ 0.00625. Edge ratios 5.93/4.47 reproduce; section 2(a)'s 3.46/2.61 imply t(0.996875,14)=3.22, consistent.

**Disposition**

R1 CLOSED — every trigger/freeze point says valid: `design_noise_control.md:175` "after the 216th valid row"; `:243` same; `:261` "exactly 216 valid rows"; `:325` "after the 216th valid row". Retries keep raw rows separable: `:156` "valid reps, raw row count and hashes", `:164` "keeps the invalid attempt's rows on disk ... Retries are never extra reps." (Nominal "216 rows" survives only as plan/cost arithmetic at `:153`, `:169`, `:320`.)

R2 CLOSED — `:244` "whose only functional change is an `--out` path"; `:246` "whose switch and channel phases still run in seconds and are recorded but unused here"; `:336` "differing from the originals only in output path and the `--out` parsing." No "byte-identical" remains.

R3 CLOSED — (a) `:337` "`gen_manifest.py` gains that `noise` branch"; (b) `:338` "must refuse an unknown `--round`: today an unknown value falls through to `default_section()`, which rewrites `MANIFEST.txt`" (confirmed at `gen_manifest.py:217-220`, which writes `ROOT/MANIFEST.txt` at `:211`); (c) `:328` "the noise branch prints its section" and the command redirects to `pair_noise/MANIFEST.txt` (`:330`), not the retained manifest.

R4 CLOSED — `:36-39` matches the 3-cycle `[A,X,S]/[X,S,A]/[S,A,X]`: aether follows aether_self twice, never actix; actix follows aether twice, never aether_self; aether_self follows actix twice, never aether. Retained data agree exactly: within (rep,shape) counts are actix←aether 20, aether←aether_self 20, aether_self←actix 20, zero cross-pairs. It does not conflict with section 4, which replaces the cycle with all six orders (verified 12/12/12 for position, predecessor, first).

R5 CLOSED — `:214` "Projected to n=36 with s_null ... p 0.029/0.016/0.006/0.002 ... two c64 cells below a'"; `:216` "with this design's actual statistic, max(s_eff, s_null), all four sit at p 0.036/0.036/0.057/0.020, so none would clear a'."

R6 CLOSED — `:3` "Status: revised after two independent review passes; awaiting owner approval." No un-reviewed claim survives; `:349` describes future review of the not-yet-written harness.

R7 CLOSED — `:156` "the only pre-report artifact that interprets `rows.jsonl` is the identity check ... the runner itself reads the file only to resume (section 10)"; `:259-262` is the refusal/resume rule.

R8 CLOSED — `PROVENANCE.md:73` "at most +-1 quantum ... = +-0.078 us/switch ... comparing two prices compounds that to +-2 quanta"; `:158-160` repeats the distinction. No `+-2 quantum`-for-one-pair form remains in either file.

R9 CLOSED — `PROVENANCE.md:69-70` "Seven executions ... range 2.0322-3.6738" (mean 2.8250, sd 0.5173 independently reproduced); design `:252` "seven executions, 2.03-3.67 us"; `:249-251` "The bounds use `price_max`, the largest per-switch price observed ... a larger price is the conservative choice."

R10 CLOSED — `:292-293` cross-rep boundary limitation in section 12; `:146` counts; simulation of the 36-rep table gives aether 2/3/6, actix 3/3/6, aether_self 6/6/0, sums 11+12+12 = 35.

**Contradiction sweep**: all 20 "section N" references resolve to existing sections 1-16; no sentence now asserts an artifact is overwritten (`:249`, `:314` deny it; `:338` describes the defect to fix). Section 4's balance claims verified by simulation; `:136-140` and `:138-139` counts (12 each, 18/18 shape order) hold.

### Outside the list
None material. (Pre-existing, not in the two deliverables: `C:\tmp\profgen\design_pair_round.md:296` still carries the string "±0.078 quantum", though its sentence correctly labels it resolution error.)

VERDICT: PASS
```

- source: `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:126`

### 5. Disposition of every finding - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:163`

Line numbers are in the final files (`design_noise_control.md`, `unitcost/PROVENANCE.md`).
"FIXED" means the text now addresses the finding; pass 3 confirmed the corresponding residual. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:165`

| finding | disposition | where | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:168`

|---|---|---| - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:169`

| P1-1 commands overwrite retained unit-cost JSONs / manifest cannot cover the new round | FIXED | §9:243-253 (round2 copies, `--out`, originals not overwritten); §14:314-319, 328-330 (separate `--out` paths, `--round noise`, output redirected out of `MANIFEST.txt`) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:170`

| P1-2 rejection/recovery undefined and inconsistent with "refuse if rows.jsonl exists" | FIXED | §5:160-166 (one retry in the same slot, halt on a second, append-only, `--resume` rule, retries are never extra reps); §10:259-262; G1:183-184 points at §5 | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:171`

| P1-3 fault phase priced as 512 MiB | FIXED | PROVENANCE §6:137 ("2 GiB touched (524,288 pages x 4 KiB)"); §7.4(b) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:172`

| P1-4 two different quantities both called "resolution" | FIXED | PROVENANCE §3:72-78 (±1 quantum = ±0.078 µs/switch for one pair; ±2 only when comparing two prices); §7.4(a) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:173`

| P1-5 cost estimate ~2× the measured pacing | FIXED | §5:168-170 (9.4-9.5 s/row; ~34 min for 216 rows; 36-40 min total) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:174`

| P1-6 "the null was not centered" stronger than the data | FIXED | §1:19-21 (§2:56-63) INVALID-celled, p values given, adjacency called "the candidate explanation this design tests; it is not an established cause" | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:175`

| P1-7 §2 table not reproducible from its own columns | FIXED | §2:45-54 "s used" column (48.354 / 43.150 / 0.0755 / 0.0015; 51.643 / 38.633 / 0.0570 / 0.0035) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:176`

| P1-8 n=36 "all significant" claim holds only uncorrected | FIXED | §7:213-220: both projections named — with `s_null`, and with `max(s_eff, s_null)`; none clears α′ under the design statistic | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:177`

| P1-9 cross-rep adjacency unbalanced and unrandomised | FIXED | §4:144-149 (exact 35-boundary counts 2/3/6, 3/3/6, 6/6/0); §12:292-293 adds the limitation | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:178`

| P1-10 "1.28-1.57 switches/req" not a statistic of the rows | FIXED | PROVENANCE §5:119-124 (ranges 1.08-1.54 / 1.08-1.67, means 1.335 / 1.374, aether 1.410 / 1.470, 26k-40k switches/row, deltas 5.1k-6.4k) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:179`

| P1-11 "no interim look" not enforced (stdout prints) | FIXED | §5:151-158 ("no interim decision"; stdout only for progress; one report after the 36th valid rep) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:180`

| P1-12a execution A has no retained artifact | DISCLOSED | PROVENANCE §1:13 ("inline python in the session"); the table is the record of record for A | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:181`

| P1-12b "4 s after the exe build" | FIXED | PROVENANCE §1:13 ("3 s after the exe build") | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:182`

| P1-12c "no speculative optimization" was a promise | FIXED | §15:347 (G0's tree HEAD + diff hash is named as the enforcement) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:183`

| P2-1a "byte-identical copies ... only --out" contradiction | FIXED | §9:243-246, §14:336-337 ("differing from the originals only in output path and the `--out` parsing") | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:184`

| P2-1b fault-driver copy also runs the switch/channel phases | FIXED | §9:245-247 ("whose switch and channel phases still run in seconds and are recorded but unused here") | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:185`

| P2-1c `gen_manifest.py` unknown `--round` falls through and rewrites `MANIFEST.txt` | FIXED | §14:337-340 (must gain the `noise` branch and refuse an unknown round) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:186`

| P2-2a "after row 216" where retries allow more raw rows | FIXED | §6:174-175, §9:243, §10:261, §14:325 all say "216th valid row" / "216 valid rows"; §5:156,164 keep raw rows separate | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:187`

| P2-2b "the only artifact that reads rows.jsonl" | FIXED | §5:155-157 (the runner reads it only to resume) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:188`

| P2-4 units "+-0.078 quantum" | FIXED | PROVENANCE §3:73-74 ("+-0.078 us/switch") | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:189`

| P2-6 "two of its three possible predecessors" with three labels | FIXED | §2:35-39 (each label follows only one other label, twice; none follows the third) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:190`

| P2-8 projection must name `s_null` | FIXED | §7:213-220 | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:191`

| P2-12 caveat: G0 proves within-block invariance, not the absence of pre-block edits | NO CHANGE NEEDED | §15:346 claims exactly that (tree HEAD + diff hash before/after, voiding on change) and nothing more | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:192`

| P2 status line "awaiting independent review" after review happened | FIXED | §1 header, line 3 (reads "revised after two independent review passes"; pass 3 required no revision, so the count stays exact) | - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:193`

No finding was refused. No optional suggestion was dropped silently: P1-12a is a disclosure rather
than a change (there is no artifact to recover), and P2-12's caveat (G0 proves within-block
invariance, not the absence of pre-block edits) is not closing work — §15 states exactly that
enforcement and claims nothing more. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:195`

### 6. One item deliberately left unchanged - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:200`

`design_pair_round.md:296` (retained, sha256 `757296d6479df70b...`) quotes the old phrase
`"±0.078 quantum"` inside its correction item 8 and then says it "is the CPU quantum on one pair".
The quoted string has the wrong unit and the sentence conflates one quantum's worth of the
per-switch price (0.078 µs/switch) with the CPU quantum itself (15.625 ms). It is not edited here:
that file is the previous round's pre-registration, its hash is in the delivered manifest, and
patching it after the round would make a retained record disagree with its own manifest entry.
The correct statement is in PROVENANCE §3:72-78 and §7.4(a), and this review record is the
pointer to the discrepancy. A reader of `design_pair_round.md` alone would see it; a reader of the
provenance chain does not. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:202`

### 7. What this review chain does and does not establish - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:212`

Establishes: every number in the two documents that can be recomputed from the retained artifacts
reproduces (three passes, independently, including a re-derivation of the §2 and §7 tables, the
rotation counts and the boundary counts); the estimator, the family, the gate and the runbook are
written down before any new row exists; the retained evidence is not overwritten by the runbook; and
the documents no longer make any causal claim about the last round's null. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:214`

Does not establish: that the new rotation will centre the null, that 216 rows are affordable on the
day, that the price measured around the block matches the kind of switches the arms accumulate
(bounded, not proved), or anything about Aether's performance. No reviewer ran a build, a server or
the harness, and nothing here is owner-measured. The harness and the generator named in §14 do not
exist yet; they are subject to a further review before row 1, per the design's own §10 and §15. - `C:/tmp/profgen/review_2026-11-15_design_and_provenance.md:220`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Independent review record: unit-cost provenance and the next-phase noise-control design | 1 | 4 |
| 1. Pins | 8 | 22 |
| 2. Pass 1 - full review (verbatim) | 38 | 47 |
| 3. Pass 2 - delta review of the fixes (verbatim) | 88 | 33 |
| 4. Pass 3 - confirmation of the residuals (verbatim) | 124 | 36 |
| 5. Disposition of every finding | 163 | 32 |
| 6. One item deliberately left unchanged | 200 | 9 |
| 7. What this review chain does and does not establish | 212 | 10 |

per-file cap: 577 quoted decision lines

