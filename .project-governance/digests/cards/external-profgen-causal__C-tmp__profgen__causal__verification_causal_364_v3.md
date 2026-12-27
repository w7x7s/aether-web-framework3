# Verification report - causal #364 v3 (round 3)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v3.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 23.8 KiB, 401 line(s), sha256 `2640273666a8`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: draft for owner review. Nothing below is frozen, built, or run. This file answers the six points of the first review and the two findings of the second review of `design_causal_364_v2.md` - the analysis unit first, because it changes the numbers, then the seven smaller defects, then what was refused. It is not a measurement and carries no result. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:3`

## Headings

- ### 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them
- ### 4.4 The arithmetic that does not depend on the unit
- ## 5. The analysis unit, and the n rule recomputed (points 3, 6, 7)
- ### 5.1 The finding
- ### 5.2 Measured, not assumed
- ### 5.3 Why v2 could not have run its own reference
- ### 5.4 The layout and the bar
- ### 5.5 Screen precision, corrected
- ### 5.6 Realized caps
- ### 5.7 The seven smaller defects
- ## 6. The rows and the cost (point 4)
- ## 7. #365 (point 5)
- ## 8. What is still undecided
- ## 9. Hashes

## Key lines (verbatim)

- [decision] Status: draft for owner review. Nothing below is frozen, built, or run. This file answers the six points of the first review and the two findings of the second review of `design_causal_364_v2.md` - the analysis unit first, because it changes the numbers, then the seven smaller defects, then what was refused. It is not a measurement and carries no result. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:3`
- [number] So the algebra holds under three premises: (i) `gap`, `L_A` and `X_lat` describe the same request population; (ii) `L_A <= 173.4 us` in that population; (iii) `X_lat >= 0`, which is trivial. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:47`
- [number] **Different blocks, different regime.** The instrumented round that produced 173.4 us had its own p50 at 345 us (c8) and 346 us (c64) (`report_final.txt:174-176`). The paired round that produced 187.8 us recorded per-arm p50 from 464 to 1354 us (`report_noise.txt` run rows). The instrumented block ran a materially lighter regime, so 173.4 is not an upper bound for Aether's window in the loaded block - if anything a more loaded block has a larger window. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:52`
- [decision] **Medians do not add.** Even inside one block, `median(outside) != median(latency) - median(L)`: the identity is per request, and neither the clean block nor the instrumented block has the two quantities joined per request. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:57`
- [number] **What v3 does instead.** It measures `outside_i = latency_i - L_i` per request from joined records (v3 3.1: join key `(peer_port, ordinal)`), reports `median(outside)` and its share of latency, and proves the tiling recovers injected amounts before any block runs (R5, G8). The 14.4 us subtraction is printed only as an indication with the three caveats above, and no family, gate, n or verdict depends on it. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:65`
- [decision] P1 measures `sd(d)`, `sd(n)` at J0 only; P2 measures the internal level sds at J0 only. Neither can bound the *intervention's* scatter `sd_J` without an assumption about how J changes scatter, which is precisely what was refused. P2 also has 20 rows (8 probe-on, 6 probe-off/probe-on pairs), not 14 - the second review's defect 2, fixed. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:135`
- [decision] output: the 20 per-condition sds (8 clean d/n, 12 internal C_out/L/C_back) and nothing else - no mean, no contrast, no verdict; its rows are never in a family (6.3), and its df-3 between term is printed without entering the n choice (11.4). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:149`
- [number] Track #365 is outside this phase. The evidence is that its region (serialization into `write_buf`, 5.68/5.96 us of wall) sits an order of magnitude under the phase's bar (101.7-120 us), and that the response already issues one `write_all` per request (24,003 calls over 24,000 requests, 0 Pending in the frozen io dump). This is not a verdict that #365 is useless and does not close it: #365 remains an open owner A/B candidate with its own arm-level bar, no causal claim, and no instrumentation. If the owner prefers it inside the phase as a labelled negative control, it re-enters at +108 rows and the freeze waits for that instruction. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:343`

## Decision coverage (verbatim)

### Verification report - causal #364 v3 (round 3) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:1`

