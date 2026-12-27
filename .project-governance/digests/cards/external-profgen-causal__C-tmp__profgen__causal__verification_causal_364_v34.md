# Verification of Causal #364 v3.4

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 20.6 KiB, 342 line(s), sha256 `3b4ff34fcd0c`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- This record accompanies `design_causal_364_v34.md` and answers the independent review of v3.3 (`review_causal_364_v33.md`, 291 lines, 20,466 bytes, sha256 `e47dfdc14a47255dd1719c359af016620bc3ba7e09bd2e496b20c7e46c69da65`), which returned SHOULD-FIX with one major and six minor findings. It records what was re-run on 2026-11-18, the disposition of each of the seven findings, three mutants that survived the first sweep of the rewritten report tool and what closed them, and what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:3`

## Headings

- ### 2.1 The six selftests
- ### 2.2 `run_causal.py --plan`
- ### 2.3 `run_causal.py --check`
- ### 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap, and on a null-gate failure
- ### 2.5 The two unit-count refusals
- ### 2.6 The structural refusals (F2, F3)
- ### 2.7 The padding label on a cell and on a decision (F4, F5)
- ### 2.8 The mutation sweep
- ### 2.9 Arithmetic, re-derived
- ## 3. Disposition of the seven findings
- ## 4. Claims in the v3.3 record this revision shows wrong
- ## 5. Defects found while writing this record
- ## 6. What this verification does not establish
- ## 7. Next gate

## Key lines (verbatim)

- [decision] All hashes are sha256 of the file as it stood during this verification. If any file changes, its row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:17`
- [decision] Synthetic inputs used by the dry runs, all produced for this phase and containing no measured data. The first eleven are the v3.3 set and are unchanged; the last three are new for this record and each carries a defect the v3.4 tool must refuse or relabel: - `C:/tmp/profgen/causal/verification_causal_364_v34.md:43`
- [decision] **Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`, `pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py` and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.3). No hash in this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:68`
- [decision] `report_causal` grew 27 -> 36 and `run_causal` 67 -> 71 (§3, F1, F2, F3, F4, F5, F6). The new report checks include `the bar carries the drift floor` and `baseline bar_g moves the decision -> label`; the new runner checks include `tool deleted after the freeze refused`, `design artifact is the pinned design_causal_364_v34.md`, `design artifact header names its own version` and `a moved design hash is refused`. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:91`
- [verdict] Unchanged from v3.3 and matched by §2.2; the review's own table of these figures was PASS, and nothing in this revision changes the schedule. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:234`
- [verdict] This record is the input to the fourth independent review, of v3.4. A PASS there is the precondition for asking the owner for the freeze, build and run orders as separate steps. Until then the phase stays written, hashed, offline-verified and unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:340`

## Decision coverage (verbatim)

### Verification of Causal #364 v3.4 - `C:/tmp/profgen/causal/verification_causal_364_v34.md:1`

This record accompanies `design_causal_364_v34.md` and answers the independent review of v3.3
(`review_causal_364_v33.md`, 291 lines, 20,466 bytes,
sha256 `e47dfdc14a47255dd1719c359af016620bc3ba7e09bd2e496b20c7e46c69da65`), which returned
SHOULD-FIX with one major and six minor findings. It records what was re-run on 2026-11-18, the
disposition of each of the seven findings, three mutants that survived the first sweep of the
rewritten report tool and what closed them, and what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:3`

Scope: this verification is offline. No phase row was executed; no server was started; no loader
was run. Every figure below is either a tool output on synthetic or frozen input, an arithmetic
re-derivation, or a hash. Nothing here freezes v3.4, builds it, or authorises a run: those are
three separate owner decisions (design 0.4, OWNER_VISION). - `C:/tmp/profgen/causal/verification_causal_364_v34.md:10`

### 1. Artifacts, as verified - `C:/tmp/profgen/causal/verification_causal_364_v34.md:15`

All hashes are sha256 of the file as it stood during this verification. If any file changes, its
row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:17`

| artifact | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:20`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v34.md:21`

| `design_causal_364_v34.md` | 1,715 | 121,135 | `bafce148a2375a3930b8109761a678b901e70b0f12649bb8cd0e56df86b17425` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:22`

| `report_causal.py` | 541 | 24,929 | `cceb86d9b35ddf66482091e026529b2d7b188f927ace8de49377b0b1c61dec80` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:23`

| `run_causal.py` | 1,358 | 62,024 | `316f87faa871c5b37b15a63ef75feb8832eda953daa2b86c74189622bb8ac681` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:24`

