#!/usr/bin/env python3
"""Background dispatcher for a manager-neutral multi-agent team.

The lead agent - Qoder, OpenCode or Kilo - controls the work: it turns a request
into bounded tasks, starts workers in the background, keeps coordinating, and
later reads status/report and merges each worker's diff. Routine work that needs
no judgement runs as a local routine instead of spending an AI call.

Python standard library only. Run from the project root:
  python .project-governance/agent-team/agent_dispatch.py init
  python .project-governance/agent-team/agent_dispatch.py doctor [--probe]
  python .project-governance/agent-team/agent_dispatch.py start --prompt "bounded task"
  python .project-governance/agent-team/agent_dispatch.py status [JOB_ID]
  python .project-governance/agent-team/agent_dispatch.py collect JOB_ID [--diff]
  python .project-governance/agent-team/agent_dispatch.py clean [--apply]      # or: clean JOB_ID
  python .project-governance/agent-team/agent_dispatch.py stop JOB_ID
  python .project-governance/agent-team/agent_dispatch.py routine --list
  python .project-governance/agent-team/agent_dispatch.py routine <name>

`--worktree` runs an editing worker in its own git worktree, so workers edit in
parallel without overlapping files. The worktree starts from a tree snapshot of
the lead's current work (pending tracked changes and untracked files included,
ignored files such as `target/` excluded), and `collect` shows only the worker's
own diff plus the exact `git apply` command for it.
"""

import argparse
import datetime as dt
import json
import os
import pathlib
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import uuid

# A Windows console can default to a legacy code page; a worker that prints
# emoji must not crash the collector.
for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except (AttributeError, ValueError):
        pass


TOOL_DIR = pathlib.Path(__file__).resolve().parent

# The local extension library (agent_team_lib) carries the text and model helpers this file
# keeps out of itself: similarity/summarization for the governance tool, and model fallback.
# A folder copied without the package still dispatches with its one configured model.
sys.path.insert(0, str(TOOL_DIR))
try:
    from agent_team_lib import models as engine_helpers
except ImportError:  # pragma: no cover - exercised by the repair test, not normal use
    engine_helpers = None


def find_project_root():
    cwd = pathlib.Path.cwd().resolve()
    candidates = [cwd] + list(TOOL_DIR.parents) + list(cwd.parents)
    seen = set()
    for candidate in candidates:
        if candidate in seen:
            continue
        seen.add(candidate)
        if (candidate / ".project-governance" / "SYSTEM_PROMPT.md").is_file():
            return candidate
    if TOOL_DIR.parent.name == ".project-governance":
        return TOOL_DIR.parent.parent
    for candidate in candidates:
        if (candidate / ".git").exists():
            return candidate
    return cwd


ROOT = find_project_root()
JOBS = TOOL_DIR / "jobs"
ROUTINE_LOGS = TOOL_DIR / "routine"
ROUTINE_LOG_KEEP = 5
CONSULTS = TOOL_DIR / "consults"
CONFIG = TOOL_DIR / "dispatcher.json"
GOVERNANCE = ".project-governance/SYSTEM_PROMPT.md"
# Worktrees live beside the repository, not inside it, so no gate or search sees them.
WORKTREES = ROOT.parent / ".governance-worktrees" / ROOT.name

DEFAULT_CONFIG = {
    "maxConcurrent": 3,
    "routines": {},
    "consult": {
        "chair": "architect",
        "roles": {
            "architect": {
                "engine": "", "model": "",
                "brief": "Design the approach that fits this code and these constraints best."
            },
            "critic": {
                "engine": "", "model": "",
                "brief": "Attack the obvious plan: name its failure modes, hidden costs and missing evidence."
            }
        }
    },
    "engines": {
        "qoder": {
            "type": "qoder", "bin": "qoder", "model": "", "timeoutSec": 1200,
            "maxTurns": 40, "permissionMode": "accept_edits"
        },
        "opencode": {
            "type": "opencode", "bin": "opencode-cli", "model": "opencode/deepseek-v4.1-flash-free",
            "models": [], "timeoutSec": 1200,
            "autoApprove": True
        },
        "kilo": {
            "type": "kilo", "bin": "kilo", "model": "", "timeoutSec": 1200,
            "autoApprove": True
        }
    }
}

def now_iso():
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def atomic_json(path, payload):
    path.parent.mkdir(parents=True, exist_ok=True)
    # A fixed temporary name lets two writers replace each other's partial file.
    tmp = path.with_name(path.name + ".%d.%s.tmp" % (os.getpid(), uuid.uuid4().hex[:8]))
    tmp.write_text(json.dumps(payload, ensure_ascii=False, indent=2), encoding="utf-8")
    # On Windows a reader holding the destination open makes os.replace fail with
    # PermissionError; a short retry keeps the writer's record instead of losing it.
    for attempt in range(50):
        try:
            os.replace(str(tmp), str(path))
            return
        except PermissionError:
            if attempt == 49:
                tmp.unlink(missing_ok=True)
                raise
            time.sleep(0.02)


def read_json(path, default=None):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def load_config():
    if not CONFIG.exists():
        return DEFAULT_CONFIG
    user = read_json(CONFIG, {})
    if not isinstance(user, dict):
        # dispatcher.json is hand-edited; a JSON array must be named as such, not crash
        # every command with an AttributeError from the merge below.
        raise ValueError("%s must hold a JSON object, not %s; fix or remove it."
                         % (CONFIG, type(user).__name__))
    merged = json.loads(json.dumps(DEFAULT_CONFIG))
    for key, value in user.get("engines", {}).items():
        merged["engines"].setdefault(key, {}).update(value)
    merged["maxConcurrent"] = int(user.get("maxConcurrent", merged["maxConcurrent"]))
    if isinstance(user.get("routines"), dict):
        # A project's checks are its own commands, so the config replaces the empty default
        # rather than inheriting presets written for some other project.
        merged["routines"] = user["routines"]
    consult = user.get("consult")
    if isinstance(consult, dict):
        if isinstance(consult.get("roles"), dict):
            # A project's participants are its own choice, like its routines: the map replaces
            # the defaults instead of inheriting roles written for another project.
            merged["consult"]["roles"] = consult["roles"]
        if consult.get("chair"):
            merged["consult"]["chair"] = str(consult["chair"])
    return merged


def job_dir(job_id):
    return JOBS / job_id


def status_path(job_id):
    return job_dir(job_id) / "status.json"


TERMINAL_STATES = ("completed", "failed", "timeout", "stopped", "lost")


def update_status(job_id, **values):
    p = status_path(job_id)
    current = read_json(p, {})
    if current.get("state") in TERMINAL_STATES and not values.get("force"):
        # A late write must not turn a finished job back into a running one.
        values.pop("state", None)
    values.pop("force", None)
    current.update(values)
    current["updatedAt"] = now_iso()
    atomic_json(p, current)
    return current


def build_worker_prompt(task, job_id, scope, worktree=None):
    scope_text = scope.strip() if scope else "not specified"
    isolation = (
        "You are the only worker in an isolated git worktree at " + worktree + ".\n"
        "Work only inside it; the lead's tree is untouched until it applies your diff.\n"
        "The worktree starts from a git tree snapshot of the lead's current work: the\n"
        "same tracked blobs, the lead's pending changes already staged, and no ignored\n"
        "files such as `target/`. It is a fresh LF checkout and shares this repository's\n"
        "object database, so `git status` is noisy before you begin; that snapshot is not\n"
        "yours and is not part of your result. Files you did not change must stay as you\n"
        "found them.\n"
    ) if worktree else (
        "You share the lead's working tree with any other active worker. Do not edit "
        "files outside the declared scope.\n"
    )
    return (
        "You are a delegated specialist worker. The current lead agent may be Qoder, OpenCode, or Kilo.\n"
        "Before exploring or changing files, read and follow the authoritative project instructions at "
        + GOVERNANCE + ". If it is missing, report that and do not guess its contents. "
        "Also follow relevant AGENTS.md and .qoder/rules instructions.\n\n"
        "Boundaries: perform only the task below; do not commit, push, publish, delete user data, "
        "or change credentials. Do not broaden scope. Report files changed, checks run, results, "
        "and unresolved risks.\n"
        + isolation +
        "\n"
        "Job ID: " + job_id + "\n"
        "Declared scope: " + scope_text + "\n\n"
        "Task from the current lead agent:\n" + task.strip() + "\n"
    )


def engine_command(engine_name, prompt_path, model_override=None):
    config = load_config()
    if engine_name not in config["engines"]:
        raise ValueError("Unknown engine: %s" % engine_name)
    engine = config["engines"][engine_name]
    binary = engine.get("bin", engine_name)
    found = find_binary(binary)
    if not found:
        raise FileNotFoundError("CLI not found in PATH: %s" % binary)
    # Use the actual path discovered by doctor/PATH, not the unresolved alias.
    # On Windows this matters for .CMD wrappers such as qoder.CMD.
    binary = found

    kind = engine.get("type", engine_name).lower()
    model = model_override or engine.get("model", "")
    task_ref = str(prompt_path.resolve())

    if kind in ("opencode", "kilo"):
        cmd = [binary, "run", "--format", "json"]
        if model:
            cmd += ["--model", model]
        if engine.get("autoApprove", True):
            cmd.append("--auto")
        cmd += ["--file", task_ref, "Read the attached task instructions carefully and complete the bounded task."]
    elif kind == "qoder":
        # Keep the full task in a file attachment. This avoids losing multiline/Unicode
        # instructions when a Windows .CMD launcher passes arguments through cmd.exe.
        cmd = [binary, "--print", "--output-format", "json"]
        if model:
            cmd += ["--model", model]
        cmd += ["--max-turns", str(engine.get("maxTurns", 40)),
                "--permission-mode", engine.get("permissionMode", "accept_edits"),
                "--attachment", task_ref,
                "Read the attached task instructions and complete that bounded task. Return a concise report."]
    else:
        # Any other CLI runs through an argv template in dispatcher.json. {bin} keeps the
        # executable in one place; {prompt} is expanded last, so a task that mentions a
        # placeholder is passed through, not rewritten. A part with an empty value is dropped.
        template = engine.get("template")
        if not template:
            raise ValueError("Unsupported engine type '%s'; configure a template." % kind)
        prompt = prompt_path.read_text(encoding="utf-8")
        substitutions = [("{bin}", binary), ("{promptFile}", task_ref),
                         ("{model}", model), ("{prompt}", prompt)]
        cmd = []
        for part in template:
            text_part = str(part)
            optional = False
            for token, value in substitutions:
                if token in text_part and not value:
                    optional = True
                text_part = text_part.replace(token, value)
            # An optional flag is written as one part (`--model={model}`): with an empty value
            # the whole part goes, never a flag left holding no value.
            if not text_part or (optional and text_part.endswith("=")):
                continue
            cmd.append(text_part)
        if not cmd:
            raise ValueError("Engine '%s' has a template that expands to no command; check its "
                             "placeholders in dispatcher.json." % engine_name)
    return cmd, engine


def find_binary(binary):
    found = shutil.which(str(binary))
    if found:
        return found
    candidate = pathlib.Path(binary)
    if candidate.exists():
        return str(candidate.resolve())
    return None


def engine_models(engine, override=""):
    """Models to try for one engine, in order; an empty list means the CLI's own default.

    Without the extension library this is still the one model the config names, so an old
    team folder degrades to the old behaviour instead of failing to start.
    """
    if engine_helpers is not None:
        return engine_helpers.candidates(engine, override)
    value = str(override or engine.get("model") or "").strip()
    return [value] if value else []


def model_unavailable(text):
    """The diagnostic when the output blames a retired model, otherwise None."""
    return engine_helpers.unavailable_hint(text) if engine_helpers is not None else None


# A CLI on PATH is not proof it can run headlessly: a build can be installed, logged in and
# still refuse every non-interactive run. `doctor --probe` is the check that answers this; the
# table turns the signature such a build prints into the action that unblocks the lead.
KNOWN_ENGINE_FAILURES = {
    "sdk_worker_removed": (
        "the Qoder CLI refused the headless run: this build no longer supports SDK worker sessions. "
        "Use an engine whose `doctor --probe` says WORKER OK, or pin a build that answers (for Qoder, "
        "1.1.80 or earlier) as engines.qoder.bin in dispatcher.json."
    ),
}
PROBE_TIMEOUT_SEC = 240
PROBE_PROMPT = "Reply with the single word READY. Do not read, create or change any file."


