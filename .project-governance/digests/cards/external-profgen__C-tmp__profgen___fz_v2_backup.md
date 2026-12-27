# Pre-run freeze record — noise-control block (revision 2)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/_fz_v2_backup.md`
- role: external-profgen / kind: markdown / status: external
- size: 16.9 KiB, 283 line(s), sha256 `f86f36ae661d`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Author: the agent that wrote the tools. Status of the experiment: **not run.** No row of the 216-row block has been executed. No `C:/tmp/profgen/pair_noise/` directory exists. - `C:/tmp/profgen/_fz_v2_backup.md:3`

## Headings

- # Pre-run freeze record — noise-control block (revision 2)
- ## 1. Frozen artifacts
- ## 2. What was verified offline
- ### 2.1 The plan is the exact rotation the design specifies
- ### 2.2 The design's numeric tables come from this generator
- ### 2.3 The tools, on synthetic but plan-exact blocks
- ### 2.4 The manifest branch
- ### 2.5 The round2 unit-cost copies
- ### 2.6 Every check the fixes added fails without its fix
- ## 3. Limits of this verification
- ## 4. Reproduction
- ## 5. Revision history and state

## Key lines (verbatim)

- [decision] **Why this is revision 2.** Revision 1 (`beead9a2…` runner, `4fb581e9…` report, `bd7760e0…` manifest) was written before the fourth review. That review returned SHOULD-FIX with five required fixes against revision 1; they are applied in revision 2, together with two hardening changes and one defect I found while verifying. Revision 1 was never used to run a row, and its hashes are superseded everywhere. What changed, and the evidence that each change is real, is in `review_2026-11-15_tools_prerun.md`. - `C:/tmp/profgen/_fz_v2_backup.md:13`
- [decision] `aether_self` is the same executable as `aether` and is recorded under its own label. Revision 1 listed the unit-cost helper as `unitcost/unitcost_run.py`; that path does not exist. The file the runner freezes as `unitcost_helper` is `C:\tmp\profgen\unitcost_run.py`, named in the row above. Revision 1 also placed it among the last round's evidence, which was wrong: it is inside the frozen set, and the round2 copy is what must not edit it. - `C:/tmp/profgen/_fz_v2_backup.md:39`
- [decision] Context, not a frozen field: repository HEAD at the time of this record is `9ba90f78db760374e64cc9c94a9863f725debe4a`, and `git diff -- framework` hashes to `f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3` (306080 bytes; the working tree already carries uncommitted changes). The runner records those two values at row 1 and the report refuses if either moves before the 216th valid row. - `C:/tmp/profgen/_fz_v2_backup.md:49`
- [decision] `validate_plan(build_plan())` returns no problems. The check now has two layers: it compares the plan to the canonical `build_plan()` row by row, and it re-derives the section-4 counts. A plan that is a permutation of a legal rep — same labels, same connection blocks, same rotation table — is still refused, which the count layer alone cannot do. `balance()` reproduces design section 4: - `C:/tmp/profgen/_fz_v2_backup.md:62`
- [number] **The smoke-run unit price is not evidence.** That execution measured 9.996-12.016 us/switch with host CPU at 61.5/67.8%, versus 2.032-3.674 us at 19.1/23.4% for the retained seven. It is load-inflated, it is excluded from every bound, and the block's own pre/post measurement in design section 9 is what will price the mechanism. If those prices come in near 12 us, G5's bounds scale by roughly 3.3x; that is an honest possible outcome, not a defect. - `C:/tmp/profgen/_fz_v2_backup.md:239`

## Decision coverage (verbatim)

### Pre-run freeze record — noise-control block (revision 2) - `C:/tmp/profgen/_fz_v2_backup.md:1`

Date: 2026-11-15. Author: the agent that wrote the tools. Status of the experiment: **not run.**
No row of the 216-row block has been executed. No `C:/tmp/profgen/pair_noise/` directory exists. - `C:/tmp/profgen/_fz_v2_backup.md:3`

This record freezes the artifacts and reports what was verified offline, so that the fourth,
independent review can be completed against a fixed object. - `C:/tmp/profgen/_fz_v2_backup.md:6`

It is not a review, not a verdict and not a performance result. The authority on what was frozen
is `pair_noise/identity.json`, written by the runner immediately before row 1 and re-derived by
`report_noise.py` at report time; the table below is the same content read one step earlier. - `C:/tmp/profgen/_fz_v2_backup.md:9`

