"""Tests for initialising one neutral governance tree, agent team included.

`init` must be usable for any repository: the files it writes carry no knowledge of this project,
and the agent team is installed as a copy of the dispatcher rather than as a reference to this
repository. These tests pin the parts a new project depends on - the copied dispatcher runs, its
own `init` writes the config and handoff, the ignore block is written exactly once, and a tree with
no dispatcher to copy still receives complete governance. A second run is a repair: it fills the
gaps and keeps the project's own copies, and running the script with no command asks for the folder
instead of failing on argparse.

    python -B -m unittest discover -s .project-governance/tools/tests
"""
import contextlib
import importlib.util
import io
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True

TOOLS = Path(__file__).resolve().parents[1]
TOOL = TOOLS / "project_governance_bootstrap.py"
SOURCE_TEAM = TOOLS.parent / "agent-team"
spec = importlib.util.spec_from_file_location("project_governance_bootstrap", TOOL)
pgb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pgb)


def temp_root():
    """A temporary directory with no ledger in it or above it."""
    path = Path(tempfile.mkdtemp(prefix="aether-governance-"))
    if pgb.locate_ledger(path) is not None:
        shutil.rmtree(path, ignore_errors=True)
        raise unittest.SkipTest(f"{path} already has a ledger in an ancestor directory")
    return path


