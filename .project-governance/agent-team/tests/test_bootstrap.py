"""Tests for the project governance bootstrap templates."""

import contextlib
import io
import pathlib
import subprocess
import sys
import tempfile
import unittest

import project_governance_bootstrap as bootstrap


class TaskSplitTemplateTests(unittest.TestCase):
    def test_init_creates_editable_task_split_and_preserves_owner_changes(self):
        with tempfile.TemporaryDirectory(prefix="pgov-bootstrap-") as directory:
            root = pathlib.Path(directory)
            with contextlib.redirect_stdout(io.StringIO()):
                bootstrap.init_project(root, agent_team=False)

            task_split = root / ".project-governance" / "TASK_SPLIT.md"
            original = task_split.read_text(encoding="utf-8")
            self.assertIn("| Feature implementation | 35 | 65 |", original)
            self.assertIn("total 100%", original)

            owner_version = original.replace("| Feature implementation | 35 | 65 |",
                                             "| Feature implementation | 50 | 50 |")
            task_split.write_text(owner_version, encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                bootstrap.init_project(root, agent_team=False)

            self.assertEqual(task_split.read_text(encoding="utf-8"), owner_version)
            prompt = (root / ".project-governance" / "SYSTEM_PROMPT.md").read_text(
                encoding="utf-8")
            self.assertIn("read `TASK_SPLIT.md`", prompt)
            self.assertIn('--root "<project-path>" init', prompt)
            self.assertNotIn("init <project-path>", prompt)
            self.assertIn("- Pattern inference:", prompt)
            self.assertNotIn("???????", prompt)
            agents = (root / "AGENTS.md").read_text(encoding="utf-8")
            self.assertIn('--root "<project-path>" init', agents)
            self.assertNotIn("init <project-path>", agents)

    def test_init_command_uses_root_before_the_subcommand(self):
        with tempfile.TemporaryDirectory(prefix="pgov-cli-") as directory:
            root = pathlib.Path(directory) / "target"
            root.mkdir()
            result = subprocess.run(
                [sys.executable, str(pathlib.Path(bootstrap.__file__).with_name("main.py")),
                 "--root", str(root), "init", "--no-agent-team"],
                capture_output=True, text=True, encoding="utf-8", check=False,
                cwd=str(pathlib.Path(bootstrap.__file__).parent))

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((root / ".project-governance" / "SYSTEM_PROMPT.md").is_file())

    def test_wisdom_is_ai_curated_and_no_summarize_command_is_exposed(self):
        with tempfile.TemporaryDirectory(prefix="pgov-wisdom-") as directory:
            root = pathlib.Path(directory)
            with contextlib.redirect_stdout(io.StringIO()):
                bootstrap.init_project(root, agent_team=False)

            governance = root / ".project-governance"
            prompt = (governance / "SYSTEM_PROMPT.md").read_text(encoding="utf-8")
            notes_readme = (governance / "notes" / "README.md").read_text(encoding="utf-8")
            self.assertIn("AI-authored synthesis", prompt)
            self.assertIn("Never generate or replace it with a script or command", prompt)
            self.assertIn("The AI writes and maintains `WISDOM.md`", notes_readme)
            self.assertFalse((governance / "WISDOM.md").exists())

            help_result = subprocess.run(
                [sys.executable, str(pathlib.Path(bootstrap.__file__)), "--help"],
                capture_output=True, text=True, encoding="utf-8", check=False,
                cwd=str(pathlib.Path(bootstrap.__file__).parent))
            self.assertEqual(help_result.returncode, 0, help_result.stderr)
            self.assertNotIn("summarize", help_result.stdout)

            command_result = subprocess.run(
                [sys.executable, str(pathlib.Path(bootstrap.__file__)),
                 "--root", str(root), "summarize"],
                capture_output=True, text=True, encoding="utf-8", check=False,
                cwd=str(pathlib.Path(bootstrap.__file__).parent))
            self.assertNotEqual(command_result.returncode, 0)
            self.assertFalse((governance / "WISDOM.md").exists())


if __name__ == "__main__":
    unittest.main()
