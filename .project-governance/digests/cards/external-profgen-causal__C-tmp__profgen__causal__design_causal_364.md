# Causal phase #364 - pre-registration (DRAFT, not frozen)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/design_causal_364.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 30.9 KiB, 502 line(s), sha256 `5b6d1c6c4d28`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- Status: draft for independent review. Nothing here is measured, and nothing may be measured until (a) the review's confirmed fixes are applied, (b) this file and every tool it names are frozen with their SHA-256 recorded, and (c) the owner gives the execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364.md:3`

## Headings

- ### Phase-0 gates (must pass before any measurement row)
- ## 5. Interventions, each one variable
- ## 6. Layout, estimator, gates
- ### 6.1 Sessions and blocks
- ### 6.2 n
- ### 6.3 Clean-arm quantities
- ### 6.4 Internal quantities and their family
- ### 6.5 Co-movement test (the causal step)
- ### 6.6 Gates
- ## 7. Invalidation rules
- ## 8. Pre-registered reading of each outcome
- ## 9. What this design cannot prove
- ## 10. Cost, and what must exist before row 1
- ## 11. What the review must attack

## Key lines (verbatim)

- [decision] Status: draft for independent review. Nothing here is measured, and nothing may be measured until (a) the review's confirmed fixes are applied, (b) this file and every tool it names are frozen with their SHA-256 recorded, and (c) the owner gives the execution order. Every run is owner-run; every figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364.md:3`
- [decision] Constraint checklist (owner ruling, 2026-11-16): - `C:/tmp/profgen/causal/design_causal_364.md:13`
- [decision] No production-code change. The repository is read, never written. Every instrumented copy lives in `C:/tmp/aether-causal/`, exported from the same commit the clean arms are built from. - `C:/tmp/profgen/causal/design_causal_364.md:15`
- [number] Paired block, 36 reps, 3000 req/s x 8 s, 24,000 req/row, workers 8, port 3901, arms `aether` / `actix` / `aether_self`, shapes c8 and c64. 221 raw rows, 216 valid, 36/36 reps, identity unchanged, report `pair_noise/report_noise.txt` sha256 `5016e285...`. - `C:/tmp/profgen/causal/design_causal_364.md:31`
- [number] G5 priced both mechanism channels with the largest observed unit price and excluded them as carriers of a CPU difference of the observed size: switches <= 0.575 us/req (c8) and <= 0.933 (c64) at 5.4705 us per switch; faults <= 0.012 and <= 0.028 us/req at 1.8144 us per fault. Null gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460 of 0.50). Drift shares: p50 66.1% / 84.5%, CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% / 8.8%. - `C:/tmp/profgen/causal/design_causal_364.md:46`
- [decision] What that leaves is narrower than it looks, and the narrowness must be stated exactly: - `C:/tmp/profgen/causal/design_causal_364.md:52`
- [number] Context switches are *events*, and G5 prices the events. 0.13 extra switches per request at 5.47 us each is 0.71 us/req. The switch-count channel cannot carry the gap either. - `C:/tmp/profgen/causal/design_causal_364.md:55`
- [verdict] P0-1 wire confirm: instrumented Aether answers the same route with the same 20-byte body, byte for byte; the frozen generator completes 24,000 with 0 failed, 0 mismatch, exit 0. - `C:/tmp/profgen/causal/design_causal_364.md:217`
- [number] P0-4 overhead (6 paired reps, c64, probe off/on): p50 inflation <= 25% of the baseline gap at c64 (46.9 us). If larger, internal *share* statements are labelled directional-only; the intervention contrasts survive because the instrumentation is identical across conditions, and the report says which mode applies. - `C:/tmp/profgen/causal/design_causal_364.md:222`
- [verdict] **G1 row validity**: exit 0, completed equal to rate x duration, failed 0, mismatch 0, stderr empty, banner workers equal to the condition's, achieved within +/-2%. One retry per rep in the same slot; a second failure halts the block with a reason. - `C:/tmp/profgen/causal/design_causal_364.md:386`

## Decision coverage (verbatim)

### Causal phase #364 - pre-registration (DRAFT, not frozen) - `C:/tmp/profgen/causal/design_causal_364.md:1`

Status: draft for independent review. Nothing here is measured, and nothing may be measured until
(a) the review's confirmed fixes are applied, (b) this file and every tool it names are frozen with
their SHA-256 recorded, and (c) the owner gives the execution order. Every run is owner-run; every
figure this document predicts is a capability statement, never a result. - `C:/tmp/profgen/causal/design_causal_364.md:3`

Scope: the phase-4 question that follows the completed noise-control block. That block established
that the p50 gap is real and paired-clean; it did not establish a mechanism. This design asks which
measured component of Aether's own request window responds when an intervention moves the gap, and
what the data can and cannot license. It does not look for a story that fits. - `C:/tmp/profgen/causal/design_causal_364.md:8`

Constraint checklist (owner ruling, 2026-11-16): - `C:/tmp/profgen/causal/design_causal_364.md:13`

1. No production-code change. The repository is read, never written. Every instrumented copy lives
   in `C:/tmp/aether-causal/`, exported from the same commit the clean arms are built from. - `C:/tmp/profgen/causal/design_causal_364.md:15`