| `mutants_causal.py` | 248 | 12,904 | `ef98b63a67484dae837e9e01887ab3f87e0cd27b15330c5d74a41cd9791f5d9e` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:25`

| `n_rule.py` | 408 | 18,322 | `530cb34b32510a10f206da06218a32a370c136668119dfe82d182a07d3a2bf4d` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:26`

| `n_select.py` | 310 | 13,931 | `ddba2c6d40983d80b99c498af4388e77ac9550aa5129ffeaa1ac1f0d5b13be24` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:27`

| `icc_check.py` | 195 | 9,365 | `e79e15dafe0ee742d11a0c0cc35985025c2a27f7b8e29f6460edfc9537c60997` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:28`

| `join_ledger.py` | 842 | 36,745 | `5faa8ede4315773c9ef90d5a547a0675bcc10e48c1a0f2d1fd190a71df2e98f7` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:29`

| `_mutants_report.py` | 74 | 2,766 | `aeb10ad66a76c4ccba3fa7132d1aa0fb83f94b8c8f93d5108a18e580789c1faf` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:30`

| `design_causal_364_v33.md` (superseded) | 1,608 | 112,237 | `37379f5cfdcf895ead4cc65c320f737d7dc490b706eaeeee22920af4b2958b3f` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:31`

| `verification_causal_364_v33.md` (superseded) | 317 | 19,613 | `3f70459cec27e2dc35a3ca502a272cd2cbd5909f26c247d14a0cb556ea47f043` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:32`

| `review_causal_364_v33.md` | 291 | 20,466 | `e47dfdc14a47255dd1719c359af016620bc3ba7e09bd2e496b20c7e46c69da65` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:33`

Three tools changed since the v3.3 record: `report_causal.py` (412 -> 541 lines),
`run_causal.py` (1,314 -> 1,358) and `mutants_causal.py` (211 -> 248); `n_rule.py`,
`n_select.py`, `icc_check.py`, `join_ledger.py` and `_mutants_report.py` are byte-identical to
their v3.3 rows. The design's supersession header names v3.3 at 1,608 lines / 112,237 bytes /
`37379f5c…`; the file on disk matches all three. `run_causal.py:72` pins this design:
`DESIGN_SHA256 = bafce148…` is the hash above, and `DESIGN_NAME` is derived from
`DESIGN_VERSION = '3.4'` (`:70-71`). - `C:/tmp/profgen/causal/verification_causal_364_v34.md:35`

Synthetic inputs used by the dry runs, all produced for this phase and containing no measured data.
The first eleven are the v3.3 set and are unchanged; the last three are new for this record and
each carries a defect the v3.4 tool must refuse or relabel: - `C:/tmp/profgen/causal/verification_causal_364_v34.md:43`

| input | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:47`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v34.md:48`

| `dryrun/sheet_ref.csv` | 21 | 468 | `9d9ce0ece6715adf78662c9520fb3cd26ad87ad1903c539024b106702c48cd3b` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:49`

| `dryrun/sheet_halt.csv` | 21 | 468 | `81e8ff91ac3218813853423e2bb305515cb1f651152a9e34f62602212d179371` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:50`

| `dryrun/sheet_lowdf.csv` | 9 | 198 | `023a2bba0b480df0df32822dea0973d19e981af8c5019fc869350056f7025f25` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:51`

| `dryrun/units_ref.jsonl` | 48 | 14,443 | `a78adf67192bd18918af04cea7d27c6ccc203c5a6404904a20d3a4ddef005cd7` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:52`

| `dryrun/dump_server.txt` | 4 | 216 | `e7b4b2df1965f7ab2ce0263694cf6d1eec52d738c8bb6e49daa73bcd20e48575` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:53`

| `dryrun/dump_client.txt` | 2 | 48 | `5b684cc20b13cf4c40d8a475be03e9cae7efae2a74ece015619614ef8de154be` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:54`

| `dryrun/dump_server_desync.txt` | 4 | 216 | `41041ba6d191bd8ac6ef0025a5f7ead4554949c0cbf906d2c72bfe0d2770620e` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:55`

| `dryrun/units_cap.jsonl` | 48 | 14,500 | `6cf456a0786947575efa416d8b4557378b1c873e3471cb725b89aceacd7cb159` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:56`

| `dryrun/units_invalid_g.jsonl` | 48 | 14,518 | `5800c65c3f642c82e90788c10f7c1a9dfa063cdd6d68dccf46d688e76ac2cf33` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:57`

