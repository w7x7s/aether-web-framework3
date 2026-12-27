#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Project Governance Bootstrap v4.2 - Fully English Clean Edition
- All console output, file contents, comments, and instructions in English.
- This tool carries no knowledge of any particular project: every file it writes is a neutral
  template, so it can initialise governance for any repository.
- `init` creates or completes the ledger of a repository: SYSTEM_PROMPT.md, AGENTS.md,
  OWNER_VISION.md and PROJECT_MAP.md, plus the agent-team folder when a dispatcher sits beside this
  tool. It writes only what is missing, so running it on an incomplete tree repairs it without
  replacing a file that already has content; it refuses only when a ledger lives in a parent
  directory, because that would start a second ID space.
- Run it with no command to be asked for the project folder.
- Other commands locate that ledger by walking up from the target directory, and refuse when no
  repository around them has one.
- Supports external paths via --root. The search walks up, so `init` for a nested directory inside an
  existing repository is refused along with the rest; initialise that project outside this tree.
"""
import json, re, sys, shutil, os, subprocess, tempfile, hashlib
from pathlib import Path

try:
    from pgov_templates import TEAM_README, SYSTEM_PROMPT_TEMPLATE, AGENTS_TEMPLATE
except ImportError:
    TEAM_README = "# Agent team\n(templates module missing)"

from pgov_map import (
    EXECUTABLE_EXTS, EXECUTABLE_NAMES, EXCLUDED_DIRS, EXCLUDED_NAMES,
    walk_project, smart_describe_file, detect_stack,
)
from datetime import datetime, timezone

# A Windows console can default to a legacy code page; a quoted owner sentence in another
# script must print, not crash the command that only wanted to show a summary.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass

TOOL_VERSION = "4.3-clean-en"
GOV_DIR = ".project-governance"
TOOLS_DIR = "tools"
FILES = {
    "requirements": "requirements.json",
    "problems": "problems.json",
    "proposals": "proposals.json",
    "criticisms": "criticisms.json",
    "project_map": "PROJECT_MAP.md",
    "owner_vision": "OWNER_VISION.md",
    "working_context": "WORKING_CONTEXT.md",
    "system_prompt": "SYSTEM_PROMPT.md",
    "task_split": "TASK_SPLIT.md",
    "event_log": "event_log.jsonl",
}
AGENT_TEAM = "agent-team"
TEAM_DISPATCHER = "agent_dispatch.py"
LIB_DIR = "agent_team_lib"
WISDOM_NAME = "WISDOM.md"
NOTES_DIR = "notes"
ROUTINES_DIR = "routines"
MERGES_NAME = "MERGES.md"

def now(): return datetime.now(timezone.utc).isoformat()[:19]+"Z"
def norm(s): return re.sub(r'\s+', ' ', s.strip().lower())

class GovernanceError(Exception):
    """A governance file cannot be trusted: refuse the command instead of guessing."""

LEDGER_MARKERS = ("problems.json", "requirements.json", "proposals.json", "criticisms.json",
                  "event_log.jsonl")


def locate_ledger(start):
    """The nearest directory at or above `start` that already holds a governance ledger.

    The ledger is identified by its data files, not by the directory name alone, so an empty
    `.project-governance/` left behind by an interrupted run does not shadow the real one above it.
    """
    current = Path(start).resolve()
    for candidate in (current, *current.parents):
        gov = candidate / GOV_DIR
        if gov.is_dir() and any((gov / name).exists() for name in LEDGER_MARKERS):
            return candidate
    return None


def resolve_root(start):
    """The root a governance command must act on: found by walking up, never invented.

    Resolving the root from the current directory alone let `new` run from a subdirectory create a
    second `.project-governance/` with its own empty ledger, and the first ID it allocated
    (`PROB-0001`) was one the real ledger had used and closed years earlier. The root `validate`
    reads would never have seen that item, so nothing failed. Measurement: 2026-10-25, PROB-0025.
    """
    found = locate_ledger(start)
    if found is None:
        raise GovernanceError(
            f"no governance ledger in {Path(start).resolve()} or any parent directory. These "
            f"commands act on the ledger that holds the ID history, so they will not start a new "
            f"one here: run them inside a project that has `{GOV_DIR}/`, pass --root, or use "
            f"`init` to create the first ledger of a repository."
        )
    return found

def load_json_list(root, key):
    p = root / GOV_DIR / FILES[key]
    if not p.exists(): return []
    # An unparsable list used to be read as [], which silently restarted the
    # numbering at 0001 and then overwrote the file with the new items.
    try:
        data = json.loads(p.read_text(encoding='utf-8'))
    except (OSError, ValueError) as exc:
        raise GovernanceError(f"{p} cannot be read as JSON: {exc}") from exc
    if not isinstance(data, list):
        raise GovernanceError(f"{p} must contain a JSON list, found {type(data).__name__}")
    # The file shape is checked above; these are the fields every reader uses,
    # so an element that lacks them is refused before `.upper()` or `norm()`
    # meets it.
    for number, item in enumerate(data, 1):
        if not isinstance(item, dict):
            raise GovernanceError(f"{p} item {number} is not a JSON object")
        if not isinstance(item.get('id'), str) or not isinstance(item.get('title'), str):
            raise GovernanceError(f"{p} item {number} needs a string \"id\" and \"title\"")
        if 'description' in item and not isinstance(item['description'], str):
            raise GovernanceError(f"{p} item {number} has a non-string \"description\"")
    return data

def _atomic_write_bytes(path, content):
    temporary = None
    try:
        path.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(mode="wb", dir=path.parent,
                                         prefix=f".{path.name}.", suffix=".tmp", delete=False) as stream:
            temporary = Path(stream.name)
            stream.write(content)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(temporary, path)
    except OSError as exc:
        raise GovernanceError(f"{path} cannot be written: {exc}") from exc
    finally:
        if temporary is not None:
            try:
                temporary.unlink(missing_ok=True)
            except OSError:
                pass


def save_json_list(root, key, data):
    p = root / GOV_DIR / FILES[key]
    text = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    _atomic_write_bytes(p, text.replace("\n", os.linesep).encode("utf-8"))


def log(root, action, data):
    p = root / GOV_DIR / FILES["event_log"]
    rec = {"time": now(), "action": action, **data}
    entry = (json.dumps(rec, ensure_ascii=False) + os.linesep).encode("utf-8")
    try:
        history = p.read_bytes()
    except FileNotFoundError:
        history = b""
    except OSError as exc:
        raise GovernanceError(f"{p} cannot be written: cannot read existing history: {exc}") from exc
    # Preserve every historical byte, but never join a new record to an incomplete tail.
    separator = b"\n" if history and not history.endswith(b"\n") else b""
    _atomic_write_bytes(p, history + separator + entry)

def _ledger_records(root):
    """Yield the event log's records, naming every line it cannot read.

    Both the high-water mark and the reuse check depend on the whole ledger, so
    a line that does not parse is reported on stderr with its line number and
    skipped: the rest of the ledger still counts, and nothing is silently
    treated as absent. A log that cannot be read at all is refused, because an
    empty ledger would restart the numbering.
    """
    p = root / GOV_DIR / FILES["event_log"]
    if not p.exists(): return
    try:
        text = p.read_text(encoding='utf-8')
    except (OSError, UnicodeDecodeError) as exc:
        # `read_text` decodes, so invalid UTF-8 fails with a ValueError, not
        # an OSError: both are refusals, not tracebacks.
        raise GovernanceError(f"{p} cannot be read: {exc}") from exc
    for number, line in enumerate(text.splitlines(), 1):
        line=line.strip()
        if not line: continue
        try: rec=json.loads(line)
        except ValueError:
            print(f"[WARN] {FILES['event_log']} line {number} is not valid JSON; "
                  f"any ID it recorded cannot be considered", file=sys.stderr)
            continue
        if not isinstance(rec, dict):
            print(f"[WARN] {FILES['event_log']} line {number} is not a JSON object; "
                  f"any ID it recorded cannot be considered", file=sys.stderr)
            continue
        yield rec

def ledger_ids(root, prefix):
    """Every ID this prefix has ever had, including closed and deleted ones.

    `done_item` removes an item from its list, so the list alone is not a
    high-water mark: closing the newest item would hand its number out again.
    The event log is append-only and keeps every allocation.

    Corrupt lines are a declared limit, not an exception: each one is named on
    stderr and skipped, the valid lines around it still count, and a record
    whose `id` is not a string contributes nothing. Skipping means an ID that
    exists only on a corrupt line is invisible here; `validate` reports the
    same lines, so the gap is visible rather than silent.
    """
    found=set()
    for rec in _ledger_records(root):
        value=rec.get('id')
        if isinstance(value, str) and value.upper().startswith(prefix.upper()+"-"):
            found.add(value.upper())
    return found

ALLOCATION_ACTIONS = {"new_requirement","new_problem","new_proposal","new_criticism"}

def ledger_allocations(root):
    """How many times each ID was handed out: {ID: [(time, title), ...]}.

    Only allocation records count: `done_and_deleted` and `promoted` carry an
    ID without handing out a new one, so counting them would make every closed
    item look like a reuse. Same malformed-line limit as `ledger_ids`.
    """
    found={}
    for rec in _ledger_records(root):
        action=rec.get('action'); value=rec.get('id')
        if action in ALLOCATION_ACTIONS and isinstance(value, str):
            found.setdefault(value.upper(), []).append((rec.get('time',''), rec.get('title','')))
    return found

def next_id(items, prefix, extra_ids=()):
    nums=[]
    for it in items:
        m=re.search(r'(\d+)', it.get('id',''))
        if m: nums.append(int(m.group(1)))
    for i in extra_ids:
        m=re.search(r'(\d+)', i)
        if m: nums.append(int(m.group(1)))
    return f"{prefix}-{max(nums)+1:04d}" if nums else f"{prefix}-0001"

# ===== PROJECT MAP - Smart inspect =====
def generate_project_map(root):
    files, truncated = walk_project(root)
    stack = detect_stack(root, files)
    lines=[]
    lines.append("# PROJECT MAP - Current Repository Evidence Map")
    lines.append(f"_Generated: {now()} by {TOOL_VERSION}_")
    lines.append(f"_Root Path: {root}_")
    lines.append("_Regenerate with: `python -B .project-governance/tools/project_governance_bootstrap.py map`_")
    lines.append("")
    lines.append("## Detected Stack")
    for s in stack: lines.append(f"- {s}")
    lines.append("")
    lines.append("## Source & Config Files")
    lines.append(f"Total Files Scanned: {len(files)} executable/config files "
                 "(markdown, data files, files over 800 KB and `.project-governance/` excluded)")
    lines.append("")
    lines.append("| Path | Kind | Purpose (useful summary) |")
    lines.append("|---|---|---|")
    
    for p in sorted(files, key=lambda x: (len(x.parts), x.as_posix())):
        try: rel=p.relative_to(root).as_posix()
        except: rel=p.name
        short, detail = smart_describe_file(p, root)
        lines.append(f"| `{rel}` | {short} | {detail} |")
        
    if truncated:
        lines.append("\n> Scan limited to 500 executable files.")
        
    lines.append("\n## Governance Directory Structure")
    lines.append("| File | Role |")
    lines.append("|---|---|")
    lines.append("| OWNER_VISION.md | Read-only owner intent and constraints |")
    lines.append("| SYSTEM_PROMPT.md | Project-independent AI instructions (managing brain rules) |")
    lines.append("| TASK_SPLIT.md | Owner-editable coding/AI effort estimates by task type |")
    lines.append("| WORKING_CONTEXT.md | Current work context (goal/state/next) - keep updated |")
    lines.append("| PROJECT_MAP.md | Generated repository file index (roles/purpose per file) |")
    lines.append("| WISDOM.md | AI-curated, source-backed project knowledge and decisions |")
    lines.append("| notes/ | AI knowledge store (small markdown notes, reviewable) |")
    lines.append("| routines/ | Deterministic routine scripts/checks (proposed by agent, confirmed by owner) |")
    lines.append("| requirements.json | Active tasks - deleted upon completion |")
    lines.append("| problems.json | Active bugs or obstacles |")
    lines.append("| proposals.json | Proposed additions requiring approval |")
    lines.append("| criticisms.json | Architecture or code quality concerns |")

    team = root / GOV_DIR / AGENT_TEAM
    if (team / TEAM_DISPATCHER).is_file():
        lines.append("")
        lines.append("## Agent Team")
        lines.append("| File | Role |")
        lines.append("|---|---|")
        lines.append("| agent-team/agent_dispatch.py | Background worker dispatcher; routines spend no model call |")
        lines.append("| agent-team/dispatcher.json | Engines, concurrency and this project's routine presets |")
        lines.append("| agent-team/HANDOFF.md | Manager handoff, rewritten after each milestone |")
        lines.append("| agent-team/jobs/ | Worker prompts and transcripts, local only; digest.md keeps one line per deleted job |")
        lines.append("| agent-team/consults/ | Consultation records: question, opinions, synthesis and decision; kept after the jobs are swept |")

    return "\n".join(lines)

def _backup_then_copy(source, target):
    """Copy source over target, keeping a backup when content differs."""
    target = Path(target)
    source = Path(source)
    if target.exists():
        src_bytes = source.read_bytes()
        dst_bytes = target.read_bytes()
        if src_bytes == dst_bytes:
            return "kept"
        backup = target.with_name(target.name + f".bak-{hashlib.sha256(dst_bytes).hexdigest()[:8]}")
        if not backup.exists():
            shutil.copy2(target, backup)
        shutil.copy2(source, target)
        return f"updated (backup: {backup.name})"
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)
    return "installed"


def install_self_copy(root):
    source=Path(__file__).resolve()
    target_dir=root / GOV_DIR / TOOLS_DIR
    target_dir.mkdir(parents=True, exist_ok=True)
    target=target_dir / "project_governance_bootstrap.py"
    # Update the installed tool copy when the source version differs, but keep a backup so a
    # project's local fix is never lost silently.
    status = _backup_then_copy(source, target)
    messages = [f"project_governance_bootstrap.py: {status} -> {target}"]
    # Copy companion modules when present (templates/map helpers).
    for name in ("pgov_templates.py", "pgov_map.py"):
        companion = source.parent / name
        if companion.is_file():
            messages.append(f"{name}: {_backup_then_copy(companion, target_dir / name)}")
    return "; ".join(messages)



def find_team_source(explicit=None):
    """The folder holding the dispatcher to install, or None.

    Looked for beside this tool first, then in the layouts a project keeps it in, so one copy of
    this script works from a downloads folder and from inside an initialised project alike.
    """
    here = Path(__file__).resolve().parent
    candidates = []
    if explicit:
        candidates.append(Path(explicit).expanduser())
    candidates += [here, here / AGENT_TEAM, here.parent / AGENT_TEAM, here / GOV_DIR / AGENT_TEAM]
    for candidate in candidates:
        if (candidate / TEAM_DISPATCHER).is_file():
            return candidate.resolve()
    return None


def ensure_team_ignores(root):
    """Keep worker transcripts and routine logs out of version control, once."""
    wanted = ["__pycache__/",
              f"{GOV_DIR}/{AGENT_TEAM}/jobs/",
              f"{GOV_DIR}/{AGENT_TEAM}/consults/",
              f"{GOV_DIR}/{AGENT_TEAM}/routine/"]
    path = root / ".gitignore"
    existing = path.read_text(encoding="utf-8") if path.exists() else ""
    present = {line.strip() for line in existing.splitlines()}
    missing = [line for line in wanted if line not in present]
    if not missing:
        return "already ignored"
    block = ""
    if existing and not existing.endswith("\n"):
        block += "\n"
    if "# Agent-team worker transcripts stay local" not in existing:
        block += "\n# Agent-team worker transcripts stay local\n"
    block += "\n".join(missing) + "\n"
    with path.open("a", encoding="utf-8") as handle:
        handle.write(block)
    return ".gitignore updated"


def _template_hash(text):
    return hashlib.sha256(text.encode('utf-8')).hexdigest()

def _with_hash_marker(text, digest):
    marker = f"<!-- pgov-template-hash: {digest} -->"
    if marker in text:
        return text
    return text.rstrip() + "\n\n" + marker + "\n"

def _write_managed_template(path, text, root):
    """Create or update an important template file when the template version changes.
    Existing customized content is preserved as a .bak-<hash8> copy before update."""
    digest = _template_hash(text)
    stamped = _with_hash_marker(text, digest)
    rel = path.relative_to(root).as_posix()
    if not path.exists():
        path.write_text(stamped, encoding='utf-8')
        return ('added', rel)
    existing = path.read_text(encoding='utf-8', errors='replace')
    if f"<!-- pgov-template-hash: {digest} -->" in existing:
        return ('kept', rel)
    backup = path.with_name(path.name + f".bak-{_template_hash(existing)[:8]}")
    if not backup.exists():
        shutil.copy2(path, backup)
    path.write_text(stamped, encoding='utf-8')
    return ('updated', rel + f" (backup: {backup.name})")


def install_agent_team(root, source):
    """Install or refresh the team folder. Important files are updated with backups; state/config is preserved."""
    dest = root / GOV_DIR / AGENT_TEAM
    created = []
    updated = []
    kept = []
    dest.mkdir(parents=True, exist_ok=True)

    def copy_code(src, dst):
        status = _backup_then_copy(src, dst)
        rel = Path(dst).relative_to(root).as_posix()
        if status == 'installed':
            created.append(rel)
        elif status == 'kept':
            kept.append(rel)
        else:
            updated.append(rel + f" [{status}]")

    dispatcher = dest / TEAM_DISPATCHER
    copy_code(source / TEAM_DISPATCHER, dispatcher)

    # README is an important instruction file: manage by template hash (backup on change).
    readme = dest / "README.md"
    state, detail = _write_managed_template(readme, TEAM_README, root)
    (created if state == 'added' else updated if state == 'updated' else kept).append(detail)

    # The extension library sits beside the dispatcher; install it before the dispatcher runs,
    # because the dispatcher imports it at load time.
    source_lib = source / LIB_DIR
    if source_lib.is_dir():
        dest_lib = dest / LIB_DIR
        dest_lib.mkdir(parents=True, exist_ok=True)
        for item in sorted(source_lib.glob("*.py")):
            copy_code(item, dest_lib / item.name)

    # The team's own tests travel with it, so a project can verify what it installed.
    source_tests = source / "tests"
    if source_tests.is_dir():
        dest_tests = dest / "tests"
        dest_tests.mkdir(parents=True, exist_ok=True)
        for item in sorted(source_tests.glob("*.py")):
            copy_code(item, dest_tests / item.name)

    config, handoff = dest / "dispatcher.json", dest / "HANDOFF.md"
    missing_before = [path for path in (config, handoff) if not path.exists()]
    try:
        result = subprocess.run([sys.executable, "-B", str(dispatcher), "init"],
                                cwd=str(root), stdin=subprocess.DEVNULL,
                                capture_output=True, text=True, encoding="utf-8", errors="replace",
                                check=False)
    except OSError as exc:
        raise GovernanceError(f"the installed dispatcher could not be started: {exc}") from exc
    if result.returncode != 0:
        raise GovernanceError("the installed dispatcher could not initialise: "
                              + (result.stderr or result.stdout).strip())
    created += [path.relative_to(root).as_posix() for path in missing_before if not path.exists() is False and path.exists()]
    # report missing_before that were created by dispatcher init
    for path in missing_before:
        if path.exists():
            rel = path.relative_to(root).as_posix()
            if rel not in created:
                created.append(rel)
    return dest, created, updated, kept

def init_project(root, agent_team=True, team_source=None):
    root = Path(root).resolve()
    if not root.is_dir():
        raise GovernanceError(f"{root} is not an existing directory; create the project folder "
                              f"first, then run `init` again.")
    existing = locate_ledger(root)
    if existing is not None and existing != root:
        # PROB-0025: a ledger above the target means this repository already has its ID history.
        # Writing a second one here would allocate PROB-0001 again and no root ledger would see it.
        raise GovernanceError(
            f"a governance ledger already exists at {existing / GOV_DIR}, above this directory. "
            f"Creating one at {root} would start a second ID space beside it; run `init` at that "
            f"root instead, or pass --root {existing}."
        )
    repairing = existing is not None
    g=root / GOV_DIR
    g.mkdir(exist_ok=True)
    copy_msg=install_self_copy(root)
    added=[]
    kept=[]
    updated=[]
    def write_if_missing(path, text):
        if path.exists():
            kept.append(path.relative_to(root).as_posix())
            return False
        path.write_text(text, encoding='utf-8')
        added.append(path.relative_to(root).as_posix())
        return True
    def write_managed_template(path, text):
        """Create or update an important template file when the template version changes.
        Existing customized content is preserved as a .bak-<hash8> copy before update."""
        state, detail = _write_managed_template(path, text, root)
        (added if state == 'added' else updated if state == 'updated' else kept).append(detail)
        return state

    # 1. OWNER_VISION.md
    ov=g / FILES["owner_vision"]
    write_if_missing(ov, """# Owner Vision (owner-controlled)
