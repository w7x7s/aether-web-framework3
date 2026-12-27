# Agent team

One lead agent hands bounded jobs to background workers while it keeps working.

- `agent_dispatch.py` - the dispatcher. Standard library only, no package to install.
- `agent_team_lib/` - the text and model helpers the dispatcher imports at load time.
- `dispatcher.json` - engines, concurrency, and the deterministic routines this project declares.
- `HANDOFF.md` - current state only, so another manager can take over without rereading history.
- `jobs/` - per-job artifacts: prompt, status/result, diff context and worker logs/transcripts (keep it out of version control). This is where agent output is stored for review.
- `consults/` - consultation records: question, opinions, synthesis and decision (keep it out of
  version control).
- `tests/` - the dispatcher's own tests, installed so this project can verify the team it runs.

## The loop

```
python .project-governance/agent-team/agent_dispatch.py start --prompt "<one bounded task>"
python .project-governance/agent-team/agent_dispatch.py status
python .project-governance/agent-team/agent_dispatch.py collect <job> --diff
python .project-governance/agent-team/agent_dispatch.py clean <job> --discard   # once applied
```

`start` returns at once. It picks the first installed engine (opencode, qoder, kilo) and, in a git
repository, gives the worker its own worktree, so this tree is untouched until the lead applies the
patch `collect` prints. The worker prompt already carries the governance prompt, the optional
`--scope` label and the job rules. Each `status` row ends with the next command to run.

## Working as the lead

You are the lead for this session, not the team's permanent manager; another agent can take over
from `HANDOFF.md`. Before planning, read `.project-governance/SYSTEM_PROMPT.md` and the project's
`AGENTS.md`. Use the lightest path: deterministic routines for checks, direct work for small clear tasks, agent-team only when parallelism/intelligence adds value. Spend context on decisions, not repeatable work:

- Begin with `doctor --probe`: start a job only on an engine that answered `WORKER OK`, and
  re-probe after a CLI update rather than trusting the previous result.
- A deterministic check is a `routine` run and costs no model call.
- A question that needs discovery, a design, an edit or a review becomes a worker job.
- A worker's exit code means its process ended, not that its task succeeded; read its message as
  evidence, then judge the diff and run the check yourself before applying anything.
- Delegate read-only discovery with a compact report. Give every editing worker its own worktree;
  `--scope` names the area but does not lock it. Start at most three jobs by default.
- Run independent jobs in the background and keep managing: check `status` or `report` when
  results are due instead of waiting, then read every diff before applying it. Nothing merges
  automatically.
- Do not start a second copy of the project's heaviest suite while its gate ladder runs.
- Update `HANDOFF.md` after each milestone, not only when the quota looks low: goal, governing
  prompt path, decisions, completed work, changed files, verification, risks, and every running
  job's id, engine and scope. The dispatcher cannot read provider credits; check the CLI's own
  usage display when it has one. The next manager reads the governance prompt, then `HANDOFF.md`,
  then `status`, and collects finished jobs instead of repeating them.
- Never commit, push, publish, delete data or change credentials without the owner's explicit
  approval.

## Keeping the record small

Nothing here accumulates silently. A finished job is condensed to one line before its folder is
deleted (`jobs/digest.md`); a closed consultation is condensed the same way by `consult prune`
(`consults/DIGEST.md`); each routine keeps only its newest five logs. On the governance side, the AI curates `WISDOM.md` from durable, source-backed lessons; no command
generates or replaces it. `consolidate` only identifies or merges possible duplicate notes, so
review meaning before applying it. `status` reports sizes but cannot judge whether knowledge is
current. Preserve append-only records as evidence.

Verify this project's copy of the team, after any edit to the dispatcher or its library:

```
python -B -m unittest discover -s .project-governance/agent-team/tests
```

## Consultation (only for a hard question)

The team does not vote on ordinary work. Open a consultation only when a decision is hard or complex
enough that independent opinions change the answer, and the lead would otherwise guess: a design
choice with real trade-offs, a risky migration, a diagnosis that contradicts itself. A question with
one right answer, a measured result, or a task one worker can do is not one.

```
consult start --question "<the question>"   # one advisory worker per role, then returns
consult show <consult>                      # every answer, as it arrives
consult synthesize <consult>                # one chair worker weighs them into one decision
consult decide <consult> --choice "<decision>" --why "<evidence>" [--dissent "..."] [--next "..."]
consult decide <consult> ... --start        # also launch the implementation as a job
consult close <consult>                     # sweep the advisory jobs, keep the record
consult prune [--keep N] [--apply]          # condense closed consultations into DIGEST.md
```

