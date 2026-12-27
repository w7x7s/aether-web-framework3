# Project Governance Rules (AGENTS)

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `AGENTS.md`
- role: repo-root / kind: markdown / status: live
- size: 1.9 KiB, 24 line(s), sha256 `5c08cf5833c7`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- Compact rules. Full behavior: `.project-governance/SYSTEM_PROMPT.md` (read it first). - `AGENTS.md:3`

## Headings

- # Project Governance Rules (AGENTS)
- ## Read first (always)
- ## Command boundaries
- ## Golden rules (non-negotiable)
- ## Agent team (when present)

## Key lines (verbatim)

- [decision] Do not guess; use evidence from files/map/ledgers. - `AGENTS.md:7`
- [decision] Record only decided/learned/must-not-recur (evidence-linked). Compress at milestones/session end, not every message. WORKING_CONTEXT stays short: last 10 important tasks/dates, older summarized. - `AGENTS.md:16`
- [decision] Optional accelerator, not mandatory. AI chooses by task: direct/routine for simple work, agent-team for bounded intelligent/parallel work. Review worker output/diffs; never treat as authority. - `AGENTS.md:22`

## Decision coverage (verbatim)

### Project Governance Rules (AGENTS) - `AGENTS.md:1`

> Compact rules. Full behavior: `.project-governance/SYSTEM_PROMPT.md` (read it first). - `AGENTS.md:3`

### Read first (always) - `AGENTS.md:5`

- Read `SYSTEM_PROMPT.md`, then `OWNER_VISION.md`, `OWNER_PROFILE.md` (if present), `WORKING_CONTEXT.md`, `WISDOM.md`, `notes/skills-recurring.md`, `CHECKLISTS.md`. - `AGENTS.md:6`

- Do not guess; use evidence from files/map/ledgers. - `AGENTS.md:7`

### Command boundaries - `AGENTS.md:9`

- Governance tool: `python -B project_governance_bootstrap.py --root "<project-path>" init` (`--root` before `init`). Also `status/validate/map/new/done/promote/consolidate`. Safe re-run preserves owner/state files and updates managed files with backups. - `AGENTS.md:10`

- Agent-team: `agent_dispatch.py` (`init/doctor/start/status/report/collect/clean/routine/consult/...`). Same command names differ by tool; `agent_dispatch.py clean` = agent-team artifacts only. - `AGENTS.md:11`

### Golden rules (non-negotiable) - `AGENTS.md:13`

- AI is managing brain; owner decides. Governance is an operator/filter, not an archive. - `AGENTS.md:14`

- Deterministic first (routines/scripts/checks). AI decides/summarizes/reviews. No programmatic semantic summarization. - `AGENTS.md:15`

- Record only decided/learned/must-not-recur (evidence-linked). Compress at milestones/session end, not every message. WORKING_CONTEXT stays short: last 10 important tasks/dates, older summarized. - `AGENTS.md:16`

- Before DB/schema changes: evaluate need + bitflags/bitset option + migration/rollback; get owner approval. - `AGENTS.md:17`

- Large/mixed files: propose split/restructure (plan/risk) before applying. Keep code clean; verify behavior changes. - `AGENTS.md:18`

- Ask before risky/irreversible/sensitive actions, deletions of unclear/original files, or architecture/scope changes. - `AGENTS.md:19`

### Agent team (when present) - `AGENTS.md:21`

Optional accelerator, not mandatory. AI chooses by task: direct/routine for simple work, agent-team for bounded intelligent/parallel work. Review worker output/diffs; never treat as authority. - `AGENTS.md:22`

<!-- pgov-template-hash: d88305584a627926339baa5397aef97964ee9cd1cbaa0e6fe023de37bfd9a082 --> - `AGENTS.md:24`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Project Governance Rules (AGENTS) | 1 | 1 |
| Read first (always) | 5 | 2 |
| Command boundaries | 9 | 2 |
| Golden rules (non-negotiable) | 13 | 6 |
| Agent team (when present) | 21 | 2 |

per-file cap: 577 quoted decision lines