This file is controlled by the project owner. The AI may read it but MUST NOT edit, rewrite, reorganize, or append to it.

## Project identity
- Project name: [Specify Name]
- Domain: [Specify Domain]

## Project purpose
[Describe core requirements and target goals for this project]

## Priorities
1. Correctness
2. Performance
3. Simplicity

## Constraints
- Do not introduce unnecessary dependencies or over-engineer.
""")

    # 1b. OWNER_PROFILE.md - owner preferences + AI-observed patterns (evidence-based).
    write_if_missing(g / "OWNER_PROFILE.md", """# Owner Profile (decision/style memory)

Purpose: help any agent understand how the project owner thinks and decides. Keep it short, evidence-based, and useful.
Global reference (preferred): `C:\\Users\\hamza\\.governance\\OWNER_PROFILE.md`. Project copy: `.project-governance/OWNER_PROFILE.md`.

## Confirmed preferences (owner-approved)
- (add confirmed preferences here)

## Observed patterns (AI-observed, evidence-based)
<!-- AI may append an observation only when there is clear evidence. Mark as observed, include date+evidence. Owner can confirm/correct/remove. Do not reread every message; update at session end or when a clear pattern appears. -->
- 

## Anti-patterns (owner dislikes / avoid)
- 

## How to use
- Read once at session start (global reference or project copy).
- Use to adapt decisions/UI/communication.
- Do not guess private traits; record only clear observed patterns.
- Sync global/project copy only with owner confirmation.
""")

    for key in ["requirements","problems","proposals","criticisms"]:
        p=g / FILES[key]
        if p.exists():
            kept.append(p.relative_to(root).as_posix())
        else:
            save_json_list(root, key, [])
            added.append(p.relative_to(root).as_posix())

    # 2. Agent team (before the map, so the generated index lists it).
    if agent_team:
        source = find_team_source(team_source)
        if source is None:
            print(f"[SKIP] agent team: no {TEAM_DISPATCHER} beside this tool or under "
                  f"{GOV_DIR}/{AGENT_TEAM}/. The governance is complete without it; pass "
                  f"--team-source FOLDER to install a dispatcher, or copy one in and run "
                  f"`{TEAM_DISPATCHER} init` there.")
        else:
            dest, team_created, team_updated, team_kept = install_agent_team(root, source)
            added += team_created
            updated += team_updated
            kept += team_kept
            # Add default deterministic governance routines (no AI) if missing.
            config_path = dest / "dispatcher.json"
            if config_path.exists():
                try:
                    cfg = json.loads(config_path.read_text(encoding="utf-8"))
                    routines = cfg.setdefault("routines", {})
                    defaults = {
                        "gov-check": {"summary":"Deterministic governance health check (validate + status). No AI.","okExit":[0],"steps":[["{python}","-B",".project-governance/routines/gov_check.py"]]},
                        "encoding-check": {"summary":"Deterministic UTF-8/mojibake scan for recurring Arabic encoding issues.","okExit":[0],"steps":[["{python}","-B",".project-governance/routines/check_encoding.py"]]},
                        "compression-report": {"summary":"Deterministic report: big governance files/notes for DIKW compression pass (no AI).","okExit":[0],"steps":[["{python}","-B",".project-governance/routines/compression_report.py"]]},
                    }
                    changed = False
                    for k,v in defaults.items():
                        if k not in routines:
                            routines[k]=v; changed=True
                    if changed:
                        config_path.write_text(json.dumps(cfg, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
                        updated.append(".project-governance/agent-team/dispatcher.json (added default routines)")
                    else:
                        kept.append(".project-governance/agent-team/dispatcher.json")
                except Exception:
                    pass
            ignores = ensure_team_ignores(root)
            state = "initialized" if team_created else ("updated" if team_updated else "already complete")
            print(f"[SUCCESS] Agent team {state} at: {dest} ({ignores})")

    # 3. PROJECT_MAP.md - generated, so it is refreshed rather than kept.
    pm=g / FILES["project_map"]
    pm.write_text(generate_project_map(root), encoding='utf-8')

    # 4. WORKING_CONTEXT.md
    wc=g / FILES["working_context"]
    write_if_missing(wc, f"""# Working Context