Status: draft for owner review. Nothing below is frozen, built, or run. This file answers the six
points of the first review and the two findings of the second review of
`design_causal_364_v2.md` - the analysis unit first, because it changes the numbers, then the
seven smaller defects, then what was refused. It is not a measurement and carries no result. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:3`

Inputs: `design_causal_364.md` (v1, superseded), `review_causal_364.md` (the first independent
review), `design_causal_364_v2.md` (superseded, hash in 9), the second review (its findings are
restated in 4.1 and 5.7 from the owner's relay; its full text is not a file on this box),
`design_causal_364_v3.md` (this revision), `n_rule.py`, `n_select.py`, `icc_check.py` (the
arithmetic and the selector). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:8`

### 1. The points, and where each is answered - `C:/tmp/profgen/causal/verification_causal_364_v3.md:16`

| # | point | what was wrong or missing | what changed | where | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:18`

|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:19`

| 1 | the 14.4 us claim | a subtraction of two medians across two blocks was called a proven lower bound | withdrawn as a bound; restated as an indication with three named caveats; replaced by a measured per-request `outside` | v3 1.2, 10.2; section 2 below | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:20`

| 2 | the gate set | gates had prose pass criteria and no named fail criteria | R0-R15 and G8 as tables with method, pass and fail for each | v3 5.1, 5.2 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:21`

| 3 | the n rule | the rule named a formula but not the numbers | quantiles computed; crossing values on the measured contrast sd (256.9 / 304.1 raw, 231.2 / 273.7 with the tie-break); internal table conditioned on the bar the screen produced | v3 6.2, 6.4, 9.4; `n_rule.py` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:22`

| 4 | arms vs usable rows | the excluded rows were not itemised and the re-run cost was not shown | 1,174 recorded / 859 usable / 315 excluded, itemised by source with a mechanical positional rule; cost written out; only retries unbudgeted | v3 8.2, 12.1; section 6 below | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:23`

| 5 | #365 | the reversal could read as a verdict on the track | stated: outside this phase, not a closure, stays an open owner A/B | v3 0.3, 7.4 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:24`

| 6 | the paired variance | `sqrt(2)` in the n rule was an equal-scatter assumption, not a proven step | `sqrt(2)` withdrawn as an assumption; the planning sd is the measured `X = sqrt(sd_J^2 + sd_0^2)` from the P4 screen; what a wrong planning value can and cannot do is argued, not asserted | v3 6.1, 6.2; section 4 below | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:25`

| 7 | **the analysis unit** | 36 values were counted as 36 independent observations; they are 18 clustered pairs, so `t(df 35)` was anti-conservative | unit = sub-block pair; K = 18 clean / 6 internal; `c = 0.8062` at RHO_MAX 0.30; layout doubled to 36 sub-blocks per session, which is why the cost grows | v3 0.5, 6.2, 8.2, 9.1, 9.2; section 5 below | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:26`

| 8 | seven smaller defects | mis-stated screen outputs, P2 20 vs 14, restarts, missing cell bar, `n_select` exit codes, an unused c8 contrast, an S1 warm-up gap | each fixed in place with the fix named | v3 0.5 (table), 6.1, 8.2, 12.1, `n_select.py`; section 5.7 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:27`

### 2. The 14.4 us algebra, written out (point 1) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:31`

1. **Different blocks, different regime.** The instrumented round that produced 173.4 us had its own
   p50 at 345 us (c8) and 346 us (c64) (`report_final.txt:174-176`). The paired round that produced
   187.8 us recorded per-arm p50 from 464 to 1354 us (`report_noise.txt` run rows). The instrumented
   block ran a materially lighter regime, so 173.4 is not an upper bound for Aether's window in the
   loaded block - if anything a more loaded block has a larger window. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:52`

2. **Medians do not add.** Even inside one block, `median(outside) != median(latency) -
   median(L)`: the identity is per request, and neither the clean block nor the instrumented block
   has the two quantities joined per request. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:57`

