# Causal phase #364 - pre-registration v3 (DRAFT for owner review, NOT frozen)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/design_causal_364_v3.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 79.5 KiB, 1225 line(s), sha256 `d46e4b85975d`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: v3, written to answer the second independent review of v2 - the one that settled the paired-variance question and then found the analysis-unit defect behind it. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool and binary it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v3.md:3`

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
- ### 11.4 The planning bound cannot see between-sub-block scatter
- ## 12. Cost and artifacts
- ### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row
- ### 12.2 Artifacts, hashed and frozen before row 1
- ## 13. What the owner is being asked to review (not approve a run)

## Key lines (verbatim)

- [decision] Status: v3, written to answer the second independent review of v2 - the one that settled the paired-variance question and then found the analysis-unit defect behind it. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool and binary it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v3.md:3`
- [decision] Ruling 2 is a material change to an item the owner approved. It is stated here in full so the owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v3.md:35`
- [number] So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B (a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the owner orders it. If the owner wants it inside the phase as a labelled negative control, it re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v3.md:72`
- [verdict] **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v3.md:83`
- [number] **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v3.md:93`
- [decision] The second reviewer confirmed the √2 objection is retired (6.2 measures X and never assumes independence) and then found a deeper defect in the same arithmetic, which this revision accepts. - `C:/tmp/profgen/causal/design_causal_364_v3.md:99`
- [decision] **The finding.** The 36 g-values of a clean session are not 36 independent observations. The session is 18 sub-blocks alternating J and J0, 5 reps each, 4 usable, paired rep *i* to rep *i* of the adjacent sub-block (8.2). The 36 values therefore sit in **9 clusters of 4** (the clean family) and the 15 internal values in **3 clusters of 5**, because every rep inside a sub-block shares its restart, its process, and its drift. `t(df = 35)` and `t(df = 14)` are then anti-conservative, and a clustered block that used them could print a RESOLVED verdict the rows do not support. - `C:/tmp/profgen/causal/design_causal_364_v3.md:102`
- [number] **Why the row layout changes.** Keeping v2's 9 clusters and treating them honestly (K = 9, m = 4, df 8) gives a reference bar of `2.752 * sqrt(0.30 + 0.70/4) * 217.8 / 3 = 137.7 us`, above the 120 us cap: **v2 could not have run its own reference case once the unit was honest.** The layout therefore moves to K = 18 pairs of m = 2 (36 sub-blocks of 3 reps) clean and K = 6 pairs of m = 2 (12 sub-blocks of 3 reps) internal, which lands the reference bar at 101.7 us with df 17: - `C:/tmp/profgen/causal/design_causal_364_v3.md:127`
- [number] Paired block, 36 reps, 3000 req/s x 8 s, 24,000 req/row, workers 8, port 3901, arms `aether` / `actix` / `aether_self`, shapes c8 and c64. 221 raw rows, 216 valid, 36/36 reps, identity unchanged, report `pair_noise/report_noise.txt` sha256 `5016e285...`. - `C:/tmp/profgen/causal/design_causal_364_v3.md:173`
- [verdict] exit 0; completed = rate x duration (24,000 or 8,000); failed 0; mismatch 0; stderr empty; banner workers equal to the condition; achieved within +/-2%; join pairs = completed (rate x duration), 0 unmatched, 0 duplicate keys; R12 structural counters clean. One retry per rep in the same slot; a second failure halts the block. No rebuild after row 1. - `C:/tmp/profgen/causal/design_causal_364_v3.md:910`

## Decision coverage (verbatim)

### Causal phase #364 - pre-registration v3 (DRAFT for owner review, NOT frozen) - `C:/tmp/profgen/causal/design_causal_364_v3.md:1`

Status: v3, written to answer the second independent review of v2 - the one that settled the
paired-variance question and then found the analysis-unit defect behind it. Nothing here has been
built or measured. Nothing may be measured until (a) this file and every tool and binary it names
are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every
run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v3.md:3`

Supersedes: `design_causal_364_v2.md` (the v2 revision; its final hash is recorded in
`verification_causal_364_v3.md`, section 9, and it stays on disk), which in turn supersedes
`design_causal_364.md` (502 lines, 31,608 bytes,
sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`).
Answers: `review_causal_364.md` (v1 review, 429 lines, 25,499 bytes,
sha256 `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80`) and the second
review, restated in `verification_causal_364_v3.md`, sections 4.1 and 5.7. - `C:/tmp/profgen/causal/design_causal_364_v3.md:9`

The one structural change from v2: the 36 contrast values a session produces are **18 pairs of 2
usable reps, not 36 independent observations** (8.2, 9.1). The analysis unit is the sub-block pair,
the verdict bar carries df = K - 1, and the row layout changes to give K = 18 clean and K = 6
internal pairs (section 0.5). Everything else in v2 that the second review confirmed is corrected
in place; the seven textual defects it found are listed in 0.5. - `C:/tmp/profgen/causal/design_causal_364_v3.md:17`

### 0.1 The three owner rulings, applied - `C:/tmp/profgen/causal/design_causal_364_v3.md:27`

| # | owner ruling (session 2026-11-16) | v2 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:29`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v3.md:30`

| 1 | pre-window ledger: add it | added as the client-to-parse and tail-to-client terms of a per-request ledger (section 3), not as a side note | - `C:/tmp/profgen/causal/design_causal_364_v3.md:31`

| 2 | #365 byte-writer build: include it as a measurement arm | **reversed on evidence, see 0.3** - the lever's measured region sits ~20x below this phase's bar; track #365 stays a standalone owner A/B | - `C:/tmp/profgen/causal/design_causal_364_v3.md:32`

| 3 | J1 and J2: drop them | dropped; their reasons are kept in section 7.4 so they cannot return unnoticed | - `C:/tmp/profgen/causal/design_causal_364_v3.md:33`

Ruling 2 is a material change to an item the owner approved. It is stated here in full so the
owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v3.md:35`

### 0.2 The twelve confirmed blockers, and where each is answered - `C:/tmp/profgen/causal/design_causal_364_v3.md:38`

| id | defect | v2 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:40`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v3.md:41`

| B1 | window excludes the read wait; W_in structurally zero | the ledger includes everything outside the window (3.3, 3.4); W_in is expected zero and is a structural gate (R12) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:42`

| B2 | W charged the next request's inter-arrival | every interval is clamped to the request's own latency span (3.3); the gate's tiling cannot exceed the window | - `C:/tmp/profgen/causal/design_causal_364_v3.md:43`

| B3 | QTC unusable (~1.6 us/read, ~100k cycles/transition) | QTC removed from every reported quantity (3.6, 4.6); cycle-derived numbers from the prior round are withdrawn as durations (1.3) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:44`

| B4 | calibration label mixes two counters | one clock family (QPC) for every ledger quantity; TSC kept only inside the existing three-function line capture, reported separately (3.1, 4.2) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:45`

| B5 | K double-counted; T partly outside L; unclassified read | the window bracket closes after the tail (3.2); every transport call inside the window sits in exactly one segment; every read occurrence is classified (3.5) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:46`

| B6 | dominant term (socket write) excluded from F2 | C_out, L and C_back are all F2 targets; the write region is a named, reported segment (9.1) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:47`

| B7 | J3 at 3000 req/s on one worker is infeasible | S2 runs 1000 req/s for both J0 and J3, labelled a separate regime (7.2) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:48`

| B8 | J1/J2/J4 invalid or weak | J1/J2 dropped; J4 pinned, checked directly, with pre-registered numeric signatures (7.3) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:49`

| B9 | family and capability arithmetic wrong | families fixed to what runs (9.1); n set by a measured pilot rule, not by preference (6.2); the capability claim carries its own arithmetic (6.4) instead of v1's optimistic bar | - `C:/tmp/profgen/causal/design_causal_364_v3.md:50`

| B10 | phase-0 cannot prove the ruler | tool-level synthetic proof first (R0), then fifteen hardware gates R1-R15 (section 5), then an in-situ known-100-us injection at the measured shape (G8) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:51`

| B11 | overhead gate dimensioned against the gap | gate is 10% of L and 1.5 us/req, with the per-site cost printed (R4) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:52`

### 0.3 Why #365 is not an arm of this phase - `C:/tmp/profgen/causal/design_causal_364_v3.md:55`

The owner approved including the byte-writer A/B. Re-derived against the real write path, the
lever cannot reach this phase's resolution: - `C:/tmp/profgen/causal/design_causal_364_v3.md:57`

1. The route already assembles the whole response in `write_buf` and issues **one** `write_all`
   plus `flush` (`app.rs:4300-4333`). The frozen io dump records slot 1 at 24,003 calls for
   24,000 requests (`c64_D_p1_r1_io.txt:4`): 1.0001 transport writes per request and 0 Pending.
   A byte-writer variant cannot reduce a call count that is already one. - `C:/tmp/profgen/causal/design_causal_364_v3.md:60`

2. The region a byte-writer could touch is the serialization into `write_buf`: the `response`
   guard self time is 5.68 us (c8) and 5.96 us (c64) of wall (`report_final.txt:28-29`). The
   contrast bar this phase works with is 101.7-120 us (6.2). A patch confined to that region is a
   null by construction, at the same kind of distance that made J1 a guaranteed null. - `C:/tmp/profgen/causal/design_causal_364_v3.md:64`

3. What the write *call* costs is not server serialization: the wall bracket around it is
   121.9/127.7 us/req (`report_final.txt:179-180`) and it includes inline loopback delivery and
   any preemption. No byte-writer patch changes that; only the transport would. - `C:/tmp/profgen/causal/design_causal_364_v3.md:68`

So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose
measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B
(a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is
untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close
it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the
owner orders it. If the owner wants it inside the phase as a labelled negative control, it
re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze
waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v3.md:72`

### 0.4 The six owner notes, mapped - `C:/tmp/profgen/causal/design_causal_364_v3.md:81`

1. **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified
   against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v3.md:83`

2. **Wake vs Repoll** - split at task granularity with a waker proxy and five pre-registered
   hazard rules (3.3). On this shape the in-window suspension is zero; the split's work is in the
   pre-window term, where the read wait actually lives. - `C:/tmp/profgen/causal/design_causal_364_v3.md:85`

3. **948 vs 972** - both are real and measure different things; the resolved table and v2's own
   row arithmetic are in section 8.1. v2 prints recorded and usable separately, everywhere. - `C:/tmp/profgen/causal/design_causal_364_v3.md:88`

4. **Non-overlap of the components** - proved as a tiling, not asserted (3.5), and a tool-level
   gate recovers known amounts from synthetic ledgers before any hardware is touched (R0). - `C:/tmp/profgen/causal/design_causal_364_v3.md:90`

5. **Reviewer report and proposed changes before freezing** - this file. - `C:/tmp/profgen/causal/design_causal_364_v3.md:92`

6. **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler
   phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step
   (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v3.md:93`

### 0.5 The second review: the analysis unit, and the seven smaller corrections - `C:/tmp/profgen/causal/design_causal_364_v3.md:97`

The second reviewer confirmed the √2 objection is retired (6.2 measures X and never assumes
independence) and then found a deeper defect in the same arithmetic, which this revision accepts. - `C:/tmp/profgen/causal/design_causal_364_v3.md:99`

**The finding.** The 36 g-values of a clean session are not 36 independent observations. The
session is 18 sub-blocks alternating J and J0, 5 reps each, 4 usable, paired rep *i* to rep *i* of
the adjacent sub-block (8.2). The 36 values therefore sit in **9 clusters of 4** (the clean
family) and the 15 internal values in **3 clusters of 5**, because every rep inside a sub-block
shares its restart, its process, and its drift. `t(df = 35)` and `t(df = 14)` are then
anti-conservative, and a clustered block that used them could print a RESOLVED verdict the rows do
not support. - `C:/tmp/profgen/causal/design_causal_364_v3.md:102`

**Measured, not assumed.** `icc_check.py` reads the frozen 2026-11-16 noise-control rows (owner-run,
sha256 `9a0f9635…`) and groups the 36 recorded reps in order into blocks of m = 2, 4 and 12. The
groups are not restarts - there is one restart in that block, the machine reboot between reps 18
and 19 - so the estimate measures serial dependence at the pair scale, which is exactly what the
sub-block restart exists to control: - `C:/tmp/profgen/causal/design_causal_364_v3.md:110`

| block | quantity | sd (us) | lag-1 | m = 2: ICC / design effect | m = 4: ICC / DE | m = 12: ICC / DE | - `C:/tmp/profgen/causal/design_causal_364_v3.md:116`

|---|---|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v3.md:117`

| c8 | d = A - X | 117.6 | +0.324 | 0.458 / 1.46 | 0.275 / 1.82 | 0.223 / 3.45 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:118`

| c8 | n = A - S | 84.1 | +0.133 | 0.176 / 1.18 | 0.124 / 1.37 | 0.147 / 2.61 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:119`

| c64 | d = A - X | 154.0 | -0.022 | 0.000 / 1.00 | 0.050 / 1.15 | 0.012 / 1.14 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:120`

| c64 | n = A - S | 97.5 | -0.394 | 0.000 / 1.00 | 0.000 / 1.00 | 0.000 / 1.00 | - `C:/tmp/profgen/causal/design_causal_364_v3.md:121`

**The seven smaller defects the same review found, and where each is fixed** - `C:/tmp/profgen/causal/design_causal_364_v3.md:141`

| 5 | `n_select.py` cannot distinguish a choice from a halt; missing internal rows exit 0 | exit 0 choice / 3 halt / 2 malformed / 4 screen precision; internal rows required; df < 7 refuses | - `C:/tmp/profgen/causal/design_causal_364_v3.md:149`

**What was refused.** The review's stated relative standard error of X (13.4% at equal scatter,
14.9% at f = 1.73, 15.8% as f grows) is wrong in direction. With X² = s_J² + s_0² and
Var(s²) = 2 sd⁴/df at df = 7 each, the delta method gives
`RSE(X)² = (sd_J⁴ + sd_0⁴) / (14 X⁴)`: 18.9% at equal scatter, 21.1% at f = 1.73, rising to 26.7%
as f grows - the reviewer's numbers are what one gets by treating X as a single sd. 6.2 prints the
corrected figures; the 10% tie-break is kept because 10% is still well under the smallest of them. - `C:/tmp/profgen/causal/design_causal_364_v3.md:153`

### 1. What the completed block established, and what it left open - `C:/tmp/profgen/causal/design_causal_364_v3.md:171`

G5 priced both event channels and excluded them as carriers of a CPU difference of the observed
size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012
and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460
of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% /
8.8%. - `C:/tmp/profgen/causal/design_causal_364_v3.md:188`

### 1.1 Scope fact that narrows the arm - `C:/tmp/profgen/causal/design_causal_364_v3.md:194`

The comparison arm is `framework/benchmarks/comparators/aether_arm`, which calls
`AetherApp::run` without `with_scheduling` (`app.rs:2310`). The measured arm has no admission
window and no scheduler queue; this phase says nothing about the scheduler. The measured loop is
the inline HTTP/1.1 connection loop: the read `select!` at `app.rs:3337-3344`, dispatch at
`app.rs:2778` and `:2957`, response serialize at `:4309-4313`, `write_all`+`flush` at `:4331-4333`,
`split_to` at `:3122` (WebSocket, unreachable here) and `:3179` (HTTP path), buffer reset
`:3188-3192`, re-price `:3199`, latch resets `:3210-3217`, shared core at `serve.rs:287`, inline
handler poll in `serve.rs:943-977`, watch read in `serve.rs:191-210`. - `C:/tmp/profgen/causal/design_causal_364_v3.md:196`

### 1.2 The window against the gap: an indication, not a bound - `C:/tmp/profgen/causal/design_causal_364_v3.md:205`

* all-guard wall per request in the instrumented round (probe on): 166.6 us at c8 and 173.4 us
  at c64 (`report_final.txt:179-180`); - `C:/tmp/profgen/causal/design_causal_364_v3.md:209`

* the paired clean round's c64 gap: 187.8 us (bar 74.7). - `C:/tmp/profgen/causal/design_causal_364_v3.md:211`

1. **Medians do not add.** The per-request identity (3.1) says `latency_i = outside_i + L_i` for
   each request. It licenses `median(outside)` only from the same requests joined, never
   `median(latency) - median(L)`; the two blocks share no joined rows. - `C:/tmp/profgen/causal/design_causal_364_v3.md:216`

2. **Different blocks, different regime.** The instrumented round's own p50 was 345 us (c8) and
   346 us (c64) (`report_final.txt:174-176`), while the paired round's per-arm p50 ran 464-1354 us
   (`report_noise.txt` run rows). The two blocks do not describe the same latency level, so 173.4
   is not an upper bound for the window in the block that produced 187.8. - `C:/tmp/profgen/causal/design_causal_364_v3.md:219`

3. **Only one arm has a window.** `outside_A >= gap - L_A` needs `L_A`, `outside_A` and Actix's
   `L_X + outside_X` from the same rows; Actix cannot be instrumented at all, so one side of the
   comparison does not exist. - `C:/tmp/profgen/causal/design_causal_364_v3.md:223`

v2 replaces the inference with a measurement. Every instrumented request carries the exact tiling,
so `outside_i = latency_i - L_i` is computed per request from joined records (3.1); its median is
reportable; R5's known-amount injection proves the tiling recovers amounts before any block runs.
If the measured outside share is small, the indication was wrong and the report says so; if it is
large, the bound is v2's own, not a subtraction across blocks. - `C:/tmp/profgen/causal/design_causal_364_v3.md:231`

### 1.3 The ruler that was withdrawn - `C:/tmp/profgen/causal/design_causal_364_v3.md:237`

`c64_T_p1_r2_calib.txt`: `cycle_read_ns=1604.72`, `cycles_per_ns=1.9898`, `tsc_per_ns=1.9920`,
`sleep1ms=94819`, `sleep5ms=103186`, `sleep20ms=97210`, `sleep10x1ms=1040819`. One
`QueryThreadCycleTime` read costs ~1.6 us and a blocking transition is charged ~100k cycles
(~50 us) regardless of duration. The probe's `dump_lines` prints `clock=tsc tsc_per_ns=` with the
value of `cycles_per_ns()` (`probe-prof/src/lib.rs:417-425`). - `C:/tmp/profgen/causal/design_causal_364_v3.md:239`

Consequences, applied everywhere in v2: - `C:/tmp/profgen/causal/design_causal_364_v3.md:245`

* no QTC reads at all; `cpu_cyc`/`cpu_valid` are not reported as durations (they are already zero
  in the retained dumps); - `C:/tmp/profgen/causal/design_causal_364_v3.md:247`

* the io "cycles per call" (224.37 / 225.01 us in `report_final.txt:33-35`) and every `self-cpu`
  column are **withdrawn as durations** - they are not time on this platform. `report_final.txt`
  already shows `self-cpu` negative on two of three line functions, which is the same artefact; - `C:/tmp/profgen/causal/design_causal_364_v3.md:249`

* the wall columns stand and are the only numbers this phase consumes from the prior round; - `C:/tmp/profgen/causal/design_causal_364_v3.md:252`

* the claim "the socket write is 121.9/127.7 us" is a wall statement and includes any preemption
  and any inline loopback delivery. It is not execution, and v2 never calls it execution. - `C:/tmp/profgen/causal/design_causal_364_v3.md:253`

### 1.4 What the live candidates are, stated so they can fail - `C:/tmp/profgen/causal/design_causal_364_v3.md:256`

* execution inside the window whose total CPU difference this box cannot resolve (CPU/req NOT
  RESOLVED, bar 35.7 us is a resolution limit, never an upper bound); - `C:/tmp/profgen/causal/design_causal_364_v3.md:258`

* off-CPU time around the window - before the read that delivers the request, after the flush -
  which no event count prices and which the window by construction excludes; - `C:/tmp/profgen/causal/design_causal_364_v3.md:260`

* wall stretching inside the window by preemption, inseparable from execution with this ruler
  (1.3), so every segment is a wall interval and is labelled as such; - `C:/tmp/profgen/causal/design_causal_364_v3.md:262`

* rescheduling as *dwell*: run-queue time between the waker and the next poll. Measurable only at
  task granularity, and only where a Pending exists - which is the pre-window read, not the window. - `C:/tmp/profgen/causal/design_causal_364_v3.md:264`

### 2. Question and identification - `C:/tmp/profgen/causal/design_causal_364_v3.md:269`

1. For Aether, a per-request tiling of `t_end - t_begun` into disjoint wall intervals (3.1-3.5),
   that closes exactly and whose components are individually measured by different instruments. - `C:/tmp/profgen/causal/design_causal_364_v3.md:281`

2. For the pair, the change in the gap under a one-variable intervention, with a paired null (9.1). - `C:/tmp/profgen/causal/design_causal_364_v3.md:283`

3. The co-movement of (1) and (2): whether the gap's response is consistent with exactly one named
   ledger term at a pre-registered threshold, and separated from the others (9.3). - `C:/tmp/profgen/causal/design_causal_364_v3.md:284`

The inference is intervention consistency, not proof of causation. Its strength comes from
repeating it over manipulations that act on different terms. Its weakness is that a term can move
for a reason unrelated to the gap; the reading table (10.2) makes that outcome readable. - `C:/tmp/profgen/causal/design_causal_364_v3.md:287`

### 3.1 One clock, three instruments, one timeline - `C:/tmp/profgen/causal/design_causal_364_v3.md:295`

The join key is `(peer_port, ordinal)`: the server records the connection's peer port and a
per-connection request counter; the generator records the same port (its local port) and the same
ordinal. One in-flight per connection makes the ordinal unambiguous. A row is valid only with
24,000 matched pairs, 0 unmatched, 0 duplicate keys. - `C:/tmp/profgen/causal/design_causal_364_v3.md:334`

### 3.2 The window L, closed after the tail - `C:/tmp/profgen/causal/design_causal_364_v3.md:339`

`t_parse` is the first head-parse attempt for the request (fresh read or pipelined bytes).
`t_tail` is the return of the flush for that request's response, i.e. after `flush()` at
`app.rs:4333` and **before** `split_to` (`:3179`), the buffer reset (`:3188-3192`), the re-price
(`:3199`) and the latch resets (`:3210-3217`). Those run outside every L, in the next request's
pre-window (3.3), which is where they belong; v1 put them partly outside the window while counting
them in T. - `C:/tmp/profgen/causal/design_causal_364_v3.md:341`

Segments, all wall QPC intervals between checkpoints inside one task poll: - `C:/tmp/profgen/causal/design_causal_364_v3.md:348`

    L = S_parse + S_route + S_handler + S_serialize + S_write + S_flush + S_tail + W_in - `C:/tmp/profgen/causal/design_causal_364_v3.md:350`

| term | from -> to (code) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:352`

|---|---| - `C:/tmp/profgen/causal/design_causal_364_v3.md:353`

| S_parse | parse start -> parse end (`app.rs` loop head parse) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:354`

| S_route | parse end -> dispatch entry (`serve.rs:875`) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:355`

| S_handler | dispatch entry -> handler returned Ready (`serve.rs:943-977`) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:356`

| S_serialize | handler return -> head+body written into `write_buf` (`app.rs:4300-4313`) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:357`

| S_write | serialization done -> `write_all` returns (`app.rs:4332`) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:358`

| S_flush | `write_all` return -> `flush` returns (`app.rs:4333`) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:359`

| S_tail | `flush` return -> the loop's close point for this request (`app.rs:4334-4343`: the timeout wrapper's return and the close decision) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:360`

### 3.3 The pre-window C_out, with wake and repoll split - `C:/tmp/profgen/causal/design_causal_364_v3.md:373`

The connection task sleeps on `select!` over shutdown and `timeout(read)`
(`app.rs:3337-3344`). Every suspension of the task is therefore visible at the task level: the
task wrapper installs a waker proxy whose `wake` records `t_w` and forwards to the cloned runtime
waker; the wrapper records `t_p` when the inner future returns Pending and `t_e` at each poll
entry. The split is only well defined at this granularity - one waker is shared by all arms of the
`select!` - and v2 never attributes a wake to a future. - `C:/tmp/profgen/causal/design_causal_364_v3.md:375`

Decomposition of C_out with an exact clamp, for every Pending->poll cycle j in
[t_send_done, t_parse]: - `C:/tmp/profgen/causal/design_causal_364_v3.md:382`

    a_j = max(t_send_done, t_p_j)             (t_p_j is at or after the previous window close)
    W_wake_j   = max(0, t_w_j - a_j)          waker invocation minus the sleep start
    W_repoll_j = max(0, t_e_j - max(t_w_j, a_j))   poll entry minus the wake
    K_pre      = wall inside the delivering poll_read, from `io_sample`
    S_pre_tail = t_parse - max(read return, previous window close)   loop work before the parse - `C:/tmp/profgen/causal/design_causal_364_v3.md:385`

    C_out = sum_j (W_wake_j + W_repoll_j) + K_pre + S_pre_tail      (closure <= 100 ns) - `C:/tmp/profgen/causal/design_causal_364_v3.md:391`

This is where the owner's second note lands: `W_wake` is "wake latency" and `W_repoll` is "run
queue delay", each a wall interval, each labelled, neither called kernel time. Rules, each with a
counter: - `C:/tmp/profgen/causal/design_causal_364_v3.md:393`

* wake during poll (`t_w < t_p`): `W_wake = 0`, `W_repoll = t_e - t_p`, increment
  `wake_before_pending`; the stored wake timestamp is replaced by CAS; - `C:/tmp/profgen/causal/design_causal_364_v3.md:397`

* later wakes after the first in a cycle: increment `extra_wakes`, never move `t_w`; - `C:/tmp/profgen/causal/design_causal_364_v3.md:399`

* poll entered with no wake observed: charge the interval to `W_wake`, increment
  `repoll_without_wake`; do not estimate a run-queue part; - `C:/tmp/profgen/causal/design_causal_364_v3.md:400`

* cancellation: the proxy's state is Arc-held and forwards to a cloned runtime waker after drop;
  increment `cancelled_pending`; charge nothing; - `C:/tmp/profgen/causal/design_causal_364_v3.md:402`

* timer wakes are labelled separately from readiness wakes (`wake_kind`), assigned where the
  future is registered, never inferred from timing; - `C:/tmp/profgen/causal/design_causal_364_v3.md:404`

* pipelined bytes already in the buffer: `t_parse` precedes any read, so `C_out` reduces to
  `S_pre_tail` and the cycle list is empty; `pipelined_requests` counts them. - `C:/tmp/profgen/causal/design_causal_364_v3.md:406`

The expected shape at this load: one cycle per request, `W_wake` carrying wire+IOCP+reactor latency,
`W_repoll` carrying the wait for a worker, `K_pre` the read, `S_pre_tail` the loop work. R12
requires the cycle count's mean <= 1.05 and prints its maximum. - `C:/tmp/profgen/causal/design_causal_364_v3.md:409`

### 3.4 The post-window C_back - `C:/tmp/profgen/causal/design_causal_364_v3.md:413`

`t_tail` to the client's `t_recv`: the write's completion on the wire, the client's IOCP delivery,
its wake and its read. It is a client-and-kernel interval, reported beside L, never inside it. It
is a named F2 target because it can carry a gap: nothing in Aether's window bounds it. - `C:/tmp/profgen/causal/design_causal_364_v3.md:415`

### 3.5 Non-overlap: proof obligations, not assertions - `C:/tmp/profgen/causal/design_causal_364_v3.md:419`

The ledger is a half-open tiling of [t_begun, t_end]: - `C:/tmp/profgen/causal/design_causal_364_v3.md:421`

1. **Adjacency** - five intervals, each ending where the next starts (3.1). No interval is a
   difference of enclosing scopes, so no interval can contain another. - `C:/tmp/profgen/causal/design_causal_364_v3.md:423`

2. **Window segments** - one monotone token per task, one open token at a time, every checkpoint
   inside [t_parse, t_tail]; out-of-order or nested checkpoints abort the record (counters in
   R12). The sum over segments plus `W_in` equals L by construction, and L is independently
   bracketed outside the segment stack (a QPC read taken by the wrapper at open and close). - `C:/tmp/profgen/causal/design_causal_364_v3.md:425`

3. **Suspension** - a Pending can occur only between polls, so it is either inside `W_in` (if the
   window is open) or inside a pre-window cycle. A Pending inside the window on this shape is a
   structural failure of the assumption, and R12 fails the row if it occurs without an open token
   (v1's "suspected unrecorded suspension" is replaced by this structural rule plus 1.2's closure). - `C:/tmp/profgen/causal/design_causal_364_v3.md:429`

4. **Transport calls** - each `poll_read`/`poll_write` call is bracketed once and lands in exactly
   one segment (3.2); the io sampler's call count must equal the segment-implied count
   (`reads_in_window`, `writes_in_window`), or the row is aborted. - `C:/tmp/profgen/causal/design_causal_364_v3.md:433`

5. **Pipelining** - bytes already buffered make `t_parse` earlier than any read; the cycle list is
   empty and `pipelined_requests` counts the case. Pipelined bytes never create an unmatched
   wake because no wake is expected for them. - `C:/tmp/profgen/causal/design_causal_364_v3.md:436`

6. **Exit paths** - every path closes the window at a named point and writes the record:
   normal keep-alive, client gone during the write (`Answered::Close`), write timeout, 100-continue
   interim, WebSocket handshake (not this route), and the `ClientGone` watch. The measured route
   must show 0 non-normal exits per row (R12). - `C:/tmp/profgen/causal/design_causal_364_v3.md:439`

7. **The eps-free window** - there is no residual inside L: L is the independent bracket and the
   segments are its checkpoints. The old `eps = L - sum` was zero by construction (B5's fifth
   counterexample); it is replaced by the cross-instrument closure of 3.1 and by the structural
   gates. - `C:/tmp/profgen/causal/design_causal_364_v3.md:443`

The tool-level proof (R0) feeds synthetic per-request records with known components, including
deliberately impossible ones (negative interval, duplicate key, missing ordinal, out-of-order
checkpoint), and requires exact recovery and exact rejection. - `C:/tmp/profgen/causal/design_causal_364_v3.md:448`

### 3.6 What is not separable, and is labelled so - `C:/tmp/profgen/causal/design_causal_364_v3.md:452`

* **Preemption from execution** - no QTC, so a wall segment includes any preemption inside it. All
  S_* are wall intervals; the report never calls them CPU. A preempted segment and a slow segment
  are the same measurement. This is a declared limitation of the ruler, not a hidden assumption. - `C:/tmp/profgen/causal/design_causal_364_v3.md:454`

* **Wire from IOCP from reactor wake** - `W_wake` contains all three; the report says so. - `C:/tmp/profgen/causal/design_causal_364_v3.md:457`

* **Kernel wait vs run-queue inside `W_repoll`** - the interval is from the waker to the poll; it
  is neither "kernel" nor "CPU". - `C:/tmp/profgen/causal/design_causal_364_v3.md:458`

* **Inline loopback delivery** - a send on loopback can deliver to the peer inside the sending
  thread; the write bracket may therefore contain client-side work. It is charged to S_write and
  the report says the boundary is not observable. - `C:/tmp/profgen/causal/design_causal_364_v3.md:460`

* **The client's own cost** - `W_cli_write` and `C_cli_read` are outside the server's control and
  are reported separately; they are not attributed to either framework. - `C:/tmp/profgen/causal/design_causal_364_v3.md:463`

### 4. Instrumentation v2 - `C:/tmp/profgen/causal/design_causal_364_v3.md:468`

All of it in `C:/tmp/aether-causal/`, exported from the same commit as the clean arms. No product
file is edited, no prior-round artifact is touched. - `C:/tmp/profgen/causal/design_causal_364_v3.md:470`

### 4.1 The task wrapper and the waker proxy - `C:/tmp/profgen/causal/design_causal_364_v3.md:473`

`ProbedConn::new(inner)` wraps the connection future at its spawn site in the exported tree. On
poll it passes a `Waker` built from an Arc-held `WakeState` (forwarding to the runtime waker) into
`inner`. It records `t_p` on Pending, `t_w` on the first wake of a cycle and `t_e` on entry, with
the five rules of 3.3 and their counters. A connection migration carries the Arc, so the timestamps
are not thread-local (the frozen probe's scope stack is thread-local; this one is not). - `C:/tmp/profgen/causal/design_causal_364_v3.md:475`

### 4.2 The window checkpoints - `C:/tmp/profgen/causal/design_causal_364_v3.md:481`

Nine checkpoints per request at most, QPC: parse start/end, dispatch entry, handler return,
serialization end, write return, flush return, window close, plus the pre-window read return. With
the wrapper's three, the ledger reads 12 clocks per request; the budget is 1.5 us/req total (R4).
The existing line capture is unchanged in method (TSC, three functions) and is not part of the
ledger. - `C:/tmp/profgen/causal/design_causal_364_v3.md:483`

### 4.3 The request guard - `C:/tmp/profgen/causal/design_causal_364_v3.md:489`

`req_begin()` opens at `t_parse`, carries the peer port, the per-connection ordinal, the pointer to
the pre-window cycle list, and closes at the window close. It emits one record per request:
ordinal, port, t_parse, the eight segment endpoints, `W_in`, `reads_in_window`, `writes_in_window`,
`exit_kind`, `handler_polls`. The wrapper emits one record per request: the cycle list with
`(t_p, t_w, t_e, wake_kind, extra_wakes)`, the abort counters and the desync counter. - `C:/tmp/profgen/causal/design_causal_364_v3.md:491`

### 4.4 The generator - `C:/tmp/profgen/causal/design_causal_364_v3.md:497`

`loadgen_ts.rs` is a new file, not the frozen generator. It keeps the frozen pacing exactly
(schedule-based `sleep_until`, one in-flight per connection, the same request bytes, the same
`begun`/`end` points, `openloop_loadgen.rs:402-467, 594-616`) and adds three QPC stamps per request
(`t_begun`, `t_send_done`, `t_recv`) plus the local port and ordinal, into a preallocated buffer
dumped after the run. Its equivalence gate (R15) is: 1,000 captured requests byte-identical to the
frozen generator's, achieved rate within 2%, and on J0 its p50 within the pilot bar of the frozen
generator's p50 measured in the same pilot. - `C:/tmp/profgen/causal/design_causal_364_v3.md:499`

### 4.5 Probe-off, and the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v3.md:507`

The same binary carries `probe-off` (every counter behind one atomic load) and the normal mode, so
the overhead is priced by paired rows (R4). The in-situ injection build is a *separate* exported
tree with an env-gated QPC-calibrated 100 us spin inside the handler; it is hashed, and it is never
a measurement binary (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v3.md:509`

### 4.6 Dump v2 - `C:/tmp/profgen/causal/design_causal_364_v3.md:514`

Per row: the calibration (QPF, first/last QPC, the two processes' start ticks), the per-request
server records, the client records (or their joined form), and the header fields: build hash, mode,
workers, rate, duration, exit counts, join counts. No `clock=` label that can lie: the dump prints
`qpc_freq=` for wall and `tsc_per_ns=` only for the line capture, in separate sections. - `C:/tmp/profgen/causal/design_causal_364_v3.md:516`

### 5. Ruler gates (R0-R15), and the halt rule - `C:/tmp/profgen/causal/design_causal_364_v3.md:523`

Each is pass/fail on this box, before row 1. A failed gate stays failed; two failed design
iterations stop the phase with a written verdict that the platform cannot answer this question with
this ruler. That verdict is a result, not a failure to be repaired by measuring. - `C:/tmp/profgen/causal/design_causal_364_v3.md:525`

### 5.1 The gates, in order - `C:/tmp/profgen/causal/design_causal_364_v3.md:529`

Every gate names the defect it can catch, the method, and both verdicts. A gate with no fail
criterion is not a gate and is not in this table. - `C:/tmp/profgen/causal/design_causal_364_v3.md:531`

| gate | what it tests | method | pass | fail | - `C:/tmp/profgen/causal/design_causal_364_v3.md:534`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v3.md:535`

| R0 | the tools themselves: tiling arithmetic, join, verdicts | synthetic ledgers with known components (client write 3 us, W_wake 2, W_repoll 4, K_pre 7, S_parse 6, S_handler 50, S_serialize 5, S_write 80, S_flush 0.5, S_tail 12, C_back 9, C_cli_read 2) plus one planted ledger per outcome of 10.2 | recovery <= 1 ns; every verdict, null gate and INVALID path reproduced; negative intervals, duplicate/missing keys and non-monotone checkpoints rejected; hashes unchanged | any miss -> tools rewritten and re-hashed; a second R0 failure stops the phase | - `C:/tmp/profgen/causal/design_causal_364_v3.md:536`

| R1 | wire identity of the instrumented build | probe-off and probe-on, 24,000 requests each; 1,000 captured requests | 24,000 completed, 0 failed, 0 mismatch, exit 0, same 20-byte body; captured requests byte-identical to the frozen generator's | any row short, any mismatch, any body difference | - `C:/tmp/profgen/causal/design_causal_364_v3.md:537`

| R2 | export identity vs instrumentation identity | compare export tree to the clean commit; hash the patch series, probe crate, generators, tools, binaries | export commit and diff equal the clean arms'; every hash recorded in the manifest | any diff, any unhashed artifact | - `C:/tmp/profgen/causal/design_causal_364_v3.md:538`

| R3 | one clock domain across two processes | echo probe: client sends its QPC, server timestamps receipt and replies with both, 1,000 times | same QPF in both; `0 < t_server - t_send < 1 ms` and `0 < t_reply - t_server < 1 ms` for 100%; inferred one-way mean offset <= 1 us | any bound exceeded | - `C:/tmp/profgen/causal/design_causal_364_v3.md:539`

| R4 | the ledger's own cost | QPC read loop; paired probe-off/probe-on rows | per-checkpoint cost printed; total ledger <= 1.5 us/req; probe-on L inflation <= 10% of L | either budget exceeded (internal shares become directional-only, stated; the gate still fails) | - `C:/tmp/profgen/causal/design_causal_364_v3.md:540`

| R5 | partition recovery with known amounts | injection build adds known amounts simultaneously to client write, each C_out component, two window segments and C_back | each term recovered within +/-(2% + 200 ns); per-request tiling closes within 100 ns | any term outside tolerance | - `C:/tmp/profgen/causal/design_causal_364_v3.md:541`

| R6 | known execution is priced where it is spent | 200 us spin inside S_handler | S_handler within 5%; no other term moves beyond its measured noise | S_handler off by >5% or another term moves | - `C:/tmp/profgen/causal/design_causal_364_v3.md:542`

| R8 | wake/repoll split | inner future woken after a known 200 us, then blocked behind a pinned busy thread for a known 2 ms | both halves within 5% | either half outside 5% | - `C:/tmp/profgen/causal/design_causal_364_v3.md:544`

| R14 | instrumented tree reproduces the clean block | probe-off instrumented J0 vs clean J0; both arms' d | p50 within the pilot bar; d within the pilot bar; probe-on inflation reported, not corrected | either outside the pilot bar | - `C:/tmp/profgen/causal/design_causal_364_v3.md:550`

### 5.2 G8, the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v3.md:553`

The hardware gates prove the ruler on synthetic futures and on injected segments. G8 proves it on
the measured shape itself, which is the only test that licenses any internal number. - `C:/tmp/profgen/causal/design_causal_364_v3.md:555`

### 5.3 The halt rule - `C:/tmp/profgen/causal/design_causal_364_v3.md:562`

R0 fails -> tools are rewritten and re-hashed; R0 fails twice -> stop.
Any of R1-R15 fails -> the phase stops with a written ruler verdict; no block, no partial claims.
G8 fails -> the phase stops after the injection session; the arm-level contrasts are not measured. - `C:/tmp/profgen/causal/design_causal_364_v3.md:564`

### 6.1 The pilot (before the block, ~50 min, no result claims) - `C:/tmp/profgen/causal/design_causal_364_v3.md:572`

* P1 - null contrast: 10 reps of the J0@c64 clean cell (30 rows) in S1's exact structure and
  rotation. Gives `sd(d)`, `sd(n)` at the baseline. - `C:/tmp/profgen/causal/design_causal_364_v3.md:574`

* P2 - internal scatter: 8 rows of the instrumented J0@c64 (probe on) and 6 probe-off/probe-on
  pairs (12 rows) - **20 rows**, the count 12.1 prices. Gives `sd(C_out)`, `sd(L)`, `sd(C_back)`
  at the baseline and the probe overhead. - `C:/tmp/profgen/causal/design_causal_364_v3.md:576`

* P3 - generator equivalence: 4 rows with the frozen generator and 4 with `loadgen_ts`, plus the
  1,000-request capture. 8 rows. - `C:/tmp/profgen/causal/design_causal_364_v3.md:579`

* P4 - variance screen, and the answer to the paired-variance question: **4 sub-blocks x 3 reps
  per condition** (the first rep after each restart is excluded, so 2 usable reps per sub-block,
  8 usable reps per condition, df 7), in each of the eight conditions the contrasts actually run
  in - clean J0@1000, J3@1000, clean J0@3000 pinned, J4@3000 pinned, and the same four
  instrumented (probe on). Clean: 4 conditions x 4 sub-blocks x 3 reps x 3 arms = 144 rows;
  internal: 4 conditions x 4 sub-blocks x 3 reps x 1 = 48 rows. **192 recorded / 128 usable,
  ~30 min, 32 restarts.** - `C:/tmp/profgen/causal/design_causal_364_v3.md:581`

P4's only permitted output is **20 per-condition sds** - four clean conditions x {d, n} and four
instrumented conditions x {C_out, L, C_back} - each with its df (7). It also prints the
between-sub-block component it can see at 4 clusters (df 3), clearly flagged and not used to
choose n (11.4). It computes no mean, no contrast and no verdict, and none of its rows is in a
family (6.3). - `C:/tmp/profgen/causal/design_causal_364_v3.md:589`

Why a screen and not a projection: the contrast's planning variance is `X = sqrt(sd_J^2 + sd_0^2)`
(6.2), and P1/P2 see only J0. Without P4 the term `sd_J` would have to be assumed equal to `sd_0`,
which is exactly the assumption the review refused. P4 measures both terms in the conditions the
block uses - including S2's 1000 req/s regime and S3's pinned workers, which are not S1's
condition. The sub-block split inside each condition exists because the block's own unit is a
sub-block pair (0.5); a screen of 9 consecutive reps per condition could not see that structure. - `C:/tmp/profgen/causal/design_causal_364_v3.md:595`

### 6.2 The n rule, completely fixed before the block - `C:/tmp/profgen/causal/design_causal_364_v3.md:602`

Two families, two rules. Both are computed from P4's measured sds and the pre-registered thresholds
below; neither can be changed after a contrast is seen. `n_rule.py` (12.2) computes the thresholds,
`n_select.py` (12.2) applies them to the screen's dump and prints the choice. Nothing is chosen by
hand. - `C:/tmp/profgen/causal/design_causal_364_v3.md:604`

**What the pilot measures, and what it does not.** `d_r = A_r - X_r` is computed per rep, so
`sd(d)` **is** the paired-difference sd: `Var(d) = Var(A) + Var(X) - 2 Cov(A, X)` is exactly the
quantity measured, with its covariance term inside it. Aether and Actix are never treated as
independent measurements, and no `sqrt(2)` is applied to that pair. What P1 and P2 cannot give from
J0 rows is the scatter of the *contrast* `g_r = d_r(J) - d_r(0)`; that is what P4 measures. - `C:/tmp/profgen/causal/design_causal_364_v3.md:609`

**The planning variance, separated into its two covariances.** J and its J0 partner are measured in
separate sessions with no shared rows, so their *sampling* covariance is zero by construction. Their
*process* covariance is not known to be zero: a drift that moves both members of a pair enters
`Var(g)` with a sign this design cannot read before the block. So - `C:/tmp/profgen/causal/design_causal_364_v3.md:615`

    Var(g) = Var(d_J) + Var(d_0) - 2 Cov_process
    X = sqrt(sd_J^2 + sd_0^2)        (Cov_process treated as >= 0; same for h = n_J - n_0) - `C:/tmp/profgen/causal/design_causal_364_v3.md:620`

`X` is a **planning bound**, not an exact planning sd. If `Cov_process` is negative, `X` is
optimistic - and that is why no verdict is `X`-based (9.1): every bar a verdict uses is realized
from the block's own rows, so an optimistic plan widens a printed bar and cannot manufacture a
resolution. `sqrt(2)` appears only as the equal-scatter identity `X = sqrt(2) * sd_0`; it is never
assumed. - `C:/tmp/profgen/causal/design_causal_364_v3.md:623`

**The analysis unit.** The 36 values a session produces are 18 (J, J0) pairs of 2 usable reps, not
36 independent observations (0.5, 8.2). The pre-registered unit is the pair: `g_u` is the mean of
the 2 usable `g_r` in unit u, the estimate is the mean of the K pair means, and `sd_u = sd(g_u)` is
measured across units. The planning sd of a pair mean is bounded through the ICC bound measured on
this box (0.5): - `C:/tmp/profgen/causal/design_causal_364_v3.md:629`

    sd_u <= c * sd,    c = sqrt(RHO_MAX + (1 - RHO_MAX)/m),  RHO_MAX = 0.30, m = 2  ->  c = 0.8062 - `C:/tmp/profgen/causal/design_causal_364_v3.md:635`

**Internal n.** The requirement ties F2's resolution to F1's, so a decision can fire: - `C:/tmp/profgen/causal/design_causal_364_v3.md:684`

| bar_g_plan | X_Q at K = 6 (n = 12) | X_Q at K = 12 (n = 24) | equal-scatter level sd, 6 / 12 | decision | - `C:/tmp/profgen/causal/design_causal_364_v3.md:695`

**Realized caps.** A cell whose realized `bar_g` (9.1) exceeds 120 us is reported NOT RESOLVED
whatever its contrast, and a co-movement decision that would need `bar_mix > 150 us` is not issued
(9.3). The effect class therefore survives an optimistic `X` or `RHO_MAX`: neither can buy a
resolution, only a wider printed bar. - `C:/tmp/profgen/causal/design_causal_364_v3.md:706`

**Screen precision.** Each of P4's 20 sds has df 7, so its relative standard error is
`1/sqrt(2*7)` = 26.7%. The delta-method RSE of `X` is `sqrt(sd_J^4 + sd_0^4) / (sqrt(14) * X^2)`:
18.9% at equal scatter, 21.1% at f = 1.73, rising to 26.7% as f grows. The 10% boundary rule sends
a borderline `X` to the worse side, and the screen's df is printed beside the choice. (The second
review quoted 13.4% / 14.9% / 15.8%; those figures treat `X` as a single sd, and 0.5 records the
correction.) - `C:/tmp/profgen/causal/design_causal_364_v3.md:719`

* Tie-break, fixed now: a measured `X` or `X_Q` within 10% of a decision boundary is treated as the
  worse side (the larger n or the halt). The screen's sd is used as measured, and its df is printed
  with the bar so a reader can see how thin the estimate is. - `C:/tmp/profgen/causal/design_causal_364_v3.md:736`

### 6.3 What the pilot may not do - `C:/tmp/profgen/causal/design_causal_364_v3.md:740`

It may not choose which component is the target, may not change the effect class, and may not
change a manipulation. It fixes n and the bars only. Its rows are not part of any family - P4's
screen rows in particular produce sds and nothing else, and no mean, contrast or verdict is
computed from them. - `C:/tmp/profgen/causal/design_causal_364_v3.md:742`

### 6.4 The capability statement, with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v3.md:747`

At the frozen round's equal-scatter reference (sd(d) 117.6 / 154.0, sd(n) 84.1 / 97.5, so
`X = sqrt(2) * sd_0`), the v3 contrast bar at n = 36 (K = 18) is **77.7 us (c8) and 101.7 us
(c64)**, and at n = 48 (K = 24) **65.6 / 85.9 us** (6.2's table). Against the frozen gaps
(101.1 / 187.8) the n = 36 c64 bar resolves 54% of the gap and the n = 48 bar 46%; half of the
c64 gap (93.9 us) is outside both. The c8 figure is descriptive only - F1 is sized on c64
(8.2) - and at 77.7 us it is 77% of the c8 gap, so a c8 co-movement would be reported NOT
RESOLVED unless the block's realized sds fall well below the reference. - `C:/tmp/profgen/causal/design_causal_364_v3.md:749`

The bar is larger than v2's (64.9 / 85.0) because v2 counted 36 rows as 36 independent units;
the v3 bar counts 18 sub-block pairs at t(0.9875, 17) = 2.4581 and a clustering inflation
c = 0.8062 at RHO_MAX = 0.30, m = 2 (0.5). That is the price of the honest unit, and it is the
only change in this version that *reduces* capability. - `C:/tmp/profgen/causal/design_causal_364_v3.md:757`

P4's measured sds replace the reference: if `X` at or below the equal-scatter value, the phase
runs with the bar above or narrower; if the intervention scatters more, the same table prices it
(n = 48 buys 85.9 us at `X = 217.8`), and above `X = 273.7 us` - the tie-broken halt point, the
raw boundary being 304.1 - the phase halts rather than run an experiment whose answer is known in
advance to be "not resolved". The realized bar (9.1) is always computed from the observed
unit-level sd and printed with every verdict, so this paragraph is a planning promise, not a
claim about what will be printed. - `C:/tmp/profgen/causal/design_causal_364_v3.md:762`

### 7.1 Why these are the ones left - `C:/tmp/profgen/causal/design_causal_364_v3.md:781`

J3 and J4 are the only manipulations available without touching the product's source: one changes
the server's thread model, one changes its runnable environment. J6 adds a known amount at the
measured shape, which is the ruler's strongest possible test and needs no counterfactual claim.
Together they cover parallelism/contention, preemption, and a known quantity. - `C:/tmp/profgen/causal/design_causal_364_v3.md:783`

### 7.2 J3, and the regime label - `C:/tmp/profgen/causal/design_causal_364_v3.md:788`

At 3000 req/s a single worker needs 1.30 cores on the clean row's 432.94 us/req
(`report_noise.txt:169,191`) and S2 would be INVALID before its contrast existed. S2 therefore
runs **1000 req/s for both J0 and J3** (8,000 requests/row): 0.43 cores worst case, 2.3x headroom.
The S2 contrast is a separate regime and is labelled so in every table; its `g` is not comparable
to S1's 3000 req/s numbers. - `C:/tmp/profgen/causal/design_causal_364_v3.md:790`

### 7.3 J4, with the checks the review demanded - `C:/tmp/profgen/causal/design_causal_364_v3.md:796`

Workers are pinned to CPUs 0-7 in **both** S3 settings, so pinning is not the intervention. One
pressure thread, pinned to CPU 0, full duty, is started and stopped per sub-block; its pid,
affinity and start/stop ticks are recorded in the row. Two pre-registered signatures, no gate: if
the gap is rescheduling-sensitive, `g` grows by at least `bar_g` and `delta W_repoll > 0`; if it is
execution-driven, `|g| <= bar_g` while `S_total` rises equally in both arms. The dilution is
stated: one of eight CPUs is pressured, so a mean effect on the gap is expected to be a fraction of
the fully-pressured effect, and a null `g` here does not bound a heavier pressure. - `C:/tmp/profgen/causal/design_causal_364_v3.md:798`

### 7.4 J1, J2 and J5, kept as reasons not to re-add them - `C:/tmp/profgen/causal/design_causal_364_v3.md:806`

* **J1 (+16 headers)** - httparse and the allocation-free header store put the whole parse at
  6.7 us; the bar is 85-120 us. A guaranteed null, and its gate named an undefined `P_parse`. - `C:/tmp/profgen/causal/design_causal_364_v3.md:808`

* **J2 (3000 -> 1500 req/s)** - the frozen block achieved 2992.1-2999.7 of 3000, so the server is
  not the queue; halving the offered rate moves the client's inter-arrival, not a server-side
  queue. A null by construction. - `C:/tmp/profgen/causal/design_causal_364_v3.md:810`

* **J5 (#365 byte-writer)** - section 0.3: one write call per request already; the patch's region
  is ~5.7 us against a ~120 us bar. Not an arm here, and not a verdict on #365: track #365 stays
  open as a standalone owner A/B with its own bar. - `C:/tmp/profgen/causal/design_causal_364_v3.md:813`

### 8.1 The 948 vs 972 conflict, resolved - `C:/tmp/profgen/causal/design_causal_364_v3.md:821`

So 972 is clean *recorded* and 948 is *usable total*; v1 printed one where the other was meant.
Second defect: "9 alternating sub-blocks of 5 reps" cannot give 270/216/18 restarts; the totals
require 18 sub-blocks per session (9 per setting). v1's schedule could be executed at half size.
v2 used the 18-sub-block structure explicitly and printed recorded and usable in every table.
v3 keeps that discipline but doubles the sub-block count, because 18 sub-blocks alternate into 9
J/J0 pairs and 9 units cannot carry the reference bar (0.5). - `C:/tmp/profgen/causal/design_causal_364_v3.md:832`

### 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) - `C:/tmp/profgen/causal/design_causal_364_v3.md:839`

**Pairing and the analysis unit.** Usable rep i of a J sub-block pairs with usable rep i of its
adjacent J0 sub-block; internal contrasts pair the same way. The two differences of a pair are
averaged into one unit value, and the K unit values are what 9.1 and 9.2 estimate. The rep-level
rows are kept because they make the within-pair scatter visible: `icc_check.py` (12.2) measured it
at 0.458 on the noisiest cell (0.5), which is why m = 2 is the honest v3 unit and not m = 1. The
price is minutes between the two members of a pair; it is stated, and the drift it leaves is what
the contrast null `h` measures on the same pairing. - `C:/tmp/profgen/causal/design_causal_364_v3.md:900`

### 8.3 Row validity - `C:/tmp/profgen/causal/design_causal_364_v3.md:908`

exit 0; completed = rate x duration (24,000 or 8,000); failed 0; mismatch 0; stderr empty; banner
workers equal to the condition; achieved within +/-2%; join pairs = completed (rate x duration),
0 unmatched, 0 duplicate keys; R12 structural counters clean. One retry per rep in the same slot; a second failure halts the block. No rebuild after row 1. - `C:/tmp/profgen/causal/design_causal_364_v3.md:910`

### 9.1 Arm-level (clean) - `C:/tmp/profgen/causal/design_causal_364_v3.md:918`

Families, fixed to what runs: **F1** = p50 contrasts for J3 and J4, K = 2, a' = 0.025.
**F1b** = cpu, switch and fault contrasts for J3 and J4, K = 6, a' = 0.00833. The arm tables for
J0@c8 and J0@c64 are descriptive: they replicate the frozen round, they do not re-establish it. - `C:/tmp/profgen/causal/design_causal_364_v3.md:948`

### 9.2 Internal - `C:/tmp/profgen/causal/design_causal_364_v3.md:952`

Per sub-block pair, the ledger terms: `C_out, L, C_back, W_cli_write, C_cli_read`, and inside L the
eight segments. The internal contrast is the paired difference per position, averaged to a unit: - `C:/tmp/profgen/causal/design_causal_364_v3.md:954`

    e_i = Q_i(J) - Q_i(0)        delta_Q_u = mean_i e_i
    bar_Q = t(1-a'/2, K-1) * sd(delta_Q_u) / sqrt(K)      K = 6 - `C:/tmp/profgen/causal/design_causal_364_v3.md:957`

so the bar consumes the measured sd of the paired differences at the unit the block actually
delivers, exactly as 9.1 does for the clean arm. **F2** = {C_out, L, C_back} x {J3, J4}, K = 6,
a' = 0.00833. The eight segments, `S_write` included, are reported with the same formula and
labelled descriptive. The write channel is therefore measured and separated, not causally tested -
the reason is 0.3, and the report prints it beside the segment table. - `C:/tmp/profgen/causal/design_causal_364_v3.md:960`

### 9.3 The co-movement test (the causal step) - `C:/tmp/profgen/causal/design_causal_364_v3.md:966`

For each intervention J at c64, with `g` from F1 and `delta_Q` from F2: - `C:/tmp/profgen/causal/design_causal_364_v3.md:968`

    bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)      (independent measurements; a separation
                                               threshold, not a 95% interval) - `C:/tmp/profgen/causal/design_causal_364_v3.md:970`

    VOID unless sign(delta_C_out + delta_L + delta_C_back) = sign(g) - `C:/tmp/profgen/causal/design_causal_364_v3.md:973`

    CONSISTENT-X  if |g - delta_X| <= bar_mix(X)
                  and |g - delta_Y| > bar_mix(Y) for every other named Y
    UNRESOLVED    otherwise (two inside, none inside, or a bar too wide to separate) - `C:/tmp/profgen/causal/design_causal_364_v3.md:975`

**D** = one decision per intervention, K = 2, a' = 0.025. Exactly one component or no verdict. - `C:/tmp/profgen/causal/design_causal_364_v3.md:979`

### 9.4 Why the bar is what it is, with numbers - `C:/tmp/profgen/causal/design_causal_364_v3.md:981`

`bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)`. With 6.2's `bar_Q <= 0.75 * bar_g`, the worst case is
`bar_mix <= 1.25 * bar_g`: - `C:/tmp/profgen/causal/design_causal_364_v3.md:983`

* at the reference (bar_g_plan 101.7 us at K = 18): bar_mix <= 127.2 us, 68% of the c64 gap; - `C:/tmp/profgen/causal/design_causal_364_v3.md:986`

* at the pilot's cap (bar_g 120 us): bar_mix <= 150 us, 80% of the c64 gap - the widest a
  decision is ever allowed to be, and the reason 120 us is the halt threshold rather than a wish. - `C:/tmp/profgen/causal/design_causal_364_v3.md:987`

A decision fires only when the intervention moves `g` by more than bar_mix and one term tracks it
inside its own bar. The report states the realized numbers before showing any contrast, and it is
why the halt rule exists: an experiment that can only answer "unresolved" is not run. - `C:/tmp/profgen/causal/design_causal_364_v3.md:990`

### 10.1 Gates on the block - `C:/tmp/profgen/causal/design_causal_364_v3.md:998`

G0 identity (before row 1 and after the last usable row): sha256 of the three arms, the two
generators, the pressure binary, the join/runner/report tools, the probe crate, the injection
build and this file; tree HEAD and `git diff --stat` hash; any movement voids the block.
G1 row validity (8.3). G2 re-derivation of cpu/req and every per-row column from raw counters.
G3 null gate per cell and per contrast. G4 verdicts only where G3 passed. G5 mechanism bounds for
any new switch/fault contrast, using the prior round's method and `price_max` across phases.
G6 probe integrity: R12 counters, closure, overhead. G7 manipulation: 7.2-7.3, or the condition is
INVALID. G8 in-situ injection (5.2). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1000`

### 10.2 The reading table - `C:/tmp/profgen/causal/design_causal_364_v3.md:1009`

Every report quotes the prior bounds at the top as prior: switches <= 0.93 us/req at c64, faults
<= 0.028 us/req, CPU differential unmeasured (bar 35.7 is a resolution limit, not a bound).
Every report prints section 1.2's indication with its three caveats, and beside it the **measured**
per-request outside share (`median(outside)`), which stands or falls on this design's own joined rows. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1022`

### 10.3 Invalidation - `C:/tmp/profgen/causal/design_causal_364_v3.md:1027`

1. Any G0 movement -> block INVALID; no partial use. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1029`

2. Any G6/R12 failure -> that row is aborted; a cell with an aborted row is INVALID. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1030`

3. Any G7 failure -> that condition INVALID; the others keep their verdicts. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1031`

4. Host: a sub-block whose utilization median exceeds twice its paired J0 median (J4's designed
   rise excluded) -> contrast INVALID as confounded. Host is recorded per row. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1032`

5. A second consecutive invalid attempt in a rep halts the block. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1034`

6. Interruption: per-rep resume, one retry, a second interruption refuses to resume, no verdict
   without a completed block. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1035`

7. No rebuild, no edit of a measurement input after row 1. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1037`

8. No optional stopping, no extension, no dropping a condition after data is seen. A drop only
   before freeze, recorded here. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1038`

### 11.1 No decomposition and no cause - `C:/tmp/profgen/causal/design_causal_364_v3.md:1045`

* It cannot decompose the Actix-Aether gap: Actix is not instrumentable, and no arithmetic over
  Aether's ledger produces Actix's. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1047`

* It cannot show a component causes the gap; only that a named manipulation's response is
  consistent with it and separated from the other named terms. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1049`

* It cannot upgrade a bound into a cause. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1051`

### 11.2 Segments, wakes and the scheduler - `C:/tmp/profgen/causal/design_causal_364_v3.md:1053`

* It cannot separate preemption from execution inside a segment (no QTC on this box). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1055`

* It cannot separate wire from IOCP from the reactor wake inside `W_wake`, nor kernel wait from
  run queue inside `W_repoll`; each is a wall interval with a label. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1056`

* It cannot speak about the scheduling layer: the measured arm does not enable it. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1058`

### 11.3 Resolution - `C:/tmp/profgen/causal/design_causal_364_v3.md:1060`

* It cannot resolve a response smaller than the realized bar; the halt rule exists so that this
  case is not run. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1062`

### 11.4 The planning bound cannot see between-sub-block scatter - `C:/tmp/profgen/causal/design_causal_364_v3.md:1065`

The unit the block delivers is the sub-block pair, and `RHO_MAX = 0.30` bounds the within-pair
correlation with a value measured on the frozen rows (0.5). It cannot bound the scatter *between*
sub-blocks, because a sub-block's level is set by its restart and by where in the session it sits,
and no recorded block of this shape exists to measure that. P4 sees it at 4 clusters per condition - `C:/tmp/profgen/causal/design_causal_364_v3.md:1067`

- df 3, printed with the screen but not used to choose n. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1071`

What this costs: if the between-sub-block sd is larger than the planning model assumes, the
realized `bar_g` is wider than the planned one and verdicts come back NOT RESOLVED at a printed
bar. That is the design's failure mode and it is deliberate - a wide printed bar, never a
resolution the rows do not support. The converse error (a planning model that overstates the
scatter) costs rows and nothing else. Neither direction can manufacture a verdict, because no gate,
null test or decision in 9.1-9.3 reads `RHO_MAX`, `X` or `c`. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1073`

A related limit, stated once: `c` assumes the pair's two reps are exchangeable inside a sub-block.
`icc_check.py` estimates the pair-scale correlation on a block that had one restart across 36 reps,
which is the closest available, but it is not the same schedule - the frozen block has no per-pair
restart, so the measured 0.458 is an upper reference rather than this design's own value. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1080`

### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row - `C:/tmp/profgen/causal/design_causal_364_v3.md:1089`

v1's "~3 h 10" priced 972 recorded clean rows and excluded the ruler hour; it also priced a
schedule that could be executed at half size (8.1). v2's base landed close to v1 only because four
v1 conditions (J1, J2, J5 and the c8 confirmatory block) are gone and their time paid for the ruler
phase and the injection session. v3 is 51 min longer than v2 for the reason in 0.5: the unit was
wrong, and the fix is rows. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1129`

### 12.2 Artifacts, hashed and frozen before row 1 - `C:/tmp/profgen/causal/design_causal_364_v3.md:1135`

* `C:/tmp/aether-causal/` - probe v2 tree, exported at the clean commit; the probe-off binary; the
  100 us injection tree (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1137`

* `C:/tmp/aether-causal/instrument_causal.py` - the instrumentation tool (v1 omitted it), applied
  to the exported tree, emitting a patch series with its sha256. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1139`

* `C:/tmp/profgen/causal/loadgen_ts.rs` - timestamping generator (new file). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1141`

* `C:/tmp/profgen/causal/join_ledger.py` - join and tiling; tested only on synthetic records (R0). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1142`

* `C:/tmp/profgen/causal/pressure.rs` - one pinned full-duty thread. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1143`

* `C:/tmp/profgen/causal/echo_probe.rs` - clock-domain echo test (R3). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1144`

* `C:/tmp/profgen/causal/run_causal.py` - rotation, identity, retry, resume, per-row evidence. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1145`

* `C:/tmp/profgen/causal/report_causal.py` - estimators, families, decisions, gates, reading table. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1146`

* `C:/tmp/profgen/causal/gen_manifest_causal.py` - this phase's manifest. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1147`

* `C:/tmp/profgen/causal/icc_check.py` - reads the frozen 2026-11-16 rows (refusing the file if its
  sha256 moved), keeps each (rep, conns) cell's highest attempt, and prints the ANOVA-based ICC and
  design effect at m = 2, 4, 12, the lag-1 correlation and the half-splits. Reproduces 0.5's table;
  it measures a reference block, not this phase. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1148`

* `C:/tmp/profgen/causal/n_rule.py` - the t quantiles (bisection on the incomplete beta), the
  cluster rule of 6.2 and its thresholds: `CLEAN_UNITS` 36 -> (K 18, m 2) and 48 -> (24, 2),
  `INTERNAL_UNITS` 12 -> (6, 2) and 24 -> (12, 2), `RHO_MAX` 0.30, the 120 us cap and the 10%
  tie-break. Dependency-free and reproducible from the file alone. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1152`

* `C:/tmp/profgen/causal/n_select.py` - reads the P4 screen sheet (columns
  `probe,condition,quantity,sd_us,df`; sds and df only, no means), prints `X`, `X_Q`, `f`, the
  per-cell descriptive bar, and the choice. Exit codes: 0 = a choice was printed, 3 = halt, 2 =
  malformed or incomplete sheet, 4 = a screen df below 7 (precision). Internal rows are required.
  A `--selftest` mode asserts 9 labelled cases (6 clean, 3 internal) and exits 5 on any mismatch;
  it claims nothing about this phase. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1156`

### 13. What the owner is being asked to review (not approve a run) - `C:/tmp/profgen/causal/design_causal_364_v3.md:1168`

The six points of the first review, each answered in place: - `C:/tmp/profgen/causal/design_causal_364_v3.md:1170`

1. **The 14.4 us subtraction** - withdrawn as a bound and restated as an indication with three
   caveats; the quantity is replaced by a measured per-request `outside` (1.2, 10.2). Nothing in
   the phase depends on the subtraction. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1172`

2. **The gate table** - R0-R15 with method, pass and fail for each, plus G8 in the same form
   (5.1, 5.2). Every failing verdict is named, and the halt rule is 5.3. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1175`

3. **The n rule** - computed from the measured contrast variance (`X = sqrt(sd_J^2 + sd_0^2)`),
   not from an assumed equal scatter: P4 screens both conditions in the eight conditions the
   contrasts run in, and `n_select.py` applies the pre-registered thresholds (6.2). The raw
   crossing values are 256.9 / 304.1 us on `X`; with the 10% tie-break the switch points are
   231.2 / 273.7 us at f = 1.12 / 1.47 on the frozen c64 baseline - and the internal table is
   conditioned on the bar the same screen produced. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1177`

4. **The excluded rows** - 315 itemised by source with a mechanical positional rule, and the cost
   arithmetic written out; the excluded rows are executed and priced, and only retries are
   unbudgeted (8.2, 12.1). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1183`

5. **#365** - outside this phase, and explicitly not a verdict on it or a closure: it stays an open
   owner A/B (0.3, 7.4). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1186`

6. **The paired-variance question** - the pilot's `sd(d)` is already the paired-difference sd
   (covariance inside the measurement); `sqrt(2)` survives only as the equal-scatter identity of
   the cross-condition variance, and the equal-scatter assumption itself is replaced by P4's two
   measured sds (6.1, 6.2). A planning error cannot produce a false claim, because every verdict's
   bar is realized from the block's own paired rows (9.1, 9.2). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1188`

The second review's findings, each answered in place: - `C:/tmp/profgen/causal/design_causal_364_v3.md:1194`

7. **The analysis unit** - 36 rows are 18 sub-block pairs, not 36 observations: K = 18 clean and
   K = 6 internal, `c = 0.8062` at `RHO_MAX = 0.30`, and the layout is doubled to 36 sub-blocks per
   session because v2's 9 units put the reference bar above the cap (0.5, 6.2, 8.2, 9.1). The
   measured ICC table is 0.5's; the planning bound and its limit are 11.4. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1196`

8. **The seven smaller defects** - itemised with their fixes in 0.5 and applied in 6.1, 6.2, 8.2,
   12.1 and `n_select.py`'s exit codes (12.2). - `C:/tmp/profgen/causal/design_causal_364_v3.md:1200`

9. **What was refused, and why** - the reviewer's RSE figures for `X` (the delta method gives
   18.9-26.7%, not 13.4-15.8%), an ICC inflation of a naive bar (the bar is realized, so an
   inflation would be a second guess), and a halt at v2's cost (+51 min restores the reference bar,
   and the owner decides what is affordable). 0.5. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1202`

This revision is submitted for **review only**, and the review asked for is an independent one of
this point and of the whole design, as the first review was. - `C:/tmp/profgen/causal/design_causal_364_v3.md:1207`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Causal phase #364 - pre-registration v3 (DRAFT for owner review, NOT frozen) | 1 | 17 |
| 0. What changed, why, and what the owner ruled | 25 | 0 |
| 0.1 The three owner rulings, applied | 27 | 7 |
| 0.2 The twelve confirmed blockers, and where each is answered | 38 | 13 |
| 0.3 Why #365 is not an arm of this phase | 55 | 21 |
| 0.4 The six owner notes, mapped | 81 | 13 |
| 0.5 The second review: the analysis unit, and the seven smaller corrections | 97 | 28 |
| 1. What the completed block established, and what it left open | 171 | 5 |
| 1.1 Scope fact that narrows the arm | 194 | 8 |
| 1.2 The window against the gap: an indication, not a bound | 205 | 18 |
| 1.3 The ruler that was withdrawn | 237 | 14 |
| 1.4 What the live candidates are, stated so they can fail | 256 | 8 |
| 2. Question and identification | 269 | 8 |
| 3. The quantities | 293 | 0 |
| 3.1 One clock, three instruments, one timeline | 295 | 4 |
| 3.2 The window L, closed after the tail | 339 | 17 |
| 3.3 The pre-window C_out, with wake and repoll split | 373 | 31 |
| 3.4 The post-window C_back | 413 | 3 |
| 3.5 Non-overlap: proof obligations, not assertions | 419 | 28 |
| 3.6 What is not separable, and is labelled so | 452 | 11 |
| 4. Instrumentation v2 | 468 | 2 |
| 4.1 The task wrapper and the waker proxy | 473 | 5 |
| 4.2 The window checkpoints | 481 | 5 |
| 4.3 The request guard | 489 | 5 |
| 4.4 The generator | 497 | 7 |
| 4.5 Probe-off, and the in-situ injection | 507 | 4 |
| 4.6 Dump v2 | 514 | 4 |
| 5. Ruler gates (R0-R15), and the halt rule | 523 | 3 |
| 5.1 The gates, in order | 529 | 13 |
| 5.2 G8, the in-situ injection | 553 | 2 |
| 5.3 The halt rule | 562 | 3 |
| 6. Pilot and n | 570 | 0 |
| 6.1 The pilot (before the block, ~50 min, no result claims) | 572 | 25 |
| 6.2 The n rule, completely fixed before the block | 602 | 41 |
| 6.3 What the pilot may not do | 740 | 4 |
| 6.4 The capability statement, with its arithmetic | 747 | 18 |
| 7. Interventions, each one variable | 772 | 0 |
| 7.1 Why these are the ones left | 781 | 4 |
| 7.2 J3, and the regime label | 788 | 5 |
| 7.3 J4, with the checks the review demanded | 796 | 7 |
| 7.4 J1, J2 and J5, kept as reasons not to re-add them | 806 | 8 |
| 8. Layout, pairing, and rows | 819 | 0 |
| 8.1 The 948 vs 972 conflict, resolved | 821 | 6 |
| 8.2 Sessions (base scope: 36 clean reps per condition, K = 18; 12 internal reps, K = 6) | 839 | 7 |
| 8.3 Row validity | 908 | 3 |
| 9. Estimators and families | 916 | 0 |
| 9.1 Arm-level (clean) | 918 | 3 |
| 9.2 Internal | 952 | 9 |
| 9.3 The co-movement test (the causal step) | 966 | 8 |
| 9.4 Why the bar is what it is, with numbers | 981 | 8 |
| 10. Reading each outcome | 996 | 0 |
| 10.1 Gates on the block | 998 | 8 |
| 10.2 The reading table | 1009 | 4 |
| 10.3 Invalidation | 1027 | 11 |
| 11. What this design cannot prove | 1043 | 0 |
| 11.1 No decomposition and no cause | 1045 | 5 |
| 11.2 Segments, wakes and the scheduler | 1053 | 4 |
| 11.3 Resolution | 1060 | 2 |
| 11.4 The planning bound cannot see between-sub-block scatter | 1065 | 15 |
| 12. Cost and artifacts | 1087 | 0 |
| 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row | 1089 | 5 |
| 12.2 Artifacts, hashed and frozen before row 1 | 1135 | 25 |
| 13. What the owner is being asked to review (not approve a run) | 1168 | 35 |

per-file cap: 577 quoted decision lines
omitted by cap: 129

