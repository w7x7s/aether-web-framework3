"""Tests for the derived corpus digests.

`digest_corpus.py build` quotes its sources and never paraphrases them; `check` notices when a
digest no longer describes the tree. The cases here pin the rules a wrong implementation would
break silently: a wrapped paragraph is quoted whole, an identical copy is a mirror and not a
second summary, a chronology contributes only its newest sections and still reports their true
line numbers when the file is larger than the read window, a credential never reaches any derived
file, and a declared repository root that disappears stops the build. The failure cases pin the
exit codes: stale is 1, an unusable manifest or a missing in-repo root is 2, and an external root
that is absent, new or changed is a warning rather than a failure.

    python -B -m unittest discover -s .project-governance/tools/tests
"""
import contextlib
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True

TOOLS = Path(__file__).resolve().parents[1]
TOOL = TOOLS / "digest_corpus.py"
spec = importlib.util.spec_from_file_location("digest_corpus_under_test", TOOL)
digest = importlib.util.module_from_spec(spec)
spec.loader.exec_module(digest)

GOV = ".project-governance"


def scope_for(root, extra=None):
    scope = {
        "version": 1,
        "chronology_kb": 1,
        "chronology_newest_sections": 3,
        "max_read_kb": 64,
        "excluded_dirs": ["target", "__pycache__"],
        "roots": [{"role": "docs", "path": "docs", "exts": [".md"]}],
    }
    if extra:
        scope["roots"].extend(extra)
    return scope


def make_project(scope=None):
    """A temporary project with a declared scope and nothing above it to confuse the walk."""
    root = Path(tempfile.mkdtemp(prefix="aether-digest-"))
    if (root / GOV).exists() or any((parent / GOV).is_dir() for parent in root.parents):
        shutil.rmtree(root, ignore_errors=True)
        raise unittest.SkipTest(f"{root} already has a governance directory in an ancestor")
    (root / "docs").mkdir(parents=True)
    (root / GOV / "digests").mkdir(parents=True)
    payload = scope if scope is not None else scope_for(root)
    (root / GOV / "digests" / "scope.json").write_text(json.dumps(payload), encoding="utf-8")
    return root


def run(root, command):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = digest.build(root, "") if command == "build" else digest.check(root, "")
    return code, out.getvalue(), err.getvalue()


class DigestBuild(unittest.TestCase):
    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, True)

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def card(self, role, label):
        return (self.root / GOV / "digests" / "cards" / (digest.card_name(role, label) + ".md")
                ).read_text(encoding="utf-8")

    def test_a_wrapped_paragraph_is_quoted_whole_with_its_starting_line(self):
        self.write("docs/wrapped.md",
                   "# Wrapped\n"
                   "\n"
                   "The gate must never accept a table that was\n"
                   "not produced by this run, because a pasted\n"
                   "table would look measured.\n")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/wrapped.md")
        self.assertIn("The gate must never accept a table that was not produced by this run, "
                      "because a pasted table would look measured.", card)
        self.assertIn("`docs/wrapped.md:3`", card)
        gist = card.split("## Gist (first paragraph, verbatim)", 1)[1].split("\n\n")[1]
        self.assertIn("`docs/wrapped.md:3`", gist)

    def test_an_identical_copy_is_a_mirror_and_is_not_summarized_twice(self):
        body = "# Same\n\nThe framework must refuse a duplicated record.\n"
        self.write("docs/original.md", body)
        self.write("docs/copy.md", body)
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        index = (self.root / GOV / "digests" / "INDEX.md").read_text(encoding="utf-8")
        self.assertIn("## mirrors (1)", index)
        self.assertRegex(index, r"- `docs/(?:copy|original)\.md` = `docs/(?:copy|original)\.md`")
        cards = [path.name for path in (self.root / GOV / "digests" / "cards").glob("*.md")]
        self.assertEqual(len(cards), 1)

    def test_a_chronology_contributes_only_its_newest_sections(self):
        sections = "".join(f"## Section {number}\n\nBody {number} must stay short.\n\n"
                           for number in range(1, 9))
        # Well above the 1 KiB chronology threshold in this fixture's scope.
        self.write("docs/long.md", "# Long\n\n" + sections + "padding " * 200 + "\n")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/long.md")
        head = card.partition("## Decision coverage (verbatim)")[0]
        self.assertIn("newest 3 of a chronology", head)
        self.assertIn("Section 8", head)
        # The facts window is newest-first; the decision block below is whole-file.
        self.assertNotIn("Section 1", head)

    def test_a_chronology_names_the_window_its_gist_came_from(self):
        # The gist is the first paragraph of the newest window, not of the file; a label that
        # says "first paragraph" describes a paragraph the card does not quote.
        old = "## Old\n\nAn old paragraph that must not be read as the first one.\n\n"
        filler = "".join(f"## Filler {number}\n\nBody {number} must stay short.\n\n"
                         for number in range(2, 7))
        newest = "## New\n\nThe newest paragraph of the window must name its own line.\n\n"
        self.write("docs/long.md", "# Long\n\n" + old + filler + newest + "padding " * 200)
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/long.md")
        self.assertIn("## Gist (first paragraph of the read window, verbatim)", card)
        self.assertNotIn("## Gist (first paragraph, verbatim)", card)

    def test_a_passage_past_the_read_window_keeps_its_true_coordinate(self):
        scope = scope_for(self.root)
        scope["max_read_kb"] = 1
        (self.root / GOV / "digests" / "scope.json").write_text(json.dumps(scope),
                                                               encoding="utf-8")
        filler = "".join(f"Line {number} of the chronology filler.\n" for number in range(1, 61))
        sentence = "The gate must never accept a pasted table."
        body = "# Long\n\n## Old\n\n" + filler + "\n## New\n\n" + sentence + "\n"
        self.write("docs/long.md", body)
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/long.md")
        number = body.splitlines().index(sentence) + 1
        self.assertIn(f"`docs/long.md:{number}`", card)
        self.assertNotIn(f"`docs/long.md:{number + 1}", card)

    def test_a_chronology_quotes_facts_only_from_its_newest_window(self):
        old = "## Old\n\nThe deployment must set its credentials from the old policy.\n\n"
        filler = "".join(f"## Filler {number}\n\nBody {number} must stay short.\n\n"
                         for number in range(2, 7))
        newest = "## New\n\nThe deployment must never accept a stale digest.\n\n"
        self.write("docs/long.md", "# Long\n\n" + old + filler + newest + "padding " * 200)
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/long.md")
        facts = (self.root / GOV / "digests" / "FACTS.md").read_text(encoding="utf-8")
        self.assertIn("stale digest", card)
        self.assertIn("stale digest", facts)
        self.assertNotIn("old policy", facts)

    def test_a_section_quote_is_redacted(self):
        self.write("docs/open.md",
                   "# Open\n\n## Open work\n\nNext step: rotate token: abc123 before Friday.\n")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        sections = (self.root / GOV / "digests" / "SECTIONS.md").read_text(encoding="utf-8")
        self.assertIn("## Open work", sections)
        self.assertIn("[redacted]", sections)
        self.assertNotIn("abc123", sections)

    def test_a_credential_line_never_enters_a_digest(self):
        self.write("docs/secret.md",
                   "# Secret\n"
                   "\n"
                   "The deploy must set password: hunter2 before it starts.\n")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        card = self.card("docs", "docs/secret.md")
        facts = (self.root / GOV / "digests" / "FACTS.md").read_text(encoding="utf-8")
        self.assertNotIn("hunter2", card)
        self.assertNotIn("hunter2", facts)

    def test_the_digests_do_not_index_themselves(self):
        self.write("docs/plain.md", "# Plain\n\nA note that says nothing measurable.\n")
        scope = scope_for(self.root, [{"role": "governance", "path": GOV, "exts": [".md"]}])
        (self.root / GOV / "digests" / "scope.json").write_text(json.dumps(scope),
                                                               encoding="utf-8")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        rows = (self.root / GOV / "digests" / "sources.csv").read_text(encoding="utf-8")
        self.assertIn("docs/plain.md", rows)
        self.assertNotIn("digests/INDEX.md", rows)
        self.assertNotIn("cards/", rows)

    def test_an_external_root_whose_own_path_names_an_excluded_dir_is_indexed(self):
        external = Path(tempfile.mkdtemp(prefix="aether-digest-ext-")) / "build" / "notes"
        external.mkdir(parents=True)
        self.addCleanup(shutil.rmtree, external.parents[1], True)
        (external / "note.md").write_text(
            "# Note\n\nThe router must reject a duplicated parameter name.\n", encoding="utf-8")
        scope = scope_for(self.root, [{"role": "external-x", "path": external.as_posix(),
                                       "exts": [".md"]}])
        scope["excluded_dirs"].append("build")
        (self.root / GOV / "digests" / "scope.json").write_text(json.dumps(scope),
                                                               encoding="utf-8")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        rows = (self.root / GOV / "digests" / "sources.csv").read_text(encoding="utf-8")
        self.assertIn("note.md", rows)


