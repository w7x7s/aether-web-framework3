# Independent review of `design_causal_364.md` - consolidated report

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/review_causal_364.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 24.9 KiB, 429 line(s), sha256 `732f230890a5`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Draft under review: `C:/tmp/profgen/causal/design_causal_364.md`, 502 lines, 31,608 bytes, sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`. Status: DRAFT, not frozen. Nothing has been measured. No run is authorized. - `C:/tmp/profgen/causal/review_causal_364.md:3`

## Headings

- ### B8. J1, J2 and J4 (BLOCKER / SHOULD-FIX)
- ### B9. Family and capability arithmetic are wrong (BLOCKER)
- ### B10. The phase-0 set does not prove the tools can answer the question (BLOCKER)
- ### B11. The overhead gate is dimensioned against the gap (SHOULD-FIX)
- ### B12. The artifact list cannot produce the instrumented tree (SHOULD-FIX)
- ## 3. Wake vs Repoll (owner note 2)
- ## 4. Row arithmetic (owner note 3)
- ## 5. Non-overlap proof (owner note 4)
- ### As written, it is false
- ### Corrected construction (to be proved by a ruler gate)
- ## 6. Proposed v2 (not frozen)
- ## 7. Ruler-first gate set (replaces P0-1..P0-6)
- ## 8. What remains open (owner decisions)
- ## 9. What this review did not establish

## Key lines (verbatim)

- [verdict] Both returned BLOCKED. The author then verified every load-bearing claim against the frozen dumps, the probe source, the loop source and the prior report. The evidence below is that verification; it is not a restatement of the reviewers' prose. Where a reviewer's claim did not survive verification, it is marked so. - `C:/tmp/profgen/causal/review_causal_364.md:13`
- [verdict] **A real independent review** - done: two reviewers, both BLOCKED; findings below. - `C:/tmp/profgen/causal/review_causal_364.md:22`
- [verdict] **BLOCKED. The draft cannot be frozen as written.** Three independent fatal classes: - `C:/tmp/profgen/causal/review_causal_364.md:39`
- [decision] The window opens at "the first head-parse attempt", but the read that delivers the request bytes runs *before* it: `app.rs:3337-3344` (`select!` over shutdown and `timeout(read)`), and only after that does the loop parse and dispatch. On the measured arm (sync handler, 20-byte body, scheduling off) the in-window task never suspends: - `C:/tmp/profgen/causal/review_causal_364.md:58`
- [decision] "W = from a Pending return to the next entry into the same future's poll" would charge the read slot's gap, which is the *next* request's inter-arrival plus wake: 8/3000 = 2.67 ms per connection at c8, 21.3 ms at c64. The prior instrumented window is 154.0/160.8 us/req (`report_final.txt:41`). W would exceed L by 5-50x, closure could never pass 0.5%, and J2 would move W by seconds with no mechanism. - `C:/tmp/profgen/causal/review_causal_364.md:79`
- [number] Consequences: 27 checkpoints x 1.6 us = ~43 us of probe cost per request; `wall - cycles` on a 6 us segment has a ~1 us noise floor and a ~50 us bias per blocking event; and the frozen report already shows negative `self - cpu` on two of three line-captured functions. `R_in = wall - cycles` is not a duration on this platform, and per-checkpoint cycles are not affordable. - `C:/tmp/profgen/causal/review_causal_364.md:98`
- [number] **Required change:** drop QTC from the partition. Use TSC/QPC wall for all components; report preemption as "not measurable with this ruler" rather than estimating it. If QTC is ever used again, it needs its own validity gate (sleep 0/1/5/20 ms and a known 5 ms burn in the measured process, both within 1%). - `C:/tmp/profgen/causal/review_causal_364.md:103`
- [number] Section 6.4 excludes K from F2 with the claim that "it is driven by the transport call count and cannot move independently of the write path". That is false: the per-call cost can move with no count change (`report_final.txt:33` prices 86.40 us/call at c8 and 224.37 at c64). Since `K subset E`, `delta_E` is dominated by `delta_K`, and section 8 row 2 would license "P is implicated" for a movement that is socket write cost, not request-path execution. - `C:/tmp/profgen/causal/review_causal_364.md:145`
- [decision] Clean c64 rows record 432.94 us/req of process CPU (`report_noise.txt:169,191`), i.e. 3000 x 432.94 us = 1.30 cores. One worker is 1.0 core, so `completed == 24,000` and `achieved within +/-2%` cannot hold; S2 is INVALID before its contrast exists. The instrumented report's 223.3 us/req (`report_final.txt:41`) gives 0.67 cores, which is marginal rather than impossible; the design must use the clean row's figure, and either way the headroom is insufficient for a gate that requires 24,000 completed. - `C:/tmp/profgen/causal/review_causal_364.md:156`
- [decision] **J1** adds 768 request bytes. httparse plus the allocation-free header store is order 1 us (`report_final.txt` puts the whole parse at 6.7 us), while the contrast bar is ~120 us. It is a guaranteed null; its check names `P_parse`, a quantity the design never defines or puts in F2, so G7 fails by construction. **Drop it, or re-specify a manipulation large enough to move P and prove that first.** - `C:/tmp/profgen/causal/review_causal_364.md:169`

## Decision coverage (verbatim)

### Independent review of `design_causal_364.md` - consolidated report - `C:/tmp/profgen/causal/review_causal_364.md:1`

Draft under review: `C:/tmp/profgen/causal/design_causal_364.md`, 502 lines, 31,608 bytes,
sha256 `5b6d1c6c4d28007db034ac2902d07276d4973937eaee054c56f7cc580e9c0956`.
Status: DRAFT, not frozen. Nothing has been measured. No run is authorized. - `C:/tmp/profgen/causal/review_causal_364.md:3`

Method: two independent reviewers were commissioned with no write access and no build or
benchmark permission. - `C:/tmp/profgen/causal/review_causal_364.md:7`

- R1 - scientific validity, statistics, protocol honesty. - `C:/tmp/profgen/causal/review_causal_364.md:10`

- R2 - instrumentation feasibility against the real probe, loop and core. - `C:/tmp/profgen/causal/review_causal_364.md:11`

Both returned BLOCKED. The author then verified every load-bearing claim against the frozen
dumps, the probe source, the loop source and the prior report. The evidence below is that
verification; it is not a restatement of the reviewers' prose. Where a reviewer's claim did not
survive verification, it is marked so. - `C:/tmp/profgen/causal/review_causal_364.md:13`

### 0. The six owner notes, mapped - `C:/tmp/profgen/causal/review_causal_364.md:20`

1. **A real independent review** - done: two reviewers, both BLOCKED; findings below. - `C:/tmp/profgen/causal/review_causal_364.md:22`

2. **Wake vs Repoll** - the draft only discloses the bundling. The split is well-defined only at
   task granularity, not per await; and on this shape the in-window suspension is structurally
   zero. Section 3. - `C:/tmp/profgen/causal/review_causal_364.md:23`

3. **948 vs 972** - both are real and measure different things: 972 is clean *recorded*, 948 is
   *usable* total. The draft prints only one. Section 4. - `C:/tmp/profgen/causal/review_causal_364.md:26`

4. **Non-overlap of the accounting components** - not proved, and false as written. Three
   counterexample paths and the corrected construction are in section 5. - `C:/tmp/profgen/causal/review_causal_364.md:28`

5. **Reviewer report and proposed changes before freezing** - this file. The v2 proposal in
   section 6 is not frozen. - `C:/tmp/profgen/causal/review_causal_364.md:30`

6. **Prove the tools can answer the question before the expensive run** - the current P0 set
   cannot. Section 7 lists the missing gates and a ~1 h ruler phase that precedes any block. - `C:/tmp/profgen/causal/review_causal_364.md:32`

### 1. Verdict - `C:/tmp/profgen/causal/review_causal_364.md:37`

**BLOCKED. The draft cannot be frozen as written.** Three independent fatal classes: - `C:/tmp/profgen/causal/review_causal_364.md:39`

1. The phase's own arithmetic predicts its primary contrasts will be NOT RESOLVED, and the
   causal step is unreachable at the capability section 6.2 claims. - `C:/tmp/profgen/causal/review_causal_364.md:41`

2. The partition does not close and is not disjoint; it is dominated by the one bucket (the
   socket write) that the tested family excludes, which would produce a confident but wrong
   mechanism name. - `C:/tmp/profgen/causal/review_causal_364.md:43`

3. Two conditions and one gate family are invalid before row 1, and the phase-0 set cannot
   detect it. A ~3 h block would buy a `NOT RESOLVED` / `INVALID` answer with high probability. - `C:/tmp/profgen/causal/review_causal_364.md:46`

None of this requires touching the product tree, the previous round's files, or the seven frozen
tools. - `C:/tmp/profgen/causal/review_causal_364.md:49`

### B1. The window excludes the only suspension; W is structurally zero inside L (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:56`

