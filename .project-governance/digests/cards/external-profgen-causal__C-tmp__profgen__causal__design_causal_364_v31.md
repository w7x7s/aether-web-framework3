# Causal phase #364 - pre-registration v3.1 (DRAFT for owner review, NOT frozen)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/design_causal_364_v31.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 95.7 KiB, 1438 line(s), sha256 `1f177d4c98e1`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: v3.1, written to answer the owner's third review of v3. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v31.md:3`

## Headings

- ### 9.4 Why the bar is what it is, with numbers
- ## 10. Reading each outcome
- ### 10.1 Gates on the block
- ### 10.2 The reading table
- ### 10.3 Invalidation
- ## 11. What this design cannot prove
- ### 11.1 No decomposition and no cause
- ### 11.2 Segments, wakes and the scheduler
- ### 11.3 Resolution
- ### 11.4 What the planning bound cannot see
- ## 12. Cost and artifacts
- ### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row
- ### 12.2 Artifacts, hashed and frozen before row 1
- ## 13. What the owner is being asked to review (not approve a run)

## Key lines (verbatim)

- [decision] Status: v3.1, written to answer the owner's third review of v3. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v31.md:3`
- [decision] Ruling 2 is a material change to an item the owner approved. It is stated here in full so the owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v31.md:40`
- [number] So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B (a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the owner orders it. If the owner wants it inside the phase as a labelled negative control, it re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v31.md:77`
- [verdict] **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v31.md:88`
- [number] **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v31.md:98`
- [decision] The second reviewer confirmed the √2 objection is retired (6.2 measures X and never assumes independence) and then found a deeper defect in the same arithmetic, which this revision accepts. - `C:/tmp/profgen/causal/design_causal_364_v31.md:104`
- [decision] **The finding.** The 36 g-values of a clean session are not 36 independent observations. The session is 18 sub-blocks alternating J and J0, 5 reps each, 4 usable, paired rep *i* to rep *i* of the adjacent sub-block (8.2). The 36 values therefore sit in **9 clusters of 4** (the clean family) and the 15 internal values in **3 clusters of 5**, because every rep inside a sub-block shares its restart, its process, and its drift. `t(df = 35)` and `t(df = 14)` are then anti-conservative, and a clustered block that used them could print a RESOLVED verdict the rows do not support. - `C:/tmp/profgen/causal/design_causal_364_v31.md:107`
- [number] **Why the row layout changes.** Keeping v2's 9 clusters and treating them honestly (K = 9, m = 4, df 8) gives a reference bar of `2.752 * sqrt(0.30 + 0.70/4) * 217.8 / 3 = 137.7 us`, above the 120 us cap: **v2 could not have run its own reference case once the unit was honest.** The layout therefore moves to K = 18 pairs of m = 2 (36 sub-blocks of 3 reps) clean and K = 6 pairs of m = 2 (12 sub-blocks of 3 reps) internal, which landed v3's reference bar at 101.7 us with df 17: - `C:/tmp/profgen/causal/design_causal_364_v31.md:135`
- [number] v3.1 reaches 99.9 us for the same layout without `c`: it uses the measured pair sd and the drift guard (6.2). - `C:/tmp/profgen/causal/design_causal_364_v31.md:144`
- [verdict] exit 0; completed = rate x duration (24,000 or 8,000); failed 0; mismatch 0; stderr empty; banner workers equal to the condition; achieved within +/-2%; join pairs = completed (rate x duration), 0 unmatched, 0 duplicate keys; R12 structural counters clean. One retry per rep in the same slot; a second failure halts the block. No rebuild after row 1. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1064`

## Decision coverage (verbatim)

### Causal phase #364 - pre-registration v3.1 (DRAFT for owner review, NOT frozen) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1`

Status: v3.1, written to answer the owner's third review of v3. Nothing here has been built or
measured. Nothing may be measured until (a) this file and every tool it names are frozen with
their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is
owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v31.md:3`

Supersedes: `design_causal_364_v3.md` (1,225 lines, 81,416 bytes,
sha256 `d46e4b85975d58d1f693e13d2afe6f1c515261f0ddfbf03303d6fbf599ab7a34`), which superseded
`design_causal_364_v2.md` (1,007 lines, 65,754 bytes, sha256 `8dc1e9f0…`), which superseded
`design_causal_364.md` (502 lines, 31,608 bytes,
sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`). All stay on disk.
Answers: the third owner review (2026-11-16, the four points recorded in 0.6), the first review
(`review_causal_364.md`, 429 lines, 25,499 bytes,
sha256 `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80`) and the second
review (restated in `verification_causal_364_v3.md`, sections 4.1 and 5.7). - `C:/tmp/profgen/causal/design_causal_364_v31.md:8`

The one structural change from v3: **the screen and the block now use the same unit.** P4 runs 8
sub-blocks per condition, each contributing one pair mean (2 usable reps), so the screen measures
8 unit values with df 7 *at the analysis unit* - the same quantity the block's K = 18 or 24 unit
values measure. With the unit measured rather than modelled, `c` and `RHO_MAX` leave the rule
entirely, the arbitrary 10% tie-break is replaced by the screen's own delta-method RSE at df 7,
and a drift guard - `D = sqrt(1 + 2*0.21)` in planning, `sqrt(max(1, 1 + 2*rho1))` on every
realized bar - replaces the serial-independence that K unit values were silently assuming.
Section 0.6 states each of the owner's four points with its claim, equation, data source,
calculation and result; 6.2 is the rule; 12.1 is the new cost. - `C:/tmp/profgen/causal/design_causal_364_v31.md:18`

### 0.1 The three owner rulings, applied - `C:/tmp/profgen/causal/design_causal_364_v31.md:32`

| # | owner ruling (session 2026-11-16) | v2 | - `C:/tmp/profgen/causal/design_causal_364_v31.md:34`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v31.md:35`

| 1 | pre-window ledger: add it | added as the client-to-parse and tail-to-client terms of a per-request ledger (section 3), not as a side note | - `C:/tmp/profgen/causal/design_causal_364_v31.md:36`

| 2 | #365 byte-writer build: include it as a measurement arm | **reversed on evidence, see 0.3** - the lever's measured region sits ~20x below this phase's bar; track #365 stays a standalone owner A/B | - `C:/tmp/profgen/causal/design_causal_364_v31.md:37`

| 3 | J1 and J2: drop them | dropped; their reasons are kept in section 7.4 so they cannot return unnoticed | - `C:/tmp/profgen/causal/design_causal_364_v31.md:38`

Ruling 2 is a material change to an item the owner approved. It is stated here in full so the
owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v31.md:40`

### 0.2 The twelve confirmed blockers, and where each is answered - `C:/tmp/profgen/causal/design_causal_364_v31.md:43`

| id | defect | v2 | - `C:/tmp/profgen/causal/design_causal_364_v31.md:45`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v31.md:46`

| B1 | window excludes the read wait; W_in structurally zero | the ledger includes everything outside the window (3.3, 3.4); W_in is expected zero and is a structural gate (R12) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:47`

| B2 | W charged the next request's inter-arrival | every interval is clamped to the request's own latency span (3.3); the gate's tiling cannot exceed the window | - `C:/tmp/profgen/causal/design_causal_364_v31.md:48`

| B3 | QTC unusable (~1.6 us/read, ~100k cycles/transition) | QTC removed from every reported quantity (3.6, 4.6); cycle-derived numbers from the prior round are withdrawn as durations (1.3) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:49`

| B4 | calibration label mixes two counters | one clock family (QPC) for every ledger quantity; TSC kept only inside the existing three-function line capture, reported separately (3.1, 4.2) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:50`

| B5 | K double-counted; T partly outside L; unclassified read | the window bracket closes after the tail (3.2); every transport call inside the window sits in exactly one segment; every read occurrence is classified (3.5) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:51`

### 0.3 Why #365 is not an arm of this phase - `C:/tmp/profgen/causal/design_causal_364_v31.md:60`

The owner approved including the byte-writer A/B. Re-derived against the real write path, the
lever cannot reach this phase's resolution: - `C:/tmp/profgen/causal/design_causal_364_v31.md:62`

1. The route already assembles the whole response in `write_buf` and issues **one** `write_all`
   plus `flush` (`app.rs:4300-4333`). The frozen io dump records slot 1 at 24,003 calls for
   24,000 requests (`c64_D_p1_r1_io.txt:4`): 1.0001 transport writes per request and 0 Pending.
   A byte-writer variant cannot reduce a call count that is already one. - `C:/tmp/profgen/causal/design_causal_364_v31.md:65`

2. The region a byte-writer could touch is the serialization into `write_buf`: the `response`
   guard self time is 5.68 us (c8) and 5.96 us (c64) of wall (`report_final.txt:28-29`). The
   contrast bar this phase works with is about 100-120 us (6.2). A patch confined to that region is
   a null by construction, at the same kind of distance that made J1 a guaranteed null. - `C:/tmp/profgen/causal/design_causal_364_v31.md:69`