def known_failure(text):
    for marker, message in KNOWN_ENGINE_FAILURES.items():
        if marker in (text or ""):
            return message
    return None


def probe_engine(name, engine):
    """Run one tiny prompt through the engine's real worker command line.

    Returns (ok, detail). Presence on PATH proves only that the CLI exists; this proves the
    engine accepts a non-interactive run and produces an answer. When the configured model is
    why it cannot answer, the next configured model is tried, the same way a worker does;
    the detail names the model that answered.
    """
    directory = pathlib.Path(tempfile.mkdtemp(prefix="governance-probe-"))
    started = time.monotonic()
    try:
        task = directory / "prompt.md"
        task.write_text(PROBE_PROMPT + "\n", encoding="utf-8")
        models = engine_models(engine) or [""]
        last = "no model produced an answer"
        for index, model in enumerate(models):
            cmd, chosen = engine_command(name, task, model or None)
            timeout = min(int(chosen.get("timeoutSec", PROBE_TIMEOUT_SEC) or PROBE_TIMEOUT_SEC),
                          PROBE_TIMEOUT_SEC)
            use_shell = requires_windows_shell(cmd[0])
            if os.name == "nt":
                proc = subprocess.Popen(cmd, cwd=str(ROOT), stdin=subprocess.DEVNULL,
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                        encoding="utf-8", errors="replace", shell=use_shell,
                                        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP)
            else:
                proc = subprocess.Popen(cmd, cwd=str(ROOT), stdin=subprocess.DEVNULL,
                                        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                        encoding="utf-8", errors="replace", shell=use_shell,
                                        start_new_session=True)
            try:
                answer, error = proc.communicate(timeout=timeout)
            except subprocess.TimeoutExpired:
                kill_tree(proc.pid)
                proc.communicate()
                return False, "no answer within %d s%s" % (timeout, " (model %s)" % model if model else "")
            diagnostics = (answer or "") + "\n" + (error or "")
            failure = known_failure(diagnostics)
            if failure:
                return False, failure
            if proc.returncode == 0 and (answer or "").strip():
                used = " with model %s" % model if index else ""
                return True, "answered in %.0f s%s" % (time.monotonic() - started, used)
            if proc.returncode != 0:
                first = next((line.strip() for line in (error or "").splitlines() if line.strip()), "")
                last = "exit %d%s" % (proc.returncode, ": " + first if first else "")
            else:
                last = "exit 0 with an empty answer"
            hint = model_unavailable(diagnostics)
            if hint and index + 1 < len(models):
                continue
            return False, last
        return False, last
    finally:
        shutil.rmtree(directory, ignore_errors=True)


def requires_windows_shell(executable, platform=None):
    platform = platform or os.name
    suffix = pathlib.PureWindowsPath(str(executable)).suffix.lower()
    return platform == "nt" and suffix in (".cmd", ".bat")


# The worktree is an LF checkout and every worktree-side git call runs without
# line-ending conversion. The base tree is captured from the lead with normal
# filters, so untouched files keep exactly the blobs HEAD holds and a worker's
# diff contains only the worker's changes. A `git apply` of that diff into the
# lead's CRLF working tree keeps the lead's line endings, new lines included.
NO_EOL = {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.autocrlf", "GIT_CONFIG_VALUE_0": "false"}


def git_env(no_eol=False):
    if not no_eol:
        return None
    env = os.environ.copy()
    env.update(NO_EOL)
    return env


def run_git(args, cwd, no_eol=False):
    return subprocess.run(["git"] + args, cwd=str(cwd), capture_output=True, text=True,
                          encoding="utf-8", errors="replace", check=False, env=git_env(no_eol))


def capture_tree(base_sha):
    """Record the lead's current working tree as a git tree object, uncommitted work included.

    A private index keeps the lead's own index untouched. The normal filters run,
    so the captured blobs are the ones this repository would commit, not a raw
    copy of the disk with whatever line endings a checkout happened to produce.
    """
    fd, index_path = tempfile.mkstemp(prefix="governance-seed-", suffix=".index")
    os.close(fd)
    os.remove(index_path)
    env = os.environ.copy()
    env["GIT_INDEX_FILE"] = index_path
    try:
        for args in (["read-tree", base_sha], ["add", "-A"]):
            result = subprocess.run(["git"] + args, cwd=str(ROOT), capture_output=True, text=True,
                                    encoding="utf-8", errors="replace", env=env, check=False)
            if result.returncode != 0:
                raise RuntimeError("could not capture the lead's tree (%s): %s"
                                   % (" ".join(args), (result.stderr or result.stdout).strip()))
        written = subprocess.run(["git", "write-tree"], cwd=str(ROOT), capture_output=True, text=True,
                                 encoding="utf-8", errors="replace", env=env, check=False)
        if written.returncode != 0:
            raise RuntimeError("could not snapshot the lead's tree: " + (written.stderr or written.stdout).strip())
        return written.stdout.strip()
    finally:
        for leftover in (index_path, index_path + ".lock"):
            try:
                os.remove(leftover)
            except OSError:
                pass


def create_worktree(job_id, base):
    """Create a worktree that starts from the lead's current tree.

    `baseTree` is the pre-worker snapshot, so every later diff shows the worker's
    changes alone. A commit made by the worker carries the base revision and is
    visible in that diff too.
    """
    resolved = run_git(["rev-parse", "--verify", base + "^{commit}"], ROOT, no_eol=True)
    if resolved.returncode != 0:
        raise ValueError("Unknown base revision '%s': %s" % (base, (resolved.stderr or resolved.stdout).strip()))
    base_sha = resolved.stdout.strip()
    base_tree = capture_tree(base_sha)

    WORKTREES.mkdir(parents=True, exist_ok=True)
    path = WORKTREES / job_id
    added = run_git(["worktree", "add", "--detach", str(path), base_sha], ROOT, no_eol=True)
    if added.returncode != 0:
        raise RuntimeError("git worktree add failed: " + (added.stderr or added.stdout).strip())

    loaded = run_git(["read-tree", "--reset", "-u", base_tree], path, no_eol=True)
    if loaded.returncode != 0:
        run_git(["worktree", "remove", "--force", str(path)], ROOT, no_eol=True)
        raise RuntimeError("could not load the lead's tree into the worktree: "
                           + (loaded.stderr or loaded.stdout).strip())

    carried = run_git(["diff", "--name-status", base_sha, base_tree], ROOT).stdout.strip().splitlines()
    return {"worktree": str(path), "baseRev": base_sha, "baseTree": base_tree, "carried": carried}


def _kernel32():
    import ctypes
    from ctypes import wintypes

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.WaitForSingleObject.restype = wintypes.DWORD
    kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.CloseHandle.restype = wintypes.BOOL
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.GetProcessTimes.restype = wintypes.BOOL
    kernel32.GetProcessTimes.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.FILETIME),
                                         ctypes.POINTER(wintypes.FILETIME),
                                         ctypes.POINTER(wintypes.FILETIME),
                                         ctypes.POINTER(wintypes.FILETIME)]
    return ctypes, wintypes, kernel32


def process_state(pid):
    """Return ("running" | "stopped" | "unknown", creation-token or None).

    `os.kill(pid, 0)` is a POSIX existence probe, but on Windows it is a
    TerminateProcess call with exit code 0, so using it to check on a worker
    would stop that worker instead. Access denied is reported as "unknown"
    rather than "stopped": killing the worktree of a live worker is worse than
    leaving a finished job listed one refresh too long.
    """
    pid = int(pid)
    if os.name != "nt":
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return "stopped", None
        except PermissionError:
            return "unknown", None
        except OSError:
            return "unknown", None
        return "running", None

    ctypes, wintypes, kernel32 = _kernel32()
    SYNCHRONIZE = 0x00100000
    PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
    WAIT_TIMEOUT = 0x00000102
    ERROR_ACCESS_DENIED = 5
    ERROR_INVALID_PARAMETER = 87
    handle = kernel32.OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not handle:
        error = ctypes.get_last_error()
        if error == ERROR_INVALID_PARAMETER:
            return "stopped", None
        if error == ERROR_ACCESS_DENIED:
            return "unknown", None
        return "unknown", None
    try:
        waited = kernel32.WaitForSingleObject(handle, 0)
        if waited != WAIT_TIMEOUT:
            return "stopped", None
        token = None
        created = wintypes.FILETIME()
        exited = wintypes.FILETIME()
        kernel = wintypes.FILETIME()
        user = wintypes.FILETIME()
        ok = kernel32.GetProcessTimes(handle, ctypes.byref(created), ctypes.byref(exited),
                                     ctypes.byref(kernel), ctypes.byref(user))
        if ok:
            token = (created.dwHighDateTime << 32) | created.dwLowDateTime
        return "running", token
    finally:
        kernel32.CloseHandle(handle)


def is_process_running(pid):
    return process_state(pid)[0] == "running"


def same_process(row):
    """True when the recorded pid still names the process this job started.

    Windows reuses process ids; the creation time recorded at start is what
    keeps `stop` from ending an unrelated process tree after a reuse.
    """
    pid = row.get("pid")
    if not pid:
        return False
    state, token = process_state(pid)
    if state != "running":
        return False
    recorded = row.get("pidStart")
    if recorded and token is not None and int(recorded) != token:
        return False
    return True


def kill_tree(pid):
    """End the process and its descendants, returning (success, detail)."""
    pid = int(pid)
    if os.name == "nt":
        result = subprocess.run(["taskkill", "/PID", str(pid), "/T", "/F"],
                                capture_output=True, text=True, encoding="utf-8", errors="replace",
                                check=False)
        return result.returncode == 0, (result.stderr or result.stdout).strip()
    try:
        os.killpg(os.getpgid(pid), signal.SIGTERM)
    except OSError as exc:
        return False, str(exc)
    return True, "SIGTERM"


def wait_gone(pid, seconds):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if process_state(pid)[0] != "running":
            return True
        time.sleep(0.1)
    return process_state(pid)[0] != "running"


def refresh_job_state(row):
    if row.get("state") != "running" or not row.get("pid"):
        return row
    state, token = process_state(row["pid"])
    if state == "unknown":
        return row
    recorded = row.get("pidStart")
    reused = bool(recorded and token is not None and int(recorded) != token)
    if state == "stopped" or reused:
        reason = ("Worker process id now belongs to another process; it was not signalled." if reused
                  else "Worker process is no longer running; inspect worker.log before restarting.")
        # Re-read: a worker that finished while we were checking must keep its result.
        fresh = read_json(status_path(row.get("id", "")), {}) or {}
        if fresh.get("state") == "running":
            return update_status(row["id"], state="lost", finishedAt=now_iso(), error=reason)
        return fresh or row
    return row


