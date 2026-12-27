# Pre-run freeze record — noise-control block (revision 3)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md`
- role: external-profgen / kind: markdown / status: external
- size: 21.2 KiB, 330 line(s), sha256 `8f184d5200f9`
- modified: 2026-11-15

## Gist (first paragraph, verbatim)

- Date: 2026-11-15. Author: the agent that wrote the tools. Status of the experiment: **not run.** No row of the 216-row block has been executed. No `C:/tmp/profgen/pair_noise/` directory exists. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:3`

## Headings

- # Pre-run freeze record — noise-control block (revision 3)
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

- [decision] **Why this is revision 2.** Revision 1 (`beead9a2…` runner, `4fb581e9…` report, `bd7760e0…` manifest) was written before the fourth review. That review returned SHOULD-FIX with five required fixes against revision 1; they are applied in revision 2, together with two hardening changes and one defect I found while verifying. Revision 1 was never used to run a row, and its hashes are superseded everywhere. What changed, and the evidence that each change is real, is in `review_2026-11-15_tools_prerun.md`. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:13`
- [decision] **Why this is revision 3.** A read-only confirmation pass checked revision 2 against its own claims. It reproduced every one of the five fixes and found no defect that would waste the run or corrupt retained rows, but it found two overstatements in this record and one field name that did not match the design. Revision 3 fixes those: §3.4 no longer claims the report checks the rotation, and §3 gains an explicit limit for the two per-row guards that cannot fail. The runner's halt record now writes `halt_reason`, the name design §5 uses. The only code change between revision 2 and revision 3 is that one field name inside the halt record (`run_pair_noise.py`, one line); nothing about the plan, the estimator or a gate changed, and all four verifier suites were re-run green afterwards. Revision 2 was likewise never used to run a row. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:20`
- [decision] `aether_self` is the same executable as `aether` and is recorded under its own label. Revision 1 listed the unit-cost helper as `unitcost/unitcost_run.py`; that path does not exist. The file the runner freezes as `unitcost_helper` is `C:\tmp\profgen\unitcost_run.py`, named in the row above. Revision 1 also placed it among the last round's evidence, which was wrong: it is inside the frozen set, and the round2 copy is what must not edit it. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:49`
- [decision] Context, not a frozen field: repository HEAD at the time of this record is `9ba90f78db760374e64cc9c94a9863f725debe4a`, and `git diff -- framework` hashes to `f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3` (306080 bytes; the working tree already carries uncommitted changes). The runner records those two values at row 1 and the report refuses if either moves before the 216th valid row. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:59`
- [verdict] Section 2 means / null means / sd(null) / s used / projected bar36 / mean-over-bar36 / old edge reproduce for all 8 cells. Worst absolute difference is 4.94e-4, which is 0.823 of the script's tolerance (0.0006 x max(1, |value|)); every column agrees at the three decimals the design prints. The script now sets exit 1 on any column outside that tolerance. The injected copy under `_verify/mut_s2.py`, with one ideal value shifted, exits 1; the script has no built-in self-test. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:98`
- [number] **The smoke-run unit price is not evidence.** That execution measured 9.996-12.016 us/switch with host CPU at 61.5/67.8%, versus 2.032-3.674 us at 19.1/23.4% for the retained seven. It is load-inflated, it is excluded from every bound, and the block's own pre/post measurement in design section 9 is what will price the mechanism. If those prices come in near 12 us, G5's bounds scale by roughly 3.3x; that is an honest possible outcome, not a defect. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:285`

## Decision coverage (verbatim)

### Pre-run freeze record — noise-control block (revision 3) - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:1`

Date: 2026-11-15. Author: the agent that wrote the tools. Status of the experiment: **not run.**
No row of the 216-row block has been executed. No `C:/tmp/profgen/pair_noise/` directory exists. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:3`

This record freezes the artifacts and reports what was verified offline, so that the fourth,
independent review can be completed against a fixed object. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:6`

It is not a review, not a verdict and not a performance result. The authority on what was frozen
is `pair_noise/identity.json`, written by the runner immediately before row 1 and re-derived by
`report_noise.py` at report time; the table below is the same content read one step earlier. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:9`

**Why this is revision 2.** Revision 1 (`beead9a2…` runner, `4fb581e9…` report, `bd7760e0…`
manifest) was written before the fourth review. That review returned SHOULD-FIX with five required
fixes against revision 1; they are applied in revision 2, together with two hardening changes and
one defect I found while verifying. Revision 1 was never used to run a row, and its hashes are
superseded everywhere. What changed, and the evidence that each change is real, is in
`review_2026-11-15_tools_prerun.md`. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:13`