Roles are declared in `dispatcher.json` under `consult.roles` (default: architect, critic,
pragmatist), each with its own brief and optional engine/model; `consult.chair` names the role that
synthesizes. Advisory workers are ordinary jobs - same engine seam, worktree and concurrency limit -
and their prompt forbids edits: an opinion, not a patch. `--role` narrows a consultation, and
`consult add <consult> --role <role>` relaunches one role that failed or returned nothing. A
synthesis needs at least two opinions.

The lead records the decision; nothing is decided automatically. `decide` refuses while an advisory
worker is still running and refuses a second decision. `--start` turns the decision into one more
background job whose prompt carries the question, the decision, the reasons and the synthesis.
`close` sweeps the advisory jobs and their worktrees - refusing to discard a worktree that holds
changes it was not told about - and keeps `consults/<consult>/{question.md,opinions/,synthesis.md,
decision.md}` as the record. While a consultation is open, `clean` keeps its participants even when
they finished.

`consult prune` condenses every closed consultation beyond the newest `--keep` (default 10) into
one line each in `consults/DIGEST.md` - id, closed date, question and decision - and removes those
folders. An open consultation is never pruned, and the digest is append-only, so a decision stays
readable after the opinions are gone; without `--apply` it only lists the lines it would keep.

## All commands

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

`clean` with no job id only lists what it would delete: finished job folders, their worktrees and
the routine logs, with the bytes each would free. `clean --apply` deletes them. A worktree that
still holds work this tree has not applied is kept and named, because the worker's only copy lives
there; `clean <job> --discard` throws one job's changes away once they are applied, or when they
are not wanted.

Every deleted job folder leaves one line in `jobs/digest.md` first - job id, state, engine, exit,
changed files and the worker's first line - so cleaning up condenses the transcript (often tens of
kilobytes) instead of losing what it proved. `--keep-record` skips that job entirely.

While a consultation is open, `clean` keeps its participant jobs even when they finished;
`consult close` sweeps them and leaves the consultation record in place.

## Engines

`dispatcher.json` names each engine's CLI (`bin`, a name on PATH or a full path), its model and its
timeouts. `doctor` lists which CLIs exist; `doctor --probe` runs one tiny prompt through each
installed engine and prints `WORKER OK` or `WORKER FAILED` with the reason, because an installed CLI
can still refuse a headless run. Start workers with an engine whose probe passed, and re-run the
probe after a CLI update.

### A retired model

An engine has one `model` and an optional `models` list. `doctor --probe` and every job try them in
that order, and move to the next entry only when the diagnostic names the model ("model not found",
"has been deprecated"); a task failure stays on the model that hit it and keeps its record. The
job's `modelAttempts` lists what each model answered. Change the choice without editing JSON:

```
set-model --list                                    # what each engine would try
set-model opencode free-model --fallbacks free-alt  # chosen model, then fallbacks
set-model opencode free-model --clear-fallbacks     # drop every fallback
```

`set-model` rewrites `dispatcher.json` atomically and keeps the rest of the file; an unknown engine
is refused before anything is written, so one typo cannot empty a configured engine.

### Your own CLI

A CLI this tool does not know is an entry in `dispatcher.json`, not a code change:

```json
"mine": {
  "type": "custom", "bin": "my-cli", "model": "", "timeoutSec": 1200,
  "template": ["{bin}", "run", "--task", "{promptFile}", "--model={model}"]
}
```

`{bin}` is the executable `doctor` found, `{promptFile}` the path to the job's task file, `{prompt}`
that file's text and `{model}` the configured model or the `--model` override. Write an optional
flag as one part (`--model={model}`): with an empty model the whole part is dropped. Prefer
`{promptFile}` where the CLI reads a file - the task is multi-line and may be Unicode, and a Windows
`.cmd` launcher rewrites inline arguments. `doctor --probe` runs this same template, and
`start --engine mine` uses it; when it is the only installed CLI, `start` and the `status` hint pick
it without a flag.

## What the tool does not enforce

- The lead reviews every diff and applies it; nothing is merged automatically.
- Do not run a second copy of the project's heaviest suite while its gate ladder is running.
- The worker reads the project's own governance prompt first: `.project-governance/SYSTEM_PROMPT.md`.

## Routines

`dispatcher.json` declares them under `"routines"`; each entry has `steps` (argv lists), optional
`okExit` (exit codes that mean "the check ran and answered", default `[0]`), and optional `summary`.
A step part written `{python}` runs the interpreter that runs the dispatcher.

Each routine keeps only its newest runs (`ROUTINE_LOG_KEEP`, 5) under `routine/`; the next run of
that routine prunes the older logs, and `clean` removes the folder.

<!-- pgov-template-hash: ed658a2872552b4843e15783d0e0db8d011355a42c65425ad1a0207007afc90d -->
