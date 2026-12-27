# Performance Baseline — 2026-10-19 (pre-optimization)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `framework/docs/perf-baseline/BASELINE-2026-10-19.md`
- role: framework-docs / kind: markdown / status: dated
- size: 17.6 KiB, 119 line(s), sha256 `96453135ad39`
- modified: 2026-10-27

## Gist (first paragraph, verbatim)

- Immutable reference for the perf campaign. One variable per experiment; compare only against this. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:4`

## Headings

- # Performance Baseline — 2026-10-19 (pre-optimization)
- ## Code state
- ## Tests state
- ## Benchmark baseline (accurate matrix, raw output in `bench-accurate-2026-10-19.txt`)
- ## Experiment protocol (binding)
- ## Experiment results log
- ### E1 — Date caching (response.rs, 2026-10-19)
- ### E1b — spawn cost measurement (no code change, `spawn_cost` bin)
- ### E2 investigation (no code change) — corrected measurements + semantics audit
- ### Stage 0 — behavior-pinning contract tests (delivered 2026-10-19, zero production-code change)
- ### Stage A — stable re-measurement of the CURRENT build (session 3, 2026-10-19)
- ### Blast-radius test on the CURRENT path (contract suite now 7 tests, all green)
- ### p50 root-cause investigation (session 5, 2026-10-19) — Hamza's option (ب), no production code touched
- ### #37 step 1 — wire-level response comparison, PRE-DECLARED VERDICT RULES (session 5)

## Key lines (verbatim)

- [decision] SHA-256 of files expected to change: see `code-hashes-2026-10-19.txt` (response.rs, app.rs, cors.rs, scheduler policy/engine). Re-checked 2026-10-27: three of the six hashes (cors.rs, policy.rs, engine.rs) reproduce from `1116e1a`, the first commit, with `git show 1116e1a:framework/<path> | sha256sum`, so those anchors are re-verifiable; app.rs and both response.rs lines match no committed blob at either layout, and that file's header names the two lines that disagree with each other. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:7`
- [decision] When these hashes were taken the tree was not git-tracked, which is why they were the revert anchors; the first commit (`1116e1a`) landed the same day, which is why three of them survive in history and three do not. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:8`
- [number] Confirmed (4/4 runs): Actix p50 lower by ~0.15 ms on both routes. Throughput difference within noise (json leans Actix 3/4 runs; run1 cold for both). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:27`
- [decision] If delta ≤ noise → declare inconclusive. If no improvement → keep the honest result; do not hide. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:35`
- [number] Function-level microbench (`cargo test --release -p aether-http -- --ignored --nocapture bench_date`): uncached 0.49µs/op → cached 0.058µs/op (×8.2–8.7, 3 rounds). Saves ~0.43µs per response. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:42`
- [number] Server-level: NOT DECISIVE. Session-2 matrix (bench-after-datecache-...noisystate.txt) shows BOTH servers ~35–40% slower than baseline session (Actix 45.6k→26.9k), i.e. machine state shifted; cross-session comparison invalid. p50 gap Aether↔Actix unchanged (~0.3ms). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:43`
- [decision] Verdict: keep (proven at function level, zero behavior change); do not claim server-level improvement. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:44`
- [number] Confirmed: per-handler spawn costs ~2.4–2.8µs CPU + one scheduling hop (sync handlers included — verified app.rs:597-599,1316-1327). Real, but ~50× smaller than the confirmed 150µs p50 gap → spawn alone cannot explain Actix's p50 edge. No removal without a behavior-preserving design + proof. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:48`

## Decision coverage (verbatim)

### preamble - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:1`

<!-- cite-check: snapshot 2026-10-19 --> - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:1`

### Performance Baseline — 2026-10-19 (pre-optimization) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:2`

Immutable reference for the perf campaign. One variable per experiment; compare only against this. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:4`

### Code state - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:6`

