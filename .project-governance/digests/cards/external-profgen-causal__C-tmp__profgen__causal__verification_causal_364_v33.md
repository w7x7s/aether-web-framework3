# Verification of Causal #364 v3.3

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v33.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 19.2 KiB, 317 line(s), sha256 `3f70459cec27`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- This record accompanies `design_causal_364_v33.md` and answers the independent review of v3.2 (`review_causal_364_v32.md`, 114 lines, 15,072 bytes, sha256 `662e998b0426515cf2ce5f887d96203234786b4f13ec41a88e0caf54d4c334ce`), which returned SHOULD-FIX with one critical, three major and five minor findings. It records what was re-run on 2026-11-18, the disposition of each of the nine findings, one defect found while writing it, and what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:3`

## Headings

- ## 2. Reproduction, with captured output
- ### 2.1 The six selftests
- ### 2.2 `run_causal.py --plan`
- ### 2.3 `run_causal.py --check`
- ### 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap (N1, N4)
- ### 2.5 `report_causal.py` on a cell whose null gate fails (N4)
- ### 2.6 The two unit-count refusals (N6)
- ### 2.7 The mutation sweep
- ### 2.8 Arithmetic, re-derived
- ## 3. Disposition of the nine findings
- ## 4. Claims in `verification_causal_364_v32.md` that were wrong
- ## 5. A defect found while writing this record
- ## 6. What this verification does not establish
- ## 7. Next gate

## Key lines (verbatim)

- [decision] All hashes are sha256 of the file as it stood during this verification. If any file changes, its row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:17`
- [decision] Synthetic inputs used by the dry runs, all produced for this phase and containing no measured data. The first seven are the v3.2 set and are unchanged; the last four are new for this record and each carries a defect the v3.3 tool must refuse or relabel: - `C:/tmp/profgen/causal/verification_causal_364_v33.md:43`
- [decision] **Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`, `pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py` and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.3). No hash in this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:65`
- [decision] This is the same table §12.1 itemises, and `validate_plan` now refuses a plan that does not reproduce it (§3, N3). The variants print 289 events / 386.4 min (`--n-clean 48`), 289 / 363.7 (`--n-internal 24`) and 325 / 406.8 (both); the selftest pins all four rows. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:112`
- [number] **N1 - critical: the 120 us cap was a note, not a verdict. FIXED.** `report_causal.verdict()` takes `cap` and sets `status = "NOT RESOLVED (cap)"` when the realized bar exceeds it (`report_causal.py:99`); the clean and co-movement calls pass `BAR_G_CAP` (`report_causal.py:205,245`), and the explanatory line at `:213-215` no longer contradicts the status. Selftest `:354-355` pins `bar over the 120 cap -> NOT RESOLVED`. Reproduced live in §2.4: `J3 p50 ... 417.3 ... NOT RESOLVED (cap)`, exit 0. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:208`
- [verdict] This record is the input to the third independent review, of v3.3. A PASS there is the precondition for asking the owner for the freeze, build and run orders as separate steps. Until then the phase stays where it has been since v3: written, hashed, offline-verified, unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:315`

## Decision coverage (verbatim)

### Verification of Causal #364 v3.3 - `C:/tmp/profgen/causal/verification_causal_364_v33.md:1`

This record accompanies `design_causal_364_v33.md` and answers the independent review of v3.2
(`review_causal_364_v32.md`, 114 lines, 15,072 bytes,
sha256 `662e998b0426515cf2ce5f887d96203234786b4f13ec41a88e0caf54d4c334ce`), which returned
SHOULD-FIX with one critical, three major and five minor findings. It records what was re-run on
2026-11-18, the disposition of each of the nine findings, one defect found while writing it, and
what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:3`

Scope: this verification is offline. No phase row was executed; no server was started; no loader
was run. Every figure below is either a tool output on synthetic or frozen input, an arithmetic
re-derivation, or a hash. Nothing here freezes v3.3, builds it, or authorises a run: those are
three separate owner decisions (design 0.4, OWNER_VISION). - `C:/tmp/profgen/causal/verification_causal_364_v33.md:10`

### 1. Artifacts, as verified - `C:/tmp/profgen/causal/verification_causal_364_v33.md:15`

