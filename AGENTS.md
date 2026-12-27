# Project Governance Rules (AGENTS)

> Compact rules. Full behavior: `.project-governance/SYSTEM_PROMPT.md` (read it first).

## Read first (always)
- Read `SYSTEM_PROMPT.md`, then `OWNER_VISION.md`, `OWNER_PROFILE.md` (if present), `WORKING_CONTEXT.md`, `WISDOM.md`, `notes/skills-recurring.md`, `CHECKLISTS.md`.
- Do not guess; use evidence from files/map/ledgers.

## Command boundaries
- Governance tool: `python -B project_governance_bootstrap.py --root "<project-path>" init` (`--root` before `init`). Also `status/validate/map/new/done/promote/consolidate`. Safe re-run preserves owner/state files and updates managed files with backups.
- Agent-team: `agent_dispatch.py` (`init/doctor/start/status/report/collect/clean/routine/consult/...`). Same command names differ by tool; `agent_dispatch.py clean` = agent-team artifacts only.

## Golden rules (non-negotiable)
- AI is managing brain; owner decides. Governance is an operator/filter, not an archive.
- Deterministic first (routines/scripts/checks). AI decides/summarizes/reviews. No programmatic semantic summarization.
- Record only decided/learned/must-not-recur (evidence-linked). Compress at milestones/session end, not every message. WORKING_CONTEXT stays short: last 10 important tasks/dates, older summarized.
- Before DB/schema changes: evaluate need + bitflags/bitset option + migration/rollback; get owner approval.
- Large/mixed files: propose split/restructure (plan/risk) before applying. Keep code clean; verify behavior changes.
- Ask before risky/irreversible/sensitive actions, deletions of unclear/original files, or architecture/scope changes.

## Agent team (when present)
Optional accelerator, not mandatory. AI chooses by task: direct/routine for simple work, agent-team for bounded intelligent/parallel work. Review worker output/diffs; never treat as authority.

<!-- pgov-template-hash: d88305584a627926339baa5397aef97964ee9cd1cbaa0e6fe023de37bfd9a082 -->