The window opens at "the first head-parse attempt", but the read that delivers the request bytes
runs *before* it: `app.rs:3337-3344` (`select!` over shutdown and `timeout(read)`), and only after
that does the loop parse and dispatch. On the measured arm (sync handler, 20-byte body,
scheduling off) the in-window task never suspends: - `C:/tmp/profgen/causal/review_causal_364.md:58`

- `poll_write` (the response write) is 1.000 calls/req and **0 Pending** in the frozen dump:
  `c64_D_p1_r1_io.txt:4` - slot 1: 24,003 ok, 0 pending, 24,003 calls. - `C:/tmp/profgen/causal/review_causal_364.md:63`

- The only other in-window read is `ReadAheadWatch::poll_gone` (`serve.rs:200`), and its Pending
  is swallowed by the `poll_fn` closure (`serve.rs:962`); it does not suspend the task. - `C:/tmp/profgen/causal/review_causal_364.md:65`

- The handler is sync and returns Ready on the first poll (`serve.rs:943-977`). - `C:/tmp/profgen/causal/review_causal_364.md:67`

Therefore `W_in = 0` for essentially every request, `delta_W = 0`, and the reading-table row
"g resolved, delta_W consistent" is unreachable. `CONSISTENT-E` is then the only outcome the
co-movement test can produce, whatever the truth is. - `C:/tmp/profgen/causal/review_causal_364.md:69`

**Required change:** add a *connection-level* bracket that contains the read wait, or a
pre-window ledger (client send -> server parse, paired), and report W beside L. State in section 3
that the in-window W is structurally zero on this shape. - `C:/tmp/profgen/causal/review_causal_364.md:73`