> Clear, useful summary of where work stands. Update after each meaningful step.

## Current goal
Initialize project development.

## Current state (what is true now)
- (write the current state in 1-3 concise bullets)

## Done recently
- (last completed step)

## Next step
- (single next concrete step)

## Blockers / decisions needed
- None.

## Last update
{now()}
""")

    # 4a. TASK_SPLIT.md - owner-editable defaults for task effort estimates.
    write_if_missing(g / FILES["task_split"], """# Task split defaults (owner-editable)

These percentages are planning estimates, not measured effort or a limit on the AI.
Change them to match this project. For each task, choose the closest type, adapt the
split to the actual work, and ensure the coding and AI percentages total 100%.

| Task type | Coding % | AI % | Typical work |
|---|---:|---:|---|
| Routine / deterministic | 80 | 20 | Repeatable checks, formatting, mechanical updates |
| Feature implementation | 35 | 65 | Code changes with planning, integration, and verification |
| Investigation / diagnosis | 10 | 90 | Explore evidence, identify causes, compare options |
| Review / critique | 5 | 95 | Assess correctness, risks, and practical alternatives |
| Documentation / knowledge | 25 | 75 | Update guides, map files, or curate project notes |

The owner may override any estimate for a task. State the chosen split briefly when
planning substantial work; do not interrupt a clear, low-risk task just to request
approval of its estimate. Ask when scope or the intended division is genuinely unclear.
""")

    # 4b. Storage folders for agent knowledge and routine scripts (lightweight, agent-managed).
    notes_dir = g / NOTES_DIR
    routines_dir = g / ROUTINES_DIR
    notes_dir.mkdir(parents=True, exist_ok=True)
    routines_dir.mkdir(parents=True, exist_ok=True)
    write_if_missing(notes_dir / "README.md", """# Notes (AI knowledge store)

