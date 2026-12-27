# Release-candidate summary — 2026-12-05 (smart summary, RC preparation day)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-12-05-release-candidate-summary.md`
- role: governance-notes / kind: markdown / status: live
- size: 24.1 KiB, 427 line(s), sha256 `622ada87e511`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- Status: preparation only. No commit, no push, no publish decision was made today. This note is the one-page state of the latest tree, written so the publish decision can be taken on evidence instead of memory. It does not replace the register (`2026-10-21-improvement-register.md`), `TRACK_INDEX.md` or `WORKING_CONTEXT.md`. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:3`

## Headings

- # Release-candidate summary — 2026-12-05 (smart summary, RC preparation day)
- ## 1. Current truth (governance ledgers)
- ## 2. The latest tree, measured today (2026-12-05, this host)
- ## 3. Vision vs reality, honestly (per the 2026-11-04 record in OWNER_VISION.md)
- ## 4. Measurement vs Actix — today
- ## 5. What "minimized strong version" means for this publish
- ## 6. Deliberately out of this publish
- ## 7. Publish checklist (remaining, in order)
- ## 8. Cause investigation after today's round (owner asked for solutions)
- ## 8b. Targeted micro-benchmarks (2026-12-18)
- ## 8c. In-server counters under real load (2026-12-18)
- ## 9. Whole-workspace analysis pass (2026-12-18)

## Key lines (verbatim)

- [decision] Problems open: 3 — PROB-0012 (Linux never executed; cross-check only, and the owner deferred Linux to phase 2 on 2026-11-24), PROB-0037 (bounded admission walk window 32/64: simulator p99 cost known, serve-path benefit unpriced), PROB-0038 (deep admission queue below offer, attributed 2026-11-09 to the shape at/above this box's capacity; off-box confirmation was not run). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:12`
- [verdict] `cargo check --workspace --all-targets` (from `framework/`): exit 0. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:27`
- [number] Governance Python suite (`python -B -m unittest discover -s .project-governance/tools/tests`): **295 tests, OK** (201 s). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:29`
- [verdict] Gate rungs run by their named commands (host was busy during the measurement/gate pass, so no quiet-host measurement was added): `cargo fmt --check` exit 0; `cite_check.py` exit 0 (123 citations / 17 documents / 0 findings; names 395 qualified + 1478 bare); `evidence_check.py` exit 0 (36 documents, 0 findings); `count_check.py` exit 0 (6 documents, 0 findings); `cargo clippy --workspace --all-targets -- -D warnings` exit 0 (2026-12-18). `gates.sh` itself was not run (no `bash` on this host). Any measurement rerun still needs a quiet host. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:32`
- [verdict] Build speed without losing effectiveness: `[profile.release-fast]` added in `framework/Cargo.toml` (inherits `release`; thin LTO, 16 codegen units, incremental). The shipped `release` profile is unchanged (fat LTO, codegen-units 1). Validated with `cargo check --profile release-fast -p aether-http` (exit 0). Dev iteration stays on `cargo run`/`cargo check`, which are already fast. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:40`
- [verdict] Owner-requested run, 2026-12-05, completed today (compare_arms exit 0; `check_arms_run.ps1` exit 0 with `-Arms aether,aether_self,actix`, the arms this run asked for): `framework/tools/compare_arms.ps1 -Arms aether,actix -Rate 3000 -Connections 8,64 -Duration 8 -Reps 5 -SelfArm -OutDir framework/target/compare-arms-2026-12-05-rc` — the same shape as the certified Track 211 round (3000/s fixed offered, 8s, 8 and 64 connections), with `aether_self` as the harness zero. Header decision of 2026-11-05 (measure as shipped, option (a)) stands: Aether's extra `; charset=utf-8` and `X-Request-ID` are part of the measured difference; the header-cell isolation round remains a separate experiment. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:75`
- [decision] Provenance label, per the 2026-10-24 ruling: this is an agent-run measurement at the owner's request today. It does not enter a governance record as a certified result unless the owner delegates its disposition the way Track 211 did for its one round. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:87`
- [decision] Checker reading (band = |aether_self − aether|/aether per shape; a candidate must clear it in both shapes with the same sign; advisory yardstick, not a statistical test): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:105`
- [decision] Fixed-rate reading only: every arm delivered the offered 3000/s, so this round ranks cost at equal load, never throughput. Headers decision of 2026-11-05 stands in every row (Aether's `; charset=utf-8` and `X-Request-ID` included); the header-cell isolation round was not run today. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:116`
- [number] Prior certified reading (Track 211, 2026-11-13): median p50 Aether 491 µs vs Actix 421 µs at 8 connections, 500 vs 427 µs at 64, both delivering ~2999/s; p99, cpu/req and Actix RSS inside the same-binary band. Gap ≈ 70–73 µs, shape-invariant. The 2026-11-16 consultation diagnosed only a mechanism class (wait/wake handoff, not CPU) and prescribed an owner-run three-rung ladder; that ladder's pre-registration evolved into Causal #364 under `C:/tmp/profgen` (v3.6 remediated draft, two independent reviews still pending a written PASS — see §6). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:121`

