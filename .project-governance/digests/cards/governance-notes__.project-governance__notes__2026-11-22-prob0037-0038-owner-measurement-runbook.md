# PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md`
- role: governance-notes / kind: markdown / status: live
- size: 7.2 KiB, 133 line(s), sha256 `f0928c9975df`
- modified: 2026-11-24

## Gist (first paragraph, verbatim)

- Purpose: give the owner a criteria-compliant, reproducible measurement package for the two open scheduler problems. This note prepares execution; it does **not** claim a result, does **not** change scheduler logic, and does **not** close either problem. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:3`

## Headings

- # PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22)
- ## Status / gates
- ## Environment preflight
- ## PROB-0037 — bounded admission walk cost/benefit (real serve path)
- ## PROB-0038 — deep admission queue puts serve path below offer, cause unattributed
- ## Governance recording after owner run
- ## Blockers / non-actions

## Key lines (verbatim)

- [decision] Use the heavy class in URL (`/tail?slow=1`) via `-HeavyMs`/`-HeavyEvery`; cost must belong to the request, not wall-clock phase. `-HeavyMs 0` is control/null. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:47`
- [decision] The tool refuses shapes whose modelled occupancy exceeds its bar and refuses reps that miss regime gates. Do not bypass guards. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:49`
- [decision] Pass/fail of guards: shape accepted/refused, regime gate, delivery gate, heavy-count gate, hash/JSON identity checks. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:81`
- [decision] **Decision rule:** do not interpret as CONFIRM/REFUTE here. Owner reviews whether latency reduction exceeds floor and pump-cost difference is measurable and smaller (or not). Record raw artifacts. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:87`

## Decision coverage (verbatim)

### PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22) - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:1`

Purpose: give the owner a criteria-compliant, reproducible measurement package for the two open
scheduler problems. This note prepares execution; it does **not** claim a result, does **not** change
scheduler logic, and does **not** close either problem. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:3`

### Status / gates - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:7`

- `PROB-0037` and `PROB-0038` remain **open**. No scheduler code change ships before their declared
  criteria are met (`.project-governance/problems.json`). - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:9`

- Owner-run, real-serve-path, criteria-compliant evidence is required. Agent runs are non-citable
  for closure. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:11`

- Current workspace is dirty and contains untracked measurement tooling (`framework/tools/*.ps1`,
  `framework/tests/examples/sched_serve.rs`). Verify the tree being measured is the intended tree;
  record `git rev-parse HEAD` and `git status --short`. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:13`

### Environment preflight - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:17`

Run from repo root on the measurement host. Record OS/CPU/Rust/tool versions. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:19`

Use a dedicated output directory outside tracked source, e.g.
`framework/target/prob0037-0038/<date>-<host>/` or a temp dir the owner chooses. Keep raw logs. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:32`

### PROB-0037 — bounded admission walk cost/benefit (real serve path) - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:35`

**Declared criteria (summary, see problems.json for full text):** CONFIRM if owner-run A/B on real
serve path shows latency reduction (p95/p99 under same bounded queue) exceeds noise floor and
pump-cost difference is measurable and smaller; REFUTE if gain does not reproduce off-simulator, or
pump cost is unmeasurable or larger than gain. Null in a shape that cannot exhibit cost is not a
REFUTE. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:37`

**Tool:** `framework/tools/admission_ab.ps1` (builds two trees/binaries differing only in
`ADMISSION_SCAN_WINDOW`, verifies hash/JSON identity, runs rotated arms, enforces regime/shape guards). - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:43`

**Shape notes from tool/problem history:** - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:46`

- Use the heavy class in URL (`/tail?slow=1`) via `-HeavyMs`/`-HeavyEvery`; cost must belong to the
  request, not wall-clock phase. `-HeavyMs 0` is control/null. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:47`

- The tool refuses shapes whose modelled occupancy exceeds its bar and refuses reps that miss regime
  gates. Do not bypass guards. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:49`

- A prior agent pilot (non-citable) at the heavy shape was suggestive but not CONFIRM/REFUTE because
  pump-cost difference was not separated from floor. Owner floor + A/B at this shape is still needed. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:51`

**Suggested command sequence (owner chooses final params; record actual params):** - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:54`

**Evidence to capture per run:** - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:76`

- Full command line, params, git HEAD/status, host details. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:77`

- Tool stdout/stderr saved to file (`Tee-Object` / redirect). - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:78`

- Generated out dir contents: binaries hashes/identity evidence, per-rep load/banner/stats, CSV/summary
  produced by the tool. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:79`

- Pass/fail of guards: shape accepted/refused, regime gate, delivery gate, heavy-count gate, hash/JSON
  identity checks. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:81`

- Readout table: p50/p95/p99, achieved rate, cpu/req, peak RSS, admitted/completed/skipped_unfit,
  scan_window_halts, peak_queue, heavy-served counts. Compare against self-floor spread, not a single
  pair. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:83`

**Decision rule:** do not interpret as CONFIRM/REFUTE here. Owner reviews whether latency reduction
exceeds floor and pump-cost difference is measurable and smaller (or not). Record raw artifacts. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:87`

### PROB-0038 — deep admission queue puts serve path below offer, cause unattributed - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:90`

1. **Under-capacity baseline:** pick a shape the occupancy model accepts (below bar), run with client
   off-box or server-isolated measurement, confirm delivery/no shortfall and capture queue/pump
   counters. This establishes whether the shape is under capacity on the target box. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:105`

2. **Server-isolated measurement:** if only one box, document limitation; prefer second host for
   generator. Record topology. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:108`

3. **Do not implement the no-re-pump waiter variant yet** as a shipping change. If/when owner approves
   an experiment, implement it only in an isolated measurement branch/worktree, behind an explicit
   A/B, and keep it out of mainline until the measurement names the cause and owner rules. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:110`

**Evidence to capture:** same as PROB-0037 plus client/server placement, CPU saturation, queue depth,
admitted/completed, skipped_unfit/admitted ratio, scan_window_halts, and whether shape is under/over
modelled occupancy. For any rejected/not-delivered rep, treat as regime/shape failure, not throughput. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:114`

### Governance recording after owner run - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:118`

- Store raw artifacts under a location the owner chooses; do not paste huge logs into notes. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:120`

- Add a dated note in `.project-governance/notes/` summarizing: exact commands, git rev, host,
  pass/fail gates, raw artifact paths, and owner ruling. No performance claim without owner-measured
  reproducible evidence. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:121`

- Update `problems.json` only through normal governance flow with evidence; do not close on
  suggestive/non-citable runs. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:124`

- If a gate fails, record it as failed. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:126`

### Blockers / non-actions - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:128`

- `PROB-0012` remains open (Linux execution/verification not done here). - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:130`

- `target/gates/tests.log` is stale and `bash` is unavailable in this Windows shell; do not fabricate
  gate freshness. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:131`

- No scheduler behavior change, no performance claim, no commit/push/merge. - `.project-governance/notes/2026-11-22-prob0037-0038-owner-measurement-runbook.md:133`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22) | 1 | 3 |
| Status / gates | 7 | 7 |
| Environment preflight | 17 | 3 |
| PROB-0037 — bounded admission walk cost/benefit (real serve path) | 35 | 27 |
| PROB-0038 — deep admission queue puts serve path below offer, cause unattributed | 90 | 11 |
| Governance recording after owner run | 118 | 7 |
| Blockers / non-actions | 128 | 4 |

per-file cap: 577 quoted decision lines