- SHA-256 of files expected to change: see `code-hashes-2026-10-19.txt` (response.rs, app.rs, cors.rs, scheduler policy/engine). Re-checked 2026-10-27: three of the six hashes (cors.rs, policy.rs, engine.rs) reproduce from `1116e1a`, the first commit, with `git show 1116e1a:framework/<path> | sha256sum`, so those anchors are re-verifiable; app.rs and both response.rs lines match no committed blob at either layout, and that file's header names the two lines that disagree with each other. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:7`

- When these hashes were taken the tree was not git-tracked, which is why they were the revert anchors; the first commit (`1116e1a`) landed the same day, which is why three of them survive in history and three do not. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:8`

- Build: Release (`cargo build --release`), workspace after the 23-defect audit campaign + warning cleanup. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:9`

### Tests state - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:11`

- Full workspace: `cargo test --workspace -- --test-threads=4` → **282 passed, 0 failed** (2026-10-19). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:12`

- middleware re-run after `.clone()` cleanup: 36 passed, 0 failed. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:13`

- `aether-http` unit suite: 74 passed (date fixtures: `test_http_date_matches_known_fixtures`, `test_write_http1_emits_exactly_one_content_length`, `test_user_supplied_date_is_preserved_not_duplicated`). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:14`

### Benchmark baseline (accurate matrix, raw output in `bench-accurate-2026-10-19.txt`) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:16`

Confirmed (4/4 runs): Actix p50 lower by ~0.15 ms on both routes. Throughput difference within noise (json leans Actix 3/4 runs; run1 cold for both). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:27`

### Experiment protocol (binding) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:29`

1. Change ONE thing per experiment; everything else byte-identical (rebuild both servers even if only one changed — same toolchain, same machine state). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:30`

2. Release-vs-Release, identical routes/workload, alternating runs (rawload order A,K,A,K...). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:31`

3. Record per-run: rps, p50, p95, p99, CPU-seconds, RAM, failures. Reuse `bench_accurate.py`. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:32`

4. Verify response bytes equality (headers required by HTTP + framing) before accepting numbers; behavior-changing speedups are invalid comparisons unless disclosed. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:33`

5. Run related tests after each change: date-format, timeouts, cancellation, keep-alive, connection close. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:34`

6. If delta ≤ noise → declare inconclusive. If no improvement → keep the honest result; do not hide. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:35`

### E1 — Date caching (response.rs, 2026-10-19) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:39`

- Change: `write_http_date_now` caches one formatted IMF-fixdate per UNIX second; replaces per-response `http_date_now()` format + allocation. Output bytes structurally identical (same field, same width, same second-granularity value). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:40`

- Tests: aether-http 76 green (incl. 2 new cache tests + fixtures); aether-tests 78 green (timeouts/keep-alive/close). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:41`

- Function-level microbench (`cargo test --release -p aether-http -- --ignored --nocapture bench_date`): uncached 0.49µs/op → cached 0.058µs/op (×8.2–8.7, 3 rounds). Saves ~0.43µs per response. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:42`

- Server-level: NOT DECISIVE. Session-2 matrix (bench-after-datecache-...noisystate.txt) shows BOTH servers ~35–40% slower than baseline session (Actix 45.6k→26.9k), i.e. machine state shifted; cross-session comparison invalid. p50 gap Aether↔Actix unchanged (~0.3ms). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:43`

- Verdict: keep (proven at function level, zero behavior change); do not claim server-level improvement. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:44`

### E1b — spawn cost measurement (no code change, `spawn_cost` bin) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:46`

- Same boxed-future shape as `AsyncHandlerFn`: direct await 0.051µs/op; spawn+await 2.77µs/op; spawn+timeout+await 2.39µs/op (2 rounds; timeout wrapper itself ≈ noise). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:47`

- Confirmed: per-handler spawn costs ~2.4–2.8µs CPU + one scheduling hop (sync handlers included — verified app.rs:597-599,1316-1327). Real, but ~50× smaller than the confirmed 150µs p50 gap → spawn alone cannot explain Actix's p50 edge. No removal without a behavior-preserving design + proof. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:48`