All hashes are sha256 of the file as it stood during this verification. If any file changes, its
row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:17`

| artifact | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:20`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v33.md:21`

| `design_causal_364_v33.md` | 1,608 | 112,237 | `37379f5cfdcf895ead4cc65c320f737d7dc490b706eaeeee22920af4b2958b3f` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:22`

| `report_causal.py` | 412 | 18,453 | `45cb4e0ab5632fb1c343dbf00ef668e7009c00a4154693e8ff58625ae0e80c7f` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:23`

| `run_causal.py` | 1,314 | 59,776 | `0fd2d00a72304841d93dad545b175dfa728325e0ac5c26c0af0a0bcc3a6b96cf` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:24`

| `mutants_causal.py` | 211 | 10,939 | `267678f1f3173426673daae32ae1144b39fffd0cae2711964ae404332787f868` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:25`

| `n_rule.py` | 408 | 18,322 | `530cb34b32510a10f206da06218a32a370c136668119dfe82d182a07d3a2bf4d` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:26`

| `n_select.py` | 310 | 13,931 | `ddba2c6d40983d80b99c498af4388e77ac9550aa5129ffeaa1ac1f0d5b13be24` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:27`

| `icc_check.py` | 195 | 9,365 | `e79e15dafe0ee742d11a0c0cc35985025c2a27f7b8e29f6460edfc9537c60997` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:28`

| `join_ledger.py` | 842 | 36,745 | `5faa8ede4315773c9ef90d5a547a0675bcc10e48c1a0f2d1fd190a71df2e98f7` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:29`

| `_mutants_report.py` | 74 | 2,766 | `aeb10ad66a76c4ccba3fa7132d1aa0fb83f94b8c8f93d5108a18e580789c1faf` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:30`

| `design_causal_364_v32.md` (superseded) | 1,569 | 108,773 | `7c6f95a5fd0fddd5c58730f12b4734175c4406acc373a386be9b206be7cbb34c` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:31`

| `design_causal_364_v31.md` (superseded) | 1,438 | 97,948 | `1f177d4c98e106553f4598e4b4521c1aa87321f76183eed40d2ad2332d7c8110` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:32`

| `review_causal_364_v31.md` | 377 | 22,958 | `8af70f9a93239e8a3d70e8a0d679e022b4e44beff83f1c789d033b0242feee95` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:33`

| `review_causal_364_v32.md` | 114 | 15,072 | `662e998b0426515cf2ce5f887d96203234786b4f13ec41a88e0caf54d4c334ce` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:34`

| `verification_causal_364_v32.md` | 311 | 19,344 | `afe87498108e2f837e2b5446ec762de65400f6c01d402f974f6ef95666242b95` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:35`

Three tools changed since the v3.2 record: `report_causal.py` (365 -> 412 lines), `run_causal.py`
(1,275 -> 1,314) and `mutants_causal.py` (211 lines, 10,885 -> 10,939 bytes); `n_rule.py`,
`n_select.py`, `icc_check.py`, `join_ledger.py` and `_mutants_report.py` are byte-identical to
their v3.2 rows. The design's supersession header names v3.2 at 1,569 lines / 108,773 bytes /
`7c6f95a5…`; the file on disk matches all three. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:37`

Synthetic inputs used by the dry runs, all produced for this phase and containing no measured data.
The first seven are the v3.2 set and are unchanged; the last four are new for this record and each
carries a defect the v3.3 tool must refuse or relabel: - `C:/tmp/profgen/causal/verification_causal_364_v33.md:43`

| input | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:47`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v33.md:48`

| `dryrun/sheet_ref.csv` | 21 | 468 | `9d9ce0ece6715adf78662c9520fb3cd26ad87ad1903c539024b106702c48cd3b` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:49`

| `dryrun/sheet_halt.csv` | 21 | 468 | `81e8ff91ac3218813853423e2bb305515cb1f651152a9e34f62602212d179371` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:50`

| `dryrun/sheet_lowdf.csv` | 9 | 198 | `023a2bba0b480df0df32822dea0973d19e981af8c5019fc869350056f7025f25` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:51`

| `dryrun/units_ref.jsonl` | 48 | 14,443 | `a78adf67192bd18918af04cea7d27c6ccc203c5a6404904a20d3a4ddef005cd7` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:52`