**Why this is revision 3.** A read-only confirmation pass checked revision 2 against its own
claims. It reproduced every one of the five fixes and found no defect that would waste the run or
corrupt retained rows, but it found two overstatements in this record and one field name that did
not match the design. Revision 3 fixes those: §3.4 no longer claims the report checks the rotation,
and §3 gains an explicit limit for the two per-row guards that cannot fail. The runner's halt
record now writes `halt_reason`, the name design §5 uses. The only code change between revision 2
and revision 3 is that one field name inside the halt record (`run_pair_noise.py`, one line);
nothing about the plan, the estimator or a gate changed, and all four verifier suites were re-run
green afterwards. Revision 2 was likewise never used to run a row. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:20`

### 1. Frozen artifacts - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:30`

| path | bytes | sha256 | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:32`

|---|---|---| - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:33`

| `C:\tmp\profgen\run_pair_noise.py` | 27854 | `d252def7c64a971a104a617facf8f0c5005d3cef4c960304a953fa24c1bd0096` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:34`

| `C:\tmp\profgen\report_noise.py` | 31803 | `1cff21f4f47b131d551b6773e27eb5994fe92929f6ad76ec844f0e6789e52eba` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:35`

| `C:\tmp\profgen\gen_manifest.py` | 18769 | `289346fcd13bfd7d156dad9fd6fc943606ec9f818e87852a128ec8e49e511dc4` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:36`

| `C:\tmp\profgen\design_noise_control.md` | 23092 | `249c2c5fcfe505b5986941f21d9f93da9e6a7bdc041d4c290c36297fb64e64d6` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:37`

| `C:\tmp\profgen\unitcost\PROVENANCE.md` | 11737 | `0c02a58b305872f8c7ba568b64cd70562f9168e4415e7e739601b61abd21b2d8` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:38`

| `C:\tmp\profgen\unitcost_run.py` | 4919 | `9e06270c61a10d5063355b9667c00fdf03293e555d072efa899672d2f785b2b1` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:39`

| `C:\tmp\profgen\unitcost\round2\switch_repeat.py` | 2551 | `e404a3d52b03c34a67e08b552776216490e67b02f4e504cdc5e942af1d74608c` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:40`

| `C:\tmp\profgen\unitcost\round2\unitcost_run.py` | 5416 | `dae6f527a87c9502c8934fbbe3dca8c72ef6e989ac79169335c096616b5ef47f` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:41`

| `C:\tmp\profgen\unitcost\ctxcheck.exe` | 238080 | `50450158c717a0f6955c2e29c6260fd67d6d85e524e37bc926a968214b09b0be` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:42`

| `C:\tmp\profgen\unitcost\unitcost.exe` | 269312 | `33b12d92607c88a746f082381b99ce38f7a21138e3675ebc7b013aa042d3f428` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:43`

| `framework\target\release\examples\openloop_loadgen.exe` | 579072 | `0e710d34cbc1b404778b3cb373dd4744abdd0935e1b7cd19a25381af02457ea8` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:44`

| `framework\benchmarks\comparators\target\release\aether_arm.exe` | 3329024 | `12a5ce4ce8dfb56d0fb1b0108fd1d6a16cc6de8195731d64491ddbda4c171af3` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:45`

| `framework\benchmarks\comparators\target\release\actix_arm.exe` | 3276800 | `55594a0037bb38ed7d5fee8d603c538e2b2102d602f29eae44b313db52e455ed` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:46`

| `C:\tmp\profgen\expect.txt` | 20 | `b808daea0f225957b3cddad9d5e33cb8dd4da1dbfc1d764e291f8d2e9fa4f857` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:47`

`aether_self` is the same executable as `aether` and is recorded under its own label. Revision 1
listed the unit-cost helper as `unitcost/unitcost_run.py`; that path does not exist. The file the
runner freezes as `unitcost_helper` is `C:\tmp\profgen\unitcost_run.py`, named in the row above.
Revision 1 also placed it among the last round's evidence, which was wrong: it is inside the
frozen set, and the round2 copy is what must not edit it. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:49`

These last-round evidence files are **not read by this block** and are left untouched:
`design_pair_round.md` (`757296d6…`), `unitcost/switch_repeat.py` (`eb05bd9f…`),
`unitcost/unitcost.json` (`ec5c26b3…`), `unitcost/switch_repeat.json` (`1a066685…`). - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:55`