### E2 investigation (no code change) — corrected measurements + semantics audit - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:50`

Rotated-order `spawn_cost` (3 rounds, order-permutation): direct **0.044–0.048µs**, spawn+await **1.5–2.0µs**, spawn+timeout **1.6–2.0µs**. Earlier per-order numbers (2.4–2.8) included ordering bias; the timeout wrapper itself adds ≈0.1–0.3µs. Budget: baseline server ≈ 78µs CPU/request → spawn ≈ 2–3% of request cost — modest, must not oversell. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:51`

Current-handler-execution-semantics (app.rs:1316-1336, 1539-1555) — verified facts: - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:53`

1. 504 is RESPONSE-side only for blocking sync handlers: `abort()` cannot interrupt a poll-in-progress; a never-yielding future runs to completion on its worker regardless, and JoinError-vs-timeout decides the reply. Inline execution would delay even the 504 reply until the handler returns → observable behavior delta in the pathological (>request_timeout blocking sync) case. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:54`

2. Client disconnect mid-handler does NOT cancel today: the connection task is blocked awaiting `timeout(request_timeout, join_handle)`; it learns of the disconnect only at write time. Spawn provides no early-cancel here either. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:55`

3. Drain-time orphan IS real: `connections.shutdown()` (app.rs:1554) aborts connection tasks; their in-flight JoinHandles are dropped and **do not cancel** the spawned handler tasks, which keep running to completion in the background (guard accounting still happens inside the task, so stats are consistent). Confirms the reviewer's point exactly. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:56`

4. Panic isolation is real: handler panics surface as JoinError → 500 (app.rs:1329) without killing the connection task. Any inline design needs `catch_unwind(AssertUnwindSafe)` to preserve this. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:57`

5. Everything goes through spawn, sync included (route_sync wraps the closure into a boxed never-yielding future, app.rs:597-599). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:58`

Proposed E2 (awaiting approval, not implemented): inline ONLY when handler registered via `route_sync` AND no user middleware wraps it (future provably never yields); keep spawn+timeout for async handlers unchanged. Must-preserve proofs: panic→500 via catch_unwind; documented delta for blocking>timeout; wire tests written against CURRENT behavior first, then run unchanged against the new build; two-binary same-session A/B (old exe vs new exe alternating) plus the full matrix before keeping or reverting. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:60`

### Stage 0 — behavior-pinning contract tests (delivered 2026-10-19, zero production-code change) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:64`

New file `framework/tests/tests/handler_exec_semantics.rs` — 6 wire tests over real TCP, the contract Stage B must keep passing unchanged: - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:65`

1. sync handler panic → 500, same keep-alive connection serves the next request. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:66`

2. async handler panic (after an await) → 500, connection survives. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:67`

3. async handler > request_timeout → 504 + `Connection: close` + socket closed AND post-sleep side effect NEVER runs (abort genuinely cancels at the await point). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:68`

4. blocking sync handler > request_timeout — **refined truth, replaces fact #1 above**: outcome is RACE-DEPENDENT, so the contract pins invariants instead of a coin flip: terminal response within 3s; either 504+close or late-200 with a still-sound keep-alive connection; blocking handler ALWAYS runs to completion (never preempted). Evidence: pure-tokio probe (`aether-bench-compare/src/bin/timeout_probe.rs`, mirrors app.rs:1316-1336) got 5/5 TIMEOUT/504 while the full Aether server got late-200 5/5 in-suite — because in the server the handler is spawned into the connection task's own worker slot; while that worker blocks inside the handler poll it cannot process ITS OWN timer shard, so the 504 can only arm after the handler returned. Standalone probe's blocked-task owner thread stayed responsive → 504. Both outcomes documented; neither may desync. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:69`