3. **Only one arm has a window.** Actix cannot be instrumented, so there are no rows in which
   `L_A`, `outside_A` and `X_lat` are jointly measured. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:60`

**What v3 does instead.** It measures `outside_i = latency_i - L_i` per request from joined records
(v3 3.1: join key `(peer_port, ordinal)`), reports `median(outside)` and its share of latency, and
proves the tiling recovers injected amounts before any block runs (R5, G8). The 14.4 us subtraction
is printed only as an indication with the three caveats above, and no family, gate, n or verdict
depends on it. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:65`

### 3. Gates (point 2) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:73`

v3 5.1 lists R0-R15 and v3 5.2 lists G8, each with four fields: what it tests, the method, the pass
criterion, the fail criterion. R15 covers P1-P4, including the screen's 8 usable reps per condition,
its df, and the df-3 between-sub-block term that is printed and not used to choose n. Summary of
the failure semantics: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:75`

| gate group | what a fail means | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:80`

|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:81`

| R0 (tools, synthetic) | tools rewritten and re-hashed; a second failure stops the phase | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:82`

| R1-R4 (identity, clock, cost) | the phase stops with a written ruler verdict | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:83`

| R5-R11 (partition, injection, hazards, migration, skew) | the ruler is unfit at the required tolerance; phase stops | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:84`

| R12 (per-row structure) | the row is aborted; a cell with an aborted row is INVALID | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:85`

| R13-R14 (probe-off exactness, instrumented vs clean) | the instrumented tree is not the clean tree plus a ruler; phase stops | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:86`

| R15 (pilot and screen) | the pilot cannot fix n; phase halts | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:87`

| G8 (in-situ 100 us) | the internal table is INVALID; the phase stops after the injection session | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:88`

No gate is allowed to pass into a "directional" claim (v3 5.3). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:90`

### 4.1 What the reviews were right about - `C:/tmp/profgen/causal/verification_causal_364_v3.md:96`

Pairing does not by itself justify `sqrt(2)`. Within one rep, `Var(A - B) = Var(A) + Var(B) -
2 Cov(A, B)`, and nothing guarantees the covariance is zero. The first draft's `sqrt(2)`
nevertheless did not sit on that pair: `d_r = A_r - X_r` is computed per rep and `sd(d)` is its
measured sd, covariance inside it, with no `sqrt(2)` applied to it. The `sqrt(2)` sat on a different
quantity - the planning sd of the *contrast* `g_r = d_r(J) - d_r(0)` - and there it silently assumed
`sd_J = sd_0`. That assumption was not measured and is withdrawn. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:98`

The second review went one level deeper and was also right: the 36 `g` values v2 planned to
average are not 36 independent observations. They are 18 pairs, and v2's `t(df 35)` prices a
sample the block does not have. Section 5 is that correction. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:105`

### 4.2 The assumption that would justify the factor, stated exactly - `C:/tmp/profgen/causal/verification_causal_364_v3.md:109`

with `Cov_process` treated as `>= 0` (a planning choice, stated as one). `sqrt(2)` is then exactly
the special case `sd_J = sd_0`, i.e. `X = sqrt(2) * sd_0` - an identity at equal scatter, not an
assumption of it. Three points keep the choice honest: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:119`

* The additive form is the conservative end of the range, not a theorem about the realized
  contrast. A negative process correlation could inflate `Var(g)`, and the design does not assume
  one cannot occur - it measures the planning value and, more importantly, computes every verdict
  bar from the block's own paired rows (4.6). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:123`

* The realized contrast's sd is estimated in the block from `sd(g_u)` and `sd(h_u)` (9.1). The
  planning `X` chooses n; it is not used as the verdict's bar. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:127`

* `X` is a bound, and its error is priced: 5.5 prints the delta-method RSE of the screen's `X`
  (18.9-26.7%), which is larger than the 10% tie-break margin. The margin is a partial hedge; the
  realized bar is the guarantee. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:129`

### 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them - `C:/tmp/profgen/causal/verification_causal_364_v3.md:133`

P1 measures `sd(d)`, `sd(n)` at J0 only; P2 measures the internal level sds at J0 only. Neither can
bound the *intervention's* scatter `sd_J` without an assumption about how J changes scatter, which
is precisely what was refused. P2 also has 20 rows (8 probe-on, 6 probe-off/probe-on pairs), not
14 - the second review's defect 2, fixed. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:135`

