# Verification report - causal #364 v2 (round 2)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v2.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 16.6 KiB, 288 line(s), sha256 `8cdbda7bcd0c`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: draft for owner review. Nothing below is frozen, built, or run. This file answers the six points raised in the two reviews of `design_causal_364_v2.md` - the first five carried with their numbers re-audited, the sixth (the paired-variance question) new this round. It is not a measurement and carries no result. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:3`

## Headings

- ## 1. The six points, and where each is answered
- ## 2. The 14.4 us algebra, written out (point 1)
- ## 3. Gates (point 2)
- ## 4. The paired variance and the n rule (points 3 and 6)
- ### 4.1 What the review was right about
- ### 4.2 The assumption that would justify the factor, stated exactly
- ### 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them
- ### 4.4 The re-audited arithmetic (reproduced by `n_rule.py`)
- ### 4.5 What a wrong planning X cannot do
- ### 4.6 What remains unproven in the n rule
- ## 5. The 136 rows and the cost (point 4)
- ## 6. #365 (point 5)
- ## 7. What is still undecided
- ## 8. Hashes

## Key lines (verbatim)

- [number] So the algebra holds under three premises: (i) `gap`, `L_A` and `X_lat` describe the same request population; (ii) `L_A <= 173.4 us` in that population; (iii) `X_lat >= 0`, which is trivial. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:43`
- [number] **Different blocks, different regime.** The instrumented round that produced 173.4 us had its own p50 at 345 us (c8) and 346 us (c64) (`report_final.txt:174-176`). The paired round that produced 187.8 us recorded per-arm p50 from 464 to 1354 us (`report_noise.txt` run rows). The instrumented block ran a materially lighter regime, so 173.4 is not an upper bound for Aether's window in the loaded block - if anything a more loaded block has a larger window. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:48`
- [decision] **Medians do not add.** Even inside one block, `median(outside) != median(latency) - median(L)`: the identity is per request, and neither the clean block nor the instrumented block has the two quantities joined per request. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:53`
- [number] **What v2 does instead.** It measures `outside_i = latency_i - L_i` per request from joined records (v2 3.1: join key `(peer_port, ordinal)`), reports `median(outside)` and its share of latency, and proves the tiling recovers injected amounts before any block runs (R5, G8). The 14.4 us subtraction is printed only as an indication with the three caveats above, and no family, gate, n or verdict depends on it. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:61`
- [decision] The additive form is the conservative end of the range, not a theorem about the realized contrast. Any positive drift correlation common to both conditions can only shrink `Var(g)`; a negative correlation could inflate it, and the design does not assume one cannot occur - it measures the planning value and, more importantly, computes every verdict bar from the block's own paired rows (4.5). A planning miss influences n, never the validity of a verdict. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:113`
- [decision] P1 measures `sd(d)`, `sd(n)` at J0 only; P2 measures the internal level sds at J0 only. Neither can bound the *intervention's* scatter `sd_J` without an assumption about how J changes scatter, which is precisely what was refused. The correct procedure before choosing n is therefore to measure both terms in the exact regimes the contrasts run in, before any contrast is computed. That is P4: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:123`
- [decision] output: the per-condition sds and nothing else - no mean, no contrast, no verdict; its rows are never in a family (6.3). - `C:/tmp/profgen/causal/verification_causal_364_v2.md:132`
- [number] Effective rule, tie-break included: **n = 36 for X <= 276.7 us; n = 48 for X <= 323.1 us; halt above 323.1 us.** Read as a tolerance, the intervention's rep scatter may be up to 1.49x the baseline at n = 36 and 1.84x at n = 48 before the phase is futile. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:162`

## Decision coverage (verbatim)

### Verification report - causal #364 v2 (round 2) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:1`

Status: draft for owner review. Nothing below is frozen, built, or run. This file answers the six
points raised in the two reviews of `design_causal_364_v2.md` - the first five carried with their
numbers re-audited, the sixth (the paired-variance question) new this round. It is not a
measurement and carries no result. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:3`

Inputs: `design_causal_364.md` (v1, superseded), `review_causal_364.md` (the first independent
review), `design_causal_364_v2.md` (the revised pre-registration), `n_rule.py` (the arithmetic of
section 4), `n_select.py` (the selector the design names as the only program allowed to choose n). - `C:/tmp/profgen/causal/verification_causal_364_v2.md:8`

### 1. The six points, and where each is answered - `C:/tmp/profgen/causal/verification_causal_364_v2.md:14`

| # | point | what was wrong or missing | what changed | where | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:16`