## Decision coverage (verbatim)

### Release-candidate summary — 2026-12-05 (smart summary, RC preparation day) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:1`

Status: preparation only. No commit, no push, no publish decision was made today.
This note is the one-page state of the latest tree, written so the publish decision
can be taken on evidence instead of memory. It does not replace the register
(`2026-10-21-improvement-register.md`), `TRACK_INDEX.md` or `WORKING_CONTEXT.md`. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:3`

### 1. Current truth (governance ledgers) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:8`

- Requirements open: 1 — REQ-0001, the full re-engineering mission (10 phases,
  competing with Axum/Actix at production-ready parity). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:10`

- Problems open: 3 — PROB-0012 (Linux never executed; cross-check only, and the
  owner deferred Linux to phase 2 on 2026-11-24), PROB-0037 (bounded admission
  walk window 32/64: simulator p99 cost known, serve-path benefit unpriced),
  PROB-0038 (deep admission queue below offer, attributed 2026-11-09 to the
  shape at/above this box's capacity; off-box confirmation was not run). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:12`

- Proposals open: 0. Criticisms open: 0. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:17`

- Latest recorded track in governance: 213 (2026-11-18, digest-layer repair).
  Event log's last entries close PROB-0042 (2026-11-22). `WISDOM.md` was
  regenerated 2026-11-24 from 15 documents. There is no Track 214 yet. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:18`

### 2. The latest tree, measured today (2026-12-05, this host) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:22`