The correct procedure before choosing n is to measure both terms in the exact regimes the
contrasts run in, before any contrast is computed. That is P4: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:140`

* eight conditions - clean J0@1000, J3@1000, clean J0@3000 pinned, J4@3000 pinned, and the same
  four instrumented (probe on); - `C:/tmp/profgen/causal/verification_causal_364_v3.md:143`

* 4 sub-blocks x 3 reps per condition, 2 usable reps per sub-block, 8 usable per condition, df 7 -
  the sub-block split exists because the block's own unit is a pair, and a flat run of 9 could not
  show that structure; - `C:/tmp/profgen/causal/verification_causal_364_v3.md:145`

* 192 recorded / 128 usable rows, 32 restarts, ~30 min of the owner's time; - `C:/tmp/profgen/causal/verification_causal_364_v3.md:148`

* output: the 20 per-condition sds (8 clean d/n, 12 internal C_out/L/C_back) and nothing else - no
  mean, no contrast, no verdict; its rows are never in a family (6.3), and its df-3 between term is
  printed without entering the n choice (11.4). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:149`

Two distinct regimes matter and the screen covers both: S2's 1000 req/s and S3's pinned workers are
not S1's condition, and a J0-only pilot in S1's regime cannot stand in for either. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:153`

### 4.4 The arithmetic that does not depend on the unit - `C:/tmp/profgen/causal/verification_causal_364_v3.md:156`

The screen's `X` and `X_Q` have the form `sqrt(sd_J^2 + sd_0^2)` regardless of how the rows cluster.
That part of v2 was right and is unchanged. What changed is the df and the divisor - section 5. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:158`

### 5.1 The finding - `C:/tmp/profgen/causal/verification_causal_364_v3.md:165`

v2's clean session is 18 sub-blocks alternating J and J0, 5 reps each, 4 usable, paired rep *i* to
rep *i* of the adjacent sub-block. The 36 values therefore sit in **9 clusters of 4** - and every
rep inside a sub-block shares its restart, its process and its drift. The internal session's 15
values sit in 3 clusters of 5. `t(df 35)` and `t(df 14)` then price a sample the block does not
produce. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:167`

### 5.2 Measured, not assumed - `C:/tmp/profgen/causal/verification_causal_364_v3.md:173`

The groups are not restarts - that block had one, the machine reboot between reps 18 and 19 - so
the estimate measures serial dependence at the pair scale, which is what a sub-block restart exists
to control. The family's condition is c64, where the pair-scale ICC reads 0.000; the noisiest
reading on the box is c8 at 0.458. The pre-registered planning bound is **RHO_MAX = 0.30** - above
the family's condition, below the worst reading. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:189`

### 5.3 Why v2 could not have run its own reference - `C:/tmp/profgen/causal/verification_causal_364_v3.md:195`

Keeping v2's layout but counting it honestly (K = 9, m = 4, df 8, c = sqrt(0.30 + 0.70/4) = 0.6892,
t(0.9875, 8) = 2.752): - `C:/tmp/profgen/causal/verification_causal_364_v3.md:197`

    2.752 * 0.6892 * 217.8 / 3 = 137.7 us  >  120 us cap - `C:/tmp/profgen/causal/verification_causal_364_v3.md:200`

v2's reference case would have halted on its own pre-registered rule. That is a structural defect,
not a rounding one, and it is why the layout changes rather than the cap. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:202`

### 5.4 The layout and the bar - `C:/tmp/profgen/causal/verification_causal_364_v3.md:205`

The unit is the sub-block pair: `g_u` = mean of the 2 paired differences, `sd_u = sd(g_u)` over K
units, `bar_g = t(K-1) * sd_u / sqrt(K)`. The planning bound is `sd_u <= c * X`, - `C:/tmp/profgen/causal/verification_causal_364_v3.md:207`

    c = sqrt(RHO_MAX + (1 - RHO_MAX)/m) = sqrt(0.30 + 0.70/2) = 0.8062   (m = 2) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:210`

