# Causal phase #364 - pre-registration v3.4 (DRAFT for owner review, NOT frozen)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/design_causal_364_v34.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 118.3 KiB, 1715 line(s), sha256 `bafce148a237`
- modified: 2026-11-18

## Gist (first paragraph of the read window, verbatim)

- P1 - null contrast: 10 reps of the J0@c64 clean cell (30 rows) in S1's exact structure and rotation. Gives `sd(d)`, `sd(n)` at the baseline. - `C:/tmp/profgen/causal/design_causal_364_v34.md:750`

## Headings (newest 8 of a chronology)

- ### 11.1 No decomposition and no cause
- ### 11.2 Segments, wakes and the scheduler
- ### 11.3 Resolution
- ### 11.4 What the planning bound cannot see
- ## 12. Cost and artifacts
- ### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row
- ### 12.2 Artifacts, hashed and frozen before row 1
- ## 13. What the owner is being asked to review (not approve a run)

## Key lines (verbatim)

- [decision] Why a screen and not a projection: the contrast's planning variance is `X_u = sqrt(sd_u,J^2 + sd_u,0^2)` (6.2), and P1/P2 see only J0. Without P4 the term `sd_u,J` would have to be assumed equal to `sd_u,0`, which is exactly the assumption the review refused. P4 measures both terms in the conditions the block uses - including S2's 1000 req/s regime and S3's pinned workers, which are not S1's condition. The sub-block split inside each condition exists because the block's own unit is a sub-block pair (0.5); a screen of 8 consecutive reps per condition could not see that structure, and a screen of 4 sub-blocks could not give the unit sd a usable df. - `C:/tmp/profgen/causal/design_causal_364_v34.md:796`
- [decision] **What the pilot measures, and what it does not.** `d_r = A_r - X_r` is computed per rep, so `sd(d)` **is** the paired-difference sd: `Var(d) = Var(A) + Var(X) - 2 Cov(A, X)` is exactly the quantity measured, with its covariance term inside it. Aether and Actix are never treated as independent measurements, and no `sqrt(2)` is applied to that pair. What P1 and P2 cannot give from J0 rows is the scatter of the *contrast* `g_r = d_r(J) - d_r(0)`; that is what P4 measures. - `C:/tmp/profgen/causal/design_causal_364_v34.md:811`
- [decision] `X` is a **planning bound**, not an exact planning sd. If `Cov_process` is negative, `X` is optimistic - and that is why no verdict is `X`-based (9.1): every bar a verdict uses is realized from the block's own rows, so an optimistic plan widens a printed bar and cannot manufacture a resolution. `sqrt(2)` appears only as the equal-scatter identity `X = sqrt(2) * sd_0`; it is never assumed. - `C:/tmp/profgen/causal/design_causal_364_v34.md:825`
- [decision] The asymmetry is deliberate and is the owner's point-1 safeguard: the screen's own uncertainty may push the choice to more units, never to a halt and never below the point estimate. `X_hi` is used only on the n = 36 side; the n = 48 side and the halt are decided on the point estimate, so noise in the screen can add 12 units, never end the phase. - `C:/tmp/profgen/causal/design_causal_364_v34.md:852`
- [number] **Why D.** The verdict bar is `t * sd_u / sqrt(K)` with `sd_u` measured over K units, which assumes the units are not serially dependent. They are adjacent sub-blocks in one session, so they can be. On the frozen noise block the pair-scale lag-1 of c64 `d` is +0.207 (+0.105 on c8 `d`, -0.251 on c64 `h`); at 18 pairs its standard error is ~0.24, so it is a bound in the conservative direction, not a precise estimate. Var(mean) of a stationary AR(1) series is inflated by (1 + 2 rho1), so planning carries `D = sqrt(1 + 2*0.21)` (0.21 = the measured c64 value rounded up) and every realized bar is multiplied by `sqrt(max(1, 1 + 2 rho1_measured))` for its own cell. Neither factor can shrink a bar. This is the same defect v2 had with the unit, one level down: assuming zero serial dependence because it had not been measured. It costs ~19% of bar width (83.8 -> 99.9 us at K = 18 on the measured scale) and it is paid in n, not in validity. - `C:/tmp/profgen/causal/design_causal_364_v34.md:857`
- [number] Rows 1-5 hold the measured c64 pair scale (102.3) fixed and vary the intervention's scatter; rows 6-8 hold equal scatter and ask what the three within-pair correlations would imply (108.9 = 154/sqrt(2) at rho = 0; 124.2 at 0.30; 131.5 at 0.458). The first row is the reference and it clears the cap by **1.2 us**. - `C:/tmp/profgen/causal/design_causal_364_v34.md:895`
- [number] Switch points on `X_u` at equal scatter: **n = 36 up to 146.2 us; n = 48 up to 205.7 us; halt above.** At the measured pair scale those read as f <= 1.02 and f <= 1.74. Three consequences worth stating before the screen runs: (a) the margin at the reference is 1%, so **n = 48 is the honest expectation** unless P4 reproduces the pair scale closely, and 12.1 prices it; (b) if the pairs were independent (s0 = 108.9), equal scatter would already select 48 - the measured negative within-pair correlation, not a modelling choice, is what makes 36 possible at all; (c) at the frozen c64 rep sd a halt requires a within-pair correlation above 0.78, against 0.458 on the noisiest measured cell (0.6, point 1). - `C:/tmp/profgen/causal/design_causal_364_v34.md:900`
- [number] The reference is now measured, not an equal-scatter identity: the frozen noise block's c64 pair scale is sd_pair = 102.3 us (18 pairs; ANOVA ICC 0.000, pair-sd rho_hat -0.117), so `X_u = sqrt(2) * 102.3 = 144.7 us` and the planning bar is `2.4581 * 144.7 * 1.1916 / sqrt(18)`: **99.9 us at K = 18** and **84.4 us at K = 24** (6.2's first row; `n_rule.py` prints both). The same two bars without the drift guard are 83.8 and 70.8 us; the guard costs 16.1 and 13.6 us, and that is the honest price of not assuming zero serial dependence (6.2, "Why D"). - `C:/tmp/profgen/causal/design_causal_364_v34.md:982`

## Decision coverage (verbatim)

### Causal phase #364 - pre-registration v3.4 (DRAFT for owner review, NOT frozen) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1`

Status: v3.4, written to answer the independent review of v3.3 (2026-11-18). Nothing here has
been built or measured. Nothing may be measured until (a) this file and every tool it names are frozen with
their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is
owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v34.md:3`

Supersedes: `design_causal_364_v33.md` (1,608 lines, 112,237 bytes,
sha256 `37379f5cfdcf895ead4cc65c320f737d7dc490b706eaeeee22920af4b2958b3f`), which superseded
`design_causal_364_v32.md` (1,569 lines, 108,773 bytes,
sha256 `7c6f95a5fd0fddd5c58730f12b4734175c4406acc373a386be9b206be7cbb34c`), which superseded
`design_causal_364_v31.md` (1,438 lines, 97,948 bytes,
sha256 `1f177d4c98e106553f4598e4b4521c1aa87321f76183eed40d2ad2332d7c8110`), which superseded
`design_causal_364_v3.md` (1,225 lines, 81,416 bytes,
sha256 `d46e4b85975d58d1f693e13d2afe6f1c515261f0ddfbf03303d6fbf599ab7a34`), which superseded
`design_causal_364_v2.md` (1,007 lines, 65,754 bytes, sha256 `8dc1e9f0…`), which superseded
`design_causal_364.md` (502 lines, 31,608 bytes,
sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`). All stay on disk.
Answers: the third owner review (2026-11-16, the four points recorded in 0.6), the first review
(`review_causal_364.md`, 429 lines, 25,499 bytes,
sha256 `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80`), the second
review (restated in `verification_causal_364_v3.md`, sections 4.1 and 5.7), the third
(`review_causal_364_v31.md`) and the fourth (`review_causal_364_v33.md`). - `C:/tmp/profgen/causal/design_causal_364_v34.md:8`