### B2. W as defined charges the next request's inter-arrival (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:77`

"W = from a Pending return to the next entry into the same future's poll" would charge the read
slot's gap, which is the *next* request's inter-arrival plus wake: 8/3000 = 2.67 ms per
connection at c8, 21.3 ms at c64. The prior instrumented window is 154.0/160.8 us/req
(`report_final.txt:41`). W would exceed L by 5-50x, closure could never pass 0.5%, and J2 would
move W by seconds with no mechanism. - `C:/tmp/profgen/causal/review_causal_364.md:79`

**Required change:** split `W_pre` (the read that opens a window; beside L, like `K_pre`) from
`W_in` (suspensions inside L); only `W_in` enters F2 and 6.5. - `C:/tmp/profgen/causal/review_causal_364.md:85`

### B3. `QueryThreadCycleTime` is not a usable ruler on this box (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:88`

Measured on the frozen round (`c64_T_p1_r2_calib.txt`): - `C:/tmp/profgen/causal/review_causal_364.md:90`

- `cycle_read_ns = 1604.72` - one QTC read is ~1.6 us. - `C:/tmp/profgen/causal/review_causal_364.md:92`

- `sleeps = sleep1ms=94819; sleep5ms=103186; sleep20ms=97210; sleep10x1ms=1040819` - ~100k
  cycles (~50 us) are charged per *blocking transition*, independent of duration. - `C:/tmp/profgen/causal/review_causal_364.md:93`

- `burn5ms_cycles = 9,952,231` = 1.99 cycles/ns, consistent with the wall clock, so the spin
  path is fine; the transition charge is the problem. - `C:/tmp/profgen/causal/review_causal_364.md:95`

Consequences: 27 checkpoints x 1.6 us = ~43 us of probe cost per request; `wall - cycles` on a
6 us segment has a ~1 us noise floor and a ~50 us bias per blocking event; and the frozen report
already shows negative `self - cpu` on two of three line-captured functions. `R_in = wall -
cycles` is not a duration on this platform, and per-checkpoint cycles are not affordable. - `C:/tmp/profgen/causal/review_causal_364.md:98`

**Required change:** drop QTC from the partition. Use TSC/QPC wall for all components; report
preemption as "not measurable with this ruler" rather than estimating it. If QTC is ever used
again, it needs its own validity gate (sleep 0/1/5/20 ms and a known 5 ms burn in the measured
process, both within 1%). - `C:/tmp/profgen/causal/review_causal_364.md:103`

### B4. The calibration label is wrong in the artifact (BLOCKER for E) - `C:/tmp/profgen/causal/review_causal_364.md:108`

`dump_lines` prints `clock=tsc tsc_per_ns={:.4}` with the value of `cycles_per_ns()`
(`probe-prof/src/lib.rs:417-425`). They are different counters: `tsc_per_ns` = 1.9920,
`cycles_per_ns` = 1.9898 in the same calibration. Any cycle-derived ns that is converted with the
TSC ratio is rescaled by the QTC ratio; the design also says "cycles are converted with
`tsc_per_ns`" for both. - `C:/tmp/profgen/causal/review_causal_364.md:110`

**Required change:** separate the two fields in every dump, and use each counter's own ratio; the
preferred fix is not to have a QTC-derived quantity at all (B3). - `C:/tmp/profgen/causal/review_causal_364.md:116`

### B5. The partition double-counts K inside P/T and puts part of T outside L (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:119`

- The line capture subtracts the child's **wall** time only (`lib.rs:358, 382, 390`:
  `parent.child = parent.child + total`, a TSC delta). If a window-level segment measures cycles
  across a `poll_write` and `io_sample` also charges that call to K, the same cycles appear in
  both. `E = P + K + T` is not disjoint. - `C:/tmp/profgen/causal/review_causal_364.md:121`

- The window closes when the final flush returns (`app.rs:4333`), but `split_to`
  (`app.rs:3179`), the buffer reset (`:3188-3192`), the re-price (`:3199`) and the latch resets
  (`:3210-3217`) all run after it. `T` as defined is partly outside every `L`. - `C:/tmp/profgen/causal/review_causal_364.md:125`

- A head that spans more than one read has an in-window read whose wall is W_in but whose cycles
  are in no bucket; `K_watch` is named in section 4.1 but has no place in the equation;
  `split_to` at `:3122` is the WebSocket path, unreachable for this route. - `C:/tmp/profgen/causal/review_causal_364.md:128`

**Required change:** close the bracket after the tail (or report the post-flush tail as `T_tail`
beside L); define K per transport call inside the window, watch read included; remove
`split_to`/buffer-reset from T; classify every read occurrence. - `C:/tmp/profgen/causal/review_causal_364.md:132`

### B6. The dominant measured term is the socket write, and the tested family excludes it (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:136`

Frozen evidence: - `C:/tmp/profgen/causal/review_causal_364.md:138`

- Guard-set self time: c8 154.0 us/req, c64 160.8 us/req; the socket bucket is 121.9/127.7 and
  the three aether functions are 15.1/15.7 (`report_final.txt:41,178-180`). - `C:/tmp/profgen/causal/review_causal_364.md:140`

