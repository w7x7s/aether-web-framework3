# Verification of Causal #364 v3.2

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/causal/verification_causal_364_v32.md`
- role: external-profgen-causal / kind: markdown / status: external
- size: 18.9 KiB, 311 line(s), sha256 `afe87498108e`
- modified: 2026-11-18

## Gist (first paragraph, verbatim)

- This record accompanies `design_causal_364_v32.md` and answers the independent review of v3.1 (`review_causal_364_v31.md`, 377 lines, 22,958 bytes, sha256 `8af70f9a93239e8a3d70e8a0d679e022b4e44beff83f1c789d033b0242feee95`), which returned SHOULD-FIX with four major and ten minor findings. It records what was re-run on 2026-11-18, what each finding's disposition is, and what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:3`

## Headings

- ### 2.1 The six selftests
- ### 2.2 `n_select.py` on the three sheets
- ### 2.3 `join_ledger.py` on the synthetic two-dump pair
- ### 2.4 `report_causal.py` on 48 synthetic units
- ### 2.5 `icc_check.py` on the frozen rows and on a tampered copy
- ### 2.6 `run_causal.py --check`
- ### 2.7 The mutation sweep
- ## 3. Disposition of the four major findings
- ## 4. Disposition of the ten minor findings
- ## 5. The rule, re-derived end to end
- ## 6. Rows and cost, re-derived
- ## 7. What changed between v3.1 and v3.2, and the figures it supersedes
- ## 8. What this verification does not establish
- ## 9. Next gate

## Key lines (verbatim)

- [decision] All hashes are sha256 of the file as it stood during this verification. If any file changes, its row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:16`
- [decision] **Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`, `pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py` and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.6). No hash in this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:51`
- [number] `sheet_ref` prints `n_clean = 36 (K = 18, df 17); bar_g_plan = 118.8 us`, `n_internal = 12`, and the planned-capability line `realized bar_g 83.8 us at lag-1 0, 99.9 us at lag-1 0.21`. `sheet_halt` prints `n_clean = halt [J3@1000 d point X_u = 226.3, pred(48) = 132.0 > 120]` and `the clean step halts the phase; no internal n is issued`. `sheet_lowdf` prints `row (0, 'J3@1000', 'd') has 6 - this is not the P4 dump` and exits before choosing. The wrong `--expect-sha` prints `sheet sha256 does not match --expect-sha deadbeef - refusing to choose n from an unidentified file` and exits 2. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:86`
- [decision] The single refusal is `n_rule.py`'s "the beta fraction stops early": the mutated bisection raises `RuntimeError: betacf did not converge` before any check can run, so it is classified *refused*, not *caught*, and not *survived*. No mutant went unapplied. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:167`
- [decision] **M1 - `icc_check.py` does not enforce its own recorded hash. FIXED.** `icc_check.py:47-53` now returns 2 immediately when `sha != EXPECTED_SHA`, printing `REFUSED the frozen block moved; no estimate is taken from this file.` Reproduced in §2.5: a one-newline tamper gives exit 2 and no table. The `--allow-unverified` escape the review suggested was deliberately **not** added - the tamper experiment uses a copied path instead, so the production tool has no bypass. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:173`
- [number] **M4 - "a planning miss costs time and nothing else" is false. FIXED.** Both occurrences 6.2 and 11.4 are replaced. The design now states the measured fact: at the reference unit sd the bar is 99.9 us at K_u = 18 and 84.4 us at K_u = 24 - 15.5 % narrower - and the narrower bar can turn a boundary cell into RESOLVED, so the choice of K is a capability decision, not a timing one. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:195`
- [verdict] **One defect found while writing this record.** 9.5 and the `report_causal` docstring said the padding label fires when the margin is "smaller than the difference between the two bars". The code (and its selftest) fires when the margin is smaller than the **pre-registered bar** - the honest condition, since a margin between `bar@K_plan` and `bar@K_u` resolves only because the block ran the extra units. At the reference scale a margin of 90 us at K_u = 24 resolves against 84.4 but not against 99.9; the old wording would have left it unlabelled. Both sentences now say "smaller than that pre-registered bar"; the code was right and is unchanged in behaviour (selftest still 20, exit 0; the 48-unit dry run still exit 0). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:218`
- [verdict] This record is the input to the second independent review of v3.2. A PASS there is the precondition for asking the owner for the freeze, build and run orders as separate steps. Until then the phase stays where it was: written, hashed, offline-verified, unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:309`