2. The previous round's files and frozen tools are untouched. `C:/tmp/profgen/pair_noise/` and the
   seven frozen tools around it are read-only inputs to this design; the new work lives in
   `C:/tmp/profgen/causal/` under new names. - `C:/tmp/profgen/causal/design_causal_364.md:17`

3. Hypotheses, bounds and invalidation rules are fixed below, before row 1. - `C:/tmp/profgen/causal/design_causal_364.md:20`

4. Each intervention changes exactly one thing, and its manipulation is checked. - `C:/tmp/profgen/causal/design_causal_364.md:21`

5. `aether_self` (the same bytes as `aether`) and Actix are present in every rep of every
   condition. - `C:/tmp/profgen/causal/design_causal_364.md:22`

6. No sum of overlapping times is reported as an independent cost; section 3 fixes the partition
   and section 6 the closure gate. - `C:/tmp/profgen/causal/design_causal_364.md:24`

### 1. What the completed block established, and what it left open - `C:/tmp/profgen/causal/design_causal_364.md:29`

Paired block, 36 reps, 3000 req/s x 8 s, 24,000 req/row, workers 8, port 3901, arms
`aether` / `actix` / `aether_self`, shapes c8 and c64. 221 raw rows, 216 valid, 36/36 reps,
identity unchanged, report `pair_noise/report_noise.txt` sha256 `5016e285...`. - `C:/tmp/profgen/causal/design_causal_364.md:31`

| shape | metric | mean d | bar | median | sign+ | verdict | - `C:/tmp/profgen/causal/design_causal_364.md:35`

