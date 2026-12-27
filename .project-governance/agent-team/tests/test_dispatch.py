"""Tests for the agent-team dispatcher.

Run:  python -B -m unittest discover -s .project-governance/agent-team/tests
"""

import contextlib
import importlib.util
import io
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest

TOOL_DIR = pathlib.Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("agent_dispatch_under_test", TOOL_DIR / "agent_dispatch.py")
dispatch = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(dispatch)

GIT = shutil.which("git")


def git(args, cwd, no_eol=False):
    env = os.environ.copy()
    if no_eol:
        env.update(dispatch.NO_EOL)
    return subprocess.run(["git"] + args, cwd=str(cwd), capture_output=True, text=True,
                          encoding="utf-8", errors="replace", env=env, check=False)


def remove_tree(path):
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "rmdir", "/s", "/q", str(path)], capture_output=True)
    shutil.rmtree(path, ignore_errors=True)


@contextlib.contextmanager
def rooted(base):
    saved = (dispatch.ROOT, dispatch.WORKTREES, dispatch.JOBS)
    dispatch.ROOT = base
    dispatch.WORKTREES = base.parent / "wts"
    dispatch.JOBS = base.parent / "jobs"
    try:
        yield
    finally:
        dispatch.ROOT, dispatch.WORKTREES, dispatch.JOBS = saved


def make_lead_repo(base):
    """A lead tree whose disk is CRLF (as core.autocrlf=true checks it out) with pending work."""
    base.mkdir(parents=True)
    git(["init", "-q"], base)
    git(["config", "core.autocrlf", "true"], base)
    git(["config", "user.email", "tests@example.invalid"], base)
    git(["config", "user.name", "tests"], base)
    (base / "a.txt").write_bytes(b"one\ntwo\nthree\n")
    (base / "b.bin").write_bytes(b"\x00\x01binary\x00\xff")
    (base / "c.txt").write_bytes(b"c one\r\nc two\r\n")
    git(["add", "-A"], base)
    git(["commit", "-qm", "base"], base)
    (base / "a.txt").unlink()
    git(["checkout", "--", "a.txt"], base)
    (base / "a.txt").write_bytes(b"one\r\nLEAD\r\nthree\r\n")
    (base / "new.txt").write_text("lead new\n", encoding="utf-8")
    return base


class ProcessStateTests(unittest.TestCase):
    def test_own_process_runs(self):
        state, token = dispatch.process_state(os.getpid())
        self.assertEqual(state, "running")
        if os.name == "nt":
            self.assertIsNotNone(token)

    def test_exited_child_is_stopped(self):
        child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            self.assertEqual(dispatch.process_state(child.pid)[0], "running")
        finally:
            child.kill()
            child.wait()
        self.assertEqual(dispatch.process_state(child.pid)[0], "stopped")

    @unittest.skipUnless(os.name == "nt", "access-denied mapping is a Windows path")
    def test_access_denied_is_unknown_not_stopped(self):
        # PID 4 is System: OpenProcess fails with ERROR_ACCESS_DENIED (5), which
        # must not be read as "stopped" or a live worker's worktree gets removed.
        self.assertEqual(dispatch.process_state(4)[0], "unknown")

    @unittest.skipUnless(os.name == "nt", "pid identity check needs a creation token")
    def test_a_reused_pid_is_not_the_same_process(self):
        row = {"pid": os.getpid(), "pidStart": "1"}
        self.assertFalse(dispatch.same_process(row))