- The write slot is 10,753,304,247 thread cycles over 24,003 calls (`c64_D_p1_r1_io.txt:4`) -
  the largest single term in the probe's own data. - `C:/tmp/profgen/causal/review_causal_364.md:142`

Section 6.4 excludes K from F2 with the claim that "it is driven by the transport call count and
cannot move independently of the write path". That is false: the per-call cost can move with no
count change (`report_final.txt:33` prices 86.40 us/call at c8 and 224.37 at c64). Since
`K subset E`, `delta_E` is dominated by `delta_K`, and section 8 row 2 would license "P is
implicated" for a movement that is socket write cost, not request-path execution. - `C:/tmp/profgen/causal/review_causal_364.md:145`

**Required change:** put K (or the write segment) in F2; rewrite row 2 to "E = P+K+T is
implicated; P is not separated from K". - `C:/tmp/profgen/causal/review_causal_364.md:151`

### B7. J3 at 3000 req/s on one worker cannot pass G1 (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:154`

Clean c64 rows record 432.94 us/req of process CPU (`report_noise.txt:169,191`), i.e.
3000 x 432.94 us = 1.30 cores. One worker is 1.0 core, so `completed == 24,000` and `achieved
within +/-2%` cannot hold; S2 is INVALID before its contrast exists. The instrumented report's
223.3 us/req (`report_final.txt:41`) gives 0.67 cores, which is marginal rather than impossible;
the design must use the clean row's figure, and either way the headroom is insufficient for a
gate that requires 24,000 completed. - `C:/tmp/profgen/causal/review_causal_364.md:156`

**Required change:** pin S2's rate to a value with >=2x headroom for one worker (e.g. 800-1000
req/s) and apply it to both J0 and J3 in S2; the contrast is then labelled as a separate regime,
not comparable to S1's 3000 req/s. - `C:/tmp/profgen/causal/review_causal_364.md:163`

### B8. J1, J2 and J4 (BLOCKER / SHOULD-FIX) - `C:/tmp/profgen/causal/review_causal_364.md:167`

- **J1** adds 768 request bytes. httparse plus the allocation-free header store is order 1 us
  (`report_final.txt` puts the whole parse at 6.7 us), while the contrast bar is ~120 us. It is a
  guaranteed null; its check names `P_parse`, a quantity the design never defines or puts in F2,
  so G7 fails by construction. **Drop it, or re-specify a manipulation large enough to move P
  and prove that first.** - `C:/tmp/profgen/causal/review_causal_364.md:169`

- **J2** is a null by construction: the prior block achieved 2992.1-2999.7 of 3000 req/s
  (`report_noise.txt` run rows), so the server is not the queue; halving the offered rate moves
  the *client's* inter-arrival (outside L, B2), not a server-side queue. The declared component
  (W = queueing) is ~0. **Drop it, or keep it only as a labelled negative control.** - `C:/tmp/profgen/causal/review_causal_364.md:174`

- **J4** is a capacity manipulation as well as a preemption one (the design says so), but its
  manipulation check is a 7.5-17.5 point host-utilization band against a within-block host range
  of 36.4-92.4% - passable and failable by drift. The two "signatures" have no numeric threshold.
  **Pin the worker CPUs and the pressure thread's affinity, check the pressure program's own
  CPU/pid/start/stop, and state the signature thresholds in us before row 1.** - `C:/tmp/profgen/causal/review_causal_364.md:178`

### B9. Family and capability arithmetic are wrong (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:184`

- F1 is `4 metrics x 5 contrasts = 20` and includes **J1-c8**, which S1 never runs (S1 has J0 at
  c8 and c64, J1 at c64, J2 at c64). Either add J1-c8 or set K = 16. - `C:/tmp/profgen/causal/review_causal_364.md:186`

- The capability claim is contradicted by the draft's own arithmetic: sd(d) 117.6/154.0,
  independent contrast sd ~166/218, t ~3.3 at df 35 -> bar ~91/120 us. Half the c64 gap is
  93.9 us, and half the c8 gap is 50.6 us. The bar exceeds the target; the design cannot claim it
  resolves half the gap. At n = 36 it needs ~59 usable reps for that. - `C:/tmp/profgen/causal/review_causal_364.md:188`

- The causal step needs `|g - delta_Q| > bar_mix`, and `bar_mix >= bar_g`. With bar_g ~120 and
  bar_Q ~46 (n = 12), bar_mix ~128 us: 6.5 can fire only when the intervention moves g by ~130 us,
  i.e. ~70% of the c64 gap. At the claimed 94 us it cannot fire. - `C:/tmp/profgen/causal/review_causal_364.md:192`

- The 8 separation decisions are in no family, while the 24-30 tests that feed them are. - `C:/tmp/profgen/causal/review_causal_364.md:195`

**Required change:** fix K; pre-register the null-contrast pilot (J0 vs J0 at the real pairing
spacing, ~30 rows, ~5 min) to measure the bar before choosing n; either raise n or state a
larger-effect resolution; put the 8 decisions in a family. - `C:/tmp/profgen/causal/review_causal_364.md:197`

### B10. The phase-0 set does not prove the tools can answer the question (BLOCKER) - `C:/tmp/profgen/causal/review_causal_364.md:201`

- `cpu_cyc = 0, cpu_valid = 0` for every scope in `c64_D_p1_r1.csv` - per-scope thread time is
  not populated in the retained dumps (`PROF_CPU` is opt-in; `lib.rs:115-121`). - `C:/tmp/profgen/causal/review_causal_364.md:206`

