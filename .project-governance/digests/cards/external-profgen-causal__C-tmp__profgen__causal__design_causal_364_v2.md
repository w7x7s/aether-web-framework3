# Causal phase #364 - pre-registration v2 (DRAFT for owner review, NOT frozen)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/design_causal_364_v2.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 64.2 KiB, 1007 line(s), sha256 `8dc1e9f0c35a`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: v2, written to answer the independent review of v1. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool and binary it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v2.md:3`

## Headings

- ## 9. Estimators and families
- ### 9.1 Arm-level (clean)
- ### 9.2 Internal
- ### 9.3 The co-movement test (the causal step)
- ### 9.4 Why the bar is what it is, with numbers
- ## 10. Reading each outcome
- ### 10.1 Gates on the block
- ### 10.2 The reading table
- ### 10.3 Invalidation
- ## 11. What this design cannot prove
- ## 12. Cost and artifacts
- ### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row
- ### 12.2 Artifacts, hashed and frozen before row 1
- ## 13. What the owner is being asked to review (not approve a run)

## Key lines (verbatim)

- [decision] Status: v2, written to answer the independent review of v1. Nothing here has been built or measured. Nothing may be measured until (a) this file and every tool and binary it names are frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v2.md:3`
- [verdict] Supersedes: `design_causal_364.md` (502 lines, 31,608 bytes, sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`), which is not freezable as written. Answers: `review_causal_364.md` (429 lines, 25,499 bytes, sha256 `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80`), BLOCKED on B1-B12. - `C:/tmp/profgen/causal/design_causal_364_v2.md:8`
- [decision] Ruling 2 is a material change to an item the owner approved. It is stated here in full so the owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v2.md:26`
- [number] So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B (a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the owner orders it. If the owner wants it inside the phase as a labelled negative control, it re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v2.md:63`
- [verdict] **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v2.md:74`
- [number] **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v2.md:84`
- [number] Paired block, 36 reps, 3000 req/s x 8 s, 24,000 req/row, workers 8, port 3901, arms `aether` / `actix` / `aether_self`, shapes c8 and c64. 221 raw rows, 216 valid, 36/36 reps, identity unchanged, report `pair_noise/report_noise.txt` sha256 `5016e285...`. - `C:/tmp/profgen/causal/design_causal_364_v2.md:92`
- [number] G5 priced both event channels and excluded them as carriers of a CPU difference of the observed size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012 and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460 of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% / 8.8%. - `C:/tmp/profgen/causal/design_causal_364_v2.md:107`
- [decision] Two frozen numbers invite a subtraction, and v2 refuses to make it: - `C:/tmp/profgen/causal/design_causal_364_v2.md:126`
- [decision] **Medians do not add.** The per-request identity (3.1) says `latency_i = outside_i + L_i` for each request. It licenses `median(outside)` only from the same requests joined, never `median(latency) - median(L)`; the two blocks share no joined rows. - `C:/tmp/profgen/causal/design_causal_364_v2.md:135`

## Decision coverage (verbatim)

### Causal phase #364 - pre-registration v2 (DRAFT for owner review, NOT frozen) - `C:/tmp/profgen/causal/design_causal_364_v2.md:1`

Status: v2, written to answer the independent review of v1. Nothing here has been built or
measured. Nothing may be measured until (a) this file and every tool and binary it names are
frozen with their SHA-256 recorded, and (b) the owner gives a separate execution order. Every run
is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364_v2.md:3`

Supersedes: `design_causal_364.md` (502 lines, 31,608 bytes,
sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`), which is not
freezable as written.
Answers: `review_causal_364.md` (429 lines, 25,499 bytes,
sha256 `732f230890a5cdb16a54d7ea7120e9b2fcd1e66594791e52e4afca2e1e948f80`), BLOCKED on B1-B12. - `C:/tmp/profgen/causal/design_causal_364_v2.md:8`

### 0.1 The three owner rulings, applied - `C:/tmp/profgen/causal/design_causal_364_v2.md:18`

| # | owner ruling (session 2026-11-16) | v2 | - `C:/tmp/profgen/causal/design_causal_364_v2.md:20`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:21`

| 1 | pre-window ledger: add it | added as the client-to-parse and tail-to-client terms of a per-request ledger (section 3), not as a side note | - `C:/tmp/profgen/causal/design_causal_364_v2.md:22`

| 2 | #365 byte-writer build: include it as a measurement arm | **reversed on evidence, see 0.3** - the lever's measured region sits ~20x below this phase's bar; track #365 stays a standalone owner A/B | - `C:/tmp/profgen/causal/design_causal_364_v2.md:23`

| 3 | J1 and J2: drop them | dropped; their reasons are kept in section 7.4 so they cannot return unnoticed | - `C:/tmp/profgen/causal/design_causal_364_v2.md:24`

Ruling 2 is a material change to an item the owner approved. It is stated here in full so the
owner can overrule it at review, which is the right place for that decision, not row 1. - `C:/tmp/profgen/causal/design_causal_364_v2.md:26`

### 0.2 The twelve confirmed blockers, and where each is answered - `C:/tmp/profgen/causal/design_causal_364_v2.md:29`

| id | defect | v2 | - `C:/tmp/profgen/causal/design_causal_364_v2.md:31`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:32`

| B1 | window excludes the read wait; W_in structurally zero | the ledger includes everything outside the window (3.3, 3.4); W_in is expected zero and is a structural gate (R12) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:33`

| B2 | W charged the next request's inter-arrival | every interval is clamped to the request's own latency span (3.3); the gate's tiling cannot exceed the window | - `C:/tmp/profgen/causal/design_causal_364_v2.md:34`

| B3 | QTC unusable (~1.6 us/read, ~100k cycles/transition) | QTC removed from every reported quantity (3.6, 4.6); cycle-derived numbers from the prior round are withdrawn as durations (1.3) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:35`

| B4 | calibration label mixes two counters | one clock family (QPC) for every ledger quantity; TSC kept only inside the existing three-function line capture, reported separately (3.1, 4.2) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:36`

| B5 | K double-counted; T partly outside L; unclassified read | the window bracket closes after the tail (3.2); every transport call inside the window sits in exactly one segment; every read occurrence is classified (3.5) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:37`

| B6 | dominant term (socket write) excluded from F2 | C_out, L and C_back are all F2 targets; the write region is a named, reported segment (9.1) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:38`

| B7 | J3 at 3000 req/s on one worker is infeasible | S2 runs 1000 req/s for both J0 and J3, labelled a separate regime (7.2) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:39`

| B8 | J1/J2/J4 invalid or weak | J1/J2 dropped; J4 pinned, checked directly, with pre-registered numeric signatures (7.3) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:40`

| B9 | family and capability arithmetic wrong | families fixed to what runs (9.1); n set by a measured pilot rule, not by preference (6.2); the capability claim carries its own arithmetic (6.4) instead of v1's optimistic bar | - `C:/tmp/profgen/causal/design_causal_364_v2.md:41`

| B10 | phase-0 cannot prove the ruler | tool-level synthetic proof first (R0), then fifteen hardware gates R1-R15 (section 5), then an in-situ known-100-us injection at the measured shape (G8) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:42`

| B11 | overhead gate dimensioned against the gap | gate is 10% of L and 1.5 us/req, with the per-site cost printed (R4) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:43`