Store project information here as small markdown notes (data -> information -> knowledge).
- The agent may create/update notes; the owner reviews.
- Keep notes clear and useful (what/why/decision). Remove stale notes that lost value.
- The AI writes and maintains `WISDOM.md` by synthesizing durable lessons from relevant notes and project decisions.
- Do not use a script or command to generate, replace, or decide the contents of `WISDOM.md`.
""")
    write_if_missing(notes_dir / "skills-recurring.md", """# Skills / Recurring Problems (project memory)

Purpose: store repeated problems, symptoms, fixes, and prevention so the next session does not rediscover them.
Rule: record as recurring/skill when the user explicitly states recurrence, or when the same problem repeats more than once in a session or evidence shows repetition. AI updates from evidence.

## Entry template
- ID: SKILL-###
- Symptom:
- Root cause:
- Fix (proven):
- Prevention / routine/check:
- Evidence (file/log/issue):
- Last seen:
""")
    write_if_missing(g / "CHECKLISTS.md", """# Gates / Checklists (short)

Use these before finishing the related work. No automation required.

## Session-start gate
- [ ] Read once: OWNER_VISION, OWNER_PROFILE (global `~/.governance/OWNER_PROFILE.md` or project copy), WORKING_CONTEXT, WISDOM, skills-recurring.md. (No repeated rereads.)
- [ ] Run deterministic checks as needed (`gov-check`, `encoding-check`, project checks).
- [ ] Note open risks/items before changing code.