|---|---|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364.md:36`

| c8 | p50 us | 101.1 | 57.0 | 80.0 | 30/36 | RESOLVED+ | - `C:/tmp/profgen/causal/design_causal_364.md:37`

| c8 | cpu us/req | 9.39 | 39.48 | -2.60 | 17/36 | NOT RESOLVED | - `C:/tmp/profgen/causal/design_causal_364.md:38`

| c8 | switch/req | 0.0609 | 0.0443 | 0.0484 | 28/36 | RESOLVED+ | - `C:/tmp/profgen/causal/design_causal_364.md:39`

| c8 | fault/req | -0.0055 | 0.0012 | -0.0062 | 0/36 | RESOLVED- | - `C:/tmp/profgen/causal/design_causal_364.md:40`

| c64 | p50 us | 187.8 | 74.7 | 173.5 | 34/36 | RESOLVED+ | - `C:/tmp/profgen/causal/design_causal_364.md:41`

| c64 | cpu us/req | -2.42 | 35.66 | -7.49 | 16/36 | NOT RESOLVED | - `C:/tmp/profgen/causal/design_causal_364.md:42`

| c64 | switch/req | 0.1298 | 0.0409 | 0.1243 | 35/36 | RESOLVED+ | - `C:/tmp/profgen/causal/design_causal_364.md:43`

| c64 | fault/req | 0.0142 | 0.0014 | 0.0141 | 36/36 | RESOLVED+ | - `C:/tmp/profgen/causal/design_causal_364.md:44`

G5 priced both mechanism channels with the largest observed unit price and excluded them as
carriers of a CPU difference of the observed size: switches <= 0.575 us/req (c8) and <= 0.933
(c64) at 5.4705 us per switch; faults <= 0.012 and <= 0.028 us/req at 1.8144 us per fault. Null
gate 8/8 VALID (worst |nbar|/bar = c64 p50, 0.460 of 0.50). Drift shares: p50 66.1% / 84.5%,
CPU 42.0% / 71.0%, switch 81.4% / 71.3%, fault 10.7% / 8.8%. - `C:/tmp/profgen/causal/design_causal_364.md:46`

What that leaves is narrower than it looks, and the narrowness must be stated exactly: - `C:/tmp/profgen/causal/design_causal_364.md:52`

* Page faults are bounded at <= 0.03 us/req on both shapes. They cannot carry a 101-188 us gap. - `C:/tmp/profgen/causal/design_causal_364.md:54`

* Context switches are *events*, and G5 prices the events. 0.13 extra switches per request at
  5.47 us each is 0.71 us/req. The switch-count channel cannot carry the gap either. - `C:/tmp/profgen/causal/design_causal_364.md:55`

* G5 does not price the *time spent between* two switches. One extra switch can sit next to a
  180 us dwell in a wait state, and this bound would not see it. - `C:/tmp/profgen/causal/design_causal_364.md:57`

* CPU/req is NOT RESOLVED with bars of 35.5-39.5 us. This is a statement about the ruler's
  resolution, not an upper bound on the true execution difference: an execution differential of
  100 us could be present and this measurement could not tell it from zero. It must never be
  quoted as "CPU is equal". - `C:/tmp/profgen/causal/design_causal_364.md:59`

* The arm-level p50 contrast is external and stays external. Nothing measured inside Aether can
  be subtracted from Actix's latency, because Actix cannot be instrumented with this probe. - `C:/tmp/profgen/causal/design_causal_364.md:63`

So the live candidates entering this phase are exactly two, plus one that needs re-definition:
off-CPU time whose duration no count-based bound prices (W), execution work whose total CPU
difference this box cannot resolve (P), and rescheduling re-defined as *dwell*, not as events (R). - `C:/tmp/profgen/causal/design_causal_364.md:66`

### 1.1 Scope fact that narrows the arm - `C:/tmp/profgen/causal/design_causal_364.md:70`

The comparison arm is `framework/benchmarks/comparators/aether_arm`, which calls
`AetherApp::run` without `with_scheduling`. The adaptive scheduling layer is opt-in
(`aether/src/app.rs:2310`), so the measured arm has no admission window and no scheduler queue.
This design therefore says nothing about the scheduler; that question lives on its own track.
The measured loop is the inline HTTP/1.1 connection loop in `aether/src/app.rs` (read at :3342,
dispatch at :2778 and :2957, response serialize + `write_all` + `flush` at :4309-:4333,
`split_to` at :3122 and :3179), with the shared core at `aether/src/serve.rs:287`. - `C:/tmp/profgen/causal/design_causal_364.md:72`

### 2. Question and identification - `C:/tmp/profgen/causal/design_causal_364.md:82`

1. For Aether, a per-request partition of the server-side request window into execution, suspension
   gaps, and preemption, that closes to the window length (section 3). - `C:/tmp/profgen/causal/design_causal_364.md:95`

2. For the pair, the change in the gap under a one-variable intervention, with a paired null
   (section 6). - `C:/tmp/profgen/causal/design_causal_364.md:97`

3. The co-movement of (1) and (2): whether the gap's response to the intervention is consistent
   with the execution component's response or the suspension component's response, at
   pre-registered thresholds (section 6.5). - `C:/tmp/profgen/causal/design_causal_364.md:99`

The inference is *intervention consistency*, not proof of causation. Its strength comes from
repeating it over independent manipulations that act on different components. Its weakness is that
a component can move for a reason unrelated to the gap; the interpretation table (section 8) is
written to make that outcome readable instead of hiding it. - `C:/tmp/profgen/causal/design_causal_364.md:103`

### 3. Operational definitions, and the no-overlap partition - `C:/tmp/profgen/causal/design_causal_364.md:110`

Per request, inside the connection task, define the **window** L as the wall time from the first
head-parse attempt for that request (whether the bytes came from a fresh read or were already
pipelined in the buffer) to the moment the final response flush returns. The load generator's
latency is *not* this quantity: it includes the client, the network, the IOCP delivery and the
server's own wake-up, all of which happen before the window opens. L is the server's view and is
only measured on the instrumented tree. - `C:/tmp/profgen/causal/design_causal_364.md:112`

Two consequences the report must carry: - `C:/tmp/profgen/causal/design_causal_364.md:119`

- The head parse is inside the window (it is part of P), but the read call that delivered the
  bytes is outside it. Transport execution for that read is reported as `K_pre` (per delivered
  request) beside the window, never folded into L. - `C:/tmp/profgen/causal/design_causal_364.md:120`

- An interval the client observes is outside every server-side quantity here. If the gap lives
  there, this design can flag the outcome (section 8, third row) but cannot localise it further. - `C:/tmp/profgen/causal/design_causal_364.md:123`

The task is, at every instant inside the window, either executing or off-CPU. Therefore - `C:/tmp/profgen/causal/design_causal_364.md:126`

    L = E + O                                   (exact, per request; E = execution, O = off-CPU) - `C:/tmp/profgen/causal/design_causal_364.md:128`

and each side is partitioned by disjoint spans: - `C:/tmp/profgen/causal/design_causal_364.md:130`

    E = P + K + T
      P  request path execution: parse, route, response serialization, body copy, handler.
         Priced in thread cycles between checkpoints inside synchronous functions.
      K  execution inside transport poll_read / poll_write / flush calls: the syscalls and the
         copying the kernel does on this thread. Priced in thread cycles, per call. `K_in` is
         inside the window (the response writes); `K_pre` is the read that delivered the request
         bytes and is reported per request beside the window, not inside L.
      T  loop and tail execution outside P and K: buffer advance, arena reset, dispatch
         plumbing, task bookkeeping. Priced in thread cycles between window-level checkpoints. - `C:/tmp/profgen/causal/design_causal_364.md:132`

    O = W + R_in + eps
      W  suspension gaps: for every await whose poll returned Pending, the wall time from that
         return to the next entry into the same future's poll. Priced in wall time, per slot.
         W bundles "waiting for the event" and "run queue delay after the event"; the probe
         cannot see the boundary between them, and the design never calls W "kernel wait".
      R_in  preemption while runnable: within each synchronous segment,
         wall - thread cycles. Disjoint from P by construction (P is the cycles, R_in the rest).
      eps  the closure residual; every wall ns not attributed above. - `C:/tmp/profgen/causal/design_causal_364.md:142`

    L = P + K + T + W + R_in + eps             (the closure identity) - `C:/tmp/profgen/causal/design_causal_364.md:151`

Rules that make the sum legitimate rather than a pile of overlapping numbers: - `C:/tmp/profgen/causal/design_causal_364.md:153`

- No synchronous segment contains an await. Any segment whose wall-minus-cycles exceeds 5 us is
  flagged as *suspected unrecorded suspension*; the flagged share is gated (section 6, G6). - `C:/tmp/profgen/causal/design_causal_364.md:155`

- W is measured with a future wrapper that carries its own Pending timestamp. The tokio task may
  migrate between worker threads, so the timestamp cannot be thread-local; it travels with the
  future. A gap is charged to the slot of the future that was polled, not to a thread. - `C:/tmp/profgen/causal/design_causal_364.md:157`

- Events are never added to durations. Switch counts and fault counts are reported as counts with
  their priced bound; W, R_in, P, K, T are durations. The report has no column that mixes them. - `C:/tmp/profgen/causal/design_causal_364.md:160`

- Cycles are converted to ns with the probe's own calibration (`tsc_per_ns`), measured once before
  and once after each session; the two must agree within 1% or the session is INVALID. - `C:/tmp/profgen/causal/design_causal_364.md:162`

- The report never writes "the gap is A us of waiting plus B us of processing". It writes the
  shares of L, the closure residual, and the intervention contrasts, each labelled. - `C:/tmp/profgen/causal/design_causal_364.md:164`

### 4. Instrumentation (probe v2), built and gated before any measurement - `C:/tmp/profgen/causal/design_causal_364.md:169`

New in v2, all in the exported tree only: - `C:/tmp/profgen/causal/design_causal_364.md:176`

1. `awaiting(slot, future)` - a wrapper future used at each request-path await. On poll: if a
   pending timestamp is set, charge `now - pending` to `W[slot]` and to the open window; if the
   inner future returns Pending, set it. Slots: 0 read, 1 `write_all`, 2 `flush`, 3 100-continue,
   4 drain/close. (Accept and the timeout wrappers are not request-path slots.) - `C:/tmp/profgen/causal/design_causal_364.md:178`

2. `req_begin()` / `ReqGuard` - opens at the first head-parse attempt for the request and closes
   when the response flush returns (or on the error paths that write and close). Records wall,
   thread cycles, and per-request histograms of L, E and W (12 log buckets, so the *median*
   request's split is reportable, not just the mean). Asserts no nesting: the connection loop is
   sequential per connection. - `C:/tmp/profgen/causal/design_causal_364.md:182`

3. Per-checkpoint thread cycles in the line capture, so each line segment yields both execution
   (cycles) and preemption (wall - cycles). If the measured overhead of a `cpu_now()` per
   checkpoint exceeds the gate below, the pre-registered fallback is: R_in at function
   entry/exit and window level only, recorded in the frozen file before row 1. The fallback is
   chosen by the measurement, not by the data. - `C:/tmp/profgen/causal/design_causal_364.md:187`

4. Window-level checkpoints in the connection loop: head-parse start/end, dispatch start, handler
   return, serialize start/end, `write_all` start/end, `flush` start/end, `split_to`, buffer
   reset. These are the loop analogue of the existing three-function line capture and are the
   deliverable #364 names. - `C:/tmp/profgen/causal/design_causal_364.md:192`

5. A `probe-off` mode on the *same binary* (all counters gated off by one atomic load), so the
   instrumentation's own cost is priced by paired probe-off/probe-on reps. - `C:/tmp/profgen/causal/design_causal_364.md:196`

6. A dump format v2 with explicit headers: per slot and per window, counts, wall ns, cycle ns,
   maxima, histograms, closure residual, calibration before/after. - `C:/tmp/profgen/causal/design_causal_364.md:198`

### 4.1 Two facts about this loop that the partition depends on - `C:/tmp/profgen/causal/design_causal_364.md:201`

- `ServiceCore::dispatch` is `async` (`aether/src/serve.rs:875`) and polls the handler inline
  inside a `poll_fn` select. For the measured route the handler is synchronous, so dispatch
  returns Ready on its first poll and does not suspend. The window therefore has no handler
  suspension; its O is the write/flush awaits (normally zero-length) plus preemption. If a future
  change made the route async, the dispatch await gets a W slot and the flagged-segment gate
  catches any segment that tried to span it. - `C:/tmp/profgen/causal/design_causal_364.md:203`

- While dispatch runs, the loop also polls `PeerWatch::poll_gone`, which calls `poll_read` with a
  1 KiB scratch buffer (`aether/src/serve.rs:200`). That read is transport execution inside the
  window: it lands in K, and its per-request call count must be reported (`K_watch`) so a reader
  can see that K is not only the response write. A Pending return there does not suspend the task
  while the handler is ready on the same poll. - `C:/tmp/profgen/causal/design_causal_364.md:209`

### Phase-0 gates (must pass before any measurement row) - `C:/tmp/profgen/causal/design_causal_364.md:215`

- P0-1 wire confirm: instrumented Aether answers the same route with the same 20-byte body,
  byte for byte; the frozen generator completes 24,000 with 0 failed, 0 mismatch, exit 0. - `C:/tmp/profgen/causal/design_causal_364.md:217`

- P0-2 identity: the exported tree's diff hash equals the clean arms' commit diff; the probe
  crate hash and every tool hash are recorded in the frozen manifest. - `C:/tmp/profgen/causal/design_causal_364.md:219`

- P0-3 closure pilot (3 reps, c64): mean |eps| / L <= 0.5%; flagged-segment share <= 0.1%. - `C:/tmp/profgen/causal/design_causal_364.md:221`

- P0-4 overhead (6 paired reps, c64, probe off/on): p50 inflation <= 25% of the baseline gap at
  c64 (46.9 us). If larger, internal *share* statements are labelled directional-only; the
  intervention contrasts survive because the instrumentation is identical across conditions, and
  the report says which mode applies. - `C:/tmp/profgen/causal/design_causal_364.md:222`

- P0-5 no behaviour change: probe-off and probe-on runs produce identical completed/failed/
  mismatch and identical bodies; the wrapper does not alter poll order (check by request count
  and by `ok/pending` ratios within their pre-pilot band). - `C:/tmp/profgen/causal/design_causal_364.md:226`

- P0-6 the ruler is measured: (a) probe unit tests that a wrapped future returning Pending then
  Ready after a known 5 ms reads back 5 ms +/- 1%; (b) a *separate sensitivity build* with an
  env-gated 20 us sleep injected at one known loop checkpoint must report it at that checkpoint
  within +/- 10%. The sensitivity build is hashed and is never the measurement binary. - `C:/tmp/profgen/causal/design_causal_364.md:229`

If any phase-0 gate fails: stop, record, do not measure. A failed gate stays failed. - `C:/tmp/profgen/causal/design_causal_364.md:234`

### 5. Interventions, each one variable - `C:/tmp/profgen/causal/design_causal_364.md:238`

Every intervention applies identically to all three arms in its condition. Server configuration
changes only the worker count (J3); nothing in the product's source is touched. - `C:/tmp/profgen/causal/design_causal_364.md:240`

| id | variable | levels | primary component it acts on | manipulation check | - `C:/tmp/profgen/causal/design_causal_364.md:243`

|---|---|---|---|---| - `C:/tmp/profgen/causal/design_causal_364.md:244`

| J0 | none (reference) | 3000 req/s, workers 8, no external load | - | rows valid | - `C:/tmp/profgen/causal/design_causal_364.md:245`

| J1 | request header count | 0 vs +16 fixed headers (48 B each) | P (parse/copy), partly K | byte-identical requests on J0 args over 1,000 requests; internal P_parse must rise beyond its own bar in the J1 condition | - `C:/tmp/profgen/causal/design_causal_364.md:246`

| J2 | offered rate | 3000 vs 1500 req/s | W (queueing, if any) | completed = 12,000 exactly; achieved within +/-1% of 1500 | - `C:/tmp/profgen/causal/design_causal_364.md:247`

| J3 | worker count | 8 vs 1 | R (cross-thread scheduling), W | banner states workers=1 for every row; switches/req must fall | - `C:/tmp/profgen/causal/design_causal_364.md:248`

| J4 | background CPU pressure | off vs one full-duty thread pinned to one logical CPU | R (preemption), W | host utilization must rise by 100/N percentage points (N = logical CPUs reported at runtime) within a 0.6-1.4x band, versus the paired J0 sub-blocks | - `C:/tmp/profgen/causal/design_causal_364.md:249`

Notes that must hold at freeze time: - `C:/tmp/profgen/causal/design_causal_364.md:251`

- J1 needs a generator that can add headers. The frozen generator
  (`0e710d34...`, `tests/examples/openloop_loadgen.rs`) has no such flag and will not be modified.
  The new generator is a new file in `C:/tmp/profgen/causal/`, hashed, and must pass a
  byte-equivalence gate on J0's exact arguments: 1,000 captured requests, byte for byte, plus an
  identical scheduled count. The capture server is a pilot-only program in the same directory. - `C:/tmp/profgen/causal/design_causal_364.md:253`

- J1's extra 768 request bytes also raise K (kernel copy). K is priced separately, which is
  exactly why the partition exists; the report must not credit all of J1's movement to P. - `C:/tmp/profgen/causal/design_causal_364.md:258`

- J4's pressure program is a new hashed binary, one thread, full duty pinned to one logical CPU,
  started and stopped per sub-block, with its pid, affinity and start/stop times recorded per rep.
  It is part of the environment for every arm in that sub-block. It is deliberately a *capacity*
  manipulation as well as a preemption one: eight server workers on seven free CPUs. That is why
  J4 has two pre-registered signatures - if the gap is driven by rescheduling it should grow,
  while a purely execution-driven gap should leave the differential roughly unchanged because both
  arms lose the same capacity. - `C:/tmp/profgen/causal/design_causal_364.md:260`

- J3's value is diagnostic only. The worker lever is retired as a performance change (track 211);
  using it here changes nothing but the scheduler's own interference. - `C:/tmp/profgen/causal/design_causal_364.md:267`

- J2's 1500 req/s is fixed at freeze. If track #362 has published a divergence rate by then, that
  value replaces it and the substitution is written into the frozen file before row 1. No value
  may be chosen after data from this phase is seen. - `C:/tmp/profgen/causal/design_causal_364.md:269`

### 6.1 Sessions and blocks - `C:/tmp/profgen/causal/design_causal_364.md:277`

- S1 (workers 8, no pressure): J0 at c8 and c64, J1 at c64, J2 at c64, interleaved per rep.
  12 rows per rep (3 arms x (2 shapes + 1 + 1)) = 432 rows. - `C:/tmp/profgen/causal/design_causal_364.md:282`

- S2 (worker count): J0 at c64 and J3 at c64, in 9 alternating sub-blocks of 5 reps each.
  The first rep of each sub-block is a warm-up: recorded, flagged, excluded from the paired
  contrast (a server restart resets caches). Usable: 4 x 9 = 36 reps per setting = 216 usable
  rows of 270 recorded. - `C:/tmp/profgen/causal/design_causal_364.md:284`

- S3 (background pressure): J0 at c64 and J4 at c64, same 9 x 5 sub-block structure, no server
  restart. Usable 36 per setting, 270 recorded. - `C:/tmp/profgen/causal/design_causal_364.md:288`

Pairing in S2 and S3 is by rep index across adjacent sub-blocks: usable rep i of a J sub-block is
paired with usable rep i of the J0 sub-block immediately beside it. The two members of a pair are
therefore minutes apart, not seconds; that is the price of a server restart, it is stated in the
report, and the drift it leaves is bounded by the contrast null `h` (section 6.3), which is
measured on the same pairing. - `C:/tmp/profgen/causal/design_causal_364.md:295`

### 6.2 n - `C:/tmp/profgen/causal/design_causal_364.md:301`

n = 36 usable reps per condition, fixed before row 1. No extension, no optional stopping, no
interim verdict. The runner prints each row for progress; no decision is taken on those prints. - `C:/tmp/profgen/causal/design_causal_364.md:303`

This is the same n as the frozen round because the prior round's scatter says it is the minimum
that can see a large change. Using sd(d) 117.6 (c8) / 154.0 (c64) and sd(n) 84.1 / 97.5, an
independent contrast has sd of about 166 / 218 us, and at n = 36 with a 20-test family
(t ~ 3.3 at df = 35) its bar would be about 92 / 120 us. Interleaving the conditions inside a
super-cycle shares the drift term between them (the prior drift shares were 66% / 85% for p50), so
the realized bar is expected to be smaller; the bar that actually applies is computed from the
observed paired contrast values. *Capability statement:* this design can resolve an intervention
that removes roughly half of the c64 gap; it cannot resolve a 20% response. If a bar larger than
0.5 x the baseline gap is obtained, the contrast is reported NOT RESOLVED - that is a result, not
a failure to be repaired by adding reps. - `C:/tmp/profgen/causal/design_causal_364.md:306`

### 6.3 Clean-arm quantities - `C:/tmp/profgen/causal/design_causal_364.md:317`

Family: F1 is the confirmatory family of arm-level contrasts - p50, cpu, switch and fault for each
of J1-c8, J1-c64, J2-c64, J3-c64, J4-c64 - K = 20, a = 0.05, a' = 0.0025. The per-condition arm
tables are reported with the same bar formula and labelled *descriptive*; they replicate the
frozen round's finding, they do not re-establish it. - `C:/tmp/profgen/causal/design_causal_364.md:341`

### 6.4 Internal quantities and their family - `C:/tmp/profgen/causal/design_causal_364.md:346`

Instrumented Aether only, 12 reps per group: J0-c8, J0-c64, J1-c64, J2-c64, J3-c64, J4-c64. Per
group: mean and median per request of L, E, W, P, K, T, R_in; closure residual; flagged-segment
share; probe overhead from the paired off/on reps. - `C:/tmp/profgen/causal/design_causal_364.md:348`

Internal contrast for each group against J0-c64: `delta_Q = mean(Q_J) - mean(Q_0)` with its own
bar, where the internal null is the run-to-run self-difference of the same instrumented binary at
the same condition (the instrumented tree has no second binary; the null there is a repeat, and
the report says so). - `C:/tmp/profgen/causal/design_causal_364.md:352`

Family F2: the six quantities {L, E, W, P, R_in, T} for four interventions (J1, J2, J3, J4 at
c64) - K = 24, a' = 0.00208. K is reported with F2's bars but not tested: it is driven by the
transport call count and cannot move independently of the write path. eps is a residual and is
reported only through its G6 gate. - `C:/tmp/profgen/causal/design_causal_364.md:357`

### 6.5 Co-movement test (the causal step) - `C:/tmp/profgen/causal/design_causal_364.md:362`

Void clause: if `sign(delta_L) != sign(g)` (the instrumented window did not move the way the
clean p50 did), the co-movement test is VOID for that intervention and the report says the two
measurements disagreed; no consistency claim is made. - `C:/tmp/profgen/causal/design_causal_364.md:377`

### 6.6 Gates - `C:/tmp/profgen/causal/design_causal_364.md:381`

- **G0 identity** (before row 1 and after the last usable row): sha256 of the three arms, the two
  generators, the pressure binary, the harness, the report tool, the probe crate and the design;
  tree HEAD and `git diff --stat` hash of the product tree; any movement voids the block. - `C:/tmp/profgen/causal/design_causal_364.md:383`

- **G1 row validity**: exit 0, completed equal to rate x duration, failed 0, mismatch 0, stderr
  empty, banner workers equal to the condition's, achieved within +/-2%. One retry per rep in the
  same slot; a second failure halts the block with a reason. - `C:/tmp/profgen/causal/design_causal_364.md:386`

- **G2 re-derivation**: cpu/req and per-row columns re-derived from raw counters; max deviation
  recorded (prior round: max 0, re-derived diff 5e-5). - `C:/tmp/profgen/causal/design_causal_364.md:389`

- **G3 null gate**: per cell and per contrast, as in 6.3. - `C:/tmp/profgen/causal/design_causal_364.md:391`

- **G4 verdicts**: only where G3 passed. - `C:/tmp/profgen/causal/design_causal_364.md:392`

- **G5 mechanism bounds**: the frozen round's method applied to any new switch/fault contrast,
  using price_max across both phases. Bounds are bounds, never causes. - `C:/tmp/profgen/causal/design_causal_364.md:393`

- **G6 probe integrity**: closure residual <= 0.5% of L; flagged segments <= 0.1%; calibration
  before/after within 1%; probe overhead recorded per condition. - `C:/tmp/profgen/causal/design_causal_364.md:395`

- **G7 manipulation**: each intervention's check in section 5 must pass, or that condition is
  INVALID and its contrasts get no verdict. - `C:/tmp/profgen/causal/design_causal_364.md:397`

### 7. Invalidation rules - `C:/tmp/profgen/causal/design_causal_364.md:402`

1. Any G0 movement -> block INVALID. No partial use of a block whose identity moved. - `C:/tmp/profgen/causal/design_causal_364.md:404`

2. Any G6 failure -> that condition's internal table INVALID; its arm-level contrast survives only
   if G1-G4 pass. - `C:/tmp/profgen/causal/design_causal_364.md:405`

3. Any G7 failure -> that condition INVALID; other conditions keep their verdicts. - `C:/tmp/profgen/causal/design_causal_364.md:407`

4. Host: if a condition's sub-block host-utilization median exceeds twice its paired J0 median
   (excluding J4's designed rise), the contrast is INVALID as confounded. Host is recorded per
   row; the prior round's rows ranged 36.4-92.4% with median 57.6% (total utilization, the arm and
   generator included). - `C:/tmp/profgen/causal/design_causal_364.md:408`

5. A second consecutive invalid attempt in a rep halts the block (the frozen round's rule). - `C:/tmp/profgen/causal/design_causal_364.md:412`

6. Interruption: per-rep resume only, one retry, second interruption refuses to resume, and no
   verdict without a completed block. The runner's resume rule is the frozen round's, restated for
   conditions, and is frozen with the tool. - `C:/tmp/profgen/causal/design_causal_364.md:413`

7. No rebuild, no edit of any measurement input after row 1. A rebuild voids the block. - `C:/tmp/profgen/causal/design_causal_364.md:416`

8. No optional stopping, no extension, no dropping a condition after data has been seen. A
   condition may be dropped only *before* freeze, and the drop is recorded in the frozen file. - `C:/tmp/profgen/causal/design_causal_364.md:417`

### 8. Pre-registered reading of each outcome - `C:/tmp/profgen/causal/design_causal_364.md:422`

The B-table (prior bounds) is quoted in every report, at the top, as *prior*: switches <= 0.93
us/req at c64, faults <= 0.028, CPU differential unmeasured (bar 35.7, not a bound on the truth). - `C:/tmp/profgen/causal/design_causal_364.md:435`

### 9. What this design cannot prove - `C:/tmp/profgen/causal/design_causal_364.md:440`

- It cannot split the Actix-Aether gap into components. Actix's internals are not measurable with
  this probe, and no arithmetic over Aether's internals can produce Actix's. - `C:/tmp/profgen/causal/design_causal_364.md:442`

- It cannot show that a component *causes* the gap. It can show, for a named manipulation, which
  component's response is consistent with the gap's response and which is not. - `C:/tmp/profgen/causal/design_causal_364.md:444`

- It cannot separate "waiting for the readiness event" from "run queue delay after the event":
  W bundles both. Only the J3/J4 sensitivity says anything about the second part. - `C:/tmp/profgen/causal/design_causal_364.md:446`

- It cannot resolve a small response (below roughly half the c64 gap) at n = 36 on this box. - `C:/tmp/profgen/causal/design_causal_364.md:448`

- It cannot speak about the scheduling layer: the measured arm does not enable it. - `C:/tmp/profgen/causal/design_causal_364.md:449`

- It cannot upgrade a bound into a cause. G5-style bounds keep their direction. - `C:/tmp/profgen/causal/design_causal_364.md:450`

## 10. Cost, and what must exist before row 1 - `C:/tmp/profgen/causal/design_causal_364.md:454`

Owner-run time, serial, quiet box, using the prior round's 9.4-9.5 s per row: - `C:/tmp/profgen/causal/design_causal_364.md:456`

| part | rows | time | - `C:/tmp/profgen/causal/design_causal_364.md:458`

|---|---|---| - `C:/tmp/profgen/causal/design_causal_364.md:459`

| S1 | 432 | ~68 min | - `C:/tmp/profgen/causal/design_causal_364.md:460`

| S2 | 270 (216 usable) | ~43 min + 18 restarts | - `C:/tmp/profgen/causal/design_causal_364.md:461`

| S3 | 270 (216 usable) | ~43 min | - `C:/tmp/profgen/causal/design_causal_364.md:462`

| internal sessions | 72 + 12 probe-off = 84 | ~16 min | - `C:/tmp/profgen/causal/design_causal_364.md:463`

| pre/post unit-cost, identity, pilots | - | ~20 min | - `C:/tmp/profgen/causal/design_causal_364.md:464`

| total | 972 clean + 84 internal | ~3 h 10 min (range 2:50-3:30) | - `C:/tmp/profgen/causal/design_causal_364.md:465`

Artifacts that must exist, hashed and frozen, before row 1: - `C:/tmp/profgen/causal/design_causal_364.md:467`

- `C:/tmp/aether-causal/` - exported tree at the clean arms' commit + probe v2 (+ the separate
  sensitivity build, stored elsewhere and hashed). - `C:/tmp/profgen/causal/design_causal_364.md:469`

- `C:/tmp/profgen/causal/loadgen_hdr.rs` (+ exe) - new generator with `--extra-headers N`. - `C:/tmp/profgen/causal/design_causal_364.md:471`

- `C:/tmp/profgen/causal/pressure.rs` (+ exe) - the one-thread pressure program. - `C:/tmp/profgen/causal/design_causal_364.md:472`

- `C:/tmp/profgen/causal/capture.rs` (+ exe) - pilot-only wire capture for the J1 equivalence gate. - `C:/tmp/profgen/causal/design_causal_364.md:473`

- `C:/tmp/profgen/causal/run_causal.py` - rotation across conditions and arms, identity, retry,
  resume, per-row evidence, probe dumps per row. - `C:/tmp/profgen/causal/design_causal_364.md:474`

- `C:/tmp/profgen/causal/report_causal.py` - the estimator of section 6, both families, the
  co-movement test, the closure table, and the reading table of section 8. - `C:/tmp/profgen/causal/design_causal_364.md:476`

- `C:/tmp/profgen/causal/gen_manifest_causal.py` - this phase's own manifest (the frozen manifest
  tool is not edited and not copied). - `C:/tmp/profgen/causal/design_causal_364.md:478`

The frozen round's tools are read as inputs and never invoked to analyse this phase: they pin
their own protocol and would refuse, correctly. - `C:/tmp/profgen/causal/design_causal_364.md:481`

## 11. What the review must attack - `C:/tmp/profgen/causal/design_causal_364.md:484`

1. Is the partition in section 3 really disjoint under tokio task migration, timeouts, pipelining
   and the error paths? Name a path where a suspension can hide inside a "sync" segment. - `C:/tmp/profgen/causal/design_causal_364.md:486`

2. Does `W` mean anything a reader could mistake for kernel time? Is the wording sufficient? - `C:/tmp/profgen/causal/design_causal_364.md:488`

3. Is the co-movement test in 6.5 capable of being fooled by a component that moves for an
   unrelated reason? Which pre-registered pattern would expose that? - `C:/tmp/profgen/causal/design_causal_364.md:489`

4. Are the manipulation checks strong enough that a failed intervention cannot masquerade as a
   null result? - `C:/tmp/profgen/causal/design_causal_364.md:491`

5. Is n = 36 justified by the arithmetic in 6.2, or does the design promise a resolution it
   cannot deliver? - `C:/tmp/profgen/causal/design_causal_364.md:493`

6. Does anything here touch the product tree, the frozen round's files, or the frozen tools? - `C:/tmp/profgen/causal/design_causal_364.md:495`

7. Is the probe overhead gate (25% of the gap) the right threshold for share statements, and is
   the fallback honest? - `C:/tmp/profgen/causal/design_causal_364.md:496`

8. Is the J1 equivalence gate (byte-identical requests) sufficient to trust a new generator? - `C:/tmp/profgen/causal/design_causal_364.md:498`

9. Does any sentence claim more than the identified quantity supports? - `C:/tmp/profgen/causal/design_causal_364.md:499`

After review and confirmed fixes, this file is frozen with hashes, and the run waits for the
owner's order. No measurement starts before that. - `C:/tmp/profgen/causal/design_causal_364.md:501`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Causal phase #364 - pre-registration (DRAFT, not frozen) | 1 | 20 |
| 1. What the completed block established, and what it left open | 29 | 33 |
| 1.1 Scope fact that narrows the arm | 70 | 7 |
| 2. Question and identification | 82 | 11 |
| 3. Operational definitions, and the no-overlap partition | 110 | 45 |
| 4. Instrumentation (probe v2), built and gated before any measurement | 169 | 23 |
| 4.1 Two facts about this loop that the partition depends on | 201 | 11 |
| Phase-0 gates (must pass before any measurement row) | 215 | 17 |
| 5. Interventions, each one variable | 238 | 29 |
| 6. Layout, estimator, gates | 275 | 0 |
| 6.1 Sessions and blocks | 277 | 13 |
| 6.2 n | 301 | 12 |
| 6.3 Clean-arm quantities | 317 | 4 |
| 6.4 Internal quantities and their family | 346 | 11 |
| 6.5 Co-movement test (the causal step) | 362 | 3 |
| 6.6 Gates | 381 | 16 |
| 7. Invalidation rules | 402 | 15 |
| 8. Pre-registered reading of each outcome | 422 | 2 |
| 9. What this design cannot prove | 440 | 9 |
| 10. Cost, and what must exist before row 1 | 454 | 23 |
| 11. What the review must attack | 484 | 16 |

per-file cap: 577 quoted decision lines