Context, not a frozen field: repository HEAD at the time of this record is
`9ba90f78db760374e64cc9c94a9863f725debe4a`, and `git diff -- framework` hashes to
`f94e1be1b8982ef3aa169bc94b799352c6197090470a0651ee579e754ee056f3` (306080 bytes; the working
tree already carries uncommitted changes). The runner records those two values at row 1 and the
report refuses if either moves before the 216th valid row. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:59`

### 2. What was verified offline - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:65`

All of the following ran on the frozen files above, without starting a server and without writing
outside `C:\tmp\profgen\_verify\`. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:67`

### 2.1 The plan is the exact rotation the design specifies - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:70`

`validate_plan(build_plan())` returns no problems. The check now has two layers: it compares the
plan to the canonical `build_plan()` row by row, and it re-derives the section-4 counts. A plan
that is a permutation of a legal rep — same labels, same connection blocks, same rotation table —
is still refused, which the count layer alone cannot do. `balance()` reproduces design section 4: - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:72`

- 216 rows, 36 reps, 2 shapes, 3 labels. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:77`

- Per shape, every label sits at positions 0/1/2 exactly 12/12/12; over both shapes 24/24/24. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:78`

- Within each shape block the predecessor split is 12/12 and 0 for itself — no label ever follows
  itself inside a block. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:79`

- `first_in_rep` = 12 per label; c8 first-in-shape / second-in-shape = 18/18 per label. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:81`

- Shape order F = 18 reps, R = 18 reps; each of the 6 orders crossed with each shape order occurs
  exactly 3 times (12 cells, 3 each). - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:82`

- Cross-rep boundaries over 35: aether 2/3/6, actix 3/3/6, aether_self 6/6/0 (11 + 12 + 12). - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:84`

Five single-field mutations are each refused. One of them — a flipped `conns` value — was already
refused by the count layer in revision 1. The other four were not: two labels swapped inside a c8
block, a c8 block rotated, a rep's `shape_order` flipped, and a whole rep block reordered so its
c64 rows come first all passed the revision-1 counts. They are refused only by the canonical
comparison added in revision 2. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:86`

### 2.2 The design's numeric tables come from this generator - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:92`

- Section 2 means / null means / sd(null) / s used / projected bar36 / mean-over-bar36 / old edge
  reproduce for all 8 cells. Worst absolute difference is 4.94e-4, which is 0.823 of the script's
  tolerance (0.0006 x max(1, |value|)); every column agrees at the three decimals the design
  prints. The script now sets exit 1 on any column outside that tolerance. The injected copy under
  `_verify/mut_s2.py`, with one ideal value shifted, exits 1; the script has no built-in self-test. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:98`

- `t(0.996875, 35) = 2.909696873389284`, the constant the design's projection and the block's
  estimator both use. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:103`

- Section 7 columns reproduce for all 8 cells: c8 p50 0.7506 / 1.471 / 0.1633, c8 cpu 0.7488 /
  1.629 / 0.1255, c64 p50 0.6761 / -1.893 / 0.0793, c64 cpu 0.8363 / -2.185 / 0.0464, c8 switch
  0.0549 / 0.103 / 0.9194, c8 fault 0.2471 / 0.464 / 0.6497, c64 switch 0.0446 / 0.084 / 0.9344,
  c64 fault 0.0163 / 0.031 / 0.9760. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:105`

This matters because the design's stated expected behaviour of the null gate on this host is
therefore not an estimate from memory; it is what the frozen estimator prints on the retained rows. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:110`

### 2.3 The tools, on synthetic but plan-exact blocks - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:113`

The halt case substitutes `run_row` with a stub that always fails, so the state machine is
exercised without a server: every attempt lands in `state` before validity is tested, and
`halt.json` names attempts `1` and `2` for the rep that exhausted its retry. Revision 1 recorded
an attempt only when it was valid, so a halted block held no record of what it tried. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:173`

### 2.4 The manifest branch - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:178`

- no argument → `default_section()`, the historic behaviour (not exercised by the fixture); - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:194`

- `--round noise` and `--round=noise` → the noise section, stdout only (2 checks); - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:195`

- `--rounds noise`, bare `--round`, `--round noise extra`, `--round bogus` → a message on stderr
  and exit 2, before any write (4 checks). - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:196`

The `pair` branch is not re-run by the fixture; it is last round's path and this work does not
change it. A typo therefore cannot truncate `MANIFEST.txt` by falling through to the default
section. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:199`