|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:17`

| 1 | the 14.4 us claim | a subtraction of two medians across two blocks was called a proven lower bound | withdrawn as a bound; restated as an indication with three named caveats; replaced by a measured per-request `outside` | v2 1.2, 10.2; section 2 below | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:18`

| 2 | the gate set | gates had prose pass criteria and no named fail criteria | R0-R15 and G8 as tables with method, pass and fail for each | v2 5.1, 5.2 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:19`

| 3 | the n rule | the rule named a formula but not the numbers, nor the crossing points | quantiles computed; crossing values on the measured contrast sd (307.4 / 359.1 us raw, 276.7 / 323.1 us with the tie-break); internal table conditioned on the bar the screen produced; tie-break applied in the table itself | v2 6.2, 6.4, 9.4; `n_rule.py`, `n_select.py` | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:20`

| 4 | 816 vs 696 | the 120 rows were not itemised and the re-run cost was not shown | 960 recorded / 824 usable / 136 excluded, itemised by source with a mechanical exclusion rule; cost arithmetic written out; only retries unbudgeted | v2 8.2, 12.1; section 5 below | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:21`

| 5 | #365 | the reversal could read as a verdict on the track | stated: outside this phase, not a closure, stays an open owner A/B | v2 0.3, 7.4 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:22`

| 6 | the paired variance | `sqrt(2)` in the n rule was an equal-scatter assumption, not a proven step from the pilot | `sqrt(2)` withdrawn as an assumption; the planning sd is now the measured `X = sqrt(sd_J^2 + sd_0^2)` from a new eight-condition screen (P4); what a wrong planning value can and cannot do is proved, not asserted | v2 6.1, 6.2; section 4 below | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:23`

### 2. The 14.4 us algebra, written out (point 1) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:27`

1. **Different blocks, different regime.** The instrumented round that produced 173.4 us had its own
   p50 at 345 us (c8) and 346 us (c64) (`report_final.txt:174-176`). The paired round that produced
   187.8 us recorded per-arm p50 from 464 to 1354 us (`report_noise.txt` run rows). The instrumented
   block ran a materially lighter regime, so 173.4 is not an upper bound for Aether's window in the
   loaded block - if anything a more loaded block has a larger window. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:48`

2. **Medians do not add.** Even inside one block, `median(outside) != median(latency) -
   median(L)`: the identity is per request, and neither the clean block nor the instrumented block
   has the two quantities joined per request. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:53`

3. **Only one arm has a window.** Actix cannot be instrumented, so there are no rows in which
   `L_A`, `outside_A` and `X_lat` are jointly measured. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:56`

**What v2 does instead.** It measures `outside_i = latency_i - L_i` per request from joined records
(v2 3.1: join key `(peer_port, ordinal)`), reports `median(outside)` and its share of latency, and
proves the tiling recovers injected amounts before any block runs (R5, G8). The 14.4 us subtraction
is printed only as an indication with the three caveats above, and no family, gate, n or verdict
depends on it. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:61`

### 3. Gates (point 2) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:69`

v2 5.1 lists R0-R15 and v2 5.2 lists G8, each with four fields: what it tests, the method, the pass
criterion, the fail criterion. R15 now covers P1-P4, including the screen's eight usable reps per
condition and its printed df. Summary of the failure semantics: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:71`

| gate group | what a fail means | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:75`

|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:76`

| R0 (tools, synthetic) | tools rewritten and re-hashed; a second failure stops the phase | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:77`

| R1-R4 (identity, clock, cost) | the phase stops with a written ruler verdict | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:78`

| R5-R11 (partition, injection, hazards, migration, skew) | the ruler is unfit at the required tolerance; phase stops | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:79`

| R12 (per-row structure) | the row is aborted; a cell with an aborted row is INVALID | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:80`

| R13-R14 (probe-off exactness, instrumented vs clean) | the instrumented tree is not the clean tree plus a ruler; phase stops | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:81`

| R15 (pilot and screen) | the pilot cannot fix n; phase halts | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:82`

| G8 (in-situ 100 us) | the internal table is INVALID; the phase stops after the injection session | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:83`

No gate is allowed to pass into a "directional" claim (v2 5.3). - `C:/tmp/profgen/causal/verification_causal_364_v2.md:85`

### 4.1 What the review was right about - `C:/tmp/profgen/causal/verification_causal_364_v2.md:91`

