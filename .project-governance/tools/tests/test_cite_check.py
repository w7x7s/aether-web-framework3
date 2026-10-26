"""Regression tests for the docs-citation checker (track 80, PROB-0032).

`cite_check.py` is a gate, so the tests here are about its refusals rather than its happy path: a
gate that stays green because it stopped looking is the defect it was written to catch. Each test
builds a four-file tree, points a document at it, and asserts the exact finding.

The cases come from the drift track 80 actually measured on this repository - a coordinate edited
by one line, a symbol renamed out from under a span, a citation added without a pin, a pin left
behind after the citation moved, a basename that matches two files - plus the two forms the corpus
uses, `file.rs:12` and a bare `:12` inherited from the file named earlier on the same line.

Two properties in particular are not incidental. A one-line insertion above a cited span must fail
even when the span is longer than the shift: anchoring "somewhere inside the span" let exactly that
slip through, and the doc then points one line off while the gate reports success. And the whole
repository must pass, which is asserted with a floor on the citation count so the test cannot pass
because the glob found nothing.

    python -B -m unittest discover -s .project-governance/tools/tests
"""
import contextlib
import importlib.util
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

# Importing the tool would otherwise leave a __pycache__ inside tools/.
sys.dont_write_bytecode = True

TOOL = Path(__file__).resolve().parents[1] / "cite_check.py"
spec = importlib.util.spec_from_file_location("cite_check", TOOL)
cc = importlib.util.module_from_spec(spec)
sys.modules["cite_check"] = cc
spec.loader.exec_module(cc)

REPO = Path(__file__).resolve().parents[3]

SOURCE = """\
fn first() {}

fn second() {
    let charge = 1;
}

fn third() {
    let charge = 2;
}
"""


class Tree:
    """A temporary root with a source file, a second file of the same name elsewhere, and a doc."""

    def __init__(self, doc: str, source: str = SOURCE, duplicate: bool = False):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        (self.root / "src" / "deep").mkdir(parents=True)
        (self.root / "docs").mkdir()
        (self.root / "src" / "deep" / "app.rs").write_text(source, encoding="utf-8")
        if duplicate:
            (self.root / "src" / "other").mkdir()
            (self.root / "src" / "other" / "app.rs").write_text(source, encoding="utf-8")
        (self.root / "docs" / "note.md").write_text(doc, encoding="utf-8")

    def close(self):
        self._tmp.cleanup()