### 2.5 The round2 unit-cost copies - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:203`

`unitcost/round2/switch_repeat.py` and `unitcost/round2/unitcost_run.py` differ from last round's
drivers only in the docstring, the required `--out` argument and the print path, plus one
`sys.path` insert in `switch_repeat.py` that reuses the unedited `unitcost_run.drive_ctx`. The
`unitcost_run.py` copy is self-contained and carries no such insert. Revision 1 said both had the
insert; that was imprecise. Both refuse to run without `--out` (exit 2). A smoke execution wrote
only the file named by `--out`, inside `_verify/`. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:205`

### 2.6 Every check the fixes added fails without its fix - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:212`

`_verify_sensitivity.py` reconstructs the pre-fix runner by reversing the five fixes — and the
revision-3 field rename — in memory, and loads a copy of the report with one guard deleted per
case. 14 of 14 cells match a recorded outcome: 12 flip between the pre-fix (or guard-deleted)
behaviour and the current one, and 2 are regression pins that must stay green in both. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:214`

| check | pre-fix / guard deleted | current code | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:219`

|---|---|---| - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:220`

| `validate_plan` on reordered blocks | accepted | rejected | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:221`

| `validate_plan` on two labels swapped | accepted | rejected | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:222`

| `validate_plan` on a c8 rotation | accepted | rejected | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:223`

| `validate_plan` on a changed `shape_order` | accepted | rejected | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:224`

| `validate_plan` on a flipped `conns` field | rejected | rejected | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:225`

| halt records both attempts | `attempts={}, rows=12` | `attempts=['1', '2']` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:226`

| `halt.json` carries the design field `halt_reason` | `fields=['attempts', 'reason', 'rep', 'utc']` | `fields=['attempts', 'halt_reason', 'rep', 'utc']` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:227`

| truncated rows line (runner `load_state`) | `JSONDecodeError` | clean refusal | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:228`

| complete resume repairs `identity_after` | `wrote=False, valid_rows=None` | `wrote=True, valid_rows=216` | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:229`

| complete resume keeps a recorded `identity_after` | kept | kept | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:230`

| report: G1 row with `failed=None` | `TypeError` | reports | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:231`

| report: a moved harness is refused | reports | refused | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:232`

| report: a moved expect file is refused | reports | refused | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:233`

| report: a truncated rows line is refused | `JSONDecodeError` | refused | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:234`

The two pins are the ones that must not distinguish the versions: a flipped `conns` field was
already refused before the fix, and a recorded `identity_after` must be preserved rather than
rewritten. A cell whose value does not match its recorded pair is printed as a mismatch and fails
the run; the script also asserts that the set of cell names equals the recorded set, so a cell
that never executed cannot pass silently. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:236`

### 3. Limits of this verification - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:242`

Stated so the review is not asked to certify more than was done: - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:244`

1. **No row has been run.** The block's live path — server start, load, external counters, a
   written `rows.jsonl` — is unexercised in this freeze. The runner's state machine and the
   report's refusals were exercised on fixtures only. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:246`

2. **The halt path is untested end to end.** `halt.json` and exit 3 on a second invalid attempt
   were exercised through the state machine with a stubbed `run_row`; the first live block is the
   first real test of it. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:249`

3. **Fixtures are synthetic.** They use the real plan and the real arm hashes but invented metric
   values, so they prove the code paths, not the host. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:252`