## Decision coverage (verbatim)

### Verification of Causal #364 v3.2 - `C:/tmp/profgen/causal/verification_causal_364_v32.md:1`

This record accompanies `design_causal_364_v32.md` and answers the independent review of v3.1
(`review_causal_364_v31.md`, 377 lines, 22,958 bytes,
sha256 `8af70f9a93239e8a3d70e8a0d679e022b4e44beff83f1c789d033b0242feee95`), which returned
SHOULD-FIX with four major and ten minor findings. It records what was re-run on 2026-11-18, what
each finding's disposition is, and what the check does **not** establish. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:3`

Scope: this verification is offline. No phase row was executed; no server was started; no number
below is a measurement of Aether or Actix. Every figure is either a tool output on synthetic or
frozen input, an arithmetic re-derivation, or a hash. Nothing here freezes v3.2, builds it, or
authorises a run: those are three separate owner decisions (design 0.4, OWNER_VISION). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:9`

### 1. Artifacts, as verified - `C:/tmp/profgen/causal/verification_causal_364_v32.md:14`

All hashes are sha256 of the file as it stood during this verification. If any file changes, its
row is void and the affected section must be re-derived before the freeze. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:16`

| artifact | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:19`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v32.md:20`

| `design_causal_364_v32.md` | 1,569 | 108,773 | `7c6f95a5fd0fddd5c58730f12b4734175c4406acc373a386be9b206be7cbb34c` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:21`

| `n_rule.py` | 408 | 18,322 | `530cb34b32510a10f206da06218a32a370c136668119dfe82d182a07d3a2bf4d` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:22`

| `n_select.py` | 310 | 13,931 | `ddba2c6d40983d80b99c498af4388e77ac9550aa5129ffeaa1ac1f0d5b13be24` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:23`

| `icc_check.py` | 195 | 9,365 | `e79e15dafe0ee742d11a0c0cc35985025c2a27f7b8e29f6460edfc9537c60997` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:24`

| `join_ledger.py` | 842 | 36,745 | `5faa8ede4315773c9ef90d5a547a0675bcc10e48c1a0f2d1fd190a71df2e98f7` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:25`

| `report_causal.py` | 365 | 15,758 | `94dc49a280e7dbf3134e83ee4e70d7ffb9d27def171c4d7c8ede36a9266562e6` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:26`

| `run_causal.py` | 1,275 | 57,513 | `87b858e5f272f58ba6f0207961cfd58ba135cf36c477b416fc7c36f220c7d0b6` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:27`

| `mutants_causal.py` | 211 | 10,885 | `f300540d8ab93a90f7f31db5864824d8fd49a157585e74c38e8e33493cc1b96c` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:28`

| `_mutants_report.py` | 74 | 2,766 | `aeb10ad66a76c4ccba3fa7132d1aa0fb83f94b8c8f93d5108a18e580789c1faf` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:29`

| `design_causal_364_v31.md` (superseded) | 1,438 | 97,948 | `1f177d4c98e106553f4598e4b4521c1aa87321f76183eed40d2ad2332d7c8110` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:30`

| `review_causal_364_v31.md` | 377 | 22,958 | `8af70f9a93239e8a3d70e8a0d679e022b4e44beff83f1c789d033b0242feee95` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:31`

Synthetic inputs used by the dry runs, all produced for this verification and containing no
measured data: - `C:/tmp/profgen/causal/verification_causal_364_v32.md:33`

| input | lines | bytes | sha256 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:36`

|---|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v32.md:37`

| `dryrun/sheet_ref.csv` | 21 | 468 | `9d9ce0ece6715adf78662c9520fb3cd26ad87ad1903c539024b106702c48cd3b` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:38`