def worker_main(job_id):
    directory = job_dir(job_id)
    meta = read_json(directory / "job.json")
    if not meta:
        print("Missing job metadata: " + job_id, file=sys.stderr)
        return 2

    state, token = process_state(os.getpid())
    update_status(job_id, state="running", startedAt=now_iso(), pid=os.getpid(),
                  pidStart=str(token) if token else "")
    result_path = directory / "result.txt"
    stderr_path = directory / "stderr.txt"
    cwd = meta.get("worktree") or str(ROOT)
    cmd = []
    try:
        cmd, engine = engine_command(meta["engine"], directory / "prompt.md", meta.get("model"))
        timeout = int(engine.get("timeoutSec", 1200))
        # The configured model, then its configured fallbacks. A CLI whose model was retired
        # says so; that answer alone moves the job to the next model, and the attempt list
        # keeps what each one said. A task failure is never retried on another model.
        models = engine_models(engine, meta.get("model")) or [""]
        attempts = []
        selected = models[0]
        returncode = 0
        semantic_error = None
        use_shell = False
        for index, model in enumerate(models):
            selected = model
            cmd, _chosen = engine_command(meta["engine"], directory / "prompt.md", model or None)
            update_status(job_id, model=model or meta.get("model", ""))
            # Windows .CMD/.BAT launchers (such as qoder.CMD) must be invoked through cmd.exe.
            # Keep normal .EXE programs on the direct, shell-free path.
            use_shell = requires_windows_shell(cmd[0])
            with result_path.open("w", encoding="utf-8", errors="replace") as out, \
                 stderr_path.open("w", encoding="utf-8", errors="replace") as err:
                if os.name == "nt":
                    proc = subprocess.Popen(cmd, cwd=cwd, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                            creationflags=subprocess.CREATE_NEW_PROCESS_GROUP, shell=use_shell)
                else:
                    proc = subprocess.Popen(cmd, cwd=cwd, stdin=subprocess.DEVNULL, stdout=out, stderr=err,
                                            start_new_session=True, shell=use_shell)
                try:
                    returncode = proc.wait(timeout=timeout)
                except subprocess.TimeoutExpired:
                    # The engine may be a grandchild (cmd.exe -> node); kill the tree,
                    # not just the launcher, or it keeps working after its record says timeout.
                    killed, detail = kill_tree(proc.pid)
                    wait_gone(proc.pid, 5)
                    update_status(job_id, state="timeout", finishedAt=now_iso(),
                                  error="Worker exceeded its %d s timeout; kill=%s (%s)." % (timeout, killed, detail),
                                  resultFile=str(result_path), stderrFile=str(stderr_path), cwd=cwd,
                                  model=model or meta.get("model", ""),
                                  modelAttempts=attempts + [{"model": model or "(default)",
                                                             "exit": "timeout"}])
                    return 124
            semantic_error = None
            captured = ""
            if result_path.exists():
                captured = result_path.read_text(encoding="utf-8", errors="replace")
            if meta["engine"] == "qoder" and "No task was included in this message" in captured:
                semantic_error = "Qoder returned without receiving the task prompt; the task file is attached for this run."
            diagnostics = captured
            if stderr_path.exists():
                diagnostics += "\n" + stderr_path.read_text(encoding="utf-8", errors="replace")
            if semantic_error is None:
                semantic_error = known_failure(diagnostics)
            hint = model_unavailable(diagnostics) if (returncode != 0 or semantic_error) else None
            attempts.append({"model": model or "(default)", "exit": returncode,
                             "unavailable": hint or "",
                             "detail": " ".join(diagnostics.split())[:300]})
            if hint and index + 1 < len(models):
                continue
            break
        state = "completed" if returncode == 0 and not semantic_error else "failed"
        update_status(job_id, state=state, finishedAt=now_iso(), exitCode=returncode,
                      resultFile=str(result_path), stderrFile=str(stderr_path), command=cmd,
                      windowsBatchShell=use_shell, error=semantic_error, cwd=cwd,
                      model=selected or meta.get("model", ""), modelAttempts=attempts)
        return 0 if state == "completed" else (returncode or 1)
    except Exception as exc:
        update_status(job_id, state="failed", finishedAt=now_iso(), error="%s: %s" % (type(exc).__name__, exc),
                      resultFile=str(result_path), stderrFile=str(stderr_path), command=cmd, cwd=cwd)
        return 1


HANDOFF_TEMPLATE = """# Team handoff

Current state only. Rewrite it after each milestone; history and evidence belong in the
project's register and ledger, not here.

## Now
- Goal:
- Governing prompt: .project-governance/SYSTEM_PROMPT.md
- Last verified: (command -> result)

## Running jobs
- none (otherwise: job id, engine, scope, worktree path)

## Open work
- (item - blocker or next step)

## Next command
- python -B .project-governance/agent-team/agent_dispatch.py status
"""


def command_init(_args):
    JOBS.mkdir(parents=True, exist_ok=True)
    if not CONFIG.exists():
        atomic_json(CONFIG, DEFAULT_CONFIG)
        print("Created %s" % CONFIG.relative_to(ROOT))
    else:
        print("Config already exists: %s" % CONFIG.relative_to(ROOT))
    handoff = TOOL_DIR / "HANDOFF.md"
    if not handoff.exists():
        handoff.write_text(HANDOFF_TEMPLATE, encoding="utf-8")
        print("Created %s" % handoff.relative_to(ROOT))
    script = script_path()
    print("Edit engine bin/model values in dispatcher.json, then run: python %s doctor" % script)


def command_doctor(args):
    cfg = load_config()
    print("Project: %s" % ROOT)
    print("Governance: %s" % ("found" if (ROOT / GOVERNANCE).is_file() else "NOT FOUND: " + GOVERNANCE))
    print("Extension library: %s" % (
        "agent_team_lib (model fallback and text summaries)"
        if engine_helpers is not None else
        "MISSING - reinstall the team with `init`; only the single configured model is tried"))
    available = []
    for name, engine in cfg["engines"].items():
        binary = engine.get("bin", name)
        found = find_binary(binary)
        models = engine_models(engine)
        label = ""
        if models:
            label = " [model: %s]" % models[0]
            if len(models) > 1:
                label += " [fallbacks: %s]" % ", ".join(models[1:])
        print("%s  %s -> %s%s" % ("OK" if found else "MISSING", name, found or binary, label))
        if found:
            available.append(name)
    print("Available engines: %s" % (", ".join(available) if available else "none"))
    print("Missing engines are optional; use any available engine. No need to install all three.")
    if not getattr(args, "probe", False):
        return
    if not available:
        print("\nNothing to probe: no engine CLI is installed.")
        return
    print("\nWorker probe: one tiny model call per installed engine. Presence on PATH is not proof.")
    healthy = []
    for name in available:
        ok, detail = probe_engine(name, cfg["engines"][name])
        print("%s  %s: %s" % ("WORKER OK" if ok else "WORKER FAILED", name, detail))
        if ok:
            healthy.append(name)
    print("\nUse for `start`: %s" % (", ".join(healthy) if healthy else
                                     "no installed engine answered a headless run; see the lines above."))


def command_set_model(args):
    """Choose an engine's model and its fallbacks in dispatcher.json, atomically."""
    config = load_config()
    if getattr(args, "list", False):
        for name, engine in config["engines"].items():
            models = engine_models(engine)
            print("%s: model=%s fallbacks=[%s]"
                  % (name, engine.get("model") or "(CLI default)",
                     ", ".join(models[1:]) if len(models) > 1 else ""))
        return 0
    name = (args.engine or "").strip()
    model = (args.model or "").strip()
    if not name or not model:
        raise ValueError("give an engine and a model, or `set-model --list`. Example: "
                         "`set-model opencode <free-model> --fallbacks <another-free-model>`.")
    if name not in config["engines"]:
        raise ValueError("Unknown engine '%s'. Known: %s" % (name, ", ".join(config["engines"])))
    if CONFIG.exists():
        raw = read_json(CONFIG)
        if not isinstance(raw, dict):
            raise ValueError("%s is not valid JSON; fix or remove it before changing a model." % CONFIG)
    else:
        raw = json.loads(json.dumps(DEFAULT_CONFIG))
    entry = raw.setdefault("engines", {}).setdefault(name, {})
    entry["model"] = model
    if getattr(args, "clear_fallbacks", False):
        entry["models"] = []
    elif getattr(args, "fallbacks", None) is not None:
        entry["models"] = [part.strip() for part in args.fallbacks.split(",") if part.strip()]
    atomic_json(CONFIG, raw)
    merged = load_config()
    ordered = engine_models(merged["engines"][name])
    print("Set %s.model = %s" % (name, model))
    print("Candidates in order: %s" % (", ".join(ordered) or "(CLI default)"))
    print("A worker whose model stops existing tries the next candidate; `doctor --probe` proves "
          "which one answers.")
    return 0


def choose_engine(config, requested=""):
    """The engine to run: the requested one, or the first installed one.

    The order matters: opencode's run mode is built for headless use, while a Qoder or Kilo CLI
    can be installed and still refuse a non-interactive run. `doctor --probe` names the ones that
    answer; this only removes the need to pass a flag for the common case.
    """
    if requested:
        return requested
    preferred = ("opencode", "qoder", "kilo")
    for name in preferred:
        engine = config["engines"].get(name)
        if engine and find_binary(engine.get("bin", name)):
            return name
    # An engine this tool does not know still counts once it is configured and installed.
    for name, engine in config["engines"].items():
        if name not in preferred and find_binary(engine.get("bin", name)):
            return name
    raise ValueError("No worker CLI is installed (looked for opencode, qoder, kilo and every other "
                     "configured engine). Install one, set engines.<name>.bin in dispatcher.json, or run "
                     "`doctor` to see the configured engines.")


def is_git_worktree():
    result = run_git(["rev-parse", "--is-inside-work-tree"], ROOT, no_eol=True)
    return result.returncode == 0 and result.stdout.strip() == "true"


def start_job(task, engine_name="", model="", scope="", worktree=None, base="HEAD", tags=None):
    """Launch one background worker and return (job_id, chosen engine, tree).

    This is the single launch path. `start` adds the console report; `consult` reuses it so a
    participant gets the same engine validation, concurrency check, worktree seed and rollback.
    """
    task = task.strip()
    if not task:
        raise ValueError("--prompt cannot be empty")
    config = load_config()
    engine_name = choose_engine(config, engine_name or "")
    if engine_name not in config["engines"]:
        raise ValueError("Unknown engine '%s'. Known: %s" % (engine_name, ", ".join(config["engines"])))
    binary = config["engines"][engine_name].get("bin", engine_name)
    if not find_binary(binary):
        raise ValueError("Engine '%s' is not installed (CLI '%s' not found in PATH). Run `doctor` and use an "
                         "available engine." % (engine_name, binary))

    active = [refresh_job_state(row) for row in iter_jobs()]
    active = [row for row in active if row.get("state") in ("queued", "running")]
    limit = max(1, int(config.get("maxConcurrent", 3)))
    if len(active) >= limit:
        raise ValueError("Concurrency limit reached (%d). Check `status`, collect a finished job, or change maxConcurrent in dispatcher.json." % limit)

    JOBS.mkdir(parents=True, exist_ok=True)
    job_id = dt.datetime.now().strftime("%Y%m%d-%H%M%S") + "-" + uuid.uuid4().hex[:6]
    directory = job_dir(job_id)
    directory.mkdir(parents=True, exist_ok=False)
    if worktree is None:
        worktree = is_git_worktree()
    tree = {}
    try:
        tree = create_worktree(job_id, base) if worktree else {}
        prompt = build_worker_prompt(task, job_id, scope or "", tree.get("worktree"))
        (directory / "prompt.md").write_text(prompt, encoding="utf-8")
        metadata = {
            "id": job_id, "engine": engine_name, "model": model or "", "scope": scope or "",
            "createdAt": now_iso(), "project": str(ROOT), "promptFile": str(directory / "prompt.md"),
            "worktree": tree.get("worktree", ""), "baseRev": tree.get("baseRev", ""),
            "baseTree": tree.get("baseTree", ""), "carried": tree.get("carried", []),
            "tags": tags or {}
        }
        atomic_json(directory / "job.json", metadata)
        atomic_json(status_path(job_id), {"id": job_id, "engine": engine_name, "state": "queued", "createdAt": metadata["createdAt"]})

        log_handle = (directory / "worker.log").open("ab")
        child_args = [sys.executable, str(pathlib.Path(__file__).resolve()), "__worker", job_id]
        kwargs = {"cwd": str(ROOT), "stdin": subprocess.DEVNULL, "stdout": log_handle, "stderr": subprocess.STDOUT}
        if os.name == "nt":
            kwargs["creationflags"] = subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP
            kwargs["close_fds"] = True
        else:
            kwargs["start_new_session"] = True
            kwargs["close_fds"] = True
        child = subprocess.Popen(child_args, **kwargs)
        log_handle.close()
        update_status(job_id, pid=child.pid)
    except Exception:
        # A job that never started must not leave a worktree no record can clean.
        if tree.get("worktree"):
            run_git(["worktree", "remove", "--force", tree["worktree"]], ROOT, no_eol=True)
            run_git(["worktree", "prune"], ROOT, no_eol=True)
        shutil.rmtree(directory, ignore_errors=True)
        raise
    return job_id, engine_name, tree