- HEAD: `9ba90f7` ("governance: record track 171 and the admission-window
  trade-off"). Everything since is uncommitted: 48 tracked files modified
  (+6,193 / −481) and 28 untracked entries (76 porcelain lines in total). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:24`

- `cargo check --workspace --all-targets` (from `framework/`): exit 0. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:27`

- `cargo test --workspace`: **990 passed / 0 failed / 1 ignored** over 64 suites. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:28`

- Governance Python suite
  (`python -B -m unittest discover -s .project-governance/tools/tests`):
  **295 tests, OK** (201 s). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:29`

- Gate rungs run by their named commands (host was busy during the
  measurement/gate pass, so no quiet-host measurement was added): `cargo fmt
  --check` exit 0; `cite_check.py` exit 0 (123 citations / 17 documents /
  0 findings; names 395 qualified + 1478 bare); `evidence_check.py` exit 0
  (36 documents, 0 findings); `count_check.py` exit 0 (6 documents,
  0 findings); `cargo clippy --workspace --all-targets -- -D warnings`
  exit 0 (2026-12-18). `gates.sh` itself was not run (no `bash` on this
  host). Any measurement rerun still needs a quiet host. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:32`

- Build speed without losing effectiveness: `[profile.release-fast]` added
  in `framework/Cargo.toml` (inherits `release`; thin LTO, 16 codegen
  units, incremental). The shipped `release` profile is unchanged (fat LTO,
  codegen-units 1). Validated with
  `cargo check --profile release-fast -p aether-http` (exit 0). Dev
  iteration stays on `cargo run`/`cargo check`, which are already fast. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:40`

- Release arm sizes on disk (fat LTO profile): `aether_arm.exe` 3.17 MB and
  `actix_arm.exe` 3.12 MB (both built from the current source at their last
  build; today's runs recorded their SHA-256 in `binaries.txt` and the
  checker re-matched them). No strip decision yet (§5). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:46`

### 3. Vision vs reality, honestly (per the 2026-11-04 record in OWNER_VISION.md) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:51`

1. Multi-protocol engine (HTTP/1.1 + HTTP/2 + WebSocket on one port): delivered.
   Declined on RFC grounds and documented: `Upgrade: h2c`, server push.
   HTTP/3: not implemented (no QUIC engine in the workspace). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:53`

2. Zero-copy parsing: delivered half. SIMD: does not exist (`core::arch` has no
   hit in any `.rs` file; `validation` word-scan is historical naming). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:56`

3. Custom arena/thread-local allocator: `RequestArena` exists and is tested but
   is **not on the served path**; no `#[global_allocator]` in the framework. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:58`

4. Bitwise routing: delivered (u64 method bitmask). Fast non-cryptographic
   hashing: absent (standard-library default hash everywhere internal). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:60`

5. Resilience/backpressure/security: delivered and wire-pinned, with the one
   named hole being platform — everything is verified on Windows only
   (PROB-0012). permessage-deflate: not implemented, owner-deferred until the
   framework problems are closed and Aether beats Actix by a measured margin. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:62`

6. Multi-agent process: in force (independent review per cycle recorded,
   experiments under `C:/tmp`, owner measures performance). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:66`

`framework/README.md` states the same limits publicly (no HTTP/3, no h2c
upgrade, no permessage-deflate, WebSocket over HTTP/2 answers 400) — that
honesty is part of the publishable surface and stays. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:69`

### 4. Measurement vs Actix — today - `.project-governance/notes/2026-12-05-release-candidate-summary.md:73`

Owner-requested run, 2026-12-05, completed today (compare_arms exit 0;
`check_arms_run.ps1` exit 0 with `-Arms aether,aether_self,actix`, the arms
this run asked for):
`framework/tools/compare_arms.ps1 -Arms aether,actix -Rate 3000
-Connections 8,64 -Duration 8 -Reps 5 -SelfArm
-OutDir framework/target/compare-arms-2026-12-05-rc`
— the same shape as the certified Track 211 round (3000/s fixed offered,
8s, 8 and 64 connections), with `aether_self` as the harness zero.
Header decision of 2026-11-05 (measure as shipped, option (a)) stands:
Aether's extra `; charset=utf-8` and `X-Request-ID` are part of the measured
difference; the header-cell isolation round remains a separate experiment. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:75`

Provenance label, per the 2026-10-24 ruling: this is an agent-run measurement
at the owner's request today. It does not enter a governance record as a
certified result unless the owner delegates its disposition the way Track 211
did for its one round. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:87`

Accepted medians (usable reps; Actix c8 is 4/5 — rep 5 NOT-DELIVERED on the
generator's lag rule, inside the declared bars: block-carried rejections
1/15 at the declared maximum 1; box CPU median 40.2% c8 / 54.1% c64): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:92`

| arm | conns | reps | rps | p50 µs | p99 µs | cpu µs/req | peak MB | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:96`

|---|---:|---:|---:|---:|---:|---:|---:| - `.project-governance/notes/2026-12-05-release-candidate-summary.md:97`

| aether | 8 | 5 | 2999.1 | 591.0 | 3507.0 | 291.0 | 6.6 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:98`

| aether_self | 8 | 5 | 2999.2 | 564.0 | 2460.0 | 294.9 | 6.7 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:99`

| actix | 8 | 4 | 2999.3 | 450.0 | 1935.0 | 300.2 | 7.3 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:100`

| aether | 64 | 5 | 2999.5 | 380.0 | 4377.0 | 178.4 | 8.9 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:101`

| aether_self | 64 | 5 | 2999.5 | 330.0 | 2473.0 | 170.6 | 9.0 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:102`

| actix | 64 | 5 | 2999.1 | 357.0 | 2174.0 | 223.3 | 7.8 | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:103`

Checker reading (band = |aether_self − aether|/aether per shape; a candidate
must clear it in both shapes with the same sign; advisory yardstick, not a
statistical test): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:105`

- p50: Actix lower in both medians (−0.24× c8, −0.06× c64) but inside the
  c64 self band (0.13×) — **no difference measurable in this round**. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:109`

- p99: Actix lower in both (−0.45×, −0.50×) — **candidate**. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:111`

- cpu/req: Actix higher in both (+0.03×, +0.25×) — **candidate** (Aether
  cheaper per request; the c8 margin is barely above its 0.01× band). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:112`

- peak MB: signs differ by shape — not a candidate. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:114`

Fixed-rate reading only: every arm delivered the offered 3000/s, so this
round ranks cost at equal load, never throughput. Headers decision of
2026-11-05 stands in every row (Aether's `; charset=utf-8` and
`X-Request-ID` included); the header-cell isolation round was not run today. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:116`

Prior certified reading (Track 211, 2026-11-13): median p50 Aether 491 µs vs
Actix 421 µs at 8 connections, 500 vs 427 µs at 64, both delivering ~2999/s;
p99, cpu/req and Actix RSS inside the same-binary band. Gap ≈ 70–73 µs,
shape-invariant. The 2026-11-16 consultation diagnosed only a mechanism
class (wait/wake handoff, not CPU) and prescribed an owner-run three-rung
ladder; that ladder's pre-registration evolved into Causal #364 under
`C:/tmp/profgen` (v3.6 remediated draft, two independent reviews still
pending a written PASS — see §6). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:121`

### 5. What "minimized strong version" means for this publish - `.project-governance/notes/2026-12-05-release-candidate-summary.md:130`

Not a feature cut. The vision's own order is feature parity first, efficiency
second, and the principal directive ranks features last — so the publishable
minimum is: the full delivered surface above, with scratch excluded and the
already-tight release profile kept (`opt-level 3`, fat LTO, codegen-units 1,
`panic = "unwind"` required by the catch-unwind request path). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:132`

Untracked entries classified for the commit decision (owner approval required
before any commit; none was made today): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:138`

- **Publish assets (real work, currently untracked):** `framework/benchmarks/
  comparators/`, `framework/tools/{compare_arms,check_arms_run,admission_ab}.ps1`,
  `framework/tools/tests/`, `framework/tests/examples/sched_serve.rs`, five new
  fuzz seeds under `framework/fuzz/corpus/http_parse/` (Track 207),
  `.project-governance/tools/digest_corpus.py` + its tests, the Nov 13–22
  governance notes, `digests/`, `WISDOM.md`, and `agent-team/` code
  (its `jobs/`, `routine/` and `consults/` transcripts are already gitignored). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:141`

- **Scratch to exclude:** `units.jsonl` at the repository root (untracked, not
  gitignored — recommend ignoring or removing before publish; not deleted
  today), everything under `framework/target/` (already ignored). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:148`

- **Tracked modifications** (48 files) are the Nov 9–18 code/docs/governance
  work and ride along with the assets above as one reviewed set, not cherry-picked. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:151`

Candidate micro-change, NOT applied today: `strip` in `[profile.release]`.
It only removes symbols (binary size), but this tree has no measured binary-size
baseline on record today, and the measurement above must describe the shipped
profile — so strip waits for a size measurement and an owner decision. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:154`

### 6. Deliberately out of this publish - `.project-governance/notes/2026-12-05-release-candidate-summary.md:159`

- Causal #364 v3.6 (`C:/tmp/profgen/causal-v36`): remediated draft, offline
  43/43 revalidation and 207+10 mutants on record, but **no fresh independent
  PASS** — the two final reviews were launched on isolated copies and no
  verdict file exists on disk. Not frozen, not built, not run. It does not
  enter governance until a PASS is verified (then as its own track, by the
  four-place stage close). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:161`

- Linux execution (phase 2, owner decision), SIMD, served-path arena, fast
  hashing, permessage-deflate, HTTP/3: all remain open vision items, stated
  as open in the README/matrix. A publish today ships the delivered surface
  with honest limits — it does not claim the full vision is finished. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:167`

### 7. Publish checklist (remaining, in order) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:172`

1. This measurement completes and `check_arms_run.ps1` accepts the run;
   owner decides whether its disposition is recorded (Track 211 precedent)
   or kept session-local (Track 210 default). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:174`

2. Full gate equivalents run: fmt, clippy, cite, evidence, counts
   (needs `bash` for `gates.sh`, or each rung run by its named command). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:177`

3. Owner approves the commit scope in §5 (assets + tracked modifications,
   scratch excluded) — commit/push only then. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:179`

4. Optional `strip` decision with a measured before/after binary size. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:181`

5. Stage close in governance: register Track section + `TRACK_INDEX.md` row
   (+ `done` for any PROB the stage actually closes — none is expected to
   close today), then regenerate `WISDOM.md`. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:182`

### 8. Cause investigation after today's round (owner asked for solutions) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:186`

Established today: the p99 gap has no CPU counterpart (Aether cpu/req is the
cheaper candidate), so the excess latency is waiting, not instructions —
same signature as the 2026-11-16 consultation (wake/handoff class; switch
count priced at 3.126 µs cannot carry it). Ruled out for the certified arm by
that consultation and today's code read: Nagle/delayed-ACK, timer
granularity, hot handler functions, and the admission layer (`dispatch`
guard is `None` unless scheduling is opted in, `serve.rs:887`). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:188`

Code facts read today (candidates, not yet priced): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:196`

- `ReadAheadWatch` is armed for every request with nothing buffered behind
  it (`app.rs:2951-2955`) and polled ahead of the handler in every select
  iteration (`serve.rs:954`, biased), each poll a real `poll_read`
  (`serve.rs:200`). Its contract is early abrupt-peer detection; the
  fallback (write-time detection) is documented at `serve.rs:156-157`. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:198`

- A handler deadline `tokio::time::sleep` is built per request
  (`serve.rs:930`) even when the handler completes on its first poll. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:203`

- `next_request_id()` performs one 20-byte `String` allocation per request
  (`app.rs:70-76`, its own comment records the measurement). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:205`

- Runtime is `new_multi_thread` with `config.workers` (`app.rs:2208-2211`),
  the same worker count the Actix arm settled on (8) in today's round. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:207`

Source-level finding (2026-12-18, read from the local cargo registry, no
build): Actix's runtime is thread-per-core by construction. `actix-rt`
builds one `Builder::new_current_thread()` runtime plus a `LocalSet` per
worker (`actix-rt-2.15.0/src/runtime.rs:23`) on its own OS thread
(`arbiter.rs:172`), so its workers never steal each other's tasks. Aether
uses `new_multi_thread` with work stealing, and the measured context
switches per request reflect it (Aether 1.33-1.45 vs Actix 1.10-1.11 in the
accepted rounds). This is a mechanism-level explanation of the wait-shaped
p99 gap, consistent with the 2026-11-16 consultation's wake/handoff class.
The architectural lever is therefore F-20 (thread-per-core placement),
which needs an owner-run measurement of a variant; the affinity experiment
below is only its first approximation (it removes migration, not stealing). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:210`

Experiment D (run and REFUTED 2026-12-18): worker CPU affinity.
Isolated copy `C:/tmp/aether-exp-affinity/framework`; `build_runtime` pins
each worker to one CPU via `SetThreadAffinityMask` (narrow `cfg(windows)`
FFI) only when `AETHER_PIN_CORES` is set to a non-empty value other than
`0`; the default runtime is unchanged. Its lib suite is 112/112 in the
copy. Two checker-accepted A/B rounds (8 conns x 3 reps x 5 s, same session):
pinned vs default medians for the Aether arm were p50 729 vs 589 us,
p99 5786 vs 1988 us, cpu 333 vs 375 us/req, context switches 0.850 vs 1.229
per request. Pinning did cut switches (the mechanism is real) but latency
got worse, plausibly because the OS can no longer rebalance a busy worker
against an idle core. The pre-declared CONFIRM criteria required p99 to
improve in both shapes; it did not. **Disposition: not adopted, kept only
in the isolated copy.** The lesson is recorded here rather than retried:
migration was not the p99 carrier. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:223`

Experiments queued, in order, each isolated under `C:/tmp` per the research
protocol (variant arm vs base in one session, correctness tests first,
independent review before any merge decision): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:238`

A. Header-cell round (run 2026-12-05, c8 only, 30/30 rows written):
   `aether_base/nid/nct/norm/flat` + actix, 3000/s, 5 reps — meant to price
   `X-Request-ID`, the charset suffix, and the allocator counter's own cost.
   **Checker verdict: NOT CERTIFIABLE** — `aether_nid` 3/5 usable (needs 4)
   and 4 rejected rows in the block against a declared maximum of 1, all
   four the generator's lag rule firing at 2697–2941 µs against a 2666 µs
   slot, box CPU median 43.8% (max 60.9%). Per the checker's rule a rejected
   run is re-run, not read: the driver-printed medians are not quoted as
   effects here (they also show no consistent direction — removing headers
   did not lower the medians). Rerun on a quiet host before any header
   conclusion or code change on header grounds.
B. First-poll fast path variant: poll the handler once before building the
   deadline sleep and arming the select loop; instant handlers (the
   benchmark shape, and the common case) skip timer registration and the
   watch poll, pending handlers enter today's loop unchanged a few µs
   later. Watch/deadline semantics for slow handlers are preserved by
   construction; existing timeout/peer-gone/body tests are the gate.
C. Three-rung park-depth ladder (owner-run form from the consultation):
   8w@3000 anchor → 8w@375 → 1w@375. If the gap moves with park depth, the
   wake/handoff hop is named and the fix targets runtime/task placement
   (thread-per-core is the already-known F-20 direction, needing the worker
   sweep first); if it does not move, B's variant and the watch ablation
   become the prime suspects to price individually. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:242`

Applied atomic hot-path changes on 2026-12-18 (uncommitted, all verified by
the full suite): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:266`

- `serve.rs` first-poll fast path: an instantly-ready handler is answered
  before the handler-deadline timer and the peer-watch select loop are armed
  (the p99/wait candidate from §8 above). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:269`

- `Response.headers` value type `String` -> `Cow<'static, str>` (`http/
  response.rs` and every producer): static header values (Content-Type,
  Retry-After, Connection, Accept-Ranges) no longer allocate per response.
  **This is a breaking change to a public field type** (0.x crate); it is
  documented here and the whole workspace was migrated and tested. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:272`

- `next_request_id()`: `format!` -> fixed-width manual hex (one allocation,
  no fmt machinery); `app.rs` empty-body path returns `Bytes::new()` instead
  of copying an empty slice; `post_process` skips the `retain` scan when no
  duplicate `X-Request-ID` exists; `http2.rs` header values borrow valid
  UTF-8 instead of `String::from_utf8_lossy` per value; cookie component
  percent-encoding writes hex directly instead of a `format!` per byte. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:277`

- `AetherConfig::display_host()/display_addr()`: terminal display maps
  `0.0.0.0`/`::` to loopback without changing the bind address. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:283`

Verification after the changes: `cargo check --workspace --all-targets`
clean; `cargo test --workspace` **990 passed / 0 failed / 1 ignored**;
`cargo clippy --workspace --all-targets -- -D warnings` exit 0. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:286`

Measurement re-run (dev-light, 8 conns x 3 reps x 5 s, 2026-12-18): still
inconclusive under host noise (box CPU ~52-58 %); no performance claim is
made for these changes. Per the priority directive, they stay uncommitted
candidates until a quiet A/B round accepts them. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:290`

### 8b. Targeted micro-benchmarks (2026-12-18) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:295`

Added `framework/benchmarks/benches/http_hotpath_bench.rs` (criterion,
registered in `framework/benchmarks/Cargo.toml`) to measure only the
suspected stages in isolation rather than whole rounds. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:297`

Observed on this host (20 samples, noisy box, so treat as order of
magnitude): - `.project-governance/notes/2026-12-05-release-candidate-summary.md:301`

| stage | time | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:304`

|---|---| - `.project-governance/notes/2026-12-05-release-candidate-summary.md:305`

| `http1_parse_small_get` | ~0.94 us | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:306`

| `http1_write_json_response` | ~0.22 us | - `.project-governance/notes/2026-12-05-release-candidate-summary.md:307`

Reading: the byte-level request path costs about 1.2 us per request. A full
request's p50 is ~600 us and the arm's server cpu/req is hundreds of us, so
even making parse+write free would move the total by ~0.2 %. Conclusion
(evidence-based): further byte-level micro-optimization of the parser or
head writer cannot close the p99 gap; the remaining cost lives in
waiting/scheduling/system-call territory (consistent with the wake/handoff
diagnosis and the refuted affinity experiment). The next instrument that
can actually name it is a sampling profile (ETW/WPR on Windows) of the
server process during a load run - owner-run or with the owner's tooling. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:309`

### 8c. In-server counters under real load (2026-12-18) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:319`

Checker: p50, p99 and cpu/req show no measurable difference in this round.
Two readings support the handoff hypothesis: with a single worker Aether's
context switches per request fall to 1.02 (from 1.25 at eight workers,
matching Actix's ~1.08), and the p99 gap disappears (Aether numerically
lower). Caveats: low rate means low request counts, the box is still busy,
and the 8w@375 rung of the ladder was not run, so park depth and worker
count are not yet fully separated. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:358`

### 9. Whole-workspace analysis pass (2026-12-18) - `.project-governance/notes/2026-12-05-release-candidate-summary.md:366`

Checked, with commands and their real results: - `.project-governance/notes/2026-12-05-release-candidate-summary.md:368`

- Compilation: `cargo check --workspace --all-targets` clean. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:370`

- Lints: `cargo clippy --workspace --all-targets -- -D warnings` exit 0. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:371`

- Behaviour: `cargo test --workspace` 990 passed / 0 failed / 1 ignored
  (the ignored test is pre-existing) across 64 suites. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:372`

- Governance: `validate` exits 1 with exactly its four pinned findings
  (two recycled PROB ids, REQ-0001 allocated three times, the open-vs-history
  consequence) - the designed state recorded in OWNER_VISION.md, not a new
  defect. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:374`

- Hot-path allocation review (parser, response writer, serve loop,
  connection loop): the `Host` retain in the parser runs only for
  absolute-form targets (parser.rs:470-486); empty `HashMap`s and
  `Extensions::new()` do not allocate; `Extensions` is `Option<Box<..>>`.
  Remaining per-request allocations are structural: the request-id String,
  the owned header-value store, a non-empty body copy, the response header
  Vec and the JSON body. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:378`

- Unsafe census: after this pass the framework's own sources have unsafe
  only in `core/src/arena.rs` (allocator, unit-tested) and the benchmark
  counter arm; the request-id construction was rewritten to safe code
  (`str::from_utf8` on hex digits). - `.project-governance/notes/2026-12-05-release-candidate-summary.md:385`

- Mutex unwraps in `serve.rs` are the WebSocket upgrade handoff lock
  (poison-only panics), not the benchmark hot path. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:389`

- `ReadAheadWatch::scratch` is now `[MaybeUninit<u8>; 1024]` read through
  `ReadBuf::uninit`, so a request pays no 1 KiB zeroing unless it actually
  polls the socket; `filled()` exposes only written bytes. Re-verified:
  aether lib 112, http_e2e 108, http2_e2e 90, tls_e2e 15, all green. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:391`

- Rejected experiment (recorded per the vision's "record failed experiments"):
  replacing `Response.headers`' `Vec` with an inline `SmallVec<[..; 8]>` to drop the
  per-response heap allocation. It compiles and all tests pass, but `clippy
  -D warnings` refused it: the inline capacity grows `Response` to ~408 bytes,
  and the `Result<_, Response>` error variants cross the large-err threshold.
  Copying ~300 extra bytes per response is a worse trade than one small
  allocation, so it was reverted; `Vec` stays. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:395`

- The HTTP/1 head writer no longer uses the `fmt` machinery: status line,
  header names and `Content-Length` are appended as bytes with a hand-written
  decimal formatter (`push_decimal`), and the date reuses the existing
  thread-local per-second cache. The wire format is unchanged and pinned by
  the http crate's own byte-for-byte tests. Final full suite after this:
  **990 passed / 0 failed / 1 ignored** across 64 suites. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:402`

Not changed, deliberately: assembly/SIMD, thread-per-core placement,
request-arena on the served path, header defaults - all require a profile or
owner measurement first (OWNER_VISION principal directive), and no such
measurement exists yet. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:409`

- Chunked-body framing (`encode_chunk`) writes the hex size with a hand-written
  formatter instead of `write!`; the chunked tests and the streaming e2e suite
  (13) pin the bytes. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:414`

- `Response::add_static_header` plus a `Cow`-aware `set_unless_present` in the
  security middleware: static header values (the security defaults, HSTS,
  `Connection`, `Vary: Accept-Encoding`, static `Cache-Control`) are now
  `Cow::Borrowed` instead of a heap `String` each. The CSP path still owns
  only when a nonce is actually substituted. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:417`

Final state of this pass (2026-12-18): `cargo fmt --check` exit 0 after
formatting the edited files; `clippy -D warnings` exit 0; full suite
990 passed / 0 failed / 1 ignored. The HTTP/2 raw-URI construction was also
examined: it needs two owned fields regardless of query presence, so no
allocation could be removed there without an API change. - `.project-governance/notes/2026-12-05-release-candidate-summary.md:423`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Release-candidate summary — 2026-12-05 (smart summary, RC preparation day) | 1 | 4 |
| 1. Current truth (governance ledgers) | 8 | 11 |
| 2. The latest tree, measured today (2026-12-05, this host) | 22 | 26 |
| 3. Vision vs reality, honestly (per the 2026-11-04 record in OWNER_VISION.md) | 51 | 18 |
| 4. Measurement vs Actix — today | 73 | 47 |
| 5. What "minimized strong version" means for this publish | 130 | 23 |
| 6. Deliberately out of this publish | 159 | 10 |
| 7. Publish checklist (remaining, in order) | 172 | 11 |
| 8. Cause investigation after today's round (owner asked for solutions) | 186 | 96 |
| 8b. Targeted micro-benchmarks (2026-12-18) | 295 | 18 |
| 8c. In-server counters under real load (2026-12-18) | 319 | 7 |
| 9. Whole-workspace analysis pass (2026-12-18) | 366 | 56 |

per-file cap: 577 quoted decision lines