- `desync = 65` in the same row - the thread-local scope stack desynchronises 65 times per
  24,000 requests (`lib.rs:207-212,315-317`). - `C:/tmp/profgen/causal/review_causal_364.md:208`

- `cpu_now()` returns 0 on failure with no gate (`lib.rs:72-80`). - `C:/tmp/profgen/causal/review_causal_364.md:210`

Missing pre-row proofs: a known-execution read-back (200 us spin reads back within 5%, and
`wall - cycles` reads ~0); the cycle calibration identity (`cycles_per_ns` vs `tsc_per_ns`
within 1%, both used correctly); a partition-recovery test with known amounts injected into each
bucket simultaneously; a known-zero control; a double-wake and wake-before-Pending control; a
migration control; a cross-core clock-skew gate; a desync=0-per-row gate; and an
instrumented-vs-clean equivalence gate (the instrumented tree's own J0-vs-Actix d reproduces the
clean d within its bar, probe-off and probe-on). - `C:/tmp/profgen/causal/review_causal_364.md:212`

### B11. The overhead gate is dimensioned against the gap (SHOULD-FIX) - `C:/tmp/profgen/causal/review_causal_364.md:220`

25% of 46.9 us = 11.7 us permits p50 inflation of ~6-8% of L while the components to be shared
are 3.8-15.7 us. A per-checkpoint QTC read alone (~43 us) would pass it. "Directional-only" is
not honest when the smallest component is smaller than the bias. - `C:/tmp/profgen/causal/review_causal_364.md:222`

**Required change:** gate against L (probe-on L - probe-off L <= 10% of L) and against the
smallest tested component; report the per-site checkpoint cost. - `C:/tmp/profgen/causal/review_causal_364.md:226`

### B12. The artifact list cannot produce the instrumented tree (SHOULD-FIX) - `C:/tmp/profgen/causal/review_causal_364.md:229`

Section 10 lists the generators, pressure, capture, runner, reporter and manifest, but no
instrumentation tool, although section 4 requires 10+ window checkpoints plus cycle reads.
`lines.py` is hardcoded to three functions (`ENTRY`, `TAIL`, `SITES`, `:24-63`) and its anchors
only resolve inside those spans (`:87-102`); `prof_map.csv` has no entry for the connection loop. - `C:/tmp/profgen/causal/review_causal_364.md:231`

Also P0-2 as written cannot pass: once instrumented, the exported tree's diff cannot equal the
clean tree's diff. Split it into export identity (same commit/diff at export) and instrumentation
identity (sha256 of the patch series applied on top). - `C:/tmp/profgen/causal/review_causal_364.md:236`

### 3. Wake vs Repoll (owner note 2) - `C:/tmp/profgen/causal/review_causal_364.md:242`

The draft's per-future `awaiting(slot, future)` wrapper cannot separate wake from re-poll, and
cannot even attribute a wake to the future that will be re-polled: - `C:/tmp/profgen/causal/review_causal_364.md:244`

- Every await in the loop is a `tokio::select!` arm receiving the *same* task waker
  (`app.rs:3337-3344`, `serve.rs:964-977`). One waker per direction is stored by tokio IO, so the
  watch read and the loop read register the same task waker. - `C:/tmp/profgen/causal/review_causal_364.md:247`

- A wake from a timer or from another arm re-polls the task without this future's waker firing. - `C:/tmp/profgen/causal/review_causal_364.md:250`

