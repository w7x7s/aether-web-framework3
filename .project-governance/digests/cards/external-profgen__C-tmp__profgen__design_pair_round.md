# Paired Aether/Actix round — design (awaiting owner approval; nothing run yet)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/design_pair_round.md`
- role: external-profgen / kind: markdown / status: external
- size: 19.5 KiB, 304 line(s), sha256 `757296d6479d`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Status: proposed. No production file is edited by this design; no round has run. - `C:/tmp/profgen/design_pair_round.md:3`

## Headings

- ### 3b. There is no neutral in-product seam for Actix
- ### 3c. What we already know about Aether's socket path (same shape, diagnostic tree)
- ## 4. Direction signal: user vs system CPU — not a cause
- ### 4a. What each signal licenses
- ### 4b. Why the identity cannot be the proof
- ### 4c. What would count as causal evidence
- ## 5. Arms, shape, schedule
- ## 6. Gates
- ## 7. Direction matrix (pre-registered; no row names a cause)
- ## 8. Stage 2 — conditional, separate approval
- ## 9. Cost
- ## 10. Exact commands (to be run only after approval)
- ## 11. Execution conditions (owner, 2026-11-15) — binding, and how each is enforced
- ## 12. What happened while running the protocol (disclosed after the independent review)

## Key lines (verbatim)

- [decision] The user/system split is **not** part of this bar. It narrows where to look; it never names a cause (limits in §4b). This block can exclude mechanisms and direct the next measurement; it cannot prove one on its own. - `C:/tmp/profgen/design_pair_round.md:17`
- [number] The two prices are what turn a resolved count delta into a CPU bound. Both were measured out of product, with a control run that differs only in whether the blocking path is taken. The price enters only as a multiplier on an upper bound, so its own scatter is checked against that use: at the largest switch price observed on this box (3.67 µs) the bounds are 1.65/1.55 µs against `|dCPU|` 3.91/30.60, and the c8 exclusion would need 8.67 µs per switch (c64: 72.3). Full arithmetic and the two executions behind 2.81 vs 3.126 are in `unitcost/PROVENANCE.md`. - `C:/tmp/profgen/design_pair_round.md:39`
- [decision] same 20-byte body on both arms; header differences (Aether `Content-Type: application/json; charset=utf-8` + `X-Request-ID`) are the frameworks' own output, reported with the exact response byte length per arm and never normalized. - `C:/tmp/profgen/design_pair_round.md:134`
- [decision] Extension rule (pre-registered): if the observed `MDE` at c64 exceeds 20 µs, add reps in blocks of 3 up to 15; report final n and MDE. Never add reps after seeing which direction the delta points. - `C:/tmp/profgen/design_pair_round.md:142`
- [decision] **G2 ruler sanity**: `user_s + system_s = cpu_s` per row; per-request figures derived from raw deltas, never from a stored ratio; quantum documented. - `C:/tmp/profgen/design_pair_round.md:152`
- [number] **Extension triggered.** The rule in §5 fired on the n=9 report: c64 CPU MDE 25.37 µs > 20 µs. The final n was fixed by the rule regardless of direction, but the number was read from a report that also printed the deltas' signs. The retained files cannot show the extension was chosen blind to direction; they can show the rep count did not depend on it. - `C:/tmp/profgen/design_pair_round.md:271`
- [number] **Exclusion arithmetic widened once.** The interim report priced a bound as `|median| + MDE`; after that look and before the extension it became `|median| + max(MDE, self-band edge)`. A wider bound only makes exclusion harder: the switch bounds went 0.86 → 1.41 µs (c8) and 0.94 → 1.32 µs (c64), the c64 fault bound went 0.01 → 0.02 µs (0.0131 → 0.0185) and the c8 fault bound stayed at 0.01 as printed (0.0063 → 0.0080, both round to two decimals). No verdict changed. The interim file `pair/report_pair.txt` is retained exactly as generated and is not byte-reproducible from the current `report_pair.py`. - `C:/tmp/profgen/design_pair_round.md:277`
- [number] **Correction to the extension harness docstring.** `run_pair_ext.py` says the extension "cannot widen the bar". Wrong: the self-band is a range over n samples, and two rows widened (c64 p95 228 → 366 µs; c64 fault/req 0.0048 → 0.0080). The harness is retained unedited because its sha256 is pinned in `pair_ext/identity.json`; this note is the correction. - `C:/tmp/profgen/design_pair_round.md:286`