def command_start(args):
    job_id, engine_name, tree = start_job(
        args.prompt, args.engine or "", args.model or "", args.scope or "",
        args.worktree, args.base, None)
    print("Started background job %s (%s%s). It runs while the lead keeps working."
          % (job_id, engine_name, "" if args.engine else ", auto-selected"))
    if args.scope:
        print("Scope: %s" % args.scope)
    if tree.get("worktree"):
        print("Worktree: %s (its own checkout; this tree is untouched)" % tree["worktree"])
        print("Seeded with %d change(s) from this tree." % len(tree.get("carried") or []))
    else:
        print("In place: the worker edits this tree directly, so give it a task that stays in its scope.")
    script = script_path()
    print("Next: python %s status %s" % (script, job_id))
    print("Result: python %s collect %s" % (script, job_id))


def iter_jobs():
    if not JOBS.exists():
        return []
    rows = []
    for p in JOBS.glob("*/status.json"):
        row = read_json(p)
        if row:
            rows.append(row)
    return sorted(rows, key=lambda row: row.get("createdAt", ""), reverse=True)


def suggested_engine(config):
    """An engine CLI that is actually installed, so the hint runs as printed.

    opencode comes first because a Qoder or Kilo CLI can be installed and still refuse a
    headless run; `doctor --probe` names the ones that answer.
    """
    present = [name for name, engine in config["engines"].items() if find_binary(engine.get("bin", name))]
    for preferred in ("opencode", "qoder", "kilo"):
        if preferred in present:
            return preferred
    if present:
        return present[0]
    return "<engine>"


def command_status(args):
    rows = iter_jobs()
    if args.job_id:
        rows = [row for row in rows if row.get("id") == args.job_id]
        if not rows:
            raise ValueError("Unknown job ID: " + args.job_id)
    if not rows:
        script = script_path()
        print("No jobs yet. Start one with: python %s start --engine %s --prompt \"...\""
              % (script, suggested_engine(load_config())))
        return
    for row in rows:
        row = refresh_job_state(row)
        meta = read_json(job_dir(row.get("id", "")) / "job.json", {}) or {}
        isolation = " wt" if meta.get("worktree") else ""
        print("{id}  {state:10} {engine:10} created={createdAt} exit={exitCode}{iso}".format(
            id=row.get("id", "?"), state=row.get("state", "?"), engine=row.get("engine", "?"),
            createdAt=row.get("createdAt", "?"), exitCode=row.get("exitCode", "-"), iso=isolation))
        tags = meta.get("tags") or {}
        if tags.get("consult"):
            print("  consult: %s (role: %s)" % (tags["consult"], tags.get("role", "?")))
        if row.get("error"):
            print("  error: " + row["error"])
        state = row.get("state", "?")
        if state in ("queued", "running"):
            print("  next: wait, or `stop %s`" % row.get("id", ""))
        elif state == "completed":
            print("  next: `collect %s`, then `clean %s` once its diff is applied"
                  % (row.get("id", ""), row.get("id", "")))
        else:
            print("  next: `collect %s` for the reason" % row.get("id", ""))


def worktree_changes(meta):
    worktree = pathlib.Path(meta.get("worktree") or "")
    base_tree = meta.get("baseTree") or meta.get("baseRev")
    if not meta.get("worktree") or not worktree.is_dir() or not base_tree:
        return []
    # The base tree holds normalized blobs and the worktree is an LF checkout, but
    # a worker's Windows tools may write CRLF; the default filters make both ends
    # comparable, so only real edits are reported.
    names = run_git(["diff", "--name-status", base_tree], worktree).stdout.strip()
    changes = [line for line in names.splitlines() if line.strip()]
    # A tree diff never lists a file the worker has not added, so a brand-new file
    # would read as "nothing to apply" and its only copy could be swept away.
    others = run_git(["ls-files", "--others", "--exclude-standard"], worktree).stdout
    changes += ["A	" + line for line in others.splitlines() if line.strip()]
    return changes


def worktree_report(meta, full_diff):
    worktree = pathlib.Path(meta.get("worktree") or "")
    if not meta.get("worktree") or not worktree.is_dir():
        return
    base_tree = meta.get("baseTree") or meta.get("baseRev")
    head = run_git(["rev-parse", "--short", "HEAD"], worktree, no_eol=True).stdout.strip()
    if head and not meta.get("baseRev", "").startswith(head):
        print("\nWARNING: the worker moved HEAD to %s; the diff below is against the job's base tree, "
              "so committed work is still included." % head)
    staged = run_git(["add", "-N", "."], worktree)
    if staged.returncode != 0:
        print("\nWARNING: could not mark untracked files for the diff (%s); new files may be missing."
              % (staged.stderr or staged.stdout).strip())
    print("\n--- WORKTREE %s ---\n" % worktree)
    print("--- CHANGES (relative to the seeded tree) ---\n")
    print("\n".join(worktree_changes(meta)) or "(clean: the worker changed nothing)")
    stat = run_git(["diff", "--stat", base_tree], worktree).stdout.rstrip()
    print("\n--- DIFFSTAT (worker changes only, ignored files excluded) ---\n")
    print(stat or "(empty)")
    if full_diff:
        patch = run_git(["diff", "--binary", base_tree], worktree).stdout.rstrip()
        print("\n--- PATCH ---\n")
        print(patch or "(empty)")
    if stat:
        print("\nApply into the lead's tree with:")
        print("  git -C \"%s\" diff --binary %s | git -C \"%s\" apply --binary"
              % (worktree, base_tree, ROOT))
        print("or review the files listed above and merge by hand.")


def summarize_result(text):
    messages = []
    parsed = 0
    for line in text.splitlines():
        line = line.strip()
        if not line.startswith("{"):
            continue
        try:
            event = json.loads(line)
        except ValueError:
            continue
        parsed += 1
        part = event.get("part") if isinstance(event, dict) else None
        if isinstance(part, dict) and part.get("type") == "text" and part.get("text"):
            messages.append(part["text"].strip())
    return ("\n\n".join(messages), parsed) if parsed and messages else ("", parsed)


def result_message(directory):
    result = directory / "result.txt"
    if not result.exists():
        return ""
    text = result.read_text(encoding="utf-8", errors="replace")
    message, parsed = summarize_result(text)
    if message:
        return message
    # A JSON event stream with no text part is an empty answer, not a plain-text report.
    return "" if parsed else text


def worker_message(directory):
    first = next((line.strip() for line in result_message(directory).splitlines() if line.strip()), "")
    return first[:200]


def command_collect(args):
    row = read_json(status_path(args.job_id))
    if not row:
        raise ValueError("Unknown job ID: " + args.job_id)
    if row.get("state") in ("queued", "running"):
        print("Job is still %s; the current lead can continue other tasks and collect later." % row["state"])
        return
    directory = job_dir(args.job_id)
    meta = read_json(directory / "job.json", {}) or {}
    print("Job %s: %s (exit=%s)" % (args.job_id, row.get("state"), row.get("exitCode", "-")))
    result = directory / "result.txt"
    if result.exists():
        text = result.read_text(encoding="utf-8", errors="replace")
        message, parsed = summarize_result(text)
        if message:
            print("\n--- WORKER MESSAGE ---\n")
            print(message)
            print("\n(full event stream: %s)" % result.relative_to(ROOT))
        else:
            print("\n--- WORKER OUTPUT ---\n")
            print(text)
    stderr = directory / "stderr.txt"
    if stderr.exists() and stderr.stat().st_size:
        print("\n--- STDERR ---\n")
        print(stderr.read_text(encoding="utf-8", errors="replace"))
    worktree_report(meta, args.diff)
    print("\nArtifacts: %s" % directory.relative_to(ROOT))


def worktree_blocker(meta):
    """The unapplied work that forbids removing this worktree, or '' when it holds none.

    Content is compared, not `git status`: a worker that committed has a clean status and would
    otherwise have its only copy removed without a warning.
    """
    worktree = pathlib.Path(meta.get("worktree") or "")
    if not meta.get("worktree") or not worktree.is_dir():
        return ""
    changes = worktree_changes(meta)
    head = run_git(["rev-parse", "HEAD"], worktree, no_eol=True).stdout.strip()
    moved = bool(head and meta.get("baseRev") and head != meta.get("baseRev"))
    if changes or moved:
        return "\n  ".join(changes) or "(HEAD moved with no tree change)"
    return ""


def remove_worktree(meta):
    """Remove a job's worktree; the caller must check worktree_blocker() first.

    `--force` is needed even for a clean removal: the worktree is seeded from the lead's working
    tree, so it differs from HEAD by design and git refuses without it. The real guard is the
    content check against the seed, which every caller performs before reaching this function.
    """
    worktree = meta.get("worktree") or ""
    if not worktree:
        return "no worktree"
    if not pathlib.Path(worktree).is_dir():
        run_git(["worktree", "prune"], ROOT, no_eol=True)
        return "worktree already gone"
    removed = run_git(["worktree", "remove", "--force", worktree], ROOT, no_eol=True)
    if removed.returncode != 0:
        raise RuntimeError("git worktree remove failed: " + (removed.stderr or removed.stdout).strip())
    run_git(["worktree", "prune"], ROOT, no_eol=True)
    return "removed worktree %s" % worktree


def script_path():
    """This file as a command argument: relative to ROOT when possible, absolute otherwise."""
    here = pathlib.Path(__file__).resolve()
    try:
        return str(here.relative_to(ROOT))
    except ValueError:
        return str(here)


def display_path(path):
    try:
        return str(pathlib.Path(path).resolve().relative_to(ROOT))
    except ValueError:
        return str(path)


def command_cleanup(args):
    row = read_json(status_path(args.job_id))
    if not row:
        raise ValueError("Unknown job ID: " + args.job_id)
    row = refresh_job_state(row)
    if row.get("state") in ("queued", "running"):
        raise ValueError("Job is still %s; stop it before cleaning up." % row["state"])
    meta = read_json(job_dir(args.job_id) / "job.json", {}) or {}
    worktree = pathlib.Path(meta.get("worktree") or "")
    if not meta.get("worktree"):
        print("Job %s has no worktree; nothing to remove." % args.job_id)
        return
    if not worktree.is_dir():
        run_git(["worktree", "prune"], ROOT, no_eol=True)
        print("Worktree already gone: %s" % worktree)
        return
    blocker = worktree_blocker(meta)
    if blocker and not args.discard:
        raise ValueError("Worktree %s still holds work the lead has not applied:\n  %s\n"
                         "collect and apply it first, or pass --discard to throw it away."
                         % (worktree, blocker))
    remove_worktree(meta)
    print("Removed worktree %s%s." % (worktree, " and discarded its changes" if args.discard else ""))


def folder_bytes(path):
    """Total bytes of the files under `path`, so a sweep can say what it frees."""
    try:
        return sum(p.stat().st_size for p in pathlib.Path(path).rglob("*") if p.is_file())
    except OSError:
        return 0


def human_bytes(count):
    if count < 1024:
        return "%d B" % count
    if count < 1024 * 1024:
        return "%.1f KB" % (count / 1024.0)
    return "%.1f MB" % (count / (1024.0 * 1024.0))


def digest_path():
    # Resolved per call, not at import: a test points JOBS at a throwaway folder.
    return JOBS / "digest.md"


DIGEST_HEADER = """# Job digest

Every job folder `clean` deletes leaves one line here first: what ran, what it cost, what it
changed and the worker's own first line. The transcript is often tens of kilobytes of one job's
event stream; this table is the part worth keeping.

| job | state | engine | exit | finished | changed | worktree | worker's first line |
| --- | --- | --- | --- | --- | --- | --- | --- |
"""


def digest_cell(value):
    cell = " ".join(str(value).split()).replace("|", "\\|")
    return cell[:300] if cell else "-"


def changed_cell(meta, changes):
    """What the digest can honestly say about the worker's edits.

    A removed or never-created worktree leaves no changes to read, which is not the same
    as a worker that changed nothing; that cell stays "-".
    """
    worktree = pathlib.Path(meta.get("worktree") or "")
    if not meta.get("worktree") or not worktree.is_dir():
        return "-"
    return change_summary(changes)


def change_summary(changes):
    """The worker's changed paths as one short phrase: three names, then a count."""
    names = [(line.split("\t", 1)[1] if "\t" in line else line).strip() for line in changes]
    names = [name for name in names if name]
    if not names:
        return "none"
    shown = ", ".join(names[:3])
    return shown + (" (+%d more)" % (len(names) - 3) if len(names) > 3 else "")


