"""The installed SYSTEM_PROMPT carries the routine-elimination and the continuous-team policies.

`init` writes `SYSTEM_PROMPT.md` from the template inside this bootstrap, and a repair keeps the
project's copy. The policies must therefore be in that template - not in a second instruction file -
and the sentences that state them must reach the installed file unchanged. A file outside the
template would never be installed; a paraphrase would make the installed policy differ from the
one this repository reviews.
"""
import contextlib
import importlib.util
import io
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True

TOOLS = Path(__file__).resolve().parents[1]
TOOL = TOOLS / "project_governance_bootstrap.py"
spec = importlib.util.spec_from_file_location("project_governance_bootstrap", TOOL)
pgb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pgb)

HEADING = "## Routine Elimination"
LABELS = ("Programmable:", "Needs judgement:", "Hybrid:")
DECISION = "Do not build a tool for a one-off"
TEAM_HEADING = "## Parallel Work (when `agent-team/` exists)"
TEAM_RULES = (
    "doctor --probe",
    "Route every stage",
    "Send each bounded task to a worker",
    "at most three at a time",
    "run the check yourself",
    "never authority",
    "one verdict",
    "record the outcome with `decide`",
)
TEAM_LIMIT = "never replaces the gate ladder"


class SystemPromptPolicyTest(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="aether-prompt-"))
        self.addCleanup(lambda: shutil.rmtree(self.root, ignore_errors=True))
        if pgb.locate_ledger(self.root) is not None:
            shutil.rmtree(self.root, ignore_errors=True)
            raise unittest.SkipTest(f"{self.root} already has a ledger in an ancestor directory")
        self.prompt = self.root / ".project-governance" / "SYSTEM_PROMPT.md"

    def init_quiet(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            code = pgb.init_project(self.root, agent_team=False)
        return code, output.getvalue()

    def test_init_installs_the_three_way_classification_and_its_cost_gate(self):
        code, _ = self.init_quiet()
        self.assertEqual(code, 0)
        text = self.prompt.read_text(encoding="utf-8")
        self.assertEqual(text.count(HEADING), 1, "the policy section must appear once")
        for label in LABELS:
            self.assertIn(label, text)
        self.assertIn(DECISION, text, "automation needs a cost gate, not a default")

    def test_the_installed_policy_is_the_text_this_bootstrap_carries(self):
        # The claim is not "a policy exists" but "the installed file holds this template's policy":
        # a second copy or a paraphrase would drift from the approved text.
        self.assertIn(DECISION, TOOL.read_text(encoding="utf-8"),
                      "the decision sentence must live in the bootstrap that installs it")
        self.assertEqual(self.init_quiet()[0], 0)
        installed = self.prompt.read_bytes()
        self.assertIn(DECISION.encode("utf-8"), installed)

        # A repair keeps the project's own copy byte for byte, so re-initialising cannot revert it.
        self.assertEqual(self.init_quiet()[0], 0)
        self.assertEqual(self.prompt.read_bytes(), installed)

    def test_init_installs_the_continuous_team_policy(self):
        # The team is the default execution path in this prompt, so the rules that keep it safe -
        # bounded jobs, a separate review, the lead applying diffs, its verdicts never outranking
        # the gates - must arrive with the file, not be remembered by the lead alone.
        template = TOOL.read_text(encoding="utf-8")
        for rule in TEAM_RULES:
            self.assertIn(rule, template, "the team policy must live in the installing template")
        self.assertIn(TEAM_LIMIT, template)

        code, _ = self.init_quiet()
        self.assertEqual(code, 0)
        text = self.prompt.read_text(encoding="utf-8")
        self.assertEqual(text.count(TEAM_HEADING), 1, "the team policy's section must appear once")
        for rule in TEAM_RULES:
            self.assertIn(rule, text)


if __name__ == "__main__":
    unittest.main()