| `dryrun/sheet_halt.csv` | 21 | 468 | `81e8ff91ac3218813853423e2bb305515cb1f651152a9e34f62602212d179371` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:39`

| `dryrun/sheet_lowdf.csv` | 9 | 198 | `023a2bba0b480df0df32822dea0973d19e981af8c5019fc869350056f7025f25` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:40`

| `dryrun/units_ref.jsonl` | 48 | 14,443 | `a78adf67192bd18918af04cea7d27c6ccc203c5a6404904a20d3a4ddef005cd7` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:41`

| `dryrun/dump_server.txt` | 4 | 216 | `e7b4b2df1965f7ab2ce0263694cf6d1eec52d738c8bb6e49daa73bcd20e48575` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:42`

| `dryrun/dump_client.txt` | 2 | 48 | `5b684cc20b13cf4c40d8a475be03e9cae7efae2a74ece015619614ef8de154be` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:43`

| `dryrun/dump_server_desync.txt` | 4 | 216 | `41041ba6d191bd8ac6ef0025a5f7ead4554949c0cbf906d2c72bfe0d2770620e` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:44`

The design's supersession header names v3.1 at 1,438 lines / 97,948 bytes / `1f177d4c…`; the file
on disk matches all three. The frozen noise rows the ancillary tool reads are
`C:/tmp/profgen/pair_noise/rows.jsonl`, whose sha256 the tool prints and compares
(`9a0f9635a8fd63ff421bfc9942be416f8fb6468f5bc4c3bd224c72ecaf9d0746`, 221 written / 216 entering). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:46`

**Artifacts the phase names but that do not exist yet** (the probe trees, `loadgen_ts.rs`,
`pressure.rs`, `echo_probe.rs`, `spin_arm.patch`, `instrument_causal.py`, `gen_manifest_causal.py`
and the six binaries): these are freeze-step products. `run_causal.py --check` is the machine
statement of the gap - on 2026-11-18 it named six missing binaries and exited 2 (§2.6). No hash in
this record or in the design points at a file that does not exist. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:51`

### 2. Reproduction, with captured output - `C:/tmp/profgen/causal/verification_causal_364_v32.md:57`

Run from `C:/tmp/profgen/causal`, Python 3 on this box. Every exit code below is the observed one. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:59`

### 2.1 The six selftests - `C:/tmp/profgen/causal/verification_causal_364_v32.md:61`

`n_select` grew 12 -> 18 checks (v3.1 -> v3.2: five sheet-shape refusals and one cross-condition
case). `report_causal` is new at 20; three of the 20 were added while closing the F2 padding
defect, and the total is what the selftest now pins. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:73`

### 2.2 `n_select.py` on the three sheets - `C:/tmp/profgen/causal/verification_causal_364_v32.md:77`

`sheet_ref` prints `n_clean = 36 (K = 18, df 17); bar_g_plan = 118.8 us`, `n_internal = 12`, and the
planned-capability line `realized bar_g 83.8 us at lag-1 0, 99.9 us at lag-1 0.21`. `sheet_halt`
prints `n_clean = halt [J3@1000 d point X_u = 226.3, pred(48) = 132.0 > 120]` and `the clean step
halts the phase; no internal n is issued`. `sheet_lowdf` prints `row (0, 'J3@1000', 'd') has 6 -
this is not the P4 dump` and exits before choosing. The wrong `--expect-sha` prints
`sheet sha256 does not match --expect-sha deadbeef - refusing to choose n from an unidentified
file` and exits 2. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:86`

### 2.3 `join_ledger.py` on the synthetic two-dump pair - `C:/tmp/profgen/causal/verification_causal_364_v32.md:94`

The desynced copy sets `t_p = 2500` above `t_send_done = 2000`, breaking the tiling; the good copy
closes it. Both dumps carry all seven required counters; omitting them was what originally failed
R12 in this dry run (the counters now appear as `cnt <peer> <ord> name=int…` and enter the join). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:108`

### 2.4 `report_causal.py` on 48 synthetic units - `C:/tmp/profgen/causal/verification_causal_364_v32.md:112`