def record_job_digest(row, meta, changed, fate):
    """Condense one finished job into one line, before its folder is deleted."""
    job_id = row.get("id", "?")
    fields = [job_id, row.get("state", "?"), row.get("engine", "?"), row.get("exitCode", "-"),
              row.get("finishedAt") or row.get("updatedAt", "?"), changed,
              fate, worker_message(job_dir(job_id))]
    path = digest_path()
    fresh = not path.exists()
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a", encoding="utf-8", newline="") as handle:
        if fresh:
            handle.write(DIGEST_HEADER)
        handle.write("| " + " | ".join(digest_cell(field) for field in fields) + " |\n")


def command_clean(args):
    """Delete the team's own leftovers: finished job folders, their worktrees, routine logs.

    Without `--apply` the sweep only lists what it would delete. A worktree that still holds work
    the lead has not applied is never swept: it is kept and named, because the worker's only copy
    lives there. Every deleted job folder leaves one line in `jobs/digest.md` first, so cleanup
    condenses the transcript instead of losing what it proved.
    """
    if args.job_id:
        row = read_json(status_path(args.job_id))
        if not row:
            raise ValueError("Unknown job ID: " + args.job_id)
        row = refresh_job_state(row)
        if row.get("state") in ("queued", "running"):
            raise ValueError("Job is still %s; stop it before cleaning up." % row["state"])
        meta = read_json(job_dir(args.job_id) / "job.json", {}) or {}
        consult_id = (meta.get("tags") or {}).get("consult")
        if consult_id and (read_json(consult_path(consult_id)) or {}).get("state") != "closed":
            raise ValueError("Job %s belongs to consultation %s, which is not closed; `consult close %s` "
                             "sweeps its advisory jobs." % (args.job_id, consult_id, consult_id))
        blocker = worktree_blocker(meta)
        if blocker and not args.discard:
            raise ValueError("Worktree %s still holds work the lead has not applied:\n  %s\n"
                             "collect and apply it first, or pass --discard to throw it away."
                             % (meta.get("worktree", ""), blocker))
        changes = worktree_changes(meta)
        changed = changed_cell(meta, changes)
        freed = folder_bytes(job_dir(args.job_id))
        print("Job %s: %s." % (args.job_id, remove_worktree(meta)))
        if args.keep_record:
            print("Record kept: `collect %s` still works." % args.job_id)
        else:
            fate = ("discarded" if blocker
                    else "removed" if meta.get("worktree") else "no worktree")
            record_job_digest(row, meta, changed, fate)
            shutil.rmtree(job_dir(args.job_id), ignore_errors=True)
            print("Deleted the job folder (%s); `status` no longer lists it." % human_bytes(freed))
            print("One line kept in %s." % display_path(digest_path()))
        return
    if args.discard:
        raise ValueError("--discard throws away one job's worktree changes; name the job id.")
    finished, kept, protected = [], [], []
    for row in iter_jobs():
        row = refresh_job_state(row)
        if row.get("state") in ("queued", "running"):
            continue
        job_id = row.get("id", "")
        meta = read_json(job_dir(job_id) / "job.json", {}) or {}
        consult_id = (meta.get("tags") or {}).get("consult")
        if consult_id and (read_json(consult_path(consult_id)) or {}).get("state") != "closed":
            protected.append((job_id, consult_id))
            continue
        blocker = worktree_blocker(meta)
        if blocker:
            kept.append((job_id, blocker))
        else:
            finished.append((row, meta))
    logs = ROUTINE_LOGS
    if kept:
        print("Kept (unapplied work):")
        for job_id, blocker in kept:
            print("  %s  %s" % (job_id, " ".join(blocker.split())))
            print("    apply it, then: `clean %s --discard`, or throw it away now" % job_id)
    if protected:
        print("Kept (their consultation is still open):")
        for job_id, consult_id in protected:
            print("  %s  consult %s; `consult close %s` sweeps them" % (job_id, consult_id, consult_id))
    if not finished and not (logs.exists() and any(logs.iterdir())):
        print("Nothing else to clean: no finished jobs and no routine logs.")
        return
    if not args.apply:
        print("Would remove (run with --apply):")
        total = 0
        for row, meta in finished:
            job_id = row.get("id", "")
            freed = folder_bytes(job_dir(job_id))
            total += freed
            print("  %s  %s  %s  %s%s" % (job_id, row.get("state", "?"), human_bytes(freed),
                                          display_path(job_dir(job_id)),
                                          "  + its worktree" if meta.get("worktree") else ""))
        if logs.exists() and any(logs.iterdir()):
            total += folder_bytes(logs)
            print("  routine logs  %s  %s" % (human_bytes(folder_bytes(logs)), display_path(logs)))
        print("  total  %s" % human_bytes(total))
        print("Each job folder leaves one line in %s first." % display_path(digest_path()))
        return
    removed = 0
    total = 0
    for row, meta in finished:
        job_id = row.get("id", "")
        changes = worktree_changes(meta)
        changed = changed_cell(meta, changes)
        total += folder_bytes(job_dir(job_id))
        remove_worktree(meta)
        fate = "removed" if meta.get("worktree") else "no worktree"
        record_job_digest(row, meta, changed, fate)
        shutil.rmtree(job_dir(job_id), ignore_errors=True)
        removed += 1
    if logs.exists():
        total += folder_bytes(logs)
        shutil.rmtree(logs, ignore_errors=True)
    print("Removed %d job folder(s) and the routine logs (%s)." % (removed, human_bytes(total)))
    if removed:
        print("Each job left one line in %s." % display_path(digest_path()))


# --- Consultation -------------------------------------------------------------
# A consultation is a decision record, not a standing panel: the lead opens one only when a
# question is hard enough that independent opinions change the answer. Each role is an ordinary
# background job (same worktree seed, engine seam, concurrency check and rollback), told to answer
# read-only in a fixed shape. The chair is a second job that weighs the opinions, and the lead
# records the decision it takes. The consult folder keeps the question, every opinion, the
# synthesis and the decision after the job folders are swept.

CONSULT_OPINION_CAP = 12000
CONSULT_DIGEST = "DIGEST.md"
CONSULT_ANSWER_SHAPE = (
    "Recommendation: <one sentence: what you would do>\n"
    "Why: <the evidence or reasoning that decides it>\n"
    "Risks: <what could break, and what would show it>\n"
    "First step: <the smallest concrete next action>\n"
    "Confidence: high | medium | low"
)


def consult_dir(consult_id):
    return CONSULTS / consult_id


def consult_path(consult_id):
    return consult_dir(consult_id) / "consult.json"


def consult_record(consult_id):
    record = read_json(consult_path(consult_id))
    if not record:
        raise ValueError("Unknown consultation ID: " + consult_id)
    return record


def save_consult(record):
    atomic_json(consult_path(record["id"]), record)


def iter_consults():
    if not CONSULTS.exists():
        return []
    rows = []
    for path in CONSULTS.glob("*/consult.json"):
        row = read_json(path)
        if row:
            rows.append(row)
    return sorted(rows, key=lambda row: row.get("createdAt", ""), reverse=True)