| B12 | artifact list cannot produce the tree | `instrument_causal.py`, the timestamping generator and the join tool are named, hashed artifacts (12.2); export identity and instrumentation identity split (R2) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:44`

### 0.3 Why #365 is not an arm of this phase - `C:/tmp/profgen/causal/design_causal_364_v2.md:46`

The owner approved including the byte-writer A/B. Re-derived against the real write path, the
lever cannot reach this phase's resolution: - `C:/tmp/profgen/causal/design_causal_364_v2.md:48`

1. The route already assembles the whole response in `write_buf` and issues **one** `write_all`
   plus `flush` (`app.rs:4300-4333`). The frozen io dump records slot 1 at 24,003 calls for
   24,000 requests (`c64_D_p1_r1_io.txt:4`): 1.0001 transport writes per request and 0 Pending.
   A byte-writer variant cannot reduce a call count that is already one. - `C:/tmp/profgen/causal/design_causal_364_v2.md:51`

2. The region a byte-writer could touch is the serialization into `write_buf`: the `response`
   guard self time is 5.68 us (c8) and 5.96 us (c64) of wall (`report_final.txt:28-29`). The
   contrast bar this phase works with is 85-120 us (6.2). A patch confined to that region is a null
   by construction, at the same kind of distance that made J1 a guaranteed null. - `C:/tmp/profgen/causal/design_causal_364_v2.md:55`

3. What the write *call* costs is not server serialization: the wall bracket around it is
   121.9/127.7 us/req (`report_final.txt:179-180`) and it includes inline loopback delivery and
   any preemption. No byte-writer patch changes that; only the transport would. - `C:/tmp/profgen/causal/design_causal_364_v2.md:59`

So the phase measures the write region and says so, and it does not spend 108 rows on a lever whose
measured region is ~20x under the bar (5.96 us of serialization against ~120 us). Track #365 remains a standalone owner A/B
(a direct arm-level comparison with its own bar, no causal claim, no instrumentation); it is
untouched by this phase. **Excluding it here is not a verdict on its usefulness and does not close
it**: #365 stays an open owner A/B candidate in the ledger, measured on its own terms whenever the
owner orders it. If the owner wants it inside the phase as a labelled negative control, it
re-enters at +108 recorded rows (~17 min) with a pre-registered null expectation, and the freeze
waits for that instruction. - `C:/tmp/profgen/causal/design_causal_364_v2.md:63`

### 0.4 The six owner notes, mapped - `C:/tmp/profgen/causal/design_causal_364_v2.md:72`

1. **A real independent review** - delivered; both reviewers BLOCKED; every finding re-verified
   against the frozen dumps, the probe source and the loop source. - `C:/tmp/profgen/causal/design_causal_364_v2.md:74`

2. **Wake vs Repoll** - split at task granularity with a waker proxy and five pre-registered
   hazard rules (3.3). On this shape the in-window suspension is zero; the split's work is in the
   pre-window term, where the read wait actually lives. - `C:/tmp/profgen/causal/design_causal_364_v2.md:76`

3. **948 vs 972** - both are real and measure different things; the resolved table and v2's own
   row arithmetic are in section 8.1. v2 prints recorded and usable separately, everywhere. - `C:/tmp/profgen/causal/design_causal_364_v2.md:79`

4. **Non-overlap of the components** - proved as a tiling, not asserted (3.5), and a tool-level
   gate recovers known amounts from synthetic ledgers before any hardware is touched (R0). - `C:/tmp/profgen/causal/design_causal_364_v2.md:81`

5. **Reviewer report and proposed changes before freezing** - this file. - `C:/tmp/profgen/causal/design_causal_364_v2.md:83`

6. **Prove the tools can answer before the expensive run** - R0 (no hardware), R1-R15 (ruler
   phase), G8 (known 100 us injection at the measured shape), and a halt rule at every step
   (5.3). A failed ruler stops the phase; it does not become a "directional" result. - `C:/tmp/profgen/causal/design_causal_364_v2.md:84`

### 1. What the completed block established, and what it left open - `C:/tmp/profgen/causal/design_causal_364_v2.md:90`

G5 priced both event channels and excluded them as carriers of a CPU difference of the observed
size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012
and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460
of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% /
8.8%. - `C:/tmp/profgen/causal/design_causal_364_v2.md:107`

### 1.1 Scope fact that narrows the arm - `C:/tmp/profgen/causal/design_causal_364_v2.md:113`

The comparison arm is `framework/benchmarks/comparators/aether_arm`, which calls
`AetherApp::run` without `with_scheduling` (`app.rs:2310`). The measured arm has no admission
window and no scheduler queue; this phase says nothing about the scheduler. The measured loop is
the inline HTTP/1.1 connection loop: the read `select!` at `app.rs:3337-3344`, dispatch at
`app.rs:2778` and `:2957`, response serialize at `:4309-4313`, `write_all`+`flush` at `:4331-4333`,
`split_to` at `:3122` (WebSocket, unreachable here) and `:3179` (HTTP path), buffer reset
`:3188-3192`, re-price `:3199`, latch resets `:3210-3217`, shared core at `serve.rs:287`, inline
handler poll in `serve.rs:943-977`, watch read in `serve.rs:191-210`. - `C:/tmp/profgen/causal/design_causal_364_v2.md:115`

### 1.2 The window against the gap: an indication, not a bound - `C:/tmp/profgen/causal/design_causal_364_v2.md:124`

* all-guard wall per request in the instrumented round (probe on): 166.6 us at c8 and 173.4 us
  at c64 (`report_final.txt:179-180`); - `C:/tmp/profgen/causal/design_causal_364_v2.md:128`

* the paired clean round's c64 gap: 187.8 us (bar 74.7). - `C:/tmp/profgen/causal/design_causal_364_v2.md:130`

1. **Medians do not add.** The per-request identity (3.1) says `latency_i = outside_i + L_i` for
   each request. It licenses `median(outside)` only from the same requests joined, never
   `median(latency) - median(L)`; the two blocks share no joined rows. - `C:/tmp/profgen/causal/design_causal_364_v2.md:135`

2. **Different blocks, different regime.** The instrumented round's own p50 was 345 us (c8) and
   346 us (c64) (`report_final.txt:174-176`), while the paired round's per-arm p50 ran 464-1354 us
   (`report_noise.txt` run rows). The two blocks do not describe the same latency level, so 173.4
   is not an upper bound for the window in the block that produced 187.8. - `C:/tmp/profgen/causal/design_causal_364_v2.md:138`

3. **Only one arm has a window.** `outside_A >= gap - L_A` needs `L_A`, `outside_A` and Actix's
   `L_X + outside_X` from the same rows; Actix cannot be instrumented at all, so one side of the
   comparison does not exist. - `C:/tmp/profgen/causal/design_causal_364_v2.md:142`

v2 replaces the inference with a measurement. Every instrumented request carries the exact tiling,
so `outside_i = latency_i - L_i` is computed per request from joined records (3.1); its median is
reportable; R5's known-amount injection proves the tiling recovers amounts before any block runs.
If the measured outside share is small, the indication was wrong and the report says so; if it is
large, the bound is v2's own, not a subtraction across blocks. - `C:/tmp/profgen/causal/design_causal_364_v2.md:150`

### 1.3 The ruler that was withdrawn - `C:/tmp/profgen/causal/design_causal_364_v2.md:156`

`c64_T_p1_r2_calib.txt`: `cycle_read_ns=1604.72`, `cycles_per_ns=1.9898`, `tsc_per_ns=1.9920`,
`sleep1ms=94819`, `sleep5ms=103186`, `sleep20ms=97210`, `sleep10x1ms=1040819`. One
`QueryThreadCycleTime` read costs ~1.6 us and a blocking transition is charged ~100k cycles
(~50 us) regardless of duration. The probe's `dump_lines` prints `clock=tsc tsc_per_ns=` with the
value of `cycles_per_ns()` (`probe-prof/src/lib.rs:417-425`). - `C:/tmp/profgen/causal/design_causal_364_v2.md:158`

Consequences, applied everywhere in v2: - `C:/tmp/profgen/causal/design_causal_364_v2.md:164`

* no QTC reads at all; `cpu_cyc`/`cpu_valid` are not reported as durations (they are already zero
  in the retained dumps); - `C:/tmp/profgen/causal/design_causal_364_v2.md:166`

* the io "cycles per call" (224.37 / 225.01 us in `report_final.txt:33-35`) and every `self-cpu`
  column are **withdrawn as durations** - they are not time on this platform. `report_final.txt`
  already shows `self-cpu` negative on two of three line functions, which is the same artefact; - `C:/tmp/profgen/causal/design_causal_364_v2.md:168`

* the wall columns stand and are the only numbers this phase consumes from the prior round; - `C:/tmp/profgen/causal/design_causal_364_v2.md:171`

* the claim "the socket write is 121.9/127.7 us" is a wall statement and includes any preemption
  and any inline loopback delivery. It is not execution, and v2 never calls it execution. - `C:/tmp/profgen/causal/design_causal_364_v2.md:172`

### 1.4 What the live candidates are, stated so they can fail - `C:/tmp/profgen/causal/design_causal_364_v2.md:175`

* execution inside the window whose total CPU difference this box cannot resolve (CPU/req NOT
  RESOLVED, bar 35.7 us is a resolution limit, never an upper bound); - `C:/tmp/profgen/causal/design_causal_364_v2.md:177`

* off-CPU time around the window - before the read that delivers the request, after the flush -
  which no event count prices and which the window by construction excludes; - `C:/tmp/profgen/causal/design_causal_364_v2.md:179`

* wall stretching inside the window by preemption, inseparable from execution with this ruler
  (1.3), so every segment is a wall interval and is labelled as such; - `C:/tmp/profgen/causal/design_causal_364_v2.md:181`

* rescheduling as *dwell*: run-queue time between the waker and the next poll. Measurable only at
  task granularity, and only where a Pending exists - which is the pre-window read, not the window. - `C:/tmp/profgen/causal/design_causal_364_v2.md:183`

### 2. Question and identification - `C:/tmp/profgen/causal/design_causal_364_v2.md:188`

1. For Aether, a per-request tiling of `t_end - t_begun` into disjoint wall intervals (3.1-3.5),
   that closes exactly and whose components are individually measured by different instruments. - `C:/tmp/profgen/causal/design_causal_364_v2.md:200`

2. For the pair, the change in the gap under a one-variable intervention, with a paired null (9.1). - `C:/tmp/profgen/causal/design_causal_364_v2.md:202`

3. The co-movement of (1) and (2): whether the gap's response is consistent with exactly one named
   ledger term at a pre-registered threshold, and separated from the others (9.3). - `C:/tmp/profgen/causal/design_causal_364_v2.md:203`

The inference is intervention consistency, not proof of causation. Its strength comes from
repeating it over manipulations that act on different terms. Its weakness is that a term can move
for a reason unrelated to the gap; the reading table (10.2) makes that outcome readable. - `C:/tmp/profgen/causal/design_causal_364_v2.md:206`

### 3.1 One clock, three instruments, one timeline - `C:/tmp/profgen/causal/design_causal_364_v2.md:214`

The join key is `(peer_port, ordinal)`: the server records the connection's peer port and a
per-connection request counter; the generator records the same port (its local port) and the same
ordinal. One in-flight per connection makes the ordinal unambiguous. A row is valid only with
24,000 matched pairs, 0 unmatched, 0 duplicate keys. - `C:/tmp/profgen/causal/design_causal_364_v2.md:253`

### 3.2 The window L, closed after the tail - `C:/tmp/profgen/causal/design_causal_364_v2.md:258`

`t_parse` is the first head-parse attempt for the request (fresh read or pipelined bytes).
`t_tail` is the return of the flush for that request's response, i.e. after `flush()` at
`app.rs:4333` and **before** `split_to` (`:3179`), the buffer reset (`:3188-3192`), the re-price
(`:3199`) and the latch resets (`:3210-3217`). Those run outside every L, in the next request's
pre-window (3.3), which is where they belong; v1 put them partly outside the window while counting
them in T. - `C:/tmp/profgen/causal/design_causal_364_v2.md:260`

Segments, all wall QPC intervals between checkpoints inside one task poll: - `C:/tmp/profgen/causal/design_causal_364_v2.md:267`

    L = S_parse + S_route + S_handler + S_serialize + S_write + S_flush + S_tail + W_in - `C:/tmp/profgen/causal/design_causal_364_v2.md:269`

| term | from -> to (code) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:271`