| `dryrun/units_badk_clean.jsonl` | 47 | 14,186 | `68c36d2ed87f8126ffbaa55ee2630d2b95c6b4bd2a37875ef1cde3e28b850224` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:58`

| `dryrun/units_badk_internal.jsonl` | 47 | 14,188 | `272c4c588bdad387c9dba590ec042a71c08de0a5ca0e7829cb8029af6bc9f20a` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:59`

| `dryrun/units_dup.jsonl` | 48 | 14,443 | `4e40d1ecaeb858ec35847fd6e2cbe95d76e984b83571ff2ef7ebcd968f6bfb8f` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:60`

| `dryrun/units_lone.jsonl` | 48 | 14,443 | `61a215717f51a98cc17de09c80228d742e93a134617ea2651ed5373ef1867475` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:61`

| `dryrun/units_k24.jsonl` | 72 | 21,871 | `1ab7f1706ac957ad9e3e91648fff6f54f1ae1217deddde98760bbe0e7f3a340c` | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:62`

The frozen noise rows `C:/tmp/profgen/pair_noise/rows.jsonl` are read only by `icc_check.py`, whose
output this record does not change: `9a0f9635a8fd63ff421bfc9942be416f8fb6468f5bc4c3bd224c72ecaf9d0746`,
221 written / 216 entering. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:64`

**Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`,
`pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py`
and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine
statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.3). No hash in
this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:68`

### 2. Reproduction, with captured output - `C:/tmp/profgen/causal/verification_causal_364_v34.md:74`

Run from `C:/tmp/profgen/causal`, Python 3 on this box with `PYTHONDONTWRITEBYTECODE=1` so no
bytecode cache is written beside the audited tools. Every exit code below is the observed one. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:76`

### 2.1 The six selftests - `C:/tmp/profgen/causal/verification_causal_364_v34.md:79`

`report_causal` grew 27 -> 36 and `run_causal` 67 -> 71 (§3, F1, F2, F3, F4, F5, F6). The new
report checks include `the bar carries the drift floor` and `baseline bar_g moves the decision ->
label`; the new runner checks include `tool deleted after the freeze refused`, `design artifact is
the pinned design_causal_364_v34.md`, `design artifact header names its own version` and `a moved
design hash is refused`. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:91`

### 2.2 `run_causal.py --plan` - `C:/tmp/profgen/causal/verification_causal_364_v34.md:97`

Same table as §12.1. The variants print 289 events / 386.4 min (`--n-clean 48 --n-internal 12`),
289 / 363.7 (`--n-clean 36 --n-internal 24`) and 325 / 406.8 (both); the selftest pins all four
rows. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:119`

### 2.3 `run_causal.py --check` - `C:/tmp/profgen/causal/verification_causal_364_v34.md:123`

Six missing, exit 2. The design pin is checked on the same path (`run_causal.py:1010`), so a
design whose hash is not the pinned one is reported as `bad` and the exit code stays 2; the execute
path (`:1024`) refuses on the same list. The pin's own refusal message is pinned by the selftest
through an explicit wrong expectation (`:1348`), because v3.4's own file matches: changing the
design to test the mismatch would void the §1 row. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:135`

### 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap, and on a null-gate failure - `C:/tmp/profgen/causal/verification_causal_364_v34.md:141`

```
$ python report_causal.py dryrun/units_cap.jsonl                     exit 0
  J3    p50     18    700.0     700.0   720.3    1.0  -0.94  -0.94   417.3    417.3  NOT RESOLVED (cap)
        bar_g 417.3 > 120: the cell could not have resolved (6.2)
  J3     g   +700.0  bar_g  417.3  -> no decision (10.2; F1 is NOT RESOLVED (cap))

$ python report_causal.py dryrun/units_invalid_g.jsonl               exit 0
  J3    p50     18     40.0      40.0     8.2    0.0  -0.94  +0.00     4.8      4.8  INVALID
  J3     g    +40.0  bar_g    4.8  -> no decision (10.2; F1 is INVALID)
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md:143`

Both rows that used to print `-` in the `at K=18` column now carry their baseline bar (F4): an
over-cap cell cannot resolve at the baseline either, and the INVALID cell shows what the baseline
would have been. The statuses and the withheld decisions are unchanged from v3.3. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:154`

### 2.5 The two unit-count refusals - `C:/tmp/profgen/causal/verification_causal_364_v34.md:158`

```
$ python report_causal.py dryrun/units_badk_clean.jsonl                exit 3
refused: clean cell J3 S2 has K = 17; the registered counts are 18 or 24

