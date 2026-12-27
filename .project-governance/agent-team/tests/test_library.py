"""Tests for agent_team_lib: the text helpers and the model fallback rules.

The library exists so both governance tools share one definition of "similar", "summarize"
and "the model is gone". These tests pin the properties the tools rely on: a summary quotes
whole sentences (never a wrapped fragment), a rule is an obligation rather than a fact, and a
fallback is tried only when the diagnostic blames the model.

Run:  python -B -m unittest discover -s .project-governance/agent-team/tests
"""

import pathlib
import sys
import unittest

TEAM = pathlib.Path(__file__).resolve().parent.parent
if str(TEAM) not in sys.path:
    sys.path.insert(0, str(TEAM))

from agent_team_lib import models, text  # noqa: E402


class SimilarityTests(unittest.TestCase):
    def test_restated_wording_scores_high_and_unrelated_text_scores_low(self):
        first = "The gate refuses a table that was not produced in this environment and must not be cited."
        second = "The gate refuses a table that was not produced in this environment and must not be cited now."
        unrelated = "A streamed response's declared length is enforced on both frontends at the boundary."
        self.assertGreater(text.similarity(first, second), 0.8)
        self.assertLess(text.similarity(first, unrelated), 0.2)

    def test_containment_sees_a_short_copy_inside_a_long_document(self):
        short = "Every change must include tests that cover it and must not introduce regressions."
        long_text = (short + " " +
                     "A failed gate is recorded as failed, and only the owner measures performance, "
                     "on a quiet host, from an exported tree, before any number enters a record.")
        self.assertEqual(text.containment(short, long_text), 1.0)
        self.assertLess(text.similarity(short, long_text), 0.8)

    def test_pairs_reports_only_strong_pairs_strongest_first(self):
        documents = {
            "a.md": "The worker records every attempt and moves to the next candidate when the model is gone.",
            "b.md": "The worker records every attempt and moves to the next candidate when the model is gone today.",
            "c.md": "The h2 writer slices the crossing chunk and stops at the promised length.",
        }
        found = text.pairs(documents, threshold=0.55)
        self.assertEqual(len(found), 1)
        self.assertEqual({found[0]["a"], found[0]["b"]}, {"a.md", "b.md"})
        self.assertIn("containment", found[0])
        self.assertEqual(text.pairs(documents, threshold=0.99), [])


class SummarizeTests(unittest.TestCase):
    def test_a_wrapped_paragraph_is_one_sentence_not_three_fragments(self):
        markdown = (
            "The registry keeps every connection bounded and records a diagnostic\n"
            "for each refused connection on the same line the client saw.\n"
        )
        summary = text.summarize(markdown, max_sentences=2, max_chars=2000)
        self.assertIn("records a diagnostic for each refused connection on the same line", summary)
        self.assertNotIn("\nfor each refused", summary)

    def test_identifier_inventories_and_injection_logs_do_not_beat_the_lesson(self):
        noise = ("The suite covers test_a_one_two_three, test_b_one_two_three, "
                 "test_c_one_two_three and test_d_one_two_three.")
        run_log = "Fifteen injections into a scratch copy proved the refusal on every path and the restore."
        lesson = ("A retired model does not fail the job: the worker moves to the next candidate, "
                  "records what each attempt answered, and keeps the task error terminal.")
        summary = text.summarize("\n".join((noise, run_log, lesson)), max_sentences=3, max_chars=2000)
        self.assertIn("A retired model does not fail the job", summary)
        self.assertNotIn("test_a_one_two_three", summary)
        self.assertNotIn("Fifteen injections", summary)

    def test_a_near_duplicate_is_dropped_and_the_winners_keep_source_order(self):
        first = "The gate refuses a table that was not produced in this environment and must not be cited."
        copy = "The gate refuses a table that was not produced in this environment and must not be cited now."
        last = "Every change must include tests that cover it and must not introduce regressions at all."
        summary = text.summarize("\n".join((first, copy, last)), max_sentences=3, max_chars=2000)
        self.assertNotIn("must not be cited now", summary)
        self.assertLess(summary.index("The gate refuses"), summary.index("Every change must include"))

    def test_max_chars_is_a_bound_not_a_suggestion(self):
        too_long = ("The rule holds under load because " + "the queue is bounded and " * 20
                    + "the refusal names the limit.")
        just_right = "The refusal names the limit the client crossed."
        summary = text.summarize(too_long + " " + just_right, max_sentences=5, max_chars=120)
        self.assertEqual(summary, just_right)
        self.assertEqual(text.summarize(too_long, max_sentences=5, max_chars=120), "")