|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:272`

| S_parse | parse start -> parse end (`app.rs` loop head parse) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:273`

| S_route | parse end -> dispatch entry (`serve.rs:875`) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:274`

| S_handler | dispatch entry -> handler returned Ready (`serve.rs:943-977`) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:275`

| S_serialize | handler return -> head+body written into `write_buf` (`app.rs:4300-4313`) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:276`

| S_write | serialization done -> `write_all` returns (`app.rs:4332`) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:277`

| S_flush | `write_all` return -> `flush` returns (`app.rs:4333`) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:278`

| S_tail | `flush` return -> the loop's close point for this request (`app.rs:4334-4343`: the timeout wrapper's return and the close decision) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:279`

| W_in | any task-level suspension inside [t_parse, t_tail] (0 on this shape; R12) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:280`

Rules: - `C:/tmp/profgen/causal/design_causal_364_v2.md:282`

* the token moves forward or not at all; a checkpoint out of order aborts the record (counter); - `C:/tmp/profgen/causal/design_causal_364_v2.md:284`

* exactly one open token per connection task at any instant; nesting is a record abort; - `C:/tmp/profgen/causal/design_causal_364_v2.md:285`

* every transport call in the window belongs to exactly one segment: the watch read
  (`serve.rs:191-210`) inside S_handler because it is polled there; `write_all`/`flush` split
  S_write/S_flush; no call is charged twice; - `C:/tmp/profgen/causal/design_causal_364_v2.md:286`

* a head that spans more than one read is handled by 3.3: only the delivering read is inside L's
  pre-window, and each read occurrence is counted per request (`reads_in_window`). - `C:/tmp/profgen/causal/design_causal_364_v2.md:289`

### 3.3 The pre-window C_out, with wake and repoll split - `C:/tmp/profgen/causal/design_causal_364_v2.md:292`

The connection task sleeps on `select!` over shutdown and `timeout(read)`
(`app.rs:3337-3344`). Every suspension of the task is therefore visible at the task level: the
task wrapper installs a waker proxy whose `wake` records `t_w` and forwards to the cloned runtime
waker; the wrapper records `t_p` when the inner future returns Pending and `t_e` at each poll
entry. The split is only well defined at this granularity - one waker is shared by all arms of the
`select!` - and v2 never attributes a wake to a future. - `C:/tmp/profgen/causal/design_causal_364_v2.md:294`

Decomposition of C_out with an exact clamp, for every Pending->poll cycle j in
[t_send_done, t_parse]: - `C:/tmp/profgen/causal/design_causal_364_v2.md:301`

    a_j = max(t_send_done, t_p_j)             (t_p_j is at or after the previous window close)
    W_wake_j   = max(0, t_w_j - a_j)          waker invocation minus the sleep start
    W_repoll_j = max(0, t_e_j - max(t_w_j, a_j))   poll entry minus the wake
    K_pre      = wall inside the delivering poll_read, from `io_sample`
    S_pre_tail = t_parse - max(read return, previous window close)   loop work before the parse - `C:/tmp/profgen/causal/design_causal_364_v2.md:304`

    C_out = sum_j (W_wake_j + W_repoll_j) + K_pre + S_pre_tail      (closure <= 100 ns) - `C:/tmp/profgen/causal/design_causal_364_v2.md:310`

This is where the owner's second note lands: `W_wake` is "wake latency" and `W_repoll` is "run
queue delay", each a wall interval, each labelled, neither called kernel time. Rules, each with a
counter: - `C:/tmp/profgen/causal/design_causal_364_v2.md:312`

* wake during poll (`t_w < t_p`): `W_wake = 0`, `W_repoll = t_e - t_p`, increment
  `wake_before_pending`; the stored wake timestamp is replaced by CAS; - `C:/tmp/profgen/causal/design_causal_364_v2.md:316`

* later wakes after the first in a cycle: increment `extra_wakes`, never move `t_w`; - `C:/tmp/profgen/causal/design_causal_364_v2.md:318`

* poll entered with no wake observed: charge the interval to `W_wake`, increment
  `repoll_without_wake`; do not estimate a run-queue part; - `C:/tmp/profgen/causal/design_causal_364_v2.md:319`

* cancellation: the proxy's state is Arc-held and forwards to a cloned runtime waker after drop;
  increment `cancelled_pending`; charge nothing; - `C:/tmp/profgen/causal/design_causal_364_v2.md:321`

* timer wakes are labelled separately from readiness wakes (`wake_kind`), assigned where the
  future is registered, never inferred from timing; - `C:/tmp/profgen/causal/design_causal_364_v2.md:323`

* pipelined bytes already in the buffer: `t_parse` precedes any read, so `C_out` reduces to
  `S_pre_tail` and the cycle list is empty; `pipelined_requests` counts them. - `C:/tmp/profgen/causal/design_causal_364_v2.md:325`

The expected shape at this load: one cycle per request, `W_wake` carrying wire+IOCP+reactor latency,
`W_repoll` carrying the wait for a worker, `K_pre` the read, `S_pre_tail` the loop work. R12
requires the cycle count's mean <= 1.05 and prints its maximum. - `C:/tmp/profgen/causal/design_causal_364_v2.md:328`

### 3.4 The post-window C_back - `C:/tmp/profgen/causal/design_causal_364_v2.md:332`

`t_tail` to the client's `t_recv`: the write's completion on the wire, the client's IOCP delivery,
its wake and its read. It is a client-and-kernel interval, reported beside L, never inside it. It
is a named F2 target because it can carry a gap: nothing in Aether's window bounds it. - `C:/tmp/profgen/causal/design_causal_364_v2.md:334`

### 3.5 Non-overlap: proof obligations, not assertions - `C:/tmp/profgen/causal/design_causal_364_v2.md:338`

The ledger is a half-open tiling of [t_begun, t_end]: - `C:/tmp/profgen/causal/design_causal_364_v2.md:340`

1. **Adjacency** - five intervals, each ending where the next starts (3.1). No interval is a
   difference of enclosing scopes, so no interval can contain another. - `C:/tmp/profgen/causal/design_causal_364_v2.md:342`

2. **Window segments** - one monotone token per task, one open token at a time, every checkpoint
   inside [t_parse, t_tail]; out-of-order or nested checkpoints abort the record (counters in
   R12). The sum over segments plus `W_in` equals L by construction, and L is independently
   bracketed outside the segment stack (a QPC read taken by the wrapper at open and close). - `C:/tmp/profgen/causal/design_causal_364_v2.md:344`

3. **Suspension** - a Pending can occur only between polls, so it is either inside `W_in` (if the
   window is open) or inside a pre-window cycle. A Pending inside the window on this shape is a
   structural failure of the assumption, and R12 fails the row if it occurs without an open token
   (v1's "suspected unrecorded suspension" is replaced by this structural rule plus 1.2's closure). - `C:/tmp/profgen/causal/design_causal_364_v2.md:348`

4. **Transport calls** - each `poll_read`/`poll_write` call is bracketed once and lands in exactly
   one segment (3.2); the io sampler's call count must equal the segment-implied count
   (`reads_in_window`, `writes_in_window`), or the row is aborted. - `C:/tmp/profgen/causal/design_causal_364_v2.md:352`

5. **Pipelining** - bytes already buffered make `t_parse` earlier than any read; the cycle list is
   empty and `pipelined_requests` counts the case. Pipelined bytes never create an unmatched
   wake because no wake is expected for them. - `C:/tmp/profgen/causal/design_causal_364_v2.md:355`

6. **Exit paths** - every path closes the window at a named point and writes the record:
   normal keep-alive, client gone during the write (`Answered::Close`), write timeout, 100-continue
   interim, WebSocket handshake (not this route), and the `ClientGone` watch. The measured route
   must show 0 non-normal exits per row (R12). - `C:/tmp/profgen/causal/design_causal_364_v2.md:358`

7. **The eps-free window** - there is no residual inside L: L is the independent bracket and the
   segments are its checkpoints. The old `eps = L - sum` was zero by construction (B5's fifth
   counterexample); it is replaced by the cross-instrument closure of 3.1 and by the structural
   gates. - `C:/tmp/profgen/causal/design_causal_364_v2.md:362`

The tool-level proof (R0) feeds synthetic per-request records with known components, including
deliberately impossible ones (negative interval, duplicate key, missing ordinal, out-of-order
checkpoint), and requires exact recovery and exact rejection. - `C:/tmp/profgen/causal/design_causal_364_v2.md:367`

### 3.6 What is not separable, and is labelled so - `C:/tmp/profgen/causal/design_causal_364_v2.md:371`

* **Preemption from execution** - no QTC, so a wall segment includes any preemption inside it. All
  S_* are wall intervals; the report never calls them CPU. A preempted segment and a slow segment
  are the same measurement. This is a declared limitation of the ruler, not a hidden assumption. - `C:/tmp/profgen/causal/design_causal_364_v2.md:373`

* **Wire from IOCP from reactor wake** - `W_wake` contains all three; the report says so. - `C:/tmp/profgen/causal/design_causal_364_v2.md:376`

* **Kernel wait vs run-queue inside `W_repoll`** - the interval is from the waker to the poll; it
  is neither "kernel" nor "CPU". - `C:/tmp/profgen/causal/design_causal_364_v2.md:377`

* **Inline loopback delivery** - a send on loopback can deliver to the peer inside the sending
  thread; the write bracket may therefore contain client-side work. It is charged to S_write and
  the report says the boundary is not observable. - `C:/tmp/profgen/causal/design_causal_364_v2.md:379`

* **The client's own cost** - `W_cli_write` and `C_cli_read` are outside the server's control and
  are reported separately; they are not attributed to either framework. - `C:/tmp/profgen/causal/design_causal_364_v2.md:382`

### 4. Instrumentation v2 - `C:/tmp/profgen/causal/design_causal_364_v2.md:387`

All of it in `C:/tmp/aether-causal/`, exported from the same commit as the clean arms. No product
file is edited, no prior-round artifact is touched. - `C:/tmp/profgen/causal/design_causal_364_v2.md:389`

### 4.1 The task wrapper and the waker proxy - `C:/tmp/profgen/causal/design_causal_364_v2.md:392`

`ProbedConn::new(inner)` wraps the connection future at its spawn site in the exported tree. On
poll it passes a `Waker` built from an Arc-held `WakeState` (forwarding to the runtime waker) into
`inner`. It records `t_p` on Pending, `t_w` on the first wake of a cycle and `t_e` on entry, with
the five rules of 3.3 and their counters. A connection migration carries the Arc, so the timestamps
are not thread-local (the frozen probe's scope stack is thread-local; this one is not). - `C:/tmp/profgen/causal/design_causal_364_v2.md:394`

### 4.2 The window checkpoints - `C:/tmp/profgen/causal/design_causal_364_v2.md:400`

Nine checkpoints per request at most, QPC: parse start/end, dispatch entry, handler return,
serialization end, write return, flush return, window close, plus the pre-window read return. With
the wrapper's three, the ledger reads 12 clocks per request; the budget is 1.5 us/req total (R4).
The existing line capture is unchanged in method (TSC, three functions) and is not part of the
ledger. - `C:/tmp/profgen/causal/design_causal_364_v2.md:402`

### 4.3 The request guard - `C:/tmp/profgen/causal/design_causal_364_v2.md:408`

`req_begin()` opens at `t_parse`, carries the peer port, the per-connection ordinal, the pointer to
the pre-window cycle list, and closes at the window close. It emits one record per request:
ordinal, port, t_parse, the eight segment endpoints, `W_in`, `reads_in_window`, `writes_in_window`,
`exit_kind`, `handler_polls`. The wrapper emits one record per request: the cycle list with
`(t_p, t_w, t_e, wake_kind, extra_wakes)`, the abort counters and the desync counter. - `C:/tmp/profgen/causal/design_causal_364_v2.md:410`

### 4.4 The generator - `C:/tmp/profgen/causal/design_causal_364_v2.md:416`

`loadgen_ts.rs` is a new file, not the frozen generator. It keeps the frozen pacing exactly
(schedule-based `sleep_until`, one in-flight per connection, the same request bytes, the same
`begun`/`end` points, `openloop_loadgen.rs:402-467, 594-616`) and adds three QPC stamps per request
(`t_begun`, `t_send_done`, `t_recv`) plus the local port and ordinal, into a preallocated buffer
dumped after the run. Its equivalence gate (R15) is: 1,000 captured requests byte-identical to the
frozen generator's, achieved rate within 2%, and on J0 its p50 within the pilot bar of the frozen
generator's p50 measured in the same pilot. - `C:/tmp/profgen/causal/design_causal_364_v2.md:418`

### 4.5 Probe-off, and the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v2.md:426`