@contextlib.contextmanager
def cap_at(value):
    """Pin the per-file cap while a fixture sized for that bound is exercised."""
    saved = digest.DECISION_LINE_CAP
    digest.DECISION_LINE_CAP = value
    try:
        yield
    finally:
        digest.DECISION_LINE_CAP = saved


class DigestDecisionCoverage(unittest.TestCase):
    """A decision is quoted even when no heading announces it; the cap is declared, never silent."""

    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, True)

    def write(self, relative, text):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def card(self, label, role="docs"):
        return (self.root / GOV / "digests" / "cards" / (digest.card_name(role, label) + ".md")
                ).read_text(encoding="utf-8")

    def build(self):
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)

    def test_a_marker_bullet_is_quoted_without_any_decision_heading(self):
        self.write("docs/remains.md",
                   "## What remains\n"
                   "\n"
                   "**What remains, and to whom it belongs.**\n"
                   "\n"
                   "- Owner-gated, cannot be advanced here: F-19 needs a profile.\n"
                   "- Deliberately refused: handler macros and hot reload.\n")
        self.build()
        card = self.card("docs/remains.md")
        self.assertIn("- Owner-gated, cannot be advanced here: F-19 needs a profile. - "
                      "`docs/remains.md:5`", card)
        self.assertIn("- Deliberately refused: handler macros and hot reload. - "
                      "`docs/remains.md:6`", card)
        self.assertIn("| What remains | 1 | 3 |", card)
        self.assertIn("per-file cap: 577 quoted decision lines", card)

    def test_a_rule_paragraph_is_quoted_whole_under_an_ordinary_heading(self):
        self.write("docs/hop.md",
                   "## How a hop is trusted\n"
                   "\n"
                   "The rule: trust a hop only if the hop that delivered it is trusted.\n"
                   "\n"
                   "Ordinary detail one belongs to the same section.\n"
                   "\n"
                   "Ordinary detail two belongs to the same section.\n"
                   "\n"
                   "Ordinary detail three belongs to the same section.\n")
        self.build()
        card = self.card("docs/hop.md")
        region = digest.decision_region(card)
        self.assertIn("The rule: trust a hop only if the hop that delivered it is trusted. - "
                      "`docs/hop.md:3`", region)
        # The rest of a decision-bearing section is quoted too: the semantic audit recorded
        # conditions that sit in a neighbour paragraph as lost decisions, and a condition cannot
        # be told from context by vocabulary alone.
        self.assertIn("Ordinary detail one belongs to the same section. - `docs/hop.md:5`", region)
        self.assertIn("Ordinary detail three belongs to the same section. - "
                      "`docs/hop.md:9`", region)
        self.assertIn("| How a hop is trusted | 1 | 4 |", card)

    def test_a_rulings_section_quotes_every_bullet_and_reports_three(self):
        self.write("docs/rulings.md",
                   "## Rulings\n"
                   "\n"
                   "- Ruling one: no push from a worker.\n"
                   "- Ruling two: no merge without the owner.\n"
                   "- Ruling three: no commit in a worktree.\n")
        self.build()
        card = self.card("docs/rulings.md")
        for number, text in ((3, "Ruling one: no push from a worker."),
                             (4, "Ruling two: no merge without the owner."),
                             (5, "Ruling three: no commit in a worktree.")):
            self.assertIn(f"- {text} - `docs/rulings.md:{number}`", card)
        self.assertIn("| Rulings | 1 | 3 |", card)

    def test_an_arabic_decision_heading_quotes_its_body(self):
        self.write("docs/compression.md",
                   "# ضغط\n"
                   "\n"
                   "## نظام ضغط — مؤجَّل بقرار المالك\n"
                   "\n"
                   "> هذا النظام ينتظر اكتمال الشروط.\n")
        self.build()
        card = self.card("docs/compression.md")
        self.assertIn("> هذا النظام ينتظر اكتمال الشروط. - `docs/compression.md:5`", card)

    def test_an_arabic_marker_matches_with_its_harakat_stripped(self):
        self.write("docs/stripped.md",
                   "# ضغط\n"
                   "\n"
                   "## نظام ضغط — مؤجل بقرار المالك\n"
                   "\n"
                   "تفصيل عادي أول.\n"
                   "\n"
                   "> **هذا النظام لا يطبق الآن ولا يبدأ تصميمه.**\n")
        self.build()
        card = self.card("docs/stripped.md")
        self.assertIn("> **هذا النظام لا يطبق الآن ولا يبدأ تصميمه.** - "
                      "`docs/stripped.md:7`", card)

    def test_an_arabic_source_without_digits_still_has_quoted_coverage(self):
        self.write("docs/arabic.md",
                   "## قرارات\n"
                   "\n"
                   "- مرفوض إضافة أي اعتماد جديد.\n"
                   "- موقوف حتى إغلاق مشاكل الإطار.\n")
        self.build()
        card = self.card("docs/arabic.md")
        self.assertIn("## Decision coverage (verbatim)", card)
        self.assertIn("- مرفوض إضافة أي اعتماد جديد. - `docs/arabic.md:3`", card)
        self.assertIn("- موقوف حتى إغلاق مشاكل الإطار. - `docs/arabic.md:4`", card)
        self.assertIn("| قرارات | 1 | 2 |", card)

    def test_a_section_longer_than_the_sections_budget_is_dropped_whole(self):
        long_body = "".join(f"Line {number} of a long paragraph that no budget may cut.\n"
                            for number in range(1, 131))
        self.write("docs/long-section.md",
                   "# Open work\n"
                   "\n" + long_body + "\n"
                   "## Limits\n"
                   "\n"
                   "- Two lines of a short section.\n")
        self.build()
        sections = (self.root / GOV / "digests" / "SECTIONS.md").read_text(encoding="utf-8")
        self.assertNotIn("Line 1 of a long paragraph", sections)
        self.assertIn("## Limits", sections)
        for name in ("SECTIONS.md", "FACTS.md", "INDEX.md"):
            body = (self.root / GOV / "digests" / name).read_text(encoding="utf-8")
            self.assertNotIn("more line(s)", body)
        for card in (self.root / GOV / "digests" / "cards").glob("*.md"):
            self.assertNotIn("more line(s)", card.read_text(encoding="utf-8"))

    def test_a_section_entry_coordinate_names_the_line_it_quotes(self):
        # The entry quotes the body, so its coordinate names the body's first line rather than
        # the heading line above it.
        self.write("docs/coordinate.md",
                   "# Notes\n"
                   "\n"
                   "## Decision\n"
                   "\n"
                   "No code change this cycle.\n")
        self.build()
        sections = (self.root / GOV / "digests" / "SECTIONS.md").read_text(encoding="utf-8")
        self.assertIn("## Decision - `docs/coordinate.md:5`", sections)

    def test_the_cap_prints_the_true_remainder_and_the_dropped_markers(self):
        bullets = "".join(f"- Ruling {number}: a decision line with no body.\n"
                          for number in range(1, 86))
        self.write("docs/many.md", "## Decisions\n\n" + bullets)
        with cap_at(80):
            self.build()
            card = self.card("docs/many.md")
            self.assertIn("omitted by cap: 5", card)
            self.assertIn("- Ruling 80: a decision line with no body. - `docs/many.md:82`", card)
            self.assertNotIn("`docs/many.md:83`", card)
            self.assertIn("omitted markers: :83, :84, :85, :86, :87", card)
            code, _out, _err = run(self.root, "check")
            self.assertEqual(code, 0)

    def test_check_names_a_marker_line_the_card_does_not_quote(self):
        self.write("docs/gap.md",
                   "# Log\n"
                   "\n"
                   "## Notes\n"
                   "\n"
                   "- Deferred by the owner until the suite is green.\n")
        self.build()
        code, _out, _err = run(self.root, "check")
        self.assertEqual(code, 0)
        card_path = (self.root / GOV / "digests" / "cards"
                     / (digest.card_name("docs", "docs/gap.md") + ".md"))
        card = card_path.read_text(encoding="utf-8")
        head, _sep, _tail = card.partition("## Decision coverage (verbatim)")
        card_path.write_text(head, encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("decision marker unquoted: docs/gap.md:5 - Deferred by the owner", err)

    def test_a_credential_value_does_not_create_a_decision_marker(self):
        for chronology in (False, True):
            with self.subTest(chronology=chronology):
                prefix = "# Notes\n\n"
                if chronology:
                    prefix += "".join(f"## Entry {number}\n\n" + "Neutral text. " * 30 + "\n\n"
                                      for number in range(5))
                self.write("docs/credential.md", prefix + "password: decision\n")
                self.build()
                card = self.card("docs/credential.md")
                # The block may exist because the short section is quoted whole; what matters is
                # that the redacted value contributes no marker, so `check` has nothing to report.
                self.assertEqual(digest.unquoted_decision_lines(
                    "docs/credential.md", prefix + "password: decision\n", 0, card), [])
                self.assertIn("password: [redacted]", card)
                self.assertNotIn("password: decision", card)
                code, out, err = run(self.root, "check")
                self.assertEqual(code, 0, out + err)

    def test_check_redacts_a_missing_coverage_diagnostic(self):
        secret = "T213_SYNTHETIC_GAP_PASSWORD"
        # The credential follows the decision, so the marker survives redaction of the line's
        # tail; the diagnostic must name the marker and never the value.
        self.write("docs/secret-gap.md",
                   f"# Notes\n\n- Decision: wait for review; password: {secret}\n")
        self.build()
        code, out, err = run(self.root, "check")
        self.assertEqual(code, 0, out + err)
        card_path = (self.root / GOV / "digests" / "cards"
                     / (digest.card_name("docs", "docs/secret-gap.md") + ".md"))
        card = card_path.read_text(encoding="utf-8")
        card_path.write_text(card.partition("## Decision coverage (verbatim)")[0],
                             encoding="utf-8")
        code, out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("decision marker unquoted: docs/secret-gap.md:3", err)
        self.assertNotIn(secret, out + err)
        self.assertIn("password: [redacted]", err)

    def test_check_redacts_a_stale_source_diagnostic(self):
        self.write("docs/stale-secret.md", "# Notes\n\nAn ordinary note.\n")
        self.build()
        secret = "T213_SYNTHETIC_STALE_PASSWORD"
        self.write("docs/stale-secret.md",
                   "# Notes\n\nAn ordinary note.\n\n"
                   f"- Decision: wait for review; password: {secret}\n")
        code, out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("content changed: docs/stale-secret.md", err)
        self.assertIn("decision marker unquoted: docs/stale-secret.md:5", err)
        self.assertNotIn(secret, out + err)
        self.assertIn("password: [redacted]", err)

    def test_gap_helper_redacts_raw_input_before_reporting(self):
        secret = "T213_SYNTHETIC_RAW_PASSWORD"
        text = f"# Notes\n\n- Decision: wait for review; password: {secret}\n"
        gaps = digest.unquoted_decision_lines("docs/raw.md", text, 40, "")
        self.assertEqual(len(gaps), 1)
        self.assertNotIn(secret, "\n".join(gaps))
        self.assertIn("decision marker unquoted: docs/raw.md:43", gaps[0])
        self.assertIn("password: [redacted]", gaps[0])
        self.assertEqual(digest.unquoted_decision_lines(
            "docs/raw.md", "password: decision\n", 40, ""), [])

    def test_fences_close_only_on_a_matching_bare_marker_of_sufficient_length(self):
        for marker, other in (("`", "~"), ("~", "`")):
            with self.subTest(marker=marker):
                block = [marker * 4 + "text", marker * 3, "## Coverage", other * 4,
                         "## Decision coverage (verbatim)", marker * 4 + "literal",
                         "decision inside code", "  " + marker * 5 + "  "]
                text = "\n".join(block + ["", "- Deferred until review."])
                passages = digest.passages_of(text, offset=20)
                self.assertEqual(len(passages), 2)
                self.assertEqual(passages[0]["kind"], "code")
                self.assertEqual(passages[0]["start"], 21)
                self.assertEqual(passages[0]["lines"], [line.rstrip() for line in block])
                self.assertEqual(passages[1]["kind"], "bullet")
                self.assertEqual(passages[1]["start"], 30)
                self.assertEqual(passages[1]["markers"], [30])

    def test_a_fenced_heading_starts_no_section(self):
        for fence in ("```", "~~~"):
            with self.subTest(fence=fence):
                text = (f"## Examples\n\n{fence}text\n## Coverage\n"
                        "## Decision coverage (verbatim)\n"
                        f"- Deferred inside code.\n{fence}\n\n"
                        "- Requires approval after code.\n\n## Next\n\nOrdinary text.\n")
                coverage = digest.decision_coverage(text, offset=40)
                # A `#` line inside a fence is code, so it starts no section and moves nothing.
                self.assertEqual([entry["label"] for entry in coverage["entries"]],
                                 ["Examples", "Next"])
                self.assertEqual([p["start"] for p in coverage["entries"][0]["passages"]],
                                 [43, 49])
                self.assertEqual([p["start"] for p in coverage["entries"][1]["passages"]],
                                 [53])

    def test_decision_region_ignores_fenced_boundary_headings(self):
        for fence in ("```", "~~~"):
            with self.subTest(fence=fence):
                region = (f"\n{fence}text\n## Coverage\n"
                          f"## Decision coverage (verbatim)\n{fence}\n\n"
                          "- Deferred after code. - `docs/example.md:9`\n")
                card = ("## Decision coverage (verbatim)\n" + region + "\n## Coverage\n\n"
                        f"{fence}text\n## Decision coverage (verbatim)\n{fence}\n")
                self.assertEqual(digest.decision_region(card), region)
                self.assertEqual(digest.decision_region(
                    f"{fence}text\n## Decision coverage (verbatim)\n{fence}\n"), "")

    def test_code_coverage_keeps_fences_standalone_and_provenance_outside(self):
        for fence in ("```", "~~~"):
            with self.subTest(fence=fence):
                block = (f"{fence}text\n## Coverage\n## Decision coverage (verbatim)\n"
                         f"- Deferred inside code.\n{fence}")
                text = "## Examples\n\n" + block + "\n\n- Requires approval after code.\n"
                self.write("docs/fences.md", text)
                self.build()
                card = self.card("docs/fences.md")
                self.assertIn(block + "\n\n- source: `docs/fences.md:3`", card)
                region = digest.decision_region(card)
                self.assertIn(block, region)
                self.assertIn("- Requires approval after code. - `docs/fences.md:9`", region)
                self.assertIn("| Examples | 1 | 6 |", card)
                code, out, err = run(self.root, "check")
                self.assertEqual(code, 0, out + err)

    def test_mixed_fences_do_not_hide_a_later_marked_passage(self):
        for marker, other in (("`", "~"), ("~", "`")):
            with self.subTest(marker=marker):
                block = [marker * 4 + "text", marker * 3, other * 3,
                         "## Coverage", "## Decision coverage (verbatim)",
                         "decision inside code", marker * 5]
                text = "## Examples\n\n" + "\n".join(block + ["", "- Deferred after code."])
                self.write("docs/mixed.md", text)
                self.build()
                card = self.card("docs/mixed.md")
                region = digest.decision_region(card)
                self.assertIn("\n".join(block), region)
                self.assertIn("- Deferred after code. - `docs/mixed.md:11`", region)
                self.assertIn("| Examples | 1 | 8 |", card)
                self.assertEqual(digest.unquoted_decision_lines(
                    "docs/mixed.md", text, 0, card), [])
                code, out, err = run(self.root, "check")
                self.assertEqual(code, 0, out + err)

    def test_unterminated_code_is_closed_for_display_without_spending_source_budget(self):
        for marker in ("`", "~"):
            with self.subTest(marker=marker):
                block = [marker * 4 + "text", marker * 3, "decision inside code"] + ["value"] * 77
                text = "## Examples\n\n" + "\n".join(block) + "\n"
                self.write("docs/incomplete.md", text)
                self.build()
                card = self.card("docs/incomplete.md")
                self.assertIn("\n".join(block) + "\n" + marker * 4
                              + "\n\n- source: `docs/incomplete.md:3`"
                              + " (closing fence added for display)", card)
                self.assertIn("| Examples | 1 | 80 |", card)
                self.assertNotIn("omitted by cap", card)
                self.assertNotIn("omitted markers", card)
                headings = [p["lines"][0] for p in digest.passages_of(card)
                            if p["kind"] == "heading"]
                self.assertIn("## Coverage", headings)
                region = digest.decision_region(card)
                self.assertNotIn("per-file cap:", region)
                code, out, err = run(self.root, "check")
                self.assertEqual(code, 0, out + err)

    def test_an_oversized_code_passage_is_omitted_whole(self):
        self.assertEqual(digest.DECISION_LINE_CAP, 577)
        with cap_at(80):
            for fence in ("```", "~~~"):
                with self.subTest(fence=fence):
                    text = "\n".join([fence, "decision inside code"] + ["value"] * 78
                                     + [fence])
                    coverage = digest.decision_coverage(text, offset=12)
                    self.assertEqual(coverage["omitted"], 81)
                    self.assertEqual(coverage["capped"], {13})
                    card = "\n".join(digest.coverage_lines("docs/large.md", coverage))
                    self.assertNotIn("decision inside code", card)
                    self.assertIn("omitted by cap: 81", card)
                    self.assertIn("omitted markers: :13", card)

    def test_omitted_marker_coordinates_still_stop_at_twenty_four(self):
        text = "".join(f"- Ruling {number}.\n" for number in range(1, 111))
        with cap_at(80):
            coverage = digest.decision_coverage(text)
            card = "\n".join(digest.coverage_lines("docs/many.md", coverage))
            self.assertEqual(digest.OMITTED_MARKERS_PRINTED, 24)
            self.assertIn("omitted by cap: 30", card)
            self.assertIn("omitted markers: " + ", ".join(f":{n}" for n in range(81, 105))
                          + " (+6 more)", card)
            omitted = next(line for line in card.splitlines()
                           if line.startswith("omitted markers:"))
            self.assertNotIn(":105", omitted)

    def test_empty_heading_titles_do_not_abort_build_or_check(self):
        for level in range(1, 7):
            for whitespace in (" ", "   ", "\t"):
                with self.subTest(level=level, whitespace=whitespace):
                    text = "#" * level + whitespace + "\n\n- Deferred until review.\n"
                    self.write("docs/empty-heading.md", text)
                    self.build()
                    self.assertIn("- Deferred until review. - `docs/empty-heading.md:3`",
                                  digest.decision_region(self.card("docs/empty-heading.md")))
                    code, out, err = run(self.root, "check")
                    self.assertEqual(code, 0, out + err)
                    coverage = digest.decision_coverage(text)
                    self.assertEqual([entry["label"] for entry in coverage["entries"]], [""])

    def test_redaction_precedes_the_chronology_window_boundary(self):
        text = ("# Notes\n\n## Old\n\n" + "Neutral text. " * 100
                + "\n\npassword:\n## Decision\n\n- Deferred pending review.\n"
                "\n## Two\n\nOrdinary text.\n\n## Three\n\nOrdinary text.\n")
        self.write("docs/window.md", text)
        self.build()
        card = self.card("docs/window.md")
        self.assertIn("newest 3 of a chronology", card)
        self.assertIn("- Deferred pending review. - `docs/window.md:10`",
                      digest.decision_region(card))
        self.assertEqual(digest.newest_window(text, 3)[1], 7)
        # Redaction must not move a window boundary: `password:` at the end of a line is not a
        # separator followed by a value, so the heading under it still bounds its section.
        self.assertIn("## Decision", digest.redact(text))
        self.assertEqual(digest.newest_window(digest.redact(text), 3)[1], 7)
        code, out, err = run(self.root, "check")
        self.assertEqual(code, 0, out + err)

    def test_a_later_qualifier_paragraph_in_a_decision_section_is_quoted(self):
        self.write("docs/limits.md",
                   "## Body limits\n"
                   "\n"
                   "- The server must not accept a body over 1 MiB.\n"
                   "\n"
                   "Context paragraph one explains the shape of the budget.\n"
                   "\n"
                   "This applies after decompression, not to the compressed size.\n")
        self.build()
        card = self.card("docs/limits.md")
        region = digest.decision_region(card)
        self.assertIn("- The server must not accept a body over 1 MiB. - `docs/limits.md:3`", region)
        self.assertIn("Context paragraph one explains the shape of the budget. - "
                      "`docs/limits.md:5`", region)
        self.assertIn("This applies after decompression, not to the compressed size. - "
                      "`docs/limits.md:7`", region)
        self.assertIn("| Body limits | 1 | 3 |", card)

    def test_a_long_unmarked_section_keeps_its_paragraphs_out(self):
        # The short-section rule has to stop somewhere, or a card would be the source. Four
        # ordinary paragraphs carry no ruling, and no vocabulary word announces one.
        self.write("docs/context.md",
                   "## Background\n"
                   "\n"
                   "Context paragraph one explains the shape of the budget.\n"
                   "\n"
                   "Context paragraph two explains the shape of the budget.\n"
                   "\n"
                   "Context paragraph three explains the shape of the budget.\n"
                   "\n"
                   "Context paragraph four explains the shape of the budget.\n"
                   "\n"
                   "## Rulings\n"
                   "\n"
                   "- The owner must approve a new measurement round.\n")
        self.build()
        card = self.card("docs/context.md")
        region = digest.decision_region(card)
        self.assertIn("- The owner must approve a new measurement round.", region)
        self.assertNotIn("Context paragraph one", region)
        self.assertNotIn("Context paragraph two", region)
        self.assertIn("| Rulings | 11 | 1 |", card)

    def test_a_long_unmarked_section_still_quotes_its_list_items(self):
        self.write("docs/steps.md",
                   "## Procedure\n"
                   "\n"
                   "The procedure below is stated in items rather than in rules.\n"
                   "\n"
                   "- Fetch the baseline first.\n"
                   "\n"
                   "The middle paragraph carries no vocabulary of its own.\n"
                   "\n"
                   "- Measure before changing anything.\n"
                   "\n"
                   "The closing paragraph carries no vocabulary of its own either.\n"
                   "\n"
                   "- Record the result beside the command that produced it.\n")
        self.build()
        region = digest.decision_region(self.card("docs/steps.md"))
        self.assertIn("- Fetch the baseline first. - `docs/steps.md:5`", region)
        self.assertIn("- Measure before changing anything. - `docs/steps.md:9`", region)
        self.assertIn("- Record the result beside the command that produced it. - "
                      "`docs/steps.md:13`", region)
        self.assertNotIn("The middle paragraph", region)

    def test_a_short_unmarked_section_is_quoted_whole(self):
        # Judge C3's group 3: a "Common position" heading whose two paragraphs state two
        # properties that hold for every feature, and no line of them matches the vocabulary.
        self.write("docs/threat.md",
                   "# Threat note\n"
                   "\n"
                   "## Common position\n"
                   "\n"
                   "The attacker is a remote party with no credentials on this server.\n"
                   "\n"
                   "Two properties hold for all three features: a refusal is a plain status code\n"
                   "with no explanation of which check failed, and a feature that is not\n"
                   "configured costs nothing on the request path.\n")
        self.build()
        region = digest.decision_region(self.card("docs/threat.md"))
        self.assertIn("The attacker is a remote party with no credentials on this server. - "
                      "`docs/threat.md:5`", region)
        self.assertIn("configured costs nothing on the request path. - `docs/threat.md:7`",
                      region)

    def test_a_one_paragraph_gate_under_an_ordinary_heading_is_quoted(self):
        # Judge C3's group 4: the "First step" section is one sentence of sequencing.
        self.write("docs/decision.md",
                   "# Decision\n"
                   "\n"
                   "## First step\n"
                   "\n"
                   "The owner reads the consultation and approves the shape; only then does the\n"
                   "owner run the first round, and the anchor gate decides the later ones.\n")
        self.build()
        region = digest.decision_region(self.card("docs/decision.md"))
        self.assertIn("owner run the first round, and the anchor gate decides the later ones. - "
                      "`docs/decision.md:5`", region)

    def test_a_numbered_work_order_before_any_heading_is_quoted(self):
        # Judge C3's group 1: the owner's work order is a numbered list in the preamble, and the
        # ruling is the item itself. No item carries a vocabulary word, so only the list-item
        # rule can quote them; four preamble passages also keep the short-section rule out.
        self.write("docs/work.md",
                   "Work in this order:\n"
                   "\n"
                   "1. Audit the repository first.\n"
                   "2. Establish baselines before changing anything.\n"
                   "3. Preserve all existing public APIs.\n")
        self.build()
        region = digest.decision_region(self.card("docs/work.md"))
        for number in (3, 4, 5):
            self.assertIn(f"`docs/work.md:{number}`", region)
        self.assertIn("Establish baselines before changing anything.", region)
        self.assertIn("Preserve all existing public APIs.", region)

    def test_a_level_three_bullet_in_a_marked_subsection_is_quoted(self):
        # Judge C3's group 5: `### 5` holds three bullets; two carry a marker word and the third
        # ("Defensive Networking") states its rule without one. Level-3 headings now open a
        # section, and every list item in it is quoted whatever the vocabulary says.
        self.write("docs/resilience.md",
                   "# Vision\n"
                   "\n"
                   "### 5. Enterprise resilience\n"
                   "\n"
                   "- **Defensive Networking:** strict non-blocking timeouts and header byte limits.\n"
                   "- **Orphan-Free Scheduling:** every worker task must be cancel-safe.\n"
                   "- **Cross-Platform Parity:** core loops must abstract the system calls.\n")
        self.build()
        region = digest.decision_region(self.card("docs/resilience.md"))
        self.assertIn("**Defensive Networking:** strict non-blocking timeouts and header byte "
                      "limits. - `docs/resilience.md:5`", region)

    def test_a_multiline_bullet_in_a_short_section_is_quoted_whole(self):
        # Judge C3's group 2: section 3 of the security note is three passages - one lead
        # paragraph and two bullets, the second of which wraps over four lines - and none of
        # them uses a vocabulary word. The trailing `---` is a separator, not a fourth passage;
        # counting it would push the section past the short-section bound.
        self.write("docs/crypto.md",
                   "## 3. Cryptographic safety\n"
                   "\n"
                   "When a token signature is checked:\n"
                   "- standard string comparison `==` is not used, because it exits early.\n"
                   "- `ring::hmac::verify` is used, with the project's own\n"
                   "  `constant_time_eq` for comparisons over bytes. The project does not\n"
                   "  depend on a crate named `subtle`.\n"
                   "\n"
                   "---\n"
                   "\n"
                   "## 4. Next\n"
                   "\n"
                   "Ordinary text.\n")
        self.build()
        region = digest.decision_region(self.card("docs/crypto.md"))
        self.assertIn("When a token signature is checked: - `docs/crypto.md:3`", region)
        self.assertIn("standard string comparison `==` is not used, because it exits early. - "
                      "`docs/crypto.md:4`", region)
        self.assertIn("  depend on a crate named `subtle`. - `docs/crypto.md:5`", region)

    def test_a_thematic_break_does_not_join_the_paragraph_above_it(self):
        # Markdown lets `---` interrupt a paragraph with no blank line between them, so the
        # separator must end the quoted paragraph instead of being absorbed into it; otherwise
        # the card prints a stray rule as if the source had written it inside the ruling.
        self.write("docs/rule.md",
                   "## Rulings\n"
                   "\n"
                   "The port stays closed.\n"
                   "---\n"
                   "## Next\n"
                   "\n"
                   "Ordinary text.\n")
        self.build()
        region = digest.decision_region(self.card("docs/rule.md"))
        self.assertIn("The port stays closed. - `docs/rule.md:3`", region)
        self.assertNotIn("---", region)

    def test_a_wrapped_line_that_begins_with_a_number_is_not_a_list_item(self):
        # CommonMark lets an ordered marker interrupt a paragraph only when it starts at 1, so
        # `2750) and max start wait` closes the sentence above it instead of opening a new item;
        # a regex that accepts any number cuts the passage mid-sentence and prints a coordinate
        # on a line that does not start it.
        self.write("docs/wrapped-number.md",
                   "## Reading\n"
                   "\n"
                   "The slower policy sheds fewer jobs (304 done vs 299) and has the better p99 "
                   "(2555 vs\n"
                   "2750) and max start wait; the other wins the mean.\n")
        self.build()
        region = digest.decision_region(self.card("docs/wrapped-number.md"))
        self.assertIn("max start wait; the other wins the mean. - "
                      "`docs/wrapped-number.md:3`", region)
        self.assertNotIn("`docs/wrapped-number.md:4`", region)

    def test_a_long_unmarked_section_keeps_the_paragraph_that_closes_it(self):
        # The roadmap's standing rule ("No track below may add a hunk ... the numbers are gate
        # identities, not targets") sits in a long, plainly-worded section with no vocabulary
        # word and no bullet, and the old rule dropped every paragraph of it. The paragraph that
        # closes a section is where a document states what governs everything above it.
        self.write("docs/frame.md",
                   "## Frame\n"
                   "\n"
                   + "".join(f"Paragraph {number} records an ordinary reading.\n\n"
                             for number in range(1, 6))
                   + "No later track may soften this, and the number is an identity.\n"
                   "\n"
                   "- A bullet that stays.\n"
                   "\n"
                   "## Next\n"
                   "\n"
                   "Ordinary text.\n")
        self.build()
        region = digest.decision_region(self.card("docs/frame.md"))
        self.assertIn("No later track may soften this, and the number is an identity. - "
                      "`docs/frame.md:13`", region)
        self.assertIn("- A bullet that stays. - `docs/frame.md:15`", region)
        self.assertNotIn("Paragraph 1 records", region)

    def test_the_coverage_table_names_a_section_that_quoted_nothing(self):
        # A heading with no body is still a section the source has; a table that omits its row
        # makes a dropped section indistinguishable from one that never existed.
        self.write("docs/sections.md",
                   "## One\n"
                   "\n"
                   "A rule must apply.\n"
                   "\n"
                   "## Empty\n"
                   "\n"
                   "## Three\n"
                   "\n"
                   "Another rule must apply.\n")
        self.build()
        card = self.card("docs/sections.md")
        coverage = card.split("## Coverage", 1)[1]
        self.assertRegex(coverage, r"\| Empty \| 5 \| 0 \|")

    def test_a_nested_subsection_owns_its_lines_once(self):
        self.write("docs/nested.md",
                   "## Parent\n"
                   "\n"
                   "- The parent must keep its own item.\n"
                   "\n"
                   "### Child\n"
                   "\n"
                   "- The child must keep its own item.\n"
                   "\n"
                   "## Next\n"
                   "\n"
                   "Ordinary text.\n")
        self.build()
        card = self.card("docs/nested.md")
        region = digest.decision_region(card)
        self.assertEqual(region.count("`docs/nested.md:7`"), 1)
        self.assertIn("| Parent | 1 | 1 |", card)
        self.assertIn("| Child | 5 | 1 |", card)

    def test_a_withdrawal_makes_its_section_decision_bearing(self):
        self.write("docs/lock.md",
                   "# Lock split\n"
                   "\n"
                   "## Instrument design and its limits\n"
                   "\n"
                   "- The earlier `lockAvg` (~94 us) came from shared atomic accumulators and a "
                   "saturated queue; that number is withdrawn.\n"
                   "\n"
                   "## What this says\n"
                   "\n"
                   "The lock is not the bottleneck.\n")
        self.build()
        card = self.card("docs/lock.md")
        region = digest.decision_region(card)
        self.assertIn("that number is withdrawn. - `docs/lock.md:5`", region)
        self.assertIn("| Instrument design and its limits | 3 | ", card)

    def test_a_whole_paragraph_survives_instead_of_a_semicolon_prefix(self):
        paragraph = ("The gate must drop a table that was not produced by this run; otherwise "
                     "a pasted table would look measured and the report would claim evidence it "
                     "never gathered, which is the failure the semantic audit named when it "
                     "treated an old table as current. The same check must also name the path it "
                     "dropped, so a reader can re-run the command and see the same result "
                     "without guessing which file was dropped.")
        self.write("docs/gate.md", "# Gate\n\n" + paragraph + "\n")
        self.build()
        card = self.card("docs/gate.md")
        self.assertIn("without guessing which file was dropped.", card)
        self.assertIn(paragraph, card)

    def test_protocol_authorization_examples_survive_redaction(self):
        self.write("docs/auth.md",
                   "## Rulings\n"
                   "\n"
                   "- Send `Authorization: Bearer <token>` on every request.\n"
                   "- Never log `Authorization: Bearer`.\n"
                   "- Reject `Authorization: Bearer sk_live_FAKE123` outright.\n")
        self.build()
        card = self.card("docs/auth.md")
        self.assertIn("`Authorization: Bearer <token>`", card)
        self.assertIn("`Authorization: Bearer`", card)
        self.assertIn("Authorization: Bearer [redacted]", card)
        self.assertNotIn("sk_live_FAKE123", card)

    def test_a_placeholder_keeps_the_punctuation_that_closes_it(self):
        # A value capture that swallows the closing delimiter breaks the placeholder match, so
        # the example is destroyed along with the delimiter that follows it.
        self.write("docs/auth2.md",
                   "## Rulings\n"
                   "\n"
                   "- Send `Authorization: Bearer <token>`, then close.\n"
                   "- The rule names `authorization: <value>` in prose.\n"
                   "- A real secret is `Authorization: Bearer sk_live_FAKE123`, never quoted.\n"
                   "- Examples use `password='hunter2'` with a quoted value.\n")
        self.build()
        card = self.card("docs/auth2.md")
        self.assertIn("`Authorization: Bearer <token>`, then close.", card)
        self.assertIn("`authorization: <value>` in prose.", card)
        self.assertIn("Authorization: Bearer [redacted]", card)
        self.assertNotIn("sk_live_FAKE123", card)
        self.assertNotIn("hunter2", card)

    def test_an_ellipsis_credential_example_is_not_cut_in_half(self):
        # `password=…` and `token: …` teach the rule with placeholders, not values; a redaction
        # that treats the ellipsis as a secret deletes the middle of the sentence and leaves a
        # fragment naming two of the three patterns.
        self.write("docs/redact.md",
                   "## Rule\n"
                   "\n"
                   "A credential value never leaves its source: `password=…`, `token: …` and\n"
                   "`Authorization: <credential>` are redacted before quoting.\n")
        self.build()
        region = digest.decision_region(self.card("docs/redact.md"))
        self.assertIn("`password=…`, `token: …` and", region)
        self.assertNotIn("[redacted]", region)

    def test_a_one_paragraph_note_is_quoted_and_a_title_only_source_is_not(self):
        # A card without a coverage block is now the exception, not the rule: a one-paragraph
        # note is a short section and is quoted whole. A heading with no body contributes
        # nothing, so a title-only source still gets no block.
        self.write("docs/plain.md", "# Plain\n\nA note that holds no rules and no numbers.\n")
        self.build()
        self.assertIn("A note that holds no rules and no numbers. - `docs/plain.md:3`",
                      self.card("docs/plain.md"))
        self.write("docs/title.md", "# Title only\n")
        self.build()
        card = self.card("docs/title.md")
        self.assertNotIn("## Coverage", card)
        self.assertNotIn("Decision coverage", card)

    def test_a_bold_lead_paragraph_in_a_decision_section_is_quoted(self):
        self.write("docs/hop.md",
                   "## Client identity\n"
                   "\n"
                   "**Asset.** The limiter's per-client budget.\n"
                   "\n"
                   "**The rule: trust a hop only if it is trusted.**\n"
                   "\n"
                   "**Malformed entries stop the walk.** A port suffix is the point past which\n"
                   "nothing is trusted.\n")
        self.build()
        card = self.card("docs/hop.md")
        region = digest.decision_region(card)
        self.assertIn("**Malformed entries stop the walk.** A port suffix is the point past which\n"
                      "nothing is trusted. - `docs/hop.md:7`", region)

    def test_the_cap_cannot_leave_a_decision_section_at_zero(self):
        dense = "".join(f"- Ruling {number} refused.\n" for number in range(1, 86))
        self.write("docs/dense.md",
                   "## Rulings\n"
                   "\n" + dense + "\n"
                   "## Decisions, second set\n"
                   "\n"
                   "- Fix the measured problems first.\n"
                   "- Keep code quality second.\n")
        with cap_at(80):
            self.build()
            card = self.card("docs/dense.md")
            # Round-robin: the second section's two bullets are taken before the dense
            # section's eighty-sixth line, so no section is starved by its neighbour's length.
            self.assertIn("- Fix the measured problems first. - `docs/dense.md:91`", card)
            self.assertIn("- Keep code quality second. - `docs/dense.md:92`", card)
            self.assertIn("| Decisions, second set | 89 | 2 |", card)
            self.assertIn("per-file cap: 80 quoted decision lines", card)
            self.assertIn("omitted by cap: 7", card)
            self.assertIn("omitted markers: :81, :82, :83, :84, :85, :86, :87", card)


    def test_a_spaced_credential_value_leaves_no_fragment_of_itself(self):
        self.write("docs/spaced.md",
                   "## Rulings\n"
                   "\n"
                   "- password: alpha beta gamma\n"
                   "- authorization: Bearer abc def\n")
        self.build()
        card = self.card("docs/spaced.md")
        self.assertIn("password: [redacted]", card)
        self.assertIn("authorization: Bearer [redacted]", card)
        for fragment in ("alpha", "beta", "gamma", "abc", "def"):
            self.assertNotIn(fragment, card)
        redacted = digest.redact("password: alpha beta gamma\n"
                                 "authorization: Bearer abc def\n")
        self.assertEqual(digest.redact(redacted), redacted)

    def test_redaction_ends_at_the_line_that_carries_the_secret(self):
        # A separator with no value on its own line must not consume the next line: doing so
        # turned the heading below `password:` into `[redacted] Decision` and moved a window.
        text = "password:\n## Decision\nbody\n\napi_key =\n\nnext paragraph\n"
        self.assertEqual(digest.redact(text), text)

    def test_a_credential_label_that_closes_its_own_code_span_keeps_its_sentence(self):
        # The policy note teaches the line rule with `password:` at the end of a sentence; the
        # redactor fired on the label and deleted the rest of the sentence it was quoting.
        text = "so `password:` at the end of a line does not redact the heading below it\n"
        self.assertEqual(digest.redact(text), text)

    def test_a_code_span_value_after_a_credential_label_is_still_redacted(self):
        self.assertEqual(digest.redact("password: `hunter2`\n"), "password: [redacted]`\n")

    def test_a_fenced_heading_does_not_move_a_chronology_window(self):
        text = ("# Top\n\n## One\n\nbody\n\n```\n## Not a heading\n```\n\n"
                "## Two\n\nbody\n")
        self.assertEqual([title for _level, title in digest.headings_of(text)],
                         ["Top", "One", "Two"])
        self.assertEqual([title for title, _line, _body in digest.sections_of(text)],
                         ["Top", "One", "Two"])
        tail, offset = digest.newest_window(text, 2)
        self.assertEqual(offset, 2)
        self.assertTrue(tail.startswith("## One"))

    def test_a_decision_table_is_quoted_row_by_row(self):
        self.write("docs/table.md",
                   "## Rulings\n"
                   "\n"
                   "| rule | state |\n"
                   "|---|---|\n"
                   "| push | refused |\n")
        self.build()
        region = digest.decision_region(self.card("docs/table.md"))
        self.assertIn("| rule | state | - `docs/table.md:3`", region)
        self.assertIn("| push | refused | - `docs/table.md:5`", region)

    def test_a_refuted_or_corrected_claim_is_quoted(self):
        self.write("docs/withdrawn.md",
                   "## Earlier reading\n"
                   "\n"
                   "The topology reading was refuted by a compiled client.\n"
                   "\n"
                   "## Correction\n"
                   "\n"
                   "The census count was corrected after the recount.\n")
        self.build()
        card = self.card("docs/withdrawn.md")
        region = digest.decision_region(card)
        self.assertIn("The topology reading was refuted by a compiled client. - "
                      "`docs/withdrawn.md:3`", region)
        self.assertIn("The census count was corrected after the recount. - "
                      "`docs/withdrawn.md:7`", region)

    def test_arabic_directive_markers_are_quoted(self):
        # One marker per section: a shared section would stay decision-bearing through its
        # neighbour and the case could not tell whether this marker matched at all.
        self.write("docs/ar-rules.md",
                   "## قواعد أولى\n"
                   "\n"
                   "- يجب أن يبقى التغيير صغيرًا.\n"
                   "\n"
                   "## قواعد ثانية\n"
                   "\n"
                   "- لا يجوز الدفع من فرع تجريبي.\n")
        self.build()
        card = self.card("docs/ar-rules.md")
        region = digest.decision_region(card)
        self.assertIn("- يجب أن يبقى التغيير صغيرًا. - `docs/ar-rules.md:3`", region)
        self.assertIn("- لا يجوز الدفع من فرع تجريبي. - `docs/ar-rules.md:7`", region)

    def test_directive_vocabulary_is_quoted_without_an_announcement_word(self):
        self.write("docs/directives.md",
                   "## One\n"
                   "\n"
                   "- The owner must convene an internal panel.\n"
                   "\n"
                   "## Two\n"
                   "\n"
                   "- The ADR shall name the chosen engine.\n"
                   "\n"
                   "## Three\n"
                   "\n"
                   "- Testing is required before a merge.\n")
        self.build()
        card = self.card("docs/directives.md")
        region = digest.decision_region(card)
        for number, line in ((3, "- The owner must convene an internal panel."),
                             (7, "- The ADR shall name the chosen engine."),
                             (11, "- Testing is required before a merge.")):
            self.assertIn(f"{line} - `docs/directives.md:{number}`", region)

    def test_a_chronology_quotes_an_early_rule_outside_its_newest_window(self):
        early = "## Early rule\n\n- The owner must approve every merge.\n\n"
        filler = "".join(f"## Entry {number}\n\n" + "Neutral text. " * 40 + "\n\n"
                         for number in range(1, 6))
        self.write("docs/history.md", "# History\n\n" + early + filler)
        self.build()
        card = self.card("docs/history.md")
        self.assertIn("newest 3 of a chronology", card)
        self.assertIn("- The owner must approve every merge. - `docs/history.md:5`",
                      digest.decision_region(card))
        code, out, err = run(self.root, "check")
        self.assertEqual(code, 0, out + err)
        card_path = (self.root / GOV / "digests" / "cards"
                     / (digest.card_name("docs", "docs/history.md") + ".md"))
        card_path.write_text(card.partition("## Decision coverage (verbatim)")[0],
                             encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("decision marker unquoted: docs/history.md:5", err)


class DigestCheck(unittest.TestCase):
    def setUp(self):
        self.root = make_project()
        self.addCleanup(shutil.rmtree, self.root, True)
        (self.root / "docs" / "a.md").write_text(
            "# A\n\nThe router must reject a duplicated parameter name.\n", encoding="utf-8")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)

    def test_a_fresh_build_checks_green(self):
        code, out, _err = run(self.root, "check")
        self.assertEqual(code, 0)
        self.assertIn("[OK]", out)

    def test_a_changed_source_makes_check_fail(self):
        (self.root / "docs" / "a.md").write_text(
            "# A\n\nThe router must reject a duplicated parameter name.\n"
            "\nA second paragraph must be noticed.\n", encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("content changed", err)

    def test_a_new_source_makes_check_fail(self):
        (self.root / "docs" / "b.md").write_text("# B\n\nA new note must be indexed.\n",
                                                 encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("new since the last build", err)

    def test_a_deleted_source_makes_check_fail(self):
        (self.root / "docs" / "a.md").unlink()
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("source gone: docs/a.md", err)

    def test_a_hand_edited_digest_makes_check_fail(self):
        index = self.root / GOV / "digests" / "INDEX.md"
        index.write_text(index.read_text(encoding="utf-8") + "\nAn opinion.\n", encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("edited by hand: INDEX.md", err)

    def test_a_deleted_card_makes_check_fail(self):
        card = next((self.root / GOV / "digests" / "cards").glob("*.md"))
        card.unlink()
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn(f"derived artifact missing: cards/{card.name}", err)

    def test_a_missing_manifest_is_exit_two(self):
        (self.root / GOV / "digests" / "manifest.json").unlink()
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 2)
        self.assertIn("manifest missing", err)

    def test_an_unusable_manifest_is_exit_two_without_touching_the_sources(self):
        (self.root / GOV / "digests" / "manifest.json").write_text(
            json.dumps({"tool": "digest_corpus.py"}), encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 2)
        self.assertIn("manifest unusable", err)

    def test_a_missing_declared_repository_root_refuses_the_build(self):
        shutil.rmtree(self.root / "docs")
        cards = self.root / GOV / "digests" / "cards"
        before = sorted(path.name for path in cards.glob("*.md"))
        code, _out, err = run(self.root, "build")
        self.assertEqual(code, 2)
        self.assertIn("repository root missing", err)
        self.assertEqual(sorted(path.name for path in cards.glob("*.md")), before)
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 1)
        self.assertIn("repository root is missing", err)

    def test_a_missing_external_root_is_a_warning_not_a_failure(self):
        gone = self.root / "gone-external"
        scope = scope_for(self.root, [{"role": "external-x", "path": gone.as_posix(),
                                       "exts": [".md"]}])
        (self.root / GOV / "digests" / "scope.json").write_text(json.dumps(scope),
                                                               encoding="utf-8")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 0)
        self.assertIn("external root absent", err)

    def test_an_external_source_that_is_new_changed_or_gone_is_a_warning(self):
        external = Path(tempfile.mkdtemp(prefix="aether-digest-ext-"))
        self.addCleanup(shutil.rmtree, external, True)
        note = external / "note.md"
        note.write_text("# Note\n\nA scratch note must stay short.\n", encoding="utf-8")
        scope = scope_for(self.root, [{"role": "external-x", "path": external.as_posix(),
                                       "exts": [".md"]}])
        (self.root / GOV / "digests" / "scope.json").write_text(json.dumps(scope),
                                                               encoding="utf-8")
        code, _out, _err = run(self.root, "build")
        self.assertEqual(code, 0)

        note.write_text("# Note\n\nA scratch note must stay short.\n\nAnd say more.\n",
                        encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 0)
        self.assertIn("external source changed", err)

        (external / "second.md").write_text("# Two\n\nA second scratch note.\n", encoding="utf-8")
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 0)
        self.assertIn("external source new", err)

        note.unlink()
        (external / "second.md").unlink()
        code, _out, err = run(self.root, "check")
        self.assertEqual(code, 0)
        self.assertIn("external source gone", err)


if __name__ == "__main__":
    unittest.main()