def write_if_changed(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        if path.read_text(encoding="utf-8") == text:
            return
    except OSError:
        pass
    path.write_text(text, encoding="utf-8")


def read_text_file(path):
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


def consult_roles(config):
    return (config.get("consult") or {}).get("roles") or {}


def consult_role_spec(config, role):
    declared = consult_roles(config)
    if role not in declared:
        raise ValueError("Unknown role '%s'. Declared: %s"
                         % (role, ", ".join(declared) or "none in dispatcher.json consult.roles"))
    spec = declared[role]
    return spec if isinstance(spec, dict) else {}


def consult_prompt(question, role, spec):
    brief = str(spec.get("brief") or "").strip()
    return (
        "This is a consultation, not an implementation task. The lead agent is deciding a hard "
        "question and needs independent opinions before choosing; it will read every answer.\n"
        "Do not create, edit or delete any file, and do not run commands that change state.\n\n"
        "Question:\n" + question.strip() + "\n\n"
        "Your role: " + role + ((" - " + brief) if brief else "") + "\n"
        "Give your own honest opinion even if it disagrees with the obvious plan. Be specific to "
        "this project and its governance rules, and name the files you read.\n\n"
        "Answer in exactly this shape, in plain text:\n" + CONSULT_ANSWER_SHAPE + "\n"
    )


def advisory_jobs(record):
    """Every job that belongs to the consultation itself, as (label, job id)."""
    jobs = []
    for role in record.get("roles", []):
        job_id = (record.get("participants") or {}).get(role)
        if job_id:
            jobs.append((role, job_id))
    if record.get("chairJob"):
        jobs.append(("chair", record["chairJob"]))
    return jobs


def consult_running(record):
    busy = []
    for label, job_id in advisory_jobs(record):
        row = refresh_job_state(read_json(status_path(job_id), {}) or {})
        if row.get("state") in ("queued", "running"):
            busy.append((label, job_id, row.get("state")))
    return busy


def busy_message(busy):
    return "; ".join("%s (%s) is %s" % (label, job_id, state) for label, job_id, state in busy)


def capture_opinions(record):
    """Read every finished participant's answer into opinions/<role>.md.

    A participant that exits 0 without text is recorded as failed: an empty file is not an
    opinion, and the synthesis must not weigh it as one.
    """
    captured = {}
    for role in record.get("roles", []):
        job_id = (record.get("participants") or {}).get(role)
        if not job_id:
            continue
        status = status_path(job_id)
        directory = job_dir(job_id)
        row = refresh_job_state(read_json(status, {}) or {})
        state = row.get("state", "?")
        if state in ("queued", "running"):
            continue
        if not status.exists():
            # Swept: the kept opinion file is the only copy, so read it and never rewrite it
            # with the absence of a transcript that no longer exists.
            kept = read_text_file(consult_dir(record["id"]) / "opinions" / (role + ".md"))
            parts = kept.split("\n\n", 2)
            captured[role] = {"job": job_id, "engine": "",
                              "state": (record.get("captured") or {}).get(role, ""),
                              "text": parts[2].strip() if len(parts) > 2 else "", "error": ""}
            continue
        text = result_message(directory) if state == "completed" else ""
        error = row.get("error") or ""
        if state == "completed" and not text.strip():
            state = "failed"
            error = "the worker exited 0 without returning text"
        body = (text.strip() if state == "completed"
                else "(no opinion: %s%s)" % (state, (" - " + error) if error else ""))
        header = ("# Opinion: %s\n\n- consult: %s\n- job: %s (%s, exit %s)\n- captured: %s\n\n"
                  % (role, record["id"], job_id, row.get("engine", "?"),
                     row.get("exitCode", "-"), now_iso()))
        write_if_changed(consult_dir(record["id"]) / "opinions" / (role + ".md"), header + body + "\n")
        captured[role] = {"job": job_id, "engine": row.get("engine", ""), "state": state,
                          "text": text.strip() if state == "completed" else "", "error": error}
    record["captured"] = {role: info["state"] for role, info in captured.items()}
    record["capturedAt"] = now_iso()
    save_consult(record)
    return captured


def synthesis_prompt(question, opinions):
    blocks = []
    for role, info in opinions.items():
        text = (info.get("text") or "").strip()
        if not text:
            continue
        if len(text) > CONSULT_OPINION_CAP:
            text = text[:CONSULT_OPINION_CAP] + "\n[truncated]"
        blocks.append("### %s (engine: %s)\n\n%s" % (role, info.get("engine") or "?", text))
    return (
        "You are the chair of a consultation. Turn the opinions below into one decision the lead "
        "can act on.\n"
        "Do not create, edit or delete any file. Do not gather new evidence beyond what is quoted.\n\n"
        "Question:\n" + question.strip() + "\n\n"
        "Opinions (each from a separate worker):\n\n" + "\n\n".join(blocks) + "\n\n"
        "Weigh them against each other: name where they disagree and which side the evidence "
        "supports. If they leave the question genuinely unanswered, say so instead of inventing a "
        "decision.\n\n"
        "Answer in exactly this shape, in plain text:\n"
        "Decision: <one sentence the lead can act on>\n"
        "Why: <the reasoning that wins, and what the rejected opinions got wrong>\n"
        "Risks: <what could break, and what would show it>\n"
        "First step: <the smallest concrete next action>\n"
        "Confidence: high | medium | low\n"
    )


def capture_synthesis(record):
    job_id = record.get("chairJob")
    if not job_id:
        return ""
    status = status_path(job_id)
    row = refresh_job_state(read_json(status, {}) or {})
    if row.get("state") in ("queued", "running"):
        return ""
    if not status.exists():
        # Swept: the kept synthesis is the record; never replace it with "(no synthesis: ?)".
        return read_text_file(consult_dir(record["id"]) / "synthesis.md").strip()
    text = result_message(job_dir(job_id)).strip()
    body = (text or "(no synthesis: %s%s)" % (row.get("state", "?"),
                                              (" - " + row["error"]) if row.get("error") else ""))
    write_if_changed(consult_dir(record["id"]) / "synthesis.md", body + "\n")
    return text


def implementation_prompt(record, decision, synthesis):
    lines = [
        "Implement the decision a consultation reached. The lead has approved this decision; your "
        "job is the code, not another debate.",
        "",
        "Question the team was asked:",
        record.get("question", "").strip(),
        "",
        "Decision:",
        decision["choice"],
        "",
        "Why:",
        decision["why"],
    ]
    if decision.get("nextStep"):
        lines += ["", "First step:", decision["nextStep"]]
    if decision.get("dissent"):
        lines += ["", "Dissent recorded (do not silently override it):", decision["dissent"]]
    if synthesis.strip():
        text = synthesis.strip()
        if len(text) > CONSULT_OPINION_CAP:
            text = text[:CONSULT_OPINION_CAP] + "\n[truncated]"
        lines += ["", "Chair synthesis (reference):", text]
    lines += ["", "Implement this within the declared scope; report files changed, checks run, "
                  "results and unresolved risks."]
    return "\n".join(lines) + "\n"


def decision_markdown(record, decision, synthesis):
    lines = ["# Decision: %s" % record["id"], "", "## Question", "", record["question"].strip(), "",
             "## Decision", "", decision["choice"], "", "## Why", "", decision["why"]]
    if decision.get("dissent"):
        lines += ["", "## Dissent recorded", "", decision["dissent"]]
    if decision.get("nextStep"):
        lines += ["", "## First step", "", decision["nextStep"]]
    lines += ["", "## Record", "",
              "- decided: " + decision["decidedAt"],
              "- opinions weighed: " + ", ".join(decision.get("opinions") or []),
              "- chair synthesis: " + ("synthesis.md" if decision.get("synthesis") else "none on file"),
              "- implementation job: " + (record.get("implementationJob") or "not started")]
    return "\n".join(lines) + "\n"


def command_consult_list(_args):
    rows = iter_consults()
    if not rows:
        print("No consultations. Open one only when a question needs independent opinions: "
              "`consult start --question \"...\"`.")
        return 0
    print("%-28s %-12s %-6s %-8s %s" % ("CONSULT", "STATE", "ROLES", "DECIDED", "QUESTION"))
    for row in rows:
        question = " ".join(str(row.get("question", "")).split())[:80]
        print("%-28s %-12s %-6d %-8s %s" % (
            row.get("id", "?"), row.get("state", "?"), len(row.get("roles") or []),
            "yes" if row.get("decision") else "no", question))
    return 0


def command_consult_start(args):
    question = (args.question or "").strip()
    if not question:
        raise ValueError("--question cannot be empty")
    config = load_config()
    declared = consult_roles(config)
    roles = list(dict.fromkeys(args.roles or [])) or list(declared)
    if len(roles) < 2:
        raise ValueError("A consultation needs at least two roles for independent opinions; declared: %s."
                         % (", ".join(declared) or "none - add consult.roles to dispatcher.json"))
    chair = str((config.get("consult") or {}).get("chair") or "")
    if chair and chair not in declared:
        raise ValueError("dispatcher.json consult.chair names unknown role '%s'. Declared: %s"
                         % (chair, ", ".join(declared)))
    for role in roles:
        consult_role_spec(config, role)
    # Preflight what the launch would fail on, before any job starts. An auto-selected engine is
    # validated by start_job itself, and the rollback below covers a failure there.
    for role in roles:
        spec = consult_role_spec(config, role)
        engine_name = (args.engine or "").strip() or str(spec.get("engine") or "")
        if not engine_name:
            continue
        if engine_name not in config["engines"]:
            raise ValueError("Role '%s' names unknown engine '%s'. Known: %s"
                             % (role, engine_name, ", ".join(config["engines"])))
        binary = config["engines"][engine_name].get("bin", engine_name)
        if not find_binary(binary):
            raise ValueError("Role '%s' names engine '%s', whose CLI '%s' is not installed. Run `doctor`."
                             % (role, engine_name, binary))
    active = [row for row in (refresh_job_state(row) for row in iter_jobs())
              if row.get("state") in ("queued", "running")]
    limit = max(1, int(config.get("maxConcurrent", 3)))
    if len(active) + len(roles) > limit:
        raise ValueError("A consultation with %d roles needs %d free worker slot(s); %d of %d are in use. "
                         "Wait for jobs to finish, `stop` one, or raise maxConcurrent in dispatcher.json."
                         % (len(roles), len(roles), len(active), limit))

    CONSULTS.mkdir(parents=True, exist_ok=True)
    consult_id = dt.datetime.now().strftime("%Y%m%d-%H%M%S") + "-" + uuid.uuid4().hex[:6]
    directory = consult_dir(consult_id)
    directory.mkdir(parents=True, exist_ok=False)
    (directory / "question.md").write_text("# Question\n\n" + question + "\n", encoding="utf-8")
    record = {
        "id": consult_id, "question": question, "roles": roles, "chair": chair,
        "state": "open", "createdAt": now_iso(), "participants": {}, "captured": {},
        "chairJob": "", "decision": None, "implementationJob": ""
    }
    save_consult(record)
    launched = []
    try:
        for role in roles:
            spec = consult_role_spec(config, role)
            engine_name = (args.engine or "").strip() or str(spec.get("engine") or "")
            model = (args.model or "").strip() or str(spec.get("model") or "")
            job_id, _, _ = start_job(
                consult_prompt(question, role, spec), engine_name, model,
                "consult %s: %s" % (consult_id, role), args.worktree, args.base,
                {"consult": consult_id, "role": role})
            launched.append(job_id)
            record["participants"][role] = job_id
            save_consult(record)
    except Exception:
        # A half-open consultation is not a record: discard everything this command created.
        # The jobs are seconds old and read-only, so their worktrees are throwaway.
        for job_id in launched:
            row = refresh_job_state(read_json(status_path(job_id), {}) or {})
            if row.get("state") in ("queued", "running") and row.get("pid"):
                kill_tree(row["pid"])
                wait_gone(row["pid"], 5)
            remove_worktree(read_json(job_dir(job_id) / "job.json", {}) or {})
            shutil.rmtree(job_dir(job_id), ignore_errors=True)
        shutil.rmtree(directory, ignore_errors=True)
        raise
    print("Consultation %s opened with %d role(s):" % (consult_id, len(roles)))
    for role in roles:
        row = read_json(status_path(record["participants"][role]), {}) or {}
        print("  %-12s %s (%s)" % (role, record["participants"][role], row.get("engine", "?")))
    script = script_path()
    print("Next: python %s consult show %s" % (script, consult_id))
    print("Then: python %s consult synthesize %s" % (script, consult_id))


def command_consult_add(args):
    record = consult_record(args.consult_id)
    if record.get("state") != "open":
        raise ValueError("Consultation %s is %s; a new opinion would make its synthesis and decision stale. "
                         "Open a new consultation instead." % (record["id"], record.get("state")))
    role = args.role
    config = load_config()
    if role not in (record.get("roles") or []):
        raise ValueError("Role '%s' is not part of consultation %s; its roles: %s"
                         % (role, record["id"], ", ".join(record.get("roles") or [])))
    spec = consult_role_spec(config, role)
    previous = (record.get("participants") or {}).get(role)
    if previous:
        row = refresh_job_state(read_json(status_path(previous), {}) or {})
        if row.get("state") in ("queued", "running"):
            raise ValueError("Role '%s' is still %s (%s)." % (role, row.get("state"), previous))
        if row.get("state") == "completed" and result_message(job_dir(previous)).strip():
            raise ValueError("Role '%s' already returned an opinion (%s); replacing it would rewrite the "
                             "record. Open a new consultation instead." % (role, previous))
        meta = read_json(job_dir(previous) / "job.json", {}) or {}
        blocker = worktree_blocker(meta)
        # A failed participant should have changed nothing. If it did, keep its folder: the lead
        # has not seen that work, and it is not this command's to throw away.
        if blocker:
            print("Kept the failed participant's worktree at %s; it holds changes." % meta.get("worktree", ""))
        else:
            remove_worktree(meta)
            record_job_digest(row, meta, changed_cell(meta, worktree_changes(meta)), "consultant")
            shutil.rmtree(job_dir(previous), ignore_errors=True)
    active = [row for row in (refresh_job_state(row) for row in iter_jobs())
              if row.get("state") in ("queued", "running")]
    limit = max(1, int(config.get("maxConcurrent", 3)))
    if len(active) >= limit:
        raise ValueError("Concurrency limit reached (%d); wait for a job to finish first." % limit)
    engine_name = (args.engine or "").strip() or str(spec.get("engine") or "")
    model = (args.model or "").strip() or str(spec.get("model") or "")
    job_id, engine_name, _ = start_job(
        consult_prompt(record["question"], role, spec), engine_name, model,
        "consult %s: %s" % (record["id"], role), None, "HEAD",
        {"consult": record["id"], "role": role})
    record.setdefault("participants", {})[role] = job_id
    record.setdefault("captured", {}).pop(role, None)
    save_consult(record)
    print("Role %s relaunched as %s (%s)." % (role, job_id, engine_name))


def command_consult_synthesize(args):
    record = consult_record(args.consult_id)
    if record.get("state") != "open":
        raise ValueError("Consultation %s is %s; only an open consultation can be synthesized."
                         % (record["id"], record.get("state")))
    busy = consult_running(record)
    if busy:
        raise ValueError("Still waiting for: %s. `consult show %s` lists what each role answered."
                         % (busy_message(busy), record["id"]))
    opinions = capture_opinions(record)
    usable = [role for role in record.get("roles", []) if (opinions.get(role) or {}).get("text")]
    if len(usable) < 2:
        states = ", ".join("%s=%s" % (role, (opinions.get(role) or {}).get("state", "missing"))
                           for role in record.get("roles", []))
        raise ValueError("A synthesis needs at least two opinions; got %d (%s). Re-run a failed role with "
                         "`consult add %s --role <role>`, or open a new consultation."
                         % (len(usable), states, record["id"]))
    config = load_config()
    chair = record.get("chair") or ""
    spec = consult_role_spec(config, chair) if chair else {}
    engine_name = (args.engine or "").strip() or str(spec.get("engine") or "")
    model = (args.model or "").strip() or str(spec.get("model") or "")
    job_id, engine_name, _ = start_job(
        synthesis_prompt(record["question"], opinions), engine_name, model,
        "consult %s: chair synthesis" % record["id"], None, "HEAD",
        {"consult": record["id"], "role": "chair"})
    record["chairJob"] = job_id
    record["state"] = "synthesizing"
    record["synthesizedAt"] = now_iso()
    save_consult(record)
    print("Chair '%s' is weighing %d opinion(s) in job %s (%s)."
          % (chair or "auto", len(usable), job_id, engine_name))
    script = script_path()
    print("Next: python %s consult show %s" % (script, record["id"]))


def command_consult_show(args):
    record = consult_record(args.consult_id)
    opinions = capture_opinions(record)
    synthesis = capture_synthesis(record)
    if not synthesis:
        synthesis = read_text_file(consult_dir(record["id"]) / "synthesis.md").strip()
    if args.json:
        # One entry per role, running ones included: a machine reader must see who is still out.
        rows = {}
        for role in record.get("roles", []):
            info = opinions.get(role) or {}
            job_id = (record.get("participants") or {}).get(role, "")
            row = refresh_job_state(read_json(status_path(job_id), {}) or {}) if job_id else {}
            rows[role] = {"job": job_id, "engine": info.get("engine") or row.get("engine", ""),
                          "state": info.get("state") or row.get("state", "missing"),
                          "text": info.get("text", "")}
        print(json.dumps({"record": record, "opinions": rows, "synthesis": synthesis},
                         ensure_ascii=False, indent=2))
        return 0
    print("Consultation %s  state=%s  created=%s"
          % (record["id"], record.get("state", "?"), record.get("createdAt", "?")))
    print("\n--- QUESTION ---\n")
    print(record.get("question", "").strip())
    print("\n--- PARTICIPANTS ---")
    for role in record.get("roles", []):
        job_id = (record.get("participants") or {}).get(role, "")
        row = refresh_job_state(read_json(status_path(job_id), {}) or {}) if job_id else {}
        info = opinions.get(role) or {}
        print("  %-12s %-24s %-10s exit=%-4s %s" % (
            role, job_id or "-", row.get("state", "?"), row.get("exitCode", "-"),
            ("opinion %d chars" % len(info.get("text", ""))) if info.get("text") else "(no answer yet)"))
    for role in record.get("roles", []):
        info = opinions.get(role) or {}
        print("\n--- OPINION %s ---\n" % role)
        print(info.get("text") or "(no opinion yet)")
    if synthesis:
        print("\n--- SYNTHESIS ---\n")
        print(synthesis)
    decision = record.get("decision")
    if decision:
        print("\n--- DECISION ---\n")
        print(decision.get("choice", ""))
        print("\nWhy: " + decision.get("why", ""))
        if decision.get("dissent"):
            print("Dissent: " + decision["dissent"])
        if decision.get("nextStep"):
            print("First step: " + decision["nextStep"])
        print("Opinions weighed: %s" % (", ".join(decision.get("opinions") or []) or "-"))
        if record.get("implementationJob"):
            print("Implementation job: %s" % record["implementationJob"])
    state = record.get("state")
    if state == "open":
        print("\nNext: `consult synthesize %s` once every participant has answered." % record["id"])
    elif state == "synthesizing":
        print("\nNext: `consult show %s` again when the chair finishes." % record["id"])
    elif state == "decided":
        if record.get("implementationJob"):
            print("\nNext: `status`, then `collect %s`; `consult close %s` after that."
                  % (record["implementationJob"], record["id"]))
        else:
            print("\nNext: implement the decision in a normal job, then `consult close %s`." % record["id"])
    elif state == "closed":
        print("\nClosed. The record stays in %s." % display_path(consult_dir(record["id"])))
    return 0


def command_consult_decide(args):
    record = consult_record(args.consult_id)
    if record.get("state") == "decided":
        raise ValueError("Consultation %s is already decided; a second decision would rewrite the record."
                         % record["id"])
    if record.get("state") == "closed":
        raise ValueError("Consultation %s is closed." % record["id"])
    busy = consult_running(record)
    if busy:
        raise ValueError("Decide after the workers finish: %s. `consult show %s` shows their answers."
                         % (busy_message(busy), record["id"]))
    choice = (args.choice or "").strip()
    why = (args.why or "").strip()
    if not choice:
        raise ValueError("--choice cannot be empty")
    if not why:
        raise ValueError("--why cannot be empty")
    opinions = capture_opinions(record)
    usable = [role for role in record.get("roles", []) if (opinions.get(role) or {}).get("text")]
    if not usable:
        raise ValueError("No participant returned an opinion; there is nothing to decide on yet.")
    synthesis = capture_synthesis(record)
    if not synthesis:
        synthesis = read_text_file(consult_dir(record["id"]) / "synthesis.md").strip()
    decision = {
        "choice": choice, "why": why, "dissent": (args.dissent or "").strip(),
        "nextStep": (args.next_step or "").strip(), "decidedAt": now_iso(),
        "opinions": usable, "synthesis": bool(synthesis.strip()), "engine": ""
    }
    implementation_job = ""
    if args.start_impl:
        implementation_job, engine_name, _ = start_job(
            implementation_prompt(record, decision, synthesis), args.engine or "", args.model or "",
            "consult %s: implementation" % record["id"], None, "HEAD",
            {"consult": record["id"], "role": "implementation"})
        decision["engine"] = engine_name
    record["decision"] = decision
    record["state"] = "decided"
    record["decidedAt"] = decision["decidedAt"]
    record["implementationJob"] = implementation_job
    save_consult(record)
    write_if_changed(consult_dir(record["id"]) / "decision.md", decision_markdown(record, decision, synthesis))
    if not synthesis.strip():
        print("No chair synthesis on file; this decision rests on the opinions alone.")
    print("Decision recorded for %s: %s" % (record["id"], choice))
    print("Recorded in %s" % display_path(consult_dir(record["id"]) / "decision.md"))
    if implementation_job:
        print("Implementation job %s started (%s)." % (implementation_job, decision["engine"]))
        print("Next: `status`, then `collect %s`." % implementation_job)
    else:
        print("Next: implement it, then `consult close %s`." % record["id"])


def command_consult_close(args):
    record = consult_record(args.consult_id)
    if record.get("state") == "closed":
        raise ValueError("Consultation %s is already closed." % record["id"])
    busy = consult_running(record)
    if busy:
        raise ValueError("Still running: %s. Stop or wait for them before closing." % busy_message(busy))
    # The advisory folders are about to be swept; read their answers into the record first so a
    # close without a prior `show` still keeps what the workers actually said.
    capture_opinions(record)
    capture_synthesis(record)
    blockers = []
    for label, job_id in advisory_jobs(record):
        if not status_path(job_id).exists():
            continue
        meta = read_json(job_dir(job_id) / "job.json", {}) or {}
        blocker = worktree_blocker(meta)
        if blocker:
            blockers.append((label, job_id, meta.get("worktree", ""), blocker))
    if blockers and not args.discard:
        lines = "\n".join("  %s (%s) at %s:\n    %s"
                          % (label, job_id, worktree, " ".join(blocker.split()))
                          for label, job_id, worktree, blocker in blockers)
        raise ValueError("An advisory worker changed files; collect what matters first, then close with "
                         "--discard to throw the worktrees away:\n" + lines)
    removed = 0
    if not args.keep_jobs:
        for label, job_id in advisory_jobs(record):
            if not status_path(job_id).exists():
                continue
            row = refresh_job_state(read_json(status_path(job_id), {}) or {})
            meta = read_json(job_dir(job_id) / "job.json", {}) or {}
            changed = changed_cell(meta, worktree_changes(meta))
            remove_worktree(meta)
            record_job_digest(row, meta, changed, "discarded" if blockers else "consultant")
            shutil.rmtree(job_dir(job_id), ignore_errors=True)
            removed += 1
        print("Removed %d consultation job folder(s); the record stays in %s."
              % (removed, display_path(consult_dir(record["id"]))))
    record["state"] = "closed"
    record["closedAt"] = now_iso()
    save_consult(record)
    kept = [name for name in ("question.md", "synthesis.md", "decision.md")
            if (consult_dir(record["id"]) / name).exists()]
    print("Consultation %s closed. Kept: %s and opinions/."
          % (record["id"], ", ".join(kept) or "consult.json"))


def consult_digest_line(record):
    """One line that keeps what a pruned consultation decided."""
    decision = record.get("decision") or {}
    question = " ".join(str(record.get("question") or "").split())
    choice = " ".join(str(decision.get("choice") or "").split())
    parts = [str(record.get("id", "?")), str(record.get("closedAt") or record.get("createdAt", ""))]
    parts.append("Q: " + (question[:160] or "(no question recorded)"))
    if choice:
        parts.append("Decision: " + choice[:160])
    return " | ".join(parts)


def command_consult_prune(args):
    """Condense closed consultations beyond `keep` into one digest line each.

    The record is the value; the folders are the bulk. An open consultation is never
    pruned, and the digest is append-only, so a decision stays readable after its
    opinions and question files are gone.
    """
    keep = max(0, int(args.keep))
    closed = [record for record in iter_consults() if record.get("state") == "closed"]
    doomed = closed[keep:]
    digest = CONSULTS / CONSULT_DIGEST
    if not doomed:
        print("Nothing to prune: %d closed consultation(s), keep=%d." % (len(closed), keep))
        return 0
    if not args.apply:
        print("Would condense %d closed consultation(s) into %s and remove their folders "
              "(keep=%d, newest first):" % (len(doomed), display_path(digest), keep))
        for record in doomed:
            print("  " + consult_digest_line(record))
        print("Run again with --apply to write the digest and delete those folders. Open consultations "
              "are never pruned.")
        return 0
    CONSULTS.mkdir(parents=True, exist_ok=True)
    if digest.exists():
        lines = [line for line in read_text_file(digest).splitlines() if line.strip()]
    else:
        lines = ["# Consultation digest", "",
                 "One line per condensed consultation, oldest first. `consult prune` removed the "
                 "full record; this line is what stays.", ""]
    for record in reversed(doomed):
        lines.append(consult_digest_line(record))
    digest.write_text("\n".join(lines) + "\n", encoding="utf-8")
    freed = 0
    for record in doomed:
        directory = consult_dir(record["id"])
        freed += folder_bytes(directory)
        shutil.rmtree(directory, ignore_errors=True)
    print("Condensed %d consultation(s) into %s; removed their folders (%s)."
          % (len(doomed), display_path(digest), human_bytes(freed)))
    return 0


def command_consult(args):
    name = getattr(args, "consult_command", None)
    if name in (None, "list"):
        return command_consult_list(args)
    if name == "start":
        return command_consult_start(args)
    if name == "add":
        return command_consult_add(args)
    if name == "synthesize":
        return command_consult_synthesize(args)
    if name == "show":
        return command_consult_show(args)
    if name == "decide":
        return command_consult_decide(args)
    if name == "close":
        return command_consult_close(args)
    if name == "prune":
        return command_consult_prune(args)
    raise ValueError("Unknown consult command: %s" % name)


def command_stop(args):
    row = read_json(status_path(args.job_id))
    if not row:
        raise ValueError("Unknown job ID: " + args.job_id)
    if row.get("state") not in ("queued", "running"):
        print("Job %s is already %s; nothing to stop." % (args.job_id, row.get("state")))
        return
    pid = row.get("pid")
    if not pid:
        raise ValueError("Job has no recorded pid yet; retry in a moment.")
    current = refresh_job_state(row)
    if current.get("state") not in ("queued", "running"):
        print("Job %s is already %s; nothing to stop." % (args.job_id, current.get("state")))
        return
    if not same_process(current):
        # The pid is gone or now belongs to another process: do not signal it.
        update_status(args.job_id, state="lost", finishedAt=now_iso(),
                      error="Worker process id no longer names this job; nothing was signalled.")
        print("Job %s is no longer running; recorded as lost without signalling anything." % args.job_id)
        return
    killed, detail = kill_tree(pid)
    if not killed:
        raise RuntimeError("Could not stop pid %s: %s" % (pid, detail))
    if not wait_gone(pid, 10):
        raise RuntimeError("Stop was sent to pid %s but the process is still running; job stays %s."
                           % (pid, current.get("state")))
    update_status(args.job_id, state="stopped", finishedAt=now_iso(),
                  error="Stopped by the lead before the worker finished.")
    print("Stopped job %s (pid %s)." % (args.job_id, pid))


def gate_lines(text):
    return [line.strip() for line in text.splitlines()
            if line.startswith(("PASS", "FAIL", "SKIP", "        "))]


def census_lines(text):
    return [line.strip() for line in text.splitlines() if "finding(s)" in line]


def test_lines(text):
    return [line.strip() for line in text.splitlines() if line.startswith("test result:")]


SUMMARIES = {"gates": gate_lines, "census": census_lines, "tests": test_lines}


def tail_lines(text, limit=8):
    return [line.rstrip() for line in text.splitlines() if line.strip()][-limit:]


def routines():
    """The deterministic presets this project declares in dispatcher.json.

    Nothing in this file names a build tool, a test runner or a gate script: those are the
    project's own commands, so they live in its config. A project that declares none simply
    has no presets.
    """
    return load_config().get("routines", {})


def routine_spec(name):
    declared = routines()
    if name not in declared:
        known = ", ".join(declared) if declared else "none declared in dispatcher.json"
        raise ValueError("Unknown routine '%s'. Known: %s" % (name, known))
    spec = declared[name]
    steps = spec.get("steps") if isinstance(spec, dict) else None
    if not isinstance(steps, list) or not steps:
        raise ValueError("Routine '%s' needs a non-empty \"steps\" list in dispatcher.json." % name)
    for step in steps:
        if not isinstance(step, list) or not step or not all(isinstance(part, str) for part in step):
            raise ValueError("Routine '%s' has a step that is not a non-empty list of strings." % name)
    ok_exit = spec.get("okExit", [0])
    if not isinstance(ok_exit, list) or not all(isinstance(code, int) for code in ok_exit):
        raise ValueError("Routine '%s' has an \"okExit\" that is not a list of integers." % name)
    return spec


def expand_step(step):
    # `{python}` keeps a project's config portable: it means the interpreter running this file.
    return [sys.executable if part == "{python}" else part for part in step]


def prune_routine_logs(name):
    """Keep the newest runs of one routine; a log per run is evidence, not a pile."""
    if not ROUTINE_LOGS.is_dir():
        return 0
    suffix = "-" + name + ".log"
    logs = sorted(path for path in ROUTINE_LOGS.iterdir()
                  if path.is_file() and path.name.endswith(suffix))
    stale = logs[:-ROUTINE_LOG_KEEP] if ROUTINE_LOG_KEEP > 0 else logs
    for path in stale:
        path.unlink(missing_ok=True)
    return len(stale)


def command_routine(args):
    declared = routines()
    if getattr(args, "list_routines", False) or args.name is None:
        if not declared:
            print("This project declares no deterministic routines. Add a \"routines\" object to "
                  "dispatcher.json; HANDOFF.md shows the shape.")
            return 0
        print("Deterministic routines (no AI call):")
        for name, spec in declared.items():
            print("  %-12s %s" % (name, spec.get("summary") or spec.get("help", "")))
        return 0
    spec = routine_spec(args.name)
    ok_exit = spec.get("okExit", [0])
    ROUTINE_LOGS.mkdir(parents=True, exist_ok=True)
    log_path = ROUTINE_LOGS / (dt.datetime.now().strftime("%Y%m%d-%H%M%S") + "-" + args.name + ".log")
    failed = False
    with log_path.open("w", encoding="utf-8", errors="replace") as log:
        for step in spec["steps"]:
            argv = expand_step(step)
            log.write("$ %s\n" % " ".join(argv))
            log.flush()
            result = subprocess.run(argv, cwd=str(ROOT), stdin=subprocess.DEVNULL,
                                    stdout=log, stderr=subprocess.STDOUT, check=False)
            log.write("\n[exit %d]\n\n" % result.returncode)
            log.flush()
            # A check may answer with a non-zero code of its own; `okExit` is where a project
            # declares which codes mean "this ran and answered" for this routine.
            if result.returncode not in ok_exit:
                failed = True
    pruned = prune_routine_logs(args.name)
    text = log_path.read_text(encoding="utf-8", errors="replace")
    summary = SUMMARIES.get(spec.get("summary") or args.name)
    for line in (summary(text) if summary else tail_lines(text)):
        print(line)
    print("\nLog: %s" % log_path.relative_to(ROOT))
    if pruned:
        print("Pruned %d older %s log(s); the newest %d per routine are kept."
              % (pruned, args.name, ROUTINE_LOG_KEEP))
    return 1 if failed else 0


def command_report(args):
    rows = []
    for row in iter_jobs():
        row = refresh_job_state(row)
        row = dict(row)
        meta = read_json(job_dir(row.get("id", "")) / "job.json", {}) or {}
        changes = worktree_changes(meta) if meta.get("worktree") else []
        row["changes"] = len(changes)
        row["message"] = worker_message(job_dir(row.get("id", "")))
        row["consult"] = (meta.get("tags") or {}).get("consult", "")
        rows.append(row)
    if args.json:
        print(json.dumps(rows, ensure_ascii=False, indent=2))
        return
    if not rows:
        print("No jobs yet. This is the management surface: start a worker, then read its result here.")
        return
    print("%-24s %-10s %-9s %-24s %-7s %-5s %s"
          % ("JOB", "STATE", "ENGINE", "CONSULT", "CHANGES", "EXIT", "MESSAGE"))
    for row in rows:
        print("%-24s %-10s %-9s %-24s %-7s %-5s %s" % (
            row.get("id", "?"), row.get("state", "?"), row.get("engine", "?"),
            row.get("consult") or "-", row.get("changes", 0), row.get("exitCode", "-"),
            row.get("message", "")))


def parser_main():
    parser = argparse.ArgumentParser(prog="agent_dispatch.py",
                                     description="Agent-team dispatcher (worker jobs/routines). NOT the governance ledger/map tool.")
    subs = parser.add_subparsers(dest="command", required=True)
    subs.add_parser("init", help="agent-team init: create .project-governance/agent-team/dispatcher.json")
    p_doctor = subs.add_parser("doctor", help="check worker CLIs and governance prompt")
    p_doctor.add_argument("--probe", action="store_true",
                          help="run one tiny prompt through each installed engine to prove it can work "
                               "headlessly (one model call per engine)")
    p_model = subs.add_parser("set-model",
                              help="set an engine's model and its fallback models in dispatcher.json")
    p_model.add_argument("engine", nargs="?")
    p_model.add_argument("model", nargs="?")
    p_model.add_argument("--fallbacks", default=None,
                         help="comma-separated models to try when the chosen one is unavailable")
    p_model.add_argument("--clear-fallbacks", action="store_true", dest="clear_fallbacks",
                         help="remove every fallback, keeping only the chosen model")
    p_model.add_argument("--list", action="store_true", dest="list",
                         help="print each engine's model and fallbacks, then exit")
    p_start = subs.add_parser("start", help="start one worker job without blocking the lead agent")
    # No fixed choice list: dispatcher.json can name any CLI, so `start` validates the name
    # against the configured engines instead of refusing one this tool was not built with.
    p_start.add_argument("--engine",
                         help="worker engine from dispatcher.json; default: the first installed of "
                              "opencode, qoder, kilo, then any other configured engine")
    p_start.add_argument("--prompt", required=True, help="one bounded task for the worker")
    p_start.add_argument("--scope", default="", help="files/area label to help avoid concurrent edit conflicts")
    p_start.add_argument("--model", default="", help="optional model override")
    p_start.add_argument("--worktree", action=argparse.BooleanOptionalAction, default=None,
                         help="own git worktree seeded from this tree; default: on in a git repository")
    p_start.add_argument("--base", default="HEAD", help="revision the worktree starts from (default HEAD)")
    p_status = subs.add_parser("status", help="agent-team job status (NOT governance ledger status)")
    p_status.add_argument("job_id", nargs="?")
    p_report = subs.add_parser("report", help="one table of every job, its state and its result summary")
    p_report.add_argument("--json", action="store_true")
    p_collect = subs.add_parser("collect", help="show a completed worker result and its worktree diff")
    p_collect.add_argument("job_id")
    p_collect.add_argument("--diff", action="store_true", help="print the full patch, not just the diffstat")
    p_clean = subs.add_parser("clean", help="agent-team cleanup: finished jobs/worktrees/routine logs (NOT project-file cleanup)")
    p_clean.add_argument("job_id", nargs="?")
    p_clean.add_argument("--apply", action="store_true", help="delete now; without it the sweep only lists")
    p_clean.add_argument("--discard", action="store_true",
                         help="with a job id: throw away worktree changes the lead has not applied")
    p_clean.add_argument("--keep-record", action="store_true", dest="keep_record",
                         help="with a job id: keep the job folder so collect still works")
    p_cleanup = subs.add_parser("cleanup", help="remove one finished job's worktree (same as clean JOB --keep-record)")
    p_cleanup.add_argument("job_id")
    p_cleanup.add_argument("--discard", action="store_true", help="remove the worktree even with unapplied work")
    p_stop = subs.add_parser("stop", help="stop a queued or running worker")
    p_stop.add_argument("job_id")
    p_routine = subs.add_parser("routine", help="run a deterministic task locally, with no AI call")
    p_routine.add_argument("name", nargs="?", help="routine name; omit it or pass --list to see them")
    p_routine.add_argument("--list", action="store_true", dest="list_routines",
                           help="print the declared routines and exit")
    p_consult = subs.add_parser("consult",
                                help="ask several workers for independent opinions, then record one decision")
    consult_subs = p_consult.add_subparsers(dest="consult_command")
    consult_subs.add_parser("list", help="one line per consultation, newest first")
    p_c_start = consult_subs.add_parser("start", help="open a consultation and launch one advisory worker per role")
    p_c_start.add_argument("--question", required=True, help="the question the team must decide")
    p_c_start.add_argument("--role", action="append", default=[], dest="roles",
                           help="role to include (repeatable); default: every role in dispatcher.json")
    p_c_start.add_argument("--engine", default="", help="engine for every role; default: each role's engine")
    p_c_start.add_argument("--model", default="")
    p_c_start.add_argument("--worktree", action=argparse.BooleanOptionalAction, default=None,
                           help="own git worktree per role; default: on in a git repository")
    p_c_start.add_argument("--base", default="HEAD", help="revision the worktrees start from (default HEAD)")
    p_c_add = consult_subs.add_parser("add", help="relaunch one role that failed or returned nothing")
    p_c_add.add_argument("consult_id")
    p_c_add.add_argument("--role", required=True)
    p_c_add.add_argument("--engine", default="")
    p_c_add.add_argument("--model", default="")
    p_c_synth = consult_subs.add_parser("synthesize",
                                        help="one chair worker turns the opinions into one recommendation")
    p_c_synth.add_argument("consult_id")
    p_c_synth.add_argument("--engine", default="")
    p_c_synth.add_argument("--model", default="")
    p_c_show = consult_subs.add_parser("show", help="question, every opinion, the synthesis and the decision")
    p_c_show.add_argument("consult_id")
    p_c_show.add_argument("--json", action="store_true")
    p_c_decide = consult_subs.add_parser("decide",
                                         help="record the decision; --start also launches its implementation")
    p_c_decide.add_argument("consult_id")
    p_c_decide.add_argument("--choice", required=True, help="the decision, one sentence")
    p_c_decide.add_argument("--why", required=True, help="the evidence or reasoning that wins")
    p_c_decide.add_argument("--dissent", default="", help="an opinion that lost, kept in the record")
    p_c_decide.add_argument("--next", default="", dest="next_step", help="the first concrete step")
    p_c_decide.add_argument("--engine", default="")
    p_c_decide.add_argument("--model", default="")
    p_c_decide.add_argument("--start", action="store_true", dest="start_impl",
                            help="launch the implementation as one more background job")
    p_c_close = consult_subs.add_parser("close", help="sweep the advisory jobs and worktrees, keep the record")
    p_c_close.add_argument("consult_id")
    p_c_close.add_argument("--discard", action="store_true",
                           help="throw away work an advisory worker left behind")
    p_c_close.add_argument("--keep-jobs", action="store_true", dest="keep_jobs",
                           help="keep the job folders so `collect` still works")
    p_c_prune = consult_subs.add_parser("prune",
                                        help="condense old closed consultations into one digest line each")
    p_c_prune.add_argument("--keep", type=int, default=10,
                           help="closed consultations to keep in full, newest first (default 10)")
    p_c_prune.add_argument("--apply", action="store_true",
                           help="write the digest and delete the folders; without it the sweep only lists")
    p_worker = subs.add_parser("__worker", help=argparse.SUPPRESS)
    p_worker.add_argument("job_id")
    return parser


def main():
    try:
        args = parser_main().parse_args()
        if args.command == "init":
            command_init(args)
        elif args.command == "doctor":
            command_doctor(args)
        elif args.command == "set-model":
            return command_set_model(args)
        elif args.command == "start":
            command_start(args)
        elif args.command == "status":
            command_status(args)
        elif args.command == "report":
            command_report(args)
        elif args.command == "collect":
            command_collect(args)
        elif args.command == "clean":
            command_clean(args)
        elif args.command == "cleanup":
            command_cleanup(args)
        elif args.command == "stop":
            command_stop(args)
        elif args.command == "consult":
            return command_consult(args)
        elif args.command == "routine":
            return command_routine(args)
        elif args.command == "__worker":
            return worker_main(args.job_id)
        return 0
    except KeyboardInterrupt:
        print("Interrupted", file=sys.stderr)
        return 130
    except Exception as exc:
        print("Error: %s" % exc, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