so the planned bar is `t(K-1) * c * X / sqrt(K)`. The layout doubles the sub-blocks to 36 per
session: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:212`

| | v2 | v3 | rows (v2 -> v3) | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:215`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:216`

| clean session | 18 sub-blocks x 5 reps, K = 9, m = 4 | 36 sub-blocks x 3 reps, K = 18, m = 2 | 270 -> 324 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:217`

| internal session | 6 sub-blocks x 6 reps, K = 3, m = 5 | 12 sub-blocks x 3 reps, K = 6, m = 2 | 36 -> 36 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:218`

| cap choice (n = 48) | K = 24, m = 4 | K = 24, m = 2 | 270 -> 324 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:219`

Quantiles (two-sided t, computed by `n_rule.py`, no scipy on this box; the df is K-1, not n-1): - `C:/tmp/profgen/causal/verification_causal_364_v3.md:221`

    t(0.9875, 17) = 2.4581     t(0.9875, 23) = 2.3979     (F1, K = 2, a' = 0.025)
    t(0.995833, 5) = 4.2193    t(0.995833, 11) = 3.2081   (F2, K = 6, a' = 0.00833) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:223`

Clean rule, computed from the screen's sds: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:226`

    bar_g_plan(K) = t(1-a'/2, K-1) * c * X / sqrt(K) <= 120 us
    X = max over J in {J3, J4} and over {d, h} of sqrt(sd_J^2 + sd_0^2)
    K = 18 for n = 36, K = 24 for n = 48;  c = 0.8062 - `C:/tmp/profgen/causal/verification_causal_364_v3.md:228`

| screen X (us) | f at c64 | bar_g(36) | bar_g(48) | raw rule | with the 10% tie-break | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:232`

|---|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:233`

| 166.3 | - (c8 equal scatter; descriptive only) | 77.7 | 65.6 | descriptive | same | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:234`

| 217.8 | 1.00 | 101.7 | 85.9 | n = 36 | n = 36 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:235`

| 246.5 | 1.25 | 115.1 | 97.3 | n = 36 | n = 48 (inside the margin) | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:236`

| 277.6 | 1.50 | 129.7 | 109.6 | n = 48 | halt (inside the margin) | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:237`

| 307.7 | 1.73 | 143.7 | 121.4 | halt (above 304.1) | halt | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:238`

| 344.4 | 2.00 | 160.8 | 135.9 | halt | halt | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:239`

`f` is the factor by which the intervention's rep scatter exceeds its J0 partner's at c64
(`sd_J = f * sd_0`, `sd_0 = 154`), i.e. `X = sd_0 * sqrt(f^2 + 1)`; it is a reference reading at the
frozen baseline, not an assumption the rule makes. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:241`

Effective rule, tie-break included: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:245`

    n = 36 for X <= 231.2 us (f <= 1.12);  n = 48 for X <= 273.7 us (f <= 1.47);  halt above - `C:/tmp/profgen/causal/verification_causal_364_v3.md:247`

The raw boundaries are 256.9 (f = 1.34) and 304.1 (f = 1.70). Both columns are printed because an
earlier revision printed the raw rule as the decision while also pre-registering the margin, and the
two disagreed; the tie-break can only choose the larger n or halt earlier. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:249`

Internal rule: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:253`

    bar_Q_plan(K) = t2(1-a'/2, K-1) * c * X_Q / sqrt(K) <= 0.75 * bar_g_plan
    X_Q = max over {C_out, L, C_back}, over J of sqrt(sd_J(Q)^2 + sd_0(Q)^2)
    K = 6 for n = 12, K = 12 for n = 24 - `C:/tmp/profgen/causal/verification_causal_364_v3.md:255`

| bar_g_plan | X_Q at K = 6 (n = 12) | X_Q at K = 12 (n = 24) | equal-scatter level sd, 6 / 12 | tie-break points | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:259`

|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:260`

| 101.7 (reference) | 54.9 us | 102.2 us | 38.8 / 72.3 | 49.4 / 92.0 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:261`

| 120 (cap) | 64.8 us | 120.5 us | 45.8 / 85.2 | 58.3 / 108.5 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:262`

The decision column consumes `X_Q`; the equal-scatter column rewrites the same condition as a level
sd (`X_Q = sqrt(2) * sd_level`). `n_rule.py` and `n_select.py` produce every value above; the
selector exits 0 on a choice, 3 on a halt, 2 on a malformed or incomplete sheet and 4 when any
screen df is below 7, and its `--selftest` asserts 9 labelled cases (6 clean, 3 internal). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:264`

### 5.5 Screen precision, corrected - `C:/tmp/profgen/causal/verification_causal_364_v3.md:269`

Each of P4's 20 sds has df 7, so its relative standard error is `1/sqrt(2*7)` = 26.7%. The
delta-method RSE of `X` is `sqrt(sd_J^4 + sd_0^4) / (sqrt(14) * X^2)`: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:271`

| f | 1.00 | 1.73 | large | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:274`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:275`

| RSE(X) | 18.9% | 21.1% | -> 26.7% | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:276`

**Refused:** the second review's figures of 13.4% / 14.9% / 15.8%. They come from treating `X` as a
single sd; `X^2 = s_J^2 + s_0^2`, each `s^2` has relative variance `2/df = 2/7`, and the two add.
The error is in the direction that makes the screen look better than it is, so the refusal is
recorded rather than softened. The 10% margin is smaller than the correct RSE, which is why the
margin is described as a partial hedge and the realized bar as the protection (4.6, v3 11.4). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:278`

### 5.6 Realized caps - `C:/tmp/profgen/causal/verification_causal_364_v3.md:284`

A cell whose realized `bar_g` (9.1) exceeds 120 us is reported NOT RESOLVED whatever its contrast,
and a co-movement decision needing `bar_mix > 150 us` is not issued (9.3). `bar_mix <= 1.25 *
bar_g`, so at the reference (101.7) the worst co-movement bar is 127.2 us, 68% of the 187.8 gap; at
the cap it is 150.0 us, 80%. A planning miss in either direction can only widen a printed bar. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:286`

### 5.7 The seven smaller defects - `C:/tmp/profgen/causal/verification_causal_364_v3.md:291`

| # | defect (as reviewed) | fix | where | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:293`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:294`

| 1 | "the eight per-condition sds"; the screen produces 20 quantities | 8 clean d/n + 12 internal C_out/L/C_back, itemised | v3 6.1, 8.2 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:295`

| 2 | P2 specified as 20 rows but priced as 14 | 20 rows; pilot P1-P3 = 58, not 52 | v3 6.1, 12.1 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:296`

| 3 | restarts undercounted | 173 restart-class events at 15 s = 43 min, itemised by session | v3 12.1 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:297`

| 4 | a per-cell bar promised but never printed | `n_select.py` prints it per cell, labelled descriptive; no rule uses it | `n_select.py` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:298`

| 5 | `n_select.py` could not distinguish a choice from a halt; missing internal rows exited 0 | exit 0 choice / 3 halt / 2 malformed / 4 df < 7; internal rows required | `n_select.py` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:299`

| 6 | 6.4 quoted a c8 "contrast bar" F1 never runs | the c8 row is labelled descriptive; F1 is c64 only | v3 6.4, 9.1 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:300`

| 7 | `f` read as if `sd_0 = 154` were assumed; S1 had no warm-up rule | 6.2 states they are reference values; 8.2 applies the same positional rule to S1 (144 recorded / 138 usable) | v3 6.2, 8.2 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:301`

**Also refused:** an ICC inflation of a naive bar (the bar is realized at the unit level, so an
inflation would be a second guess stacked on a measurement) and a halt at v2's cost (18 clusters
restore the reference bar for +51 min; affordability is the owner's call, 12.1). Neither refusal
changes a number; both are recorded so the next reviewer sees they were considered. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:303`

### 6. The rows and the cost (point 4) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:310`

1,116 - 801 = 315 rows are recorded and not usable inside the family and screen, all mechanical
warm-ups excluded by position before any value is read; with the pilot's 58 rows the phase is
**1,174 recorded / 859 usable**: - `C:/tmp/profgen/causal/verification_causal_364_v3.md:312`

| source | rows | rule | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:316`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:317`

| S1 | 6 = 1 rep x 3 arms x 2 conditions | first rep after the c8 and c64 server starts | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:318`

| S2 | 108 = 36 sub-blocks x 1 rep x 3 arms | first rep after a server restart | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:319`

| S3 | 108 = same | first rep after each pressure start/stop | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:320`

| I1 | 3 = 1 row x 3 batches | first row after each start | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:321`

| I2 | 12 = 12 sub-blocks x 1 row | same | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:322`

| I3 | 12 = same | same | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:323`

| I4 | 2 = 1 row x 2 settings | same | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:324`

| P4 clean | 48 = 4 conditions x 4 sub-blocks x 1 rep x 3 arms | first rep after the 1-worker restart or a pressure start/stop | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:325`

| P4 internal | 16 = 4 conditions x 4 sub-blocks x 1 row | same | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:326`

| **total** | **315** | 6 + 108 + 108 + 3 + 12 + 12 + 2 + 48 + 16 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:327`

Cost arithmetic (v3 12.1): 1,174 x 9.45 s = 184.9 min; + 43 min restarts (173 events); + 65 min
ruler = 292.9 min = **4 h 53** (range 4:52-4:54 at 9.4-9.5 s/row). Variants: n_internal = 24 ->
1,246 / 907, 5 h 10; n_clean = 48 -> 1,390 / 1,003, 5 h 33; both -> 1,462 / 1,051, 5 h 51. The 315
excluded rows are **inside** the 184.9 min - they are executed like every other row. Retries (v3
8.3) are the only unbudgeted term: one per rep, and a second failure halts the block. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:329`

Against v2: +51 min and +214 recorded rows, for the unit correction of section 5. The pilot's 58
rows are counted as 58 usable because P1's first rep is cold and kept - a cold rep can only inflate
the sd, which moves `X` toward the worse side, never toward a resolution. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:335`

### 7. #365 (point 5) - `C:/tmp/profgen/causal/verification_causal_364_v3.md:341`

Track #365 is outside this phase. The evidence is that its region (serialization into `write_buf`,
5.68/5.96 us of wall) sits an order of magnitude under the phase's bar (101.7-120 us), and that the
response already issues one `write_all` per request (24,003 calls over 24,000 requests, 0 Pending in
the frozen io dump). This is not a verdict that #365 is useless and does not close it: #365 remains
an open owner A/B candidate with its own arm-level bar, no causal claim, and no instrumentation. If
the owner prefers it inside the phase as a labelled negative control, it re-enters at +108 rows and
the freeze waits for that instruction. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:343`

### 8. What is still undecided - `C:/tmp/profgen/causal/verification_causal_364_v3.md:353`

1. P4's sds are unknown until the screen runs; n and the bars are ranges now and numbers later. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:355`

2. The screen's 8 usable reps give an sd an RSE of 26.7% and `X` 18.9-26.7%; the 10% tie-break is a
   partial hedge inside that scatter, and the realized bar is the protection. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:356`

3. The planning bound cannot see between-sub-block scatter before the block; P4's df-3 between term
   is printed and not used (v3 11.4). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:358`

4. `W_wake` still bundles wire + IOCP + reactor wake; `W_repoll` still bundles kernel wait + run
   queue. Both labelled, neither decomposed. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:360`

5. Preemption inside a segment remains inseparable from execution (no QTC on this box). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:362`

6. The injection build's own cost is measured by G8, not assumed in advance. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:363`

7. Whether the measured `median(outside)` is large: that is the phase's own question, and the
   indication in 1.2 may turn out to be wrong. The report says so if it does. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:364`

### 9. Hashes - `C:/tmp/profgen/causal/verification_causal_364_v3.md:369`

Measured at this revision with `sha256sum` on the files as they stand now. The design and this
report are the two files that change with each confirmed fix; the tools change only when a defect
in them is confirmed. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:371`

| file | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:375`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v3.md:376`

| `design_causal_364.md` (v1, superseded) | 502 | 31,608 | `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:377`

| `review_causal_364.md` (first review) | 429 | 25,499 | `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:378`

| `design_causal_364_v2.md` (superseded) | 1,007 | 65,754 | `8dc1e9f0c35a2c1f4d74518aa992b9c028461b7c22673cf3df086d11b38b1a6b` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:379`

| `verification_causal_364_v2.md` (round-2 report, superseded) | 288 | 17,019 | `8cdbda7bcd0cc8b1918e88f2e8e89719103800d4e73f6e9b11548c3645e8906d` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:380`

| `design_causal_364_v3.md` (this revision) | 1,225 | 81,416 | `d46e4b85975d58d1f693e13d2afe6f1c515261f0ddfbf03303d6fbf599ab7a34` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:381`

| `n_rule.py` | 233 | 9,075 | `756c6735ada370c01861a0b0e3fb6e0894ab4676f6e8283f176e05a1b3260377` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:382`

| `n_select.py` | 172 | 6,931 | `14b035f9ed03f7d8fe9f1f8748d9a9ffb7829afd046b68813cd5ce9d9680852c` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:383`

| `icc_check.py` | 101 | 4,687 | `b9a2298f3dcc8cc84b49038c4aa1957ede421f177543aedead079cd4789f0d18` | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:384`

| `verification_causal_364_v3.md` (this file) | - | - | - (does not hash itself) | - `C:/tmp/profgen/causal/verification_causal_364_v3.md:385`

The round-2 report printed `design_causal_364_v2.md` as 913 lines / 58,366 bytes / `20cc4ba3...`.
That table was taken before v2's last edits and is stale, which is exactly the defect this
section exists to prevent: a hash printed next to a draft that was still moving. The value above
is v2 as it was when v3 was copied from it (byte-identical to v3's starting state), and v2 is now
superseded and will not move again. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:387`

The tools named in v3 12.2 and not listed here (`loadgen_ts.rs`, `join_ledger.py`,
`instrument_causal.py`, `pressure.rs`, `echo_probe.rs`, `run_causal.py`, `report_causal.py`,
`gen_manifest_causal.py`, `spin_arm.patch`) either do not exist yet or are phase artifacts written
after freeze approval; each is hashed into the freeze manifest at the moment it is written, and none
is used before it passes R0. A hash of a file that does not exist would be a fabricated number; this
report does not print one. - `C:/tmp/profgen/causal/verification_causal_364_v3.md:393`

Any further confirmed fix changes these values; the freeze manifest records the final set, and a
movement after freeze voids the block (v3 G0). - `C:/tmp/profgen/causal/verification_causal_364_v3.md:400`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification report - causal #364 v3 (round 3) | 1 | 9 |
| 1. The points, and where each is answered | 16 | 10 |
| 2. The 14.4 us algebra, written out (point 1) | 31 | 15 |
| 3. Gates (point 2) | 73 | 14 |
| 4. The paired variance (points 3 and 6) | 94 | 0 |
| 4.1 What the reviews were right about | 96 | 9 |
| 4.2 The assumption that would justify the factor, stated exactly | 109 | 12 |
| 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them | 133 | 17 |
| 4.4 The arithmetic that does not depend on the unit | 156 | 2 |
| 5. The analysis unit, and the n rule recomputed (points 3, 6, 7) | 163 | 0 |
| 5.1 The finding | 165 | 5 |
| 5.2 Measured, not assumed | 173 | 5 |
| 5.3 Why v2 could not have run its own reference | 195 | 5 |
| 5.4 The layout and the bar | 205 | 45 |
| 5.5 Screen precision, corrected | 269 | 10 |
| 5.6 Realized caps | 284 | 4 |
| 5.7 The seven smaller defects | 291 | 13 |
| 6. The rows and the cost (point 4) | 310 | 23 |
| 7. #365 (point 5) | 341 | 7 |
| 8. What is still undecided | 353 | 11 |
| 9. Hashes | 369 | 27 |

per-file cap: 577 quoted decision lines

