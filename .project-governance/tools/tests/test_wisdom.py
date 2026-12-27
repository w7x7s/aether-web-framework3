"""Tests for the condensed wisdom file and note consolidation.

`summarize` derives one readable page from the ledger, the rules the governing documents state,
the newest tracks and the newest lessons. It must quote rather than paraphrase, stay under its
byte budget by dropping whole sections, and never present a history line as a standing rule.
`consolidate` folds a near-duplicate note into the larger one and leaves the append-only
chronologies alone.

    python -B -m unittest discover -s .project-governance/tools/tests
"""
import contextlib
import importlib.util
import io
import os
import shutil
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.dont_write_bytecode = True

TOOLS = Path(__file__).resolve().parents[1]
TOOL = TOOLS / "project_governance_bootstrap.py"
SOURCE_TEAM = TOOLS.parent / "agent-team"
spec = importlib.util.spec_from_file_location("project_governance_bootstrap_wisdom", TOOL)
pgb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pgb)

GOV = ".project-governance"


def make_project():
    """An isolated ledger with the installed library and one note, and nothing above it."""
    root = Path(tempfile.mkdtemp(prefix="aether-wisdom-"))
    if pgb.locate_ledger(root) is not None:
        shutil.rmtree(root, ignore_errors=True)
        raise unittest.SkipTest(f"{root} already has a ledger in an ancestor directory")
    gov = root / GOV
    (gov / "notes").mkdir(parents=True)
    shutil.copytree(SOURCE_TEAM / "agent_team_lib", gov / "agent-team" / "agent_team_lib")
    pgb.save_json_list(root, "requirements",
                       [{"id": "REQ-0001", "title": "Ship the framework", "description": ""}])
    pgb.save_json_list(root, "problems",
                       [{"id": "PROB-0001", "title": "Tail latency is unpriced", "description": ""}])
    (gov / "OWNER_VISION.md").write_text(
        "# Vision\n\n"
        "- Never declare success because one metric improved while essential metrics deteriorated.\n\n"
        "Experiment notes belong in the record, not in the vision.\n"
        "- [RECORDED] The readiness report must not be cited by any later document.\n",
        encoding="utf-8")
    (gov / "TRACK_INDEX.md").write_text(
        "| Track | Register heading | Summary |\n|---|---|---|\n"
        "| 7 | `## Track 7` | Made the gate refuse a wrapped fragment that read as a rule. |\n",
        encoding="utf-8")
    (gov / "notes" / "2026-01-01-first.md").write_text(
        "# First note\n\nThe gate refuses a table that was not produced in this environment.\n",
        encoding="utf-8")
    return root


def args(**values):
    defaults = {"max_kb": 32, "dry_run": False, "apply": False, "threshold": 0.55,
                "max_file_kb": 128}
    defaults.update(values)
    return type("Args", (), defaults)()


def run(func, root, **values):
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        code = func(root, args(**values))
    return code, output.getvalue()