5. client disconnect mid-handler: handler completes anyway (counter hits 1), failed write tears down only that connection; server keeps serving new connections. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:70`

6. drain: keep_alive_timeout=200ms, handler sleeps 700ms → `serve_with_shutdown` returns <500ms, client socket closes with NO response, handler counter still 0 at serve-return then 1 at +600ms → orphan behavior confirmed on the wire. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:71`

Stability: contract #4 run 6× fresh (6/6 pass). Full package: aether-tests 72 green (6 semantics + 20 http_e2e + 9 scheduling + 12 test_client + 17 extractors + 8 middleware), `--test-threads=4`. No production file touched; hashes unchanged. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:73`

Stage B implications (updated): inline execution of a blocking sync handler would additionally delay the 504 AND stall the connection task's socket; today's worst case is best-effort-timeout-or-late-200. The contract accepts both, but Stage B A/B must watch tail latency under blocking handlers (fairness risk), not just average µs. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:75`

### Stage A — stable re-measurement of the CURRENT build (session 3, 2026-10-19) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:77`

`bench-stageA-2026-10-19-session3.txt` — same harness, 4 alternating runs × 100k, 0 failures, both servers Release, no other load started during the run.
Mean: Aether /plaintext 24777±2056 rps p50=1.055 p99=4.455 cpu=301.0% ram=7MB · Actix 27466±1571 p50=0.649 p99=5.842 cpu=295.8% ram=8MB · Aether /json 28074±4742 p50=0.948 p99=3.941 cpu=317.2% · Actix /json 23320±1737 p50=0.628 p99=6.049 cpu=259.8%. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:78`

Verdict — cross-session absolute numbers are NOT comparable (machine-state drift): BOTH servers fell ~35–40% versus session 1 (Actix /plaintext 45647→27466, Aether 44553→24777), the same pattern as session 2. So session 3 is only internally valid, and any Stage B comparison must be two-binary same-session.
Valid within-session findings (4/4 runs each, so repeatable): - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:81`

- p50 gap CONFIRMED and stable: Aether − Actix = +0.406ms (plaintext), +0.320ms (json). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:83`

- p99 favors Aether this session: 4.455/3.941 vs 5.842/6.049 (4/4 runs). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:84`

- RPS NOT decisive: Aether ahead on /json (28074 vs 23320) but behind on /plaintext (24777 vs 27466); Aether /json σ=4742 (17%, one outlier run at 34670). Direction flips between endpoints → throughput difference is not trustworthy. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:85`

- CPU ~equal on /plaintext (301 vs 296%), RAM unchanged (7 vs 8MB).
Attribution: the ~0.32–0.41ms p50 gap is ~150–200× larger than the measured ~2µs spawn+timeout cost. **No evidence attributes it to spawn/timeout.** Stage B's premise (removing spawn) therefore cannot be assumed to close the p50 gap; it can at best remove ~2µs/request ≈ 0.2% of the ~78µs CPU budget. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:86`

### Blast-radius test on the CURRENT path (contract suite now 7 tests, all green) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:89`

`handler_exec_semantics.rs::blocking_sync_handler_blast_radius_is_measured` (multi_thread, 4 workers), 3 repeats: - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:90`

- one 450ms blocking sync handler; same-connection pipelined follow-up request: **451.2 / 451.2 / 450.9 ms** (fully head-of-line blocked, ordering preserved, no desync); - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:91`

- INDEPENDENT connection request started 50ms into the block: **417 / 472 / 434 µs** — unaffected, i.e. spawn+per-connection-task currently isolates other connections from a blocking handler almost completely; - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:92`

- recorded invariant: follow-up never crosses (≥350ms floor asserted); victim always completes (<2s asserted).
Stage B must re-run THIS test on the inline path and compare the victim number: if inline execution of a blocking sync handler delays independent connections, that is a real regression in isolation, which the ~2µs saving would not justify. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:93`

### p50 root-cause investigation (session 5, 2026-10-19) — Hamza's option (ب), no production code touched - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:96`