class RulesTests(unittest.TestCase):
    def test_must_is_a_rule_but_a_mid_sentence_never_is_a_fact(self):
        markdown = ("The value has never been measured here and no document claims it.\n"
                    "Every change must include tests that cover it and must not introduce regressions.\n")
        found = text.rules(markdown)
        self.assertEqual(found, ["Every change must include tests that cover it and must not introduce "
                                 "regressions."])

    def test_quote_and_list_markers_are_stripped_and_a_lead_in_is_not_a_rule(self):
        markdown = ("> - Do not publish or delete important data without explicit authorization.\n\n"
                    "All four must hold, and each is checked in this order:\n\n"
                    "clock cycles in vision four has never been measured here by anyone\n")
        found = text.rules(markdown)
        self.assertEqual(found, ["Do not publish or delete important data without explicit authorization."])
        for rule in found:
            self.assertFalse(rule.startswith((">", "-", " ")))

    def test_a_numbered_list_item_loses_its_marker(self):
        markdown = ("3. *Keep* the response budget as one number that the writer and the reader "
                    "must both read.\n")
        self.assertEqual(text.rules(markdown),
                         ["Keep the response budget as one number that the writer and the reader "
                          "must both read."])

    def test_the_later_wording_replaces_the_earlier_one(self):
        markdown = ("Do not publish or merge into the main branch without the owner's explicit "
                    "approval.\n\n"
                    "Do not publish or merge into the main branch without the owner's explicit "
                    "written approval.\n")
        found = text.rules(markdown)
        self.assertEqual(len(found), 1)
        self.assertIn("written approval", found[0])

    def test_history_lines_are_not_rules(self):
        markdown = ("[RECORDED] The readiness report must not be cited by any later document.\n\n"
                    "Track 12 record must be green before the ladder ends.\n")
        self.assertEqual(text.rules(markdown), [])

    def test_only_the_latest_limit_rules_are_kept(self):
        markdown = "\n\n".join((
            "Rule one must hold for every accepted connection that arrives at the listener.",
            "Rule two must hold for every refused socket that arrives during the shed window.",
            "Rule three must hold for every streamed response that crosses its promised length.",
            "Rule four must hold for every header field that repeats on one request.",
            "Rule five must hold for every worker that exits before writing its result.",
        ))
        found = text.rules(markdown, limit=2)
        self.assertEqual([rule.split()[1] for rule in found], ["four", "five"])


class StructureTests(unittest.TestCase):
    def test_sections_read_level_one_and_two_with_their_bodies(self):
        markdown = "# One\nalpha\n\n## Two\nbeta\n\n### Three\ngamma\n"
        found = text.sections(markdown)
        self.assertEqual([(item["title"], item["level"]) for item in found], [("One", 1), ("Two", 2)])
        self.assertIn("beta", found[1]["body"])
        # A level-3 heading belongs to its level-2 parent, so a summary of "Two" keeps it.
        self.assertIn("### Three", found[1]["body"])

    def test_merge_unique_keeps_only_the_paragraphs_the_base_does_not_say(self):
        base = "The gate refuses a table that was not produced in this environment and must not be cited.\n"
        extra = ("The gate refuses a table that was not produced in this environment and must not be cited.\n\n"
                 "The worker tries the next configured model only when the diagnostic blames the model.\n")
        self.assertEqual(text.merge_unique(base, extra),
                         ["The worker tries the next configured model only when the diagnostic "
                          "blames the model."])

    def test_paragraphs_join_wrapped_lines_and_skip_fenced_code(self):
        markdown = "one line\ncontinues here\n\n```\nnot prose\n```\n\nsecond paragraph\n"
        self.assertEqual(text.paragraphs(markdown), ["one line continues here", "second paragraph"])


class ModelCandidateTests(unittest.TestCase):
    def test_candidates_are_override_then_configured_model_then_fallbacks_without_duplicates(self):
        engine = {"model": "base", "models": ["fallback", "base", "second"]}
        self.assertEqual(models.candidates(engine), ["base", "fallback", "second"])
        self.assertEqual(models.candidates(engine, "chosen"), ["chosen", "base", "fallback", "second"])

    def test_a_comma_string_of_models_is_read_as_a_list(self):
        engine = {"model": "base", "models": "one, two ,one"}
        self.assertEqual(models.candidates(engine), ["base", "one", "two"])

    def test_an_engine_with_no_model_names_returns_no_candidates(self):
        self.assertEqual(models.candidates({}), [])

    def test_only_a_diagnostic_that_names_the_model_is_a_fallback_hint(self):
        self.assertIn("model not found", models.unavailable_hint("Error: Model not found: gpt-x"))
        self.assertIsNotNone(models.unavailable_hint("MODEL_NOT_FOUND"))
        self.assertIsNotNone(models.unavailable_hint("this model has been deprecated"))
        self.assertIsNone(models.unavailable_hint("the model wrote the file and the worker continued"))
        self.assertIsNone(models.unavailable_hint("model_deleted_by_user"))

    def test_the_fallback_note_names_the_failed_and_the_answering_model(self):
        note = models.fallback_note("retired-model", "free-model")
        self.assertIn("retired-model", note)
        self.assertIn("free-model", note)


if __name__ == "__main__":
    unittest.main()