**Why this is revision 2.** Revision 1 (`beead9a2…` runner, `4fb581e9…` report, `bd7760e0…`
manifest) was written before the fourth review. That review returned SHOULD-FIX with five required
fixes against revision 1; they are applied in revision 2, together with two hardening changes and
one defect I found while verifying. Revision 1 was never used to run a row, and its hashes are
superseded everywhere. What changed, and the evidence that each change is real, is in
`review_2026-11-15_tools_prerun.md`. - `C:/tmp/profgen/_fz_v2_backup.md:13`

### 1. Frozen artifacts - `C:/tmp/profgen/_fz_v2_backup.md:20`

| path | bytes | sha256 | - `C:/tmp/profgen/_fz_v2_backup.md:22`

|---|---|---| - `C:/tmp/profgen/_fz_v2_backup.md:23`

| `C:\tmp\profgen\run_pair_noise.py` | 27849 | `08b7433d84e8de8032265ae6018970786720a0a8ce90da9d0311aabf58cd7d62` | - `C:/tmp/profgen/_fz_v2_backup.md:24`

| `C:\tmp\profgen\report_noise.py` | 31803 | `1cff21f4f47b131d551b6773e27eb5994fe92929f6ad76ec844f0e6789e52eba` | - `C:/tmp/profgen/_fz_v2_backup.md:25`

| `C:\tmp\profgen\gen_manifest.py` | 18769 | `289346fcd13bfd7d156dad9fd6fc943606ec9f818e87852a128ec8e49e511dc4` | - `C:/tmp/profgen/_fz_v2_backup.md:26`

| `C:\tmp\profgen\design_noise_control.md` | 23092 | `249c2c5fcfe505b5986941f21d9f93da9e6a7bdc041d4c290c36297fb64e64d6` | - `C:/tmp/profgen/_fz_v2_backup.md:27`

| `C:\tmp\profgen\unitcost\PROVENANCE.md` | 11737 | `0c02a58b305872f8c7ba568b64cd70562f9168e4415e7e739601b61abd21b2d8` | - `C:/tmp/profgen/_fz_v2_backup.md:28`

| `C:\tmp\profgen\unitcost_run.py` | 4919 | `9e06270c61a10d5063355b9667c00fdf03293e555d072efa899672d2f785b2b1` | - `C:/tmp/profgen/_fz_v2_backup.md:29`

| `C:\tmp\profgen\unitcost\round2\switch_repeat.py` | 2551 | `e404a3d52b03c34a67e08b552776216490e67b02f4e504cdc5e942af1d74608c` | - `C:/tmp/profgen/_fz_v2_backup.md:30`

| `C:\tmp\profgen\unitcost\round2\unitcost_run.py` | 5416 | `dae6f527a87c9502c8934fbbe3dca8c72ef6e989ac79169335c096616b5ef47f` | - `C:/tmp/profgen/_fz_v2_backup.md:31`

| `C:\tmp\profgen\unitcost\ctxcheck.exe` | 238080 | `50450158c717a0f6955c2e29c6260fd67d6d85e524e37bc926a968214b09b0be` | - `C:/tmp/profgen/_fz_v2_backup.md:32`

| `C:\tmp\profgen\unitcost\unitcost.exe` | 269312 | `33b12d92607c88a746f082381b99ce38f7a21138e3675ebc7b013aa042d3f428` | - `C:/tmp/profgen/_fz_v2_backup.md:33`

| `framework\target\release\examples\openloop_loadgen.exe` | 579072 | `0e710d34cbc1b404778b3cb373dd4744abdd0935e1b7cd19a25381af02457ea8` | - `C:/tmp/profgen/_fz_v2_backup.md:34`

| `framework\benchmarks\comparators\target\release\aether_arm.exe` | 3329024 | `12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3` | - `C:/tmp/profgen/_fz_v2_backup.md:35`

| `framework\benchmarks\comparators\target\release\actix_arm.exe` | 3276800 | `55594a0037bb38ed7d5fee8d603c538e2b2102d602f29eae44b313db52e455ed` | - `C:/tmp/profgen/_fz_v2_backup.md:36`

| `C:\tmp\profgen\expect.txt` | 20 | `b808daea0f225957b3cddad9d5e33cb8dd4da1dbfc1d764e291f8d2e9fa4f857` | - `C:/tmp/profgen/_fz_v2_backup.md:37`

`aether_self` is the same executable as `aether` and is recorded under its own label. Revision 1
listed the unit-cost helper as `unitcost/unitcost_run.py`; that path does not exist. The file the
runner freezes as `unitcost_helper` is `C:\tmp\profgen\unitcost_run.py`, named in the row above.
Revision 1 also placed it among the last round's evidence, which was wrong: it is inside the
frozen set, and the round2 copy is what must not edit it. - `C:/tmp/profgen/_fz_v2_backup.md:39`