class AgentTeamScaffoldTest(unittest.TestCase):
    def setUp(self):
        self.addCleanup(lambda: shutil.rmtree(self.root, ignore_errors=True))
        self.root = temp_root()
        self.gov = self.root / ".project-governance"
        self.team = self.gov / "agent-team"

    def quiet_init(self, *args, **kwargs):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = pgb.init_project(self.root, *args, **kwargs)
        return code, output.getvalue()

    # --- the scaffold itself -------------------------------------------------------------------

    def test_a_fresh_project_gets_the_whole_agent_team(self):
        code, output = self.quiet_init(team_source=SOURCE_TEAM)
        self.assertEqual(code, 0)
        self.assertTrue(self.team.is_dir(), output)
        self.assertTrue((self.team / "agent_dispatch.py").is_file())
        self.assertEqual((self.team / "agent_dispatch.py").read_bytes(),
                         (SOURCE_TEAM / "agent_dispatch.py").read_bytes(),
                         "the dispatcher must be a copy, not a reference to this repository")
        # The dispatcher's own `init` owns these two, so their content proves it ran.
        self.assertTrue((self.team / "dispatcher.json").is_file())
        self.assertTrue((self.team / "HANDOFF.md").is_file())
        self.assertTrue((self.team / "README.md").is_file())
        # The dispatcher imports this library at load time, so a copy must sit beside it.
        for name in ("__init__.py", "text.py", "models.py"):
            installed = self.team / "agent_team_lib" / name
            self.assertEqual(
                installed.read_bytes(), (SOURCE_TEAM / "agent_team_lib" / name).read_bytes(),
                f"agent_team_lib/{name} must be installed beside the dispatcher")
        self.assertIn("Agent team initialized", output)

    def test_the_installed_dispatcher_runs_on_its_own(self):
        self.quiet_init(team_source=SOURCE_TEAM)
        result = subprocess.run(
            [sys.executable, "-B", str(self.team / "agent_dispatch.py"), "routine", "--list"],
            cwd=str(self.root), capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("declares no deterministic routines", result.stdout,
                      "a new project must not inherit another project's routines")

    def test_the_team_tests_travel_with_the_team(self):
        self.quiet_init(team_source=SOURCE_TEAM)
        for name in ("test_dispatch.py", "test_library.py"):
            installed = self.team / "tests" / name
            self.assertEqual(
                installed.read_bytes(), (SOURCE_TEAM / "tests" / name).read_bytes(),
                f"tests/{name} must be installed beside the dispatcher, not referenced")

    def test_the_installed_suite_passes_in_the_new_project(self):
        # The whole suite, not one file: a test that names this repository's own routines passed
        # here and failed in a fresh project, and only the full run catches that.
        self.quiet_init(team_source=SOURCE_TEAM)
        result = subprocess.run(
            [sys.executable, "-B", "-m", "unittest", "discover",
             "-s", str(self.team / "tests")],
            cwd=str(self.root), capture_output=True, text=True,
            encoding="utf-8", errors="replace",
        )
        self.assertEqual(result.returncode, 0, result.stderr[-3000:])
        self.assertIn("\nOK", result.stderr)

    def test_the_generated_map_lists_the_agent_team(self):
        self.quiet_init(team_source=SOURCE_TEAM)
        project_map = (self.gov / "PROJECT_MAP.md").read_text(encoding="utf-8")
        self.assertIn("agent-team", project_map)
        self.assertIn("agent_dispatch.py", project_map)

    def test_the_ignore_block_is_written_once(self):
        (self.root / ".gitignore").write_text("keep-this-line\n", encoding="utf-8")
        self.assertEqual(pgb.ensure_team_ignores(self.root), ".gitignore updated")
        self.assertEqual(pgb.ensure_team_ignores(self.root), "already ignored")
        text = (self.root / ".gitignore").read_text(encoding="utf-8")
        self.assertIn("keep-this-line", text)
        for entry in ("__pycache__/", "agent-team/jobs/", "agent-team/routine/"):
            self.assertEqual(text.count(entry), 1, entry)

    # --- the two ways a project goes without the team ------------------------------------------

    def test_flag_off_writes_only_the_governance_files(self):
        code, _ = self.quiet_init(agent_team=False)
        self.assertEqual(code, 0)
        self.assertTrue((self.gov / "SYSTEM_PROMPT.md").is_file())
        self.assertFalse(self.team.exists())
        self.assertFalse((self.root / ".gitignore").exists())

    def test_no_dispatcher_to_copy_is_reported_as_a_skip_not_a_failure(self):
        saved = pgb.find_team_source
        pgb.find_team_source = lambda explicit=None: None
        self.addCleanup(setattr, pgb, "find_team_source", saved)
        code, output = self.quiet_init(team_source="C:/definitely/not/here")
        self.assertEqual(code, 0)
        self.assertIn("[SKIP]", output)
        self.assertFalse(self.team.exists())
        # The governance itself must still be complete.
        for name in ("OWNER_VISION.md", "PROJECT_MAP.md", "WORKING_CONTEXT.md",
                     "SYSTEM_PROMPT.md", "problems.json", "requirements.json"):
            self.assertTrue((self.gov / name).is_file(), name)


class ScaffoldCliTest(unittest.TestCase):
    """The documented command line, run the way a new project would run it."""

    def setUp(self):
        self.root = temp_root()
        self.addCleanup(lambda: shutil.rmtree(self.root, ignore_errors=True))

    def run_tool(self, *args, stdin=None):
        return subprocess.run(
            [sys.executable, "-B", str(TOOL), "--root", str(self.root), *args],
            capture_output=True, text=True, input=stdin,
        )

    def test_init_installs_the_team_found_beside_the_tool(self):
        result = self.run_tool("init")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        team = self.root / ".project-governance" / "agent-team"
        self.assertTrue((team / "agent_dispatch.py").is_file(), result.stdout)
        config = json.loads((team / "dispatcher.json").read_text(encoding="utf-8"))
        self.assertIn("engines", config)
        self.assertEqual(config.get("routines"), {},
                         "a scaffolded project starts with no routines of another project")

    def test_no_agent_team_is_honoured_from_the_command_line(self):
        result = self.run_tool("init", "--no-agent-team")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertFalse((self.root / ".project-governance" / "agent-team").exists())
        self.assertTrue((self.root / ".project-governance" / "PROJECT_MAP.md").is_file())

    def test_repair_fills_the_gaps_and_keeps_the_projects_own_copies(self):
        first = self.run_tool("init")
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        gov = self.root / ".project-governance"
        team = gov / "agent-team"
        dispatcher = team / "agent_dispatch.py"
        dispatcher.write_text(dispatcher.read_text(encoding="utf-8") + "\n# LOCAL FIX\n",
                              encoding="utf-8")
        installed = gov / "tools" / "project_governance_bootstrap.py"
        installed.write_text(installed.read_text(encoding="utf-8") + "\n# LOCAL FIX\n",
                             encoding="utf-8")
        for path in (team / "README.md", team / "dispatcher.json",
                     gov / "proposals.json", gov / "WORKING_CONTEXT.md"):
            path.unlink()
        (team / "agent_team_lib" / "models.py").unlink()
        second = self.run_tool("init")
        self.assertEqual(second.returncode, 0, second.stdout + second.stderr)
        self.assertIn("Governance repaired", second.stdout)
        self.assertIn("LOCAL FIX", dispatcher.read_text(encoding="utf-8"),
                      "repair replaced the project's own dispatcher")
        self.assertIn("LOCAL FIX", installed.read_text(encoding="utf-8"),
                      "repair replaced the project's own governance tool")
        self.assertTrue((team / "agent_team_lib" / "models.py").is_file(),
                        "repair restored the missing library module")
        for path in (team / "README.md", team / "dispatcher.json", team / "HANDOFF.md",
                     gov / "proposals.json", gov / "WORKING_CONTEXT.md"):
            self.assertTrue(path.is_file(), path)

    # --- no command: the folder is asked for, the same repair runs -----------------------------

    def test_running_with_no_command_asks_for_the_project_folder(self):
        fresh = temp_root()
        self.addCleanup(lambda: shutil.rmtree(fresh, ignore_errors=True))
        result = subprocess.run(
            [sys.executable, "-B", str(TOOL)], input=str(fresh) + "\n",
            capture_output=True, text=True, cwd=str(self.root),
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("Project folder to create or repair governance in", result.stdout)
        self.assertIn("[TARGET]", result.stdout)
        self.assertTrue((fresh / ".project-governance" / "problems.json").is_file())
        self.assertTrue((fresh / "AGENTS.md").is_file())

    def test_an_empty_answer_uses_the_current_directory(self):
        result = subprocess.run(
            [sys.executable, "-B", str(TOOL)], input="\n",
            capture_output=True, text=True, cwd=str(self.root),
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertTrue((self.root / ".project-governance" / "problems.json").is_file())
        self.assertTrue((self.root / ".project-governance" / "SYSTEM_PROMPT.md").is_file())

    def test_a_missing_folder_is_refused_without_creating_anything(self):
        missing = self.root / "does-not-exist"
        result = subprocess.run(
            [sys.executable, "-B", str(TOOL)], input=str(missing) + "\n",
            capture_output=True, text=True, cwd=str(self.root),
        )
        self.assertEqual(result.returncode, 2, result.stdout + result.stderr)
        self.assertIn("[ERROR]", result.stderr)
        self.assertIn("enter an existing project folder", result.stderr)
        self.assertFalse(missing.exists())
        self.assertFalse((self.root / ".project-governance").exists(),
                         "a refused answer still wrote a tree")


if __name__ == "__main__":
    unittest.main()