Pairing does not by itself justify `sqrt(2)`. Within one rep, `Var(A - B) = Var(A) + Var(B) -
2 Cov(A, B)`, and nothing guarantees the covariance is zero. The first draft's `sqrt(2)`
nevertheless did not sit on that pair: `d_r = A_r - X_r` is computed per rep and `sd(d)` is its
measured sd, covariance inside it, with no `sqrt(2)` applied to it. The `sqrt(2)` sat on a different
quantity - the planning sd of the *contrast* `g_r = d_r(J) - d_r(0)` - and there it silently assumed
`sd_J = sd_0`. That assumption was not measured and is now withdrawn. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:93`

### 4.2 The assumption that would justify the factor, stated exactly - `C:/tmp/profgen/causal/verification_causal_364_v2.md:100`

`sqrt(2)` is the special case `sd_J = sd_0`, i.e. `X = sqrt(2) * sd_0`. Two further points keep the
choice honest: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:110`

* The additive form is the conservative end of the range, not a theorem about the realized
  contrast. Any positive drift correlation common to both conditions can only shrink `Var(g)`; a
  negative correlation could inflate it, and the design does not assume one cannot occur - it
  measures the planning value and, more importantly, computes every verdict bar from the block's own
  paired rows (4.5). A planning miss influences n, never the validity of a verdict. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:113`

* The realized contrast's sd is estimated in the block from `sd(g)` and `sd(h)` (9.1). The planning
  `X` chooses n; it is not used as the verdict's bar. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:118`

### 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them - `C:/tmp/profgen/causal/verification_causal_364_v2.md:121`

P1 measures `sd(d)`, `sd(n)` at J0 only; P2 measures the internal level sds at J0 only. Neither can
bound the *intervention's* scatter `sd_J` without an assumption about how J changes scatter, which
is precisely what was refused. The correct procedure before choosing n is therefore to measure both
terms in the exact regimes the contrasts run in, before any contrast is computed. That is P4: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:123`

* eight conditions - clean J0@1000, J3@1000, clean J0@3000 pinned, J4@3000 pinned, and the same
  four instrumented (probe on); - `C:/tmp/profgen/causal/verification_causal_364_v2.md:128`

* 9 reps per condition, 8 usable (first rep after a restart or pressure start excluded), df 7; - `C:/tmp/profgen/causal/verification_causal_364_v2.md:130`

* 144 recorded / 128 usable rows, ~24 min of the owner's time; - `C:/tmp/profgen/causal/verification_causal_364_v2.md:131`

* output: the per-condition sds and nothing else - no mean, no contrast, no verdict; its rows are
  never in a family (6.3). - `C:/tmp/profgen/causal/verification_causal_364_v2.md:132`

Two distinct regimes matter and the screen covers both: S2's 1000 req/s and S3's pinned workers are
not S1's condition, and a J0-only pilot in S1's regime cannot stand in for either. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:135`

