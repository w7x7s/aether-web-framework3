# Agent team

<!-- derived card; the source is authoritative. Rebuild: python -B .project-governance/tools/digest_corpus.py build -->

- source: `.project-governance/agent-team/README.md`
- role: agent-team / kind: markdown / status: live
- size: 11.6 KiB, 195 line(s), sha256 `7665c35ecd17`
- modified: 2026-12-18

## Gist (first paragraph, verbatim)

- One lead agent hands bounded jobs to background workers while it keeps working. - `.project-governance/agent-team/README.md:3`

## Headings

- # Agent team
- ## The loop
- ## Working as the lead
- ## Keeping the record small
- ## Consultation (only for a hard question)
- ## All commands
- ## Engines
- ### A retired model
- ### Your own CLI
- ## What the tool does not enforce
- ## Routines

## Key lines (verbatim)

- [decision] Do not start a second copy of the project's heaviest suite while its gate ladder runs. - `.project-governance/agent-team/README.md:45`
- [decision] Never commit, push, publish, delete data or change credentials without the owner's explicit approval. - `.project-governance/agent-team/README.md:51`
- [decision] The lead records the decision; nothing is decided automatically. `decide` refuses while an advisory worker is still running and refuses a second decision. `--start` turns the decision into one more background job whose prompt carries the question, the decision, the reasons and the synthesis. `close` sweeps the advisory jobs and their worktrees - refusing to discard a worktree that holds changes it was not told about - and keeps `consults/<consult>/{question.md,opinions/,synthesis.md, decision.md}` as the record. While a consultation is open, `clean` keeps its participants even when they finished. - `.project-governance/agent-team/README.md:93`
- [decision] `consult prune` condenses every closed consultation beyond the newest `--keep` (default 10) into one line each in `consults/DIGEST.md` - id, closed date, question and decision - and removes those folders. An open consultation is never pruned, and the digest is append-only, so a decision stays readable after the opinions are gone; without `--apply` it only lists the lines it would keep. - `.project-governance/agent-team/README.md:101`

## Decision coverage (verbatim)

### Agent team - `.project-governance/agent-team/README.md:1`

One lead agent hands bounded jobs to background workers while it keeps working. - `.project-governance/agent-team/README.md:3`

- `agent_dispatch.py` - the dispatcher. Standard library only, no package to install. - `.project-governance/agent-team/README.md:5`

- `agent_team_lib/` - the text and model helpers the dispatcher imports at load time. - `.project-governance/agent-team/README.md:6`

- `dispatcher.json` - engines, concurrency, and the deterministic routines this project declares. - `.project-governance/agent-team/README.md:7`

- `HANDOFF.md` - current state only, so another manager can take over without rereading history. - `.project-governance/agent-team/README.md:8`

- `jobs/` - per-job artifacts: prompt, status/result, diff context and worker logs/transcripts (keep it out of version control). This is where agent output is stored for review. - `.project-governance/agent-team/README.md:9`

- `consults/` - consultation records: question, opinions, synthesis and decision (keep it out of
  version control). - `.project-governance/agent-team/README.md:10`

- `tests/` - the dispatcher's own tests, installed so this project can verify the team it runs. - `.project-governance/agent-team/README.md:12`

### The loop - `.project-governance/agent-team/README.md:14`

`start` returns at once. It picks the first installed engine (opencode, qoder, kilo) and, in a git
repository, gives the worker its own worktree, so this tree is untouched until the lead applies the
patch `collect` prints. The worker prompt already carries the governance prompt, the optional
`--scope` label and the job rules. Each `status` row ends with the next command to run. - `.project-governance/agent-team/README.md:23`

### Working as the lead - `.project-governance/agent-team/README.md:28`

You are the lead for this session, not the team's permanent manager; another agent can take over
from `HANDOFF.md`. Before planning, read `.project-governance/SYSTEM_PROMPT.md` and the project's
`AGENTS.md`. Use the lightest path: deterministic routines for checks, direct work for small clear tasks, agent-team only when parallelism/intelligence adds value. Spend context on decisions, not repeatable work: - `.project-governance/agent-team/README.md:30`

- Begin with `doctor --probe`: start a job only on an engine that answered `WORKER OK`, and
  re-probe after a CLI update rather than trusting the previous result. - `.project-governance/agent-team/README.md:34`

- A deterministic check is a `routine` run and costs no model call. - `.project-governance/agent-team/README.md:36`

- A question that needs discovery, a design, an edit or a review becomes a worker job. - `.project-governance/agent-team/README.md:37`

- A worker's exit code means its process ended, not that its task succeeded; read its message as
  evidence, then judge the diff and run the check yourself before applying anything. - `.project-governance/agent-team/README.md:38`

- Delegate read-only discovery with a compact report. Give every editing worker its own worktree;
  `--scope` names the area but does not lock it. Start at most three jobs by default. - `.project-governance/agent-team/README.md:40`