class WisdomTests(unittest.TestCase):
    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        self.gov = self.root / GOV

    def test_the_page_quotes_ledger_counts_rules_and_tracks_and_drops_history(self):
        content = pgb.build_wisdom(self.root)
        self.assertIn("## Current truth", content)
        self.assertIn("- 1 requirements open", content)
        self.assertIn("- 1 problems open", content)
        self.assertIn("REQ-0001: Ship the framework", content)
        self.assertIn("PROB-0001: Tail latency is unpriced", content)
        self.assertIn("- Never declare success because one metric improved", content)
        self.assertIn("- Track 7: Made the gate refuse a wrapped fragment", content)
        self.assertIn("## Note summaries", content)
        self.assertNotIn("The readiness report must not be cited", content,
                         "a [RECORDED] history line is not a standing rule")
        self.assertIn("| notes/2026-01-01-first.md |", content)

    def test_a_dry_run_prints_the_page_without_writing_it(self):
        code, output = run(pgb.summarize_cmd, self.root, dry_run=True)
        self.assertEqual(code, 0)
        self.assertIn("# Project wisdom (derived)", output)
        self.assertFalse((self.gov / "WISDOM.md").exists())

    def test_summarize_writes_the_page_and_status_reports_when_it_is_stale(self):
        code, output = run(pgb.summarize_cmd, self.root)
        self.assertEqual(code, 0)
        self.assertIn("KiB condensed", output)
        wisdom = self.gov / "WISDOM.md"
        self.assertTrue(wisdom.is_file())
        status = io.StringIO()
        with contextlib.redirect_stdout(status):
            pgb.status(self.root)
        self.assertIn("[WISDOM]", status.getvalue())
        self.assertNotIn("not built", status.getvalue())
        self.assertNotIn("stale", status.getvalue())
        note = self.gov / "notes" / "2026-01-02-later.md"
        note.write_text("# Later\n\nA later note changed the record.\n", encoding="utf-8")
        future = time.time() + 60
        os.utime(note, (future, future))
        status = io.StringIO()
        with contextlib.redirect_stdout(status):
            pgb.status(self.root)
        self.assertIn("stale", status.getvalue())

    def test_status_names_an_unbuilt_page(self):
        status = io.StringIO()
        with contextlib.redirect_stdout(status):
            pgb.status(self.root)
        self.assertIn("[WISDOM] not built", status.getvalue())

    def test_the_budget_drops_whole_trailing_sections_not_half_of_one(self):
        # Distinct vocabulary per sentence, so the summarizer keeps three per note instead of
        # deduplicating near-identical wording and the page genuinely exceeds the budget.
        pool = iter(f"token{index}" for index in range(20 * 3 * 8))
        for number in range(20):
            sentences = " ".join(
                "The %s %s records %s beside %s and %s near the %s %s with %s."
                % tuple(next(pool) for _ in range(8))
                for _index in range(3))
            (self.gov / "notes" / f"2026-02-{number:02d}-filler.md").write_text(
                f"# Filler {number}\n\n{sentences}\n", encoding="utf-8")
        content = pgb.build_wisdom(self.root, max_kb=4)
        self.assertLessEqual(len(content.encode("utf-8")), 4 * 1024)
        self.assertIn("condensed to the size budget", content)
        self.assertNotIn("## Sources", content, "the tail is dropped as sections, not mid-line")

    def test_without_the_installed_library_the_refusal_names_init(self):
        shutil.rmtree(self.gov / "agent-team")
        with self.assertRaises(pgb.GovernanceError) as caught:
            pgb.build_wisdom(self.root)
        self.assertIn("Run `init`", str(caught.exception))