The same binary carries `probe-off` (every counter behind one atomic load) and the normal mode, so
the overhead is priced by paired rows (R4). The in-situ injection build is a *separate* exported
tree with an env-gated QPC-calibrated 100 us spin inside the handler; it is hashed, and it is never
a measurement binary (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v2.md:428`

### 4.6 Dump v2 - `C:/tmp/profgen/causal/design_causal_364_v2.md:433`

Per row: the calibration (QPF, first/last QPC, the two processes' start ticks), the per-request
server records, the client records (or their joined form), and the header fields: build hash, mode,
workers, rate, duration, exit counts, join counts. No `clock=` label that can lie: the dump prints
`qpc_freq=` for wall and `tsc_per_ns=` only for the line capture, in separate sections. - `C:/tmp/profgen/causal/design_causal_364_v2.md:435`

### 5. Ruler gates (R0-R15), and the halt rule - `C:/tmp/profgen/causal/design_causal_364_v2.md:442`

Each is pass/fail on this box, before row 1. A failed gate stays failed; two failed design
iterations stop the phase with a written verdict that the platform cannot answer this question with
this ruler. That verdict is a result, not a failure to be repaired by measuring. - `C:/tmp/profgen/causal/design_causal_364_v2.md:444`

### 5.1 The gates, in order - `C:/tmp/profgen/causal/design_causal_364_v2.md:448`

Every gate names the defect it can catch, the method, and both verdicts. A gate with no fail
criterion is not a gate and is not in this table. - `C:/tmp/profgen/causal/design_causal_364_v2.md:450`

| gate | what it tests | method | pass | fail | - `C:/tmp/profgen/causal/design_causal_364_v2.md:453`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:454`

| R0 | the tools themselves: tiling arithmetic, join, verdicts | synthetic ledgers with known components (client write 3 us, W_wake 2, W_repoll 4, K_pre 7, S_parse 6, S_handler 50, S_serialize 5, S_write 80, S_flush 0.5, S_tail 12, C_back 9, C_cli_read 2) plus one planted ledger per outcome of 10.2 | recovery <= 1 ns; every verdict, null gate and INVALID path reproduced; negative intervals, duplicate/missing keys and non-monotone checkpoints rejected; hashes unchanged | any miss -> tools rewritten and re-hashed; a second R0 failure stops the phase | - `C:/tmp/profgen/causal/design_causal_364_v2.md:455`

| R1 | wire identity of the instrumented build | probe-off and probe-on, 24,000 requests each; 1,000 captured requests | 24,000 completed, 0 failed, 0 mismatch, exit 0, same 20-byte body; captured requests byte-identical to the frozen generator's | any row short, any mismatch, any body difference | - `C:/tmp/profgen/causal/design_causal_364_v2.md:456`

| R2 | export identity vs instrumentation identity | compare export tree to the clean commit; hash the patch series, probe crate, generators, tools, binaries | export commit and diff equal the clean arms'; every hash recorded in the manifest | any diff, any unhashed artifact | - `C:/tmp/profgen/causal/design_causal_364_v2.md:457`

| R3 | one clock domain across two processes | echo probe: client sends its QPC, server timestamps receipt and replies with both, 1,000 times | same QPF in both; `0 < t_server - t_send < 1 ms` and `0 < t_reply - t_server < 1 ms` for 100%; inferred one-way mean offset <= 1 us | any bound exceeded | - `C:/tmp/profgen/causal/design_causal_364_v2.md:458`

| R4 | the ledger's own cost | QPC read loop; paired probe-off/probe-on rows | per-checkpoint cost printed; total ledger <= 1.5 us/req; probe-on L inflation <= 10% of L | either budget exceeded (internal shares become directional-only, stated; the gate still fails) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:459`

| R5 | partition recovery with known amounts | injection build adds known amounts simultaneously to client write, each C_out component, two window segments and C_back | each term recovered within +/-(2% + 200 ns); per-request tiling closes within 100 ns | any term outside tolerance | - `C:/tmp/profgen/causal/design_causal_364_v2.md:460`

| R6 | known execution is priced where it is spent | 200 us spin inside S_handler | S_handler within 5%; no other term moves beyond its measured noise | S_handler off by >5% or another term moves | - `C:/tmp/profgen/causal/design_causal_364_v2.md:461`

| R7 | known zero and known suspension | always-Ready inner future; synthetic 300 us suspension inside the window | `W_in = 0` exactly; 300 us reported within 5% | any non-zero zero-case, or >5% error | - `C:/tmp/profgen/causal/design_causal_364_v2.md:462`

| R8 | wake/repoll split | inner future woken after a known 200 us, then blocked behind a pinned busy thread for a known 2 ms | both halves within 5% | either half outside 5% | - `C:/tmp/profgen/causal/design_causal_364_v2.md:463`

| R9 | the five wake hazards | double wake; coop self-wake before Pending; cancellation with a held clone | one charge per Pending; counters exact; no charge for a cancelled pending | any double charge or missed counter | - `C:/tmp/profgen/causal/design_causal_364_v2.md:464`

| R10 | migration | a task that yields across workers | components still sum to L; desync counter unchanged | non-closure or desync movement | - `C:/tmp/profgen/causal/design_causal_364_v2.md:465`

| R11 | cross-core clock skew | two pinned threads, 10^6 paired QPC reads | skew < 1/10 of the smallest reported wake interval | skew above that bound | - `C:/tmp/profgen/causal/design_causal_364_v2.md:466`

| R12 | per-row structure | the counters of 4.3 | desync = 0; unmatched Pending = 0; Pending-in-window = 0; handler polls = 1; reads/writes equal the io sampler's counts; non-normal exits = 0; pipelined requests = 0; join = completed with 0 unmatched and 0 duplicates; cycle mean <= 1.05; all intervals >= 0; client p50 equals its own `t_begun..t_end` p50 within 1 us | any counter nonzero -> row aborted; a cell with an aborted row is INVALID | - `C:/tmp/profgen/causal/design_causal_364_v2.md:467`

| R13 | probe-off is exact, and poll order is unchanged | every new counter under probe-off; deterministic trace of 1 request, 2 keep-alive, 1 pipelined pair | all new counters exactly zero; the trace matches step by step | any nonzero counter or any order difference | - `C:/tmp/profgen/causal/design_causal_364_v2.md:468`

| R14 | instrumented tree reproduces the clean block | probe-off instrumented J0 vs clean J0; both arms' d | p50 within the pilot bar; d within the pilot bar; probe-on inflation reported, not corrected | either outside the pilot bar | - `C:/tmp/profgen/causal/design_causal_364_v2.md:469`

| R15 | the pilot itself, screen included | P1 null contrast at the real pairing spacing, P2 internal scatter, P3 generator equivalence, P4 the eight-condition variance screen | P3: 1,000 captured requests byte-identical, rate within 2%, p50 within the pilot bar; P1/P2/P4 produce the sd values 6.2 consumes; every P4 condition yields 8 usable reps clean per R12 and prints its sd and df | any P3 clause missed, a pilot cell failing its null gate, a P4 condition short of 8 usable reps, or a screen sd not reproducible from its own dump | - `C:/tmp/profgen/causal/design_causal_364_v2.md:470`

### 5.2 G8, the in-situ injection - `C:/tmp/profgen/causal/design_causal_364_v2.md:472`

The hardware gates prove the ruler on synthetic futures and on injected segments. G8 proves it on
the measured shape itself, which is the only test that licenses any internal number. - `C:/tmp/profgen/causal/design_causal_364_v2.md:474`

### 5.3 The halt rule - `C:/tmp/profgen/causal/design_causal_364_v2.md:481`

R0 fails -> tools are rewritten and re-hashed; R0 fails twice -> stop.
Any of R1-R15 fails -> the phase stops with a written ruler verdict; no block, no partial claims.
G8 fails -> the phase stops after the injection session; the arm-level contrasts are not measured. - `C:/tmp/profgen/causal/design_causal_364_v2.md:483`

### 6.1 The pilot (before the block, ~35 min, no result claims) - `C:/tmp/profgen/causal/design_causal_364_v2.md:491`

* P1 - null contrast: 10 reps of the J0@c64 clean cell (30 rows) in S1's exact structure and
  rotation. Gives `sd(d)`, `sd(n)` at the baseline. - `C:/tmp/profgen/causal/design_causal_364_v2.md:493`

* P2 - internal scatter: 8 rows of the instrumented J0@c64 (probe on) and 6 probe-off/probe-on
  pairs. Gives `sd(C_out)`, `sd(L)`, `sd(C_back)` at the baseline and the probe overhead. - `C:/tmp/profgen/causal/design_causal_364_v2.md:495`

* P3 - generator equivalence: 4 rows with the frozen generator and 4 with `loadgen_ts`, plus the
  1,000-request capture. - `C:/tmp/profgen/causal/design_causal_364_v2.md:497`

* P4 - variance screen, and the answer to the paired-variance question: 9 reps (8 usable, the
  first after a restart or pressure start excluded) in each of the eight conditions the contrasts
  actually run in - clean J0@1000, J3@1000, clean J0@3000 pinned, J4@3000 pinned, and the same
  four instrumented (probe on). 144 recorded / 128 usable rows, ~24 min. Its only permitted output
  is the eight per-condition sds; it computes no mean, no contrast and no verdict, and none of its
  rows is in a family (6.3). - `C:/tmp/profgen/causal/design_causal_364_v2.md:499`

Why a screen and not a projection: the contrast's planning variance is `X = sqrt(sd_J^2 + sd_0^2)`
(6.2), and P1/P2 see only J0. Without P4 the term `sd_J` would have to be assumed equal to `sd_0`,
which is exactly the assumption the review refused. P4 measures both terms in the conditions the
block uses - including S2's 1000 req/s regime and S3's pinned workers, which are not S1's
condition. - `C:/tmp/profgen/causal/design_causal_364_v2.md:506`

### 6.2 The n rule, completely fixed before the block - `C:/tmp/profgen/causal/design_causal_364_v2.md:512`

Two families, two rules. Both are computed from P4's measured sds and the pre-registered thresholds
below; neither can be changed after a contrast is seen. `n_rule.py` (12.2) computes the thresholds,
`n_select.py` (12.2) applies them to the screen's dump and prints the choice. Nothing is chosen by
hand. - `C:/tmp/profgen/causal/design_causal_364_v2.md:514`

**What the pilot measures, and what it does not.** `d_r = A_r - X_r` is computed per rep, so
`sd(d)` **is** the paired-difference sd: `Var(d) = Var(A) + Var(X) - 2 Cov(A, X)` is exactly the
quantity measured, with its covariance term inside it. Aether and Actix are never treated as
independent measurements, and no `sqrt(2)` is applied to that pair. What P1 and P2 cannot give from
J0 rows is the scatter of the *contrast* `g_r = d_r(J) - d_r(0)`; that is what P4 measures. - `C:/tmp/profgen/causal/design_causal_364_v2.md:519`

**The planning variance.** The two conditions are measured in separate sessions with no shared
rows, so their sampling covariance is zero by construction; position pairing only enters the means,
and a positive drift correlation shrinks the realized sd rather than inflating it: - `C:/tmp/profgen/causal/design_causal_364_v2.md:525`

    Var(g) = Var(d_J) + Var(d_0) - 2 Cov = Var(d_J) + Var(d_0)
    X = sqrt(sd_J^2 + sd_0^2)        (for d; the same for the null arm, h = n_J - n_0) - `C:/tmp/profgen/causal/design_causal_364_v2.md:529`

`sqrt(2)` is therefore not an assumption: it is the special case `sd_J = sd_0`, where
`X = sqrt(2) * sd_0`. The tables below keep that case because the frozen round is the reference. - `C:/tmp/profgen/causal/design_causal_364_v2.md:532`

**Quantiles used** (two-sided t, computed by `n_rule.py`, no scipy on this box): - `C:/tmp/profgen/causal/design_causal_364_v2.md:535`

| family | K | a' | t at n = 36 / 48 | t at n = 15 / 30 | - `C:/tmp/profgen/causal/design_causal_364_v2.md:537`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:538`

| F1 p50 contrasts | 2 | 0.025 | 2.342 (df 35) / 2.316 (df 47) | - | - `C:/tmp/profgen/causal/design_causal_364_v2.md:539`

| F2 internal | 6 | 0.00833 | - | 3.069 (df 14) / 2.832 (df 29) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:540`

**Clean n.** The contrast bar is the quantity F1's verdict uses, so the rule is on it: - `C:/tmp/profgen/causal/design_causal_364_v2.md:542`

    bar_g(n) = t(1-a'/2, n-1) * X / sqrt(n) <= 120 us
    X = max over J in {J3, J4} and over {d, h} of sqrt(sd_J^2 + sd_0^2) - `C:/tmp/profgen/causal/design_causal_364_v2.md:544`

120 us is 0.64 x the frozen c64 gap (187.8) - the pre-registered effect class, fixed before any
data from this phase. The `f` column is the factor by which the intervention's rep scatter exceeds
its J0 partner's (`sd_J = f * sd_0`); at c64 `sd_0 = 154`: - `C:/tmp/profgen/causal/design_causal_364_v2.md:547`

| screen X (us) | f at c64 | bar_g(36) | bar_g(48) | raw rule | with the 10% tie-break | - `C:/tmp/profgen/causal/design_causal_364_v2.md:551`

|---|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:552`

| 166.3 | - (c8 reference, equal scatter) | 64.9 | 55.6 | c8 descriptive | same | - `C:/tmp/profgen/causal/design_causal_364_v2.md:553`

| 217.8 | 1.00 | 85.0 | 72.8 | n = 36 | n = 36 | - `C:/tmp/profgen/causal/design_causal_364_v2.md:554`

| 246.5 | 1.25 | 96.2 | 82.4 | n = 36 | n = 36 | - `C:/tmp/profgen/causal/design_causal_364_v2.md:555`

| 277.6 | 1.50 | 108.4 | 92.8 | n = 36 | **n = 48** (inside the margin) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:556`

| 307.4 | 1.73 | 120.0 | 102.7 | **n = 36 boundary** | **n = 48** | - `C:/tmp/profgen/causal/design_causal_364_v2.md:557`

| 344.4 | 2.00 | 134.4 | 115.1 | n = 48 | **halt** (inside the margin) | - `C:/tmp/profgen/causal/design_causal_364_v2.md:558`

| 359.1 | 2.11 | 140.1 | 120.0 | **n = 48 boundary** | **halt** | - `C:/tmp/profgen/causal/design_causal_364_v2.md:559`

| above 359.1 | above 2.11 | >140 | >120 | **halt** | **halt** | - `C:/tmp/profgen/causal/design_causal_364_v2.md:560`

Raw rule: n = 36 if `X <= 307.4 us`; n = 48 if `X <= 359.1 us`; otherwise the phase halts. The
tie-break (below) is part of the rule, not a gloss on it: a measured `X` within 10% of a boundary
takes the worse side, so the effective selection points are - `C:/tmp/profgen/causal/design_causal_364_v2.md:562`

    n = 36 for X <= 276.7 us;   n = 48 for X <= 323.1 us;   halt above 323.1 us - `C:/tmp/profgen/causal/design_causal_364_v2.md:566`

Read as a tolerance: at c64 the intervention's rep scatter may be up to **1.49x** the baseline
(n = 36) or **1.84x** (n = 48) before the phase is futile. Those bounds are measured by P4, not
assumed; without the tie-break the same arithmetic would read 1.73x and 2.11x, but 10% is less
than the screen's own 19% relative standard error on `X`, so a borderline estimate must not be
allowed to pick the optimistic side. - `C:/tmp/profgen/causal/design_causal_364_v2.md:568`

The cell bar `t * sd_pilot / sqrt(n)` (single condition, no contrast) is also printed per cell; it
is reported, not used for this rule. Structures: 9 or 12 sub-blocks per setting of 5 reps
(4 usable each). - `C:/tmp/profgen/causal/design_causal_364_v2.md:574`

**Internal n.** The requirement ties F2's resolution to F1's, so a decision can fire: - `C:/tmp/profgen/causal/design_causal_364_v2.md:578`

    bar_Q(n) = t2(1-a'/2, n-1) * X_Q / sqrt(n) <= 0.75 * bar_g_plan
    X_Q = max over {C_out, L, C_back} and J of sqrt(sd_J(Q)^2 + sd_0(Q)^2)
    bar_g_plan = t1 * X / sqrt(n_clean)          (the clean bar the same screen produced) - `C:/tmp/profgen/causal/design_causal_364_v2.md:580`

`sd_J(Q)` and `sd_0(Q)` are the per-condition level sds P4 and P2 measure. The same paired
variance applies one level down: `delta_Q = Q_J - Q_0`, and its planning sd is `X_Q`. With
`bar_g_plan` the value the screen produced (85 at equal scatter on the c64 reference; 120 the cap): - `C:/tmp/profgen/causal/design_causal_364_v2.md:584`

| bar_g_plan | X_Q at n = 15 | X_Q at n = 30 | equal-scatter level sd, 15 / 30 | decision | - `C:/tmp/profgen/causal/design_causal_364_v2.md:588`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364_v2.md:589`

| 65 | 61.5 us | 94.3 us | 43.5 / 66.7 | 15 if <=61.5; 30 if <=94.3; else halt | - `C:/tmp/profgen/causal/design_causal_364_v2.md:590`

| 85 | 80.5 us | 123.3 us | 56.9 / 87.2 | 15 if <=80.5; 30 if <=123.3; else halt | - `C:/tmp/profgen/causal/design_causal_364_v2.md:591`

| 120 | 113.6 us | 174.1 us | 80.3 / 123.1 | 15 if <=113.6; 30 if <=174.1; else halt | - `C:/tmp/profgen/causal/design_causal_364_v2.md:592`

The decision column consumes `X_Q`; the fourth column is the same condition rewritten as a level sd
for the equal-scatter case (`X_Q = sqrt(2) * sd_level`), which is what the previous draft printed.
The 10% tie-break applies to `X_Q` the same way: the effective switch points are 0.9 x the stated
boundaries - 55.4 / 84.9 us at bar_g_plan 65, 72.4 / 111.0 at 85, 102.2 / 156.7 at 120 - and a
measured `X_Q` inside a margin takes the larger n or the halt. Structures: 3 or 6 sub-blocks per
setting of 6 reps (5 usable each, so n = 15 or 30). - `C:/tmp/profgen/causal/design_causal_364_v2.md:594`

**What a wrong planning X cannot do.** Every verdict's bar is realized from the block's own rows
(9.1: `sd(g)`, `sd(h)`; 9.2: `sd(delta_Q)`), and the null gate uses the realized bar. A planning
miss therefore changes n only: too small, the realized bar is wider than planned and the phase
reports NOT RESOLVED at that bar - a printed, truthful outcome, never a resolution the data do not
support; too large, it costs time and nothing else. The realized bar and the realized X are printed
with every verdict. - `C:/tmp/profgen/causal/design_causal_364_v2.md:601`

**Screen precision.** Eight usable reps give an sd a relative standard error near 27% and `X` near
19%; the 10% boundary rule sends a borderline `X` to the worse side, and the screen's df is printed
beside the choice. - `C:/tmp/profgen/causal/design_causal_364_v2.md:608`

**Why 0.75.** `bar_mix = sqrt(bar_g^2 + bar_Q^2) <= 1.25 * bar_g` when `bar_Q <= 0.75 * bar_g`; the
co-movement test then needs an intervention moving `g` by at most 25% more than F1's own bar, not
by the full gap. At the equal-scatter c64 reference (bar_g 85) the worst bar_mix is 106 us, 57% of
the c64 gap - the smallest threshold this design can honestly promise, and the reason a
pilot-selected n of 30 is on the table rather than n = 36 fixed. - `C:/tmp/profgen/causal/design_causal_364_v2.md:612`

* No optional stopping, no extension after data is seen, no interim verdict. The pilot selects n
  and nothing else (6.3). - `C:/tmp/profgen/causal/design_causal_364_v2.md:618`

* Tie-break, fixed now: a measured `X` or `X_Q` within 10% of a decision boundary is treated as the
  worse side (the larger n or the halt). The screen's sd is used as measured, and its df is printed
  with the bar so a reader can see how thin the estimate is. - `C:/tmp/profgen/causal/design_causal_364_v2.md:620`

### 6.3 What the pilot may not do - `C:/tmp/profgen/causal/design_causal_364_v2.md:624`

It may not choose which component is the target, may not change the effect class, and may not
change a manipulation. It fixes n and the bars only. Its rows are not part of any family - P4's
screen rows in particular produce sds and nothing else, and no mean, contrast or verdict is
computed from them. - `C:/tmp/profgen/causal/design_causal_364_v2.md:626`

### 6.4 The capability statement, with its arithmetic - `C:/tmp/profgen/causal/design_causal_364_v2.md:631`

At the frozen round's equal-scatter reference (sd(d) 117.6 / 154.0, sd(n) 84.1 / 97.5, so
`X = sqrt(2) * sd_0`), the v2 contrast bar at n = 36 is **64.9 us (c8) and 85.0 us (c64)** (6.2's
table). Against the frozen gaps (101.1 / 187.8) that resolves 64% of the c8 gap and 45% of the c64
gap; half of the c64 gap (93.9 us) is inside resolution, half of the c8 gap (50.6 us) is not. That
is the concrete promise under equal scatter, and it is smaller than v1's claim because v1's bar
used a coarser family quantile (t ~ 3.3) than F1's K = 2 alpha' = 0.025 (t = 2.342). - `C:/tmp/profgen/causal/design_causal_364_v2.md:633`