## DB gate (before any new feature that may store data)
- [ ] Does this feature need persistent storage? If NO -> no DB change.
- [ ] What tables/fields are needed (smallest change)?
- [ ] Are boolean states suitable for bit flags/bitset?
- [ ] Migration + rollback plan?
- [ ] Owner approval before schema change.

## Recurring-problem gate
- [ ] Did user say it is recurring, OR did same problem repeat > once in session, OR evidence shows repetition?
- [ ] If yes: add/update skill entry (symptom, root cause, fix, prevention/check, evidence, last seen).

## End-of-session compression gate (mandatory)
- [ ] What changed?
- [ ] What was decided / learned / must not recur?
- [ ] What was verified (command/result)?
- [ ] What remains open/risky?
- [ ] WORKING_CONTEXT compressed if long: keep last 10 important tasks/dates, summarize the rest.
- [ ] WISDOM/WORKING_CONTEXT updated; stale notes/jobs/logs compressed.
""")
    write_if_missing(routines_dir / "README.md", """# Routines (deterministic scripts)

Store repeatable routine scripts/checks here (cleanup helpers, checks, formatting, reports).
- Routines are deterministic (no model/AI judgement inside). The agent proposes a routine; the owner confirms before relying on it.
- Each routine should state: purpose, when to run, command, and whether it changes files.
- Prefer small scripts the project can run with its existing tools.
""")
    write_if_missing(routines_dir / "check_encoding.py", r'''import os, sys, json
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
text_ext = {".md",".txt",".js",".ts",".tsx",".html",".css",".json",".py",".yml",".yaml",".toml"}
skip_dirs = {".git","node_modules",".venv","venv","__pycache__"}
findings = []
for base, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if d not in skip_dirs]
    for fn in files:
        p = os.path.join(base, fn)
        rel = os.path.relpath(p, root).replace("\\","/")
        if rel.startswith(".project-governance/agent-team/jobs/") or rel.startswith(".project-governance/agent-team/consults/"):
            continue
        if os.path.splitext(fn)[1].lower() not in text_ext: continue
        try:
            b = open(p, 'rb').read()
        except Exception as e:
            findings.append({"file": rel, "issue": f"read_error:{e}"}); continue
        try:
            text = b.decode('utf-8')
        except UnicodeDecodeError as e:
            findings.append({"file": rel, "issue": f"not_utf8:{e}"}); continue
        if "\uFFFD" in text and not rel.endswith("notes/skills-recurring.md"):
            findings.append({"file": rel, "issue": "replacement_char_(encoding_damage)"})
print(json.dumps({"ok": len(findings)==0, "findings": findings}, ensure_ascii=False, indent=2))
sys.exit(0 if not findings else 1)
''')
    write_if_missing(routines_dir / "gov_check.py", r'''import subprocess, sys, os
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
py = sys.executable
tool = os.path.join(root, ".project-governance", "tools", "project_governance_bootstrap.py")
cmds = [[py, "-B", tool, "validate"], [py, "-B", tool, "status"]]
ok = True
for cmd in cmds:
    print("$", " ".join(cmd))
    r = subprocess.run(cmd, cwd=root)
    if r.returncode != 0: ok = False
sys.exit(0 if ok else 1)
''')
    write_if_missing(routines_dir / "compression_report.py", r'''import os, json, time
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
gov = os.path.join(root, ".project-governance")
def size(p):
    try: return os.path.getsize(p)
    except: return 0
big = []
baks = []
for base, dirs, files in os.walk(gov):
    dirs[:] = [d for d in dirs if d not in {"jobs","consults","__pycache__"}]
    for fn in files:
        p = os.path.join(base, fn); rel = os.path.relpath(p, root).replace("\\","/")
        s = size(p)
        if s > 50_000: big.append({"file": rel, "bytes": s})
        if ".bak-" in fn: baks.append({"file": rel, "bytes": s})
notes = []
nd = os.path.join(gov, "notes")
if os.path.isdir(nd):
    for fn in os.listdir(nd):
        p = os.path.join(nd, fn)
        if os.path.isfile(p) and fn.endswith('.md'):
            notes.append({"file":"notes/"+fn, "bytes":size(p), "age_days": round((time.time()-os.path.getmtime(p))/86400,1)})
wisdom = os.path.join(gov, "WISDOM.md")
wisdom_has_sources = False
if os.path.exists(wisdom):
    t = open(wisdom, encoding="utf-8", errors="replace").read().lower()
    wisdom_has_sources = ("## sources" in t) or ("evidence:" in t)
report = {"big_files_over_50kb": big, "backup_files": baks, "notes": notes,
          "wisdom_has_sources": wisdom_has_sources,
          "hint":"AI should compress: what decided/learned/must-not-recur; keep minimum high-value files. Remove old baks/logs after confirming."}
print(json.dumps(report, ensure_ascii=False, indent=2))
''')

    # 5. SYSTEM_PROMPT.md (Instructions for AI) - managed template: auto-updated when template hash changes.
    sp=g / FILES["system_prompt"]
    write_managed_template(sp, SYSTEM_PROMPT_TEMPLATE)

    # 6. AGENTS.md - managed template: auto-updated when template hash changes (backup kept).
    agents=root / "AGENTS.md"
    write_managed_template(agents, AGENTS_TEMPLATE)

    print(f"[SUCCESS] Governance {'repaired' if repairing else 'initialized'} at: {g}")
    print(f"   {copy_msg}")
    if added: print("   added: " + ", ".join(added))
    if updated: print("   updated: " + ", ".join(updated))
    if kept: print("   kept: " + ", ".join(kept))
    return 0

def add_item(root, kind, title, desc="", exclude_id=None):
    map_prefix={"requirement":"REQ","problem":"PROB","proposal":"PROP","criticism":"CRIT"}
    prefix=map_prefix.get(kind, "REQ")
    file_key=kind+"s"
    if kind=="criticism": file_key="criticisms"
    elif kind=="requirement": file_key="requirements"
    elif kind=="problem": file_key="problems"
    elif kind=="proposal": file_key="proposals"
    
    items=load_json_list(root, file_key)
    all_items=[]
    for fk in ["requirements","problems","proposals","criticisms"]: all_items.extend(load_json_list(root, fk))
    
    nt=norm(title)
    for it in all_items:
        # A promotion under an unchanged title must not match the item being
        # promoted: `exclude_id` names the one entry that may hold that title.
        if exclude_id is not None and it['id'].upper()==exclude_id.upper(): continue
        if norm(it['title'])==nt:
            print(f"[DUPLICATE ERROR] {it['id']} already exists: {it['title']}")
            return 2
            
    new_id=next_id(items, prefix, ledger_ids(root, prefix))
    item={"id":new_id, "title":title.strip(), "description":desc.strip(), "created_at":now(), "status":"open", "type":kind}
    items.append(item)
    save_json_list(root, file_key, items)
    log(root, f"new_{kind}", {"id":new_id, "title":title})
    print(f"[ADDED] {new_id} [{kind}] - {title}")
    return 0

def done_item(root, item_id):
    item_id=item_id.upper()
    for fk in ["requirements","problems","proposals","criticisms"]:
        items=load_json_list(root, fk)
        found=None; rest=[]
        for it in items:
            if it['id'].upper()==item_id: found=it
            else: rest.append(it)
        if found:
            record = {"id": found['id'], "from": fk, "title": found['title']}
            # A killed process cannot roll back; retain the full item before removing it.
            log(root, "completion_intent", {**record, "item": found})
            save_json_list(root, fk, rest)
            try:
                log(root, "done_and_deleted", record)
            except GovernanceError:
                save_json_list(root, fk, items)
                raise
            print(f"[COMPLETED & REMOVED] {found['id']} from {fk}")
            return 0
    print(f"[NOT FOUND] Item: {item_id}")
    return 2

def promote_item(root, old_id, new_title):
    old_id=old_id.upper()
    # Read everything the promotion will touch before the first write: a file
    # that cannot be read must refuse the command, not surface after the source
    # has already been deleted.
    for fk in ["requirements","problems","proposals","criticisms"]:
        load_json_list(root, fk)
    for fk in ["criticisms","problems","proposals"]:
        items=load_json_list(root, fk)
        found=None
        for it in items:
            if it['id'].upper()==old_id: found=it
        if found is None: continue
        before={it['id'] for it in load_json_list(root, "requirements")}
        try:
            rc=add_item(root, "requirement", new_title, found.get('description',''), exclude_id=found['id'])
        except GovernanceError:
            # `add_item` may have written the requirement before the ledger
            # refused it: restore the requirement list so nothing is lost.
            save_json_list(root, "requirements",
                           [it for it in load_json_list(root, "requirements") if it['id'] in before])
            raise
        if rc != 0: return rc
        save_json_list(root, fk, [it for it in items if it is not found])
        log(root, "promoted", {"from":found['id'], "to":new_title})
        print(f"[PROMOTED] {found['id']} converted to requirement.")
        return 0
    print(f"[NOT FOUND] ID: {old_id}")
    return 2

def _size_label(size):
    """A byte count a person reads without dividing: KiB below a MiB, one decimal above."""
    if size >= 1024 * 1024:
        return f"{size / (1024.0 * 1024.0):.1f} MiB"
    return f"{size / 1024.0:.0f} KiB"


def _folder_bytes(folder):
    total = 0
    for item in folder.rglob("*"):
        if item.is_file():
            try:
                total += item.stat().st_size
            except OSError:
                pass
    return total


def _governance_size(root):
    """The counts and bytes a governance tree can let pile up, one line's worth.

    The notes and the derived page, then the team's three self-cleaning folders. A missing team
    folder is normal - governance works without it - so it is reported as absent rather than as
    an empty team that has nothing to clean.
    """
    g = root / GOV_DIR
    notes = _governance_notes(root)
    note_bytes = sum(path.stat().st_size for path in notes)
    wisdom = g / WISDOM_NAME
    team = g / AGENT_TEAM
    usage = None
    if team.is_dir():
        usage = []
        for name, pattern in (("jobs", None), ("consults", None), ("routine", "*.log")):
            folder = team / name
            if not folder.is_dir():
                usage.append((0, 0))
                continue
            if pattern is None:
                items = [path for path in folder.iterdir() if path.is_dir()]
            else:
                items = [path for path in folder.rglob(pattern) if path.is_file()]
            usage.append((len(items), _folder_bytes(folder)))
    return len(notes), note_bytes, wisdom.stat().st_size if wisdom.is_file() else 0, usage


def status(root):
    print("\n=== Governance Status ===")
    g=root / GOV_DIR
    reqs=load_json_list(root, "requirements")
    probs=load_json_list(root, "problems")
    props=load_json_list(root, "proposals")
    crits=load_json_list(root, "criticisms")
    print(f"Location: {g}/")
    print(f"Counts -> Requirements: {len(reqs)} | Problems: {len(probs)} | Proposals: {len(props)} | Criticisms: {len(crits)}")
    if reqs:
        print("\n[ACTIVE REQUIREMENTS]:")
        for it in reqs[:5]: print(f"   - {it['id']}: {it['title']}")
    else:
        print("\n[INFO] No active requirements.")
    notes = _governance_notes(root)
    wisdom = g / WISDOM_NAME
    newest_note = max((p.stat().st_mtime for p in notes), default=0)
    if not wisdom.is_file():
        print(f"\n[WISDOM] not written; the AI curates it when durable knowledge exists")
    elif newest_note > wisdom.stat().st_mtime:
        print(f"\n[WISDOM] notes changed since its last edit; AI review recommended")
    else:
        print(f"\n[WISDOM] present; timestamps cannot determine whether its knowledge is current")
    note_count = len(notes)
    note_bytes = sum(p.stat().st_size for p in notes)
    wisdom_bytes = wisdom.stat().st_size if wisdom.is_file() else 0
    team = g / AGENT_TEAM
    usage = None
    if team.is_dir():
        usage = []
        for name, pattern in (("jobs", None), ("consults", None), ("routine", "*.log")):
            folder = team / name
            if not folder.is_dir():
                usage.append((0, 0)); continue
            if pattern is None:
                items = [path for path in folder.iterdir() if path.is_dir()]
            else:
                items = [path for path in folder.rglob(pattern) if path.is_file()]
            usage.append((len(items), sum((it.stat().st_size for it in items if it.is_file()), 0) if pattern else _folder_bytes(folder)))
    print(f"\n[SIZE] notes: {note_count} file(s), {_size_label(note_bytes)}; {WISDOM_NAME}: "
          f"{_size_label(wisdom_bytes) if wisdom_bytes else 'not written'}")
    if usage is not None:
        jobs, consults, logs = usage
        print(f"[SIZE] team: jobs {jobs[0]} ({_size_label(jobs[1])}), consults {consults[0]} "
              f"({_size_label(consults[1])}), routine logs {logs[0]} ({_size_label(logs[1])}); "
              f"`clean` and `consult prune` condense them")
    return 0

def map_cmd(root):
    g=root / GOV_DIR
    content=generate_project_map(root)
    pm=g / FILES["project_map"]
    pm.write_text(content, encoding='utf-8')
    log(root, "map_refreshed", {})
    print("[SUCCESS] PROJECT_MAP.md updated successfully.")
    return 0

def _lib_text(root):
    """The installed extension library's text module, or a refusal that names the fix."""
    team = root / GOV_DIR / AGENT_TEAM
    if not (team / LIB_DIR / "text.py").is_file():
        raise GovernanceError(
            f"{team / LIB_DIR} is missing, so note similarity cannot be checked. Run `init` to install the "
            f"agent team and its library, then run this command again.")
    entry = str(team)
    if entry not in sys.path:
        sys.path.insert(0, entry)
    from agent_team_lib import text as libtext
    return libtext