**Revision 3.4.** An independent reader audited v3.3 against its own tools and returned
SHOULD-FIX (`review_causal_364_v33.md`, 2026-11-18): one major and six minor findings, each
reproduced from the files before it was adopted; N1 and N3-N9 of the previous round closed, and one
part of N2 did not. This revision changes:
**the G0 design binding (10.1).** `run_causal.py` named the superseded v3.2 as its design
artifact, so a block frozen under v3.3 would have recorded the wrong document's hash, and no
check could see it because the old file was present. The artifact is now derived from a version
constant and pinned by SHA-256; the selftest fails and `--check` exits 2 if the bound file is not
the pinned one, so the runner and the design must be frozen as a pair (10.1, 12.2).
**The report refuses a structurally incomplete unit file (10.3).** A clean cell with no exactly-one
internal counterpart used to reach `verdict([])` and end the report in a traceback; a repeated unit
index was accepted as K units. Both are now refused whole, `refused: ...` and exit 3, before a line
of the report is printed (10.3, 12.2).
**The baseline bar is printed for every cell (9.5).** The `bar@18` / `bar@6` column was filled only
for a resolved cell above the plan K, which left the boundary cell the column exists for reading
`-`; it is now computed and printed for every cell, INVALID and over-cap included (9.5).
**The padding label covers the co-movement decision (9.3, 9.5).** The same decision is taken again
at the pre-registered bars (`bar_g` at K_u = 18, `bar_Q` at K_Q = 6); a decision the baseline shape
would not have reached prints `padding-dependent` with the baseline status. Padding can move a
decision by leaving one term inside where the wider baseline bars left two (9.3, 9.5).
**`moved_fields` names a deletion (10.1).** It iterated the current identity only, so a tool
removed from `ARTIFACTS` after the freeze passed both G0 comparisons; it now walks the union of
frozen and current names (12.2).
**The mutation sweep covers `report_causal.py` (12.2).** The 56 mutants targeted the runner, the
rule and the frozen noisearmor; the tool this revision rewrote had none. Fourteen report mutants
join the sweep - cap status, null gate, drift floor, both padding clauses, the plan-K label, the
internal baseline, the co-movement gate, the registered K, the sign screen, the mix ceiling, the
structural refusals, and the two halves of the decision label (12.2).
One limit is stated rather than fixed: `report_causal.py` can verify that a cell's `K` units carry
distinct indices, but not that they are the units the schedule ran - a consistently relabelled pair
or a value duplicated under distinct indices is provenance G0 does not cover (10.3, 12.2). v3.3 and
its verification stay on disk with their hashes, and every claim of the v3.3 record this revision
shows to be wrong is listed in `verification_causal_364_v34.md` rather than deleted. - `C:/tmp/profgen/causal/design_causal_364_v34.md:25`

**Revision 3.3.** An independent reader audited v3.2 against its own tools and returned
SHOULD-FIX (`review_causal_364_v32.md`, 2026-11-18): one critical, three major and five minor
findings, each reproduced from the files before it was adopted. This revision changes:
`report_causal.py` turns a realized bar over the 120 us cap into the status `NOT RESOLVED (cap)`
instead of a footnote beside a verdict (6.2, 12.2); a co-movement decision is refused, not printed,
when the F1 cell it follows is INVALID (10.2, 12.2); the padding label now also fires when the
median, not only the mean, is inside the pre-registered bar (9.5); both report loops refuse a cell
whose K is not one of the two registered counts (9.1, 9.2); and the restart ledger is one number
again: the runner counted a pressure epoch once where this document counts its start and its stop,
so the tool printed 213 where 12.1 said 247, and 12.1's own itemisation had dropped the pilot's six
server starts. The rule is unchanged - one event is one server start, one pressure start or one
pressure stop - and both sides now derive **253 events at 15 s = 63.25 min, 5 h 43**; the design's
run-time rows move by the same six events (6 h 04 / 6 h 26 / 6 h 47). `validate_plan` now refuses a
plan whose restart ledger or block minutes differ from the priced figures, and
`moved_fields` names a program the frozen identity does not carry instead of raising. v3.2 and its
verification stay on disk with their hashes; every superseded figure is listed in
`verification_causal_364_v33.md` rather than deleted, including the two v3.2 claims
(`verification_causal_364_v32.md` M4 and m4) this revision shows were wrong. - `C:/tmp/profgen/causal/design_causal_364_v34.md:59`

### 0.1 The three owner rulings, applied - `C:/tmp/profgen/causal/design_causal_364_v34.md:94`

| # | owner ruling (session 2026-11-16) | v2 | - `C:/tmp/profgen/causal/design_causal_364_v34.md:96`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v34.md:97`

Ruling 2 is a material change to an item the owner approved. It is stated here in full so the
owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v34.md:102`

### 0.2 The twelve confirmed blockers, and where each is answered - `C:/tmp/profgen/causal/design_causal_364_v34.md:105`

| id | defect | v2 | - `C:/tmp/profgen/causal/design_causal_364_v34.md:107`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v34.md:108`

| B1 | window excludes the read wait; W_in structurally zero | the ledger includes everything outside the window (3.3, 3.4); W_in is expected zero and is a structural gate (R12) | - `C:/tmp/profgen/causal/design_causal_364_v34.md:109`

| B3 | QTC unusable (~1.6 us/read, ~100k cycles/transition) | QTC removed from every reported quantity (3.6, 4.6); cycle-derived numbers from the prior round are withdrawn as durations (1.3) | - `C:/tmp/profgen/causal/design_causal_364_v34.md:111`

### 0.3 Why #365 is not an arm of this phase - `C:/tmp/profgen/causal/design_causal_364_v34.md:122`

The owner approved including the byte-writer A/B. Re-derived against the real write path, the
lever cannot reach this phase's resolution: - `C:/tmp/profgen/causal/design_causal_364_v34.md:124`

1. The route already assembles the whole response in `write_buf` and issues **one** `write_all`
   plus `flush` (`app.rs:4300-4333`). The frozen io dump records slot 1 at 24,003 calls for
   24,000 requests (`c64_D_p1_r1_io.txt:4`): 1.0001 transport writes per request and 0 Pending.
   A byte-writer variant cannot reduce a call count that is already one. - `C:/tmp/profgen/causal/design_causal_364_v34.md:127`

2. The region a byte-writer could touch is the serialization into `write_buf`: the `response`
   guard self time is 5.68 us (c8) and 5.96 us (c64) of wall (`report_final.txt:28-29`). The
   contrast bar this phase works with is about 100-120 us (6.2). A patch confined to that region is
   a null by construction, at the same kind of distance that made J1 a guaranteed null. - `C:/tmp/profgen/causal/design_causal_364_v34.md:131`

3. What the write *call* costs is not server serialization: the wall bracket around it is
   121.9/127.7 us/req (`report_final.txt:179-180`) and it includes inline loopback delivery and
   any preemption. No byte-writer patch changes that; only the transport would. - `C:/tmp/profgen/causal/design_causal_364_v34.md:135`

### 0.4 The six owner notes, mapped - `C:/tmp/profgen/causal/design_causal_364_v34.md:148`

1. **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified
   against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v34.md:150`

2. **Wake vs Repoll** - split at task granularity with a waker proxy and five pre-registered
   hazard rules (3.3). On this shape the in-window suspension is zero; the split's work is in the
   pre-window term, where the read wait actually lives. - `C:/tmp/profgen/causal/design_causal_364_v34.md:152`

3. **948 vs 972** - both are real and measure different things; the resolved table and v2's own
   row arithmetic are in section 8.1. v2 prints recorded and usable separately, everywhere. - `C:/tmp/profgen/causal/design_causal_364_v34.md:155`

4. **Non-overlap of the components** - proved as a tiling, not asserted (3.5), and a tool-level
   gate recovers known amounts from synthetic ledgers before any hardware is touched (R0). - `C:/tmp/profgen/causal/design_causal_364_v34.md:157`

### 0.5 The second review: the analysis unit, and the seven smaller corrections - `C:/tmp/profgen/causal/design_causal_364_v34.md:164`

The family's condition is c64, where the measured pair-scale ICC is 0.000; the noisiest reading on
the box is c8 at 0.458. v3's answer was a planning bound, **RHO_MAX = 0.30** - above the family's
condition, below the worst reading - and a planning factor `c`. **Both are withdrawn in v3.1**
(0.6): the screen now measures the unit sd, so no correlation estimate enters the rule. The
paragraphs below record v3's reasoning and its price, because the layout they produced is the one
v3.1 keeps. - `C:/tmp/profgen/causal/design_causal_364_v34.md:190`

    t(17) = 2.458,  c(0.30, m=2) = 0.8062,  sqrt(18) = 4.243       [v3, withdrawn]
    2.458 * 0.8062 * 217.8 / 4.243 = 101.7 us  (the c64 equal-scatter reference) - `C:/tmp/profgen/causal/design_causal_364_v34.md:203`

**What was refused.** The review's stated relative standard error of X (13.4% at equal scatter,
14.9% at f = 1.73, 15.8% as f grows) is wrong in direction. With X² = s_J² + s_0² and
Var(s²) = 2 sd⁴/df at df = 7 each, the delta method gives
`RSE(X)² = (sd_J⁴ + sd_0⁴) / (14 X⁴)`: 18.9% at equal scatter, 21.1% at f = 1.73, rising to 26.7%
as f grows - the reviewer's numbers are what one gets by treating X as a single sd. 6.2 prints the
corrected figures. **v3.1 goes further: the 10% tie-break is withdrawn and the RSE itself becomes
the padding** (0.6, point 1). - `C:/tmp/profgen/causal/design_causal_364_v34.md:227`

### 0.6 The third review: four points, each with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v34.md:247`