- Wake can happen during poll (tokio's coop budget self-wakes and returns Pending), can happen
  multiple times, and can happen after cancellation (a dropped `select!` arm). - `C:/tmp/profgen/causal/review_causal_364.md:251`

The only well-defined split is at **task granularity**: - `C:/tmp/profgen/causal/review_causal_364.md:254`

    W = W_wake + W_repoll
    W_wake  = waker invocation - Pending return   (taken on the reactor thread)
    W_repoll= next poll entry - waker invocation  (taken on the executing worker) - `C:/tmp/profgen/causal/review_causal_364.md:256`

with these pre-registered rules, each with its own counter: - `C:/tmp/profgen/causal/review_causal_364.md:260`

- first wake since Pending only; later wakes increment `extra_wakes` and never move the timestamp; - `C:/tmp/profgen/causal/review_causal_364.md:262`

- `wake_ts < pending_ts` (wake during poll): `W_wake = 0`, `W_repoll = entry - pending_ts`,
  increment `wake_before_pending`; the existing published timestamp is re-checked by CAS; - `C:/tmp/profgen/causal/review_causal_364.md:263`

- `entry with pending set and no wake observed`: charge the whole interval to W_wake and increment
  `repoll_without_wake`; do not estimate a run-queue part; - `C:/tmp/profgen/causal/review_causal_364.md:265`

- cancellation: the wrapper's waker state is Arc-held and forwards to a cloned task waker after
  drop; count `cancelled_pending`; charge nothing; - `C:/tmp/profgen/causal/review_causal_364.md:267`

- label timer-driven wakes separately from readiness-driven ones, and attribute re-poll to the
  task whose waker fired (last-pending slot is a label, not an identity); - `C:/tmp/profgen/causal/review_causal_364.md:269`

- wall clocks: QPC/`Instant` for all wall quantities; rdtsc only for TSC segment ratios, never
  across threads without a measured skew gate; - `C:/tmp/profgen/causal/review_causal_364.md:271`

- a phase-0 cross-core skew measurement (two pinned threads, barrier, 10^6 paired reads) must
  report a skew below a stated fraction of the smallest reported wake interval. - `C:/tmp/profgen/causal/review_causal_364.md:273`

**On this shape**, W_in is structurally zero (B1), so the split is meaningful only for the
pre-window read wait and for a connection-level bracket. Splitting W therefore *adds* two
quantities and two clocks to a partition that does not yet close; it must not be frozen before
the ruler gate passes. - `C:/tmp/profgen/causal/review_causal_364.md:276`

### 4. Row arithmetic (owner note 3) - `C:/tmp/profgen/causal/review_causal_364.md:283`

Both numbers the owner saw are real; the draft prints only one. - `C:/tmp/profgen/causal/review_causal_364.md:285`

| quantity | recorded | usable | - `C:/tmp/profgen/causal/review_causal_364.md:287`

|---|---|---| - `C:/tmp/profgen/causal/review_causal_364.md:288`

| S1 (J0 c8, J0 c64, J1 c64, J2 c64; 12 rows/rep x 36) | 432 | 432 | - `C:/tmp/profgen/causal/review_causal_364.md:289`

| S2 (J0/J3, 18 sub-blocks x 5 reps x 3 arms = 270 rows, 15 rows/sub-block) | 270 | 216 | - `C:/tmp/profgen/causal/review_causal_364.md:290`

| S3 (J0/J4, same structure) | 270 | 216 | - `C:/tmp/profgen/causal/review_causal_364.md:291`

| internal (6 groups x 12 reps + 12 probe-off) | 84 | 84 | - `C:/tmp/profgen/causal/review_causal_364.md:292`

| **total** | **1,056** | **948** | - `C:/tmp/profgen/causal/review_causal_364.md:293`

- **972** = clean rows *recorded* (432 + 270 + 270); it excludes the 84 internal rows. - `C:/tmp/profgen/causal/review_causal_364.md:295`

- **948** = *usable* total (432 + 216 + 216 + 84); it excludes the 54 warm-up rows (18 per S2 and
  S3). - `C:/tmp/profgen/causal/review_causal_364.md:296`

- Section 10's label "972 clean + 84 internal" is arithmetically right for *recorded* rows, but
  the paragraph around it calls the total usable; that is the conflict. - `C:/tmp/profgen/causal/review_causal_364.md:298`

Second count defect: "9 alternating sub-blocks of 5 reps each" cannot produce 270 recorded /
216 usable / 18 restarts. Those totals require **18 sub-blocks total (9 per setting)**. As
written the schedule can be executed as 9 sub-blocks total -> 135 recorded, 108 usable, n = 4 per
setting, and half the stated time. - `C:/tmp/profgen/causal/review_causal_364.md:301`

Time: 1,056 x 9.4-9.5 s = 2:45-2:47, plus ~20 min pilots and 18 restarts (~5-9 min) =
**3:10-3:20**. The current "~3 h 10 min" is right only because it prices all 1,056 rows; the
table must show the components. If J1-c8 is added to fix F1, S1 becomes 540 rows (~85 min). - `C:/tmp/profgen/causal/review_causal_364.md:306`

### As written, it is false - `C:/tmp/profgen/causal/review_causal_364.md:314`

Counterexample paths, all counted in the real loop: - `C:/tmp/profgen/causal/review_causal_364.md:316`

1. **The read wait is outside L but inside the draft's W.** The window opens at the parse attempt;
   the delivering read is `app.rs:3337-3344`. A W charged from that read's Pending is not inside
   L. - `C:/tmp/profgen/causal/review_causal_364.md:318`

2. **K is inside P/T.** A window-level segment that spans `poll_write` measures the same cycles
   that `io_sample` charges to K; the child subtraction is wall-only (`lib.rs:358,382,390`). - `C:/tmp/profgen/causal/review_causal_364.md:321`

3. **T is partly outside L.** The flush returns at `app.rs:4333`; `split_to` (`:3179`), the buffer
   reset (`:3188-3192`) and the latch resets (`:3210-3217`) run after it. - `C:/tmp/profgen/causal/review_causal_364.md:323`

4. **A multi-read head has an unclassified in-window read.** Its wall is W_in, its cycles are in no
   bucket; `K_watch` has no equation entry. - `C:/tmp/profgen/causal/review_causal_364.md:325`

5. **`eps` is algebraic.** If L is the enclosing scope and the components are its segments, eps is
   zero by construction; a suspension hidden in a "sync" segment appears in `R_in`, not eps, so
   the 0.5% eps gate cannot detect the failure it exists for. The detector must be structural
   (unmatched Pending, desync, handler polls) plus an independent L. - `C:/tmp/profgen/causal/review_causal_364.md:327`

### Corrected construction (to be proved by a ruler gate) - `C:/tmp/profgen/causal/review_causal_364.md:332`

Use one clock family for the partition: - `C:/tmp/profgen/causal/review_causal_364.md:334`

    L = S_parse + S_route + S_handler + S_serialize + S_write + S_tail + W_in + eps - `C:/tmp/profgen/causal/review_causal_364.md:336`

- `S_*` are wall (TSC/QPC) intervals between checkpoints that lie inside L; no cycles, no QTC. - `C:/tmp/profgen/causal/review_causal_364.md:338`

- `W_in` is the task-level suspension inside L (zero on this shape; split into wake/repoll when
  nonzero). - `C:/tmp/profgen/causal/review_causal_364.md:339`

- `W_pre`, `K_pre`, `T_tail` are reported beside L, never inside it. - `C:/tmp/profgen/causal/review_causal_364.md:341`

- The bracket closes after the tail (or T_tail is beside L); every exit path has a named close
  point (`ClientGone`, write failure, `Answered::Close`, WS handshake, 100-continue). - `C:/tmp/profgen/causal/review_causal_364.md:342`

- `eps` is measured against an *independent* L (QPC taken outside the TSC scope stack), not
  against the sum of the components. - `C:/tmp/profgen/causal/review_causal_364.md:344`

The proof obligations: segments are disjoint by construction (one open token per task at a time);
the task is either in exactly one segment or suspended; no segment is charged twice; the ruler
gate recovers known injected amounts in each bucket and no other. - `C:/tmp/profgen/causal/review_causal_364.md:347`

### 6. Proposed v2 (not frozen) - `C:/tmp/profgen/causal/review_causal_364.md:353`

1. **Ruler phase first (~1 h, no result claims).** QTC validity test; if it fails (expected),
   remove QTC from the partition. Rebuild the probe around a task-level wrapper and wall-only
   segments. Pass the gate set in section 7. A block that cannot pass it is not run. - `C:/tmp/profgen/causal/review_causal_364.md:355`

2. **Window.** All-wall, task-level partition as in section 5. Add the pre-window ledger
   (`W_pre`: client send -> server parse, paired by peer port/ordinal; both processes are ours,
   QPC on one host) and the post-window interval (flush -> client receive), reported beside L.
   The frozen generator is not modified; the new generator is a new file in `C:/tmp/profgen/causal/`
   and must pass byte/schedule equivalence on J0's exact arguments. - `C:/tmp/profgen/causal/review_causal_364.md:358`

3. **Interventions.** Drop J1 (too weak, undefined check) and J2 (null by construction). Keep J3
   at a feasible rate (800-1000 req/s, applied to J0 and J3 in S2, labelled a separate regime) and
   J4 with a direct manipulation check and numeric signatures. The write/socket channel is the
   dominant measured term; the only allowed lever that can move it *differentially* is a
   measurement-build variant (the owner's track #365 byte-writer A/B). Include it only with the
   owner's explicit approval; otherwise the write channel is measured but not causally tested, and
   the report says so rather than inventing a mechanism. - `C:/tmp/profgen/causal/review_causal_364.md:363`

4. **Families.** F1: p50/cpu/switch/fault for J3 and J4 (K = 8, a' = 0.00625). F2: the wall
   segments plus W_wake/W_repoll, K included, for J3/J4 (12-14 quantities), with the 8 separation
   decisions in a pre-registered family. Internal groups at the same pairing as the clean arms, or
   a session-drift null added to bar_mix. - `C:/tmp/profgen/causal/review_causal_364.md:370`

5. **n.** A null-contrast pilot (J0 vs J0 at the real pairing spacing, ~30 rows, ~5 min) fixes
   bar_g and bar_Q before n is chosen. Pre-registered rule: if the pilot bar <= 0.5 x the phase's
   own J0 gap, n = 36; otherwise n ~= 60 or the phase declares a larger-effect resolution. No
   optional stopping. - `C:/tmp/profgen/causal/review_causal_364.md:374`

6. **Adjusted cost.** S1 216 rows (~34 min) + S2 270/216 (~45 min + restarts) + S3 270/216
   (~45 min) + internal 48-84 (~8-13 min) + ruler ~60 min + pilots ~20 min = **~3:00-3:30**,
   similar to the current estimate, with the ruler phase replacing the two broken conditions. - `C:/tmp/profgen/causal/review_causal_364.md:378`

### 7. Ruler-first gate set (replaces P0-1..P0-6) - `C:/tmp/profgen/causal/review_causal_364.md:384`

Each is pass/fail; a failed gate stays failed and stops the phase. - `C:/tmp/profgen/causal/review_causal_364.md:386`

1. **Wire identity** - bytes and 24,000 completions, 0 failed, 0 mismatch, exit 0. - `C:/tmp/profgen/causal/review_causal_364.md:388`

2. **Export/instrumentation identity** - same commit/diff at export; sha256 of the patch series,
   probe crate and every tool. - `C:/tmp/profgen/causal/review_causal_364.md:389`

3. **Partition recovery** - known 3/2/4/50/7 us injected into P, K, T, W_in, R_pre (or the v2
   buckets) simultaneously; each recovered within +/-(2% + 200 ns), eps <= 0.5%. - `C:/tmp/profgen/causal/review_causal_364.md:391`

4. **Known execution** - a 200 us spin reads back within 5%; `wall - cycles` reads ~0 during it. - `C:/tmp/profgen/causal/review_causal_364.md:393`

5. **Known zero** - an always-Ready inner future reports W = 0 exactly and L = P exactly. - `C:/tmp/profgen/causal/review_causal_364.md:394`

6. **Wake/repoll split** - a future woken after a known 200 us and then blocked behind a pinned
   busy thread for a known 2 ms reports both halves within 5%. - `C:/tmp/profgen/causal/review_causal_364.md:395`

7. **Double wake / wake-before-Pending / cancellation** - one charge per Pending; counters as
   specified; no charge for a cancelled pending. - `C:/tmp/profgen/causal/review_causal_364.md:397`

8. **Migration** - a task that yields to another worker produces the same component sum; counted
   desync. - `C:/tmp/profgen/causal/review_causal_364.md:399`

9. **Cross-core skew** - two pinned threads, 10^6 paired reads, skew below the stated fraction of
   the smallest W. - `C:/tmp/profgen/causal/review_causal_364.md:401`

10. **Structural gate** - desync = 0 per row; unmatched Pending = 0; handler polls = 1; reads
    inside the window counted; every exit path labelled. - `C:/tmp/profgen/causal/review_causal_364.md:403`

11. **Probe-off** - exactly zero for every new counter; byte-identical wire trace; a deterministic
    poll-order trace (1 request, 2 keep-alive, 1 pipelined pair) compared sequence by sequence. - `C:/tmp/profgen/causal/review_causal_364.md:405`

12. **Instrumented-vs-clean equivalence** - the instrumented tree's own J0-vs-Actix d reproduces
    the clean d within its bar, probe-off and probe-on. - `C:/tmp/profgen/causal/review_causal_364.md:407`

13. **Null-contrast pilot** - J0 vs J0 at the real pairing spacing; fixes bar_g/bar_Q. - `C:/tmp/profgen/causal/review_causal_364.md:409`

## 8. What remains open (owner decisions) - `C:/tmp/profgen/causal/review_causal_364.md:413`

1. **Pre-window ledger**: add it (recommended; without it the likely carrier is outside every
   measured window) or keep a server-window-only phase and accept that W is structurally zero. - `C:/tmp/profgen/causal/review_causal_364.md:415`

2. **Write-path intervention**: authorize the #365 byte-writer measurement build as this phase's
   one processing/write lever (recommended, otherwise the dominant term is measured but not
   causally tested), or keep the phase to scheduling-only interventions. - `C:/tmp/profgen/causal/review_causal_364.md:417`

3. **Scope of the phase**: drop J1 and J2 (recommended) or replace them. - `C:/tmp/profgen/causal/review_causal_364.md:420`

4. **n**: fixed by the null-contrast pilot rule in section 6.5, not by preference. - `C:/tmp/profgen/causal/review_causal_364.md:421`

### 9. What this review did not establish - `C:/tmp/profgen/causal/review_causal_364.md:423`

- It did not run any experiment or produce any performance number. - `C:/tmp/profgen/causal/review_causal_364.md:425`

- It did not prove that the gap lives in any particular component; it proved that the current
  design cannot tell. - `C:/tmp/profgen/causal/review_causal_364.md:426`

- The six owner notes were mapped from the message text; if any earlier note is not represented
  above, it should be pasted and will be mapped before v2 is frozen. - `C:/tmp/profgen/causal/review_causal_364.md:428`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Independent review of `design_causal_364.md` - consolidated report | 1 | 11 |
| 0. The six owner notes, mapped | 20 | 12 |
| 1. Verdict | 37 | 10 |
| 2. Confirmed blockers | 54 | 0 |
| B1. The window excludes the only suspension; W is structurally zero inside L (BLOCKER) | 56 | 15 |
| B2. W as defined charges the next request's inter-arrival (BLOCKER) | 77 | 7 |
| B3. `QueryThreadCycleTime` is not a usable ruler on this box (BLOCKER) | 88 | 14 |
| B4. The calibration label is wrong in the artifact (BLOCKER for E) | 108 | 7 |
| B5. The partition double-counts K inside P/T and puts part of T outside L (BLOCKER) | 119 | 13 |
| B6. The dominant measured term is the socket write, and the tested family excludes it (BLOCKER) | 136 | 12 |
| B7. J3 at 3000 req/s on one worker cannot pass G1 (BLOCKER) | 154 | 9 |
| B8. J1, J2 and J4 (BLOCKER / SHOULD-FIX) | 167 | 14 |
| B9. Family and capability arithmetic are wrong (BLOCKER) | 184 | 13 |
| B10. The phase-0 set does not prove the tools can answer the question (BLOCKER) | 201 | 12 |
| B11. The overhead gate is dimensioned against the gap (SHOULD-FIX) | 220 | 5 |
| B12. The artifact list cannot produce the instrumented tree (SHOULD-FIX) | 229 | 7 |
| 3. Wake vs Repoll (owner note 2) | 242 | 30 |
| 4. Row arithmetic (owner note 3) | 283 | 20 |
| 5. Non-overlap proof (owner note 4) | 312 | 0 |
| As written, it is false | 314 | 14 |
| Corrected construction (to be proved by a ruler gate) | 332 | 13 |
| 6. Proposed v2 (not frozen) | 353 | 26 |
| 7. Ruler-first gate set (replaces P0-1..P0-6) | 384 | 23 |
| 8. What remains open (owner decisions) | 413 | 7 |
| 9. What this review did not establish | 423 | 5 |

per-file cap: 577 quoted decision lines