## Decision coverage (verbatim)

# Paired Aether/Actix round — design (awaiting owner approval; nothing run yet) - `C:/tmp/profgen/design_pair_round.md:1`

Date: 2026-11-15. Status: proposed. No production file is edited by this design; no round has run. - `C:/tmp/profgen/design_pair_round.md:3`

## 1. Question and decision rule - `C:/tmp/profgen/design_pair_round.md:5`

Question: does the difference in **system-call population** or **context switches** explain the
Aether−Actix performance gap at equal offered load? - `C:/tmp/profgen/design_pair_round.md:7`

A cause is accepted only when both hold (not correlation alone): - `C:/tmp/profgen/design_pair_round.md:10`

1. the paired quantity's median change exceeds `max(MDE, self-band)` with ≥ n−1 of n signs agreeing; - `C:/tmp/profgen/design_pair_round.md:12`

2. its mechanism upper bound `Δquantity_per_req × unit_cost` is ≥ `|ΔCPU_per_req|`. - `C:/tmp/profgen/design_pair_round.md:13`

Otherwise the mechanism is *excluded by a number* or the result is reported as **not resolved**. - `C:/tmp/profgen/design_pair_round.md:15`

The user/system split is **not** part of this bar. It narrows where to look; it never names a cause
(limits in §4b). This block can exclude mechanisms and direct the next measurement; it cannot prove
one on its own. - `C:/tmp/profgen/design_pair_round.md:17`

### 2. What this round does not reopen - `C:/tmp/profgen/design_pair_round.md:21`

- `poll_write` is closed as excluded (V cell: self 90.26/92.23 µs at c8/c64, cpu 82.84/82.77,
  flat across concurrency; bare-tokio control 80.57 cyc / 90.65 wall). No arm changes, no reply-path
  redesign, no optimization work. - `C:/tmp/profgen/design_pair_round.md:23`

- No product-tree edit, no commit, no governance result — every number stays diagnostic. - `C:/tmp/profgen/design_pair_round.md:26`

### 3. Measurement stack and the limits verified today - `C:/tmp/profgen/design_pair_round.md:28`

| quantity | ruler | verified behaviour | - `C:/tmp/profgen/design_pair_round.md:30`

|---|---|---| - `C:/tmp/profgen/design_pair_round.md:31`

| CPU user / system | `psutil.cpu_times()` | quantum 15.625 ms (measured 0.015625); at 24,000 req this bounds error at ~0.65 µs/req; `user+system = cpu_s` | - `C:/tmp/profgen/design_pair_round.md:32`

| context switches | `psutil.num_ctx_switches()` | Windows returns the **total** under the label "voluntary"; `involuntary ≡ 0` is a platform constant, not a finding (psutil source comment: "only voluntary ctx switches are supported"). This corrects the `inv/req = 0.000` column in the last report. | - `C:/tmp/profgen/design_pair_round.md:33`

| context-switch **price** | `unitcost/ctxcheck.exe` event ping-pong minus a permanently-signalled control | `WaitForSingleObject` on an auto-reset event blocks; a std `sync_channel(0)` handoff does **not** (200,000 handoffs → 1,226 switches in the retained run, 2,374 in an earlier run of the same control; both <1.2%), so it cannot price a switch. Event ping-pong: 199,981 blocking switches against the 52-switch control → 199,929 extra switches → **3.126 µs CPU/switch** (±0.078 quantum is resolution only: seven executions of the same ruler span 2.03-3.67 µs, `unitcost/PROVENANCE.md`; kernel share 0.78). | - `C:/tmp/profgen/design_pair_round.md:34`