The owner accepted the unit finding and required four things settled before v3 could be
considered freeze-ready. Each is stated here as claim / equation / source / calculation / result;
the long form with the printed tool output is in `verification_causal_364_v31.md`. - `C:/tmp/profgen/causal/design_causal_364_v34.md:249`

**Point 1 - ICC and c: does an optimistic correlation estimate enter the decision?** - `C:/tmp/profgen/causal/design_causal_364_v34.md:253`

* Result. No planning correlation sits below the truth, because none is used. The worst correlation
  the box has ever shown (0.458) costs the block 12 more units - the design's own variant table
  prices that at +216 recorded rows and about 43 minutes (12.1) - and not capability:
  pred(48) = 108.5 is inside the cap. A halt - the only outcome the correlation could make
  *pessimistic* - requires rho > 0.78, which is 1.7x the worst measured value. - `C:/tmp/profgen/causal/design_causal_364_v34.md:269`

* Calculation. At the measured-scale planned bar 118.8, `bar_mix <= 148.4 us` (79% of the 187.8
  gap); at the cap 120, `bar_mix <= 150.0 us` (80%). 0.75 never multiplies the 187.8 gap: that
  product would be 140.85, a stricter requirement than the design registers, and no number in the
  document or the tools is 140.85. - `C:/tmp/profgen/causal/design_causal_364_v34.md:304`

### 1. What the completed block established, and what it left open - `C:/tmp/profgen/causal/design_causal_364_v34.md:333`

G5 priced both event channels and excluded them as carriers of a CPU difference of the observed
size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012
and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460
of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% /
8.8%. - `C:/tmp/profgen/causal/design_causal_364_v34.md:350`

### 1.1 Scope fact that narrows the arm - `C:/tmp/profgen/causal/design_causal_364_v34.md:356`

The comparison arm is `framework/benchmarks/comparators/aether_arm`, which calls
`AetherApp::run` without `with_scheduling` (`app.rs:2310`). The measured arm has no admission
window and no scheduler queue; this phase says nothing about the scheduler. The measured loop is
the inline HTTP/1.1 connection loop: the read `select!` at `app.rs:3337-3344`, dispatch at
`app.rs:2778` and `:2957`, response serialize at `:4309-4313`, `write_all`+`flush` at `:4331-4333`,
`split_to` at `:3122` (WebSocket, unreachable here) and `:3179` (HTTP path), buffer reset
`:3188-3192`, re-price `:3199`, latch resets `:3210-3217`, shared core at `serve.rs:287`, inline
handler poll in `serve.rs:943-977`, watch read in `serve.rs:191-210`. - `C:/tmp/profgen/causal/design_causal_364_v34.md:358`

### 1.2 The window against the gap: an indication, not a bound - `C:/tmp/profgen/causal/design_causal_364_v34.md:367`

* all-guard wall per request in the instrumented round (probe on): 166.6 us at c8 and 173.4 us
  at c64 (`report_final.txt:179-180`); - `C:/tmp/profgen/causal/design_causal_364_v34.md:371`

* the paired clean round's c64 gap: 187.8 us (bar 74.7). - `C:/tmp/profgen/causal/design_causal_364_v34.md:373`

1. **Medians do not add.** The per-request identity (3.1) says `latency_i = outside_i + L_i` for
   each request. It licenses `median(outside)` only from the same requests joined, never
   `median(latency) - median(L)`; the two blocks share no joined rows. - `C:/tmp/profgen/causal/design_causal_364_v34.md:378`

2. **Different blocks, different regime.** The instrumented round's own p50 was 345 us (c8) and
   346 us (c64) (`report_final.txt:174-176`), while the paired round's per-arm p50 ran 464-1354 us
   (`report_noise.txt` run rows). The two blocks do not describe the same latency level, so 173.4
   is not an upper bound for the window in the block that produced 187.8. - `C:/tmp/profgen/causal/design_causal_364_v34.md:381`

### 1.3 The ruler that was withdrawn - `C:/tmp/profgen/causal/design_causal_364_v34.md:399`

`c64_T_p1_r2_calib.txt`: `cycle_read_ns=1604.72`, `cycles_per_ns=1.9898`, `tsc_per_ns=1.9920`,
`sleep1ms=94819`, `sleep5ms=103186`, `sleep20ms=97210`, `sleep10x1ms=1040819`. One
`QueryThreadCycleTime` read costs ~1.6 us and a blocking transition is charged ~100k cycles
(~50 us) regardless of duration. The probe's `dump_lines` prints `clock=tsc tsc_per_ns=` with the
value of `cycles_per_ns()` (`probe-prof/src/lib.rs:417-425`). - `C:/tmp/profgen/causal/design_causal_364_v34.md:401`

Consequences, applied everywhere in v2: - `C:/tmp/profgen/causal/design_causal_364_v34.md:407`

* the io "cycles per call" (224.37 / 225.01 us in `report_final.txt:33-35`) and every `self-cpu`
  column are **withdrawn as durations** - they are not time on this platform. `report_final.txt`
  already shows `self-cpu` negative on two of three line functions, which is the same artefact; - `C:/tmp/profgen/causal/design_causal_364_v34.md:411`

### 1.4 What the live candidates are, stated so they can fail - `C:/tmp/profgen/causal/design_causal_364_v34.md:418`

* execution inside the window whose total CPU difference this box cannot resolve (CPU/req NOT
  RESOLVED, bar 35.7 us is a resolution limit, never an upper bound); - `C:/tmp/profgen/causal/design_causal_364_v34.md:420`

* off-CPU time around the window - before the read that delivers the request, after the flush -
  which no event count prices and which the window by construction excludes; - `C:/tmp/profgen/causal/design_causal_364_v34.md:422`

* wall stretching inside the window by preemption, inseparable from execution with this ruler
  (1.3), so every segment is a wall interval and is labelled as such; - `C:/tmp/profgen/causal/design_causal_364_v34.md:424`

### 2. Question and identification - `C:/tmp/profgen/causal/design_causal_364_v34.md:431`

1. For Aether, a per-request tiling of `t_end - t_begun` into disjoint wall intervals (3.1-3.5),
   that closes exactly and whose components are individually measured by different instruments. - `C:/tmp/profgen/causal/design_causal_364_v34.md:443`

2. For the pair, the change in the gap under a one-variable intervention, with a paired null (9.1). - `C:/tmp/profgen/causal/design_causal_364_v34.md:445`

3. The co-movement of (1) and (2): whether the gap's response is consistent with exactly one named
   ledger term at a pre-registered threshold, and separated from the others (9.3). - `C:/tmp/profgen/causal/design_causal_364_v34.md:446`

### 3.1 One clock, three instruments, one timeline - `C:/tmp/profgen/causal/design_causal_364_v34.md:457`

The join key is `(peer_port, ordinal)`: the server records the connection's peer port and a
per-connection request counter; the generator records the same port (its local port) and the same
ordinal. One in-flight per connection makes the ordinal unambiguous. A row is valid only with
24,000 matched pairs, 0 unmatched, 0 duplicate keys. - `C:/tmp/profgen/causal/design_causal_364_v34.md:496`

### 3.2 The window L, closed after the tail - `C:/tmp/profgen/causal/design_causal_364_v34.md:501`

`t_parse` is the first head-parse attempt for the request (fresh read or pipelined bytes).
`t_tail` is the return of the flush for that request's response, i.e. after `flush()` at
`app.rs:4333` and **before** `split_to` (`:3179`), the buffer reset (`:3188-3192`), the re-price
(`:3199`) and the latch resets (`:3210-3217`). Those run outside every L, in the next request's
pre-window (3.3), which is where they belong; v1 put them partly outside the window while counting
them in T. - `C:/tmp/profgen/causal/design_causal_364_v34.md:503`

Segments, all wall QPC intervals between checkpoints inside one task poll: - `C:/tmp/profgen/causal/design_causal_364_v34.md:510`

    L = S_parse + S_route + S_handler + S_serialize + S_write + S_flush + S_tail + W_in - `C:/tmp/profgen/causal/design_causal_364_v34.md:512`

| S_tail | `flush` return -> the loop's close point for this request (`app.rs:4334-4343`: the timeout wrapper's return and the close decision) | - `C:/tmp/profgen/causal/design_causal_364_v34.md:522`

### 3.3 The pre-window C_out, with wake and repoll split - `C:/tmp/profgen/causal/design_causal_364_v34.md:535`

The connection task sleeps on `select!` over shutdown and `timeout(read)`
(`app.rs:3337-3344`). Every suspension of the task is therefore visible at the task level: the
task wrapper installs a waker proxy whose `wake` records `t_w` and forwards to the cloned runtime
waker; the wrapper records `t_p` when the inner future returns Pending and `t_e` at each poll
entry. The split is only well defined at this granularity - one waker is shared by all arms of the
`select!` - and v2 never attributes a wake to a future. - `C:/tmp/profgen/causal/design_causal_364_v34.md:537`

Decomposition of C_out with an exact clamp, for every Pending->poll cycle j in
[t_send_done, t_parse]: - `C:/tmp/profgen/causal/design_causal_364_v34.md:544`