class ConsolidateTests(unittest.TestCase):
    COMMON = (
        "The gate refuses a table that was not produced in this environment and must not be cited.\n\n"
        "Every change must include tests that cover it and must not introduce regressions.\n\n"
        "The worker tries the next configured model only when the diagnostic blames the model.\n\n"
        "A failed gate is recorded as failed and is never quietly turned green.\n\n"
        "The owner measures performance on a quiet host with the same build and the same work.\n\n"
        "Citations are pinned to a live document and every span is re-derived before it is trusted.\n"
    )

    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        self.notes = self.root / GOV / "notes"
        self.alpha = self.notes / "alpha.md"
        self.beta = self.notes / "beta.md"
        self.alpha.write_text("# Alpha\n\n" + self.COMMON +
                              "\nAlpha keeps the longer discussion of the workspace layout and its "
                              "rules for naming every planted mutation.\n", encoding="utf-8")
        self.beta.write_text("# Beta\n\n" + self.COMMON +
                             "\nBeta adds the one finding about a stale coordinate in the roadmap table.\n",
                             encoding="utf-8")

    def test_a_dry_run_names_the_pair_and_keeps_both_files(self):
        code, output = run(pgb.consolidate_cmd, self.root)
        self.assertEqual(code, 0)
        self.assertIn("alpha.md ~ beta.md", output)
        self.assertIn("Run again with --apply", output)
        self.assertTrue(self.alpha.is_file() and self.beta.is_file())

    def test_apply_folds_the_smaller_note_into_the_larger_and_audits_it(self):
        self.alpha.write_text(self.alpha.read_text(encoding="utf-8") +
                              "\nAn extra alpha paragraph keeps this file the larger one.\n",
                              encoding="utf-8")
        code, output = run(pgb.consolidate_cmd, self.root, apply=True)
        self.assertEqual(code, 0)
        self.assertIn("merged beta.md into alpha.md", output)
        self.assertFalse(self.beta.exists())
        merged = self.alpha.read_text(encoding="utf-8")
        self.assertIn("## Merged from beta.md", merged)
        self.assertIn("Beta adds the one finding about a stale coordinate", merged)
        self.assertIn("Alpha keeps the longer discussion", merged)
        audit = (self.notes / "MERGES.md").read_text(encoding="utf-8")
        self.assertIn("merged beta.md into alpha.md", audit)
        self.assertEqual(audit.count("# Merges"), 1)

    def test_the_audit_file_is_never_a_merge_candidate(self):
        run(pgb.consolidate_cmd, self.root, apply=True)
        code, output = run(pgb.consolidate_cmd, self.root, apply=True)
        self.assertEqual(code, 0)
        self.assertNotIn("MERGES.md", output)

    def test_a_chronology_over_the_size_cap_is_named_and_left_alone(self):
        big = self.notes / "2026-01-01-register.md"
        big.write_text("# Register\n\n" + "A recorded line that must stay as written.\n" * 4000,
                       encoding="utf-8")
        before = big.read_bytes()
        code, output = run(pgb.consolidate_cmd, self.root)
        self.assertEqual(code, 0)
        self.assertIn("Left alone as historical records: 2026-01-01-register.md", output)
        self.assertEqual(big.read_bytes(), before)


class SizeTests(unittest.TestCase):
    """The status size line reports what the tree holds, so accumulation is visible first."""

    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)
        self.gov = self.root / GOV

    def status_text(self):
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            pgb.status(self.root)
        return output.getvalue()

    def test_the_line_counts_the_notes_and_says_when_the_page_is_missing(self):
        (self.gov / "notes" / "2026-01-02-second.md").write_text(
            "# Second\n\nAnother note adds its own bytes to the record.\n", encoding="utf-8")
        text = self.status_text()
        self.assertIn("[SIZE] notes: 2 file(s),", text)
        self.assertIn("WISDOM.md: not built", text)
        run(pgb.summarize_cmd, self.root)
        text = self.status_text()
        self.assertNotIn("not built", text)
        self.assertRegex(text, r"WISDOM\.md: \d+ KiB")

    def test_the_team_line_counts_folders_and_nested_logs_not_loose_files(self):
        jobs = self.gov / "agent-team" / "jobs"
        (jobs / "20260101-000000-aaaaaa").mkdir(parents=True)
        (jobs / "20260101-000000-aaaaaa" / "prompt.md").write_text("task\n", encoding="utf-8")
        (jobs / "digest.md").write_text("| job |\n", encoding="utf-8")
        (self.gov / "agent-team" / "consults" / "c1").mkdir(parents=True)
        for routine in ("gates", "census"):
            (self.gov / "agent-team" / "routine" / routine).mkdir(parents=True)
            (self.gov / "agent-team" / "routine" / routine / f"{routine}-1.log").write_text(
                "run\n", encoding="utf-8")
        text = self.status_text()
        self.assertIn("jobs 1 (", text)
        self.assertIn("consults 1 (", text)
        self.assertIn("routine logs 2 (", text)

    def test_a_project_without_a_team_reports_no_team_line(self):
        shutil.rmtree(self.gov / "agent-team")
        text = self.status_text()
        self.assertIn("[SIZE] notes:", text)
        self.assertNotIn("[SIZE] team:", text)


if __name__ == "__main__":
    unittest.main()