def _governance_notes(root):
    notes = root / GOV_DIR / NOTES_DIR
    if not notes.is_dir():
        return []
    return sorted(path for path in notes.glob("*.md")
                  if path.is_file() and path.name != MERGES_NAME)


def consolidate_cmd(root, args):
    """Find notes that say the same thing twice and fold the smaller into the larger.

    The append-only records are the exception: a file above the size cap is a chronology, not
    a duplicate, so it is named and left alone instead of being rewritten.
    """
    libtext = _lib_text(root)
    g = root / GOV_DIR
    by_name = {}
    skipped = []
    for path in _governance_notes(root):
        size = path.stat().st_size
        if size > args.max_file_kb * 1024:
            skipped.append((path.name, size))
            continue
        by_name[path.name] = path.read_text(encoding="utf-8", errors="replace")
    found = libtext.pairs(by_name, threshold=args.threshold)
    if found:
        print(f"{len(found)} near-duplicate pair(s) at or above {args.threshold:.2f}:")
        for row in found:
            print(f"  {row['a']} ~ {row['b']}: similarity {row['score']:.2f}, "
                  f"containment {row['containment']:.2f}")
        if not args.apply:
            print("Run again with --apply to append the smaller file's unique paragraphs to the "
                  f"larger file and remove it; the audit line lands in {NOTES_DIR}/{MERGES_NAME}.")
    else:
        print(f"No note pair at or above {args.threshold:.2f} among {len(by_name)} file(s) "
              f"up to {args.max_file_kb} KiB.")
    # A chronology stays out of every comparison, so it is named even when other pairs matched.
    if skipped:
        print("Left alone as historical records: "
              + ", ".join(f"{name} ({size / 1024.0:.0f} KiB)" for name, size in skipped))
    if not found or not args.apply:
        return 0
    merged = set()
    merges_path = g / NOTES_DIR / MERGES_NAME
    audit = []
    for row in found:
        left, right = row["a"], row["b"]
        if left in merged or right in merged:
            continue
        left_path, right_path = g / NOTES_DIR / left, g / NOTES_DIR / right
        if left_path.stat().st_size >= right_path.stat().st_size:
            base, extra = left_path, right_path
        else:
            base, extra = right_path, left_path
        base_text = base.read_text(encoding="utf-8", errors="replace")
        extra_text = extra.read_text(encoding="utf-8", errors="replace")
        fresh = libtext.merge_unique(base_text, extra_text)
        body = ("\n\n".join(fresh) if fresh
                else "The base file already stated this content; the original was removed.")
        merged_text = (base_text.rstrip()
                       + f"\n\n## Merged from {extra.name} "
                         f"({datetime.now(timezone.utc).strftime('%Y-%m-%d')})\n\n"
                       + body + "\n")
        base.write_text(merged_text, encoding="utf-8")
        extra.unlink()
        merged.update({base.name, extra.name})
        audit.append(f"- {now()}: merged {extra.name} into {base.name} "
                     f"(similarity {row['score']:.2f}, {len(fresh)} paragraph(s) kept).")
        print(f"  merged {extra.name} into {base.name} ({len(fresh)} paragraph(s) kept)")
    if audit:
        header = "" if merges_path.exists() else (
            f"# Merges\n\nOne line per file `consolidate` folded into another. The content is in "
            f"the target file; this line is the audit trail.\n\n")
        with merges_path.open("a", encoding="utf-8") as handle:
            handle.write(header + "\n".join(audit) + "\n")
        print(f"[SUCCESS] {len(audit)} file(s) condensed; audit in "
              f"{GOV_DIR}/{NOTES_DIR}/{MERGES_NAME}.")
    return 0