$ python report_causal.py dryrun/units_badk_internal.jsonl             exit 3
refused: internal cell J3 I2 has K = 5; the registered counts are 6 or 12
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md:160`

### 2.6 The structural refusals (F2, F3) - `C:/tmp/profgen/causal/verification_causal_364_v34.md:168`

```
$ python report_causal.py dryrun/units_dup.jsonl                       exit 3
refused: S2 J3 repeats a unit index

$ python report_causal.py dryrun/units_lone.jsonl                      exit 3
refused: S2 J3 has 0 I2 counterpart(s); exactly one is required
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md:170`

`units_dup.jsonl` is `units_ref.jsonl` with one S2 J3 row's `unit` 1 changed to 0: K remains 18,
the index set shrinks to 17, and the report is refused whole. `units_lone.jsonl` relabels I2's J3
units J4: every session is present, S2 J3 has no counterpart, and the file that used to raise
`ZeroDivisionError` in `verdict([])` now exits 3 before a line of the report prints. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:178`

### 2.7 The padding label on a cell and on a decision (F4, F5) - `C:/tmp/profgen/causal/verification_causal_364_v34.md:183`

```
$ python report_causal.py dryrun/units_k24.jsonl                     exit 0
  J3    p50     24      5.8       1.3     5.0    1.0  -0.88  -0.96     2.5      2.9  RESOLVED+ (padding-dependent)
  J3    fault   24      0.0       0.0     0.0    1.0  +0.00  -0.96     0.6      0.7  NOT RESOLVED
...
  J3    C_out    12     5.00      5.00    0.94   0.21  -0.92  -0.92    0.87    1.62  RESOLVED+
...
co-movement (9.3), one decision per intervention at c64
  J3     g     +5.8  bar_g    2.5  terms C_out +5.00 L +2.80 C_back +2.80
         bar_mix C_out 2.6 L 2.6 C_back 2.6
         -> CONSISTENT-C_out (padding-dependent: UNRESOLVED at the pre-registered bars)
  J4     g    +30.0  bar_g    4.0  terms C_out +6.00 L +0.40 C_back +0.40
         bar_mix C_out 4.1 L 4.1 C_back 4.1
         -> UNRESOLVED
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md:185`

The J3 cell is resolved at the realized bar (2.5) but not at the pre-registered one (2.9) **and**
its median (1.3) is inside `bar@18/2 = 1.45`, so the median clause alone would have labelled it.
The unresolved fault cell still prints 0.7 in the baseline column. The J3 decision is taken again
at `bar_g` 2.9 and `bar_Q` 1.62: L and C_back move inside the wider baseline `bar_mix` (2.97), so
the baseline shape reads UNRESOLVED where the realized shape reads CONSISTENT-C_out, and the
decision carries the label and the baseline status. J4's decision is unchanged and unlabelled. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:201`

### 2.8 The mutation sweep - `C:/tmp/profgen/causal/verification_causal_364_v34.md:208`

```
$ python mutants_causal.py
run_causal.py control:    selftest: 71 checks pass  -> 24 mutants: 24 caught, 0 refused
n_rule.py control:        selftest: 56 checks pass  -> 26 mutants: 25 caught, 1 refused
icc_check.py control:     selftest: 10 checks pass  ->  8 mutants:  8 caught, 0 refused
report_causal.py control: selftest: 36 checks pass  -> 14 mutants: 13 caught, 1 refused
72 mutants over 4 targets: 70 caught by a check, 2 refused before a check, none survived
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v34.md:210`

The two refusals are unchanged in kind: `n_rule.py`'s "the beta fraction stops early" raises
`RuntimeError: betacf did not converge` before a check can run, and `report_causal.py`'s "a missing
internal counterpart is accepted" lets the mutated report reach the empty series and raise
`ZeroDivisionError` - the very defect F2 fixed - so the mutant dies before a labelled check,
which is still not a survival. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:219`

### 2.9 Arithmetic, re-derived - `C:/tmp/profgen/causal/verification_causal_364_v34.md:225`

Unchanged from v3.3 and matched by §2.2; the review's own table of these figures was PASS, and
nothing in this revision changes the schedule. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:234`

### 3. Disposition of the seven findings - `C:/tmp/profgen/causal/verification_causal_364_v34.md:237`

