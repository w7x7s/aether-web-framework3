# Census and retention, 2026-11-16: the nine-gate ladder on the uncommitted tree, and what was deleted

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-16-census-and-retention.md`
- role: governance-notes / kind: markdown / status: dated
- size: 3.4 KiB, 47 line(s), sha256 `242282ade6ec`
- modified: 2026-11-16

## Gist (first paragraph, verbatim)

- **What this page is.** The measurement campaign of 2026-11-16 produced artifacts in `C:/tmp` (snapshot, matrix, defect ledger, owner commands) plus a full gate run. This note is the step from *data* to *information*: the run's own numbers, the tree they were taken on, the artifacts that were kept and why, and the ones deleted. It adds no performance figure - a performance number enters a record only from a round the owner runs (ruling 2026-10-24). - `.project-governance/notes/2026-11-16-census-and-retention.md:3`

## Headings

- # Census and retention, 2026-11-16: the nine-gate ladder on the uncommitted tree, and what was deleted

## Key lines (verbatim)

- [decision] **What this page is.** The measurement campaign of 2026-11-16 produced artifacts in `C:/tmp` (snapshot, matrix, defect ledger, owner commands) plus a full gate run. This note is the step from *data* to *information*: the run's own numbers, the tree they were taken on, the artifacts that were kept and why, and the ones deleted. It adds no performance figure - a performance number enters a record only from a round the owner runs (ruling 2026-10-24). - `.project-governance/notes/2026-11-16-census-and-retention.md:3`
- [verdict] **Census.** Suite 990 passed / 0 failed / 1 ignored over 64 `test result:` lines; harness 69 PASS / 0 FAIL in its two committed fixture suites (52 + 17 cases); govtests 219 + 98 = 317; citations 123 in 17 live documents over 86 distinct spans, 0 findings; name pass 395 qualified / 1478 bare against the tree's own sources; evidence 36 documents, 0 findings; counts 6 documents, 0 findings. Ledger at the same moment: 1 requirement, 3 open problems (PROB-0012, PROB-0037, PROB-0038), 0 proposals. - `.project-governance/notes/2026-11-16-census-and-retention.md:19`

## Decision coverage (verbatim)

### Census and retention, 2026-11-16: the nine-gate ladder on the uncommitted tree, and what was deleted - `.project-governance/notes/2026-11-16-census-and-retention.md:1`

**What this page is.** The measurement campaign of 2026-11-16 produced artifacts in `C:/tmp`
(snapshot, matrix, defect ledger, owner commands) plus a full gate run. This note is the step from
*data* to *information*: the run's own numbers, the tree they were taken on, the artifacts that were
kept and why, and the ones deleted. It adds no performance figure - a performance number enters a
record only from a round the owner runs (ruling 2026-10-24). - `.project-governance/notes/2026-11-16-census-and-retention.md:3`

**The tree measured.** HEAD `9ba90f7` (2026-11-08) plus the uncommitted work of tracks 172-211:
`git status --porcelain` at the time of the run listed 67 entries. Snapshot
`C:/tmp/aether-audit/tree-2026-11-16.tar.gz`, sha256
`2997729e4b812e7558798e0c428550234175d24fa4162ae5a902ab38b3fe345b` (3,340,629 bytes, `target/` and
`.git/` excluded). Every claim below is about that snapshot, not about "the repository". - `.project-governance/notes/2026-11-16-census-and-retention.md:9`

**Gates (2026-11-16).** One nine-gate ladder on the delivered tree, no edit after it started: nine
green. `validate` exited 1 carrying exactly its four pinned findings (three `[RECYCLED ID]` lines and
one `[OPEN VS HISTORY]` line), which is its declared state, not a pass. - `.project-governance/notes/2026-11-16-census-and-retention.md:15`

**Census.** Suite 990 passed / 0 failed / 1 ignored over 64 `test result:` lines; harness 69 PASS /
0 FAIL in its two committed fixture suites (52 + 17 cases); govtests 219 + 98 = 317; citations 123 in
17 live documents over 86 distinct spans, 0 findings; name pass 395 qualified / 1478 bare against
the tree's own sources; evidence 36 documents, 0 findings; counts 6 documents, 0 findings. Ledger at
the same moment: 1 requirement, 3 open problems (PROB-0012, PROB-0037, PROB-0038), 0 proposals. - `.project-governance/notes/2026-11-16-census-and-retention.md:19`

**What was kept, and the reason.** `C:/tmp/aether-audit/` (snapshot, matrix, defect ledger, owner
commands, ladder log) because the campaign cites it; `C:/tmp/profgen/` because it holds the
pre-registration and frozen tools of causal #364, which the owner has not frozen or approved;
`C:/tmp/aether-diag*` (about 805 MB) because it is the L2 attribution instrument and rebuilding it
costs the cargo build again; `C:/tmp/fnscan/` (364 KB, cited by the attribution tooling);
`framework/target/compare-arms-certified-2026-11-13*` and `compare-arms-rehearsal*` because Track 211
and the header README cite them. - `.project-governance/notes/2026-11-16-census-and-retention.md:25`

**What was deleted.** `C:/tmp/aether-clean/` (5.8 MB), `C:/tmp/aether-clean-arm/` (642 MB),
`C:/tmp/armcheck/` (23 MB), the `robocopy` logs, and the `t207_*`, `t208_*`, `t209_*` scripts and
logs - all scratch of finished tracks, referenced by no committed file (checked by grep over
`.project-governance/`, `framework/tools/`, docs and benchmarks). `framework/target/compare-arms-pilot*`
(7 directories, about 2.7 MB) was deleted too: pilot rounds superseded by the certified round, not
cited anywhere. `framework/target/` is untracked, so none of this touches the tree the gates saw. - `.project-governance/notes/2026-11-16-census-and-retention.md:33`

**Derived pages.** `WISDOM.md` was rebuilt by `summarize` after this note; `consolidate` found no
pair above its 0.55 threshold among the small notes, and leaves the 1.2 MiB register and the 142 KiB
roadmap alone by design. The one agent-team job folder was condensed into its digest by `clean
--apply`. - `.project-governance/notes/2026-11-16-census-and-retention.md:40`

**What is still waiting on the owner.** A certified round on this snapshot (`-Reps 5 -SelfArm`), the
ten-label header factorial, and the ceiling ladder - commands in `C:/tmp/aether-audit/OWNER_COMMANDS.md`.
No figure from either of those exists yet, and this note does not imply one. - `.project-governance/notes/2026-11-16-census-and-retention.md:45`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Census and retention, 2026-11-16: the nine-gate ladder on the uncommitted tree, and what was deleted | 1 | 38 |

per-file cap: 577 quoted decision lines

