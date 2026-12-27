# CPU-sampling protocol for the Aether/Actix gap

Declared before any sampling code exists, 2026-11-14. This is the design for the next
measurement after the header round; it changes no serving code and no harness file.

## Question

At a fixed offered rate, Aether's p50 sits above Actix's while every header cell is resolved
as no difference. The rehearsal of 2026-11-14 (out of records, box at 48 % / 72 % CPU) put
the server-side price next to the latency:

| shape | p50 Aether | p50 Actix | cpu/req Aether | cpu/req Actix | cpu explains |
|-------|-----------|-----------|----------------|---------------|--------------|
| c8    | 800 us    | 552 us    | 392.6 us       | 290.4 us      | at most 102 us of 248 us |
| c64   | 1190 us   | 1127 us   | 375.7 us       | 375.0 us      | nothing measurable       |

So the question is not "is Aether slower" but **which functions own the ~100 us/req that
appears at 8 connections and not at 64**. The c64 row is the control: a sampler that reports
the same excess self time at both shapes is measuring the ruler, not the server.

## Scope: what is captured is wider than what is ranked

Decision, 2026-11-14: the subject is the **request lifecycle**, not the whole project. But
capture and analysis have different scopes and confusing them would discard the leading
candidate.

- **Captured:** the whole server process for the steady window. Sampling cannot be pointed at
  "request code"; it observes whatever thread runs. Startup-only work (bind, TLS init, route
  table build) is excluded by starting the capture only after warmup.
- **Ranked section A - request path:** accept and classify, parse, header store, route match,
  extractors, middleware, handler, response build, header write, body encode, socket write,
  and the per-request share of the loop (poll, deadline wheel, admission, wakeups).
- **Ranked section B - support frames:** runtime, allocator and syscall wrappers that the
  request path calls. These are reported, not filtered, because the open hypothesis is a
  cross-thread hop inside the runtime; a report that excluded it could not confirm or refute
  that hypothesis. Their rows say "support", never "request code".
- **Excluded:** frames that never ran during the window, and functions the test did not
  exercise. They are absent because they cost nothing, not because they were skipped.

Expansion beyond this scope is a later decision with a trigger: if sections A and B together
account for less than the measured cpu/req, the missing share is recorded as unattributed and
the scope widens by evidence, not by appetite.

## Resolution, and what sampling cannot report

- One sample attributes one interval of CPU, so one sample is worth `interval / completed`
  in micro-seconds per request. Over 30 s at 3000/s that is about 0.011 us/req per sample;
  a function seen in fewer than a few dozen samples is **below the ranking floor** and is
  reported as such, never as "0 us".
- Sampling yields self time and, from stacks, inclusive time. It does **not** yield exact call
  counts: the report's call-count column exists only in tier 2, where instrumentation counts
  invocations. A stage-1 report that prints call counts would be inventing them.
- Inclusive time is never summed across nested frames. The stage-1 table prints inclusive as
  the stack-attributed total of each frame, for call chains only.

## The four conditions, as rules this protocol must satisfy

The owner's conditions are binding; each is a check a reviewer can run against the output.

**C1 - self time alone does not name a cause.**
Self time ranks candidates. A candidate is only called a cause of the gap when all three
hold: (a) its self cost converts to micro-seconds per request that account for a stated
fraction of the measured cpu/req delta at that shape; (b) the excess appears at the shape
where the latency gap appears and is absent at the shape where it is not; (c) inclusive
time agrees it is on the request path. Inclusive time is used only to read call chains,
never to name a hot function, and the tool's own overhead must be shown not to create the
inclusive inflation.

**C2 - the capture's cost is measured, not assumed.**
Two numbers precede any server run:
- recovery: a synthetic function with a declared cost of 200 us, called a known number of
  times, must be recovered within 10 % of samples x interval / calls; a nested caller/callee
  pair must report the callee's self time inside the caller's inclusive time without either
  being added twice;
- intrusion: the same workload with collection on and off, alternating, must report the
  delta in cpu/req and p50. If the delta is not clearly smaller than the gap being
  investigated, the sampler cannot answer the question and the next tier is used.

**C3 - only shared functions are compared, and structure is named.**
The comparison table has one row per function symbol present in both binaries. Aether
serves a request inside a worker-local loop; Actix runs a worker pool with an acceptor.
Frames with no counterpart are listed as unmatched and are not compared, and no percentage
of samples is carried across a boundary that does not exist on both sides. The comparison
unit is micro-seconds per completed request.

**C4 - every sample set is pinned to work actually done.**
Each capture records: sampling interval, number of samples, capture window start/stop,
process CPU seconds over the window, and the completed requests in the window. Then
`self_us_per_req = samples x interval / completed` is computed independently and checked
against the harness's cpu/req for the same shape. A set whose two numbers disagree by more
than the intrusion measured in C2 is unusable and is re-taken, not explained.

## Tiers and their order

1. **Sampling** (WPR, 1 ms, server PID only, 30 s steady window at the round's fixed rate).
   Aether, Actix, both shapes, alternating arms, three repeats each, plus a no-change
   rebuild as the noise control. Output: ranked self time, converted per request.
2. **QPC spans** in a separate diagnostic build only, for the candidates that survive tier 1,
   carrying thread id and the gap between spans. The production path is not instrumented and
   the shipped binary is not rebuilt with spans.
3. **ETW context-switch events**, only if a candidate's cost sits in a wait rather than in
   its own instructions, to show whether the work moves between threads. Context switches
   per request remain a supporting indicator; a shift in them is not a cause.

## What this cannot conclude

- Sampling says where CPU time went; it does not say why latency differs. Queueing, the
  client sharing the box, and the worker model are outside its reach.
- A function being hot is not a gap. If no candidate's self time accounts for the c8 delta,
  the answer is that the delta is not in a function, and the record says so.
- If the c64 excess is absent, that is a negative result and is recorded as one; it is not
  evidence that the c8 excess is noise.

## Acceptance for any fix this protocol produces

All three, on the same machine, before/after in the same session:
1. the function's own cost drops by the predicted amount;
2. cpu/req or measured latency improves, with the checker accepting the round;
3. no stability, allocation or regression failure in the suite.
Anything less is withdrawn, and no figure enters the records unless the owner ran the round.

## Preconditions

- WPR is present on this host; WPA/WPT installation is owner-approved but happens after the
  official header round, and is verified with the synthetic function before any server run.
- The official round (ten labels, five reps, 3000/s x 8 s, shapes 8 and 64) runs first and
  supplies the denominator and the noise control.