| page faults | `memory_full_info().num_page_faults` | cumulative; delta verified (624,878 faults in 1 s under an allocating load) | - `C:/tmp/profgen/design_pair_round.md:35`

| soft-fault price | `unitcost/unitcost.exe` pass 2 (no-fault control) subtracted from pass 1 | **0.863 µs CPU/fault**, system share 0.72 | - `C:/tmp/profgen/design_pair_round.md:36`

| socket call counts | none external | see below | - `C:/tmp/profgen/design_pair_round.md:37`

The two prices are what turn a resolved count delta into a CPU bound. Both were measured out of
product, with a control run that differs only in whether the blocking path is taken. The price
enters only as a multiplier on an upper bound, so its own scatter is checked against that use: at
the largest switch price observed on this box (3.67 µs) the bounds are 1.65/1.55 µs against
`|dCPU|` 3.91/30.60, and the c8 exclusion would need 8.67 µs per switch (c64: 72.3). Full
arithmetic and the two executions behind 2.81 vs 3.126 are in `unitcost/PROVENANCE.md`. - `C:/tmp/profgen/design_pair_round.md:39`

### 3a. `GetProcessIoCounters` was tested and is refuted as a syscall counter - `C:/tmp/profgen/design_pair_round.md:46`

`C:\tmp\profgen\rulercheck` (parent reads the child's counters around known call counts): - `C:/tmp/profgen/design_pair_round.md:48`

| child mode | own calls | read_count | write_count | other_count | - `C:/tmp/profgen/design_pair_round.md:50`

|---|---|---|---|---| - `C:/tmp/profgen/design_pair_round.md:51`

| send only | 1000 sends | 0 | 1 | 5 | - `C:/tmp/profgen/design_pair_round.md:52`

| recv only | 1000 recvs | 0 | 1 | 795 | - `C:/tmp/profgen/design_pair_round.md:53`

| send+recv pairs | 1000+1000 | 0 | 1 | 1001 | - `C:/tmp/profgen/design_pair_round.md:54`

| selected non-blocking recv | 1000 | 0 | 1 | 1004 | - `C:/tmp/profgen/design_pair_round.md:55`

Socket sends are not counted at all; receives are counted partially and non-deterministically
(coalescing). It measures data-arrival operations, not calls, so it cannot answer the question and
is dropped. - `C:/tmp/profgen/design_pair_round.md:57`

### 3b. There is no neutral in-product seam for Actix - `C:/tmp/profgen/design_pair_round.md:61`

- actix-web `HttpServer::listen` is fixed to `tokio::net::TcpStream`
  (`actix-web-4.17.0/src/server.rs:634`); actix-server's public builder likewise takes a
  `StdTcpListener` and a `ServerServiceFactory<TcpStream>` (`actix-server-2.10.0/src/builder.rs:301`). - `C:/tmp/profgen/design_pair_round.md:63`

- actix-http's h1 service *is* generic over the IO type (`H1Service<T, …>`,
  `Service<(T, Option<SocketAddr>)>`, `h1/service.rs:29,513`), so a count-only build is possible
  **at the cost of replacing actix-server's accept loop** — a different program from the arm. - `C:/tmp/profgen/design_pair_round.md:66`

### 3c. What we already know about Aether's socket path (same shape, diagnostic tree) - `C:/tmp/profgen/design_pair_round.md:70`

D cell: `poll_write` 1.000 calls/req, 0 Pending; `poll_read` 3.001 calls/req of which ~2 are
`Pending` (readiness re-polls, not syscalls). Both frameworks are therefore at the protocol floor of
**≥1 read + ≥1 write per request**; the question is what each call costs the kernel, and that is
what system CPU measures directly and identically for both. - `C:/tmp/profgen/design_pair_round.md:72`

### 4. Direction signal: user vs system CPU — not a cause - `C:/tmp/profgen/design_pair_round.md:77`

What each half actually contains, on Windows: - `C:/tmp/profgen/design_pair_round.md:83`