| `dryrun/dump_server.txt` | 4 | 216 | `e7b4b2df1965f7ab2ce0263694cf6d1eec52d738c8bb6e49daa73bcd20e48575` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:53`

| `dryrun/dump_client.txt` | 2 | 48 | `5b684cc20b13cf4c40d8a475be03e9cae7efae2a74ece015619614ef8de154be` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:54`

| `dryrun/dump_server_desync.txt` | 4 | 216 | `41041ba6d191bd8ac6ef0025a5f7ead4554949c0cbf906d2c72bfe0d2770620e` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:55`

| `dryrun/units_cap.jsonl` | 48 | 14,500 | `6cf456a0786947575efa416d8b4557378b1c873e3471cb725b89aceacd7cb159` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:56`

| `dryrun/units_invalid_g.jsonl` | 48 | 14,518 | `5800c65c3f642c82e90788c10f7c1a9dfa063cdd6d68dccf46d688e76ac2cf33` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:57`

| `dryrun/units_badk_clean.jsonl` | 47 | 14,186 | `68c36d2ed87f8126ffbaa55ee2630d2b95c6b4bd2a37875ef1cde3e28b850224` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:58`

| `dryrun/units_badk_internal.jsonl` | 47 | 14,188 | `272c4c588bdad387c9dba590ec042a71c08de0a5ca0e7829cb8029af6bc9f20a` | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:59`

The frozen noise rows `C:/tmp/profgen/pair_noise/rows.jsonl` are read only by `icc_check.py`, whose
output this record does not change: `9a0f9635a8fd63ff421bfc9942be416f8fb6468f5bc4c3bd224c72ecaf9d0746`,
221 written / 216 entering. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:61`

**Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`,
`pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py`
and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine
statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.3). No hash in
this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:65`

### 2. Reproduction, with captured output - `C:/tmp/profgen/causal/verification_causal_364_v33.md:71`

Run from `C:/tmp/profgen/causal`, Python 3 on this box. Every exit code below is the observed one. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:73`

### 2.1 The six selftests - `C:/tmp/profgen/causal/verification_causal_364_v33.md:75`

`report_causal` grew 20 -> 27 and `run_causal` 66 -> 67 (§3, N1/N3/N4/N5/N6/N8). `n_select`'s 18
is unchanged; its composition sentence is corrected (§3, N9). - `C:/tmp/profgen/causal/verification_causal_364_v33.md:87`

### 2.2 `run_causal.py --plan` - `C:/tmp/profgen/causal/verification_causal_364_v33.md:90`

This is the same table §12.1 itemises, and `validate_plan` now refuses a plan that does not
reproduce it (§3, N3). The variants print 289 events / 386.4 min (`--n-clean 48`), 289 / 363.7
(`--n-internal 24`) and 325 / 406.8 (both); the selftest pins all four rows. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:112`

### 2.3 `run_causal.py --check` - `C:/tmp/profgen/causal/verification_causal_364_v33.md:116`

Six missing, exit 2, refusing to execute until the list is empty - what design 12.2 says. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:129`

### 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap (N1, N4) - `C:/tmp/profgen/causal/verification_causal_364_v33.md:131`

```
$ python report_causal.py dryrun/units_cap.jsonl                     exit 0
clean cells (F1 p50, F1b covariates), K = units the block ran
  pair  metric    K   mean g  median g    sd g   sd h  lag g  lag h     bar  at K=18  status
  J3    p50     18    700.0     700.0   720.3    1.0  -0.94  -0.94   417.3        -  NOT RESOLVED (cap)
        bar_g 417.3 > 120: the cell could not have resolved (6.2)
  J3    cpu     18     10.0      10.0     2.1    1.0  -0.94  -0.94     1.4        -  RESOLVED+
  ...
co-movement (9.3), one decision per intervention at c64
  J3     g   +700.0  bar_g  417.3  -> no decision (10.2; F1 is NOT RESOLVED (cap))
  J4     g    +30.0  bar_g    4.8  terms C_out +6.00 L +0.40 C_back +0.40
         -> UNRESOLVED
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v33.md:133`

The p50 status is `NOT RESOLVED (cap)`, not `RESOLVED+` with a footnote; the note line remains and
now agrees with the status. The co-movement block issues no decision for J3 and still issues J4's,
which was RESOLVED. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:147`