The expected shape at this load: one cycle per request, `W_wake` carrying wire+IOCP+reactor latency,
`W_repoll` carrying the wait for a worker, `K_pre` the read, `S_pre_tail` the loop work. R12
requires the cycle count's mean <= 1.05 and prints its maximum. - `C:/tmp/profgen/causal/design_causal_364_v34.md:578`

### 3.4 The post-window C_back - `C:/tmp/profgen/causal/design_causal_364_v34.md:582`

`t_tail` to the client's `t_recv`: the write's completion on the wire, the client's IOCP delivery,
its wake and its read. It is a client-and-kernel interval, reported beside L, never inside it. It
is a named F2 target because it can carry a gap: nothing in Aether's window bounds it. - `C:/tmp/profgen/causal/design_causal_364_v34.md:584`

### 3.5 Non-overlap: proof obligations, not assertions - `C:/tmp/profgen/causal/design_causal_364_v34.md:588`

4. **Transport calls** - each `poll_read`/`poll_write` call is bracketed once and lands in exactly
   one segment (3.2); the io sampler's call count must equal the segment-implied count
   (`reads_in_window`, `writes_in_window`), or the row is aborted. - `C:/tmp/profgen/causal/design_causal_364_v34.md:602`

6. **Exit paths** - every path closes the window at a named point and writes the record:
   normal keep-alive, client gone during the write (`Answered::Close`), write timeout, 100-continue
   interim, WebSocket handshake (not this route), and the `ClientGone` watch. The measured route
   must show 0 non-normal exits per row (R12). - `C:/tmp/profgen/causal/design_causal_364_v34.md:608`

The tool-level proof (R0) feeds synthetic per-request records with known components, including
deliberately impossible ones (negative interval, duplicate key, missing ordinal, out-of-order
checkpoint), and requires exact recovery and exact rejection. - `C:/tmp/profgen/causal/design_causal_364_v34.md:617`

### 3.6 What is not separable, and is labelled so - `C:/tmp/profgen/causal/design_causal_364_v34.md:621`

* **Preemption from execution** - no QTC, so a wall segment includes any preemption inside it. All
  S_* are wall intervals; the report never calls them CPU. A preempted segment and a slow segment
  are the same measurement. This is a declared limitation of the ruler, not a hidden assumption. - `C:/tmp/profgen/causal/design_causal_364_v34.md:623`

* **Wire from IOCP from reactor wake** - `W_wake` contains all three; the report says so. - `C:/tmp/profgen/causal/design_causal_364_v34.md:626`

* **Kernel wait vs run-queue inside `W_repoll`** - the interval is from the waker to the poll; it
  is neither "kernel" nor "CPU". - `C:/tmp/profgen/causal/design_causal_364_v34.md:627`

### 4. Instrumentation v2 - `C:/tmp/profgen/causal/design_causal_364_v34.md:637`

All of it in `C:/tmp/aether-causal/`, exported from the same commit as the clean arms. No product
file is edited, no prior-round artifact is touched. - `C:/tmp/profgen/causal/design_causal_364_v34.md:639`

### 4.1 The task wrapper and the waker proxy - `C:/tmp/profgen/causal/design_causal_364_v34.md:642`