- **system** — any kernel-mode execution charged to this process: system calls, page-fault and
  memory-manager work, I/O completion, kernel-side scheduling hand-off, kernel locks. It is not a
  syscall timer and does not count calls. - `C:/tmp/profgen/design_pair_round.md:85`

- **user** — all user-mode instructions: Aether's request path, tokio's runtime, the allocator,
  `serde_json`/`httparse`/`bytes`, the C runtime. It is not "framework code only". - `C:/tmp/profgen/design_pair_round.md:88`

### 4b. Why the identity cannot be the proof - `C:/tmp/profgen/design_pair_round.md:100`

`ΔCPU = Δuser + Δsystem` says which half of the execution time moved; a cause needs a mechanism with
a measured quantity and a priced unit cost, or an intervention. A system-mode excess is consistent
with several mechanisms at once (more calls, more expensive calls, more faults, more kernel
contention), and a user-mode excess with several others. The round may still **exclude** mechanisms
by numbers — e.g. if page faults per request are flat and the syscall population is at the protocol
floor for both arms, neither can carry the gap — but exclusion is not attribution. - `C:/tmp/profgen/design_pair_round.md:102`

### 4c. What would count as causal evidence - `C:/tmp/profgen/design_pair_round.md:109`

1. **A priced mechanism**: `Δquantity/req` resolved beyond `max(MDE, self-band)`, and
   `Δquantity × unit_cost ≥ |ΔCPU|`, with the unit cost measured out of product, not assumed. - `C:/tmp/profgen/design_pair_round.md:111`

2. **An intervention** (stage 3, separate approval): change the suspected mechanism alone and check
   that the outcome moves in the predicted direction *and* magnitude — dose-response, not a
   coincidence of signs. - `C:/tmp/profgen/design_pair_round.md:113`

Either one is a separate claim from this block's result, and is reported separately. - `C:/tmp/profgen/design_pair_round.md:117`

### 5. Arms, shape, schedule - `C:/tmp/profgen/design_pair_round.md:119`

- offered rate 3000/s, duration 8 s → 24,000 requests; connections 8 and 64; `AETHER_WORKERS=8`; - `C:/tmp/profgen/design_pair_round.md:131`

- `openloop_loadgen.exe --url http://127.0.0.1:3901/health --rate 3000 --duration 8
  --connections <c> --expect-file expect.txt`; - `C:/tmp/profgen/design_pair_round.md:132`

- same 20-byte body on both arms; header differences (Aether `Content-Type: application/json;
  charset=utf-8` + `X-Request-ID`) are the frameworks' own output, reported with the exact response
  byte length per arm and never normalized. - `C:/tmp/profgen/design_pair_round.md:134`

Extension rule (pre-registered): if the observed `MDE` at c64 exceeds 20 µs, add reps in blocks of 3
up to 15; report final n and MDE. Never add reps after seeing which direction the delta points. - `C:/tmp/profgen/design_pair_round.md:142`

### 6. Gates - `C:/tmp/profgen/design_pair_round.md:145`

- **G0 identity**: sha256 of every binary and of the loadgen before row 1 and after row 54; the
  process owning the LISTEN socket on the port is the child just started; every row carries the same
  rate/duration/connections/workers. - `C:/tmp/profgen/design_pair_round.md:147`

- **G1 row validity**: `exit=0`, `completed=24000`, `failed=0`, `achieved ≥ 2970`, server stderr
  empty, `host_cpu_max` recorded; any violation rejects the row (and its rep) and is reported. - `C:/tmp/profgen/design_pair_round.md:150`

- **G2 ruler sanity**: `user_s + system_s = cpu_s` per row; per-request figures derived from raw
  deltas, never from a stored ratio; quantum documented. - `C:/tmp/profgen/design_pair_round.md:152`

- **G3 noise/decision**: within-rep `aether − actix` paired delta; median, sd, signed count;
  `MDE = t(0.975, n−1) · sd / √n`; `self-band = [min, max]` of `aether − aether_self`; a claim needs
  `|median| ≥ max(MDE, |self-band| edge)` and n−1 signs. - `C:/tmp/profgen/design_pair_round.md:154`