### 2.5 `report_causal.py` on a cell whose null gate fails (N4) - `C:/tmp/profgen/causal/verification_causal_364_v33.md:151`

```
$ python report_causal.py dryrun/units_invalid_g.jsonl               exit 0
  J3    p50     18     40.0      40.0     8.2    0.0  -0.94  +0.00     4.8        -  INVALID
co-movement (9.3), one decision per intervention at c64
  J3     g    +40.0  bar_g    4.8  -> no decision (10.2; F1 is INVALID)
  J4     g    +30.0  bar_g    4.8  ... -> UNRESOLVED
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v33.md:153`

Before the fix this fixture printed `-> CONSISTENT-C_out` followed by a note saying the decision
took no verdict; the decision line is now absent, and the F2 term rows are still printed. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:161`

### 2.6 The two unit-count refusals (N6) - `C:/tmp/profgen/causal/verification_causal_364_v33.md:164`

```
$ python report_causal.py dryrun/units_badk_clean.jsonl                exit 3
refused: clean cell J3 S2 has K = 17; the registered counts are 18 or 24

$ python report_causal.py dryrun/units_badk_internal.jsonl             exit 3
refused: internal cell J3 I2 has K = 5; the registered counts are 6 or 12
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v33.md:166`

Both are whole-report refusals before any verdict is printed, not a row skipped. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:174`

### 2.7 The mutation sweep - `C:/tmp/profgen/causal/verification_causal_364_v33.md:176`

```
$ python mutants_causal.py
run_causal.py control: selftest: 67 checks pass   -> 22 mutants: 22 caught
n_rule.py control:    selftest: 56 checks pass    -> 26 mutants: 25 caught, 1 refused
icc_check.py control: selftest: 10 checks pass    ->  8 mutants:  8 caught
56 mutants over 3 targets: 55 caught by a check, 1 refused before a check, none survived
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v33.md:178`

Two mutant sites were retargeted when `run_causal.py` was refactored, because their target text no
longer existed and the sweep reported them as `SITE COUNT 0` (unapplied): "row minutes forget the
/60" now mutates the `block_time` formula, and "S3 pressure is priced once per two epochs" mutates
`expected_counts`' `'pressure': n_clean` to `n_clean // 2`. Both go red (exit 5, at least one
MISMATCH) after the retarget. The single refusal is still `n_rule.py`'s "the beta fraction stops
early", which raises `RuntimeError: betacf did not converge` before any check can run. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:186`

### 2.8 Arithmetic, re-derived - `C:/tmp/profgen/causal/verification_causal_364_v33.md:193`

Every figure in 12.1 matches this, including the variant event counts (289 = 253 + 12 I2 starts +
12 I3 starts + 12 I3 pressure; 325 = 253 + 72) and the 48 min of the v3.1 history paragraph. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:203`

### 3. Disposition of the nine findings - `C:/tmp/profgen/causal/verification_causal_364_v33.md:206`

**N1 - critical: the 120 us cap was a note, not a verdict. FIXED.** `report_causal.verdict()` takes
`cap` and sets `status = "NOT RESOLVED (cap)"` when the realized bar exceeds it
(`report_causal.py:99`); the clean and co-movement calls pass `BAR_G_CAP`
(`report_causal.py:205,245`), and the explanatory line at `:213-215` no longer contradicts the
status. Selftest `:354-355` pins `bar over the 120 cap -> NOT RESOLVED`. Reproduced live in §2.4:
`J3 p50 ... 417.3 ... NOT RESOLVED (cap)`, exit 0. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:208`