The `bar@6` column is populated only when the family ran more than 6 internal units; at K = 6 it
prints `-` and no label is applied. The 48 units yield RESOLVED+ and NOT RESOLVED cells in both
families; that is the arithmetic of this file, not a claim about the phase. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:123`

### 2.5 `icc_check.py` on the frozen rows and on a tampered copy - `C:/tmp/profgen/causal/verification_causal_364_v32.md:127`

```
$ python icc_check.py
  sha256 9a0f9635…  MATCHES the record                                 exit 0
  (prints the ANOVA ICC/DE table and the pair-scale table)

$ cp rows.jsonl /c/tmp/icc_tamper/rows.jsonl && printf '\n' >> it && python icc_check.py it
  sha256 5f7e66bd…  DOES NOT MATCH the recorded hash
  REFUSED   the frozen block moved; no estimate is taken from this file.   exit 2
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v32.md:129`

This is finding M1 closed: no estimate is printed from a moved file (v3.1 printed the estimate and
continued). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:139`

### 2.6 `run_causal.py --check` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:142`

Six missing, exit 2, refusing to execute until the list is empty - exactly what design 12.2 says. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:155`

### 2.7 The mutation sweep - `C:/tmp/profgen/causal/verification_causal_364_v32.md:157`

```
$ python mutants_causal.py
run_causal.py control: selftest: 66 checks pass   -> 22 mutants: 22 caught
n_rule.py control:    selftest: 56 checks pass    -> 26 mutants: 25 caught, 1 refused
icc_check.py control: selftest: 10 checks pass    ->  8 mutants:  8 caught
56 mutants over 3 targets: 55 caught by a check, 1 refused before a check, none survived
```

- source: `C:/tmp/profgen/causal/verification_causal_364_v32.md:159`

The single refusal is `n_rule.py`'s "the beta fraction stops early": the mutated bisection raises
`RuntimeError: betacf did not converge` before any check can run, so it is classified *refused*, not
*caught*, and not *survived*. No mutant went unapplied. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:167`

### 3. Disposition of the four major findings - `C:/tmp/profgen/causal/verification_causal_364_v32.md:171`