4. **The report re-hashes what it can reach, not the plan.** At report time it re-derives the rule,
   the block size, the moved-fields record, the valid-row and rep counts, the rows file's sha and
   the generator's own sha; it re-hashes every file in section 1 — through `frozen_files` (design,
   provenance, report generator, manifest tool, unit-cost helper, the two round2 copies, the two
   unit-cost executables), the arm executables (two files under three labels), the loadgen, the
   runner's own file and the expect file — and it re-reads HEAD plus `git diff -- framework`. It
   prints `plan_sha256` and the rotation orders in the G0 block, and each row's `rot` in the G1
   table; it does not rebuild the plan and never reads `shape_order`, `shape_pos` or `pos` at all,
   so it cannot detect a rows file whose rotation coordinates disagree with the plan. It takes the
   first valid attempt per rep (it does not refuse a second valid attempt; the rows sha must match
   the runner's after-record), builds 216 rows keyed by `(rep, conns, label)`, and refuses unless
   there are exactly 216 such keys and its recomputed G1 agrees with the runner's `valid` flag on
   every row.
   The plan itself is generated by `build_plan()` and checked by `validate_plan()` before row 1 —
   but in the live path that check compares `build_plan()` with `build_plan()`, so as a runtime
   guard it can only catch a corrupted generator, not an independently wrong rotation. What makes
   the rotation right is the generator plus the tests that hand `validate_plan` a mutated plan and
   require refusal. Summary for the reviewer: **the rotation is deterministic code, tested by
   mutation; the report checks that the rows are 216, complete, consistent and unmodified, not
   that their coordinates are the plan's.** - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:254`

5. **Two per-row guards cannot fail, so they are not evidence.** A row's `exe_sha256` is compared
   to the frozen arm hash, but the runner stamps that field from the same frozen dict, so the
   comparison is tautological; and a row's `label` is only checked through that same lookup. What
   carries real weight is the block-level hash of each arm executable at row 1 and at report time.
   Separately, a failure before row 1 (`wait_ready`, the port check) aborts loudly with no
   `halt.json`. What a later `--resume` does depends on where it stopped. After some rows were
   appended, those rows count as a spent attempt, so the resume starts at attempt 2 and a second
   failure exhausts the retry. Before that rep's first appended row, the rep restarts at attempt 1 —
   except in rep 1, where no `rows.jsonl` exists yet, so `--resume` refuses
   (`run_pair_noise.py:524-526`) and a fresh run is required. Either way no verdict is issued
   without a completed block, but the aborted attempt leaves no on-disk halt record. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:274`

6. **The smoke-run unit price is not evidence.** That execution measured 9.996-12.016 us/switch
   with host CPU at 61.5/67.8%, versus 2.032-3.674 us at 19.1/23.4% for the retained seven. It is
   load-inflated, it is excluded from every bound, and the block's own pre/post measurement in
   design section 9 is what will price the mechanism. If those prices come in near 12 us, G5's
   bounds scale by roughly 3.3x; that is an honest possible outcome, not a defect. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:285`

7. **Nothing here says the block will isolate noise.** Whether the rotation, the null gate and the
   retry rule actually separate host drift from an arm difference on this host is exactly what the
   review and the run are for. A PASS on this record would mean the tools implement the approved
   design and refuse when their inputs move; it would not mean the experiment succeeds. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:290`

8. **The freeze binds only while the files are unedited.** Every file in section 1 is re-hashed at
   report time, and a moved hash makes the report refuse to issue a verdict. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:294`

### 4. Reproduction - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:297`

The four verifier scripts are themselves scratch; they are not frozen, they are not part of the
block, and they are listed only so the checks can be repeated. The frozen hashes above are the
ones the runner writes at row 1. - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:307`

If the block is approved, the run and report commands are the design's: - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:311`

### 5. Revision history and state - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:319`

| revision | runner | report | manifest | status | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:321`

|---|---|---|---|---| - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:322`

| 1 | `beead9a2…` | `4fb581e9…` | `bd7760e0…` | fourth review: SHOULD-FIX, five fixes; never run | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:323`

| 2 | `08b7433d…` | `1cff21f4…` | `289346fc…` | confirmation pass: fixes hold, no run-wasting defect; three record overstatements; never run | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:324`

| 3 | `d252def7…` | `1cff21f4…` | `289346fc…` | two delta checks: SHOULD-FIX on documentation only (claims corrected here, no code change); never run | - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:325`

Round stopped. Next steps are the ones the owner set: this record is item 3 (hashes frozen);
item 4 is the fourth review confirming the fixes against these hashes — delivered, plus a
confirmation pass on revision 2 and this revision-3 delta; item 5 is that result going to the
owner, who then decides whether the block runs. **The block is not started before that.** - `C:/tmp/profgen/FREEZE_PRERUN_2026-11-15.md:327`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Pre-run freeze record — noise-control block (revision 3) | 1 | 22 |
| 1. Frozen artifacts | 30 | 29 |
| 2. What was verified offline | 65 | 2 |
| 2.1 The plan is the exact rotation the design specifies | 70 | 17 |
| 2.2 The design's numeric tables come from this generator | 92 | 13 |
| 2.3 The tools, on synthetic but plan-exact blocks | 113 | 4 |
| 2.4 The manifest branch | 178 | 7 |
| 2.5 The round2 unit-cost copies | 203 | 6 |
| 2.6 Every check the fixes added fails without its fix | 212 | 25 |
| 3. Limits of this verification | 242 | 51 |
| 4. Reproduction | 297 | 4 |
| 5. Revision history and state | 319 | 9 |

per-file cap: 577 quoted decision lines