### 4.4 The re-audited arithmetic (reproduced by `n_rule.py`) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:138`

    t(0.9875, 35) = 2.3420      t(0.9875, 47) = 2.3155     (F1, K = 2, a' = 0.025)
    t(0.995833, 14) = 3.0688    t(0.995833, 29) = 2.8316   (F2, K = 6, a' = 0.00833) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:140`

Clean rule, computed from the screen's sds: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:143`

    bar_g(n) = t(1-a'/2, n-1) * X / sqrt(n) <= 120 us
    X = max over J in {J3, J4}, over {d, h} of sqrt(sd_J^2 + sd_0^2) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:145`

| screen X (us) | f at c64 | bar_g(36) | bar_g(48) | raw rule | with the 10% tie-break | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:148`

|---|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:149`

| 166.3 | - (c8 reference, equal scatter) | 64.9 | 55.6 | c8 descriptive | same | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:150`

| 217.8 | 1.00 | 85.0 | 72.8 | n = 36 | n = 36 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:151`

| 246.5 | 1.25 | 96.2 | 82.4 | n = 36 | n = 36 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:152`

| 277.6 | 1.50 | 108.4 | 92.8 | n = 36 | n = 48 (inside the margin) | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:153`

| 307.4 | 1.73 | 120.0 | 102.7 | n = 36 boundary | n = 48 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:154`

| 344.4 | 2.00 | 134.4 | 115.1 | n = 48 | halt (inside the margin) | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:155`

| 359.1 | 2.11 | 140.1 | 120.0 | n = 48 boundary | halt | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:156`

| above 359.1 | above 2.11 | >140 | >120 | halt | halt | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:157`

`f` is the factor by which the intervention's rep scatter exceeds its J0 partner's at c64
(`sd_J = f * sd_0`, `sd_0 = 154`), i.e. `X = sd_0 * sqrt(f^2 + 1)`. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:159`

Effective rule, tie-break included: **n = 36 for X <= 276.7 us; n = 48 for X <= 323.1 us; halt
above 323.1 us.** Read as a tolerance, the intervention's rep scatter may be up to 1.49x the
baseline at n = 36 and 1.84x at n = 48 before the phase is futile. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:162`

The re-audit found a real inconsistency in the previous revision: the table printed the raw
boundaries as its decision while the design also pre-registered the 10% tie-break, and the two
disagreed at 277.6 and 344.4 us. The table now prints both columns, and the tolerance sentence
quotes the tie-broken values (1.49x / 1.84x, not 1.73x / 2.11x). This is a rule change made before
any data exists; it is strictly stricter - it can only choose a larger n or halt earlier. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:166`

Internal rule: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:172`

    bar_Q(n) = t2(1-a'/2, n-1) * X_Q / sqrt(n) <= 0.75 * bar_g_plan
    X_Q = max over {C_out, L, C_back}, over J of sqrt(sd_J(Q)^2 + sd_0(Q)^2) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:174`

| bar_g_plan | X_Q at n = 15 | X_Q at n = 30 | equal-scatter level sd, 15 / 30 | tie-break points | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:177`

|---|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:178`

| 65 | 61.5 us | 94.3 us | 43.5 / 66.7 | 55.4 / 84.9 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:179`

| 85 | 80.5 us | 123.3 us | 56.9 / 87.2 | 72.4 / 111.0 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:180`

| 120 | 113.6 us | 174.1 us | 80.3 / 123.1 | 102.2 / 156.7 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:181`

The decision column consumes `X_Q`; the equal-scatter column is the same condition rewritten as a
level sd (`X_Q = sqrt(2) * sd_level`), for comparison with earlier drafts. The tie-break applies to
`X_Q` the same way: a measured value inside a margin takes the larger n or the halt. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:183`

Screen precision: eight usable reps give an sd a relative standard error near 27% and `X` near
19% (half of the RSE of `X^2`). The pre-registered 10% margin is therefore *less* than the
estimator's own scatter on `X`; it is a partial hedge, not a guarantee. What guarantees that a
planning miss cannot become a false claim is 4.5, not the margin. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:187`

### 4.5 What a wrong planning X cannot do - `C:/tmp/profgen/causal/verification_causal_364_v2.md:192`

* too small (screen under-estimated `X`): the realized bar is wider than planned and the phase
  reports **NOT RESOLVED at that bar** - a printed, truthful outcome, never a resolution the data do
  not support; - `C:/tmp/profgen/causal/verification_causal_364_v2.md:198`

* too large: it costs time and narrows the bar more than needed; nothing else. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:201`

The realized bar and the realized `X` are printed with every verdict. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:203`

### 4.6 What remains unproven in the n rule - `C:/tmp/profgen/causal/verification_causal_364_v2.md:205`

The screen measures the same regime the block will run, but at 8 reps per condition and in its own
session. A systematic difference between screen and block sessions (thermal, frequency, another
process) is not estimable from the screen; the realized bar is what governs the verdict, and the
screen's df is printed beside every choice. The internal step may legitimately end at n = 30 or at a
halt if the level sds (especially `sd(L)`) are large; that is a permitted outcome, priced in 12.1
(n_internal = 30 costs ~4 h 04), not a design failure. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:207`

### 5. The 136 rows and the cost (point 4) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:216`

960 recorded - 824 usable = 136, all mechanical warm-ups, excluded by position before any value is
read: - `C:/tmp/profgen/causal/verification_causal_364_v2.md:218`

| source | rows | rule | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:221`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:222`

| S2 | 54 = 18 sub-blocks x 1 rep x 3 arms | first rep after a server restart | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:223`

| S3 | 54 = same | first rep after each pressure start/stop | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:224`

| I2 | 6 = 2 settings x 3 sub-blocks x 1 rep | 5 usable of 6 per sub-block | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:225`

| I3 | 6 = same | same | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:226`

| P4 clean screen | 12 = 4 conditions x 1 rep x 3 arms | first rep after the 1-worker restart or a pressure start/stop | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:227`

| P4 internal screen | 4 = 4 conditions x 1 row | same | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:228`

| **total** | **136** | 54 + 54 + 6 + 6 + 12 + 4 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:229`

Cost arithmetic (v2 12.1): (816 family + 144 screen) x 9.45 s = 151.2 min; + 6 min restarts; + 65
min ruler; + 10 min pilot P1-P3 = 232.2 min = **3 h 52** (range 3:51-3:53 at 9.4-9.5 s/row).
Variants: n_internal = 30 -> 4 h 04; n_clean = 48 -> 4 h 21; both -> 4 h 32. The 136 excluded rows
are **inside** the 151.2 min - they are executed like every other row. Retries (v2 8.3) are the only
unbudgeted term: one per rep, and a second failure halts the block. The screen is the price of this
round's correction: +17 min over the previous 3 h 29, buying a measured `sd_J` in place of an
assumed one. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:231`

### 6. #365 (point 5) - `C:/tmp/profgen/causal/verification_causal_364_v2.md:241`

Track #365 is outside this phase. The evidence is that its region (serialization into `write_buf`,
5.68/5.96 us of wall) sits an order of magnitude under the phase's bar (85-120 us), and that the
response already issues one `write_all` per request (24,003 calls over 24,000 requests, 0 Pending
in the frozen io dump). This is not a verdict that #365 is useless and does not close it: #365
remains an open owner A/B candidate with its own arm-level bar, no causal claim, and no
instrumentation. If the owner prefers it inside the phase as a labelled negative control, it
re-enters at +108 rows and the freeze waits for that instruction. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:243`

### 7. What is still undecided - `C:/tmp/profgen/causal/verification_causal_364_v2.md:253`

1. P4's sds are unknown until the screen runs; n and the bars are ranges now and numbers later. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:255`

2. The screen's 8 usable reps give an sd a relative standard error near 27% and `X` near 19%; the
   10% tie-break is a partial hedge inside that scatter, and the realized bar is the protection. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:256`

3. `W_wake` still bundles wire + IOCP + reactor wake; `W_repoll` still bundles kernel wait + run
   queue. Both labelled, neither decomposed. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:258`

4. Preemption inside a segment remains inseparable from execution (no QTC on this box). - `C:/tmp/profgen/causal/verification_causal_364_v2.md:260`

5. The injection build's own cost is measured by G8, not assumed in advance. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:261`

6. Whether the measured `median(outside)` is large: that is the phase's own question, and the
   indication in 1.2 may turn out to be wrong. The report says so if it does. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:262`

### 8. Hashes - `C:/tmp/profgen/causal/verification_causal_364_v2.md:267`

Existing files (measured at this revision): - `C:/tmp/profgen/causal/verification_causal_364_v2.md:269`

| file | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:271`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v2.md:272`

| `design_causal_364.md` (v1, superseded) | 502 | 31,608 | `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956` | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:273`

| `review_causal_364.md` | 429 | 25,499 | `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80` | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:274`

| `design_causal_364_v2.md` | 913 | 58,366 | `20cc4ba3a6bf9c8d393bc4ce58290dfdfba4b69697e56bcecc0d37fa4bdf2b23` | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:275`

| `n_rule.py` | 118 | 4,020 | `efdfe944100fbf9bc4f0ca31623db9ef108071bc9cc4189e551bb2e49b03a57d` | - `C:/tmp/profgen/causal/verification_causal_364_v2.md:276`

These are the hashes at this revision, after the corrections named in section 1. Any further confirmed
fix changes them; the freeze manifest records the final values, and a movement after freeze voids the
block (v2 G0).
The manifest itself is written at freeze and is the only document allowed to carry the frozen set. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:278`

The proposed tools (`loadgen_ts.rs`, `join_ledger.py`, `instrument_causal.py`, `pressure.rs`,
`echo_probe.rs`, `run_causal.py`, `report_causal.py`, `gen_manifest_causal.py`, `spin_arm.patch`)
do not exist yet and therefore have no hash. They are written after the owner's freeze approval,
each is hashed into the freeze manifest at the moment it is written, and none is used before it
passes R0. A hash of a file that does not exist would be a fabricated number; this report does not
print one. - `C:/tmp/profgen/causal/verification_causal_364_v2.md:283`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification report - causal #364 v2 (round 2) | 1 | 7 |
| 1. The six points, and where each is answered | 14 | 8 |
| 2. The 14.4 us algebra, written out (point 1) | 27 | 15 |
| 3. Gates (point 2) | 69 | 13 |
| 4. The paired variance and the n rule (points 3 and 6) | 89 | 0 |
| 4.1 What the review was right about | 91 | 6 |
| 4.2 The assumption that would justify the factor, stated exactly | 100 | 9 |
| 4.3 Why P1/P2 cannot settle it, and the procedure that replaces them | 121 | 12 |
| 4.4 The re-audited arithmetic (reproduced by `n_rule.py`) | 138 | 40 |
| 4.5 What a wrong planning X cannot do | 192 | 5 |
| 4.6 What remains unproven in the n rule | 205 | 6 |
| 5. The 136 rows and the cost (point 4) | 216 | 18 |
| 6. #365 (point 5) | 241 | 7 |
| 7. What is still undecided | 253 | 9 |
| 8. Hashes | 267 | 17 |

per-file cap: 577 quoted decision lines