class StatusRecordingTests(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-"))
        self.addCleanup(remove_tree, self.tmp)
        self.old_jobs = dispatch.JOBS
        dispatch.JOBS = self.tmp / "jobs"
        self.addCleanup(setattr, dispatch, "JOBS", self.old_jobs)
        (dispatch.JOBS / "j").mkdir(parents=True)

    def test_atomic_json_concurrent_writers_leave_valid_json(self):
        target = self.tmp / "shared.json"
        errors = []

        def write(n):
            try:
                for i in range(25):
                    dispatch.atomic_json(target, {"writer": n, "i": i})
            except Exception as exc:  # pragma: no cover - surfaced through errors
                errors.append(exc)

        threads = [threading.Thread(target=write, args=(n,)) for n in range(8)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(errors, [])
        json.loads(target.read_text(encoding="utf-8"))
        leftovers = list(target.parent.glob("*.tmp"))
        self.assertEqual(leftovers, [])

    def test_a_terminal_state_is_not_overwritten_by_a_stale_running_write(self):
        dispatch.atomic_json(dispatch.status_path("j"), {"id": "j", "state": "completed", "exitCode": 0})
        dispatch.update_status("j", state="running")
        self.assertEqual(dispatch.read_json(dispatch.status_path("j"))["state"], "completed")


@unittest.skipUnless(GIT, "git is required")
class WorktreeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-git-"))
        self.addCleanup(remove_tree, self.tmp)
        self.base = make_lead_repo(self.tmp / "lead")
        (self.base.parent / "jobs" / "job1").mkdir(parents=True)

    def _start(self):
        with rooted(self.base):
            meta = dispatch.create_worktree("job1", "HEAD")
            (dispatch.JOBS / "job1" / "status.json").write_text(
                json.dumps({"id": "job1", "state": "completed"}), encoding="utf-8")
            (dispatch.JOBS / "job1" / "job.json").write_text(json.dumps({"id": "job1", **meta}), encoding="utf-8")
            return meta

    def test_seed_is_normalized_and_the_worker_diff_holds_only_worker_changes(self):
        meta = self._start()
        leak = set(meta["carried"])
        self.assertIn("M\ta.txt", leak)
        self.assertIn("A\tnew.txt", leak)
        blob = git(["cat-file", "-p", meta["baseTree"] + ":a.txt"], self.base).stdout
        self.assertEqual(blob.count("\r"), 0, "the captured tree must store normalized blobs")
        worktree = pathlib.Path(meta["worktree"])
        self.assertEqual((worktree / "a.txt").read_bytes(), b"one\nLEAD\nthree\n")
        with rooted(self.base):
            self.assertEqual(dispatch.worktree_changes(meta), [], "the lead's own seed is not a worker change")
        (worktree / "worker.txt").write_bytes(b"worker\r\n")
        git(["add", "worker.txt"], worktree)
        git(["commit", "-qm", "worker"], worktree)
        with rooted(self.base):
            self.assertEqual(dispatch.worktree_changes(meta), ["A\tworker.txt"])

    def test_cleanup_refuses_a_committed_worker_change_and_discard_removes_it(self):
        meta = self._start()
        worktree = pathlib.Path(meta["worktree"])
        # A Windows tool writes CRLF; the filters make that comparable to the
        # normalized base tree, so the change is reported as one file.
        (worktree / "worker.txt").write_bytes(b"worker\r\n")
        git(["add", "worker.txt"], worktree)
        git(["commit", "-qm", "worker"], worktree)
        self.assertEqual(git(["status", "--porcelain"], worktree).stdout, "",
                         "a committed worktree has a clean status, which is why cleanup must not use it")
        with rooted(self.base):
            args = type("Args", (), {"job_id": "job1", "discard": False})()
            with self.assertRaises(ValueError) as caught:
                dispatch.command_cleanup(args)
            self.assertIn("not applied", str(caught.exception))
            self.assertTrue(worktree.is_dir())
            dispatch.command_cleanup(type("Args", (), {"job_id": "job1", "discard": True})())
            self.assertFalse(worktree.is_dir())

    def test_the_worker_patch_applies_to_the_lead_with_the_lead_line_endings(self):
        meta = self._start()
        worktree = pathlib.Path(meta["worktree"])
        (worktree / "worker.txt").write_bytes(b"worker line\r\nworker two\r\n")
        harness = b"\x00\x02changed\x00\xfe"
        (worktree / "b.bin").write_bytes(harness)
        # Take the patch the dispatcher prints for the lead to apply, not one the
        # test builds itself, so the run's own apply command is what gets proven.
        with rooted(self.base):
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                dispatch.worktree_report(meta, True)
        text = output.getvalue()
        self.assertIn('apply --binary', text)
        patch = text.split("--- PATCH ---\n", 1)[1].split("\nApply into the lead's tree with:", 1)[0]
        self.assertIn("GIT binary patch", patch, "--binary must carry the bytes, not 'Binary files differ'")
        self.assertNotIn("Binary files", patch)
        patch_path = self.tmp / "worker.patch"
        patch_path.write_bytes(patch.encode("utf-8"))
        applied = git(["apply", "--binary", str(patch_path)], self.base)
        self.assertEqual(applied.returncode, 0, applied.stderr)
        self.assertEqual((self.base / "a.txt").read_bytes(), b"one\r\nLEAD\r\nthree\r\n")
        self.assertEqual((self.base / "worker.txt").read_bytes(), b"worker line\r\nworker two\r\n")
        self.assertEqual((self.base / "b.bin").read_bytes(), harness)
        self.assertEqual((self.base / "c.txt").read_bytes(), b"c one\r\nc two\r\n")
        changed = set(git(["diff", "--name-only"], self.base).stdout.split())
        self.assertEqual(changed, {"a.txt", "b.bin"},
                         "applying the patch must not rewrite untouched CRLF files")


class RoutineTests(unittest.TestCase):
    def test_every_routine_a_project_declares_is_well_formed(self):
        # Which presets exist is the project's business, so this suite never names them. This
        # repository's own ladder presets are pinned in tools/tests/test_team_config.py.
        declared = dispatch.routines()
        self.assertIsInstance(declared, dict)
        for name in declared:
            spec = dispatch.routine_spec(name)
            self.assertTrue(spec["steps"], name)

    def test_unknown_routine_is_refused(self):
        with self.assertRaises(ValueError):
            dispatch.command_routine(type("Args", (), {"name": "nope"})())

    def test_the_documented_list_flag_parses_and_names_every_routine(self):
        args = dispatch.parser_main().parse_args(["routine", "--list"])
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_routine(args)
        for name in dispatch.routines():
            self.assertIn(name, output.getvalue())

    def _with_project_config(self, routines):
        """Point the dispatcher at a throwaway project whose presets are `routines`."""
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-config-"))
        self.addCleanup(remove_tree, tmp)
        (tmp / "dispatcher.json").write_text(json.dumps({"routines": routines}, indent=2),
                                             encoding="utf-8")
        saved = (dispatch.CONFIG, dispatch.ROUTINE_LOGS, dispatch.ROOT)
        dispatch.CONFIG, dispatch.ROOT = tmp / "dispatcher.json", tmp
        dispatch.ROUTINE_LOGS = tmp / "routine"
        def restore():
            dispatch.CONFIG, dispatch.ROUTINE_LOGS, dispatch.ROOT = saved
        self.addCleanup(restore)
        return tmp

    def test_a_project_declares_its_own_routine_in_its_config(self):
        # The tool ships no commands of its own: the presets belong to the project, so a fresh
        # project can name its own check and `{python}` must reach that project's interpreter.
        self._with_project_config({
            "say": {"help": "print one line", "steps": [["{python}", "-c", "print('declared')"]],
                    "okExit": [0]}})
        args = dispatch.parser_main().parse_args(["routine", "say"])
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = dispatch.command_routine(args)
        self.assertEqual(code, 0)
        self.assertIn("declared", output.getvalue())

    def test_ok_exit_declares_which_codes_mean_the_check_answered(self):
        # A check can answer with a non-zero code, as a gate script does when it reports a red
        # gate. `okExit` is where a project says so; without it the same code is a failure.
        self._with_project_config({
            "answers": {"steps": [["{python}", "-c", "raise SystemExit(3)"]], "okExit": [0, 3]},
            "fails": {"steps": [["{python}", "-c", "raise SystemExit(3)"]]}})
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(dispatch.command_routine(type("Args", (), {"name": "answers"})()), 0)
            self.assertEqual(dispatch.command_routine(type("Args", (), {"name": "fails"})()), 1)

    def test_a_project_with_no_presets_says_so_instead_of_inventing_them(self):
        self._with_project_config({})
        args = dispatch.parser_main().parse_args(["routine", "--list"])
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(dispatch.command_routine(args), 0)
        self.assertIn("declares no deterministic routines", output.getvalue())

    def test_a_routine_keeps_only_its_newest_logs(self):
        # One log per run is the evidence of that run; older ones are a pile, not a record.
        self._with_project_config({
            "say": {"steps": [["{python}", "-c", "print('ok')"]], "okExit": [0]}})
        dispatch.ROUTINE_LOGS.mkdir(parents=True, exist_ok=True)
        for day in range(1, 8):
            (dispatch.ROUTINE_LOGS / ("2020010%d-000000-say.log" % day)).write_text(
                "old", encoding="utf-8")
        (dispatch.ROUTINE_LOGS / "20200101-000000-other.log").write_text("other", encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            self.assertEqual(dispatch.command_routine(type("Args", (), {"name": "say"})()), 0)
        names = sorted(path.name for path in dispatch.ROUTINE_LOGS.iterdir())
        self.assertEqual(len([n for n in names if n.endswith("-say.log")]),
                         dispatch.ROUTINE_LOG_KEEP)
        self.assertNotIn("20200101-000000-say.log", names, "the oldest run goes first")
        self.assertIn("20200107-000000-say.log", names, "the newest old run stays")
        self.assertIn("20200101-000000-other.log", names, "another routine's logs are untouched")
        self.assertIn("Pruned 3 older say log(s)", output.getvalue())


class EngineProbeTests(unittest.TestCase):
    """Presence proves the CLI exists; only a real invocation proves it can answer."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-probe-"))
        self.addCleanup(remove_tree, self.tmp)
        self.saved_engine_command = dispatch.engine_command
        self.saved_root = dispatch.ROOT
        dispatch.ROOT = self.tmp
        self.addCleanup(lambda: setattr(dispatch, "ROOT", self.saved_root))
        self.addCleanup(lambda: setattr(dispatch, "engine_command", self.saved_engine_command))

    def _probe(self, payload):
        def fake_engine_command(name, prompt_path, model=None):
            self.assertTrue(pathlib.Path(prompt_path).is_file(),
                            "the probe must hand the engine a task file, as a real job does")
            return [sys.executable, "-c", payload], {"timeoutSec": 30}
        dispatch.engine_command = fake_engine_command
        return dispatch.probe_engine("fake", {})

    def test_an_engine_that_answers_is_ok(self):
        ok, detail = self._probe("print('READY')")
        self.assertTrue(ok, detail)
        self.assertIn("answered in", detail)

    def test_the_removed_sdk_worker_names_the_fix(self):
        ok, detail = self._probe(
            "import sys; sys.stderr.write('sdk_worker_removed: SDK worker sessions are no longer supported.\\n'); "
            "raise SystemExit(42)")
        self.assertFalse(ok)
        self.assertIn("SDK worker sessions", detail)
        self.assertIn("1.1.80", detail)

    def test_a_nonzero_exit_keeps_its_first_stderr_line(self):
        ok, detail = self._probe("import sys; sys.stderr.write('boom\\n'); raise SystemExit(3)")
        self.assertFalse(ok)
        self.assertEqual(detail, "exit 3: boom")

    def test_an_empty_answer_is_a_failure_not_a_success(self):
        ok, detail = self._probe("pass")
        self.assertFalse(ok)
        self.assertIn("empty answer", detail)


class StartHintTests(unittest.TestCase):
    def test_the_empty_hint_names_an_installed_engine_and_parses_the_probe_flag(self):
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-hint-"))
        self.addCleanup(remove_tree, tmp)
        saved = (dispatch.JOBS, dispatch.load_config, dispatch.find_binary, dispatch.ROOT)
        dispatch.JOBS = tmp / "jobs"
        dispatch.load_config = lambda: json.loads(json.dumps(dispatch.DEFAULT_CONFIG))
        dispatch.find_binary = lambda binary: "C:/fake/opencode-cli" if binary == "opencode-cli" else None
        # The hint prints the dispatcher path relative to ROOT; run from the folder that holds
        # this module so the test holds wherever the team folder is copied.
        dispatch.ROOT = pathlib.Path(dispatch.__file__).resolve().parent

        def restore():
            dispatch.JOBS, dispatch.load_config, dispatch.find_binary, dispatch.ROOT = saved

        self.addCleanup(restore)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_status(type("Args", (), {"job_id": None})())
        hint = output.getvalue()
        self.assertIn("--engine opencode", hint)
        self.assertNotIn("--engine kilo", hint)
        self.assertTrue(dispatch.parser_main().parse_args(["doctor", "--probe"]).probe)

    def test_a_finished_job_names_the_next_command(self):
        tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-next-"))
        self.addCleanup(remove_tree, tmp)
        saved = (dispatch.JOBS, dispatch.ROOT)
        dispatch.JOBS = tmp / "jobs"
        dispatch.ROOT = tmp
        (dispatch.JOBS / "j1").mkdir(parents=True)
        (dispatch.JOBS / "j1" / "status.json").write_text(
            json.dumps({"id": "j1", "state": "completed", "engine": "opencode",
                        "createdAt": "2026-01-01T00:00:00Z"}), encoding="utf-8")
        (dispatch.JOBS / "j1" / "job.json").write_text(json.dumps({"id": "j1"}), encoding="utf-8")

        def restore():
            dispatch.JOBS, dispatch.ROOT = saved

        self.addCleanup(restore)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_status(type("Args", (), {"job_id": "j1"})())
        text = output.getvalue()
        self.assertIn("collect j1", text)
        self.assertIn("clean j1", text)


class EngineChoiceTests(unittest.TestCase):
    def _with_binaries(self, present):
        saved = dispatch.find_binary
        dispatch.find_binary = lambda binary: "C:/fake/" + binary if binary in present else None
        self.addCleanup(setattr, dispatch, "find_binary", saved)
        return json.loads(json.dumps(dispatch.DEFAULT_CONFIG))

    def test_the_first_installed_engine_is_chosen_and_a_request_wins(self):
        # Only qoder is installed: a configured engine that is not on PATH must be
        # skipped, or `start` would pick a CLI this machine cannot run.
        config = self._with_binaries({"qoder"})
        self.assertEqual(dispatch.choose_engine(config), "qoder")
        self.assertEqual(dispatch.choose_engine(config, "kilo"), "kilo")

    def test_no_installed_engine_is_refused_with_what_was_looked_for(self):
        config = self._with_binaries(set())
        with self.assertRaises(ValueError) as caught:
            dispatch.choose_engine(config)
        message = str(caught.exception)
        for name in ("opencode", "qoder", "kilo"):
            self.assertIn(name, message)


class CustomEngineTests(unittest.TestCase):
    """A CLI this tool has never heard of is configured in dispatcher.json, not coded here."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-custom-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = (dispatch.CONFIG, dispatch.ROOT)
        dispatch.ROOT = self.tmp
        self.addCleanup(lambda: (setattr(dispatch, "CONFIG", saved[0]),
                                 setattr(dispatch, "ROOT", saved[1])))

    def _configure(self, engines):
        dispatch.CONFIG = self.tmp / "dispatcher.json"
        dispatch.CONFIG.write_text(json.dumps({"engines": engines}), encoding="utf-8")

    def _task(self, text="Do the bounded task.\n"):
        task = self.tmp / "prompt.md"
        task.write_text(text, encoding="utf-8")
        return task

    def test_a_custom_engine_expands_every_placeholder(self):
        # {bin} keeps the executable in one place, {promptFile} hands over the task as a file,
        # and an inline {prompt} is passed through untouched: a task that mentions {model} is
        # user text, not a placeholder to rewrite.
        self._configure({"mine": {"type": "custom", "bin": sys.executable, "model": "m-1",
                                  "template": ["{bin}", "-c", "pass", "--task", "{promptFile}",
                                               "--model={model}", "{prompt}"]}})
        task = self._task("Do the bounded task. Keep {model} as written.\n")
        cmd, engine = dispatch.engine_command("mine", task)
        self.assertEqual(pathlib.Path(cmd[0]).resolve(), pathlib.Path(sys.executable).resolve())
        self.assertEqual(cmd[1:], ["-c", "pass", "--task", str(task.resolve()), "--model=m-1",
                                   "Do the bounded task. Keep {model} as written.\n"])
        self.assertEqual(engine["type"], "custom")
        override, _ = dispatch.engine_command("mine", task, "m-2")
        self.assertIn("--model=m-2", override)

    def test_a_part_that_expands_to_nothing_is_dropped(self):
        # An optional flag is written as one part, so an empty model removes it whole.
        self._configure({"mine": {"type": "custom", "bin": sys.executable, "model": "",
                                  "template": ["{bin}", "run", "--model={model}"]}})
        cmd, _ = dispatch.engine_command("mine", self._task())
        self.assertEqual(cmd[1:], ["run"])

    def test_a_custom_engine_without_a_template_names_what_is_missing(self):
        self._configure({"mine": {"type": "custom", "bin": sys.executable}})
        with self.assertRaises(ValueError) as caught:
            dispatch.engine_command("mine", self._task())
        self.assertIn("custom", str(caught.exception))
        self.assertIn("template", str(caught.exception))

    def test_a_template_that_expands_to_no_command_is_refused(self):
        self._configure({"mine": {"type": "custom", "bin": sys.executable, "model": "",
                                  "template": ["{model}"]}})
        with self.assertRaises(ValueError) as caught:
            dispatch.engine_command("mine", self._task())
        self.assertIn("mine", str(caught.exception))
        self.assertIn("no command", str(caught.exception))

    def test_the_start_flag_accepts_a_configured_engine_name(self):
        # The live round found `start --engine fake` refused by argparse's fixed choice list
        # before dispatcher.json was ever read.
        args = dispatch.parser_main().parse_args(
            ["start", "--engine", "mine", "--prompt", "do one thing"])
        self.assertEqual(args.engine, "mine")

    def test_a_custom_engine_is_chosen_when_it_is_the_only_one_installed(self):
        # Extending the team must not require a flag on every start: the configured engine's
        # own CLI is enough, for `start` and for the hint `status` prints.
        config = {"engines": {"opencode": {"bin": "opencode-cli"},
                              "mine": {"type": "custom", "bin": "my-cli", "template": ["{bin}"]}}}
        saved = dispatch.find_binary
        dispatch.find_binary = lambda binary: "C:/fake/" + binary if binary == "my-cli" else None
        self.addCleanup(setattr, dispatch, "find_binary", saved)
        self.assertEqual(dispatch.choose_engine(config), "mine")
        self.assertEqual(dispatch.suggested_engine(config), "mine")


class CleanTests(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-clean-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = (dispatch.ROOT, dispatch.JOBS, dispatch.ROUTINE_LOGS)
        dispatch.ROOT = self.tmp
        dispatch.JOBS = self.tmp / "jobs"
        dispatch.ROUTINE_LOGS = self.tmp / "routine"

        def restore():
            dispatch.ROOT, dispatch.JOBS, dispatch.ROUTINE_LOGS = saved

        self.addCleanup(restore)

    def _job(self, job_id="j1", state="completed"):
        directory = dispatch.JOBS / job_id
        directory.mkdir(parents=True)
        (directory / "status.json").write_text(
            json.dumps({"id": job_id, "state": state, "createdAt": "2026-01-01T00:00:00Z"}),
            encoding="utf-8")
        (directory / "job.json").write_text(json.dumps({"id": job_id}), encoding="utf-8")
        return directory

    @staticmethod
    def _args(job_id=None, apply=False, discard=False, keep_record=False):
        return type("Args", (), {"job_id": job_id, "apply": apply, "discard": discard,
                                 "keep_record": keep_record})()

    def test_the_sweep_lists_by_default_and_deletes_only_with_apply(self):
        directory = self._job()
        dispatch.ROUTINE_LOGS.mkdir(parents=True)
        (dispatch.ROUTINE_LOGS / "gates.log").write_text("x", encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_clean(self._args())
        self.assertTrue(directory.is_dir(), "a list must not delete anything")
        self.assertTrue((dispatch.ROUTINE_LOGS / "gates.log").exists())
        self.assertIn("Would remove", output.getvalue())
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(apply=True))
        self.assertFalse(directory.exists())
        self.assertFalse(dispatch.ROUTINE_LOGS.exists())

    def test_clean_of_one_job_keeps_the_record_only_when_asked(self):
        directory = self._job()
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_clean(self._args(job_id="j1", keep_record=True))
        self.assertTrue(directory.is_dir(), "--keep-record must leave collect working")
        self.assertIn("Record kept", output.getvalue())
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(job_id="j1"))
        self.assertFalse(directory.exists())

    def test_clean_refuses_a_job_that_is_still_running(self):
        self._job(state="running")
        with self.assertRaises(ValueError):
            dispatch.command_clean(self._args(job_id="j1"))

    def test_a_deleted_job_leaves_one_digest_line_not_its_transcript(self):
        directory = self._job()
        events = [json.dumps({"part": {"type": "text", "text": text}})
                  for text in ("Did the work.", "Second paragraph.")]
        (directory / "result.txt").write_text("\n".join(events), encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_clean(self._args(job_id="j1"))
        self.assertFalse(directory.exists())
        digest = (dispatch.JOBS / "digest.md").read_text(encoding="utf-8")
        self.assertIn("| job |", digest, "the first deletion writes the table header")
        self.assertIn("| j1 | completed |", digest)
        self.assertIn("Did the work.", digest)
        self.assertNotIn("Second paragraph.", digest, "one line, not the transcript")
        self.assertIn("One line kept in", output.getvalue())

    def test_each_condensed_job_appends_one_row_under_one_header(self):
        self._job("j1")
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(job_id="j1"))
        self._job("j2")
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(job_id="j2"))
        digest = (dispatch.JOBS / "digest.md").read_text(encoding="utf-8")
        self.assertEqual(digest.count("# Job digest"), 1)
        rows = [line for line in digest.splitlines()
                if line.startswith("| ") and not line.startswith(("| job |", "| ---"))]
        self.assertEqual(len(rows), 2)
        self.assertIn("| j1 |", rows[0])
        self.assertIn("| j2 |", rows[1])

    def test_a_kept_record_is_not_condensed(self):
        self._job()
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(job_id="j1", keep_record=True))
        self.assertFalse((dispatch.JOBS / "digest.md").exists())

    def test_a_job_without_a_worktree_does_not_claim_it_changed_nothing(self):
        # No worktree means the edits were never observable here, which is not "none".
        self._job()
        with contextlib.redirect_stdout(io.StringIO()):
            dispatch.command_clean(self._args(job_id="j1"))
        digest = (dispatch.JOBS / "digest.md").read_text(encoding="utf-8")
        row = next(line for line in digest.splitlines() if line.startswith("| j1 |"))
        self.assertIn("| - | no worktree |", row)

    def test_the_sweep_prices_the_bytes_it_would_free_and_deletes_nothing(self):
        directory = self._job()
        (directory / "result.txt").write_text("x" * 4096, encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_clean(self._args())
        text = output.getvalue()
        self.assertIn("KB", text)
        self.assertIn("total", text)
        self.assertTrue(directory.is_dir(), "a list must not delete anything")
        self.assertFalse((dispatch.JOBS / "digest.md").exists())


@unittest.skipUnless(GIT, "git is required")
class CleanWorktreeTests(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-clean-git-"))
        self.addCleanup(remove_tree, self.tmp)
        self.base = make_lead_repo(self.tmp / "lead")
        (self.base.parent / "jobs" / "job1").mkdir(parents=True)

    def test_the_sweep_keeps_a_worktree_that_holds_unapplied_work(self):
        with rooted(self.base):
            meta = dispatch.create_worktree("job1", "HEAD")
            (dispatch.JOBS / "job1" / "job.json").write_text(
                json.dumps({"id": "job1", **meta}), encoding="utf-8")
            (dispatch.JOBS / "job1" / "status.json").write_text(
                json.dumps({"id": "job1", "state": "completed"}), encoding="utf-8")
            worktree = pathlib.Path(meta["worktree"])
            (worktree / "worker.txt").write_bytes(b"worker\n")
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                dispatch.command_clean(type("Args", (), {"job_id": None, "apply": True, "discard": False,
                                                         "keep_record": False})())
            self.assertTrue(worktree.is_dir(), "unapplied work must survive the sweep")
            self.assertTrue((dispatch.JOBS / "job1").is_dir(), "its record must survive too")
            self.assertIn("Kept (unapplied work)", output.getvalue())

    def test_an_applied_worktree_is_swept_with_its_record(self):
        with rooted(self.base):
            meta = dispatch.create_worktree("job1", "HEAD")
            (dispatch.JOBS / "job1" / "job.json").write_text(
                json.dumps({"id": "job1", **meta}), encoding="utf-8")
            (dispatch.JOBS / "job1" / "status.json").write_text(
                json.dumps({"id": "job1", "state": "completed"}), encoding="utf-8")
            worktree = pathlib.Path(meta["worktree"])
            with contextlib.redirect_stdout(io.StringIO()):
                dispatch.command_clean(type("Args", (), {"job_id": None, "apply": True, "discard": False,
                                                         "keep_record": False})())
            self.assertFalse(worktree.is_dir())
            self.assertFalse((dispatch.JOBS / "job1").exists())

    def test_a_discarded_worktree_is_named_in_the_digest(self):
        # The line must say the work was thrown away, not read as if it had been applied.
        with rooted(self.base):
            meta = dispatch.create_worktree("job1", "HEAD")
            (dispatch.JOBS / "job1" / "job.json").write_text(
                json.dumps({"id": "job1", **meta}), encoding="utf-8")
            (dispatch.JOBS / "job1" / "status.json").write_text(
                json.dumps({"id": "job1", "state": "completed"}), encoding="utf-8")
            worktree = pathlib.Path(meta["worktree"])
            (worktree / "worker.txt").write_bytes(b"worker\n")
            with contextlib.redirect_stdout(io.StringIO()):
                dispatch.command_clean(type("Args", (), {"job_id": "job1", "apply": False,
                                                         "discard": True, "keep_record": False})())
            self.assertFalse(worktree.is_dir())
            digest = (dispatch.JOBS / "digest.md").read_text(encoding="utf-8")
            self.assertIn("| discarded |", digest)
            self.assertIn("worker.txt", digest)


if __name__ == "__main__":
    unittest.main()


class ConsultTests(unittest.TestCase):
    """A consultation is the team's decision record: opinions in, one decision out, kept."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-consult-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = (dispatch.CONSULTS, dispatch.JOBS, dispatch.ROOT, dispatch.CONFIG,
                 dispatch.load_config, dispatch.find_binary, dispatch.start_job)
        dispatch.CONSULTS = self.tmp / "consults"
        dispatch.JOBS = self.tmp / "jobs"
        dispatch.ROOT = self.tmp
        dispatch.CONFIG = self.tmp / "dispatcher.json"
        self.config = json.loads(json.dumps(dispatch.DEFAULT_CONFIG))
        self.config["consult"]["roles"] = {
            "architect": {"engine": "", "model": "", "brief": "Design it."},
            "critic": {"engine": "", "model": "", "brief": "Attack it."},
            "pragmatist": {"engine": "", "model": "", "brief": "Shrink it."},
        }
        self.config["consult"]["chair"] = "architect"
        dispatch.load_config = lambda: json.loads(json.dumps(self.config))
        dispatch.find_binary = lambda binary: "C:/fake/" + str(binary)
        self.calls = []
        self.addCleanup(self._restore, saved)

    def _restore(self, saved):
        (dispatch.CONSULTS, dispatch.JOBS, dispatch.ROOT, dispatch.CONFIG,
         dispatch.load_config, dispatch.find_binary, dispatch.start_job) = saved

    def _fake_start(self, fail_at=None):
        def fake(task, engine="", model="", scope="", worktree=None, base="HEAD", tags=None):
            if fail_at is not None and len(self.calls) == fail_at:
                raise RuntimeError("engine refused to start")
            job_id = "job%d" % (len(self.calls) + 1)
            self.calls.append({"task": task, "engine": engine, "model": model, "scope": scope,
                               "worktree": worktree, "tags": tags or {}})
            directory = dispatch.JOBS / job_id
            directory.mkdir(parents=True)
            meta = {"id": job_id, "engine": engine or "opencode", "worktree": "",
                    "baseRev": "x", "baseTree": "x", "tags": tags or {}}
            (directory / "job.json").write_text(json.dumps(meta), encoding="utf-8")
            (directory / "status.json").write_text(json.dumps(
                {"id": job_id, "state": "queued", "engine": engine or "opencode",
                 "createdAt": "2026-01-01T00:00:0%dZ" % len(self.calls)}), encoding="utf-8")
            return job_id, engine or "opencode", {}

        dispatch.start_job = fake

    def _finish(self, job_id, text, state="completed", exit_code=0):
        directory = dispatch.JOBS / job_id
        if text is not None:
            event = {"part": {"type": "text", "text": text}}
            (directory / "result.txt").write_text(json.dumps(event) + "\n", encoding="utf-8")
        status = json.loads((directory / "status.json").read_text(encoding="utf-8"))
        status.update({"state": state, "exitCode": exit_code, "finishedAt": "2026-01-01T00:00:09Z"})
        (directory / "status.json").write_text(json.dumps(status), encoding="utf-8")

    def _args(self, argv):
        return dispatch.parser_main().parse_args(argv)

    def _run(self, argv):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_consult(self._args(argv))
        return output.getvalue()

    def _start(self, question="Which store should hold sessions?"):
        self._fake_start()
        self._run(["consult", "start", "--question", question])
        return dispatch.iter_consults()[0]

    def _answer_all(self):
        if not dispatch.iter_consults():
            self._start()
        record = dispatch.iter_consults()[0]
        for job_id, text in zip(("job1", "job2", "job3"),
                                ("Recommendation: A\nWhy: one",
                                 "Recommendation: B\nWhy: two",
                                 "Recommendation: C\nWhy: three")):
            self._finish(job_id, text)
        return record

    def test_start_opens_one_read_only_job_per_role(self):
        record = self._start()
        self.assertEqual(record["state"], "open")
        self.assertEqual(record["roles"], ["architect", "critic", "pragmatist"])
        self.assertEqual(len(self.calls), 3)
        for call in self.calls:
            role = call["tags"]["role"]
            self.assertEqual(call["tags"]["consult"], record["id"])
            self.assertIn("consultation, not an implementation task", call["task"])
            self.assertIn("Do not create, edit or delete any file", call["task"])
            self.assertIn("Your role: " + role, call["task"])
            self.assertIn("Answer in exactly this shape", call["task"])
            self.assertIn("Which store should hold sessions?", call["task"])
        self.assertTrue((dispatch.CONSULTS / record["id"] / "question.md").exists())

    def test_an_unknown_role_is_refused_before_anything_is_launched(self):
        self._fake_start()
        args = self._args(["consult", "start", "--question", "q",
                           "--role", "architect", "--role", "wizard"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("wizard", str(caught.exception))
        self.assertIn("architect", str(caught.exception))
        self.assertEqual(self.calls, [])
        self.assertFalse(dispatch.CONSULTS.exists() and any(dispatch.CONSULTS.iterdir()))

    def test_one_role_is_not_a_consultation(self):
        self._fake_start()
        args = self._args(["consult", "start", "--question", "q", "--role", "critic"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("at least two roles", str(caught.exception))
        self.assertEqual(self.calls, [])

    def test_start_refuses_when_the_roles_do_not_fit_the_slots(self):
        self._fake_start()
        self.config["maxConcurrent"] = 2
        args = self._args(["consult", "start", "--question", "q"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        message = str(caught.exception)
        self.assertIn("3 roles", message)
        self.assertIn("0 of 2", message)
        self.assertEqual(self.calls, [])

    def test_a_role_naming_an_uninstalled_engine_names_the_role_and_the_engine(self):
        self.config["consult"]["roles"]["critic"]["engine"] = "gone"
        self.config["engines"]["gone"] = {"type": "custom", "bin": "missing-cli", "template": ["{bin}"]}
        dispatch.find_binary = lambda binary: None if binary == "missing-cli" else "C:/fake/" + str(binary)
        self._fake_start()
        args = self._args(["consult", "start", "--question", "q"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        message = str(caught.exception)
        self.assertIn("critic", message)
        self.assertIn("gone", message)
        self.assertIn("doctor", message)
        self.assertEqual(self.calls, [])

    def test_a_failed_launch_discards_the_record_and_the_jobs_it_started(self):
        self._fake_start(fail_at=1)
        args = self._args(["consult", "start", "--question", "q"])
        with self.assertRaises(RuntimeError):
            dispatch.command_consult(args)
        self.assertEqual(len(self.calls), 1)
        self.assertFalse(dispatch.CONSULTS.exists() and any(dispatch.CONSULTS.iterdir()))
        self.assertFalse((dispatch.JOBS / "job1").exists())

    def test_a_role_uses_its_configured_engine_and_model(self):
        self.config["consult"]["roles"]["critic"]["engine"] = "qoder"
        self.config["consult"]["roles"]["critic"]["model"] = "m-9"
        self._start()
        critic = next(call for call in self.calls if call["tags"]["role"] == "critic")
        self.assertEqual((critic["engine"], critic["model"]), ("qoder", "m-9"))

    def test_synthesize_refuses_while_a_role_is_still_running(self):
        record = self._start()
        self._finish("job1", "Recommendation: A")
        self._finish("job2", "Recommendation: B")
        args = self._args(["consult", "synthesize", record["id"]])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("pragmatist (job3) is queued", str(caught.exception))
        self.assertEqual(len(self.calls), 3)

    def test_synthesize_needs_two_opinions_and_names_the_repair(self):
        record = self._start()
        self._finish("job1", "Recommendation: A")
        self._finish("job2", None, state="failed", exit_code=1)
        self._finish("job3", "", state="completed", exit_code=0)
        args = self._args(["consult", "synthesize", record["id"]])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        message = str(caught.exception)
        self.assertIn("at least two opinions", message)
        self.assertIn("consult add", message)
        self.assertIn("pragmatist=failed", message)
        self.assertEqual(len(self.calls), 3)

    def test_the_chair_prompt_carries_every_opinion_and_is_recorded(self):
        record = self._answer_all()
        out = self._run(["consult", "synthesize", record["id"]])
        chair = self.calls[-1]
        self.assertEqual(chair["tags"]["role"], "chair")
        self.assertEqual(chair["tags"]["consult"], record["id"])
        for text in ("### architect", "### critic", "### pragmatist",
                     "Recommendation: A", "Recommendation: B", "Recommendation: C",
                     "Weigh them against each other"):
            self.assertIn(text, chair["task"])
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["state"], "synthesizing")
        self.assertEqual(saved["chairJob"], "job4")
        self.assertIn("consult show " + record["id"], out)

    def test_show_captures_a_finished_opinion_into_the_record(self):
        record = self._start()
        self._finish("job1", "Recommendation: A\nWhy: B")
        out = self._run(["consult", "show", record["id"]])
        path = dispatch.CONSULTS / record["id"] / "opinions" / "architect.md"
        body = path.read_text(encoding="utf-8")
        self.assertIn("- job: job1 (opencode, exit 0)", body)
        self.assertIn("Recommendation: A", body)
        self.assertIn("--- OPINION architect ---", out)
        self.assertIn("(no opinion yet)", out)

    def test_show_json_carries_the_opinions_and_the_consultation(self):
        record = self._start()
        self._finish("job1", "Recommendation: JSON answer")
        out = self._run(["consult", "show", record["id"], "--json"])
        payload = json.loads(out)
        self.assertEqual(payload["record"]["id"], record["id"])
        self.assertEqual(payload["opinions"]["architect"]["text"], "Recommendation: JSON answer")
        self.assertEqual(payload["opinions"]["critic"]["state"], "queued")

    def test_decide_refuses_while_a_participant_is_running(self):
        record = self._start()
        args = self._args(["consult", "decide", record["id"], "--choice", "x", "--why", "y"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("pragmatist (job3) is queued", str(caught.exception))
        self.assertIsNone(dispatch.consult_record(record["id"])["decision"])

    def test_decide_records_the_choice_why_dissent_and_next_step(self):
        record = self._answer_all()
        self._run(["consult", "decide", record["id"], "--choice", "Keep SQLite",
                   "--why", "Zero new services.", "--dissent", "Redis is faster.",
                   "--next", "Add the session table."])
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["state"], "decided")
        self.assertEqual(saved["decision"]["choice"], "Keep SQLite")
        self.assertEqual(saved["decision"]["opinions"], ["architect", "critic", "pragmatist"])
        self.assertFalse(saved["decision"]["synthesis"])
        self.assertEqual(saved["implementationJob"], "")
        self.assertEqual(len(self.calls), 3)
        body = (dispatch.CONSULTS / record["id"] / "decision.md").read_text(encoding="utf-8")
        for text in ("## Decision", "Keep SQLite", "Zero new services.", "Redis is faster.",
                     "Add the session table.", "opinions weighed: architect, critic, pragmatist"):
            self.assertIn(text, body)

    def test_decide_start_launches_the_implementation_with_the_decision(self):
        record = self._answer_all()
        self._run(["consult", "synthesize", record["id"]])
        self._finish("job4", "Decision: Keep SQLite\nWhy: no service")
        self._run(["consult", "decide", record["id"], "--choice", "Keep SQLite",
                   "--why", "Zero new services.", "--next", "Add the session table.", "--start"])
        implementation = self.calls[-1]
        self.assertEqual(implementation["tags"]["role"], "implementation")
        for text in ("Implement the decision", "Question the team was asked", "Keep SQLite",
                     "Zero new services.", "Add the session table.", "Chair synthesis (reference)"):
            self.assertIn(text, implementation["task"])
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["implementationJob"], "job5")
        self.assertEqual(saved["decision"]["engine"], "opencode")
        self.assertTrue(saved["decision"]["synthesis"])
        self.assertTrue((dispatch.CONSULTS / record["id"] / "synthesis.md").exists())

    def test_a_second_decision_is_refused(self):
        record = self._answer_all()
        self._run(["consult", "decide", record["id"], "--choice", "one", "--why", "because"])
        args = self._args(["consult", "decide", record["id"], "--choice", "two", "--why", "because"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("already decided", str(caught.exception))
        self.assertEqual(dispatch.consult_record(record["id"])["decision"]["choice"], "one")

    def test_add_relaunches_a_role_that_returned_nothing_and_digests_the_old_job(self):
        record = self._start()
        self._finish("job1", None, state="failed", exit_code=1)
        self._finish("job2", "Recommendation: B")
        self._finish("job3", "Recommendation: C")
        self._run(["consult", "add", record["id"], "--role", "architect"])
        self.assertEqual(len(self.calls), 4)
        self.assertEqual(self.calls[-1]["tags"]["role"], "architect")
        self.assertFalse((dispatch.JOBS / "job1").exists())
        self.assertIn("job1", (dispatch.JOBS / "digest.md").read_text(encoding="utf-8"))
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["participants"]["architect"], "job4")

    def test_add_refuses_to_replace_an_opinion_that_exists(self):
        record = self._start()
        self._finish("job1", "Recommendation: A")
        args = self._args(["consult", "add", record["id"], "--role", "architect"])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        self.assertIn("already returned an opinion", str(caught.exception))
        self.assertEqual(len(self.calls), 3)

    def test_close_refuses_work_it_was_not_told_to_discard(self):
        record = self._answer_all()
        meta_path = dispatch.JOBS / "job1" / "job.json"
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
        meta["worktree"] = str(self.tmp / "wt1")
        (self.tmp / "wt1").mkdir()
        meta_path.write_text(json.dumps(meta), encoding="utf-8")
        saved_blocker, saved_remove = dispatch.worktree_blocker, dispatch.remove_worktree
        dispatch.worktree_blocker = lambda meta: "M\ta.txt" if meta.get("worktree") else ""
        dispatch.remove_worktree = lambda meta: "removed (test)"
        self.addCleanup(setattr, dispatch, "worktree_blocker", saved_blocker)
        self.addCleanup(setattr, dispatch, "remove_worktree", saved_remove)
        args = self._args(["consult", "close", record["id"]])
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(args)
        message = str(caught.exception)
        self.assertIn("advisory worker changed files", message)
        self.assertIn("--discard", message)
        self.assertEqual(dispatch.consult_record(record["id"])["state"], "open")
        self.assertTrue((dispatch.JOBS / "job1").exists())

    def test_close_sweeps_the_advisory_jobs_and_keeps_the_record(self):
        record = self._answer_all()
        self._run(["consult", "synthesize", record["id"]])
        self._finish("job4", "Decision: keep SQLite")
        self._run(["consult", "decide", record["id"], "--choice", "Keep SQLite", "--why", "Because."])
        out = self._run(["consult", "close", record["id"]])
        self.assertIn("closed", out)
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["state"], "closed")
        for job_id in ("job1", "job2", "job3", "job4"):
            self.assertFalse((dispatch.JOBS / job_id).exists())
        for name in ("question.md", "synthesis.md", "decision.md",
                     "opinions/architect.md", "opinions/critic.md", "opinions/pragmatist.md"):
            self.assertTrue((dispatch.CONSULTS / record["id"] / name).exists(), name)
        digest = (dispatch.JOBS / "digest.md").read_text(encoding="utf-8")
        for job_id in ("job1", "job2", "job3", "job4"):
            self.assertIn(job_id, digest)
        self.assertIn("consultant", digest)

    def test_close_reads_the_answers_into_the_record_before_it_sweeps(self):
        # A close without a prior `show` must still keep what the workers said: the job folders
        # are the only copy, and close deletes them.
        record = self._answer_all()
        self._run(["consult", "synthesize", record["id"]])
        self._finish("job4", "Decision: keep SQLite")
        self._run(["consult", "close", record["id"]])
        saved = dispatch.consult_record(record["id"])
        self.assertEqual(saved["captured"], {"architect": "completed", "critic": "completed",
                                             "pragmatist": "completed"})
        body = (dispatch.CONSULTS / record["id"] / "opinions" / "critic.md").read_text(encoding="utf-8")
        self.assertIn("Recommendation: B", body)
        synthesis = (dispatch.CONSULTS / record["id"] / "synthesis.md").read_text(encoding="utf-8")
        self.assertIn("Decision: keep SQLite", synthesis)

    def test_show_after_close_keeps_the_answers_the_sweep_removed(self):
        # Reading a closed record again must not replace its opinion and synthesis files with
        # "(no opinion: ?)" just because the participant folders are gone.
        record = self._answer_all()
        self._run(["consult", "synthesize", record["id"]])
        self._finish("job4", "Decision: keep SQLite")
        self._run(["consult", "decide", record["id"], "--choice", "Keep SQLite", "--why", "Because."])
        self._run(["consult", "close", record["id"]])
        payload = json.loads(self._run(["consult", "show", record["id"], "--json"]))
        self.assertEqual(payload["opinions"]["critic"]["text"], "Recommendation: B\nWhy: two")
        self.assertEqual(payload["synthesis"], "Decision: keep SQLite")
        self.assertEqual(payload["record"]["captured"],
                         {"architect": "completed", "critic": "completed", "pragmatist": "completed"})
        for role in ("architect", "critic", "pragmatist"):
            body = (dispatch.CONSULTS / record["id"] / "opinions" / (role + ".md")).read_text(encoding="utf-8")
            self.assertNotIn("(no opinion", body)
        synthesis = (dispatch.CONSULTS / record["id"] / "synthesis.md").read_text(encoding="utf-8")
        self.assertNotIn("(no synthesis", synthesis)

    def test_clean_keeps_an_open_consultations_participants(self):
        record = self._answer_all()
        out = self._run(["consult", "list"])
        self.assertIn(record["id"], out)
        self.assertIn("open", out)
        sweep = io.StringIO()
        args = type("Args", (), {"job_id": None, "apply": False, "discard": False,
                                 "keep_record": False})()
        with contextlib.redirect_stdout(sweep):
            dispatch.command_clean(args)
        self.assertIn("their consultation is still open", sweep.getvalue())
        self.assertIn("consult close " + record["id"], sweep.getvalue())
        args = type("Args", (), {"job_id": "job1", "apply": False, "discard": False,
                                 "keep_record": False})()
        with self.assertRaises(ValueError) as caught:
            dispatch.command_clean(args)
        self.assertIn("belongs to consultation " + record["id"], str(caught.exception))
        self.assertTrue((dispatch.JOBS / "job1").exists())

    def test_an_unknown_consultation_id_is_refused(self):
        with self.assertRaises(ValueError) as caught:
            dispatch.command_consult(self._args(["consult", "show", "missing"]))
        self.assertIn("Unknown consultation ID", str(caught.exception))


RETIRED_THEN_ANSWERS = (
    "import sys\n"
    "model = sys.argv[1]\n"
    "if model == 'retired':\n"
    "    sys.stderr.write('error: model not found: retired\\n')\n"
    "    raise SystemExit(1)\n"
    "print('READY')\n"
)
ALWAYS_FAILS = (
    "import sys\n"
    "sys.stderr.write('boom\\n')\n"
    "raise SystemExit(3)\n"
)


class ModelFallbackTests(unittest.TestCase):
    """A retired model moves the job to the next candidate; a task failure never does."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-model-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = (dispatch.ROOT, dispatch.JOBS, dispatch.engine_command)
        dispatch.ROOT = self.tmp
        dispatch.JOBS = self.tmp / "jobs"
        self.calls = []
        self.addCleanup(self._restore, saved)

    def _restore(self, saved):
        dispatch.ROOT, dispatch.JOBS, dispatch.engine_command = saved

    def _engine(self, script):
        def fake(name, prompt_path, model=None):
            self.assertTrue(pathlib.Path(prompt_path).is_file(),
                            "the candidate must run against the job's own task file")
            self.calls.append(model or "")
            return ([sys.executable, "-c", script, model or ""],
                    {"model": "retired", "models": ["free"], "timeoutSec": 30})
        dispatch.engine_command = fake

    def _job(self, model="retired"):
        directory = dispatch.JOBS / "j1"
        directory.mkdir(parents=True)
        (directory / "job.json").write_text(json.dumps(
            {"id": "j1", "engine": "fake", "model": model, "worktree": ""}), encoding="utf-8")
        (directory / "prompt.md").write_text("do the task\n", encoding="utf-8")
        return directory

    def test_the_probe_names_the_model_that_answered(self):
        self._engine(RETIRED_THEN_ANSWERS)
        ok, detail = dispatch.probe_engine("fake", {"model": "retired", "models": ["free"]})
        self.assertTrue(ok, detail)
        self.assertIn("with model free", detail)
        self.assertEqual(self.calls, ["retired", "free"])

    def test_the_probe_keeps_a_task_failure_terminal(self):
        self._engine(ALWAYS_FAILS)
        ok, detail = dispatch.probe_engine("fake", {"model": "retired", "models": ["free"]})
        self.assertFalse(ok)
        self.assertEqual(detail, "exit 3: boom")
        self.assertEqual(self.calls, ["retired"], "a task error must not try another model")

    def test_a_worker_moves_to_the_fallback_and_records_both_attempts(self):
        self._engine(RETIRED_THEN_ANSWERS)
        directory = self._job()
        self.assertEqual(dispatch.worker_main("j1"), 0)
        status = json.loads((directory / "status.json").read_text(encoding="utf-8"))
        self.assertEqual(status["state"], "completed")
        self.assertEqual(status["model"], "free")
        self.assertEqual([item["model"] for item in status["modelAttempts"]], ["retired", "free"])
        self.assertIn("model not found", status["modelAttempts"][0]["unavailable"])
        self.assertIn("READY", (directory / "result.txt").read_text(encoding="utf-8"))

    def test_a_worker_keeps_a_task_failure_on_the_model_that_hit_it(self):
        self._engine(ALWAYS_FAILS)
        directory = self._job()
        self.assertEqual(dispatch.worker_main("j1"), 3)
        status = json.loads((directory / "status.json").read_text(encoding="utf-8"))
        self.assertEqual(status["state"], "failed")
        self.assertEqual(status["exitCode"], 3)
        self.assertEqual(len(status["modelAttempts"]), 1)
        self.assertEqual(set(self.calls), {"retired"}, "a task error must not try another model")


class SetModelTests(unittest.TestCase):
    """`set-model` is the manual route when no fallback is configured."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-setmodel-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = dispatch.CONFIG
        dispatch.CONFIG = self.tmp / "dispatcher.json"
        self.addCleanup(setattr, dispatch, "CONFIG", saved)

    def _run(self, **values):
        args = type("Args", (), {"list": False, "engine": "", "model": "",
                                 "fallbacks": None, "clear_fallbacks": False})
        for key, value in values.items():
            setattr(args, key, value)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_set_model(args)
        return output.getvalue()

    def test_list_names_every_engine_its_model_and_its_fallbacks(self):
        dispatch.atomic_json(dispatch.CONFIG, {"engines": {"opencode": {
            "model": "free-one", "models": ["free-two", "free-three"]}}})
        output = self._run(list=True)
        self.assertIn("opencode: model=free-one fallbacks=[free-two, free-three]", output)
        self.assertIn("(CLI default)", output)

    def test_set_writes_the_model_and_fallbacks_and_keeps_the_rest_of_the_config(self):
        dispatch.atomic_json(dispatch.CONFIG, {"maxConcurrent": 2, "engines": {
            "opencode": {"model": "old", "models": ["older"]}}})
        output = self._run(engine="opencode", model="free-new", fallbacks="free-a, free-b")
        raw = json.loads(dispatch.CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(raw["engines"]["opencode"]["model"], "free-new")
        self.assertEqual(raw["engines"]["opencode"]["models"], ["free-a", "free-b"])
        self.assertEqual(raw["maxConcurrent"], 2)
        self.assertIn("Candidates in order: free-new, free-a, free-b", output)

    def test_clear_fallbacks_empties_the_list_but_keeps_the_model(self):
        dispatch.atomic_json(dispatch.CONFIG, {"engines": {"opencode": {
            "model": "old", "models": ["older"]}}})
        self._run(engine="opencode", model="free-new", clear_fallbacks=True)
        raw = json.loads(dispatch.CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(raw["engines"]["opencode"]["models"], [])
        self.assertEqual(raw["engines"]["opencode"]["model"], "free-new")

    def test_an_unknown_engine_is_refused_before_anything_is_written(self):
        with self.assertRaises(ValueError) as caught:
            self._run(engine="missing", model="free")
        self.assertIn("Unknown engine", str(caught.exception))
        self.assertFalse(dispatch.CONFIG.exists())

    def test_an_invalid_config_is_refused_and_left_byte_for_byte(self):
        dispatch.CONFIG.write_text("[]", encoding="utf-8")
        with self.assertRaises(ValueError) as caught:
            self._run(engine="opencode", model="free")
        self.assertIn("must hold a JSON object", str(caught.exception))
        self.assertEqual(dispatch.CONFIG.read_text(encoding="utf-8"), "[]")


class ConsultPruneTests(unittest.TestCase):
    """Closed consultations condense to one digest line; open ones are never touched."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="aether-dispatch-prune-"))
        self.addCleanup(remove_tree, self.tmp)
        saved = dispatch.CONSULTS
        dispatch.CONSULTS = self.tmp / "consults"
        self.addCleanup(setattr, dispatch, "CONSULTS", saved)

    def _consult(self, consult_id, created, state, question, choice=""):
        directory = dispatch.CONSULTS / consult_id
        directory.mkdir(parents=True)
        record = {"id": consult_id, "createdAt": created, "state": state, "question": question,
                  "decision": {"choice": choice} if choice else None}
        if state == "closed":
            record["closedAt"] = created
        (directory / "consult.json").write_text(json.dumps(record), encoding="utf-8")
        (directory / "question.md").write_text("# Question\n\n" + question + "\n", encoding="utf-8")
        return directory

    def _prune(self, keep, apply):
        args = type("Args", (), {"keep": keep, "apply": apply})()
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            dispatch.command_consult_prune(args)
        return output.getvalue()

    def test_the_dry_run_names_the_line_and_deletes_nothing(self):
        self._consult("old", "2026-01-01T00:00:00Z", "closed", "Which store holds sessions?", "A")
        self._consult("new", "2026-01-02T00:00:00Z", "closed", "Which queue shape?", "B")
        output = self._prune(keep=1, apply=False)
        self.assertIn("Would condense 1 closed consultation(s)", output)
        self.assertIn("Which store holds sessions?", output)
        self.assertIn("Decision: A", output)
        self.assertTrue((dispatch.CONSULTS / "old").is_dir())
        self.assertFalse((dispatch.CONSULTS / dispatch.CONSULT_DIGEST).exists())

    def test_apply_keeps_the_newest_keeps_open_ones_and_writes_the_digest_oldest_first(self):
        self._consult("alpha", "2026-01-01T00:00:00Z", "closed", "Which store holds sessions?", "A")
        self._consult("bravo", "2026-01-02T00:00:00Z", "closed", "Which body limit holds?", "M")
        self._consult("charlie", "2026-01-03T00:00:00Z", "closed", "Which queue shape?", "B")
        self._consult("open", "2026-01-04T00:00:00Z", "open", "Which scheduler?")
        # Two lines in one sweep make their order observable; one would pin nothing.
        self.assertIn("Condensed 2", self._prune(keep=1, apply=True))
        self.assertFalse((dispatch.CONSULTS / "alpha").exists())
        self.assertFalse((dispatch.CONSULTS / "bravo").exists())
        self.assertTrue((dispatch.CONSULTS / "charlie").is_dir())
        self.assertTrue((dispatch.CONSULTS / "open").is_dir())
        digest = (dispatch.CONSULTS / dispatch.CONSULT_DIGEST).read_text(encoding="utf-8")
        self.assertIn("alpha", digest)
        self.assertNotIn("charlie", digest)
        self.assertIn("Which store holds sessions?", digest)
        self.assertLess(digest.index("alpha"), digest.index("bravo"),
                        "the digest reads oldest first even though the sweep starts newest")
        self._prune(keep=0, apply=True)
        digest = (dispatch.CONSULTS / dispatch.CONSULT_DIGEST).read_text(encoding="utf-8")
        self.assertLess(digest.index("bravo"), digest.index("charlie"))
        self.assertTrue((dispatch.CONSULTS / "open").is_dir())

    def test_a_second_header_is_not_written_when_the_digest_grows(self):
        self._consult("a", "2026-01-01T00:00:00Z", "closed", "One question?", "A")
        self._consult("b", "2026-01-02T00:00:00Z", "closed", "Two question?", "B")
        self._prune(keep=0, apply=True)
        digest = (dispatch.CONSULTS / dispatch.CONSULT_DIGEST).read_text(encoding="utf-8")
        self.assertEqual(digest.count("# Consultation digest"), 1)