**F1 - major: G0 bound the superseded design. FIXED.** `run_causal.py:70-72` derives
`DESIGN_NAME` from `DESIGN_VERSION` and pins `DESIGN_SHA256` to §1's hash; `ARTIFACTS['design']`
(`:190`) is built from that name; `design_mismatch()` (`:217-227`) compares the file on disk and
names both hashes; `--check` folds it into `bad` (`:1010`) and the execute path refuses on it
(`:1024`). Four selftest checks pin the pair: the name is v3.4's, the file's header names its own
version (`:1343-1345`), and the mismatch message fires on a deliberately wrong expectation
(`:1348`). Design 10.1 states the pin is a pair and that a revision requires re-pinning in the
same freeze. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:239`

**F2 - minor: an empty internal series crashed the report. FIXED.** `structural()` (`:198`) refuses
a required session absent, a repeated unit index, and a clean cell without exactly one internal
counterpart; `report()` prints `refused: ...` and returns 3 before any table (`:238-242`).
Reproduced in §2.6 (both cases), pinned by three selftest checks including `structural names the
missing counterpart`. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:248`

**F3 - minor: K was pinned, unit identity was not. PARTLY CLOSED, restated as a limit.** A repeated
index is now a refusal (§2.6). Two distinct indices carrying the same value, or a pair consistently
relabelled across sessions, are still accepted; design 10.3 states this as a provenance limit G0
does not cover, and the revision paragraph says the same. No check claims otherwise. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:254`

**F4 - minor: `bar@18` / `bar@6` were printed only for a resolved cell above the plan K. FIXED.**
`verdict()` computes `bar_plan` before the null and cap returns (`report_causal.py:104`), so every
cell carries it: §2.4 (INVALID 4.8, over-cap 417.3), §2.7 (unresolved fault 0.7). A selftest check
pins the unresolved K = 24 case. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:259`

**F5 - minor: 6.2 claimed the label on "every verdict" and the co-movement decision had none.
FIXED in code and prose.** `decision()` (`:164-180`) re-runs the same decision at `bar_g`(K_u = 18)
and `bar_Q`(K_Q = 6), records `baseline_status`, and sets `padding` when they differ; `report()`
prints the label with the baseline status (`:322-324`). 6.2 now says "every cell verdict and every
co-movement decision", 9.3 has the paragraph "**The decision is labelled like a cell.**", and 9.5
repeats it. Reproduced in §2.7; pinned by two selftest checks - one driven by `bar_Q`, one by
`bar_g` (§5). - `C:/tmp/profgen/causal/verification_causal_364_v34.md:264`

**F6 - minor: `moved_fields` never reported a deletion. FIXED.** It now walks
`set(old_group) | set(new_group)` and reports `%s/%s missing from the current identity`
(`run_causal.py:506-527`); the selftest check `tool deleted after the freeze refused` expects
`['tools/n_rule missing from the current identity']`. A rename and an addition are still reported
as before. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:272`

**F7 - minor: the sweep did not target `report_causal.py`. FIXED.** `mutants_causal.py` adds a
fourth target with 14 report mutants (cap status, null gate, drift factor at the bar, median
clause, the label's baseline bar, `K_Q_PLAN`, the gate, the registered K, the sign screen, the mix
ceiling, both structural refusals, the label's comparison, and both halves of the decision
baseline). §2.8: 72 mutants, none survived. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:278`

### 4. Claims in the v3.3 record this revision shows wrong - `C:/tmp/profgen/causal/verification_causal_364_v34.md:284`

The superseded record stays on disk unchanged; it is not amended. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:286`

| v3.3 record says | actually | where | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:288`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v34.md:289`

| N2 "FIXED": quotes 6.2's "9.5 labels every verdict it decided" as the fix | the co-movement decision is a verdict the label never reached; only cell verdicts were labelled (F5) | §3 N2 | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:290`

| §6 "a 56-mutant sweep leaves none surviving" as the evidence for the tools | true as worded, but the sweep never exercised `report_causal.py`, where every v3.3 behavioural change lives (F7) | §6 | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:291`

| the tools read as self-contained | `run_causal.py` bound G0's design artifact to `design_causal_364_v32.md`, so a v3.3 freeze would have recorded the superseded hash (F1) | §1 | - `C:/tmp/profgen/causal/verification_causal_364_v34.md:292`

The v3.3 record's dispositions of N1 and N3-N9 stand, and the third review marked them CLOSED
(`review_causal_364_v33.md`, "Previous review: disposition of N1-N9"). - `C:/tmp/profgen/causal/verification_causal_364_v34.md:294`

### 5. Defects found while writing this record - `C:/tmp/profgen/causal/verification_causal_364_v34.md:297`

The first sweep of the rewritten report tool left three mutants alive, and closing them found one
test that pinned less than it claimed: - `C:/tmp/profgen/causal/verification_causal_364_v34.md:299`

* **"the bar forgets its drift floor" survived** because the existing `lag-1 widens the bar` check
  compared two series of different `sd`, so it passed with the drift factor removed. A new check
  divides `bar()` by `t*sd/sqrt(K)` on an 18-length ramp (lag-1 0.95) and compares the quotient to
  `drift()` exactly; the mutant now goes red. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:302`