- **G4 direction split**: `ΔCPU = Δuser + Δsystem` with each term's own MDE; reported as a direction
  signal, never as an attribution (§4, §7). - `C:/tmp/profgen/design_pair_round.md:157`

- **G5 retention**: every raw file kept, sha256 in the manifest, exact reproduction commands, the
  harness's own hash pinned before row 1. - `C:/tmp/profgen/design_pair_round.md:159`

### 7. Direction matrix (pre-registered; no row names a cause) - `C:/tmp/profgen/design_pair_round.md:162`

Unit costs (switch, soft fault) are measured out of product (`cycblock.exe` plus a park/unpark
ping-pong) so the contribution bound is not an assumption. - `C:/tmp/profgen/design_pair_round.md:176`

## 8. Stage 2 — conditional, separate approval - `C:/tmp/profgen/design_pair_round.md:179`

Only if stage 1 **directs** to kernel-side work: a count-only Actix build over `actix-http` h1's
generic IO with our own accept loop (comparator in `C:/tmp`, never the product tree), or an ETW AFD
trace (system-wide, equal overhead, admin). Counts answer "how many", never "how much" — per-call
cost still needs its own measurement. If stage 1 directs to user mode, stage 2 is not run. - `C:/tmp/profgen/design_pair_round.md:181`

### 9. Cost - `C:/tmp/profgen/design_pair_round.md:186`

One block: 54 rows × ~11 s ≈ 10 min, plus a one-time release build of the comparators. Run serially
on a quiet box. Report: per-rep table, paired deltas with MDE and self-band, the user/system
direction split, switches and faults per request, the direction decision, the excluded mechanisms
with their bounds, and the manifest. - `C:/tmp/profgen/design_pair_round.md:188`

## 10. Exact commands (to be run only after approval) - `C:/tmp/profgen/design_pair_round.md:193`

```
# 0. build the two arms and the generator from the current tree (no source edit)
cargo build --release --manifest-path framework/Cargo.toml \
      -p aether-tests --example openloop_loadgen
cargo build --release --manifest-path framework/benchmarks/comparators/Cargo.toml \
      --bin aether_arm --bin actix_arm

# 1. freeze identity
sha256sum framework/benchmarks/comparators/target/release/aether_arm.exe \
          framework/benchmarks/comparators/target/release/actix_arm.exe \
          framework/target/release/examples/openloop_loadgen.exe > identity.txt

# 2. the block (scratch harness, extended in C:/tmp; harness hash pinned first)
python C:/tmp/profgen/run_pair.py --reps 9 --shapes 8,64 --rate 3000 --duration 8

# 3. the report (raw rows -> tables, deltas, MDE, self-band, decision)
python C:/tmp/profgen/report_pair.py > report_pair.txt
python C:/tmp/profgen/gen_manifest.py --round pair >> MANIFEST.txt
```

- source: `C:/tmp/profgen/design_pair_round.md:195`

Harness extension (scratch only, listed so the protocol is pinned): add `cpu_user_s`,
`cpu_system_s`, `cpu_user_us_per_req`, `cpu_system_us_per_req`, `faults`, `faults_per_req`,
`ctx_switches`, `ctx_per_req`, `exe_sha256`, `loadgen_sha256`, `listener_pid`, `banner_workers`,
`run_seq`; replace the `vol/inv` pair with the total (the split does not exist on Windows). - `C:/tmp/profgen/design_pair_round.md:215`

### 11. Execution conditions (owner, 2026-11-15) — binding, and how each is enforced - `C:/tmp/profgen/design_pair_round.md:220`

The owner approved the build and the block after these three conditions. They are part of the
protocol, not commentary: a report that violates one is a failed report regardless of the numbers. - `C:/tmp/profgen/design_pair_round.md:222`