def validate(root):
    all_items=[]
    for k in ["requirements","problems","proposals","criticisms"]: all_items.extend(load_json_list(root, k))
    titles={}; ids={}; ok=True
    for it in all_items:
        nt=norm(it['title'])
        if nt in titles:
            print(f"[DUPLICATE TITLE] {it['id']} and {titles[nt]}")
            ok=False
        titles[nt]=it['id']
        if it['id'] in ids:
            print(f"[DUPLICATE ID] {it['id']}")
            ok=False
        ids[it['id']]=1
    # The open lists cannot show an ID that was closed and handed out again,
    # because closing deletes it; only the append-only log can.
    open_ids={i.upper() for i in ids}
    allocations=ledger_allocations(root)
    for item_id, uses in sorted(allocations.items()):
        if len(uses)<2: continue
        ok=False
        print(f"[RECYCLED ID] {item_id} was allocated {len(uses)} times: "
              + "; ".join(f"{t} {title!r}" for t,title in uses))
        if item_id in open_ids:
            print(f"[OPEN VS HISTORY] {item_id} is open now under an ID that earlier items already used")
    for item_id in sorted(open_ids-set(allocations)):
        # An item that never passed through `add_item` has no allocation record,
        # so once it is gone the high-water mark forgets its number entirely.
        ok=False
        print(f"[UNLOGGED ID] {item_id} is open with no allocation record in the ledger")
    if ok: print(f"[VALID] Clean state - {len(all_items)} total items.")
    return 0 if ok else 1