**1. Healthy-machine CPU/request** (`bench-accurate-2026-10-19-session5-healthy.txt`, 4 alternating runs):
p50 gap reproduced: Aether 0.960/0.925ms vs Actix 0.648/0.633ms (~+0.30ms, same direction every run); RPS equal (27.2k/28.4k vs 27.9k/28.7k, inside σ). Per-request CPU (cores÷rps per run): Aether 109–116µs vs Actix 104–114µs → ΔCPU ≈ 2–11µs/req (run1/run3 Actix numbers contaminated by its own anomalous runs; median Δ ≈ 5–8µs). Amplification at observed load would multiply ΔCPU by ~2–8× at best — not the full 300µs, and directionally real. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:98`

**2. TCP_NODELAY lead — RULED OUT as differential:** grep: framework never calls set_nodelay on accepted sockets (only test clients set it on their side; rawload client sets it too, rawload.py:111/149). BUT actix-http 3.19.0 (version in bench Cargo.lock): ServiceConfig default `tcp_nodelay: None` (`actix-http-3.19.0/src/config.rs:207` and `:233`), actix-web 4.17 HttpServer default None (`actix-web-4.17.0/src/server.rs:126`), only applied when Some (`actix-web-4.17.0/src/server.rs:665-667`), and `desired_nodelay` is a plain passthrough (`actix-http-3.19.0/src/service.rs:28-30`). Those four paths are inside the cargo registry (`%USERPROFILE%\.cargo\registry\src\index.crates.io-*\`), not this repo; re-read them from there on 2026-10-23 and all four still hold, as does the grep on our side — `set_nodelay` appears only in `framework/aether/src/test_client.rs:191` and in test clients, never on an accepted socket. actix_server.rs never calls .tcp_nodelay(). ⇒ BOTH servers leave Nagle at Windows default ⇒ symmetric; cannot explain the Aether-vs-Actix gap. (Side note: as a framework Aether may still WANT explicit set_nodelay(true) for real-world clients — separate gate decision, not a benchmark differential.) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:101`

**3. Load-shaped socket A/B** (`socket_paths-2026-10-19.rs`, run in-process: identical read/parse/write loop, ONLY difference = spawn+timeout vs inline, 12 keep-alive conns, order-rotated, 8 rounds×4k): Δp50 = **+7.6µs ± ~30µs per-round noise, signs flip round-to-round** → the hop-under-load hypothesis is bounded at ≈≤20µs (2σ). The ~100–300µs gap is NOT the spawn hop. (Absolute p50 ~480µs is harness artifact: client+server share the process/cores; only the within-harness Δ is valid.) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:103`

**4. Context-build cost, allocation-counted** (new bench `ctx_cost.rs`, mirrors app.rs:1040–1057 over a realistic 8-header request, rotated 7 rounds): - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:105`

- current (two HashMaps: verbatim + lowercase-multi, owned Strings): **~2.6–3.1µs/req, 43 allocations, 2762 bytes** - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:106`

- alt1 (single multi-map only): ~1.7–2.4µs, 26 allocs, 1770 bytes - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:107`

- alt2 (borrowed slices, zero per-header allocation): ~0.05–0.06µs, 1 alloc (Vec spill), 256 bytes
So header materialisation is the single biggest identified CPU block in the hot path (~2.9µs/req, ~43 allocs — more than the earlier 13–16 estimate; `to_ascii_lowercase` + double map insertion dominate). Removing it saves CPU the framework genuinely spends, worth ~2–8µs/req at RPS level, but it changes RequestContext's public shape (API/behavior risk — must go through the gate as ONE change, and it is NOT the p50-gap explanation). - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:108`

