# CPU-sampling protocol for the Aether/Actix gap

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md`
- role: governance-notes / kind: markdown / status: live
- size: 7.6 KiB, 127 line(s), sha256 `ff05c51cbc2c`
- modified: 2026-11-14

## Gist (first paragraph, verbatim)

- Declared before any sampling code exists, 2026-11-14. This is the design for the next measurement after the header round; it changes no serving code and no harness file. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:3`

## Headings

- # CPU-sampling protocol for the Aether/Actix gap
- ## Question
- ## Scope: what is captured is wider than what is ranked
- ## Resolution, and what sampling cannot report
- ## The four conditions, as rules this protocol must satisfy
- ## Tiers and their order
- ## What this cannot conclude
- ## Acceptance for any fix this protocol produces
- ## Preconditions

## Key lines (verbatim)

- [number] So the question is not "is Aether slower" but **which functions own the ~100 us/req that appears at 8 connections and not at 64**. The c64 row is the control: a sampler that reports the same excess self time at both shapes is measuring the ruler, not the server. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:17`
- [decision] **Ranked section B - support frames:** runtime, allocator and syscall wrappers that the request path calls. These are reported, not filtered, because the open hypothesis is a cross-thread hop inside the runtime; a report that excluded it could not confirm or refute that hypothesis. Their rows say "support", never "request code". - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:33`
- [decision] **Excluded:** frames that never ran during the window, and functions the test did not exercise. They are absent because they cost nothing, not because they were skipped. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:37`
- [decision] One sample attributes one interval of CPU, so one sample is worth `interval / completed` in micro-seconds per request. Over 30 s at 3000/s that is about 0.011 us/req per sample; a function seen in fewer than a few dozen samples is **below the ranking floor** and is reported as such, never as "0 us". - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:46`
- [decision] Inclusive time is never summed across nested frames. The stage-1 table prints inclusive as the stack-attributed total of each frame, for call chains only. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:53`
- [number] **Sampling** (WPR, 1 ms, server PID only, 30 s steady window at the round's fixed rate). Aether, Actix, both shapes, alternating arms, three repeats each, plus a no-change rebuild as the noise control. Output: ranked self time, converted per request. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:95`

## Decision coverage (verbatim)

### CPU-sampling protocol for the Aether/Actix gap - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:1`

Declared before any sampling code exists, 2026-11-14. This is the design for the next
measurement after the header round; it changes no serving code and no harness file. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:3`

### Question - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:6`

So the question is not "is Aether slower" but **which functions own the ~100 us/req that
appears at 8 connections and not at 64**. The c64 row is the control: a sampler that reports
the same excess self time at both shapes is measuring the ruler, not the server. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:17`

### Scope: what is captured is wider than what is ranked - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:21`

Decision, 2026-11-14: the subject is the **request lifecycle**, not the whole project. But
capture and analysis have different scopes and confusing them would discard the leading
candidate. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:23`

- **Captured:** the whole server process for the steady window. Sampling cannot be pointed at
  "request code"; it observes whatever thread runs. Startup-only work (bind, TLS init, route
  table build) is excluded by starting the capture only after warmup. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:27`

- **Ranked section A - request path:** accept and classify, parse, header store, route match,
  extractors, middleware, handler, response build, header write, body encode, socket write,
  and the per-request share of the loop (poll, deadline wheel, admission, wakeups). - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:30`

- **Ranked section B - support frames:** runtime, allocator and syscall wrappers that the
  request path calls. These are reported, not filtered, because the open hypothesis is a
  cross-thread hop inside the runtime; a report that excluded it could not confirm or refute
  that hypothesis. Their rows say "support", never "request code". - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:33`

- **Excluded:** frames that never ran during the window, and functions the test did not
  exercise. They are absent because they cost nothing, not because they were skipped. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:37`

Expansion beyond this scope is a later decision with a trigger: if sections A and B together
account for less than the measured cpu/req, the missing share is recorded as unattributed and
the scope widens by evidence, not by appetite. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:40`

### Resolution, and what sampling cannot report - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:44`

- One sample attributes one interval of CPU, so one sample is worth `interval / completed`
  in micro-seconds per request. Over 30 s at 3000/s that is about 0.011 us/req per sample;
  a function seen in fewer than a few dozen samples is **below the ranking floor** and is
  reported as such, never as "0 us". - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:46`

- Sampling yields self time and, from stacks, inclusive time. It does **not** yield exact call
  counts: the report's call-count column exists only in tier 2, where instrumentation counts
  invocations. A stage-1 report that prints call counts would be inventing them. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:50`