P4's measured sds replace the reference: if `X` is at or below the equal-scatter value, the phase
runs with the bar above or narrower; if the intervention scatters more, the same table prices it
(n = 48 buys 55.6 / 72.8 us at `X = 217.8`), and above `X = 323.1 us` - the tie-broken halt point;
the raw boundary is 359.1 - the phase halts rather than run an experiment whose answer is known in
advance to be "not resolved". The realized bar is always computed from the observed contrast and
printed with every verdict. - `C:/tmp/profgen/causal/design_causal_364_v2.md:640`

### 7.1 Why these are the ones left - `C:/tmp/profgen/causal/design_causal_364_v2.md:658`

J3 and J4 are the only manipulations available without touching the product's source: one changes
the server's thread model, one changes its runnable environment. J6 adds a known amount at the
measured shape, which is the ruler's strongest possible test and needs no counterfactual claim.
Together they cover parallelism/contention, preemption, and a known quantity. - `C:/tmp/profgen/causal/design_causal_364_v2.md:660`

### 7.2 J3, and the regime label - `C:/tmp/profgen/causal/design_causal_364_v2.md:665`

At 3000 req/s a single worker needs 1.30 cores on the clean row's 432.94 us/req
(`report_noise.txt:169,191`) and S2 would be INVALID before its contrast existed. S2 therefore
runs **1000 req/s for both J0 and J3** (8,000 requests/row): 0.43 cores worst case, 2.3x headroom.
The S2 contrast is a separate regime and is labelled so in every table; its `g` is not comparable
to S1's 3000 req/s numbers. - `C:/tmp/profgen/causal/design_causal_364_v2.md:667`