- Run independent jobs in the background and keep managing: check `status` or `report` when
  results are due instead of waiting, then read every diff before applying it. Nothing merges
  automatically. - `.project-governance/agent-team/README.md:42`

- Do not start a second copy of the project's heaviest suite while its gate ladder runs. - `.project-governance/agent-team/README.md:45`

- Update `HANDOFF.md` after each milestone, not only when the quota looks low: goal, governing
  prompt path, decisions, completed work, changed files, verification, risks, and every running
  job's id, engine and scope. The dispatcher cannot read provider credits; check the CLI's own
  usage display when it has one. The next manager reads the governance prompt, then `HANDOFF.md`,
  then `status`, and collects finished jobs instead of repeating them. - `.project-governance/agent-team/README.md:46`

- Never commit, push, publish, delete data or change credentials without the owner's explicit
  approval. - `.project-governance/agent-team/README.md:51`

### Keeping the record small - `.project-governance/agent-team/README.md:54`

Nothing here accumulates silently. A finished job is condensed to one line before its folder is
deleted (`jobs/digest.md`); a closed consultation is condensed the same way by `consult prune`
(`consults/DIGEST.md`); each routine keeps only its newest five logs. On the governance side, the AI curates `WISDOM.md` from durable, source-backed lessons; no command
generates or replaces it. `consolidate` only identifies or merges possible duplicate notes, so
review meaning before applying it. `status` reports sizes but cannot judge whether knowledge is
current. Preserve append-only records as evidence. - `.project-governance/agent-team/README.md:56`

Verify this project's copy of the team, after any edit to the dispatcher or its library: - `.project-governance/agent-team/README.md:63`

### Consultation (only for a hard question) - `.project-governance/agent-team/README.md:69`

The team does not vote on ordinary work. Open a consultation only when a decision is hard or complex
enough that independent opinions change the answer, and the lead would otherwise guess: a design
choice with real trade-offs, a risky migration, a diagnosis that contradicts itself. A question with
one right answer, a measured result, or a task one worker can do is not one. - `.project-governance/agent-team/README.md:71`

```
consult start --question "<the question>"   # one advisory worker per role, then returns
consult show <consult>                      # every answer, as it arrives
consult synthesize <consult>                # one chair worker weighs them into one decision
consult decide <consult> --choice "<decision>" --why "<evidence>" [--dissent "..."] [--next "..."]
consult decide <consult> ... --start        # also launch the implementation as a job
consult close <consult>                     # sweep the advisory jobs, keep the record
consult prune [--keep N] [--apply]          # condense closed consultations into DIGEST.md
```

- source: `.project-governance/agent-team/README.md:76`

Roles are declared in `dispatcher.json` under `consult.roles` (default: architect, critic,
pragmatist), each with its own brief and optional engine/model; `consult.chair` names the role that
synthesizes. Advisory workers are ordinary jobs - same engine seam, worktree and concurrency limit -
and their prompt forbids edits: an opinion, not a patch. `--role` narrows a consultation, and
`consult add <consult> --role <role>` relaunches one role that failed or returned nothing. A
synthesis needs at least two opinions. - `.project-governance/agent-team/README.md:86`

The lead records the decision; nothing is decided automatically. `decide` refuses while an advisory
worker is still running and refuses a second decision. `--start` turns the decision into one more
background job whose prompt carries the question, the decision, the reasons and the synthesis.
`close` sweeps the advisory jobs and their worktrees - refusing to discard a worktree that holds
changes it was not told about - and keeps `consults/<consult>/{question.md,opinions/,synthesis.md,
decision.md}` as the record. While a consultation is open, `clean` keeps its participants even when
they finished. - `.project-governance/agent-team/README.md:93`

`consult prune` condenses every closed consultation beyond the newest `--keep` (default 10) into
one line each in `consults/DIGEST.md` - id, closed date, question and decision - and removes those
folders. An open consultation is never pruned, and the digest is append-only, so a decision stays
readable after the opinions are gone; without `--apply` it only lists the lines it would keep. - `.project-governance/agent-team/README.md:101`

### All commands - `.project-governance/agent-team/README.md:106`

```
doctor [--probe]                  list engines; --probe proves one tiny run answers
start [--engine <name>] [--no-worktree] [--scope "<label>"] --prompt "<task>"
status [<job>]                    jobs, state, and the next command
report [--json]                   every job on one page
collect <job> [--diff]            worker message and patch
clean [<job>] [--apply] [--discard] [--keep-record]
stop <job>                        end a queued or running worker
routine --list | routine <name>   deterministic checks, no AI call
set-model --list                  each engine's model and its fallbacks
set-model <engine> <model> [--fallbacks <a,b>] [--clear-fallbacks]
consult list                      open and finished consultations
consult start|show|synthesize|decide|close <consult>   opinions in, one recorded decision
consult prune [--keep N] [--apply]   condense closed consultations into DIGEST.md
```