class CiteCheckTest(unittest.TestCase):
    def audit(self, doc, pins, **kwargs):
        tree = Tree(doc, **kwargs)
        self.addCleanup(tree.close)
        docs = [tree.root / "docs" / "note.md"]
        return cc.check(tree.root, docs=docs, pins=pins)

    def messages(self, findings):
        return "\n".join(f"{f.where}: {f.message} :: {f.detail}" for f in findings)

    def test_full_path_citation_holds_its_anchor(self):
        citations, findings = self.audit(
            "See `src/deep/app.rs:7-9`.", {("src/deep/app.rs", 7, 9, 8): r"let charge = 2;"}
        )
        self.assertEqual(findings, [])
        self.assertEqual(len(citations), 1)

    def test_short_basename_resolves_to_the_single_file(self):
        citations, findings = self.audit(
            "See `app.rs:8`.", {("src/deep/app.rs", 8, 8, 8): r"let charge = 2;"}
        )
        self.assertEqual(findings, [])
        self.assertEqual(citations[0].file_token, "app.rs")

    def test_bare_coordinate_inherits_the_file_on_its_line(self):
        citations, findings = self.audit(
            "The bound (`src/deep/app.rs:7`، `:8`) covers both kinds.",
            {("src/deep/app.rs", 7, 7, 7): r"fn third", ("src/deep/app.rs", 8, 8, 8): r"let charge = 2;"},
        )
        self.assertEqual(findings, [])
        self.assertEqual([c.file_token for c in citations], ["src/deep/app.rs", "src/deep/app.rs"])
        self.assertEqual([c.start for c in citations], [7, 8])

    def test_bare_coordinate_without_a_file_is_refused(self):
        citations, findings = self.audit("Only `:9` here.", {})
        self.assertEqual(citations, [])
        self.assertIn("names no file on its line", self.messages(findings))

    def test_en_dash_range_is_read_as_a_range(self):
        citations, findings = self.audit(
            "See `src/deep/app.rs:7–9`.", {("src/deep/app.rs", 7, 9, 8): r"let charge = 2;"}
        )
        self.assertEqual(findings, [])
        self.assertEqual((citations[0].start, citations[0].end), (7, 9))

    def test_anchor_on_another_line_fails_even_inside_the_span(self):
        # A one-line insertion above the function moves `let charge = 2;` from line 8 to line 9,
        # while the cited span 7-9 still overlaps it. "The anchor is somewhere in the span" would
        # pass here and the reader would open a span that starts one line early; the pinned line is
        # what makes this fail.
        _, findings = self.audit(
            "See `src/deep/app.rs:7-9`.", {("src/deep/app.rs", 7, 9, 8): r"let charge = 2;"},
            source="fn first() {}\n\n\nfn second() {\n    let charge = 1;\n}\n\nfn third() {\n    let charge = 2;\n}\n",
        )
        text = self.messages(findings)
        self.assertIn("different line than the pin records", text)
        self.assertIn("pinned at src/deep/app.rs:8, found at src/deep/app.rs:9", text)

    def test_missing_anchor_names_where_it_went(self):
        _, findings = self.audit(
            "See `src/deep/app.rs:4`.", {("src/deep/app.rs", 4, 4, 4): r"let total = 1;"}
        )
        self.assertIn("does not hold what the prose claims", self.messages(findings))
        self.assertIn("matches nowhere in this file", self.messages(findings))

    def test_renamed_symbol_is_reported_with_the_surviving_line(self):
        # The span still exists; the symbol inside it was replaced by a same-shaped one that also
        # occurs later in the file, so the report can name the line it survives on.
        _, findings = self.audit(
            "See `src/deep/app.rs:4-5`.", {("src/deep/app.rs", 4, 5, 5): r"let charge = 2;"}
        )
        text = self.messages(findings)
        self.assertIn("does not hold what the prose claims", text)
        self.assertIn("matches only at src/deep/app.rs:8", text)

    def test_citation_without_a_pin_is_refused(self):
        _, findings = self.audit("See `src/deep/app.rs:8`.", {})
        self.assertIn("this span is not pinned", self.messages(findings))

    def test_pin_without_a_citation_is_refused(self):
        _, findings = self.audit(
            "See `src/deep/app.rs:8`.", {("src/deep/app.rs", 8, 8, 8): r"let charge = 2;", ("src/deep/app.rs", 1, 1, 1): r"fn first"}
        )
        self.assertIn("stale pin", self.messages(findings))
        self.assertEqual(sum("stale pin" in f.message for f in findings), 1)

    def test_out_of_bounds_span_is_refused(self):
        _, findings = self.audit("See `src/deep/app.rs:99`.", {})
        self.assertIn("is outside the file", self.messages(findings))

    def test_ambiguous_basename_is_refused(self):
        _, findings = self.audit("See `app.rs:8`.", {}, duplicate=True)
        self.assertIn("is ambiguous", self.messages(findings))

    def test_missing_file_is_refused(self):
        _, findings = self.audit("See `src/nope.rs:1`.", {})
        self.assertIn("no file named 'nope.rs'", self.messages(findings))

    def test_main_exits_nonzero_and_reports(self):
        tree = Tree("See `app.rs:8`.", duplicate=True)
        self.addCleanup(tree.close)
        out = io.StringIO()
        with mock.patch.object(cc, "PINS", {}), contextlib.redirect_stdout(out):
            status = cc.main(["--root", str(tree.root)])
        self.assertEqual(status, 1)
        self.assertIn("ambiguous", out.getvalue())

    def test_main_is_quiet_on_a_clean_tree(self):
        tree = Tree("See `app.rs:7`.", duplicate=False)
        self.addCleanup(tree.close)
        pins = {("src/deep/app.rs", 7, 7, 7): r"fn third"}
        out = io.StringIO()
        with mock.patch.object(cc, "PINS", pins), contextlib.redirect_stdout(out):
            status = cc.main(["--root", str(tree.root)])
        self.assertEqual(status, 0, out.getvalue())
        self.assertIn("0 finding(s)", out.getvalue())


class RepositoryTest(unittest.TestCase):
    """The gate's own subject: this repository's docs against this repository's code."""

    def test_every_citation_in_the_repository_holds_its_anchor(self):
        citations, findings = cc.check(REPO)
        self.assertGreaterEqual(len(citations), 50, "the docs glob found almost nothing")
        self.assertEqual(findings, [], "\n".join(f"{f.where}: {f.message}" for f in findings))

    def test_every_pin_is_used_by_a_citation(self):
        citations, _ = cc.check(REPO)
        index = cc.basename_index(REPO)
        used = set()
        for c in citations:
            src, _ = cc.resolve_file(c.file_token, REPO, index)
            if src is not None:
                used.add((src.relative_to(REPO).as_posix(), c.start, c.end))
        unused = sorted(p for p in cc.PINS if p[:3] not in used)
        self.assertEqual(unused, [], f"pins no citation points at: {unused}")


if __name__ == "__main__":
    unittest.main()