- Inclusive time is never summed across nested frames. The stage-1 table prints inclusive as
  the stack-attributed total of each frame, for call chains only. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:53`

## The four conditions, as rules this protocol must satisfy - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:56`

The owner's conditions are binding; each is a check a reviewer can run against the output. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:58`

**C1 - self time alone does not name a cause.**
Self time ranks candidates. A candidate is only called a cause of the gap when all three
hold: (a) its self cost converts to micro-seconds per request that account for a stated
fraction of the measured cpu/req delta at that shape; (b) the excess appears at the shape
where the latency gap appears and is absent at the shape where it is not; (c) inclusive
time agrees it is on the request path. Inclusive time is used only to read call chains,
never to name a hot function, and the tool's own overhead must be shown not to create the
inclusive inflation. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:60`

**C2 - the capture's cost is measured, not assumed.**
Two numbers precede any server run: - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:69`

- recovery: a synthetic function with a declared cost of 200 us, called a known number of
  times, must be recovered within 10 % of samples x interval / calls; a nested caller/callee
  pair must report the callee's self time inside the caller's inclusive time without either
  being added twice; - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:71`

- intrusion: the same workload with collection on and off, alternating, must report the
  delta in cpu/req and p50. If the delta is not clearly smaller than the gap being
  investigated, the sampler cannot answer the question and the next tier is used. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:75`

**C3 - only shared functions are compared, and structure is named.**
The comparison table has one row per function symbol present in both binaries. Aether
serves a request inside a worker-local loop; Actix runs a worker pool with an acceptor.
Frames with no counterpart are listed as unmatched and are not compared, and no percentage
of samples is carried across a boundary that does not exist on both sides. The comparison
unit is micro-seconds per completed request. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:79`

**C4 - every sample set is pinned to work actually done.**
Each capture records: sampling interval, number of samples, capture window start/stop,
process CPU seconds over the window, and the completed requests in the window. Then
`self_us_per_req = samples x interval / completed` is computed independently and checked
against the harness's cpu/req for the same shape. A set whose two numbers disagree by more
than the intrusion measured in C2 is unusable and is re-taken, not explained. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:86`

### Tiers and their order - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:93`

1. **Sampling** (WPR, 1 ms, server PID only, 30 s steady window at the round's fixed rate).
   Aether, Actix, both shapes, alternating arms, three repeats each, plus a no-change
   rebuild as the noise control. Output: ranked self time, converted per request. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:95`

2. **QPC spans** in a separate diagnostic build only, for the candidates that survive tier 1,
   carrying thread id and the gap between spans. The production path is not instrumented and
   the shipped binary is not rebuilt with spans. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:98`

3. **ETW context-switch events**, only if a candidate's cost sits in a wait rather than in
   its own instructions, to show whether the work moves between threads. Context switches
   per request remain a supporting indicator; a shift in them is not a cause. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:101`

### What this cannot conclude - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:105`

- Sampling says where CPU time went; it does not say why latency differs. Queueing, the
  client sharing the box, and the worker model are outside its reach. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:107`

- A function being hot is not a gap. If no candidate's self time accounts for the c8 delta,
  the answer is that the delta is not in a function, and the record says so. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:109`

- If the c64 excess is absent, that is a negative result and is recorded as one; it is not
  evidence that the c8 excess is noise. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:111`

### Acceptance for any fix this protocol produces - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:114`

All three, on the same machine, before/after in the same session: - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:116`

1. the function's own cost drops by the predicted amount; - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:117`

2. cpu/req or measured latency improves, with the checker accepting the round; - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:118`

3. no stability, allocation or regression failure in the suite.
Anything less is withdrawn, and no figure enters the records unless the owner ran the round. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:119`

### Preconditions - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:122`

- WPR is present on this host; WPA/WPT installation is owner-approved but happens after the
  official header round, and is verified with the synthetic function before any server run. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:124`

- The official round (ten labels, five reps, 3000/s x 8 s, shapes 8 and 64) runs first and
  supplies the denominator and the noise control. - `.project-governance/notes/2026-11-14-cpu-sampling-protocol.md:126`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| CPU-sampling protocol for the Aether/Actix gap | 1 | 2 |
| Question | 6 | 3 |
| Scope: what is captured is wider than what is ranked | 21 | 18 |
| Resolution, and what sampling cannot report | 44 | 9 |
| The four conditions, as rules this protocol must satisfy | 56 | 30 |
| Tiers and their order | 93 | 9 |
| What this cannot conclude | 105 | 6 |
| Acceptance for any fix this protocol produces | 114 | 5 |
| Preconditions | 122 | 4 |

per-file cap: 577 quoted decision lines