**C1. Exclusion is not proof.** Excluding page faults or syscalls as mechanisms does **not** mean
the remaining cause is Aether or tokio. The cause stays **unresolved** until positive evidence
appears (§4c). Enforcement: the report has a section that may only say "excluded by a number,
bound = X", never "therefore the gap is framework code". Any sentence connecting an exclusion to a
positive attribution is a defect. - `C:/tmp/profgen/design_pair_round.md:225`

**C2. `aether_self` integrity.** The zero arm exists to measure measurement noise and natural
variance, i.e. it defines the self-band. It is **never** subtracted from the `aether − actix` delta,
never used as a rescaling factor, and never used to select, weight or discard rows. Enforcement:
(a) the self-band is printed as its own row set, per shape, with its own median/sd/range; (b) the
decision test in G3 uses `max(MDE, |self-band| edge)` as a *threshold*, not as a correction; (c) no
field in the report is a ratio or difference involving `aether_self` other than `aether −
aether_self` itself; (d) the report states the self-band's width next to every resolved decision so
a reader can see how much of it is noise. - `C:/tmp/profgen/design_pair_round.md:231`

**C3. No result-picking.** All 54 rows are shown, in run order, including outliers and failures.
The only permitted rejection reasons are the pre-registered G0/G1 conditions, each printed with its
reason next to the row it removes. No row is deleted because it disagrees with an expected result,
and a rejected row stays visible with its reason and its raw file name. Enforcement: the report
generator reads `rows.jsonl` in `run_seq` order and emits every row before any aggregate; it has no
filter flag. - `C:/tmp/profgen/design_pair_round.md:240`

**Scope lock.** No product-tree edit, no widening of the experiment; harness edits only in
`C:/tmp`. Enforcement: `identity.json` records `tree_head`, a sha256 of `git diff -- framework`
before row 1 and the same diff after row 54, plus every binary hash; a changed diff hash voids the
block. - `C:/tmp/profgen/design_pair_round.md:247`

**Report categories (owner-required).** The report ends with exactly these four sections, in this
order, and nothing is allowed to migrate between them: - `C:/tmp/profgen/design_pair_round.md:252`

1. **Measured directly** — per-row and paired numbers with their MDE (§6 G3/G4). - `C:/tmp/profgen/design_pair_round.md:255`

2. **Excluded arithmetically** — mechanisms whose upper bound is below `|ΔCPU|`, with the bound. - `C:/tmp/profgen/design_pair_round.md:256`

3. **Causally supported by the evidence** — empty unless a priced mechanism (§4c.1) or an
   intervention (§4c.2) exists. - `C:/tmp/profgen/design_pair_round.md:257`

4. **Still unknown** — everything else, stated as unknown, with the next measurement that could
   close it. - `C:/tmp/profgen/design_pair_round.md:259`

**Base rule.** The goal is not a convincing explanation of the gap; it is knowing what the evidence
can and cannot establish. - `C:/tmp/profgen/design_pair_round.md:262`

### 12. What happened while running the protocol (disclosed after the independent review) - `C:/tmp/profgen/design_pair_round.md:267`

Nothing here edits a rule; it records what the run did, so the record and the artifact agree. - `C:/tmp/profgen/design_pair_round.md:269`

1. **Extension triggered.** The rule in §5 fired on the n=9 report: c64 CPU MDE 25.37 µs > 20 µs.
   The final n was fixed by the rule regardless of direction, but the number was read from a report
   that also printed the deltas' signs. The retained files cannot show the extension was chosen
   blind to direction; they can show the rep count did not depend on it. - `C:/tmp/profgen/design_pair_round.md:271`

2. **Block size.** §5 says "in blocks of 3". The extension ran as one block of six (reps 10-15) so
   that no intermediate look happened. Final n = 15 either way. - `C:/tmp/profgen/design_pair_round.md:275`