**N2 - major: M4 survived verbatim and the record claimed it fixed. FIXED, and the record
corrected.** Design 6.2 (`:906-914`) now reads "too large, it costs time and buys extra units, and
extra units narrow the realized bar through `t(K_u-1)/sqrt(K_u)`. That is the one path by which
padding can turn a boundary cell into RESOLVED, and 9.5 labels every verdict it decided"; 11.4
(`:1365-1369`) now says the same and ends "a resolution whose margin is inside the pre-registered
bar carries the label." The false claim in `verification_causal_364_v32.md` §3 is recorded as false
in §4 of this record. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:215`

**N3 - major: 12.1's restart count was not the one the runner priced. FIXED, one derivation on both
sides.** The rule is unchanged and is now applied in one place. `plan_counts` charges two pressure
events per pressure restart row (`run_causal.py:262`); `expected_counts` prices S3 at `n_clean`, I3
at `n_internal` and P4 at 32; `block_time` (`:419`) computes rows, events and minutes with the same
formula the design states; `EXPECTED_RESTART` (`:92`) writes the four priced rows down; and
`validate_plan` (`:321-333`) refuses a plan whose `(starts, pressure, events)` or block minutes
differ. Design 12.1 (`:1396-1415`) itemises 173 server starts (including the pilot's 1+3+2) and 80
pressure events (36+12+32) = 253 at 15 s = 63.25 min, base 5 h 43, variants 6 h 04 / 6 h 26 /
6 h 47. Reproduced in §2.2 and §2.8; the selftest pins the ledger and the minutes at all four
sample sizes. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:223`

**N4 - major: a co-movement decision was printed on an INVALID cell. FIXED.** `comove_gate`
(`report_causal.py:117`) admits a decision only for `RESOLVED*`; the loop prints
`no decision (10.2; F1 is %s)` and skips `comove` otherwise (`:245-249`). The design now states the
precondition it was enforcing: 9.3 (`:1222`) adds "**Precondition: a resolved F1 gap**", withholds
the decision rather than printing UNRESOLVED, and keeps the F2 rows for 10.2's
`g NOT RESOLVED, a term resolved` row, whose text now says the decision is withheld. Reproduced in
§2.4 (NOT RESOLVED (cap)) and §2.5 (INVALID); the selftest pins both gates. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:234`

**N5 - minor: the padding label did not cover the median clause. FIXED.** The label condition is
`abs(mean_g) < b18 or abs(median_g) < b18 / 2` (`report_causal.py:107-113`), so a cell whose mean
clears the baseline bar but whose median does not is labelled. Selftest `:362-364` (24 units, alt
1.35/11.35, lag -0.881) pins `RESOLVED+ (padding-dependent)`; design 9.5 (`:1258-1262`) states the
same condition for both families. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:242`

**N6 - minor: no unit count pinned per family. FIXED.** `REGISTERED_K = {"clean": (18, 24),
"internal": (6, 12)}` with `registered_K()` (`report_causal.py:122-127`); the clean and internal
loops refuse the whole report on any other K (`:199`, `:225`), exit 3. Selftest `:365-367` pins
17/18/5. Reproduced live in §2.6. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:248`

**N7 - minor: the 205 -> 247 arithmetic did not add up. FIXED.** Design 12.1 now derives the
v3.1 -> v3.3 difference from the two itemisations and names all four components: 205 and 253 are
the same schedule under two accountings, differing by +12 I3 pressure, +32 P4 pressure, +6 pilot
server starts and -2 session starts, i.e. 203 + 44 + 6 = 253 (`:1439-1442`). The schedule change
itself (P4 from 16 to 64 sub-blocks) is priced separately on one rule: 192 rows (30.2 min) plus 48
starts and 24 pressure events (72 events, 18.0 min) = ~48 min. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:253`

**N8 - minor: a changed tool set crashed `moved_fields`. FIXED.** A name the frozen identity does
not carry is now reported as moved instead of raising (`run_causal.py:486-502`); selftest `:1300`
pins `program absent from the frozen identity refused` ->
`['programs/spin absent from the frozen identity']`. The sweep's "program movement is not compared"
mutant now goes red on two checks, including this one. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:260`

**N9 - minor: "five sheet-shape refusals". FIXED.** Design 12.2 (`:1508-1511`) and this record say
"4 sheet-shape refusals plus the one accepted sheet". The total 18 and the 13 decision cases were
already right; only the composition sentence was wrong. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:266`

### 4. Claims in `verification_causal_364_v32.md` that were wrong - `C:/tmp/profgen/causal/verification_causal_364_v33.md:270`

This section exists because the v3.2 record asserted things this revision shows are not true. The
superseded record stays on disk unchanged; it is not amended. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:272`

| v3.2 record says | actually | where | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:275`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v33.md:276`

| M4 "FIXED. Both occurrences 6.2 and 11.4 are replaced" | the v3.1 sentences were still at both coordinates; only the record changed | §3 M4 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:277`