### 7.3 J4, with the checks the review demanded - `C:/tmp/profgen/causal/design_causal_364_v2.md:673`

Workers are pinned to CPUs 0-7 in **both** S3 settings, so pinning is not the intervention. One
pressure thread, pinned to CPU 0, full duty, is started and stopped per sub-block; its pid,
affinity and start/stop ticks are recorded in the row. Two pre-registered signatures, no gate: if
the gap is rescheduling-sensitive, `g` grows by at least `bar_g` and `delta W_repoll > 0`; if it is
execution-driven, `|g| <= bar_g` while `S_total` rises equally in both arms. The dilution is
stated: one of eight CPUs is pressured, so a mean effect on the gap is expected to be a fraction of
the fully-pressured effect, and a null `g` here does not bound a heavier pressure. - `C:/tmp/profgen/causal/design_causal_364_v2.md:675`

### 7.4 J1, J2 and J5, kept as reasons not to re-add them - `C:/tmp/profgen/causal/design_causal_364_v2.md:683`

* **J1 (+16 headers)** - httparse and the allocation-free header store put the whole parse at
  6.7 us; the bar is 85-120 us. A guaranteed null, and its gate named an undefined `P_parse`. - `C:/tmp/profgen/causal/design_causal_364_v2.md:685`

* **J2 (3000 -> 1500 req/s)** - the frozen block achieved 2992.1-2999.7 of 3000, so the server is
  not the queue; halving the offered rate moves the client's inter-arrival, not a server-side
  queue. A null by construction. - `C:/tmp/profgen/causal/design_causal_364_v2.md:687`