These last-round evidence files are **not read by this block** and are left untouched:
`design_pair_round.md` (`757296d6…`), `unitcost/switch_repeat.py` (`eb05bd9f…`),
`unitcost/unitcost.json` (`ec5c26b3…`), `unitcost/switch_repeat.json` (`1a066685…`). - `C:/tmp/profgen/_fz_v2_backup.md:45`

Context, not a frozen field: repository HEAD at the time of this record is
`9ba90f78db760374e64cc9c94a9863f725debe4a`, and `git diff -- framework` hashes to
`f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3` (306080 bytes; the working
tree already carries uncommitted changes). The runner records those two values at row 1 and the
report refuses if either moves before the 216th valid row. - `C:/tmp/profgen/_fz_v2_backup.md:49`

### 2. What was verified offline - `C:/tmp/profgen/_fz_v2_backup.md:55`

All of the following ran on the frozen files above, without starting a server and without writing
outside `C:\tmp\profgen\_verify\`. - `C:/tmp/profgen/_fz_v2_backup.md:57`

### 2.1 The plan is the exact rotation the design specifies - `C:/tmp/profgen/_fz_v2_backup.md:60`

`validate_plan(build_plan())` returns no problems. The check now has two layers: it compares the
plan to the canonical `build_plan()` row by row, and it re-derives the section-4 counts. A plan
that is a permutation of a legal rep — same labels, same connection blocks, same rotation table —
is still refused, which the count layer alone cannot do. `balance()` reproduces design section 4: - `C:/tmp/profgen/_fz_v2_backup.md:62`

- 216 rows, 36 reps, 2 shapes, 3 labels. - `C:/tmp/profgen/_fz_v2_backup.md:67`

- Per shape, every label sits at positions 0/1/2 exactly 12/12/12; over both shapes 24/24/24. - `C:/tmp/profgen/_fz_v2_backup.md:68`

- Within each shape block the predecessor split is 12/12 and 0 for itself — no label ever follows
  itself inside a block. - `C:/tmp/profgen/_fz_v2_backup.md:69`

- `first_in_rep` = 12 per label; c8 first-in-shape / second-in-shape = 18/18 per label. - `C:/tmp/profgen/_fz_v2_backup.md:71`

- Shape order F = 18 reps, R = 18 reps; each of the 6 orders crossed with each shape order occurs
  exactly 3 times (12 cells, 3 each). - `C:/tmp/profgen/_fz_v2_backup.md:72`

- Cross-rep boundaries over 35: aether 2/3/6, actix 3/3/6, aether_self 6/6/0 (11 + 12 + 12). - `C:/tmp/profgen/_fz_v2_backup.md:74`

Five single-field mutations are each refused. One of them — a flipped `conns` value — was already
refused by the count layer in revision 1. The other four were not: two labels swapped inside a c8
block, a c8 block rotated, a rep's `shape_order` flipped, and a whole rep block reordered so its
c64 rows come first all passed the revision-1 counts. They are refused only by the canonical
comparison added in revision 2. - `C:/tmp/profgen/_fz_v2_backup.md:76`

### 2.2 The design's numeric tables come from this generator - `C:/tmp/profgen/_fz_v2_backup.md:82`

- Section 2 means / null means / sd(null) / s used / projected bar36 / mean-over-bar36 / old edge
  reproduce for all 8 cells. Worst difference is 0.823 of the last printed digit. - `C:/tmp/profgen/_fz_v2_backup.md:88`

- `t(0.996875, 35) = 2.909696873389284`, the constant the design's projection and the block's
  estimator both use. - `C:/tmp/profgen/_fz_v2_backup.md:90`

- Section 7 columns reproduce for all 8 cells: c8 p50 0.7506 / 1.471 / 0.1633, c8 cpu 0.7488 /
  1.629 / 0.1255, c64 p50 0.6761 / -1.893 / 0.0793, c64 cpu 0.8363 / -2.185 / 0.0464, c8 switch
  0.0549 / 0.103 / 0.9194, c8 fault 0.2471 / 0.464 / 0.6497, c64 switch 0.0446 / 0.084 / 0.9344,
  c64 fault 0.0163 / 0.031 / 0.9760. - `C:/tmp/profgen/_fz_v2_backup.md:92`

This matters because the design's stated expected behaviour of the null gate on this host is
therefore not an estimate from memory; it is what the frozen estimator prints on the retained rows. - `C:/tmp/profgen/_fz_v2_backup.md:97`

### 2.3 The tools, on synthetic but plan-exact blocks - `C:/tmp/profgen/_fz_v2_backup.md:100`

The halt case substitutes `run_row` with a stub that always fails, so the state machine is
exercised without a server: every attempt lands in `state` before validity is tested, and
`halt.json` names attempts `1` and `2` for the rep that exhausted its retry. Revision 1 recorded
an attempt only when it was valid, so a halted block held no record of what it tried. - `C:/tmp/profgen/_fz_v2_backup.md:156`

### 2.4 The manifest branch - `C:/tmp/profgen/_fz_v2_backup.md:161`

- no argument → `default_section()`, the historic behaviour; - `C:/tmp/profgen/_fz_v2_backup.md:172`

- `--round pair` or `--round noise`, in the two-token form or as `--round=pair` / `--round=noise`
  → that section only; - `C:/tmp/profgen/_fz_v2_backup.md:173`

- anything else (`--rounds`, `--round` with no value, `--round noise extra`, an unknown round) →
  a message on stderr and exit 2, before any write. - `C:/tmp/profgen/_fz_v2_backup.md:175`

A typo therefore cannot truncate `MANIFEST.txt` by falling through to the default section. - `C:/tmp/profgen/_fz_v2_backup.md:178`

### 2.5 The round2 unit-cost copies - `C:/tmp/profgen/_fz_v2_backup.md:180`

`unitcost/round2/switch_repeat.py` and `unitcost/round2/unitcost_run.py` differ from last round's
drivers only in the docstring, the required `--out` argument and the print path, plus one
`sys.path` insert in `switch_repeat.py` that reuses the unedited `unitcost_run.drive_ctx`. The
`unitcost_run.py` copy is self-contained and carries no such insert. Revision 1 said both had the
insert; that was imprecise. Both refuse to run without `--out` (exit 2). A smoke execution wrote
only the file named by `--out`, inside `_verify/`. - `C:/tmp/profgen/_fz_v2_backup.md:182`

### 2.6 Every check the fixes added fails without its fix - `C:/tmp/profgen/_fz_v2_backup.md:189`

`_verify_sensitivity.py` reconstructs the pre-fix runner by reversing the five fixes in memory, and
loads a copy of the report with one guard deleted per case. 13 of 13 cells match a recorded
outcome: 11 flip between the pre-fix (or guard-deleted) behaviour and the current one, and 2 are
regression pins that must stay green in both. - `C:/tmp/profgen/_fz_v2_backup.md:191`

| check | pre-fix / guard deleted | current code | - `C:/tmp/profgen/_fz_v2_backup.md:196`

|---|---|---| - `C:/tmp/profgen/_fz_v2_backup.md:197`

| `validate_plan` on reordered blocks | accepted | rejected | - `C:/tmp/profgen/_fz_v2_backup.md:198`

| `validate_plan` on two labels swapped | accepted | rejected | - `C:/tmp/profgen/_fz_v2_backup.md:199`

| `validate_plan` on a c8 rotation | accepted | rejected | - `C:/tmp/profgen/_fz_v2_backup.md:200`

| `validate_plan` on a changed `shape_order` | accepted | rejected | - `C:/tmp/profgen/_fz_v2_backup.md:201`

| `validate_plan` on a flipped `conns` field | rejected | rejected | - `C:/tmp/profgen/_fz_v2_backup.md:202`

| halt records both attempts | `attempts={}, rows=12` | `attempts=['1', '2']` | - `C:/tmp/profgen/_fz_v2_backup.md:203`

| truncated rows line (runner `load_state`) | `JSONDecodeError` | clean refusal | - `C:/tmp/profgen/_fz_v2_backup.md:204`

| complete resume repairs `identity_after` | `wrote=False, valid_rows=None` | `wrote=True, valid_rows=216` | - `C:/tmp/profgen/_fz_v2_backup.md:205`

| complete resume keeps a recorded `identity_after` | kept | kept | - `C:/tmp/profgen/_fz_v2_backup.md:206`

| report: G1 row with `failed=None` | `TypeError` | reports | - `C:/tmp/profgen/_fz_v2_backup.md:207`

| report: a moved harness is refused | reports | refused | - `C:/tmp/profgen/_fz_v2_backup.md:208`

| report: a moved expect file is refused | reports | refused | - `C:/tmp/profgen/_fz_v2_backup.md:209`

| report: a truncated rows line is refused | `JSONDecodeError` | refused | - `C:/tmp/profgen/_fz_v2_backup.md:210`

The two pins are the ones that must not distinguish the versions: a flipped `conns` field was
already refused before the fix, and a recorded `identity_after` must be preserved rather than
rewritten. A cell whose value does not match its recorded pair is printed as a mismatch and fails
the run; the script also asserts that the set of cell names equals the recorded set, so a cell
that never executed cannot pass silently. - `C:/tmp/profgen/_fz_v2_backup.md:212`

### 3. Limits of this verification - `C:/tmp/profgen/_fz_v2_backup.md:218`

Stated so the review is not asked to certify more than was done: - `C:/tmp/profgen/_fz_v2_backup.md:220`

1. **No row has been run.** The block's live path — server start, load, external counters, a
   written `rows.jsonl` — is unexercised in this freeze. The runner's state machine and the
   report's refusals were exercised on fixtures only. - `C:/tmp/profgen/_fz_v2_backup.md:222`

2. **The halt path is untested end to end.** `halt.json` and exit 3 on a second invalid attempt
   were exercised through the state machine with a stubbed `run_row`; the first live block is the
   first real test of it. - `C:/tmp/profgen/_fz_v2_backup.md:225`

3. **Fixtures are synthetic.** They use the real plan and the real arm hashes but invented metric
   values, so they prove the code paths, not the host. - `C:/tmp/profgen/_fz_v2_backup.md:228`

4. **The report re-hashes what it can reach, not the plan.** At report time it re-derives the rule,
   the block size, the moved-fields record, the valid-row and rep counts, the rows file's sha, the
   generator's own sha, `frozen_files` (design, provenance, generator, manifest tool, unit-cost
   helper, the two round2 copies, the two unit-cost executables), the three arm executables, the
   loadgen, the runner's own file, the expect file, and HEAD plus `git diff -- framework`. It
   prints `plan_sha256` but does not rebuild the plan; the plan's shape is enforced by the runner's
   `validate_plan` before row 1, and every row records its own `run_seq`/`rep`/`rot`/
   `shape_order`/`shape_pos`/`pos`/`conns`/`label`, which the report checks against the frozen arm
   set and the frozen rotation. - `C:/tmp/profgen/_fz_v2_backup.md:230`

5. **The smoke-run unit price is not evidence.** That execution measured 9.996-12.016 us/switch
   with host CPU at 61.5/67.8%, versus 2.032-3.674 us at 19.1/23.4% for the retained seven. It is
   load-inflated, it is excluded from every bound, and the block's own pre/post measurement in
   design section 9 is what will price the mechanism. If those prices come in near 12 us, G5's
   bounds scale by roughly 3.3x; that is an honest possible outcome, not a defect. - `C:/tmp/profgen/_fz_v2_backup.md:239`

6. **Nothing here says the block will isolate noise.** Whether the rotation, the null gate and the
   retry rule actually separate host drift from an arm difference on this host is exactly what the
   review and the run are for. A PASS on this record would mean the tools implement the approved
   design and refuse when their inputs move; it would not mean the experiment succeeds. - `C:/tmp/profgen/_fz_v2_backup.md:244`

7. **The freeze binds only while the files are unedited.** Any edit to a frozen file changes its
   sha256, and the report refuses to issue a verdict. - `C:/tmp/profgen/_fz_v2_backup.md:248`

### 4. Reproduction - `C:/tmp/profgen/_fz_v2_backup.md:251`

The four verifier scripts are themselves scratch; they are not frozen, they are not part of the
block, and they are listed only so the checks can be repeated. The frozen hashes above are the
ones the runner writes at row 1. - `C:/tmp/profgen/_fz_v2_backup.md:261`

If the block is approved, the run and report commands are the design's: - `C:/tmp/profgen/_fz_v2_backup.md:265`

### 5. Revision history and state - `C:/tmp/profgen/_fz_v2_backup.md:273`

Round stopped. Next steps are the ones the owner set: this record is item 3 (hashes frozen);
item 4 is the fourth review confirming the fixes against these hashes; item 5 is that result
going to the owner, who then decides whether the block runs. **The block is not started before
that.** - `C:/tmp/profgen/_fz_v2_backup.md:280`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Pre-run freeze record — noise-control block (revision 2) | 1 | 13 |
| 1. Frozen artifacts | 20 | 29 |
| 2. What was verified offline | 55 | 2 |
| 2.1 The plan is the exact rotation the design specifies | 60 | 17 |
| 2.2 The design's numeric tables come from this generator | 82 | 10 |
| 2.3 The tools, on synthetic but plan-exact blocks | 100 | 4 |
| 2.4 The manifest branch | 161 | 6 |
| 2.5 The round2 unit-cost copies | 180 | 6 |
| 2.6 Every check the fixes added fails without its fix | 189 | 24 |
| 3. Limits of this verification | 218 | 29 |
| 4. Reproduction | 251 | 4 |
| 5. Revision history and state | 273 | 4 |

per-file cap: 577 quoted decision lines