def interactive_init(default_root):
    """Ask for the project folder, then create or complete its governance.

    Running the script with no command is how it is used outside a terminal started in the
    project, so the folder is the one thing the caller must supply.
    """
    default = Path(default_root).resolve()
    try:
        answer = input(f"Project folder to create or repair governance in [{default}]: ")
    except EOFError:
        answer = ""
    answer = answer.strip()
    if len(answer) >= 2 and answer[0] == answer[-1] and answer[0] in "\"'":
        answer = answer[1:-1].strip()
    root = Path(answer).expanduser().resolve() if answer else default
    if not root.is_dir():
        raise GovernanceError(f"{root} is not an existing directory; enter an existing project "
                              f"folder, or press Enter to use {default}.")
    print(f"[TARGET] {root}")
    return init_project(root)

def main():
    import argparse
    p=argparse.ArgumentParser(prog="project_governance_bootstrap.py",
                              description="Governance ledger/map tool (NOT agent-team dispatcher).")
    p.add_argument("--root", default=".", help="Target project root path")
    sub=p.add_subparsers(dest="cmd", required=False)
    i=sub.add_parser("init", help="Governance init/repair: create or update governance files (safe re-run)")
    i.add_argument("--no-agent-team", action="store_true",
                   help="create only the governance files, without the agent-team folder")
    i.add_argument("--team-source", default=None, metavar="FOLDER",
                   help="folder holding agent_dispatch.py to install (default: search beside this tool)")
    a=sub.add_parser("new", help="Add new governance ledger item")
    a.add_argument("kind", choices=["requirement","problem","proposal","criticism"])
    a.add_argument("title")
    a.add_argument("--desc", default="")
    d=sub.add_parser("done", help="Complete and remove governance item")
    d.add_argument("id")
    pr=sub.add_parser("promote", help="Promote item to requirement")
    pr.add_argument("old_id")
    pr.add_argument("new_title")
    sub.add_parser("status", help="Show governance ledger/map status")
    sub.add_parser("validate", help="Check governance ledger integrity")
    sub.add_parser("map", help="Refresh repository PROJECT_MAP.md")
    co=sub.add_parser("consolidate", help="Find near-duplicate notes and merge the smaller into the larger")
    co.add_argument("--apply", action="store_true", help="perform the merge; without it only list")
    co.add_argument("--threshold", type=float, default=0.55,
                    help="shingle-similarity bar for 'the same note twice' (default 0.55)")
    co.add_argument("--max-file-kb", type=int, default=128, dest="max_file_kb",
                    help="files above this size are chronological records and are left alone (default 128)")
    args=p.parse_args()
    
    root=Path(args.root).resolve()
    try:
        if args.cmd is None:
            return interactive_init(root)
        if args.cmd=="init":
            return init_project(root, agent_team=not args.no_agent_team,
                                team_source=args.team_source)
        # Every other command acts on the ledger that holds the ID history, wherever in this
        # repository it lives - see `resolve_root`.
        ledger_root=resolve_root(root)
        if ledger_root!=root:
            print(f"[LEDGER] using {ledger_root} (resolved by walking up from {root})", file=sys.stderr)
        root=ledger_root
        if args.cmd=="new": return add_item(root, args.kind, args.title, args.desc)
        if args.cmd=="done": return done_item(root, args.id)
        if args.cmd=="promote": return promote_item(root, args.old_id, args.new_title)
        if args.cmd=="status": return status(root)
        if args.cmd=="validate": return validate(root)
        if args.cmd=="map": return map_cmd(root)
        if args.cmd=="consolidate": return consolidate_cmd(root, args)
    except GovernanceError as exc:
        print(f"[ERROR] {exc}", file=sys.stderr)
        return 2

if __name__=="__main__":
    sys.exit(main())