3. What the write *call* costs is not server serialization: the wall bracket around it is
   121.9/127.7 us/req (`report_final.txt:179-180`) and it includes inline loopback delivery and
   any preemption. No byte-writer patch changes that; only the transport would. - `C:/tmp/profgen/causal/design_causal_364_v31.md:73`

So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose
measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B
(a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is
untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close
it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the
owner orders it. If the owner wants it inside the phase as a labelled negative control, it
re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze
waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v31.md:77`

### 0.4 The six owner notes, mapped - `C:/tmp/profgen/causal/design_causal_364_v31.md:86`

1. **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified
   against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v31.md:88`

2. **Wake vs Repoll** - split at task granularity with a waker proxy and five pre-registered
   hazard rules (3.3). On this shape the in-window suspension is zero; the split's work is in the
   pre-window term, where the read wait actually lives. - `C:/tmp/profgen/causal/design_causal_364_v31.md:90`

3. **948 vs 972** - both are real and measure different things; the resolved table and v2's own
   row arithmetic are in section 8.1. v2 prints recorded and usable separately, everywhere. - `C:/tmp/profgen/causal/design_causal_364_v31.md:93`

4. **Non-overlap of the components** - proved as a tiling, not asserted (3.5), and a tool-level
   gate recovers known amounts from synthetic ledgers before any hardware is touched (R0). - `C:/tmp/profgen/causal/design_causal_364_v31.md:95`

5. **Reviewer report and proposed changes before freezing** - this file. - `C:/tmp/profgen/causal/design_causal_364_v31.md:97`

6. **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler
   phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step
   (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v31.md:98`

### 0.5 The second review: the analysis unit, and the seven smaller corrections - `C:/tmp/profgen/causal/design_causal_364_v31.md:102`

The second reviewer confirmed the √2 objection is retired (6.2 measures X and never assumes
independence) and then found a deeper defect in the same arithmetic, which this revision accepts. - `C:/tmp/profgen/causal/design_causal_364_v31.md:104`

The family's condition is c64, where the measured pair-scale ICC is 0.000; the noisiest reading on
the box is c8 at 0.458. v3's answer was a planning bound, **RHO_MAX = 0.30** - above the family's
condition, below the worst reading - and a planning factor `c`. **Both are withdrawn in v3.1**
(0.6): the screen now measures the unit sd, so no correlation estimate enters the rule. The
paragraphs below record v3's reasoning and its price, because the layout they produced is the one
v3.1 keeps. - `C:/tmp/profgen/causal/design_causal_364_v31.md:128`

    t(17) = 2.458,  c(0.30, m=2) = 0.8062,  sqrt(18) = 4.243       [v3, withdrawn]
    2.458 * 0.8062 * 217.8 / 4.243 = 101.7 us  (the c64 equal-scatter reference) - `C:/tmp/profgen/causal/design_causal_364_v31.md:141`

The price of that layout, as v3 stated it: **~4 h 53** against v2's 3 h 52, and 1,174 recorded rows
against v2's 960 - though v2's count left its 52 pilot rows outside the total while still pricing
their time (12.1). The third review then required the screen itself to measure at the block's unit,
which is v3.1's further 192 rows and 38 minutes (0.6, 12.1). - `C:/tmp/profgen/causal/design_causal_364_v31.md:147`

| 5 | `n_select.py` cannot distinguish a choice from a halt; missing internal rows exit 0 | exit 0 choice / 3 halt / 2 malformed / 4 screen precision; internal rows required; df < 7 refuses | - `C:/tmp/profgen/causal/design_causal_364_v31.md:160`

**What was refused.** The review's stated relative standard error of X (13.4% at equal scatter,
14.9% at f = 1.73, 15.8% as f grows) is wrong in direction. With X² = s_J² + s_0² and
Var(s²) = 2 sd⁴/df at df = 7 each, the delta method gives
`RSE(X)² = (sd_J⁴ + sd_0⁴) / (14 X⁴)`: 18.9% at equal scatter, 21.1% at f = 1.73, rising to 26.7%
as f grows - the reviewer's numbers are what one gets by treating X as a single sd. 6.2 prints the
corrected figures. **v3.1 goes further: the 10% tie-break is withdrawn and the RSE itself becomes
the padding** (0.6, point 1). - `C:/tmp/profgen/causal/design_causal_364_v31.md:164`

### 0.6 The third review: four points, each with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v31.md:183`

The owner accepted the unit finding and required four things settled before v3 could be
considered freeze-ready. Each is stated here as claim / equation / source / calculation / result;
the long form with the printed tool output is in `verification_causal_364_v31.md`. - `C:/tmp/profgen/causal/design_causal_364_v31.md:185`

**Point 1 - ICC and c: does an optimistic correlation estimate enter the decision?** - `C:/tmp/profgen/causal/design_causal_364_v31.md:189`

* Claim. In v3 it did, through `c`. In v3.1 it does not: the screen measures the analysis unit's
  sd, so the correlation is an *outcome* of the screen, not an input to it. - `C:/tmp/profgen/causal/design_causal_364_v31.md:191`

* Result. No planning correlation sits below the truth, because none is used. The worst correlation
  the box has ever shown (0.458) costs the block 12 units and 18 minutes (n = 48), not capability:
  pred(48) = 108.5 is inside the cap. A halt - the only outcome the correlation could make
  *pessimistic* - requires rho > 0.78, which is 1.7x the worst measured value. - `C:/tmp/profgen/causal/design_causal_364_v31.md:205`

* Calculation. At the measured-scale planned bar 118.8, `bar_mix <= 148.4 us` (79% of the 187.8
  gap); at the cap 120, `bar_mix <= 150.0 us` (80%). 0.75 never multiplies the 187.8 gap: that
  product would be 140.85, a stricter requirement than the design registers, and no number in the
  document or the tools is 140.85. - `C:/tmp/profgen/causal/design_causal_364_v31.md:239`

* Each condition's job, stated once. **120 us (`BAR_G_MAX`)** is the F1 capability cap: the widest
  contrast bar at which an intervention's response can still be read against the effect class;
  enforced on the padded planning bar (6.2) and again per realized cell (9.1). **0.75
  (`BAR_Q_FRACTION`)** is the F2 sizing rule: it keeps the internal bar from dominating the
  co-movement threshold; enforced on the planned internal bar only (6.2). **150 us** is the
  realized ceiling on `bar_mix` (9.3): no co-movement decision is issued with a wider threshold. - `C:/tmp/profgen/causal/design_causal_364_v31.md:243`

* Result. Re-audited: 120 without 0.75 would allow a 120/120 mix of 170 us - a decision threshold
  twice the c8 gap; 0.75 without 120 leaves bar_mix unbounded above. Both are needed, they act at
  different layers, and 150 is their arithmetic consequence, not a third independent condition. - `C:/tmp/profgen/causal/design_causal_364_v31.md:249`

### 1. What the completed block established, and what it left open - `C:/tmp/profgen/causal/design_causal_364_v31.md:266`

G5 priced both event channels and excluded them as carriers of a CPU difference of the observed
size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012
and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460
of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% /
8.8%. - `C:/tmp/profgen/causal/design_causal_364_v31.md:283`

### 1.1 Scope fact that narrows the arm - `C:/tmp/profgen/causal/design_causal_364_v31.md:289`

The comparison arm is `framework/benchmarks/comparators/aether_arm`, which calls
`AetherApp::run` without `with_scheduling` (`app.rs:2310`). The measured arm has no admission
window and no scheduler queue; this phase says nothing about the scheduler. The measured loop is
the inline HTTP/1.1 connection loop: the read `select!` at `app.rs:3337-3344`, dispatch at
`app.rs:2778` and `:2957`, response serialize at `:4309-4313`, `write_all`+`flush` at `:4331-4333`,
`split_to` at `:3122` (WebSocket, unreachable here) and `:3179` (HTTP path), buffer reset
`:3188-3192`, re-price `:3199`, latch resets `:3210-3217`, shared core at `serve.rs:287`, inline
handler poll in `serve.rs:943-977`, watch read in `serve.rs:191-210`. - `C:/tmp/profgen/causal/design_causal_364_v31.md:291`

### 1.2 The window against the gap: an indication, not a bound - `C:/tmp/profgen/causal/design_causal_364_v31.md:300`

* all-guard wall per request in the instrumented round (probe on): 166.6 us at c8 and 173.4 us
  at c64 (`report_final.txt:179-180`); - `C:/tmp/profgen/causal/design_causal_364_v31.md:304`

* the paired clean round's c64 gap: 187.8 us (bar 74.7). - `C:/tmp/profgen/causal/design_causal_364_v31.md:306`

1. **Medians do not add.** The per-request identity (3.1) says `latency_i = outside_i + L_i` for
   each request. It licenses `median(outside)` only from the same requests joined, never
   `median(latency) - median(L)`; the two blocks share no joined rows. - `C:/tmp/profgen/causal/design_causal_364_v31.md:311`

2. **Different blocks, different regime.** The instrumented round's own p50 was 345 us (c8) and
   346 us (c64) (`report_final.txt:174-176`), while the paired round's per-arm p50 ran 464-1354 us
   (`report_noise.txt` run rows). The two blocks do not describe the same latency level, so 173.4
   is not an upper bound for the window in the block that produced 187.8. - `C:/tmp/profgen/causal/design_causal_364_v31.md:314`

3. **Only one arm has a window.** `outside_A >= gap - L_A` needs `L_A`, `outside_A` and Actix's
   `L_X + outside_X` from the same rows; Actix cannot be instrumented at all, so one side of the
   comparison does not exist. - `C:/tmp/profgen/causal/design_causal_364_v31.md:318`

v2 replaces the inference with a measurement. Every instrumented request carries the exact tiling,
so `outside_i = latency_i - L_i` is computed per request from joined records (3.1); its median is
reportable; R5's known-amount injection proves the tiling recovers amounts before any block runs.
If the measured outside share is small, the indication was wrong and the report says so; if it is
large, the bound is v2's own, not a subtraction across blocks. - `C:/tmp/profgen/causal/design_causal_364_v31.md:326`

### 1.3 The ruler that was withdrawn - `C:/tmp/profgen/causal/design_causal_364_v31.md:332`

`c64_T_p1_r2_calib.txt`: `cycle_read_ns=1604.72`, `cycles_per_ns=1.9898`, `tsc_per_ns=1.9920`,
`sleep1ms=94819`, `sleep5ms=103186`, `sleep20ms=97210`, `sleep10x1ms=1040819`. One
`QueryThreadCycleTime` read costs ~1.6 us and a blocking transition is charged ~100k cycles
(~50 us) regardless of duration. The probe's `dump_lines` prints `clock=tsc tsc_per_ns=` with the
value of `cycles_per_ns()` (`probe-prof/src/lib.rs:417-425`). - `C:/tmp/profgen/causal/design_causal_364_v31.md:334`

Consequences, applied everywhere in v2: - `C:/tmp/profgen/causal/design_causal_364_v31.md:340`

* no QTC reads at all; `cpu_cyc`/`cpu_valid` are not reported as durations (they are already zero
  in the retained dumps); - `C:/tmp/profgen/causal/design_causal_364_v31.md:342`

* the io "cycles per call" (224.37 / 225.01 us in `report_final.txt:33-35`) and every `self-cpu`
  column are **withdrawn as durations** - they are not time on this platform. `report_final.txt`
  already shows `self-cpu` negative on two of three line functions, which is the same artefact; - `C:/tmp/profgen/causal/design_causal_364_v31.md:344`

* the wall columns stand and are the only numbers this phase consumes from the prior round; - `C:/tmp/profgen/causal/design_causal_364_v31.md:347`

* the claim "the socket write is 121.9/127.7 us" is a wall statement and includes any preemption
  and any inline loopback delivery. It is not execution, and v2 never calls it execution. - `C:/tmp/profgen/causal/design_causal_364_v31.md:348`

### 1.4 What the live candidates are, stated so they can fail - `C:/tmp/profgen/causal/design_causal_364_v31.md:351`

* execution inside the window whose total CPU difference this box cannot resolve (CPU/req NOT
  RESOLVED, bar 35.7 us is a resolution limit, never an upper bound); - `C:/tmp/profgen/causal/design_causal_364_v31.md:353`

* off-CPU time around the window - before the read that delivers the request, after the flush -
  which no event count prices and which the window by construction excludes; - `C:/tmp/profgen/causal/design_causal_364_v31.md:355`

* wall stretching inside the window by preemption, inseparable from execution with this ruler
  (1.3), so every segment is a wall interval and is labelled as such; - `C:/tmp/profgen/causal/design_causal_364_v31.md:357`

* rescheduling as *dwell*: run-queue time between the waker and the next poll. Measurable only at
  task granularity, and only where a Pending exists - which is the pre-window read, not the window. - `C:/tmp/profgen/causal/design_causal_364_v31.md:359`

### 2. Question and identification - `C:/tmp/profgen/causal/design_causal_364_v31.md:364`

1. For Aether, a per-request tiling of `t_end - t_begun` into disjoint wall intervals (3.1-3.5),
   that closes exactly and whose components are individually measured by different instruments. - `C:/tmp/profgen/causal/design_causal_364_v31.md:376`

2. For the pair, the change in the gap under a one-variable intervention, with a paired null (9.1). - `C:/tmp/profgen/causal/design_causal_364_v31.md:378`

3. The co-movement of (1) and (2): whether the gap's response is consistent with exactly one named
   ledger term at a pre-registered threshold, and separated from the others (9.3). - `C:/tmp/profgen/causal/design_causal_364_v31.md:379`

The inference is intervention consistency, not proof of causation. Its strength comes from
repeating it over manipulations that act on different terms. Its weakness is that a term can move
for a reason unrelated to the gap; the reading table (10.2) makes that outcome readable. - `C:/tmp/profgen/causal/design_causal_364_v31.md:382`

### 3.1 One clock, three instruments, one timeline - `C:/tmp/profgen/causal/design_causal_364_v31.md:390`

The join key is `(peer_port, ordinal)`: the server records the connection's peer port and a
per-connection request counter; the generator records the same port (its local port) and the same
ordinal. One in-flight per connection makes the ordinal unambiguous. A row is valid only with
24,000 matched pairs, 0 unmatched, 0 duplicate keys. - `C:/tmp/profgen/causal/design_causal_364_v31.md:429`

### 3.2 The window L, closed after the tail - `C:/tmp/profgen/causal/design_causal_364_v31.md:434`

`t_parse` is the first head-parse attempt for the request (fresh read or pipelined bytes).
`t_tail` is the return of the flush for that request's response, i.e. after `flush()` at
`app.rs:4333` and **before** `split_to` (`:3179`), the buffer reset (`:3188-3192`), the re-price
(`:3199`) and the latch resets (`:3210-3217`). Those run outside every L, in the next request's
pre-window (3.3), which is where they belong; v1 put them partly outside the window while counting
them in T. - `C:/tmp/profgen/causal/design_causal_364_v31.md:436`

Segments, all wall QPC intervals between checkpoints inside one task poll: - `C:/tmp/profgen/causal/design_causal_364_v31.md:443`

    L = S_parse + S_route + S_handler + S_serialize + S_write + S_flush + S_tail + W_in - `C:/tmp/profgen/causal/design_causal_364_v31.md:445`

| term | from -> to (code) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:447`

|---|---| - `C:/tmp/profgen/causal/design_causal_364_v31.md:448`

| S_parse | parse start -> parse end (`app.rs` loop head parse) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:449`

| S_tail | `flush` return -> the loop's close point for this request (`app.rs:4334-4343`: the timeout wrapper's return and the close decision) | - `C:/tmp/profgen/causal/design_causal_364_v31.md:455`

### 3.3 The pre-window C_out, with wake and repoll split - `C:/tmp/profgen/causal/design_causal_364_v31.md:468`

The connection task sleeps on `select!` over shutdown and `timeout(read)`
(`app.rs:3337-3344`). Every suspension of the task is therefore visible at the task level: the
task wrapper installs a waker proxy whose `wake` records `t_w` and forwards to the cloned runtime
waker; the wrapper records `t_p` when the inner future returns Pending and `t_e` at each poll
entry. The split is only well defined at this granularity - one waker is shared by all arms of the
`select!` - and v2 never attributes a wake to a future. - `C:/tmp/profgen/causal/design_causal_364_v31.md:470`

Decomposition of C_out with an exact clamp, for every Pending->poll cycle j in
[t_send_done, t_parse]: - `C:/tmp/profgen/causal/design_causal_364_v31.md:477`

    a_j = max(t_send_done, t_p_j)             (t_p_j is at or after the previous window close)
    W_wake_j   = max(0, t_w_j - a_j)          waker invocation minus the sleep start
    W_repoll_j = max(0, t_e_j - max(t_w_j, a_j))   poll entry minus the wake
    K_pre      = wall inside the delivering poll_read, from `io_sample`
    S_pre_tail = t_parse - max(read return, previous window close)   loop work before the parse - `C:/tmp/profgen/causal/design_causal_364_v31.md:480`

    C_out = sum_j (W_wake_j + W_repoll_j) + K_pre + S_pre_tail      (closure <= 100 ns) - `C:/tmp/profgen/causal/design_causal_364_v31.md:486`

This is where the owner's second note lands: `W_wake` is "wake latency" and `W_repoll` is "run
queue delay", each a wall interval, each labelled, neither called kernel time. Rules, each with a
counter: - `C:/tmp/profgen/causal/design_causal_364_v31.md:488`

* wake during poll (`t_w < t_p`): `W_wake = 0`, `W_repoll = t_e - t_p`, increment
  `wake_before_pending`; the stored wake timestamp is replaced by CAS; - `C:/tmp/profgen/causal/design_causal_364_v31.md:492`

The expected shape at this load: one cycle per request, `W_wake` carrying wire+IOCP+reactor latency,
`W_repoll` carrying the wait for a worker, `K_pre` the read, `S_pre_tail` the loop work. R12
requires the cycle count's mean <= 1.05 and prints its maximum. - `C:/tmp/profgen/causal/design_causal_364_v31.md:504`

### 3.4 The post-window C_back - `C:/tmp/profgen/causal/design_causal_364_v31.md:508`

`t_tail` to the client's `t_recv`: the write's completion on the wire, the client's IOCP delivery,
its wake and its read. It is a client-and-kernel interval, reported beside L, never inside it. It
is a named F2 target because it can carry a gap: nothing in Aether's window bounds it. - `C:/tmp/profgen/causal/design_causal_364_v31.md:510`

### 3.5 Non-overlap: proof obligations, not assertions - `C:/tmp/profgen/causal/design_causal_364_v31.md:514`

The ledger is a half-open tiling of [t_begun, t_end]: - `C:/tmp/profgen/causal/design_causal_364_v31.md:516`

1. **Adjacency** - five intervals, each ending where the next starts (3.1). No interval is a
   difference of enclosing scopes, so no interval can contain another. - `C:/tmp/profgen/causal/design_causal_364_v31.md:518`

2. **Window segments** - one monotone token per task, one open token at a time, every checkpoint
   inside [t_parse, t_tail]; out-of-order or nested checkpoints abort the record (counters in
   R12). The sum over segments plus `W_in` equals L by construction, and L is independently
   bracketed outside the segment stack (a QPC read taken by the wrapper at open and close). - `C:/tmp/profgen/causal/design_causal_364_v31.md:520`

3. **Suspension** - a Pending can occur only between polls, so it is either inside `W_in` (if the
   window is open) or inside a pre-window cycle. A Pending inside the window on this shape is a
   structural failure of the assumption, and R12 fails the row if it occurs without an open token
   (v1's "suspected unrecorded suspension" is replaced by this structural rule plus 1.2's closure). - `C:/tmp/profgen/causal/design_causal_364_v31.md:524`

4. **Transport calls** - each `poll_read`/`poll_write` call is bracketed once and lands in exactly
   one segment (3.2); the io sampler's call count must equal the segment-implied count
   (`reads_in_window`, `writes_in_window`), or the row is aborted. - `C:/tmp/profgen/causal/design_causal_364_v31.md:528`

6. **Exit paths** - every path closes the window at a named point and writes the record:
   normal keep-alive, client gone during the write (`Answered::Close`), write timeout, 100-continue
   interim, WebSocket handshake (not this route), and the `ClientGone` watch. The measured route
   must show 0 non-normal exits per row (R12). - `C:/tmp/profgen/causal/design_causal_364_v31.md:534`

The tool-level proof (R0) feeds synthetic per-request records with known components, including
deliberately impossible ones (negative interval, duplicate key, missing ordinal, out-of-order
checkpoint), and requires exact recovery and exact rejection. - `C:/tmp/profgen/causal/design_causal_364_v31.md:543`

### 3.6 What is not separable, and is labelled so - `C:/tmp/profgen/causal/design_causal_364_v31.md:547`

* **Preemption from execution** - no QTC, so a wall segment includes any preemption inside it. All
  S_* are wall intervals; the report never calls them CPU. A preempted segment and a slow segment
  are the same measurement. This is a declared limitation of the ruler, not a hidden assumption. - `C:/tmp/profgen/causal/design_causal_364_v31.md:549`

* **Wire from IOCP from reactor wake** - `W_wake` contains all three; the report says so. - `C:/tmp/profgen/causal/design_causal_364_v31.md:552`

* **Kernel wait vs run-queue inside `W_repoll`** - the interval is from the waker to the poll; it
  is neither "kernel" nor "CPU". - `C:/tmp/profgen/causal/design_causal_364_v31.md:553`

* **Inline loopback delivery** - a send on loopback can deliver to the peer inside the sending
  thread; the write bracket may therefore contain client-side work. It is charged to S_write and
  the report says the boundary is not observable. - `C:/tmp/profgen/causal/design_causal_364_v31.md:555`

* **The client's own cost** - `W_cli_write` and `C_cli_read` are outside the server's control and
  are reported separately; they are not attributed to either framework. - `C:/tmp/profgen/causal/design_causal_364_v31.md:558`

### 4. Instrumentation v2 - `C:/tmp/profgen/causal/design_causal_364_v31.md:563`

All of it in `C:/tmp/aether-causal/`, exported from the same commit as the clean arms. No product
file is edited, no prior-round artifact is touched. - `C:/tmp/profgen/causal/design_causal_364_v31.md:565`

### 4.1 The task wrapper and the waker proxy - `C:/tmp/profgen/causal/design_causal_364_v31.md:568`

`ProbedConn::new(inner)` wraps the connection future at its spawn site in the exported tree. On
poll it passes a `Waker` built from an Arc-held `WakeState` (forwarding to the runtime waker) into
`inner`. It records `t_p` on Pending, `t_w` on the first wake of a cycle and `t_e` on entry, with
the five rules of 3.3 and their counters. A connection migration carries the Arc, so the timestamps
are not thread-local (the frozen probe's scope stack is thread-local; this one is not). - `C:/tmp/profgen/causal/design_causal_364_v31.md:570`

### 4.2 The window checkpoints - `C:/tmp/profgen/causal/design_causal_364_v31.md:576`

Nine checkpoints per request at most, QPC: parse start/end, dispatch entry, handler return,
serialization end, write return, flush return, window close, plus the pre-window read return. With
the wrapper's three, the ledger reads 12 clocks per request; the budget is 1.5 us/req total (R4).
The existing line capture is unchanged in method (TSC, three functions) and is not part of the
ledger. - `C:/tmp/profgen/causal/design_causal_364_v31.md:578`

### 4.3 The request guard - `C:/tmp/profgen/causal/design_causal_364_v31.md:584`

`req_begin()` opens at `t_parse`, carries the peer port, the per-connection ordinal, the pointer to
the pre-window cycle list, and closes at the window close. It emits one record per request:
ordinal, port, t_parse, the eight segment endpoints, `W_in`, `reads_in_window`, `writes_in_window`,
`exit_kind`, `handler_polls`. The wrapper emits one record per request: the cycle list with
`(t_p, t_w, t_e, wake_kind, extra_wakes)`, the abort counters and the desync counter. - `C:/tmp/profgen/causal/design_causal_364_v31.md:586`

### 4.4 The generator - `C:/tmp/profgen/causal/design_causal_364_v31.md:592`

`loadgen_ts.rs` is a new file, not the frozen generator. It keeps the frozen pacing exactly
(schedule-based `sleep_until`, one in-flight per connection, the same request bytes, the same
`begun`/`end` points, `openloop_loadgen.rs:402-467, 594-616`) and adds three QPC stamps per request
(`t_begun`, `t_send_done`, `t_recv`) plus the local port and ordinal, into a preallocated buffer
dumped after the run. Its equivalence gate (R15) is: 1,000 captured requests byte-identical to the
frozen generator's, achieved rate within 2%, and on J0 its p50 within the pilot bar of the frozen
generator's p50 measured in the same pilot. - `C:/tmp/profgen/causal/design_causal_364_v31.md:594`

### 4.5 Probe-off, and the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v31.md:602`

The same binary carries `probe-off` (every counter behind one atomic load) and the normal mode, so
the overhead is priced by paired rows (R4). The in-situ injection build is a *separate* exported
tree with an env-gated QPC-calibrated 100 us spin inside the handler; it is hashed, and it is never
a measurement binary (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v31.md:604`

### 4.6 Dump v2 - `C:/tmp/profgen/causal/design_causal_364_v31.md:609`

Per row: the calibration (QPF, first/last QPC, the two processes' start ticks), the per-request
server records, the client records (or their joined form), and the header fields: build hash, mode,
workers, rate, duration, exit counts, join counts. No `clock=` label that can lie: the dump prints
`qpc_freq=` for wall and `tsc_per_ns=` only for the line capture, in separate sections. - `C:/tmp/profgen/causal/design_causal_364_v31.md:611`

### 5. Ruler gates (R0-R15), and the halt rule - `C:/tmp/profgen/causal/design_causal_364_v31.md:618`

Each is pass/fail on this box, before row 1. A failed gate stays failed; two failed design
iterations stop the phase with a written verdict that the platform cannot answer this question with
this ruler. That verdict is a result, not a failure to be repaired by measuring. - `C:/tmp/profgen/causal/design_causal_364_v31.md:620`

### 5.1 The gates, in order - `C:/tmp/profgen/causal/design_causal_364_v31.md:624`

Every gate names the defect it can catch, the method, and both verdicts. A gate with no fail
criterion is not a gate and is not in this table. - `C:/tmp/profgen/causal/design_causal_364_v31.md:626`

| gate | what it tests | method | pass | fail | - `C:/tmp/profgen/causal/design_causal_364_v31.md:629`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v31.md:630`

| R0 | the tools themselves: tiling arithmetic, join, verdicts | synthetic ledgers with known components (client write 3 us, W_wake 2, W_repoll 4, K_pre 7, S_parse 6, S_handler 50, S_serialize 5, S_write 80, S_flush 0.5, S_tail 12, C_back 9, C_cli_read 2) plus one planted ledger per outcome of 10.2 | recovery <= 1 ns; every verdict, null gate and INVALID path reproduced; negative intervals, duplicate/missing keys and non-monotone checkpoints rejected; hashes unchanged | any miss -> tools rewritten and re-hashed; a second R0 failure stops the phase | - `C:/tmp/profgen/causal/design_causal_364_v31.md:631`

| R1 | wire identity of the instrumented build | probe-off and probe-on, 24,000 requests each; 1,000 captured requests | 24,000 completed, 0 failed, 0 mismatch, exit 0, same 20-byte body; captured requests byte-identical to the frozen generator's | any row short, any mismatch, any body difference | - `C:/tmp/profgen/causal/design_causal_364_v31.md:632`

| R8 | wake/repoll split | inner future woken after a known 200 us, then blocked behind a pinned busy thread for a known 2 ms | both halves within 5% | either half outside 5% | - `C:/tmp/profgen/causal/design_causal_364_v31.md:639`

| R14 | instrumented tree reproduces the clean block | probe-off instrumented J0 vs clean J0; both arms' d | p50 within the pilot bar; d within the pilot bar; probe-on inflation reported, not corrected | either outside the pilot bar | - `C:/tmp/profgen/causal/design_causal_364_v31.md:645`

### 5.2 G8, the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v31.md:648`

The hardware gates prove the ruler on synthetic futures and on injected segments. G8 proves it on
the measured shape itself, which is the only test that licenses any internal number. - `C:/tmp/profgen/causal/design_causal_364_v31.md:650`

### 5.3 The halt rule - `C:/tmp/profgen/causal/design_causal_364_v31.md:657`

R0 fails -> tools are rewritten and re-hashed; R0 fails twice -> stop.
Any of R1-R15 fails -> the phase stops with a written ruler verdict; no block, no partial claims.
G8 fails -> the phase stops after the injection session; the arm-level contrasts are not measured. - `C:/tmp/profgen/causal/design_causal_364_v31.md:659`

### 6.1 The pilot (before the block, ~50 min, no result claims) - `C:/tmp/profgen/causal/design_causal_364_v31.md:667`

* P1 - null contrast: 10 reps of the J0@c64 clean cell (30 rows) in S1's exact structure and
  rotation. Gives `sd(d)`, `sd(n)` at the baseline. - `C:/tmp/profgen/causal/design_causal_364_v31.md:669`

* P2 - internal scatter: 8 rows of the instrumented J0@c64 (probe on) and 6 probe-off/probe-on
  pairs (12 rows) - **20 rows**, the count 12.1 prices. Gives `sd(C_out)`, `sd(L)`, `sd(C_back)`
  at the baseline and the probe overhead. - `C:/tmp/profgen/causal/design_causal_364_v31.md:671`

* P3 - generator equivalence: 4 rows with the frozen generator and 4 with `loadgen_ts`, plus the
  1,000-request capture. 8 rows. - `C:/tmp/profgen/causal/design_causal_364_v31.md:674`

* P4 - variance screen, and the answer to the paired-variance question: **8 sub-blocks x 3 reps
  per condition** (the first rep after each restart is excluded, so 2 usable reps per sub-block,
  **one unit value per sub-block - the mean of those 2 reps - 8 unit values per condition, df 7 at
  the analysis unit**), in each of the eight conditions the contrasts actually run in - clean
  J0@1000, J3@1000, clean J0@3000 pinned, J4@3000 pinned, and the same four instrumented (probe
  on). Clean: 4 conditions x 8 sub-blocks x 3 reps x 3 arms = 288 rows; internal: 4 conditions x 8
  sub-blocks x 3 reps x 1 = 96 rows. **384 recorded / 256 usable, ~61 min, 64 restarts.** - `C:/tmp/profgen/causal/design_causal_364_v31.md:676`

P4's only permitted output is **20 per-condition sds** - four clean conditions x {d, n} and four
instrumented conditions x {C_out, L, C_back} - each with its df (7). Each sd is taken over the 8
unit values of its condition, so it is the same quantity the block's K unit values measure, not a
per-rep sd and not a contrast sd: the two conditions' sds are composed into `X_u` by the rule
(6.2). This is the structural answer to the owner's point 2 - v3's 8 usable rows per condition
were 4 sub-block pairs, so its df 7 was nominal; v3.1's 8 unit values come from 8 separate
restarts, and the sheet carries each condition's own df (0.6). P4 computes no mean, no contrast
and no verdict, and none of its rows is in a family (6.3). - `C:/tmp/profgen/causal/design_causal_364_v31.md:684`

Rows against units, per condition (the table the third review asked for): - `C:/tmp/profgen/causal/design_causal_364_v31.md:693`

Why a screen and not a projection: the contrast's planning variance is `X_u = sqrt(sd_u,J^2 +
sd_u,0^2)` (6.2), and P1/P2 see only J0. Without P4 the term `sd_u,J` would have to be assumed
equal to `sd_u,0`, which is exactly the assumption the review refused. P4 measures both terms in
the conditions the block uses - including S2's 1000 req/s regime and S3's pinned workers, which
are not S1's condition. The sub-block split inside each condition exists because the block's own
unit is a sub-block pair (0.5); a screen of 8 consecutive reps per condition could not see that
structure, and a screen of 4 sub-blocks could not give the unit sd a usable df. - `C:/tmp/profgen/causal/design_causal_364_v31.md:714`

### 6.2 The n rule, completely fixed before the block - `C:/tmp/profgen/causal/design_causal_364_v31.md:722`

Two families, two rules. Both are computed from P4's measured sds and the pre-registered thresholds
below; neither can be changed after a contrast is seen. `n_rule.py` (12.2) computes the thresholds,
`n_select.py` (12.2) applies them to the screen's dump and prints the choice. Nothing is chosen by
hand. - `C:/tmp/profgen/causal/design_causal_364_v31.md:724`

**What the pilot measures, and what it does not.** `d_r = A_r - X_r` is computed per rep, so
`sd(d)` **is** the paired-difference sd: `Var(d) = Var(A) + Var(X) - 2 Cov(A, X)` is exactly the
quantity measured, with its covariance term inside it. Aether and Actix are never treated as
independent measurements, and no `sqrt(2)` is applied to that pair. What P1 and P2 cannot give from
J0 rows is the scatter of the *contrast* `g_r = d_r(J) - d_r(0)`; that is what P4 measures. - `C:/tmp/profgen/causal/design_causal_364_v31.md:729`

Switch points on `X_u` at equal scatter: **n = 36 up to 146.2 us; n = 48 up to 205.7 us; halt
above.** At the measured pair scale those read as f <= 1.02 and f <= 1.74. Three consequences worth
stating before the screen runs: (a) the margin at the reference is 1%, so **n = 48 is the honest
expectation** unless P4 reproduces the pair scale closely, and 12.1 prices it; (b) if the pairs
were independent (s0 = 108.9), equal scatter would already select 48 - the measured negative
within-pair correlation, not a modelling choice, is what makes 36 possible at all; (c) at the
frozen c64 rep sd a halt requires a within-pair correlation above 0.78, against 0.458 on the
noisiest measured cell (0.6, point 1). - `C:/tmp/profgen/causal/design_causal_364_v31.md:815`

Two changes from v3's rule, both required by this review: `c` and `RHO_MAX` are gone (the unit sd
is measured, not modelled), and the arbitrary 10% tie-break is replaced by `RSE`, the screen's own
df-7 uncertainty, which can only move the choice toward more units. - `C:/tmp/profgen/causal/design_causal_364_v31.md:824`

**Internal n.** The requirement ties F2's resolution to F1's, so a decision can fire: - `C:/tmp/profgen/causal/design_causal_364_v31.md:832`

**Realized caps, and each condition's job.** A cell whose realized `bar_g` (9.1) exceeds 120 us is
reported NOT RESOLVED whatever its contrast, and a co-movement decision whose realized `bar_mix`
would exceed 150 us is not issued (9.3). 120 is the F1 capability cap; 150 is `1.25 x 120`, the mix
the 0.75 rule implies - a consequence, not a third condition (0.6, point 3; 9.4). 0.75 itself
multiplies `bar_g_plan`, never the 187.8 gap: 0.75 x 187.8 = 140.85 is not a number this design
registers, and no rule or tool computes it. - `C:/tmp/profgen/causal/design_causal_364_v31.md:850`

**Screen precision.** Each of P4's 20 sds has df 7, so its relative standard error is
`1/sqrt(2*7)` = 26.7%. The delta-method RSE of `X_u` is `sqrt(sd_J^4 + sd_0^4) / (sqrt(14) X_u^2)`:
18.9% at equal scatter, 21.1% at f = 1.73, 22.0% at f = 2.0, approaching 26.7% as f grows. The
rule uses it as padding in one direction; the screen's df is printed beside every sd, and a sheet
whose df is below 7 refuses to choose n at all (`n_select.py` exit 4). (The second review quoted
13.4% / 14.9% / 15.8%; those figures treat `X` as a single sd, and 0.5 records the correction.) - `C:/tmp/profgen/causal/design_causal_364_v31.md:864`

### 6.3 What the pilot may not do - `C:/tmp/profgen/causal/design_causal_364_v31.md:884`

It may not choose which component is the target, may not change the effect class, and may not
change a manipulation. It fixes n and the bars only. Its rows are not part of any family - P4's
screen rows in particular produce sds and nothing else, and no mean, contrast or verdict is
computed from them. - `C:/tmp/profgen/causal/design_causal_364_v31.md:886`

### 6.4 The capability statement, with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v31.md:891`

The reference is now measured, not an equal-scatter identity: the frozen noise block's c64 pair
scale is sd_pair = 102.3 us (18 pairs; ANOVA ICC 0.000, pair-sd rho_hat -0.117), so
`X_u = sqrt(2) * 102.3 = 144.7 us` and the planning bar is `2.4581 * 144.7 * 1.1916 / sqrt(18)`:
**99.9 us at K = 18** and **84.4 us at K = 24** (6.2's first row; `n_rule.py` prints both). The
same two bars without the drift guard are 83.8 and 70.8 us; the guard costs 16.1 and 13.6 us, and
that is the honest price of not assuming zero serial dependence (6.2, "Why D"). - `C:/tmp/profgen/causal/design_causal_364_v31.md:893`

Against the frozen c64 gap (187.8) the K = 18 bar resolves **53%** of the gap and the K = 24 bar
45%; half of the gap (93.9 us) is outside both. Against the c8 gap (101.1) even the guarded 99.9 is
99% of the gap, so a c8 co-movement would be reported NOT RESOLVED unless the block's realized sds
fall below the reference - and the c8 rows are descriptive only, because F1 is sized on c64. - `C:/tmp/profgen/causal/design_causal_364_v31.md:900`

Three comparisons worth stating: - `C:/tmp/profgen/causal/design_causal_364_v31.md:905`

* v2's 85.0 us at n = 48 counted 36 rows as 36 independent units. The v3.1 figure at the same n is
  84.4 us - almost identical - but built from 24 measured unit sds, a df-23 t and a drift guard,
  not from an independence assumption. The agreement is a coincidence of the measured pair scale,
  not a validation of v2's arithmetic. - `C:/tmp/profgen/causal/design_causal_364_v31.md:907`

* The n = 36 choice at the reference clears the cap by 1.2 us (1%). The phase should therefore be
  planned at n = 48 (84.4 us, ~6 h 14) and will take 36 only if P4 reproduces the pair scale. - `C:/tmp/profgen/causal/design_causal_364_v31.md:915`

The realized bar (9.1, 9.2) is always computed from the block's own unit sds and its own lag-1 and
printed with every verdict, so this paragraph is a planning promise, not a claim about what will be
printed. P4's measured sds replace the reference: above `X_u = 205.7 us` the phase halts rather
than run an experiment whose answer is known in advance to be "not resolved", and at the frozen rep
scatter that halt requires a within-pair correlation above 0.78 (6.2). - `C:/tmp/profgen/causal/design_causal_364_v31.md:918`

### 7.1 Why these are the ones left - `C:/tmp/profgen/causal/design_causal_364_v31.md:935`

J3 and J4 are the only manipulations available without touching the product's source: one changes
the server's thread model, one changes its runnable environment. J6 adds a known amount at the
measured shape, which is the ruler's strongest possible test and needs no counterfactual claim.
Together they cover parallelism/contention, preemption, and a known quantity. - `C:/tmp/profgen/causal/design_causal_364_v31.md:937`

### 7.2 J3, and the regime label - `C:/tmp/profgen/causal/design_causal_364_v31.md:942`

At 3000 req/s a single worker needs 1.30 cores on the clean row's 432.94 us/req
(`report_noise.txt:169,191`) and S2 would be INVALID before its contrast existed. S2 therefore
runs **1000 req/s for both J0 and J3** (8,000 requests/row): 0.43 cores worst case, 2.3x headroom.
The S2 contrast is a separate regime and is labelled so in every table; its `g` is not comparable
to S1's 3000 req/s numbers. - `C:/tmp/profgen/causal/design_causal_364_v31.md:944`

### 7.3 J4, with the checks the review demanded - `C:/tmp/profgen/causal/design_causal_364_v31.md:950`

Workers are pinned to CPUs 0-7 in **both** S3 settings, so pinning is not the intervention. One
pressure thread, pinned to CPU 0, full duty, is started and stopped per sub-block; its pid,
affinity and start/stop ticks are recorded in the row. Two pre-registered signatures, no gate: if
the gap is rescheduling-sensitive, `g` grows by at least `bar_g` and `delta W_repoll > 0`; if it is
execution-driven, `|g| <= bar_g` while `S_total` rises equally in both arms. The dilution is
stated: one of eight CPUs is pressured, so a mean effect on the gap is expected to be a fraction of
the fully-pressured effect, and a null `g` here does not bound a heavier pressure. - `C:/tmp/profgen/causal/design_causal_364_v31.md:952`

### 7.4 J1, J2 and J5, kept as reasons not to re-add them - `C:/tmp/profgen/causal/design_causal_364_v31.md:960`

* **J1 (+16 headers)** - httparse and the allocation-free header store put the whole parse at
  6.7 us; the bar is 85-120 us. A guaranteed null, and its gate named an undefined `P_parse`. - `C:/tmp/profgen/causal/design_causal_364_v31.md:962`

* **J2 (3000 -> 1500 req/s)** - the frozen block achieved 2992.1-2999.7 of 3000, so the server is
  not the queue; halving the offered rate moves the client's inter-arrival, not a server-side
  queue. A null by construction. - `C:/tmp/profgen/causal/design_causal_364_v31.md:964`

* **J5 (#365 byte-writer)** - section 0.3: one write call per request already; the patch's region
  is ~5.7 us against a ~120 us bar. Not an arm here, and not a verdict on #365: track #365 stays
  open as a standalone owner A/B with its own bar. - `C:/tmp/profgen/causal/design_causal_364_v31.md:967`

### 8.1 The 948 vs 972 conflict, resolved - `C:/tmp/profgen/causal/design_causal_364_v31.md:975`

So 972 is clean *recorded* and 948 is *usable total*; v1 printed one where the other was meant.
Second defect: "9 alternating sub-blocks of 5 reps" cannot give 270/216/18 restarts; the totals
require 18 sub-blocks per session (9 per setting). v1's schedule could be executed at half size.
v2 used the 18-sub-block structure explicitly and printed recorded and usable in every table.
v3 keeps that discipline but doubles the sub-block count, because 18 sub-blocks alternate into 9
J/J0 pairs and 9 units cannot carry the reference bar (0.5). - `C:/tmp/profgen/causal/design_causal_364_v31.md:986`

### 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) - `C:/tmp/profgen/causal/design_causal_364_v31.md:993`

**Pairing and the analysis unit.** Usable rep i of a J sub-block pairs with usable rep i of its
adjacent J0 sub-block; internal contrasts pair the same way. The two differences of a pair are
averaged into one unit value, and the K unit values are what 9.1 and 9.2 estimate. The rep-level
rows are kept because they make the within-pair scatter visible: `icc_check.py` (12.2) measured it
at 0.458 on the noisiest cell (0.5), which is why m = 2 is the honest v3 unit and not m = 1. The
price is minutes between the two members of a pair; it is stated, and the drift it leaves is what
the contrast null `h` measures on the same pairing. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1054`

### 8.3 Row validity - `C:/tmp/profgen/causal/design_causal_364_v31.md:1062`

exit 0; completed = rate x duration (24,000 or 8,000); failed 0; mismatch 0; stderr empty; banner
workers equal to the condition; achieved within +/-2%; join pairs = completed (rate x duration),
0 unmatched, 0 duplicate keys; R12 structural counters clean. One retry per rep in the same slot; a second failure halts the block. No rebuild after row 1. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1064`

### 9.1 Arm-level (clean) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1072`

Families, fixed to what runs: **F1** = p50 contrasts for J3 and J4, K = 2, a' = 0.025.
**F1b** = cpu, switch and fault contrasts for J3 and J4, K = 6, a' = 0.00833. The arm tables for
J0@c8 and J0@c64 are descriptive: they replicate the frozen round, they do not re-establish it. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1102`

### 9.2 Internal - `C:/tmp/profgen/causal/design_causal_364_v31.md:1106`

Per sub-block pair, the ledger terms: `C_out, L, C_back, W_cli_write, C_cli_read`, and inside L the
eight segments. The internal contrast is the paired difference per position, averaged to a unit: - `C:/tmp/profgen/causal/design_causal_364_v31.md:1108`

    e_i = Q_i(J) - Q_i(0)        delta_Q_u = mean_i e_i
    bar_Q = t(1-a'/2, K-1) * sd(delta_Q_u) / sqrt(K)      K = 6 - `C:/tmp/profgen/causal/design_causal_364_v31.md:1111`

so the bar consumes the measured sd of the paired differences at the unit the block actually
delivers, exactly as 9.1 does for the clean arm. **F2** = {C_out, L, C_back} x {J3, J4}, K = 6,
a' = 0.00833. The eight segments, `S_write` included, are reported with the same formula and
labelled descriptive. The write channel is therefore measured and separated, not causally tested -
the reason is 0.3, and the report prints it beside the segment table. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1114`

### 9.3 The co-movement test (the causal step) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1120`

For each intervention J at c64, with `g` from F1 and `delta_Q` from F2: - `C:/tmp/profgen/causal/design_causal_364_v31.md:1122`

    bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)      (independent measurements; a separation
                                               threshold, not a 95% interval) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1124`

    VOID unless sign(delta_C_out + delta_L + delta_C_back) = sign(g) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1127`

    CONSISTENT-X  if |g - delta_X| <= bar_mix(X)
                  and |g - delta_Y| > bar_mix(Y) for every other named Y
    UNRESOLVED    otherwise (two inside, none inside, or a bar too wide to separate) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1129`

**D** = one decision per intervention, K = 2, a' = 0.025. Exactly one component or no verdict. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1133`

### 9.4 Why the bar is what it is, with numbers - `C:/tmp/profgen/causal/design_causal_364_v31.md:1135`

`bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)`. With 6.2's `bar_Q <= 0.75 * bar_g`, the worst case is
`bar_mix <= 1.25 * bar_g`: - `C:/tmp/profgen/causal/design_causal_364_v31.md:1137`

* at the planned bar the screen produces at the measured scale (bar_g_plan 118.8 us at K = 18):
  bar_mix <= **148.4 us**, 79% of the c64 gap (187.8); - `C:/tmp/profgen/causal/design_causal_364_v31.md:1140`

* at the pilot's cap (bar_g_plan 120 us): bar_mix <= **150.0 us**, 80% of the c64 gap - the widest
  a decision is ever allowed to be, and the reason 120 us is the halt threshold rather than a wish. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1142`

The 150 is not a separate condition: it is `1.25 x 120`, the product of the two conditions that
do the work (6.2 states each one's job - 120 caps `bar_g`, 0.75 sizes `bar_Q` relative to it).
140.85 (= 0.75 x 187.8) is not a quantity this design uses anywhere: 0.75 never multiplies the
gap, only the planned `bar_g`. At the realized bar the measured-scale projection is narrower -
about 124.9 us if the realized `bar_g` lands at the 99.9 projection - but the design never plans
on that; the ceiling it pre-registers is 150. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1145`

A decision fires only when the intervention moves `g` by more than bar_mix and one term tracks it
inside its own bar. The report states the realized numbers before showing any contrast, and it is
why the halt rule exists: an experiment that can only answer "unresolved" is not run. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1152`

### 10.1 Gates on the block - `C:/tmp/profgen/causal/design_causal_364_v31.md:1160`

G0 identity (before row 1 and after the last usable row): sha256 of the three arms, the two
generators, the pressure binary, the join/runner/report tools, the probe crate, the injection
build and this file; tree HEAD and `git diff --stat` hash; any movement voids the block.
G1 row validity (8.3). G2 re-derivation of cpu/req and every per-row column from raw counters.
G3 null gate per cell and per contrast. G4 verdicts only where G3 passed. G5 mechanism bounds for
any new switch/fault contrast, using the prior round's method and `price_max` across phases.
G6 probe integrity: R12 counters, closure, overhead. G7 manipulation: 7.2-7.3, or the condition is
INVALID. G8 in-situ injection (5.2). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1162`

### 10.2 The reading table - `C:/tmp/profgen/causal/design_causal_364_v31.md:1171`

Every report quotes the prior bounds at the top as prior: switches <= 0.93 us/req at c64, faults
<= 0.028 us/req, CPU differential unmeasured (bar 35.7 is a resolution limit, not a bound).
Every report prints section 1.2's indication with its three caveats, and beside it the **measured**
per-request outside share (`median(outside)`), which stands or falls on this design's own joined rows. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1184`

### 10.3 Invalidation - `C:/tmp/profgen/causal/design_causal_364_v31.md:1189`

1. Any G0 movement -> block INVALID; no partial use. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1191`

2. Any G6/R12 failure -> that row is aborted; a cell with an aborted row is INVALID. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1192`

3. Any G7 failure -> that condition INVALID; the others keep their verdicts. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1193`

4. Host: a sub-block whose utilization median exceeds twice its paired J0 median (J4's designed
   rise excluded) -> contrast INVALID as confounded. Host is recorded per row. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1194`

5. A second consecutive invalid attempt in a rep halts the block. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1196`

6. Interruption: per-rep resume, one retry, a second interruption refuses to resume, no verdict
   without a completed block. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1197`

7. No rebuild, no edit of a measurement input after row 1. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1199`

### 11.1 No decomposition and no cause - `C:/tmp/profgen/causal/design_causal_364_v31.md:1207`

* It cannot decompose the Actix-Aether gap: Actix is not instrumentable, and no arithmetic over
  Aether's ledger produces Actix's. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1209`

* It cannot show a component causes the gap; only that a named manipulation's response is
  consistent with it and separated from the other named terms. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1211`

* It cannot upgrade a bound into a cause. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1213`

### 11.2 Segments, wakes and the scheduler - `C:/tmp/profgen/causal/design_causal_364_v31.md:1215`

* It cannot separate preemption from execution inside a segment (no QTC on this box). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1217`

* It cannot separate wire from IOCP from the reactor wake inside `W_wake`, nor kernel wait from
  run queue inside `W_repoll`; each is a wall interval with a label. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1218`

* It cannot speak about the scheduling layer: the measured arm does not enable it. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1220`

### 11.3 Resolution - `C:/tmp/profgen/causal/design_causal_364_v31.md:1222`

* It cannot resolve a response smaller than the realized bar; the halt rule exists so that this
  case is not run. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1224`

### 11.4 What the planning bound cannot see - `C:/tmp/profgen/causal/design_causal_364_v31.md:1227`

The screen and the block now measure the same quantity at the same unit (6.1, 6.2): P4 delivers
8 sub-block pairs per condition, an sd at the pair level with df 7, and the block delivers K = 18
(or 24) such pairs. No correlation model sits between them - `RHO_MAX` and `c` are withdrawn, not
re-tuned - so the question "is the screen's unit the block's unit" has a structural answer, printed
in 6.1's rows-versus-units table. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1229`

What remains unmeasured: - `C:/tmp/profgen/causal/design_causal_364_v31.md:1235`

* **Longer-period drift.** P4 sees 8 consecutive pairs per condition; the block runs 18 (or 24).
  A drift whose period is longer than ~8 sub-blocks is invisible to the screen and appears in the
  block as extra between-pair scatter. The realized `bar_g` is then wider than planned (9.1) and
  the verdict comes back NOT RESOLVED at a printed bar. That is the design's failure mode and it
  is deliberate - a wide printed bar, never a resolution the rows do not support. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1237`

* **The screen's own sampling error.** With 8 unit values per condition the sd has df 7, and `X_u`
  carries a delta-method RSE of 18.9% at equal scatter, 26.7% at the far end of the table (6.2).
  The asymmetric rule absorbs this in one direction only: the one-sigma padded input may push the
  choice from 36 to 48, and it never halts the phase - only a point estimate whose n = 48 bar
  exceeds 120 does that. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1242`

* **Session-level effects.** P4 runs in its own sessions; a level shift specific to a session
  would not appear in the screen. It enters the block's own unit values and widens the realized
  bar there. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1247`

The converse error (a planning model that overstates the scatter) costs rows and nothing else.
Neither direction can manufacture a verdict, because no gate, null test or decision in 9.1-9.3
reads `X_u`, `X_hi`, the screen's sd or any planning input: every bar is realized from the block's
own unit values. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1251`

### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row - `C:/tmp/profgen/causal/design_causal_364_v31.md:1260`

| part | rows | time | - `C:/tmp/profgen/causal/design_causal_364_v31.md:1262`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v31.md:1263`

| S1 | 144 (138 usable) | ~23 min | - `C:/tmp/profgen/causal/design_causal_364_v31.md:1264`

| S2 (36 sub-blocks) | 324 (216 usable) | ~51 min | - `C:/tmp/profgen/causal/design_causal_364_v31.md:1265`

| S3 (36 sub-blocks) | 324 (216 usable) | ~51 min | - `C:/tmp/profgen/causal/design_causal_364_v31.md:1266`

The screen is the review's price: 384 rows and 64 restarts, ~61 min of execution, to replace an
assumed within-pair correlation with a measured unit-level sd and to size both families at the unit
the block delivers. Against v2's 960 block rows, v3.1's block is 1,308 recorded: +192 P4 (four
conditions, eight sub-blocks, three arms), +108 S2/S3 (54 each), +36 I2/I3 (18 each), +12 from the
P2 row-count correction; the pilot's 58 rows now sit inside the total (v2 left its 52 outside while
still pricing their time). The capability that buys is 6.2's 99.9 us realized projection at K = 18
with the screen's df 7 behind it, instead of a bar built on an assumed correlation. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1297`

v1's "~3 h 10" priced 972 recorded clean rows and excluded the ruler hour; it also priced a
schedule that could be executed at half size (8.1). v2's base landed close to v1 only because four
v1 conditions (J1, J2, J5 and the c8 confirmatory block) are gone and their time paid for the ruler
phase and the injection session. v3 was 51 min longer than v2 for the reason in 0.5 (the unit was
wrong and the fix is rows); v3.1 adds 38 min and 192 rows on top of v3, because the screen must
measure at the block's own unit (6.1, 6.2). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1305`

### 12.2 Artifacts, hashed and frozen before row 1 - `C:/tmp/profgen/causal/design_causal_364_v31.md:1312`

* `C:/tmp/aether-causal/` - probe v2 tree, exported at the clean commit; the probe-off binary; the
  100 us injection tree (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1314`

* `C:/tmp/aether-causal/instrument_causal.py` - the instrumentation tool (v1 omitted it), applied
  to the exported tree, emitting a patch series with its sha256. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1316`

* `C:/tmp/profgen/causal/loadgen_ts.rs` - timestamping generator (new file). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1318`

* `C:/tmp/profgen/causal/report_causal.py` - estimators, families, decisions, gates, reading table. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1323`

* `C:/tmp/profgen/causal/n_rule.py` - the t quantiles (bisection on the incomplete beta) and the
  v3.1 unit-level rule of 6.2: `CLEAN_UNITS` 36 -> K 18 and 48 -> K 24, `INTERNAL_UNITS` 12 -> 6 and
  24 -> 12, `BAR_G_MAX` 120, `BAR_Q_FRACTION` 0.75, `DF_SCREEN` 7, `LAG1_REF` 0.21 and
  `DRIFT = sqrt(1 + 2*0.21) = 1.1916`. Functions: `x_unit`, `rse_x` (delta method at df 7),
  `x_padded`, `bar_plan`, `bar_q_plan`, `select_block` (the block must pass every contrast),
  `select_clean`, `select_internal`, `realized_bar` (with `sqrt(max(1, 1 + 2*lag1))`).
  Dependency-free and reproducible from the file alone; `python n_rule.py` prints the eight-row
  clean table, both internal boundaries and the switch points. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1331`

* `C:/tmp/profgen/causal/n_select.py` - reads the P4 screen sheet (columns
  `probe,condition,quantity,sd_us,df`; unit-level sds and per-condition df only, no means), refuses
  any condition with df < 7, prints the per-cell table (`X_u`, RSE, `X_hi`, pred36, padded 36,
  pred48), the block decision and its `bar_g_plan` basis, the internal table against
  `bar_Q <= 0.75*bar_g_plan`, and the planned capability line. Exit codes: 0 = a choice was
  printed, 3 = halt, 2 = malformed or incomplete sheet, 4 = a screen df below 7, 5 = selftest
  mismatch. A `--selftest` mode asserts 12 labelled cases (8 clean, 1 block bar, 3 internal) and
  exits 5 on any mismatch; it claims nothing about this phase. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1339`

### 13. What the owner is being asked to review (not approve a run) - `C:/tmp/profgen/causal/design_causal_364_v31.md:1353`

The six points of the first review, each answered in place: - `C:/tmp/profgen/causal/design_causal_364_v31.md:1355`

1. **The 14.4 us subtraction** - withdrawn as a bound and restated as an indication with three
   caveats; the quantity is replaced by a measured per-request `outside` (1.2, 10.2). Nothing in
   the phase depends on the subtraction. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1357`

2. **The gate table** - R0-R15 with method, pass and fail for each, plus G8 in the same form
   (5.1, 5.2). Every failing verdict is named, and the halt rule is 5.3. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1360`

7. **The analysis unit** - 36 rows are 18 sub-block pairs, not 36 observations: K = 18 clean and
   K = 6 internal, and the layout is doubled to 36 sub-blocks per session because v2's 9 units put
   the reference bar above the cap (0.5, 6.2, 8.2, 9.1). v3 answered the within-pair correlation
   with `c = 0.8062` at `RHO_MAX = 0.30`; **v3.1 withdraws both** and has P4 measure the unit sd
   directly (0.6). The measured ICC table is 0.5's; what remains unmeasured is 11.4. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1381`

9. **What was refused, and why** - the reviewer's RSE figures for `X` (the delta method gives
   18.9-26.7%, not 13.4-15.8%), an ICC inflation of a naive bar (the bar is realized, so an
   inflation would be a second guess), and a halt at v2's cost (+51 min restores the reference bar,
   and the owner decides what is affordable). 0.5. - `C:/tmp/profgen/causal/design_causal_364_v31.md:1388`

10. **ICC and `c`** - computed what 0.458 would do (c = 0.8538, sd_pair 131.5, `X_u` 186.0, n =
    48 at pred 108.5 us, still inside the cap) and then removed the question instead of tuning its
    bound: `c` and `RHO_MAX` are withdrawn, P4 measures the sd at the block's own unit, and no
    gate, null test or decision reads a correlation estimate, so an optimistic value cannot move a
    verdict (0.6, 6.2). `icc_check.py`'s pair-scale table is kept as a descriptive reference and
    states why a negative estimate is not a licence to shrink a bar (12.2). - `C:/tmp/profgen/causal/design_causal_364_v31.md:1395`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Causal phase #364 - pre-registration v3.1 (DRAFT for owner review, NOT frozen) | 1 | 22 |
| 0. What changed, why, and what the owner ruled | 30 | 0 |
| 0.1 The three owner rulings, applied | 32 | 7 |
| 0.2 The twelve confirmed blockers, and where each is answered | 43 | 7 |
| 0.3 Why #365 is not an arm of this phase | 60 | 21 |
| 0.4 The six owner notes, mapped | 86 | 13 |
| 0.5 The second review: the analysis unit, and the seven smaller corrections | 102 | 22 |
| 0.6 The third review: four points, each with its arithmetic | 183 | 23 |
| 1. What the completed block established, and what it left open | 266 | 5 |
| 1.1 Scope fact that narrows the arm | 289 | 8 |
| 1.2 The window against the gap: an indication, not a bound | 300 | 18 |
| 1.3 The ruler that was withdrawn | 332 | 14 |
| 1.4 What the live candidates are, stated so they can fail | 351 | 8 |
| 2. Question and identification | 364 | 8 |
| 3. The quantities | 388 | 0 |
| 3.1 One clock, three instruments, one timeline | 390 | 4 |
| 3.2 The window L, closed after the tail | 434 | 12 |
| 3.3 The pre-window C_out, with wake and repoll split | 468 | 22 |
| 3.4 The post-window C_back | 508 | 3 |
| 3.5 Non-overlap: proof obligations, not assertions | 514 | 21 |
| 3.6 What is not separable, and is labelled so | 547 | 11 |
| 4. Instrumentation v2 | 563 | 2 |
| 4.1 The task wrapper and the waker proxy | 568 | 5 |
| 4.2 The window checkpoints | 576 | 5 |
| 4.3 The request guard | 584 | 5 |
| 4.4 The generator | 592 | 7 |
| 4.5 Probe-off, and the in-situ injection | 602 | 4 |
| 4.6 Dump v2 | 609 | 4 |
| 5. Ruler gates (R0-R15), and the halt rule | 618 | 3 |
| 5.1 The gates, in order | 624 | 8 |
| 5.2 G8, the in-situ injection | 648 | 2 |
| 5.3 The halt rule | 657 | 3 |
| 6. Pilot and n | 665 | 0 |
| 6.1 The pilot (before the block, ~50 min, no result claims) | 667 | 30 |
| 6.2 The n rule, completely fixed before the block | 722 | 33 |
| 6.3 What the pilot may not do | 884 | 4 |
| 6.4 The capability statement, with its arithmetic | 891 | 22 |
| 7. Interventions, each one variable | 926 | 0 |
| 7.1 Why these are the ones left | 935 | 4 |
| 7.2 J3, and the regime label | 942 | 5 |
| 7.3 J4, with the checks the review demanded | 950 | 7 |
| 7.4 J1, J2 and J5, kept as reasons not to re-add them | 960 | 8 |
| 8. Layout, pairing, and rows | 973 | 0 |
| 8.1 The 948 vs 972 conflict, resolved | 975 | 6 |
| 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) | 993 | 7 |
| 8.3 Row validity | 1062 | 3 |
| 9. Estimators and families | 1070 | 0 |
| 9.1 Arm-level (clean) | 1072 | 3 |
| 9.2 Internal | 1106 | 9 |
| 9.3 The co-movement test (the causal step) | 1120 | 8 |
| 9.4 Why the bar is what it is, with numbers | 1135 | 15 |
| 10. Reading each outcome | 1158 | 0 |
| 10.1 Gates on the block | 1160 | 8 |
| 10.2 The reading table | 1171 | 4 |
| 10.3 Invalidation | 1189 | 9 |
| 11. What this design cannot prove | 1205 | 0 |
| 11.1 No decomposition and no cause | 1207 | 5 |
| 11.2 Segments, wakes and the scheduler | 1215 | 4 |
| 11.3 Resolution | 1222 | 2 |
| 11.4 What the planning bound cannot see | 1227 | 23 |
| 12. Cost and artifacts | 1258 | 0 |
| 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row | 1260 | 18 |
| 12.2 Artifacts, hashed and frozen before row 1 | 1312 | 22 |
| 13. What the owner is being asked to review (not approve a run) | 1353 | 21 |

per-file cap: 577 quoted decision lines
omitted by cap: 349