`ProbedConn::new(inner)` wraps the connection future at its spawn site in the exported tree. On
poll it passes a `Waker` built from an Arc-held `WakeState` (forwarding to the runtime waker) into
`inner`. It records `t_p` on Pending, `t_w` on the first wake of a cycle and `t_e` on entry, with
the five rules of 3.3 and their counters. A connection migration carries the Arc, so the timestamps
are not thread-local (the frozen probe's scope stack is thread-local; this one is not). - `C:/tmp/profgen/causal/design_causal_364_v34.md:644`

### 4.2 The window checkpoints - `C:/tmp/profgen/causal/design_causal_364_v34.md:650`

Nine checkpoints per request at most, QPC: parse start/end, dispatch entry, handler return,
serialization end, write return, flush return, window close, plus the pre-window read return. With
the wrapper's three, the ledger reads 12 clocks per request; the budget is 1.5 us/req total (R4).
The existing line capture is unchanged in method (TSC, three functions) and is not part of the
ledger. - `C:/tmp/profgen/causal/design_causal_364_v34.md:652`

### 4.3 The request guard - `C:/tmp/profgen/causal/design_causal_364_v34.md:658`

`req_begin()` opens at `t_parse`, carries the peer port, the per-connection ordinal, the pointer to
the pre-window cycle list, and closes at the window close. It emits one record per request:
ordinal, port, t_parse, the eight segment endpoints, `W_in`, `reads_in_window`, `writes_in_window`,
`exit_kind`, `handler_polls`. The wrapper emits one record per request: the cycle list with
`(t_p, t_w, t_e, wake_kind, extra_wakes)`, the abort counters and the desync counter. - `C:/tmp/profgen/causal/design_causal_364_v34.md:660`

### 4.4 The generator - `C:/tmp/profgen/causal/design_causal_364_v34.md:666`

`loadgen_ts.rs` is a new file, not the frozen generator. It keeps the frozen pacing exactly
(schedule-based `sleep_until`, one in-flight per connection, the same request bytes, the same
`begun`/`end` points, `openloop_loadgen.rs:402-467, 594-616`) and adds three QPC stamps per request
(`t_begun`, `t_send_done`, `t_recv`) plus the local port and ordinal, into a preallocated buffer
dumped after the run. Its equivalence gate (R15) is: 1,000 captured requests byte-identical to the
frozen generator's, achieved rate within 2%, and on J0 its p50 within the pilot bar of the frozen
generator's p50 measured in the same pilot. - `C:/tmp/profgen/causal/design_causal_364_v34.md:668`

### 4.5 Probe-off, and the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v34.md:676`

The same binary carries `probe-off` (every counter behind one atomic load) and the normal mode, so
the overhead is priced by paired rows (R4). The in-situ injection build is a *separate* exported
tree with an env-gated QPC-calibrated 100 us spin inside the handler; it is hashed, and it is never
a measurement binary (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v34.md:678`

### 4.6 Dump v2 - `C:/tmp/profgen/causal/design_causal_364_v34.md:683`

The dump is two files per epoch, and the split is the contract: the instrumented server writes one
epoch file (`AETHER_DUMP`) and each row's generator writes one client file (`--dump`).
`join_ledger.py` parses both, joins them on `(peer_port, ordinal)` and owns the tiling; the runner
stores only the joined terms and the R12 verdict, so a row without its client file fails the join
clause of 8.3 instead of sampling a substitute. - `C:/tmp/profgen/causal/design_causal_364_v34.md:685`

Per row the dump carries the calibration (QPF, first/last QPC, the two processes' start ticks), the
per-request server records, the client records, the header fields (build hash, mode, workers, rate,
duration, exit counts, join counts), and, for probe-on rows, the ledger. No `clock=` label that can
lie: the dump prints `qpc_freq=` for wall and `tsc_per_ns=` only for the line capture, in separate
sections. - `C:/tmp/profgen/causal/design_causal_364_v34.md:691`

### 5. Ruler gates (R0-R15), and the halt rule - `C:/tmp/profgen/causal/design_causal_364_v34.md:699`

Each is pass/fail on this box, before row 1. A failed gate stays failed; two failed design
iterations stop the phase with a written verdict that the platform cannot answer this question with
this ruler. That verdict is a result, not a failure to be repaired by measuring. - `C:/tmp/profgen/causal/design_causal_364_v34.md:701`

### 5.1 The gates, in order - `C:/tmp/profgen/causal/design_causal_364_v34.md:705`

Every gate names the defect it can catch, the method, and both verdicts. A gate with no fail
criterion is not a gate and is not in this table. - `C:/tmp/profgen/causal/design_causal_364_v34.md:707`

| R8 | wake/repoll split | inner future woken after a known 200 us, then blocked behind a pinned busy thread for a known 2 ms | both halves within 5% | either half outside 5% | - `C:/tmp/profgen/causal/design_causal_364_v34.md:720`

| R14 | instrumented tree reproduces the clean block | probe-off instrumented J0 vs clean J0; both arms' d | p50 within the pilot bar; d within the pilot bar; probe-on inflation reported, not corrected | either outside the pilot bar | - `C:/tmp/profgen/causal/design_causal_364_v34.md:726`

### 5.2 G8, the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v34.md:729`

The hardware gates prove the ruler on synthetic futures and on injected segments. G8 proves it on
the measured shape itself, which is the only test that licenses any internal number. - `C:/tmp/profgen/causal/design_causal_364_v34.md:731`

### 5.3 The halt rule - `C:/tmp/profgen/causal/design_causal_364_v34.md:738`

R0 fails -> tools are rewritten and re-hashed; R0 fails twice -> stop.
Any of R1-R15 fails -> the phase stops with a written ruler verdict; no block, no partial claims.
G8 fails -> the phase stops after the injection session; the arm-level contrasts are not measured. - `C:/tmp/profgen/causal/design_causal_364_v34.md:740`

### 6.1 The pilot (before the block, ~50 min, no result claims) - `C:/tmp/profgen/causal/design_causal_364_v34.md:748`

* P1 - null contrast: 10 reps of the J0@c64 clean cell (30 rows) in S1's exact structure and
  rotation. Gives `sd(d)`, `sd(n)` at the baseline. - `C:/tmp/profgen/causal/design_causal_364_v34.md:750`

* P2 - internal scatter: 8 rows of the instrumented J0@c64 (probe on) and 6 probe-off/probe-on
  pairs (12 rows) - **20 rows**, the count 12.1 prices. Gives `sd(C_out)`, `sd(L)`, `sd(C_back)`
  at the baseline and the probe overhead. - `C:/tmp/profgen/causal/design_causal_364_v34.md:752`

Why a screen and not a projection: the contrast's planning variance is `X_u = sqrt(sd_u,J^2 +
sd_u,0^2)` (6.2), and P1/P2 see only J0. Without P4 the term `sd_u,J` would have to be assumed
equal to `sd_u,0`, which is exactly the assumption the review refused. P4 measures both terms in
the conditions the block uses - including S2's 1000 req/s regime and S3's pinned workers, which
are not S1's condition. The sub-block split inside each condition exists because the block's own
unit is a sub-block pair (0.5); a screen of 8 consecutive reps per condition could not see that
structure, and a screen of 4 sub-blocks could not give the unit sd a usable df. - `C:/tmp/profgen/causal/design_causal_364_v34.md:796`

### 6.2 The n rule, completely fixed before the block - `C:/tmp/profgen/causal/design_causal_364_v34.md:804`

Switch points on `X_u` at equal scatter: **n = 36 up to 146.2 us; n = 48 up to 205.7 us; halt
above.** At the measured pair scale those read as f <= 1.02 and f <= 1.74. Three consequences worth
stating before the screen runs: (a) the margin at the reference is 1%, so **n = 48 is the honest
expectation** unless P4 reproduces the pair scale closely, and 12.1 prices it; (b) if the pairs
were independent (s0 = 108.9), equal scatter would already select 48 - the measured negative
within-pair correlation, not a modelling choice, is what makes 36 possible at all; (c) at the
frozen c64 rep sd a halt requires a within-pair correlation above 0.78, against 0.458 on the
noisiest measured cell (0.6, point 1). - `C:/tmp/profgen/causal/design_causal_364_v34.md:900`

**Internal n.** The requirement ties F2's resolution to F1's, so a decision can fire: - `C:/tmp/profgen/causal/design_causal_364_v34.md:917`

**Screen precision.** Each of P4's 20 sds has df 7, so its relative standard error is
`1/sqrt(2*7)` = 26.7%. The delta-method RSE of `X_u` is `sqrt(sd_J^4 + sd_0^4) / (sqrt(14) X_u^2)`:
18.9% at equal scatter, 21.1% at f = 1.73, 22.0% at f = 2.0, approaching 26.7% as f grows. The
rule uses it as padding in one direction; the screen's df is printed beside every sd, and a sheet
whose df is below 7 refuses to choose n at all (`n_select.py` exit 4). (The second review quoted
13.4% / 14.9% / 15.8%; those figures treat `X` as a single sd, and 0.5 records the correction.) - `C:/tmp/profgen/causal/design_causal_364_v34.md:953`

### 6.3 What the pilot may not do - `C:/tmp/profgen/causal/design_causal_364_v34.md:973`

It may not choose which component is the target, may not change the effect class, and may not
change a manipulation. It fixes n and the bars only. Its rows are not part of any family - P4's
screen rows in particular produce sds and nothing else, and no mean, contrast or verdict is
computed from them. - `C:/tmp/profgen/causal/design_causal_364_v34.md:975`

### 6.4 The capability statement, with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v34.md:980`

The reference is now measured, not an equal-scatter identity: the frozen noise block's c64 pair
scale is sd_pair = 102.3 us (18 pairs; ANOVA ICC 0.000, pair-sd rho_hat -0.117), so
`X_u = sqrt(2) * 102.3 = 144.7 us` and the planning bar is `2.4581 * 144.7 * 1.1916 / sqrt(18)`:
**99.9 us at K = 18** and **84.4 us at K = 24** (6.2's first row; `n_rule.py` prints both). The
same two bars without the drift guard are 83.8 and 70.8 us; the guard costs 16.1 and 13.6 us, and
that is the honest price of not assuming zero serial dependence (6.2, "Why D"). - `C:/tmp/profgen/causal/design_causal_364_v34.md:982`

* The n = 36 choice at the reference clears the cap by 1.2 us (1%). The phase should therefore be
  planned at n = 48 (84.4 us, ~6 h 26) and will take 36 only if P4 reproduces the pair scale. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1004`

The realized bar (9.1, 9.2) is always computed from the block's own unit sds and its own lag-1 and
printed with every verdict, so this paragraph is a planning promise, not a claim about what will be
printed. P4's measured sds replace the reference: above `X_u = 205.7 us` the phase halts rather
than run an experiment whose answer is known in advance to be "not resolved", and at the frozen rep
scatter that halt requires a within-pair correlation above 0.78 (6.2). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1007`

### 7.1 Why these are the ones left - `C:/tmp/profgen/causal/design_causal_364_v34.md:1024`

J3 and J4 are the only manipulations available without touching the product's source: one changes
the server's thread model, one changes its runnable environment. J6 adds a known amount at the
measured shape, which is the ruler's strongest possible test and needs no counterfactual claim.
Together they cover parallelism/contention, preemption, and a known quantity. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1026`

### 7.2 J3, and the regime label - `C:/tmp/profgen/causal/design_causal_364_v34.md:1031`

At 3000 req/s a single worker needs 1.30 cores on the clean row's 432.94 us/req
(`report_noise.txt:169,191`) and S2 would be INVALID before its contrast existed. S2 therefore
runs **1000 req/s for both J0 and J3** (8,000 requests/row): 0.43 cores worst case, 2.3x headroom.
The S2 contrast is a separate regime and is labelled so in every table; its `g` is not comparable
to S1's 3000 req/s numbers. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1033`

### 7.3 J4, with the checks the review demanded - `C:/tmp/profgen/causal/design_causal_364_v34.md:1039`

Workers are pinned to CPUs 0-7 in **both** S3 settings, so pinning is not the intervention. One
pressure thread, pinned to CPU 0, full duty, is started and stopped per sub-block; its pid,
affinity, the epoch it serves and the start/stop ticks are recorded in the row. I3 is an exact
repeat of S3's two settings
(J0@c64 and J4@c64, 3000 req/s, workers pinned 0-7) with the probe on, including the same
per-sub-block pressure start/stop schedule, so the internal quantities and the clean contrast
describe the same manipulation. Two pre-registered signatures, no gate: if
the gap is rescheduling-sensitive, `g` grows by at least `bar_g` and `delta W_repoll > 0`; if it is
execution-driven, `|g| <= bar_g` while `S_total` rises equally in both arms. The dilution is
stated: one of eight CPUs is pressured, so a mean effect on the gap is expected to be a fraction of
the fully-pressured effect, and a null `g` here does not bound a heavier pressure. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1041`

### 7.4 J1, J2 and J5, kept as reasons not to re-add them - `C:/tmp/profgen/causal/design_causal_364_v34.md:1053`

* **J1 (+16 headers)** - httparse and the allocation-free header store put the whole parse at
  6.7 us; the bar is 85-120 us. A guaranteed null, and its gate named an undefined `P_parse`. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1055`

* **J2 (3000 -> 1500 req/s)** - the frozen block achieved 2992.1-2999.7 of 3000, so the server is
  not the queue; halving the offered rate moves the client's inter-arrival, not a server-side
  queue. A null by construction. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1057`

* **J5 (#365 byte-writer)** - section 0.3: one write call per request already; the patch's region
  is ~5.7 us against a ~120 us bar. Not an arm here, and not a verdict on #365: track #365 stays
  open as a standalone owner A/B with its own bar. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1060`

### 8.1 The 948 vs 972 conflict, resolved - `C:/tmp/profgen/causal/design_causal_364_v34.md:1068`

So 972 is clean *recorded* and 948 is *usable total*; v1 printed one where the other was meant.
Second defect: "9 alternating sub-blocks of 5 reps" cannot give 270/216/18 restarts; the totals
require 18 sub-blocks per session (9 per setting). v1's schedule could be executed at half size.
v2 used the 18-sub-block structure explicitly and printed recorded and usable in every table.
v3 keeps that discipline but doubles the sub-block count, because 18 sub-blocks alternate into 9
J/J0 pairs and 9 units cannot carry the reference bar (0.5). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1079`

### 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1086`

**Pairing and the analysis unit.** Usable rep i of a J sub-block pairs with usable rep i of its
adjacent J0 sub-block; internal contrasts pair the same way. The two differences of a pair are
averaged into one unit value, and the K unit values are what 9.1 and 9.2 estimate. The rep-level
rows are kept because they make the within-pair scatter visible: `icc_check.py` (12.2) measured it
at 0.458 on the noisiest cell (0.5), which is why m = 2 is the honest v3 unit and not m = 1. The
price is minutes between the two members of a pair; it is stated, and the drift it leaves is what
the contrast null `h` measures on the same pairing. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1149`

### 8.3 Row validity, epochs, retry, and resume - `C:/tmp/profgen/causal/design_causal_364_v34.md:1157`

A row is usable only when every clause holds: exit 0; completed = rate x duration (24,000 or
8,000); failed 0; mismatch 0; stderr empty; banner workers equal to the condition; achieved within
+/-2%; join pairs = completed, 0 unmatched, 0 duplicate keys; R12 structural counters clean. The
evidence is split by source and every clause is checked against its own source: the exit counts and
the achieved rate come from the generator's summary; the join counts from the client dump joined to
the server dump on `(peer_port, ordinal)`; the R12 counters and the ledger terms from the server
dump; the worker banner from the server's stderr. A row with no dump carries `join: null` and
`r12.ok: null`, which fails both clauses: the join and R12 are measured, never assumed. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1159`

**Epochs.** A server start is one process per distinct program that serves the epoch; a run block
(S1) is one epoch for the whole block, a sub-block session is one epoch per sub-block, and a J4
condition starts one pressure process per epoch. Rep 0 of an epoch is its warm-up: recorded,
flagged, and excluded by position, never by value. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1168`

**Retry and resume.** The epoch, not the rep, is the unit of retry. An epoch whose schedule holds a
missing row or an invalid usable row runs again whole, once, in a fresh epoch, so the cold first
row of the new process is its warm-up exactly as on the schedule and no usable retry row is a first
row after a start. A failed warm-up row is not retried: its position excludes it, so the epoch
cannot enter a unit either way. A second failure of the same epoch halts the block (10.3).
`--resume` re-runs only the epochs that are incomplete and records a resume marker in the run
ledger; a second resume of the same block is refused. No rebuild after row 1: every program's
hash is compared at row 1 and at the last row. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1173`

### 9.1 Arm-level (clean) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1186`

Per rep r, condition j, shape s, metric m (p50 primary; cpu/switch/fault secondary): - `C:/tmp/profgen/causal/design_causal_364_v34.md:1188`

    d_r = A_r - X_r          n_r = A_r - S_r - `C:/tmp/profgen/causal/design_causal_364_v34.md:1190`

Every quantity in `bar_g` is measured: `sd(g_u)`, `sd(h_u)` and each series' lag-1 over the
K_u unit values, and `t(..., K_u-1)` with K_u = 18 units, df 17. The drift factor is the one
6.2 describes, read at the cell's own lag-1 and floored at 1, so it can widen a bar and never
narrow one. The sign clause has no count in it: the median must agree with the mean, and the
median's magnitude clause below already prices a mean carried by a tail. Neither `X_u` nor any
planning input from 6.2 enters the bar's value; the planning rule chooses only K_u, and 9.5
bounds what that choice can do. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1203`

### 9.2 Internal - `C:/tmp/profgen/causal/design_causal_364_v34.md:1227`

Per sub-block pair, the ledger terms: `C_out, L, C_back, W_cli_write, C_cli_read`, and inside L the
eight segments. The internal contrast is the paired difference per position, averaged to a unit: - `C:/tmp/profgen/causal/design_causal_364_v34.md:1229`

    e_i = Q_i(J) - Q_i(0)        delta_Q_u = mean_i e_i
    bar_Q = t(1-a'/2, K_Q-1) * sd(delta_Q_u) * D_Q / sqrt(K_Q)      K_Q = 6
    D_Q   = sqrt(max(1, 1 + 2*max(lag1(delta_Q_u), 0))) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1232`

so the bar consumes the measured sd of the paired differences at the unit the block actually
delivers, exactly as 9.1 does for the clean arm. **F2** = {C_out, L, C_back} x {J3, J4}, K_f = 6,
a' = 0.00833. The eight segments, `S_write` included, are reported with the same formula and
labelled descriptive. The write channel is therefore measured and separated, not causally tested -
the reason is 0.3, and the report prints it beside the segment table. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1236`

### 9.3 The co-movement test (the causal step) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1242`

**D** = one decision per intervention, K_f = 2, a' = 0.025. Exactly one component or no verdict. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1257`

**Precondition: a resolved F1 gap.** The test reads `g`, so it cannot run on a cell whose `g` was
not established. When the F1 cell is INVALID (null gate or manipulation check) no co-movement
decision is issued, and when it is NOT RESOLVED the decision is withheld rather than printed as
UNRESOLVED, because UNRESOLVED is a reading of a resolved contrast. The report prints the withheld
line with the F1 status that caused it. The F2 term rows are still printed: 10.2's row
`g NOT RESOLVED, a term resolved` reads them directly and does not need this decision. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1259`

**The decision is labelled like a cell.** 9.5's padding path reaches this test through both bars
it uses, so the report takes the same decision again with `bar_g` at K_u = 18 and `bar_Q` at
K_Q = 6 - the same means, the pre-registered bars - and a decision the baseline shape would not
have reached prints `padding-dependent` beside the baseline status. Padding can reach a decision
as well as lose one: narrower bars can leave exactly one term inside where the baseline's wider
bars left two, which is CONSISTENT only after padding (9.5). Where a unit file carries a clean
cell without exactly one internal counterpart, no decision can be read at all: that is a
structural refusal, not a blank line (10.3). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1266`

### 9.4 Why the bar is what it is, with numbers - `C:/tmp/profgen/causal/design_causal_364_v34.md:1275`

`bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)`. With 6.2's `bar_Q <= 0.75 * bar_g`, the worst case is
`bar_mix <= 1.25 * bar_g`: - `C:/tmp/profgen/causal/design_causal_364_v34.md:1277`

* at the pilot's cap (bar_g_plan 120 us): bar_mix <= **150.0 us**, 80% of the c64 gap - the widest
  a decision is ever allowed to be, and the reason 120 us is the halt threshold rather than a wish. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1282`

A decision fires only when the intervention moves `g` by more than bar_mix and one term tracks it
inside its own bar. The report states the realized numbers before showing any contrast, and it is
why the halt rule exists: an experiment that can only answer "unresolved" is not run. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1292`

### 9.5 The one planning input that reaches a verdict, and its bound - `C:/tmp/profgen/causal/design_causal_364_v34.md:1296`

The padded unit count is the only quantity the screen decides that a verdict reads, because
`bar_g` shrinks with `t(K_u-1)/sqrt(K_u)` while its `sd` stays the block's own. At the reference
unit sd that is 99.9 us at K_u = 18 and 84.4 us at K_u = 24: a 15.5% narrower bar, and a narrower
bar can turn a boundary cell into RESOLVED. The design does not hide it and does not let it stand
alone. Every F1 cell prints, in its `at K=18` column, the same bar recomputed at the pre-registered
K_u = 18 (`t(17) * sd * D / sqrt(18)`, identical `sd` and `D`), resolved or not - a boundary cell
that stayed NOT RESOLVED is exactly the row the column exists for - and a resolution is labelled
`RESOLVED (padding-dependent)` when the same three-part test would not have resolved at that
baseline bar - `|mean| < bar@18` or `|median| < bar@18/2`. The median clause is part of the test,
so padding can carry it too: a cell whose median sits between the two half-bars is exactly the
case the label exists for. The
direction is one-way and bounded: padding can only add units the block actually ran, it can only
narrow the bar, and the narrowing is exactly the ratio `t(K_u-1)/sqrt(K_u)` against
`t(17)/sqrt(18)` - 15.5% at K_u = 24. F2 has the same one-step padding: `bar_Q` is realized at
K_Q = 6 or 12, every F2 cell prints the same bar recomputed at K_Q = 6 (`bar@6` column, filled for
every cell) with the
same mean-and-median label, and the narrowing at K_Q = 12 is `t(11)/sqrt(12)` against
`t(5)/sqrt(6)` - 46%. The
two ratios differ because the internal family's df is 5, where the quantile is steep. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1298`

The same rule reaches 9.3's decision, which reads both bars: the report takes the decision again at
the two pre-registered bars and labels a decision only the padded shape reached. Padding can move
that decision in either direction - one term inside instead of two, or a `bar_mix` that no longer
separates - and the label prints the baseline status beside the realized one, so a reader can see
which shape decided. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1318`

### 10.1 Gates on the block - `C:/tmp/profgen/causal/design_causal_364_v34.md:1328`

G0 identity (before row 1 and after the last usable row): sha256 of the three arms, the two
generators, the pressure binary, the join/runner/report tools, the probe crate, the injection
build and this file; tree HEAD and `git diff --stat` hash; any movement voids the block. "This
file" is enforced, not hoped for: `run_causal.py` derives the design path from its own version
constant and pins that file's SHA-256, so a runner frozen beside a different design prints
`design artifact ... is sha256 ..., not the pinned ...` and exits 2 under `--check`, and refuses to
execute. The pin is a pair: a revision of this document requires re-pinning the runner in the same
freeze. G0 compares the frozen identity with the current one over the union of names, so a tool or
program added *or removed* after the freeze is named, not skipped.
G1 row validity (8.3). G2 re-derivation of cpu/req and every per-row column from raw counters.
G3 null gate per cell and per contrast. G4 verdicts only where G3 passed. G5 mechanism bounds for
any new switch/fault contrast, using the prior round's method and `price_max` across phases.
G6 probe integrity: R12 counters, closure, overhead. G7 manipulation: 7.2-7.3, or the condition is
INVALID. G8 in-situ injection (5.2). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1330`

### 10.2 The reading table - `C:/tmp/profgen/causal/design_causal_364_v34.md:1345`

| pattern | may be claimed | may not be claimed | - `C:/tmp/profgen/causal/design_causal_364_v34.md:1347`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v34.md:1348`

| g NOT RESOLVED, a term resolved | this manipulation moves that term without moving the gap; the term's share is bounded by this response (read from the F2 row; the co-movement decision of 9.3 is withheld) | that the term is absent | - `C:/tmp/profgen/causal/design_causal_364_v34.md:1352`

### 10.3 Invalidation - `C:/tmp/profgen/causal/design_causal_364_v34.md:1363`

1. Any G0 movement -> block INVALID; no partial use. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1365`

6. Interruption: resume runs only the incomplete epochs, one retry per epoch, a second resume of
   the same block is refused, and no verdict is taken without a completed block. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1371`

The unit file is structural input, and `report_causal.py` refuses it whole - `refused: ...` on
standard output, exit 3, before a cell is printed - when: (a) a required session is absent; (b) a
cell repeats a unit index, so its `K` values are not `K` units; (c) a clean cell has no exactly-one
internal counterpart, without which 9.3's decision reads an empty series. A partial report is not
a report, so the refusal precedes the first table. What the index check cannot see is unit
*identity*: two distinct indices carrying the same value, or a pair consistently relabelled across
sessions, pass every structural test. Those are provenance the schedule writes and G0 does not
cover - G0 hashes binaries and tools, not unit labels - so the block's defence is the runner's own
per-row record, and a duplicated unit would narrow a bar exactly as padding does. This is stated
as a limit, not fixed by a check that could not tell a genuine repeat from a copy. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1377`

### 11.1 No decomposition and no cause - `C:/tmp/profgen/causal/design_causal_364_v34.md:1392`

* It cannot decompose the Actix-Aether gap: Actix is not instrumentable, and no arithmetic over
  Aether's ledger produces Actix's. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1394`

* It cannot show a component causes the gap; only that a named manipulation's response is
  consistent with it and separated from the other named terms. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1396`

* It cannot upgrade a bound into a cause. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1398`

### 11.2 Segments, wakes and the scheduler - `C:/tmp/profgen/causal/design_causal_364_v34.md:1400`

* It cannot separate preemption from execution inside a segment (no QTC on this box). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1402`

* It cannot separate wire from IOCP from the reactor wake inside `W_wake`, nor kernel wait from
  run queue inside `W_repoll`; each is a wall interval with a label. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1403`

* It cannot speak about the scheduling layer: the measured arm does not enable it. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1405`

### 11.3 Resolution - `C:/tmp/profgen/causal/design_causal_364_v34.md:1407`

* It cannot resolve a response smaller than the realized bar; the halt rule exists so that this
  case is not run. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1409`

### 11.4 What the planning bound cannot see - `C:/tmp/profgen/causal/design_causal_364_v34.md:1412`

The screen and the block now measure the same quantity at the same unit (6.1, 6.2): P4 delivers
8 sub-block pairs per condition, an sd at the pair level with df 7, and the block delivers K = 18
(or 24) such pairs. No correlation model sits between them - `RHO_MAX` and `c` are withdrawn, not
re-tuned - so the question "is the screen's unit the block's unit" has a structural answer, printed
in 6.1's rows-versus-units table. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1414`

What remains unmeasured: - `C:/tmp/profgen/causal/design_causal_364_v34.md:1420`

The converse error (a planning model that overstates the scatter) costs rows and, through the
extra units, narrows the realized bar - the padding path 9.5 labels. Neither direction can
manufacture a verdict, because no gate, null test or decision in 9.1-9.3 reads `X_u`, `X_hi`, the
screen's sd or any planning input: every bar is realized from the block's own unit values, and a
resolution whose margin is inside the pre-registered bar carries the label. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1436`

### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row - `C:/tmp/profgen/causal/design_causal_364_v34.md:1446`

| part | rows | time | - `C:/tmp/profgen/causal/design_causal_364_v34.md:1448`

The screen is the review's price: 384 rows plus 64 server restarts and 32 pressure events, all
priced above (~61 min of rows, ~24 min of events), to replace an
assumed within-pair correlation with a measured unit-level sd and to size both families at the unit
the block delivers. Against v2's 960 block rows, v3.1's block is 1,308 recorded: +192 P4 (four
conditions, eight sub-blocks, three arms), +108 S2/S3 (54 each), +36 I2/I3 (18 each), +12 from the
P2 row-count correction; the pilot's 58 rows now sit inside the total (v2 left its 52 outside while
still pricing their time). The capability that buys is 6.2's 99.9 us realized projection at K = 18
with the screen's df 7 behind it, instead of a bar built on an assumed correlation. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1492`

v1's "~3 h 10" priced 972 recorded clean rows and excluded the ruler hour; it also priced a
schedule that could be executed at half size (8.1). v2's base landed close to v1 only because four
v1 conditions (J1, J2, J5 and the c8 confirmatory block) are gone and their time paid for the ruler
phase and the injection session. v3 was 51 min longer than v2 for the reason in 0.5 (the unit was
wrong and the fix is rows); v3.1 adds 192 rows and their restarts on top of v3, because the screen
must measure at the block's own unit (6.1, 6.2). On the one-event rule, that addition is 192 rows x
9.45 s = 30.2 min, plus the screen's own growth from 16 sub-blocks to 64 - +48 server starts and
+24 pressure events, 72 events x 15 s = 18.0 min - so ~48 min. The earlier 38 and 46 min compared
the new P4 total against v3's own subtotal of 32 events, which counted that screen under a different
shape; the two are not comparable, and this paragraph prices both screens on one rule. Separately,
v3.1's 205 and this document's 253 are the same schedule under two accountings, and they differ by
48: +12 I3 pressure, +32 P4 pressure, +6 pilot server starts, -2 session starts that v3.1 counted and
this document does not (203 + 44 + 6 = 253). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1501`

### 12.2 Artifacts, hashed and frozen before row 1 - `C:/tmp/profgen/causal/design_causal_364_v34.md:1515`

* `C:/tmp/profgen/causal/report_causal.py` - estimators, families, decisions, gates and the reading
  table; it reads run rows and writes no measurement. A cell whose realized `bar_g` exceeds the
  120 us cap carries the status `NOT RESOLVED (cap)`, not a footnote beside a verdict (6.2); a
  co-movement decision is refused when the F1 cell it follows is INVALID (10.2); a cell whose
  K is not one of the two registered counts refuses the whole report (9.1, 9.2); a unit file with
  a repeated index or a clean cell without exactly one internal counterpart is refused before any
  line prints (10.3); and every cell, resolved or not, carries its `bar@18` / `bar@6` baseline
  (9.5). A co-movement decision taken from a cell the baseline bars would not have resolved is
  labelled `padding-dependent` (9.3). `--selftest`
  asserts 36 checks (the realized bar's drift factor at the bar itself, the family quantiles,
  the decision table,
  the halt, the cap status, the co-movement gate, the registered counts, the structural refusals
  and the padding label - mean and median clause - at both pre-registered baselines, K_u = 18 and
  K_Q = 6, for a cell and for a decision, with the decision label pinned to the baseline `bar_g`
  as well as `bar_Q`) and exits 5 on
  any mismatch. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1548`

* `C:/tmp/profgen/causal/n_rule.py` - the t quantiles (bisection on the incomplete beta) and the
  v3.1 unit-level rule of 6.2: `CLEAN_UNITS` 36 -> K 18 and 48 -> K 24, `INTERNAL_UNITS` 12 -> 6 and
  24 -> 12, `BAR_G_MAX` 120, `BAR_Q_FRACTION` 0.75, `DF_SCREEN` 7, `LAG1_REF` 0.21 and
  `DRIFT = sqrt(1 + 2*0.21) = 1.1916`. Functions: `x_unit`, `rse_x` (delta method at df 7),
  `x_padded`, `bar_plan`, `bar_q_plan`, `select_block` (the block must pass every contrast),
  `select_clean`, `select_internal`, `realized_bar(sd_unit, K, lag1)` - the lag-1 is a required
  argument and there is no default, so no caller can silently drop the drift guard.
  Dependency-free and reproducible from the file alone; `python n_rule.py` prints the eight-row
  clean table, both internal boundaries and the switch points. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1577`

* `C:/tmp/profgen/causal/n_select.py` - reads the P4 screen sheet (columns
  `probe,condition,quantity,sd_us,df`; unit-level sds and per-condition df only, no means), refuses
  any condition with df < 7, prints the per-cell table (`X_u`, RSE, `X_hi`, pred36, padded 36,
  pred48), the block decision and its `bar_g_plan` basis, the internal table against
  `bar_Q <= 0.75*bar_g_plan`, and the planned capability line. Exit codes: 0 = a choice was
  printed, 3 = halt, 2 = malformed or incomplete sheet, 4 = a screen df below 7, 5 = selftest
  mismatch. It prints the sheet's sha256 and, with `--expect-sha`, refuses (exit 2) unless the
  sheet is the one recorded in the run ledger, so the input that chooses n is not an unidentified
  file. The sheet must be exactly the 20 P4 rows (a missing, duplicate or unexpected row exits 2)
  and every row must carry df 7 (df 6 exits 4, df 8 exits 2). A `--selftest` mode asserts 18 checks
  (13 decision cases - 8 clean, 1 block bar, 3 internal, 1 cross-condition - and 4 sheet-shape
  refusals plus the one accepted sheet) and exits 5 on any mismatch; it claims nothing about this
  phase. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1586`

### 13. What the owner is being asked to review (not approve a run) - `C:/tmp/profgen/causal/design_causal_364_v34.md:1605`

1. **The 14.4 us subtraction** - withdrawn as a bound and restated as an indication with three
   caveats; the quantity is replaced by a measured per-request `outside` (1.2, 10.2). Nothing in
   the phase depends on the subtraction. - `C:/tmp/profgen/causal/design_causal_364_v34.md:1609`

10. **ICC and `c`** - computed what 0.458 would do (c = 0.8538, sd_pair 131.5, `X_u` 186.0, n =
    48 at pred 108.5 us, still inside the cap) and then removed the question instead of tuning its
    bound: `c` and `RHO_MAX` are withdrawn, P4 measures the sd at the block's own unit, and no
    gate, null test or decision reads a correlation estimate, so an optimistic value cannot move a
    verdict (0.6, 6.2). `icc_check.py`'s pair-scale table is kept as a descriptive reference and
    states why a negative estimate is not a licence to shrink a bar (12.2). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1647`

14. **F1, the design pin** - G0 bound `design_causal_364_v32.md`, so a block frozen under v3.3
    would have recorded the superseded document's hash. The artifact name is now derived from a
    version constant (`DESIGN_NAME`) and the hash from a pinned `DESIGN_SHA256` pair; `--check`
    exits 2 and the execute path refuses when the bound file is missing or does not match, and
    four selftest rules pin it (10.1, 12.2). **F2, the empty-cell crash** - a resolved clean cell
    with no internal counterpart reached `bar([], [])` and raised `ZeroDivisionError`; 10.3's
    structural check now refuses such a file whole, `refused: ...` exit 3, before any table prints.
    **F3, the unit-identity limit** - a repeated or consistently mislabelled unit file with the
    right K was accepted. A repeated index is now refused (10.3); the rest is stated as a
    provenance limit rather than claimed as checked, because G0 names arms, generators, binaries
    and tools, not individual units. **F4, the baseline column** - `bar@18` / `bar@6` was filled
    only for a resolved cell above the plan K; it is now computed and printed for every cell,
    INVALID and over-cap included (9.5). **F5, the unlabelled decision** - 6.2 claimed the label
    on every verdict while only cell verdicts carried it; the co-movement decision is now taken
    again at the pre-registered bars and labelled `padding-dependent` when the baseline would not
    have reached it (9.3, 9.5), and 6.2 says "every cell verdict and every co-movement decision"
    rather than "every verdict". **F6, a deleted name** - `moved_fields` walked the current
    identity only; it now walks the union of frozen and current names, so a tool or program
    removed after the freeze is refused (10.1, 12.2). **F7, the sweep's coverage** - the mutants
    never touched `report_causal.py`, the tool every behavioural fix lives in; fourteen report
    mutants join the sweep, 72 in total over four tools (12.2). - `C:/tmp/profgen/causal/design_causal_364_v34.md:1667`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Causal phase #364 - pre-registration v3.4 (DRAFT for owner review, NOT frozen) | 1 | 71 |
| 0. What changed, why, and what the owner ruled | 92 | 0 |
| 0.1 The three owner rulings, applied | 94 | 4 |
| 0.2 The twelve confirmed blockers, and where each is answered | 105 | 4 |
| 0.3 Why #365 is not an arm of this phase | 122 | 13 |
| 0.4 The six owner notes, mapped | 148 | 9 |
| 0.5 The second review: the analysis unit, and the seven smaller corrections | 164 | 15 |
| 0.6 The third review: four points, each with its arithmetic | 247 | 13 |
| 1. What the completed block established, and what it left open | 333 | 5 |
| 1.1 Scope fact that narrows the arm | 356 | 8 |
| 1.2 The window against the gap: an indication, not a bound | 367 | 10 |
| 1.3 The ruler that was withdrawn | 399 | 9 |
| 1.4 What the live candidates are, stated so they can fail | 418 | 6 |
| 2. Question and identification | 431 | 5 |
| 3. The quantities | 455 | 0 |
| 3.1 One clock, three instruments, one timeline | 457 | 4 |
| 3.2 The window L, closed after the tail | 501 | 9 |
| 3.3 The pre-window C_out, with wake and repoll split | 535 | 11 |
| 3.4 The post-window C_back | 582 | 3 |
| 3.5 Non-overlap: proof obligations, not assertions | 588 | 10 |
| 3.6 What is not separable, and is labelled so | 621 | 6 |
| 4. Instrumentation v2 | 637 | 2 |
| 4.1 The task wrapper and the waker proxy | 642 | 5 |
| 4.2 The window checkpoints | 650 | 5 |
| 4.3 The request guard | 658 | 5 |
| 4.4 The generator | 666 | 7 |
| 4.5 Probe-off, and the in-situ injection | 676 | 4 |
| 4.6 Dump v2 | 683 | 10 |
| 5. Ruler gates (R0-R15), and the halt rule | 699 | 3 |
| 5.1 The gates, in order | 705 | 4 |
| 5.2 G8, the in-situ injection | 729 | 2 |
| 5.3 The halt rule | 738 | 3 |
| 6. Pilot and n | 746 | 0 |
| 6.1 The pilot (before the block, ~50 min, no result claims) | 748 | 12 |
| 6.2 The n rule, completely fixed before the block | 804 | 15 |
| 6.3 What the pilot may not do | 973 | 4 |
| 6.4 The capability statement, with its arithmetic | 980 | 13 |
| 7. Interventions, each one variable | 1015 | 0 |
| 7.1 Why these are the ones left | 1024 | 4 |
| 7.2 J3, and the regime label | 1031 | 5 |
| 7.3 J4, with the checks the review demanded | 1039 | 11 |
| 7.4 J1, J2 and J5, kept as reasons not to re-add them | 1053 | 8 |
| 8. Layout, pairing, and rows | 1066 | 0 |
| 8.1 The 948 vs 972 conflict, resolved | 1068 | 6 |
| 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) | 1086 | 7 |
| 8.3 Row validity, epochs, retry, and resume | 1157 | 20 |
| 9. Estimators and families | 1184 | 0 |
| 9.1 Arm-level (clean) | 1186 | 9 |
| 9.2 Internal | 1227 | 10 |
| 9.3 The co-movement test (the causal step) | 1242 | 15 |
| 9.4 Why the bar is what it is, with numbers | 1275 | 7 |
| 9.5 The one planning input that reaches a verdict, and its bound | 1296 | 24 |
| 10. Reading each outcome | 1326 | 0 |
| 10.1 Gates on the block | 1328 | 14 |
| 10.2 The reading table | 1345 | 3 |
| 10.3 Invalidation | 1363 | 13 |
| 11. What this design cannot prove | 1390 | 0 |
| 11.1 No decomposition and no cause | 1392 | 5 |
| 11.2 Segments, wakes and the scheduler | 1400 | 4 |
| 11.3 Resolution | 1407 | 2 |
| 11.4 What the planning bound cannot see | 1412 | 11 |
| 12. Cost and artifacts | 1444 | 0 |
| 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row | 1446 | 22 |
| 12.2 Artifacts, hashed and frozen before row 1 | 1515 | 38 |
| 13. What the owner is being asked to review (not approve a run) | 1605 | 30 |

per-file cap: 577 quoted decision lines
omitted by cap: 636
omitted markers: :209, :223, :308, :314, :909, :935, :942, :1538, :1564, :1633, :1640