**M1 - `icc_check.py` does not enforce its own recorded hash. FIXED.** `icc_check.py:47-53` now
returns 2 immediately when `sha != EXPECTED_SHA`, printing `REFUSED the frozen block moved; no
estimate is taken from this file.` Reproduced in §2.5: a one-newline tamper gives exit 2 and no
table. The `--allow-unverified` escape the review suggested was deliberately **not** added - the
tamper experiment uses a copied path instead, so the production tool has no bypass. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:173`

**M2 - the realized bar specified twice, once without the drift guard; guard optional. FIXED.**
Design 9.1 now states the one formula, `bar_g = t(1-a'/2, K_u-1) * max(sd(g_u), sd(h_u)) * D_g /
sqrt(K_u)` with `D_g = sqrt(max(1, 1 + 2*max(lag1(g_u), lag1(h_u), 0)))` read at the cell's own
lag-1 and floored at 1 (so it can only widen a bar). 6.2 and 12.2 point at 9.1 and no longer restate
a second version. `n_rule.realized_bar(sd_unit, K, lag1)` has no default for `lag1`; the selftest
pins `realized_bar refuses an omitted lag-1 -> True`. `n_rule.py` prints 83.8 us at lag 0 and
99.9 us at lag 0.21, and `n_select` prints both, so the 19 % gap the review measured is now visible
in the output rather than hidden in a default. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:179`

**M3 - the three verdict tools do not exist. FIXED for the tools, EXPLICIT about the rest.**
`join_ledger.py`, `report_causal.py` and `run_causal.py` now exist, carry the same `--selftest`
pattern, and are hashed in §1. Their behaviour is pinned (25 / 20 / 66 checks; 56-mutant sweep).
The artifacts that genuinely do not exist are the freeze-step products, and 12.2 now says which
class each entry is in and cites `run_causal.py --check` as the machine statement of the gap. The
design no longer implies the whole list is already hashable. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:188`

**M4 - "a planning miss costs time and nothing else" is false. FIXED.** Both occurrences 6.2 and
11.4 are replaced. The design now states the measured fact: at the reference unit sd the bar is
99.9 us at K_u = 18 and 84.4 us at K_u = 24 - 15.5 % narrower - and the narrower bar can turn a
boundary cell into RESOLVED, so the choice of K is a capability decision, not a timing one. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:195`

### 4. Disposition of the ten minor findings - `C:/tmp/profgen/causal/verification_causal_364_v32.md:200`

| id | finding | disposition | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:202`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v32.md:203`

| m1 | "18 minutes" for the 0.458 case is half the variant cost | 0.6:226 now reads "+216 recorded rows and about 43 minutes (12.1)"; 6 h 25 - 5 h 42 = 43 min | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:204`

| m2 | `K` overloaded (tests vs units) | 9.1 names the family count `K_f` (2 or 6) and the unit count `K_u`; 9.3 uses `K_f = 2`; 12.2 keeps `K_PLAN`/`K_Q_PLAN` distinct from `K_f` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:205`

| m3 | I3 has no rate and no pinning | 8.2 I3 row: "instrumented J0@c64, J4@c64 at 3000 req/s, workers pinned 0-7" | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:206`

| m4 | restart itemization not derivable from one rule | 12.1 states one rule - a server start, a pressure start and a pressure stop are each one event - and recounts 2+36+72+3+12+24+2+96 = 247 at 15 s = 62 min; v3.1's 205 was short by exactly P4's 16 J4 sub-blocks x 2 and I3's 6 x 2 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:207`

| m5 | "same sign over units" undefined | 9.1 replaces it with `sign(median_u g) = sign(mean_u g)`, no count | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:208`

| m6 | 150 us realized ceiling not in 9.3 | 9.3's rule block now carries `realized cap: bar_mix > 150 us -> no CONSISTENT-X ... UNRESOLVED` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:209`

| m7 | 6.1 overstates what the screen measures | 6.1 now says `X` is "a planning bound, not an exact planning sd", and names `Var(g) = Var(d_J) + Var(d_0) - 2 Cov_process` with `Cov_process >= 0` | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:210`

| m8 | `n_select` picks the internal worst cell by point value | the governing cell is now `max(int_cells, key=lambda c: bar_q_plan(12, x_padded(...)))`; the point path only applies at n_int = 24 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:211`

| m9 | v3 residue in `icc_check.py` and 8.2 | the docstring no longer claims a `RHO_MAX` relation; 8.2 states m = 2 as the pre-registered pairing unit and reports the ICC table as descriptive | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:212`

| m10 | the sheet has no provenance | `n_select` requires exactly the 20 P4 rows, every row df 7, and refuses a wrong `--expect-sha` (exit 2); df 6 exits 4, df 8 exits 2 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:213`

All ten reproduce the review's own reading of the file and are closed in the tree, not only in
prose. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:215`

**One defect found while writing this record.** 9.5 and the `report_causal` docstring said the
padding label fires when the margin is "smaller than the difference between the two bars". The code
(and its selftest) fires when the margin is smaller than the **pre-registered bar** - the honest
condition, since a margin between `bar@K_plan` and `bar@K_u` resolves only because the block ran the
extra units. At the reference scale a margin of 90 us at K_u = 24 resolves against 84.4 but not
against 99.9; the old wording would have left it unlabelled. Both sentences now say "smaller than
that pre-registered bar"; the code was right and is unchanged in behaviour (selftest still 20, exit
0; the 48-unit dry run still exit 0). - `C:/tmp/profgen/causal/verification_causal_364_v32.md:218`

### 5. The rule, re-derived end to end - `C:/tmp/profgen/causal/verification_causal_364_v32.md:227`

* drift bound `D = sqrt(1 + 2*0.21) = 1.1916` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:231`

* quantiles `t(0.9875,17) = 2.4581`, `t(0.9875,23) = 2.3979`, `t(0.9958333,5) = 4.2193`,
  `t(0.9958333,11) = 3.2081` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:232`

* the reference row `s0 = 102.3, f = 1.00`: `X_u = 144.7`, `RSE 18.9 %`, `X_hi = 172.0`,
  `pred(36) = 99.9`, `padded pred_hi(36) = 118.8`, `pred(48) = 84.4` -> n = 36 - `C:/tmp/profgen/causal/verification_causal_364_v32.md:234`

* switch points `n=36` up to `X_u = 146.2`, `n=48` up to `205.7`, halt above - `C:/tmp/profgen/causal/verification_causal_364_v32.md:236`

* internal bound at `bar_g_plan = 118.8`: `X_Q <= 36.5` (n=12 padded), `X_Q <= 80.7` (n=24 point) - `C:/tmp/profgen/causal/verification_causal_364_v32.md:237`

* `bar_mix` worst case `= sqrt(1 + 0.75^2) * bar_g = 1.250 * 118.8 = 148.4 <= 150` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:238`

* realized at the measured scale: `83.8` at lag-1 0, `99.9` at lag-1 0.21 - `C:/tmp/profgen/causal/verification_causal_364_v32.md:239`

* F1: `t(17)/sqrt(18) = 0.5793`, `t(23)/sqrt(24) = 0.4894`; narrowing `1 - 0.4894/0.5793 =
  15.5 %` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:243`

* F2: `t(5)/sqrt(6) = 1.7225`, `t(11)/sqrt(12) = 0.9261`; narrowing `1 - 0.9261/1.7225 =
  46.2 %` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:245`

Both percentages in the design check out. The `report_causal` selftest pins the label at both
pre-registered baselines: `K_u = 18` for F1 and `K_Q = 6` for F2
(`K_Q_PLAN = 6`, `bar@6` column). Before this fix, F2 resolutions at K_Q = 12 escaped the label -
the exact defect class the third review raised. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:248`

### 6. Rows and cost, re-derived - `C:/tmp/profgen/causal/verification_causal_364_v32.md:253`

* family block 924 / 673; P4 clean screen 288 / 192 and internal 96 / 64; **block total (pilot
  aside) 1,308 recorded / 929 usable** - `C:/tmp/profgen/causal/verification_causal_364_v32.md:255`

* phase total with the pilot's 58 rows: **1,366 / 987** - `C:/tmp/profgen/causal/verification_causal_364_v32.md:257`

* exclusions 379 = 6+108+108+3+12+12+2+96+32; they are inside the row time (executed, then dropped) - `C:/tmp/profgen/causal/verification_causal_364_v32.md:258`

* restarts: 247 events x 15 s = 61.75 min ~ 62 min, itemised 2+36+72+3+12+24+2+96 (S1 2, S2 36,
  S3 36 server + 36 pressure, I1 3, I2 12, I3 12 + 12, I4 2, P4 64 + 32) - `C:/tmp/profgen/causal/verification_causal_364_v32.md:259`

* base: 1,366 x 9.45 s = 215.1 min, + 62 restarts, + 65 ruler = 342.1 min = **5 h 42** - `C:/tmp/profgen/causal/verification_causal_364_v32.md:261`

* variants: n_internal 24 `1,438 / 1,035` -> 6 h 02; n_clean 48 `1,582 / 1,131` -> 6 h 25;
  both `1,654 / 1,179` -> 6 h 45; block totals without the pilot `1,380 / 1,524 / 1,596` and
  usable `977 / 1,073 / 1,121` - `C:/tmp/profgen/causal/verification_causal_364_v32.md:262`

* variant restart events: 283 (71 min) each for a single variant, 319 (80 min) for both - `C:/tmp/profgen/causal/verification_causal_364_v32.md:265`

The 8.2 table's pilot-excluded figure is labelled "block total (pilot aside)" and a bridge
sentence states 12.1's 1,366 / 987 = 1,308 / 929 + 58. The earlier "phase total 1,308" label was
the workshop error this record records. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:267`

## 7. What changed between v3.1 and v3.2, and the figures it supersedes - `C:/tmp/profgen/causal/verification_causal_364_v32.md:271`

| v3.1 | v3.2 | reason | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:273`

|---|---|---| - `C:/tmp/profgen/causal/verification_causal_364_v32.md:274`

| restarts 205 / 51 min | **247 / 62 min** | P4's 16 J4 sub-blocks and I3's 6, each start+stop, under the one-event rule (m4) | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:275`

| base 5 h 35 | **5 h 42** | the 11 added minutes of restarts | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:276`

| n_clean 48 variant 6 h 18 | **6 h 25** | same | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:277`

| "phase total 1,308" | **block total (pilot aside) 1,308; phase 1,366** | the pilot's 58 rows are priced in 12.1 (label defect) | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:278`

| "+32 restarts" in 0.5 | **+64 restart-class events** (96 vs v3's 32) | the one-event rule counts P4 as executed | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:279`

| n_select 12 checks | **18 checks** | sheet-shape refusals (m10) | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:280`

| report_causal absent | **20 checks** | the tool now exists; the F2 baseline bug was found and fixed while verifying it | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:281`

| realized bar as one formula without a mandatory lag | **one formula, lag-1 mandatory** | M2 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:282`

| icc_check prints DOES NOT MATCH and continues | **exits 2 with no estimate** | M1 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:283`

| K = test count and unit count | **K_f / K_u / K_Q** | m2 | - `C:/tmp/profgen/causal/verification_causal_364_v32.md:284`

The "+51 min" clause in 0.5 is qualified as v3's own row and restart count (it points at
`verification_causal_364_v3.md` section 6) and is the owner's affordability call, not the
reviewer's. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:286`

### 8. What this verification does not establish - `C:/tmp/profgen/causal/verification_causal_364_v32.md:290`

* **It does not freeze, build or run the phase.** No binary was produced; no measurement was taken. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:292`

* **It does not prove the tools correct** - it shows their selftests pass and that a 56-mutant
  sweep leaves none surviving. A selftest is a pin on behaviour the author wrote; it cannot
  establish that the behaviour is the right one. That is the second reviewer's question. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:293`

* **It does not establish that the design's prose and the tools agree everywhere** - the tools were
  exercised on synthetic inputs that mimic the documented shapes, not on a real P4 sheet or a real
  two-dump pair. The first real sheet and dump will be the first inputs the tools did not author. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:296`

* **It does not establish the runtime cost.** The 5 h 42 is an arithmetic projection at 9.4-9.5
  s/row and 15 s per restart event; only an owner-run block can price it. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:299`

* **It does not close the freeze-step gap.** Six binaries and the probe trees are still missing;
  `run_causal.py --check` exit 2 is the standing evidence. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:301`

* **The design hash in §1 is the hash at this verification.** Any edit after this record - including
  one the second review asks for - voids the hash and the affected sections, and requires a new
  record, not an amendment of this one. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:303`

### 9. Next gate - `C:/tmp/profgen/causal/verification_causal_364_v32.md:307`

This record is the input to the second independent review of v3.2. A PASS there is the precondition
for asking the owner for the freeze, build and run orders as separate steps. Until then the phase
stays where it was: written, hashed, offline-verified, unbuilt. - `C:/tmp/profgen/causal/verification_causal_364_v32.md:309`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Verification of Causal #364 v3.2 | 1 | 9 |
| 1. Artifacts, as verified | 14 | 35 |
| 2. Reproduction, with captured output | 57 | 1 |
| 2.1 The six selftests | 61 | 3 |
| 2.2 `n_select.py` on the three sheets | 77 | 7 |
| 2.3 `join_ledger.py` on the synthetic two-dump pair | 94 | 3 |
| 2.4 `report_causal.py` on 48 synthetic units | 112 | 3 |
| 2.5 `icc_check.py` on the frozen rows and on a tampered copy | 127 | 11 |
| 2.6 `run_causal.py --check` | 142 | 1 |
| 2.7 The mutation sweep | 157 | 10 |
| 3. Disposition of the four major findings | 171 | 23 |
| 4. Disposition of the ten minor findings | 200 | 22 |
| 5. The rule, re-derived end to end | 227 | 17 |
| 6. Rows and cost, re-derived | 253 | 14 |
| 7. What changed between v3.1 and v3.2, and the figures it supersedes | 271 | 15 |
| 8. What this verification does not establish | 290 | 14 |
| 9. Next gate | 307 | 3 |

per-file cap: 577 quoted decision lines