* **J5 (#365 byte-writer)** - section 0.3: one write call per request already; the patch's region
  is ~5.7 us against a ~120 us bar. Not an arm here, and not a verdict on #365: track #365 stays
  open as a standalone owner A/B with its own bar. - `C:/tmp/profgen/causal/design_causal_364_v2.md:690`

### 8.1 The 948 vs 972 conflict, resolved - `C:/tmp/profgen/causal/design_causal_364_v2.md:698`

So 972 is clean *recorded* and 948 is *usable total*; v1 printed one where the other was meant.
Second defect: "9 alternating sub-blocks of 5 reps" cannot give 270/216/18 restarts; the totals
require 18 sub-blocks per session (9 per setting). v1's schedule could be executed at half size.
v2 uses the 18-sub-block structure explicitly and prints recorded and usable in every table. - `C:/tmp/profgen/causal/design_causal_364_v2.md:709`

### 8.2 Sessions (base scope: n = 36 clean, n = 15 internal) - `C:/tmp/profgen/causal/design_causal_364_v2.md:714`

Pairing: usable rep i of a J sub-block pairs with usable rep i of the adjacent J0 sub-block.
Internal contrasts pair the same way. The price is minutes between the two members of a pair; it is
stated, and the drift it leaves is what the contrast null `h` measures on the same pairing. - `C:/tmp/profgen/causal/design_causal_364_v2.md:765`

### 8.3 Row validity - `C:/tmp/profgen/causal/design_causal_364_v2.md:769`

exit 0; completed = rate x duration (24,000 or 8,000); failed 0; mismatch 0; stderr empty; banner
workers equal to the condition; achieved within +/-2%; join pairs = completed (rate x duration),
0 unmatched, 0 duplicate keys; R12 structural counters clean. One retry per rep in the same slot; a second failure halts the block. No rebuild after row 1. - `C:/tmp/profgen/causal/design_causal_364_v2.md:771`

### 9.1 Arm-level (clean) - `C:/tmp/profgen/causal/design_causal_364_v2.md:779`

Families, fixed to what runs: **F1** = p50 contrasts for J3 and J4, K = 2, a' = 0.025.
**F1b** = cpu, switch and fault contrasts for J3 and J4, K = 6, a' = 0.00833. The arm tables for
J0@c8 and J0@c64 are descriptive: they replicate the frozen round, they do not re-establish it. - `C:/tmp/profgen/causal/design_causal_364_v2.md:797`

### 9.2 Internal - `C:/tmp/profgen/causal/design_causal_364_v2.md:801`

Per group, the ledger terms: `C_out, L, C_back, W_cli_write, C_cli_read`, and inside L the eight
segments. The internal contrast is the paired difference per position and its mean: - `C:/tmp/profgen/causal/design_causal_364_v2.md:803`

    e_r = Q_r(J) - Q_r(0)        delta_Q = mean(e)        bar_Q = t(1-a'/2, n-1) * sd(e) / sqrt(n) - `C:/tmp/profgen/causal/design_causal_364_v2.md:806`

so the bar consumes the measured sd of the paired differences, exactly as 9.1 does for the clean
arm. **F2** = {C_out, L, C_back} x {J3, J4}, K = 6, a' = 0.00833. The eight segments, `S_write`
included, are reported with the same formula and labelled descriptive. The write channel is
therefore measured and separated, not causally tested - the reason is 0.3, and the report prints it
beside the segment table. - `C:/tmp/profgen/causal/design_causal_364_v2.md:808`

### 9.3 The co-movement test (the causal step) - `C:/tmp/profgen/causal/design_causal_364_v2.md:814`

For each intervention J at c64, with `g` from F1 and `delta_Q` from F2: - `C:/tmp/profgen/causal/design_causal_364_v2.md:816`

    bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)      (independent measurements; a separation
                                               threshold, not a 95% interval) - `C:/tmp/profgen/causal/design_causal_364_v2.md:818`

    VOID unless sign(delta_C_out + delta_L + delta_C_back) = sign(g) - `C:/tmp/profgen/causal/design_causal_364_v2.md:821`

    CONSISTENT-X  if |g - delta_X| <= bar_mix(X)
                  and |g - delta_Y| > bar_mix(Y) for every other named Y
    UNRESOLVED    otherwise (two inside, none inside, or a bar too wide to separate) - `C:/tmp/profgen/causal/design_causal_364_v2.md:823`

**D** = one decision per intervention, K = 2, a' = 0.025. Exactly one component or no verdict. - `C:/tmp/profgen/causal/design_causal_364_v2.md:827`

### 9.4 Why the bar is what it is, with numbers - `C:/tmp/profgen/causal/design_causal_364_v2.md:829`

`bar_mix(Q) = sqrt(bar_g^2 + bar_Q^2)`. With 6.2's `bar_Q <= 0.75 * bar_g`, the worst case is
`bar_mix <= 1.25 * bar_g`: - `C:/tmp/profgen/causal/design_causal_364_v2.md:831`

* at the frozen c64 scatter (bar_g 85 us at n = 36): bar_mix <= 106 us, 57% of the c64 gap; - `C:/tmp/profgen/causal/design_causal_364_v2.md:834`

* at the pilot's cap (bar_g 120 us): bar_mix <= 150 us, 80% of the c64 gap - the widest a
  decision is ever allowed to be, and the reason 120 us is the halt threshold rather than a wish. - `C:/tmp/profgen/causal/design_causal_364_v2.md:835`

A decision fires only when the intervention moves `g` by more than bar_mix and one term tracks it
inside its own bar. The report states the realized numbers before showing any contrast, and it is
why the halt rule exists: an experiment that can only answer "unresolved" is not run. - `C:/tmp/profgen/causal/design_causal_364_v2.md:838`

### 10.1 Gates on the block - `C:/tmp/profgen/causal/design_causal_364_v2.md:846`

G0 identity (before row 1 and after the last usable row): sha256 of the three arms, the two
generators, the pressure binary, the join/runner/report tools, the probe crate, the injection
build and this file; tree HEAD and `git diff --stat` hash; any movement voids the block.
G1 row validity (8.3). G2 re-derivation of cpu/req and every per-row column from raw counters.
G3 null gate per cell and per contrast. G4 verdicts only where G3 passed. G5 mechanism bounds for
any new switch/fault contrast, using the prior round's method and `price_max` across phases.
G6 probe integrity: R12 counters, closure, overhead. G7 manipulation: 7.2-7.3, or the condition is
INVALID. G8 in-situ injection (5.2). - `C:/tmp/profgen/causal/design_causal_364_v2.md:848`

### 10.2 The reading table - `C:/tmp/profgen/causal/design_causal_364_v2.md:857`

Every report quotes the prior bounds at the top as prior: switches <= 0.93 us/req at c64, faults
<= 0.028 us/req, CPU differential unmeasured (bar 35.7 is a resolution limit, not a bound).
Every report prints section 1.2's indication with its three caveats, and beside it the **measured**
per-request outside share (`median(outside)`), which stands or falls on v2's own joined rows. - `C:/tmp/profgen/causal/design_causal_364_v2.md:870`

### 10.3 Invalidation - `C:/tmp/profgen/causal/design_causal_364_v2.md:875`

1. Any G0 movement -> block INVALID; no partial use. - `C:/tmp/profgen/causal/design_causal_364_v2.md:877`

2. Any G6/R12 failure -> that row is aborted; a cell with an aborted row is INVALID. - `C:/tmp/profgen/causal/design_causal_364_v2.md:878`

3. Any G7 failure -> that condition INVALID; the others keep their verdicts. - `C:/tmp/profgen/causal/design_causal_364_v2.md:879`

4. Host: a sub-block whose utilization median exceeds twice its paired J0 median (J4's designed
   rise excluded) -> contrast INVALID as confounded. Host is recorded per row. - `C:/tmp/profgen/causal/design_causal_364_v2.md:880`

5. A second consecutive invalid attempt in a rep halts the block. - `C:/tmp/profgen/causal/design_causal_364_v2.md:882`

6. Interruption: per-rep resume, one retry, a second interruption refuses to resume, no verdict
   without a completed block. - `C:/tmp/profgen/causal/design_causal_364_v2.md:883`

7. No rebuild, no edit of a measurement input after row 1. - `C:/tmp/profgen/causal/design_causal_364_v2.md:885`

8. No optional stopping, no extension, no dropping a condition after data is seen. A drop only
   before freeze, recorded here. - `C:/tmp/profgen/causal/design_causal_364_v2.md:886`

### 11. What this design cannot prove - `C:/tmp/profgen/causal/design_causal_364_v2.md:891`

* It cannot decompose the Actix-Aether gap: Actix is not instrumentable, and no arithmetic over
  Aether's ledger produces Actix's. - `C:/tmp/profgen/causal/design_causal_364_v2.md:893`

* It cannot show a component causes the gap; only that a named manipulation's response is
  consistent with it and separated from the other named terms. - `C:/tmp/profgen/causal/design_causal_364_v2.md:895`

* It cannot separate preemption from execution inside a segment (no QTC on this box). - `C:/tmp/profgen/causal/design_causal_364_v2.md:897`

* It cannot separate wire from IOCP from the reactor wake inside `W_wake`, nor kernel wait from
  run queue inside `W_repoll`; each is a wall interval with a label. - `C:/tmp/profgen/causal/design_causal_364_v2.md:898`

* It cannot resolve a response smaller than the pilot-measured bar; the halt rule exists so that
  this case is not run. - `C:/tmp/profgen/causal/design_causal_364_v2.md:900`

* It cannot speak about the scheduling layer: the measured arm does not enable it. - `C:/tmp/profgen/causal/design_causal_364_v2.md:902`

* It cannot upgrade a bound into a cause. - `C:/tmp/profgen/causal/design_causal_364_v2.md:903`

### 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row - `C:/tmp/profgen/causal/design_causal_364_v2.md:909`

+ 6 min restarts; + 65 min ruler; + 10 min pilot P1-P3 = 232.2 min = 3 h 52. The range carries
9.4-9.5 s/row; every total above uses the same formula, so the four rows differ only in their
executed-row count. The 136 rows that are recorded but not usable are **inside** the 151.2 min -
they are executed like every other row. Only retries are outside the estimate, and they are bounded
by rule, not by hope. The screen is the review's price: 17 min of execution to replace an assumed
`sd_J` with a measured one; without it the arithmetic would return to v2's earlier 3 h 29, with the
equal-scatter assumption back in the n rule. - `C:/tmp/profgen/causal/design_causal_364_v2.md:931`

v1's "~3 h 10" priced 972 recorded clean rows and excluded the ruler hour; it also priced a
schedule that could be executed at half size (8.1). v2's base lands close to v1 only because four
v1 conditions (J1, J2, J5 and the c8 confirmatory block) are gone and their time paid for the ruler
phase and the injection session. - `C:/tmp/profgen/causal/design_causal_364_v2.md:939`

### 12.2 Artifacts, hashed and frozen before row 1 - `C:/tmp/profgen/causal/design_causal_364_v2.md:944`

* `C:/tmp/aether-causal/` - probe v2 tree, exported at the clean commit; the probe-off binary; the
  100 us injection tree (G8 only). - `C:/tmp/profgen/causal/design_causal_364_v2.md:946`

* `C:/tmp/aether-causal/instrument_causal.py` - the instrumentation tool (v1 omitted it), applied
  to the exported tree, emitting a patch series with its sha256. - `C:/tmp/profgen/causal/design_causal_364_v2.md:948`

* `C:/tmp/profgen/causal/loadgen_ts.rs` - timestamping generator (new file). - `C:/tmp/profgen/causal/design_causal_364_v2.md:950`

* `C:/tmp/profgen/causal/join_ledger.py` - join and tiling; tested only on synthetic records (R0). - `C:/tmp/profgen/causal/design_causal_364_v2.md:951`

* `C:/tmp/profgen/causal/pressure.rs` - one pinned full-duty thread. - `C:/tmp/profgen/causal/design_causal_364_v2.md:952`

* `C:/tmp/profgen/causal/echo_probe.rs` - clock-domain echo test (R3). - `C:/tmp/profgen/causal/design_causal_364_v2.md:953`

* `C:/tmp/profgen/causal/run_causal.py` - rotation, identity, retry, resume, per-row evidence. - `C:/tmp/profgen/causal/design_causal_364_v2.md:954`

* `C:/tmp/profgen/causal/report_causal.py` - estimators, families, decisions, gates, reading table. - `C:/tmp/profgen/causal/design_causal_364_v2.md:955`

* `C:/tmp/profgen/causal/gen_manifest_causal.py` - this phase's manifest. - `C:/tmp/profgen/causal/design_causal_364_v2.md:956`

* `C:/tmp/profgen/causal/n_rule.py` - the t quantiles and the n-selection thresholds of 6.2,
  dependency-free and reproducible from the file alone. - `C:/tmp/profgen/causal/design_causal_364_v2.md:957`

* `C:/tmp/profgen/causal/n_select.py` - reads the P4 screen sheet (columns
  `probe,condition,quantity,sd_us,df`; sds and df only, no means), applies 6.2's rules, prints X,
  X_Q, f, n and the tie-break decision; the only program allowed to choose n. A `--selftest` mode
  exercises the rule on labelled synthetic sds and claims nothing about this phase. - `C:/tmp/profgen/causal/design_causal_364_v2.md:959`

* `C:/tmp/profgen/causal/spin_arm.patch` - the 100 us handler spin (exact, hashed). - `C:/tmp/profgen/causal/design_causal_364_v2.md:963`

The frozen round's seven tools are read as inputs and never invoked to analyse this phase. - `C:/tmp/profgen/causal/design_causal_364_v2.md:965`

### 13. What the owner is being asked to review (not approve a run) - `C:/tmp/profgen/causal/design_causal_364_v2.md:969`

The six points raised in review, each answered in place: - `C:/tmp/profgen/causal/design_causal_364_v2.md:971`

1. **The 14.4 us subtraction** - withdrawn as a bound and restated as an indication with three
   caveats; the quantity is replaced by a measured per-request `outside` (1.2, 10.2). Nothing in
   the phase depends on the subtraction. - `C:/tmp/profgen/causal/design_causal_364_v2.md:973`

2. **The gate table** - R0-R15 with method, pass and fail for each, plus G8 in the same form
   (5.1, 5.2). Every failing verdict is named, and the halt rule is 5.3. - `C:/tmp/profgen/causal/design_causal_364_v2.md:976`

3. **The n rule** - computed from the measured contrast variance (`X = sqrt(sd_J^2 + sd_0^2)`),
   not from an assumed equal scatter: P4 screens both conditions in the eight conditions the
   contrasts run in, and `n_select.py` applies the pre-registered thresholds (6.2). The raw
   crossing values are 307.4 / 359.1 us on `X`; with the 10% tie-break the switch points are
   276.7 / 323.1 us - at c64, a 1.49x or 1.84x inflation of the intervention's scatter before the
   phase is futile - and the internal table is conditioned on the bar the same screen produced. - `C:/tmp/profgen/causal/design_causal_364_v2.md:978`

4. **The 136 rows** - itemised by source with a mechanical exclusion rule, and the cost arithmetic
   written out; the excluded rows are executed and priced, and only retries are unbudgeted (8.2,
   12.1). - `C:/tmp/profgen/causal/design_causal_364_v2.md:984`

5. **#365** - outside this phase, and explicitly not a verdict on it or a closure: it stays an open
   owner A/B (0.3, 7.4). - `C:/tmp/profgen/causal/design_causal_364_v2.md:987`

6. **The paired-variance question** - the pilot's `sd(d)` is already the paired-difference sd
   (covariance inside the measurement); `sqrt(2)` survives only as the equal-scatter identity of
   the cross-condition variance, and the equal-scatter assumption itself is replaced by P4's two
   measured sds (6.1, 6.2). A planning error cannot produce a false claim, because every verdict's
   bar is realized from the block's own paired rows (9.1, 9.2). - `C:/tmp/profgen/causal/design_causal_364_v2.md:989`

Still open after this revision, stated so it is not mistaken for settled: - `C:/tmp/profgen/causal/design_causal_364_v2.md:995`

* P4's sds are unknown until the screen runs, so the bar and n are ranges now and numbers later; - `C:/tmp/profgen/causal/design_causal_364_v2.md:997`

* the screen's 8 usable reps give sd a relative standard error near 27%; the 10% tie-break and the
  realized bar are the defences, not precision the screen does not have; - `C:/tmp/profgen/causal/design_causal_364_v2.md:998`

* `W_wake` still bundles wire, IOCP and reactor wake, and `W_repoll` still bundles kernel wait and
  run queue; both are labelled, neither is decomposed; - `C:/tmp/profgen/causal/design_causal_364_v2.md:1000`

* preemption inside a segment remains inseparable from execution; - `C:/tmp/profgen/causal/design_causal_364_v2.md:1002`

* the injection build's own cost is measured by G8, not assumed. - `C:/tmp/profgen/causal/design_causal_364_v2.md:1003`

After the owner's review and confirmed fixes, this file and every artifact it names are frozen with
their SHA-256 recorded, and measurement waits for a separate execution order. No build, no run, no
row before that. - `C:/tmp/profgen/causal/design_causal_364_v2.md:1005`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Causal phase #364 - pre-registration v2 (DRAFT for owner review, NOT frozen) | 1 | 9 |
| 0. What changed, why, and what the owner ruled | 16 | 0 |
| 0.1 The three owner rulings, applied | 18 | 7 |
| 0.2 The twelve confirmed blockers, and where each is answered | 29 | 14 |
| 0.3 Why #365 is not an arm of this phase | 46 | 21 |
| 0.4 The six owner notes, mapped | 72 | 13 |
| 1. What the completed block established, and what it left open | 90 | 5 |
| 1.1 Scope fact that narrows the arm | 113 | 8 |
| 1.2 The window against the gap: an indication, not a bound | 124 | 18 |
| 1.3 The ruler that was withdrawn | 156 | 14 |
| 1.4 What the live candidates are, stated so they can fail | 175 | 8 |
| 2. Question and identification | 188 | 8 |
| 3. The quantities | 212 | 0 |
| 3.1 One clock, three instruments, one timeline | 214 | 4 |
| 3.2 The window L, closed after the tail | 258 | 26 |
| 3.3 The pre-window C_out, with wake and repoll split | 292 | 31 |
| 3.4 The post-window C_back | 332 | 3 |
| 3.5 Non-overlap: proof obligations, not assertions | 338 | 28 |
| 3.6 What is not separable, and is labelled so | 371 | 11 |
| 4. Instrumentation v2 | 387 | 2 |
| 4.1 The task wrapper and the waker proxy | 392 | 5 |
| 4.2 The window checkpoints | 400 | 5 |
| 4.3 The request guard | 408 | 5 |
| 4.4 The generator | 416 | 7 |
| 4.5 Probe-off, and the in-situ injection | 426 | 4 |
| 4.6 Dump v2 | 433 | 4 |
| 5. Ruler gates (R0-R15), and the halt rule | 442 | 3 |
| 5.1 The gates, in order | 448 | 20 |
| 5.2 G8, the in-situ injection | 472 | 2 |
| 5.3 The halt rule | 481 | 3 |
| 6. Pilot and n | 489 | 0 |
| 6.1 The pilot (before the block, ~35 min, no result claims) | 491 | 17 |
| 6.2 The n rule, completely fixed before the block | 512 | 86 |
| 6.3 What the pilot may not do | 624 | 4 |
| 6.4 The capability statement, with its arithmetic | 631 | 12 |
| 7. Interventions, each one variable | 649 | 0 |
| 7.1 Why these are the ones left | 658 | 4 |
| 7.2 J3, and the regime label | 665 | 5 |
| 7.3 J4, with the checks the review demanded | 673 | 7 |
| 7.4 J1, J2 and J5, kept as reasons not to re-add them | 683 | 8 |
| 8. Layout, pairing, and rows | 696 | 0 |
| 8.1 The 948 vs 972 conflict, resolved | 698 | 4 |
| 8.2 Sessions (base scope: n = 36 clean, n = 15 internal) | 714 | 3 |
| 8.3 Row validity | 769 | 3 |
| 9. Estimators and families | 777 | 0 |
| 9.1 Arm-level (clean) | 779 | 3 |
| 9.2 Internal | 801 | 8 |
| 9.3 The co-movement test (the causal step) | 814 | 8 |
| 9.4 Why the bar is what it is, with numbers | 829 | 8 |
| 10. Reading each outcome | 844 | 0 |
| 10.1 Gates on the block | 846 | 8 |
| 10.2 The reading table | 857 | 4 |
| 10.3 Invalidation | 875 | 11 |
| 11. What this design cannot prove | 891 | 11 |
| 12. Cost and artifacts | 907 | 0 |
| 12.1 Owner-run time, serial, quiet box, 9.4-9.5 s per row | 909 | 11 |
| 12.2 Artifacts, hashed and frozen before row 1 | 944 | 19 |
| 13. What the owner is being asked to review (not approve a run) | 969 | 33 |

per-file cap: 577 quoted decision lines

