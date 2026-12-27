# Next phase - a paired per-round noise control (design; nothing run yet)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/design_noise_control.md`
- role: external-profgen / kind: markdown / status: external
- size: 22.6 KiB, 368 line(s), sha256 `249c2c5fcfe5`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Status: revised after two independent review passes; awaiting owner approval. No product file is edited, no round has run. Every figure quoted from the last round is diagnostic scratch. - `C:/tmp/profgen/design_noise_control.md:3`

## Headings

- ## 3. The estimator (pre-registered, complete)
- ## 4. Rotation (pre-registered): all six orders, shape order crossed
- ## 5. n, cost, and no extension
- ## 6. Gates
- ## 7. The null gate: threshold, not test
- ## 8. Host drift vs row noise (descriptive; never decisional)
- ## 9. Unit costs, before and after
- ## 10. Identity, refusal, and what is frozen
- ## 11. No retroactive application
- ## 12. What this design can and cannot establish
- ## 13. Sizing disclosure
- ## 14. Exact commands (run only after approval)
- ## 15. Owner conditions - how each is enforced
- ## 16. Decisions taken here (owner may override before row 1)

## Key lines (verbatim)

- [decision] **(b) The rotation balanced position but not adjacency.** The 3-cycle `[A,X,S] -> [X,S,A] -> [S,A,X]` gives every label every position equally often, but it is a cycle: `aether` follows `aether_self` in two of the three orders and never follows `actix`; `actix` follows `aether` twice and never `aether_self`; `aether_self` follows `actix` twice and never `aether`. The three labels therefore do not have identical predecessor mixes; if carryover exists, it enters the null contrast instead of cancelling. - `C:/tmp/profgen/design_noise_control.md:35`
- [number] family F = 4 metrics x 2 shapes = 8 tests a  = 0.05 / 8 = 0.00625 n  = 36,  t(1 - a/2, 35) = 2.9097 - `C:/tmp/profgen/design_noise_control.md:81`
- [decision] **Null gate (invalidates, never resolves).** If `|nbar| >= 0.5 * bar`, the cell is **INVALID**: no effect verdict is issued. The paired null is the placebo, and an offset of half the decision bar means position/carryover alone can produce a change of the same order as the threshold. - `C:/tmp/profgen/design_noise_control.md:87`
- [decision] Reported but never decisional: median, sign count, p95/p99, user/system split, the drift share and `r(A,S)` of section 8, and every row in run order. - `C:/tmp/profgen/design_noise_control.md:94`
- [decision] **The null sets the bar, never the estimate.** `d_r` stays the raw `aether - actix` difference; `aether_self` is not subtracted from it, not used to rescale it, not used to select rows (the previous round's C2, kept verbatim). The null enters only through `s_null` and the gate. - `C:/tmp/profgen/design_noise_control.md:104`
- [number] Note how a test would mislead: only c64 CPU crosses p<0.05, yet all four latency/CPU cells carry an offset of the same practical size (15.7-17.6 us). Projected to n=36 with s_null, a two-sided test of the offset against zero would put all four below 5% (p 0.029/0.016/0.006/0.002) and the two c64 cells below a' = 0.00625; with this design's actual statistic, max(s_eff, s_null), all four sit at p 0.036/0.036/0.057/0.020, so none would clear a'. Power, not centering, is what changed. The magnitude threshold avoids that. The gate is expected to fire on some cells in the new rotation too if position effects survive full permutation balance; that is the measurement, not a failure. - `C:/tmp/profgen/design_noise_control.md:213`
- [number] The switch and fault prices are measured immediately before row 1 and immediately after the 216th valid row, with copies of the last round's drivers in `unitcost/round2/` whose only functional change is an `--out` path; same exe, modes, n and counters (five pairs from `switch_repeat`, then the fault phase of `unitcost_run`, whose switch and channel phases still run in seconds and are recorded but unused here). The originals and their outputs (`unitcost/unitcost.json`, `unitcost/switch_repeat.json`) are the last round's evidence and are not overwritten. Every new file is recorded. The bounds use `price_max`, the largest per-switch price observed across the two sessions, because the price only scales an upper bound and a larger price is the conservative choice. The rule and the recorded scatter (seven executions, 2.03-3.67 us) are in `unitcost/PROVENANCE.md`; the fault price is insensitive (its bound is a few hundredths of a microsecond). - `C:/tmp/profgen/design_noise_control.md:243`
- [number] Every bar in this document is computed from the retained round's paired sds (`design_sizing.py`, reading `pair/rows.jsonl` and `pair_ext/rows.jsonl`). The new rotation changes the noise structure, so the new sds may be smaller (if balance removes the position term from the null) or larger (if the crossed shape order introduces its own). The sizing shows that n=36 is sufficient *if* the effects and dispersions are at their retained sizes: p50 bar 23.4 us (c8) / 25.0 us (c64) against retained means of 30.4 / 27.2. It is not a prediction that anything will resolve, and no rule will be relaxed after the new rows exist. - `C:/tmp/profgen/design_noise_control.md:297`

## Decision coverage (verbatim)

### Next phase - a paired per-round noise control (design; nothing run yet) - `C:/tmp/profgen/design_noise_control.md:1`

Date: 2026-11-15. Status: revised after two independent review passes; awaiting owner approval. No
product file is edited, no round has run. Every figure quoted from the last round is diagnostic
scratch. - `C:/tmp/profgen/design_noise_control.md:3`

### 1. The single question - `C:/tmp/profgen/design_noise_control.md:7`

Can a per-round paired noise control separate host jitter from the real Aether-Actix difference? - `C:/tmp/profgen/design_noise_control.md:9`

The design is built so that three outcomes are all results, and none of them is "the gap is X": - `C:/tmp/profgen/design_noise_control.md:11`

| outcome | what it establishes | - `C:/tmp/profgen/design_noise_control.md:13`

|---|---| - `C:/tmp/profgen/design_noise_control.md:14`

| null centered, effect resolved beyond the bar | the Aether-Actix difference at that metric/shape exceeds the paired noise at a multiplicity-controlled level | - `C:/tmp/profgen/design_noise_control.md:15`

| null centered, effect not resolved | the data cannot separate them at this n; report the bar (MDE) as the resolution limit | - `C:/tmp/profgen/design_noise_control.md:16`

| null not centered (gate fails) | the estimator is invalid for that cell; the answer is "not at this block length", and no effect verdict is issued | - `C:/tmp/profgen/design_noise_control.md:17`

The last round's same-binary nulls sat at 0.68-0.84 of the proposed decision bar at latency and CPU
(section 2); under the new gate that makes those cells INVALID, and the design's first job is to
test whether full balance centres them, before any effect is read. - `C:/tmp/profgen/design_noise_control.md:19`

### 2. What was wrong with the last control, in numbers - `C:/tmp/profgen/design_noise_control.md:23`

Two defects, both visible in the retained rows (`pair/rows.jsonl` + `pair_ext/rows.jsonl`, n=15): - `C:/tmp/profgen/design_noise_control.md:25`

**(a) The bar was a range, not a standard error.** The old rule used `max(MDE, |self-band edge|)`
where the edge is `max|aether - aether_self|` over the n rows. The edge is a single-row quantity
whose expectation grows with n (the expected maximum of n draws), so adding reps widens it instead
of tightening it. Measured against this design's standard-error bar (`t(0.996875, n-1) *
max(s_eff, s_null) / sqrt(n)`), the retained p50 edge is 3.46x (c8) and 2.61x (c64) at n=15;
holding that same edge while the bar tightens to n=36 gives 5.93x / 4.47x, and the edge itself,
being a maximum, would only grow with n. - `C:/tmp/profgen/design_noise_control.md:27`

**(b) The rotation balanced position but not adjacency.** The 3-cycle
`[A,X,S] -> [X,S,A] -> [S,A,X]` gives every label every position equally often, but it is a cycle:
`aether` follows `aether_self` in two of the three orders and never follows `actix`; `actix` follows
`aether` twice and never `aether_self`; `aether_self` follows `actix` twice and never `aether`. The
three labels therefore do not have identical predecessor mixes; if carryover exists, it enters the
null contrast instead of cancelling. - `C:/tmp/profgen/design_noise_control.md:35`

The retained null, per cell (`design_sizing.py`; mean and sd of `aether - aether_self`, the sd the
bar uses, the bar of the rule proposed here at n=36, and the retained range edge): - `C:/tmp/profgen/design_noise_control.md:42`

| shape | metric | mean null | sd null | s used | bar36 | mean/bar36 | old edge | - `C:/tmp/profgen/design_noise_control.md:45`

|---|---|---|---|---|---|---|---| - `C:/tmp/profgen/design_noise_control.md:46`

| c8 | p50 us | +17.600 | 46.331 | 48.354 | 23.449 | 0.751 | 139.000 | - `C:/tmp/profgen/design_noise_control.md:47`

| c8 | cpu us/req | +15.668 | 37.242 | 43.150 | 20.925 | 0.749 | 94.401 | - `C:/tmp/profgen/design_noise_control.md:48`

| c8 | switch/req | +0.002 | 0.075 | 0.0755 | 0.037 | 0.055 | 0.239 | - `C:/tmp/profgen/design_noise_control.md:49`

| c8 | fault/req | +0.000 | 0.002 | 0.0015 | 0.001 | 0.247 | 0.003 | - `C:/tmp/profgen/design_noise_control.md:50`

| c64 | p50 us | -16.933 | 34.650 | 51.643 | 25.044 | 0.676 | 112.000 | - `C:/tmp/profgen/design_noise_control.md:51`

| c64 | cpu us/req | -15.668 | 27.771 | 38.633 | 18.735 | 0.836 | 51.432 | - `C:/tmp/profgen/design_noise_control.md:52`

| c64 | switch/req | +0.001 | 0.057 | 0.0570 | 0.028 | 0.045 | 0.157 | - `C:/tmp/profgen/design_noise_control.md:53`

| c64 | fault/req | +0.000 | 0.004 | 0.0035 | 0.002 | 0.016 | 0.008 | - `C:/tmp/profgen/design_noise_control.md:54`

The four latency/CPU cells carry a same-binary offset of 0.68-0.84 of the proposed bar (0.676-0.836
unrounded; three of the four are not distinguishable from zero at 5%, p = 0.163/0.126/0.079/0.046).
Under the pre-registered gate those cells are INVALID, so the retained null is not a usable noise
reference for them. The rotation's adjacency imbalance is the candidate explanation this design
tests; it is not an established cause, because no controlled intervention separated position from
host drift. This is the arithmetic behind the owner's diagnosis - repeating the same 15 reps could
not fix it, because the bar was the wrong quantity and the null offset was of the same order as the
decision bar. - `C:/tmp/profgen/design_noise_control.md:56`

At the same time the pairing works: the correlation between the same-binary rows within a rep is
0.62-0.90 for p50, CPU and switches, and 65-89% of a row's variance is shared drift rather than row
noise (section 8). The defect is not pairing; it is how the paired null was turned into a bar, and
which positions it was averaged over. - `C:/tmp/profgen/design_noise_control.md:65`

### 3. The estimator (pre-registered, complete) - `C:/tmp/profgen/design_noise_control.md:70`

For each metric `m` in `{p50, cpu/req, switch/req, fault/req}` and shape `c` in `{8, 64}`: - `C:/tmp/profgen/design_noise_control.md:72`

    effect:  d_r = A_r - X_r      (A = aether, X = actix),     r = 1..n
    null:    n_r = A_r - S_r      (S = aether_self, same binary), r = 1..n - `C:/tmp/profgen/design_noise_control.md:74`

    dbar   = mean(d),     s_eff  = sd(d)
    nbar   = mean(n),     s_null = sd(n)
    bar    = t(1 - a/2, n-1) * max(s_eff, s_null) / sqrt(n) - `C:/tmp/profgen/design_noise_control.md:77`

    family F = 4 metrics x 2 shapes = 8 tests
    a  = 0.05 / 8 = 0.00625
    n  = 36,  t(1 - a/2, 35) = 2.9097 - `C:/tmp/profgen/design_noise_control.md:81`

Decision for one cell, in this order: - `C:/tmp/profgen/design_noise_control.md:85`

1. **Null gate (invalidates, never resolves).** If `|nbar| >= 0.5 * bar`, the cell is **INVALID**:
   no effect verdict is issued. The paired null is the placebo, and an offset of half the decision
   bar means position/carryover alone can produce a change of the same order as the threshold. - `C:/tmp/profgen/design_noise_control.md:87`

2. **Effect test.** If `|dbar| >= bar` and `sign(median(d)) = sign(dbar)` and
   `|median(d)| >= bar / 2`, the cell is **RESOLVED+** (dbar > 0) or **RESOLVED-** (dbar < 0). - `C:/tmp/profgen/design_noise_control.md:90`

3. Otherwise **NOT RESOLVED**, with `dbar`, `bar`, `s_eff`, `s_null` printed. - `C:/tmp/profgen/design_noise_control.md:92`

Reported but never decisional: median, sign count, p95/p99, user/system split, the drift share and
`r(A,S)` of section 8, and every row in run order. - `C:/tmp/profgen/design_noise_control.md:94`

Why each piece is there: - `C:/tmp/profgen/design_noise_control.md:97`

- **Standard error, not a range**: `s/sqrt(n)` shrinks with n, so n now buys resolution. The range
  did not, which is why the previous extension could not work. - `C:/tmp/profgen/design_noise_control.md:99`

- **`max(s_eff, s_null)`**: the bar uses the larger of the effect contrast's own dispersion and the
  noise-only contrast's. It is deliberately conservative (the max of two sds is biased upward); a
  smaller s_null alone cannot make a verdict easier. - `C:/tmp/profgen/design_noise_control.md:101`

- **The null sets the bar, never the estimate.** `d_r` stays the raw `aether - actix` difference;
  `aether_self` is not subtracted from it, not used to rescale it, not used to select rows (the
  previous round's C2, kept verbatim). The null enters only through `s_null` and the gate. - `C:/tmp/profgen/design_noise_control.md:104`

- **Mean as the estimator, median as a center guard**: a tail-driven mean cannot resolve unless the
  median moves with it by at least half the bar. If the two disagree that much, the cell is
  tail-driven and the conservative outcome is NOT RESOLVED. - `C:/tmp/profgen/design_noise_control.md:107`

- **Bonferroni over 8**: the family is declared here, before any new row exists. p50 is one test at
  each shape; CPU, switches and faults are the three mechanism families, each at each shape. The
  multiplicity cost is real and accepted: t grows from 2.03 to 2.91 at n=36 (+43% bar), so the
  design never resolves a 15 us p50 difference by accident of testing eight things. - `C:/tmp/profgen/design_noise_control.md:110`

- **The null gate is a magnitude threshold, not a test.** A significance test's power grows with n,
  so "not significant" would silently change meaning as reps are added. Tying invalidation to half
  the decision bar keeps the criterion fixed in the units that matter. Section 7 shows what the
  threshold does to the retained nulls. - `C:/tmp/profgen/design_noise_control.md:114`

### 4. Rotation (pre-registered): all six orders, shape order crossed - `C:/tmp/profgen/design_noise_control.md:119`

That balance is within-rep. Across rep boundaries the predecessor of a rep's first row (the previous
rep's last row) is not balanced per label: over the 35 boundaries, `aether`'s first rows follow
`aether` 2 times, `actix` 3 and `aether_self` 6; `actix`'s follow 3/3/6; `aether_self`'s 6/6/0. A
carryover from one rep's last row into the next rep's first row would therefore not cancel, and the
gate is the check that it is not visible. The super-cycle is repeated three times, so this mix is a
property of the fixed table, not of random assignment; the block's first row has no predecessor. - `C:/tmp/profgen/design_noise_control.md:144`

### 5. n, cost, and no extension - `C:/tmp/profgen/design_noise_control.md:151`

n = 36 fixed before row 1: three complete super-cycles, 36 reps x 6 rows = **216 rows**. No
extension rule, no interim decision, no optional stopping. The runner prints each completed row to
stdout for progress monitoring, but no decision is taken on those prints; the only pre-report
artifact that interprets `rows.jsonl` is the identity check (valid reps, raw row count and hashes) -
the runner itself reads the file only to resume (section 10). The report runs once, after the 36th
valid rep. - `C:/tmp/profgen/design_noise_control.md:153`

Rejection and recovery are pre-registered. A row that fails any G1 condition voids its rep; the
runner re-runs that rep once in the same rotation slot (`attempt=2`), and only a fully valid attempt
counts. A second consecutive invalidity halts the block with `halt_reason` set; the report then
refuses and says the block is incomplete - no verdict. `rows.jsonl` is append-only: on `--resume`
the runner continues from the first rep without a valid attempt, keeps the invalid attempt's rows
on disk, and gives that slot its one retry; a second interruption refuses to resume. Retries are
never extra reps. - `C:/tmp/profgen/design_noise_control.md:160`

Cost: the last round's rows took 9.4-9.5 s each (54 rows in 503 s, 36 in 329 s, median gap 9 s), so
216 rows is about **34 minutes** of owner time, serial, on a quiet box, plus two unit-cost sessions
of about a minute each: **about 36-40 minutes**. - `C:/tmp/profgen/design_noise_control.md:168`

### 6. Gates - `C:/tmp/profgen/design_noise_control.md:172`

- **G0 identity**: sha256 of both arms, the loadgen and the harness before row 1 and after the
  216th valid row;
  tree HEAD and a sha256 of `git diff -- framework` before and after (any change voids the block);
  the section 4 rotation table and `n` are echoed into `identity.json`; the process owning the
  LISTEN socket on port 3901 is the child just started; one server at a time, killed and verified
  gone between rows. - `C:/tmp/profgen/design_noise_control.md:174`

- **G1 row validity** (same criteria as the last round, plus the mismatch guard promoted from a
  disclosure to a condition): `exit=0`, `completed=24000`, `failed=0`, `mismatch=0`,
  `achieved >= 2970`, server stderr empty, `host_cpu_max` recorded. A violation rejects the row and
  its rep, with the reason printed next to the row; no other rejection exists. Section 5 fixes the
  consequence: one mechanical retry in the same rotation slot, then halt. - `C:/tmp/profgen/design_noise_control.md:180`

- **G2 ruler sanity**: `user_s + system_s = cpu_s` per row; per-request figures derived from raw
  deltas, never from a stored ratio; the CPU quantum (15.625 ms) documented. - `C:/tmp/profgen/design_noise_control.md:185`

- **G3 null gate**: section 3, step 1, per cell. This gate runs before any effect is displayed. - `C:/tmp/profgen/design_noise_control.md:187`

- **G4 effect family**: section 3, step 2, per cell; verdicts only here. - `C:/tmp/profgen/design_noise_control.md:188`

- **G5 mechanism bounds**: `(|dbar| + bar) x price_max` against `|dbar_cpu|`, with the unit costs
  measured before and after the round (section 9). A count mechanism is EXCLUDED when its bound is
  below `|dbar_cpu|`; it is never upgraded to a cause. A resolve without a priced bound remains a
  count difference. - `C:/tmp/profgen/design_noise_control.md:189`

- **G6 retention**: every raw file kept, sha256 in the manifest, exact reproduction commands, the
  harness hash pinned before row 1. - `C:/tmp/profgen/design_noise_control.md:193`

### 7. The null gate: threshold, not test - `C:/tmp/profgen/design_noise_control.md:196`

Retained nulls against three candidate thresholds (fraction of the bar36). This table is
descriptive; the design uses 0.5. - `C:/tmp/profgen/design_noise_control.md:198`

| shape | metric | mean/bar36 | t (n=15) | p | trips at 0.25 | at 0.5 | at 1.0 | - `C:/tmp/profgen/design_noise_control.md:201`

|---|---|---|---|---|---|---|---| - `C:/tmp/profgen/design_noise_control.md:202`

| c8 | p50 | 0.7506 | 1.471 | 0.1633 | yes | yes | no | - `C:/tmp/profgen/design_noise_control.md:203`

| c8 | cpu | 0.7488 | 1.629 | 0.1255 | yes | yes | no | - `C:/tmp/profgen/design_noise_control.md:204`

| c64 | p50 | 0.6761 | -1.893 | 0.0793 | yes | yes | no | - `C:/tmp/profgen/design_noise_control.md:205`

| c64 | cpu | 0.8363 | -2.185 | 0.0464 | yes | yes | no | - `C:/tmp/profgen/design_noise_control.md:206`

| c8/c64 | switch, fault | 0.016-0.247 | <1 | >0.6 | no | no | no | - `C:/tmp/profgen/design_noise_control.md:207`

(The four mechanism cells, in case a grouped row is not enough: c8 switch 0.0549 / 0.103 / 0.9194;
c8 fault 0.2471 / 0.464 / 0.6497; c64 switch 0.0446 / 0.084 / 0.9344; c64 fault 0.0163 / 0.031 /
0.9760. t and p are two-sided at df=14; p is not a decision quantity here.) - `C:/tmp/profgen/design_noise_control.md:209`

Note how a test would mislead: only c64 CPU crosses p<0.05, yet all four latency/CPU cells carry an
offset of the same practical size (15.7-17.6 us). Projected to n=36 with s_null, a two-sided test of
the offset against zero would put all four below 5% (p 0.029/0.016/0.006/0.002) and the two c64
cells below a' = 0.00625; with this design's actual statistic, max(s_eff, s_null), all four sit at p
0.036/0.036/0.057/0.020, so none would clear a'. Power, not centering, is what changed. The
magnitude threshold avoids that. The
gate is expected to fire on some cells in the new rotation too if position effects survive full
permutation balance; that is the measurement, not a failure. - `C:/tmp/profgen/design_noise_control.md:213`

An INVALID cell does not license "no difference": it says the block length and host cannot separate
the two arms for that metric at this n. The next lever is then a different block design (shorter
8 s blocks repeated more times, or the same rotation on a quieter host), not more rows of the same
block. - `C:/tmp/profgen/design_noise_control.md:222`

### 8. Host drift vs row noise (descriptive; never decisional) - `C:/tmp/profgen/design_noise_control.md:227`

Within one rep, A_r and S_r share the host's state. Under additive drift common to the pair,
`Var(A) = drift^2 + sigma^2` and `Var(A - S) = 2 sigma^2`, so: - `C:/tmp/profgen/design_noise_control.md:229`

    drift^2 ~= Var(A) - Var(A - S) / 2        (clipped at 0) - `C:/tmp/profgen/design_noise_control.md:232`

Retained rows give the drift share of the row variance: p50 64.9% (c8) / 80.1% (c64), CPU 71.5% /
88.7%, switches 65.9% / 78.3%, faults 30.9% / 0.0%; `r(A,S)` is 0.62-0.90 for p50, CPU and
switches. This is the quantified form of "pairing is the right instrument": most of what a row does
is shared and cancels in the difference. It assumes the drift is additive and shared; a
label-by-position interaction violates the assumption, and the null gate is the check that it does
not. No verdict, bound or exclusion uses this decomposition. - `C:/tmp/profgen/design_noise_control.md:234`

### 9. Unit costs, before and after - `C:/tmp/profgen/design_noise_control.md:241`

The switch and fault prices are measured immediately before row 1 and immediately after the 216th
valid row, with copies of the last round's drivers in `unitcost/round2/` whose only functional
change is an `--out` path; same exe, modes, n and counters (five pairs from `switch_repeat`, then
the fault phase of `unitcost_run`, whose switch and channel phases still run in seconds and are
recorded but unused here). The
originals and their outputs (`unitcost/unitcost.json`, `unitcost/switch_repeat.json`) are the last
round's evidence and are not overwritten. Every new file is recorded. The bounds use `price_max`, the largest
per-switch price observed across the two sessions, because the price only scales an upper bound and
a larger price is the conservative choice. The rule and the recorded scatter (seven executions,
2.03-3.67 us) are in `unitcost/PROVENANCE.md`; the fault price is insensitive (its bound is a few
hundredths of a microsecond). - `C:/tmp/profgen/design_noise_control.md:243`

### 10. Identity, refusal, and what is frozen - `C:/tmp/profgen/design_noise_control.md:255`

Frozen before row 1 and hashed in `identity.json`: both arm binaries, `openloop_loadgen.exe`, the
harness, the report generator, the section 4 rotation table, n, rate, duration, connections,
`AETHER_WORKERS=8`, port 3901. The runner refuses to start if `rows.jsonl` exists without
`--resume`, if an arm hash differs from the frozen value, if the tree diff changed, or if the
rotation would not yield exactly 216 valid rows; with `--resume` it continues only from the first
rep without a valid attempt, under the rule in section 5. No rebuild happens during the block. - `C:/tmp/profgen/design_noise_control.md:257`

### 11. No retroactive application - `C:/tmp/profgen/design_noise_control.md:264`

The rule in section 3 is new. The verdicts of the last round stand exactly as delivered: c64
switch/req resolved+ and c64 fault/req resolved+ (both then excluded by their CPU bound), c8
fault/req resolved- (excluded), everything else not resolved. Recomputing those rows under this
estimator - as section 2 does for sizing - is a design calculation, not a re-decision, and is
labelled as such wherever it appears. - `C:/tmp/profgen/design_noise_control.md:266`

### 12. What this design can and cannot establish - `C:/tmp/profgen/design_noise_control.md:272`

- whether the paired null is centered once label positions, predecessors and shape order are fully
  balanced - the direct answer to the owner's question; - `C:/tmp/profgen/design_noise_control.md:276`

- whether p50, CPU/req, switch/req or fault/req differ between the arms beyond the paired noise, at
  8 pre-declared tests with family-wise 5% control; - `C:/tmp/profgen/design_noise_control.md:278`

- which count mechanisms are excluded by a priced upper bound. - `C:/tmp/profgen/design_noise_control.md:280`

Cannot: - `C:/tmp/profgen/design_noise_control.md:282`

- name a cause. A resolved difference is still "Aether differs from Actix here", not "component Y
  costs the gap". Attribution needs the priced mechanism of section 9 combined with a controlled
  intervention; none is proposed here; - `C:/tmp/profgen/design_noise_control.md:284`

- generalize off this box, this block length (8 s, 3000/s) or these two binaries; - `C:/tmp/profgen/design_noise_control.md:287`

- give p95/p99 verdicts (heavy tails, n=36; reported only); - `C:/tmp/profgen/design_noise_control.md:288`

- prove the null captures every source of noise - only that it captures what a same-binary arm in
  the same rotation can see. A label-by-position interaction would be invisible to it, which is why
  the gate is reported per cell rather than pooled; - `C:/tmp/profgen/design_noise_control.md:289`

- separate a carryover across rep boundaries from row noise: the predecessor mix of each rep's
  first row is not balanced (section 4), so a boundary-specific effect can survive the rotation. - `C:/tmp/profgen/design_noise_control.md:292`

### 13. Sizing disclosure - `C:/tmp/profgen/design_noise_control.md:295`

Every bar in this document is computed from the retained round's paired sds (`design_sizing.py`,
reading `pair/rows.jsonl` and `pair_ext/rows.jsonl`). The new rotation changes the noise structure,
so the new sds may be smaller (if balance removes the position term from the null) or larger (if
the crossed shape order introduces its own). The sizing shows that n=36 is sufficient *if* the
effects and dispersions are at their retained sizes: p50 bar 23.4 us (c8) / 25.0 us (c64) against
retained means of 30.4 / 27.2. It is not a prediction that anything will resolve, and no rule will
be relaxed after the new rows exist. - `C:/tmp/profgen/design_noise_control.md:297`

## 14. Exact commands (run only after approval) - `C:/tmp/profgen/design_noise_control.md:305`

`run_pair_noise.py`, `report_noise.py`, the `unitcost/round2/` driver copies and the `noise`
manifest section do not exist yet: they are the harness for this design, written in `C:/tmp` after
approval and before row 1 - the runner with the identity, refusal and recovery rules of sections 5
and 10, the generator with the estimator of section 3, the copies differing from the originals only
in output path and the `--out` parsing. `gen_manifest.py` gains that `noise` branch and must refuse
an unknown `--round`: today an unknown value falls through to `default_section()`, which rewrites
`MANIFEST.txt`. Every hash is frozen in `identity.json` before the first row, and the independent
reviewer sees all of it before the owner runs it. - `C:/tmp/profgen/design_noise_control.md:333`

### 15. Owner conditions - how each is enforced - `C:/tmp/profgen/design_noise_control.md:342`

| condition (2026-11-15) | enforcement | - `C:/tmp/profgen/design_noise_control.md:344`

|---|---| - `C:/tmp/profgen/design_noise_control.md:345`

| no product-code change | G0 tree HEAD + diff hash before/after; arms built from that tree; voiding on change | - `C:/tmp/profgen/design_noise_control.md:346`

| no speculative optimization | G0's tree HEAD and diff hash prove the product tree did not change; the change set is `C:/tmp` harness only | - `C:/tmp/profgen/design_noise_control.md:347`

| no decision-rule change after results | section 3 is complete and frozen before row 1; the generator encodes it; the report prints the rule's constants next to the verdicts | - `C:/tmp/profgen/design_noise_control.md:348`

| independent review before execution | the reviewer reads this design, the provenance record, the harness and the generator before any row runs | - `C:/tmp/profgen/design_noise_control.md:349`

| no causal interpretation without a controlled intervention | section 12; G5 exclusions are bounds, never causes; section 3 of the report ("causally supported") is empty by construction | - `C:/tmp/profgen/design_noise_control.md:350`

The previous round's C1-C3, scope lock and four report categories are carried over verbatim; G1 now
includes the `mismatch=0` guard that the last report had to disclose as an extra, untriggered
condition. - `C:/tmp/profgen/design_noise_control.md:352`

## 16. Decisions taken here (owner may override before row 1) - `C:/tmp/profgen/design_noise_control.md:356`

- **n = 36**, no extension: three complete super-cycles; ~36-40 minutes. Chosen because it makes
  the p50 bar 23-25 us, below the retained means, while n=24 leaves c8 p50 at 29.7 us - a bar the
  retained effect clears by less than 3%. - `C:/tmp/profgen/design_noise_control.md:358`

- **8-test family, Bonferroni a'=0.00625**: p50, CPU, switches, faults each at two shapes. Costs
  +43% bar; buys that no verdict is an artifact of testing eight things. - `C:/tmp/profgen/design_noise_control.md:361`

- **Null gate at 0.5 x bar**: invalidates a cell when position/carryover can contribute half the
  decision threshold. Retained nulls sit at 0.68-0.84 in the four latency/CPU cells, so under the
  old rotation those cells would be INVALID - the design's honest answer if the new rotation does
  not center them. - `C:/tmp/profgen/design_noise_control.md:363`

- **Mean as estimator, median as center guard**: the mean with a t-interval is exact enough at
  n=36 and its SE is the quantity that shrinks with n; the median guard stops a tail-driven mean. - `C:/tmp/profgen/design_noise_control.md:367`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Next phase - a paired per-round noise control (design; nothing run yet) | 1 | 3 |
| 1. The single question | 7 | 10 |
| 2. What was wrong with the last control, in numbers | 23 | 38 |
| 3. The estimator (pre-registered, complete) | 70 | 38 |
| 4. Rotation (pre-registered): all six orders, shape order crossed | 119 | 6 |
| 5. n, cost, and no extension | 151 | 16 |
| 6. Gates | 172 | 21 |
| 7. The null gate: threshold, not test | 196 | 24 |
| 8. Host drift vs row noise (descriptive; never decisional) | 227 | 9 |
| 9. Unit costs, before and after | 241 | 11 |
| 10. Identity, refusal, and what is frozen | 255 | 6 |
| 11. No retroactive application | 264 | 5 |
| 12. What this design can and cannot establish | 272 | 16 |
| 13. Sizing disclosure | 295 | 7 |
| 14. Exact commands (run only after approval) | 305 | 8 |
| 15. Owner conditions - how each is enforced | 342 | 10 |
| 16. Decisions taken here (owner may override before row 1) | 356 | 11 |

per-file cap: 577 quoted decision lines