3. **Exclusion arithmetic widened once.** The interim report priced a bound as `|median| + MDE`;
   after that look and before the extension it became `|median| + max(MDE, self-band edge)`. A wider
   bound only makes exclusion harder: the switch bounds went 0.86 → 1.41 µs (c8) and 0.94 → 1.32 µs
   (c64), the c64 fault bound went 0.01 → 0.02 µs (0.0131 → 0.0185) and the c8 fault bound stayed
   at 0.01 as printed (0.0063 → 0.0080, both round to two decimals). No verdict changed. The interim file
   `pair/report_pair.txt` is retained exactly as generated and is not byte-reproducible from the
   current `report_pair.py`. - `C:/tmp/profgen/design_pair_round.md:277`

4. **The resolution rule did not change.** `bar = max(MDE, |self-band edge|)` and the n−1 sign
   requirement are identical in `report_pair.py` and `report_pair_n15.py`. - `C:/tmp/profgen/design_pair_round.md:284`

5. **Correction to the extension harness docstring.** `run_pair_ext.py` says the extension "cannot
   widen the bar". Wrong: the self-band is a range over n samples, and two rows widened (c64 p95
   228 → 366 µs; c64 fault/req 0.0048 → 0.0080). The harness is retained unedited because its
   sha256 is pinned in `pair_ext/identity.json`; this note is the correction. - `C:/tmp/profgen/design_pair_round.md:286`

6. **A false identity in the G4 table was fixed in presentation.** `dCPU = dUSER + dSYSTEM` holds
   per row (G2) and on the means; it does not hold between three medians, and the table now says so
   and prints the mean check. - `C:/tmp/profgen/design_pair_round.md:290`

7. **One extra row guard, never triggered.** The generator also refuses a row whose response-mismatch
   count is not zero. That guard is not among the §6 G1 conditions, but it only ever removes rows,
   and zero rows carried a mismatch, so no row and no figure depends on it. - `C:/tmp/profgen/design_pair_round.md:293`

8. **The switch price's precision was overstated in the unit-cost line.** "±0.078 quantum" is the
   CPU quantum on one pair — resolution, not total error. Five further executions of the same ruler
   (same exe, modes and counter, `unitcost/switch_repeat.json`) span 2.03 → 3.67 µs; seven
   executions together span 2.03 → 3.67 µs with median 2.814 and sd 0.52. The 2.814 µs quoted during
   the investigation is execution A of this ruler, 20 s before the retained execution B (3.126 µs);
   the difference is the ruler's own scatter, not a change of method, counter or binary. The price
   only scales exclusion bounds: at the largest observed price they are 1.65/1.55 µs against
   `|dCPU|` 3.91/30.60, and the c8 exclusion would need 8.67 µs/switch (c64: 72.3). No verdict
   changes. Full record: `unitcost/PROVENANCE.md`. - `C:/tmp/profgen/design_pair_round.md:296`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Paired Aether/Actix round — design (awaiting owner approval; nothing run yet) | 1 | 1 |
| 1. Question and decision rule | 5 | 9 |
| 2. What this round does not reopen | 21 | 4 |
| 3. Measurement stack and the limits verified today | 28 | 14 |
| 3a. `GetProcessIoCounters` was tested and is refuted as a syscall counter | 46 | 10 |
| 3b. There is no neutral in-product seam for Actix | 61 | 6 |
| 3c. What we already know about Aether's socket path (same shape, diagnostic tree) | 70 | 4 |
| 4. Direction signal: user vs system CPU — not a cause | 77 | 6 |
| 4a. What each signal licenses | 91 | 0 |
| 4b. Why the identity cannot be the proof | 100 | 6 |
| 4c. What would count as causal evidence | 109 | 6 |
| 5. Arms, shape, schedule | 119 | 8 |
| 6. Gates | 145 | 14 |
| 7. Direction matrix (pre-registered; no row names a cause) | 162 | 2 |
| 8. Stage 2 — conditional, separate approval | 179 | 4 |
| 9. Cost | 186 | 4 |
| 10. Exact commands (to be run only after approval) | 193 | 23 |
| 11. Execution conditions (owner, 2026-11-15) — binding, and how each is enforced | 220 | 35 |
| 12. What happened while running the protocol (disclosed after the independent review) | 267 | 35 |

per-file cap: 577 quoted decision lines

