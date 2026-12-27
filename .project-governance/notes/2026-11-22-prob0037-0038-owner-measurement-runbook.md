# PROB-0037 / PROB-0038 owner-measurement runbook (prepared 2026-11-22)

Purpose: give the owner a criteria-compliant, reproducible measurement package for the two open
scheduler problems. This note prepares execution; it does **not** claim a result, does **not** change
scheduler logic, and does **not** close either problem.

## Status / gates

- `PROB-0037` and `PROB-0038` remain **open**. No scheduler code change ships before their declared
  criteria are met (`.project-governance/problems.json`).
- Owner-run, real-serve-path, criteria-compliant evidence is required. Agent runs are non-citable
  for closure.
- Current workspace is dirty and contains untracked measurement tooling (`framework/tools/*.ps1`,
  `framework/tests/examples/sched_serve.rs`). Verify the tree being measured is the intended tree;
  record `git rev-parse HEAD` and `git status --short`.

## Environment preflight

Run from repo root on the measurement host. Record OS/CPU/Rust/tool versions.

```powershell
$ErrorActionPreference = 'Stop'
git rev-parse HEAD
git status --short
rustc -Vv
cargo -V
python -V
# Windows script execution policy can block bare -File; scope bypass to one process:
# powershell -NoProfile -ExecutionPolicy Bypass -File ...
```

Use a dedicated output directory outside tracked source, e.g.
`framework/target/prob0037-0038/<date>-<host>/` or a temp dir the owner chooses. Keep raw logs.

## PROB-0037 — bounded admission walk cost/benefit (real serve path)

**Declared criteria (summary, see problems.json for full text):** CONFIRM if owner-run A/B on real
serve path shows latency reduction (p95/p99 under same bounded queue) exceeds noise floor and
pump-cost difference is measurable and smaller; REFUTE if gain does not reproduce off-simulator, or
pump cost is unmeasurable or larger than gain. Null in a shape that cannot exhibit cost is not a
REFUTE.

**Tool:** `framework/tools/admission_ab.ps1` (builds two trees/binaries differing only in
`ADMISSION_SCAN_WINDOW`, verifies hash/JSON identity, runs rotated arms, enforces regime/shape guards).

**Shape notes from tool/problem history:**
- Use the heavy class in URL (`/tail?slow=1`) via `-HeavyMs`/`-HeavyEvery`; cost must belong to the
  request, not wall-clock phase. `-HeavyMs 0` is control/null.
- The tool refuses shapes whose modelled occupancy exceeds its bar and refuses reps that miss regime
  gates. Do not bypass guards.
- A prior agent pilot (non-citable) at the heavy shape was suggestive but not CONFIRM/REFUTE because
  pump-cost difference was not separated from floor. Owner floor + A/B at this shape is still needed.

**Suggested command sequence (owner chooses final params; record actual params):**

```powershell
# 1) Self/floor: same binary both arms, >=2 reps. Establishes harness noise floor.
powershell -NoProfile -ExecutionPolicy Bypass -File framework/tools/admission_ab.ps1 `
  -Self -Reps 5 -Rate 1200 -Duration 10 -Connections 128 -Slots 8 `
  -StallMs 40 -StallPeriodMs 500 -HeavyMs 30 -HeavyEvery 20 `
  -OutDir framework/target/prob0037-0038/self-floor

# 2) A/B: window 32 vs unbounded, same shape. Only after floor is understood.
powershell -NoProfile -ExecutionPolicy Bypass -File framework/tools/admission_ab.ps1 `
  -Reps 5 -Rate 1200 -Duration 10 -Connections 128 -Slots 8 `
  -StallMs 40 -StallPeriodMs 500 -HeavyMs 30 -HeavyEvery 20 `
  -OutDir framework/target/prob0037-0038/ab-heavy

# 3) Optional control: HeavyMs 0 should be null; a delta there means something else moves.
powershell -NoProfile -ExecutionPolicy Bypass -File framework/tools/admission_ab.ps1 `
  -Self -Reps 3 -Rate 1200 -Duration 10 -Connections 128 -Slots 8 `
  -StallMs 40 -StallPeriodMs 500 -HeavyMs 0 -HeavyEvery 20 `
  -OutDir framework/target/prob0037-0038/control-no-heavy
```

**Evidence to capture per run:**
- Full command line, params, git HEAD/status, host details.
- Tool stdout/stderr saved to file (`Tee-Object` / redirect).
- Generated out dir contents: binaries hashes/identity evidence, per-rep load/banner/stats, CSV/summary
  produced by the tool.
- Pass/fail of guards: shape accepted/refused, regime gate, delivery gate, heavy-count gate, hash/JSON
  identity checks.
- Readout table: p50/p95/p99, achieved rate, cpu/req, peak RSS, admitted/completed/skipped_unfit,
  scan_window_halts, peak_queue, heavy-served counts. Compare against self-floor spread, not a single
  pair.

**Decision rule:** do not interpret as CONFIRM/REFUTE here. Owner reviews whether latency reduction
exceeds floor and pump-cost difference is measurable and smaller (or not). Record raw artifacts.

## PROB-0038 — deep admission queue puts serve path below offer, cause unattributed

**Declared criteria (summary):** separate client from server (second host or server measured alone)
and re-run same shape; if shortfall survives with client off-box, A/B a variant where a woken waiter
re-reads its job state without pumping (releasing side already pumps once under lock) against current
path under same load. No scheduler change ships until measurement names cause. No throughput figure
from pilot published.

**Current attribution (2026-11-09 update in problems.json):** shortfall attributed to shape at/above
box capacity (candidate c), not client/server contention for the measured -Self reps; candidate (a)
appears as amplifier on full queue. The item stays open because a capacity-saturated shape cannot
separate (a)'s cost from a saturated queue, and the declared under-capacity no-re-pump waiter A/B is
still the naming test.

**What can be done now (no scheduler change):**
1. **Under-capacity baseline:** pick a shape the occupancy model accepts (below bar), run with client
   off-box or server-isolated measurement, confirm delivery/no shortfall and capture queue/pump
   counters. This establishes whether the shape is under capacity on the target box.
2. **Server-isolated measurement:** if only one box, document limitation; prefer second host for
   generator. Record topology.
3. **Do not implement the no-re-pump waiter variant yet** as a shipping change. If/when owner approves
   an experiment, implement it only in an isolated measurement branch/worktree, behind an explicit
   A/B, and keep it out of mainline until the measurement names the cause and owner rules.

**Evidence to capture:** same as PROB-0037 plus client/server placement, CPU saturation, queue depth,
admitted/completed, skipped_unfit/admitted ratio, scan_window_halts, and whether shape is under/over
modelled occupancy. For any rejected/not-delivered rep, treat as regime/shape failure, not throughput.

## Governance recording after owner run

- Store raw artifacts under a location the owner chooses; do not paste huge logs into notes.
- Add a dated note in `.project-governance/notes/` summarizing: exact commands, git rev, host,
  pass/fail gates, raw artifact paths, and owner ruling. No performance claim without owner-measured
  reproducible evidence.
- Update `problems.json` only through normal governance flow with evidence; do not close on
  suggestive/non-citable runs.
- If a gate fails, record it as failed.

## Blockers / non-actions

- `PROB-0012` remains open (Linux execution/verification not done here).
- `target/gates/tests.log` is stale and `bash` is unavailable in this Windows shell; do not fabricate
  gate freshness.
- No scheduler behavior change, no performance claim, no commit/push/merge.