* **"the baseline decision uses the realized bar" survived** because the only decision case was
  driven by `bar_Q` at K = 24 vs 6, which the mutation leaves unchanged. A second case holds
  `bar_Q` fixed and flips a term on `bar_g` alone (bar_mix 2.22 realized, 2.97 baseline, a term
  2.8 from `g`); the mutant now goes red. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:306`

* **"the label fires at the plan K itself" was equivalent, not missed.** The guard
  `k_plan < len(g)` differs from `k_plan <= len(g)` only at K = `k_plan`, where `bar_plan == bar`
  and a resolved cell cannot satisfy `|mean| < bar` or `|median| < bar/2`; the registered counts
  are 18/24 clean and 6/12 internal, so K is never below the plan. Rather than ship a mutant whose
  survival proves nothing, the site was replaced with "the label compares against the realized
  bar" (`b18 = out["bar_plan"]` -> `b18 = out["bar"]`), which three checks catch. The equivalent
  mutant is recorded here rather than deleted silently. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:310`

### 6. What this verification does not establish - `C:/tmp/profgen/causal/verification_causal_364_v34.md:318`

* **It does not freeze, build or run the phase.** No binary was produced; no measurement was taken. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:320`

* **It does not prove the tools correct.** It shows their selftests pass and that a 72-mutant sweep
  leaves none surviving. A selftest is a pin on behaviour its author wrote; whether that behaviour
  is the right one is the next reviewer's question. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:321`

* **It does not verify unit identity.** A duplicated value under distinct indices or a consistently
  relabelled pair is refused by no check (design 10.3); the defence is the runner's per-row record,
  which this offline record does not exercise. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:324`

* **It does not establish that the prose and the tools agree everywhere.** The tools were exercised
  on synthetic inputs that mimic the documented shapes, not on a real P4 sheet or a real two-dump
  pair. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:327`

* **It does not establish the runtime cost.** 5 h 43 is an arithmetic projection at 9.45 s/row and
  15 s per restart event; only an owner-run block can price it. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:330`

* **It does not close the freeze-step gap.** Six binaries and the probe trees are still missing;
  `run_causal.py --check` exit 2 is the standing evidence. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:332`

* **The design hash in §1 is the hash at this verification.** Any later edit - including one a
  fifth review asks for - voids that row and the sections it supports, and requires both a new
  record and a re-pinned `DESIGN_SHA256`. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:334`

### 7. Next gate - `C:/tmp/profgen/causal/verification_causal_364_v34.md:338`

This record is the input to the fourth independent review, of v3.4. A PASS there is the
precondition for asking the owner for the freeze, build and run orders as separate steps. Until
then the phase stays written, hashed, offline-verified and unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v34.md:340`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification of Causal #364 v3.4 | 1 | 10 |
| 1. Artifacts, as verified | 15 | 50 |
| 2. Reproduction, with captured output | 74 | 2 |
| 2.1 The six selftests | 79 | 5 |
| 2.2 `run_causal.py --plan` | 97 | 3 |
| 2.3 `run_causal.py --check` | 123 | 5 |
| 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap, and on a null-gate failure | 141 | 13 |
| 2.5 The two unit-count refusals | 158 | 7 |
| 2.6 The structural refusals (F2, F3) | 168 | 11 |
| 2.7 The padding label on a cell and on a decision (F4, F5) | 183 | 21 |
| 2.8 The mutation sweep | 208 | 13 |
| 2.9 Arithmetic, re-derived | 225 | 2 |
| 3. Disposition of the seven findings | 237 | 38 |
| 4. Claims in the v3.3 record this revision shows wrong | 284 | 8 |
| 5. Defects found while writing this record | 297 | 17 |
| 6. What this verification does not establish | 318 | 17 |
| 7. Next gate | 338 | 3 |

per-file cap: 577 quoted decision lines