| m4 "205 was short by exactly P4's 16 J4 sub-blocks x 2 and I3's 6 x 2" -> 249 | the delta to 247 is +42, and 205 + 44 != 247 | §4 m4 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:278`

| restarts 247 / 62 min / base 5 h 42 | 253 / 63.25 min / 5 h 43; 247 omitted the pilot's six starts | §6, §7 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:279`

| report selftest 20, run selftest 66 | 27 and 67 | §2.1 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:280`

| `n_select` grew to 18 with "five sheet-shape refusals" | four refusals and one acceptance | §2.1 | - `C:/tmp/profgen/causal/verification_causal_364_v33.md:281`

The v3.2 record's M1, M2, M3, m1-m3 and m5-m10 dispositions stand: the v3.2 review re-ran each of
them and marked it CLOSED (`review_causal_364_v32.md`, "Findings from the first review"). - `C:/tmp/profgen/causal/verification_causal_364_v33.md:283`

### 5. A defect found while writing this record - `C:/tmp/profgen/causal/verification_causal_364_v33.md:286`

Verifying N7 turned up two history figures that could not be reproduced from any itemisation. The
design said the v3.1 screen change cost "~46 minutes", derived as 192 rows plus "64 more
restart-class events"; 64 came from comparing the new P4 total (96 events) against v3's own P4
subtotal of 32, which counted that screen under a different shape. v3's P4 was 4 conditions x 4
sub-blocks = 16 sub-blocks; priced on the rule this document uses it is 16 starts + 8 pressure
events, so the growth to 64 sub-blocks adds 48 starts and 24 pressure events, not 48 net. Both
figures are now re-derived on one rule: ~48 minutes (`:1434-1442`, `:176-177`), with the earlier 38
and 46 min named and withdrawn in place rather than deleted. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:288`

### 6. What this verification does not establish - `C:/tmp/profgen/causal/verification_causal_364_v33.md:297`

* **It does not freeze, build or run the phase.** No binary was produced; no measurement was taken. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:299`

* **It does not prove the tools correct.** It shows their selftests pass and that a 56-mutant sweep
  leaves none surviving. A selftest is a pin on behaviour its author wrote; whether that behaviour
  is the right one is the next reviewer's question. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:300`

* **It does not establish that the prose and the tools agree everywhere.** The tools were exercised
  on synthetic inputs that mimic the documented shapes, not on a real P4 sheet or a real two-dump
  pair. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:303`

* **It does not establish the runtime cost.** 5 h 43 is an arithmetic projection at 9.45 s/row and
  15 s per restart event; only an owner-run block can price it. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:306`

* **It does not close the freeze-step gap.** Six binaries and the probe trees are still missing;
  `run_causal.py --check` exit 2 is the standing evidence. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:308`

* **The design hash in §1 is the hash at this verification.** Any later edit - including one a
  fourth review asks for - voids that row and the sections it supports, and requires a new record. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:310`

### 7. Next gate - `C:/tmp/profgen/causal/verification_causal_364_v33.md:313`

This record is the input to the third independent review, of v3.3. A PASS there is the precondition
for asking the owner for the freeze, build and run orders as separate steps. Until then the phase
stays where it has been since v3: written, hashed, offline-verified, unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v33.md:315`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification of Causal #364 v3.3 | 1 | 10 |
| 1. Artifacts, as verified | 15 | 47 |
| 2. Reproduction, with captured output | 71 | 1 |
| 2.1 The six selftests | 75 | 2 |
| 2.2 `run_causal.py --plan` | 90 | 3 |
| 2.3 `run_causal.py --check` | 116 | 1 |
| 2.4 `report_causal.py` on a cell whose realized bar exceeds the cap (N1, N4) | 131 | 16 |
| 2.5 `report_causal.py` on a cell whose null gate fails (N4) | 151 | 9 |
| 2.6 The two unit-count refusals (N6) | 164 | 8 |
| 2.7 The mutation sweep | 176 | 13 |
| 2.8 Arithmetic, re-derived | 193 | 2 |
| 3. Disposition of the nine findings | 206 | 53 |
| 4. Claims in `verification_causal_364_v32.md` that were wrong | 270 | 11 |
| 5. A defect found while writing this record | 286 | 8 |
| 6. What this verification does not establish | 297 | 13 |
| 7. Next gate | 313 | 3 |

per-file cap: 577 quoted decision lines