- source: `.project-governance/agent-team/README.md:108`

`clean` with no job id only lists what it would delete: finished job folders, their worktrees and
the routine logs, with the bytes each would free. `clean --apply` deletes them. A worktree that
still holds work this tree has not applied is kept and named, because the worker's only copy lives
there; `clean <job> --discard` throws one job's changes away once they are applied, or when they
are not wanted. - `.project-governance/agent-team/README.md:124`

Every deleted job folder leaves one line in `jobs/digest.md` first - job id, state, engine, exit,
changed files and the worker's first line - so cleaning up condenses the transcript (often tens of
kilobytes) instead of losing what it proved. `--keep-record` skips that job entirely. - `.project-governance/agent-team/README.md:130`

While a consultation is open, `clean` keeps its participant jobs even when they finished;
`consult close` sweeps them and leaves the consultation record in place. - `.project-governance/agent-team/README.md:134`

### Engines - `.project-governance/agent-team/README.md:137`

`dispatcher.json` names each engine's CLI (`bin`, a name on PATH or a full path), its model and its
timeouts. `doctor` lists which CLIs exist; `doctor --probe` runs one tiny prompt through each
installed engine and prints `WORKER OK` or `WORKER FAILED` with the reason, because an installed CLI
can still refuse a headless run. Start workers with an engine whose probe passed, and re-run the
probe after a CLI update. - `.project-governance/agent-team/README.md:139`

### A retired model - `.project-governance/agent-team/README.md:145`

An engine has one `model` and an optional `models` list. `doctor --probe` and every job try them in
that order, and move to the next entry only when the diagnostic names the model ("model not found",
"has been deprecated"); a task failure stays on the model that hit it and keeps its record. The
job's `modelAttempts` lists what each model answered. Change the choice without editing JSON: - `.project-governance/agent-team/README.md:147`

`set-model` rewrites `dispatcher.json` atomically and keeps the rest of the file; an unknown engine
is refused before anything is written, so one typo cannot empty a configured engine. - `.project-governance/agent-team/README.md:158`

### Your own CLI - `.project-governance/agent-team/README.md:161`

A CLI this tool does not know is an entry in `dispatcher.json`, not a code change: - `.project-governance/agent-team/README.md:163`

`{bin}` is the executable `doctor` found, `{promptFile}` the path to the job's task file, `{prompt}`
that file's text and `{model}` the configured model or the `--model` override. Write an optional
flag as one part (`--model={model}`): with an empty model the whole part is dropped. Prefer
`{promptFile}` where the CLI reads a file - the task is multi-line and may be Unicode, and a Windows
`.cmd` launcher rewrites inline arguments. `doctor --probe` runs this same template, and
`start --engine mine` uses it; when it is the only installed CLI, `start` and the `status` hint pick
it without a flag. - `.project-governance/agent-team/README.md:172`

### What the tool does not enforce - `.project-governance/agent-team/README.md:180`

- The lead reviews every diff and applies it; nothing is merged automatically. - `.project-governance/agent-team/README.md:182`

- Do not run a second copy of the project's heaviest suite while its gate ladder is running. - `.project-governance/agent-team/README.md:183`

- The worker reads the project's own governance prompt first: `.project-governance/SYSTEM_PROMPT.md`. - `.project-governance/agent-team/README.md:184`

### Routines - `.project-governance/agent-team/README.md:186`

`dispatcher.json` declares them under `"routines"`; each entry has `steps` (argv lists), optional
`okExit` (exit codes that mean "the check ran and answered", default `[0]`), and optional `summary`.
A step part written `{python}` runs the interpreter that runs the dispatcher. - `.project-governance/agent-team/README.md:188`

Each routine keeps only its newest runs (`ROUTINE_LOG_KEEP`, 5) under `routine/`; the next run of
that routine prunes the older logs, and `clean` removes the folder. - `.project-governance/agent-team/README.md:192`

<!-- pgov-template-hash: ed658a2872552b4843e15783d0e0db8d011355a42c65425ad1a0207007afc90d --> - `.project-governance/agent-team/README.md:195`

## Coverage

| passage | source line | quoted lines |
|---|---|---|
| Agent team | 1 | 9 |
| The loop | 14 | 4 |
| Working as the lead | 28 | 22 |
| Keeping the record small | 54 | 7 |
| Consultation (only for a hard question) | 69 | 30 |
| All commands | 106 | 25 |
| Engines | 137 | 5 |
| A retired model | 145 | 6 |
| Your own CLI | 161 | 8 |
| What the tool does not enforce | 180 | 3 |
| Routines | 186 | 6 |

per-file cap: 577 quoted decision lines