**Net verdict of the investigation so far:** spawn-hop NO, allocations NO (small real gain available), NODELAY NO (symmetric), scheduler NO (not in bench path), ctx copies ~2.9µs NO as full cause. The load-dependent ~100µs (sweep shape) / ~300µs (bench_accurate shape) remains UNATTRIBUTED. Next evidence-gathering candidates (no code change): per-request segment/pattern comparison of the two servers on the wire (PktMon/loopback capture), write-flush cadence, and accept-loop wake pattern. Stage B stays DEFERRED: measured expected gain from removing the hop ≈ 0–20µs p50, below the gap and near/below noise — proceeding would add behavior risk without a proven benefit. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:111`

### #37 step 1 — wire-level response comparison, PRE-DECLARED VERDICT RULES (session 5) - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:113`

`wire-diff-2026-10-19-session5.txt` (`aether-bench-compare/wire_diff.py`, both servers live, idle machine, raw-bytes capture):
CONFIRM rule: functional framing difference, or size difference near an MSS boundary, or write-pattern asymmetry → continue on-wire dig.
REFUTE rule: responses equivalent except cosmetic headers, both far below MSS, same write cadence → close the residual gap as NOT ATTRIBUTABLE with available tools (no admin for pktmon; production code cannot be instrumented without violating the no-production-change constraint).
Result: both servers emit each response in ONE recv chunk ([162]/[130], [182]/[135], [114]/[82]) → single-write cadence, no split. Bodies byte-equal; Content-Length==body for all six responses; keep-alive held on both (no close-on-idle). Only deltas: Aether's extra `X-Request-ID` (+32B) and `; charset=utf-8` on /json; loopback MTU ~64KB makes all sizes irrelevant to segmentation/Nagle.
**VERDICT: REFUTE branch triggered.** The load-dependent p50 gap (≈100µs healthy sweep / ≈300µs bench_accurate) is formally documented as UNATTRIBUTED after ruling out, with measurement: scheduler (not in bench path), spawn-hop idle (1.5–2.6µs) and under load (Δ+7.6µs±noise, 8 rotated rounds), per-request allocations (ctx build ~2.9µs/43 allocs — real CPU, wrong magnitude), TCP_NODELAY (both leave Windows default; actix-http 3.19 default None), and wire framing/write pattern (this section). Throughput equal; p99 favours Aether at mid loads. No further blind hypothesis-chasing: investigation STOPPED by Hamza's stop-if-inconclusive rule; any future dig requires a new measurable hypothesis with pre-declared rules AND tools that can touch it (elevated capture or gated instrumented build).
Consequences: Stage B stays deferred (removing the hop buys ≤~20µs p50 by direct measurement, far below the gap); header-materialisation slimming stays registered as an independent, small, gated experiment; priority pivots to the pass-2 audit backlog. - `framework/docs/perf-baseline/BASELINE-2026-10-19.md:114`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| preamble | 1 | 1 |
| Performance Baseline — 2026-10-19 (pre-optimization) | 2 | 1 |
| Code state | 6 | 3 |
| Tests state | 11 | 3 |
| Benchmark baseline (accurate matrix, raw output in `bench-accurate-2026-10-19.txt`) | 16 | 1 |
| Experiment protocol (binding) | 29 | 6 |
| Experiment results log | 37 | 0 |
| E1 — Date caching (response.rs, 2026-10-19) | 39 | 5 |
| E1b — spawn cost measurement (no code change, `spawn_cost` bin) | 46 | 2 |
| E2 investigation (no code change) — corrected measurements + semantics audit | 50 | 8 |
| Stage 0 — behavior-pinning contract tests (delivered 2026-10-19, zero production-code change) | 64 | 9 |
| Stage A — stable re-measurement of the CURRENT build (session 3, 2026-10-19) | 77 | 9 |
| Blast-radius test on the CURRENT path (contract suite now 7 tests, all green) | 89 | 5 |
| p50 root-cause investigation (session 5, 2026-10-19) — Hamza's option (ب), no production code touched | 96 | 10 |
| #37 step 1 — wire-level response comparison, PRE-DECLARED VERDICT RULES (session 5) | 113 | 6 |

per-file cap: 577 quoted decision lines

