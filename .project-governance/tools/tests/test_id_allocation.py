"""Regression tests for governance ID allocation.

The tool deletes an item from its list when it is closed, and `next_id` used to
take the maximum over the items still present. Closing the highest-numbered
item therefore made its number available again, and the event log already holds
three such reuses (PROB-0007, PROB-0017, REQ-0001). These tests pin the fix:
allocation also considers every ID the ledger has ever recorded, so a closed
number is never handed out twice.
"""
import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

# Importing the tool would otherwise leave a __pycache__ inside tools/.
sys.dont_write_bytecode = True

TOOL = Path(__file__).resolve().parents[1] / "project_governance_bootstrap.py"
spec = importlib.util.spec_from_file_location("project_governance_bootstrap", TOOL)
pgb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pgb)


class IdAllocationTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        (self.root / ".project-governance").mkdir()

    def tearDown(self):
        self._tmp.cleanup()

    def write_json(self, name, data):
        (self.root / ".project-governance" / name).write_text(
            json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8"
        )

    def write_log(self, records):
        path = self.root / ".project-governance" / "event_log.jsonl"
        with path.open("w", encoding="utf-8") as f:
            for rec in records:
                f.write(json.dumps(rec, ensure_ascii=False) + "\n")

    def add(self, kind, title):
        self.assertEqual(pgb.add_item(self.root, kind, title), 0)
        return json.loads(
            (self.root / ".project-governance" / (kind + "s.json")).read_text(encoding="utf-8")
        )[-1]["id"]

    def test_closing_the_highest_id_does_not_recycle_it(self):
        self.write_json("problems.json", [])
        self.write_log([
            {"time": "2026-10-20T00:00:00Z", "action": "new_problem", "id": "PROB-0001", "title": "first"},
        ])
        self.assertEqual(self.add("problem", "first replacement"), "PROB-0002")
        self.assertEqual(pgb.done_item(self.root, "PROB-0002"), 0)
        self.assertEqual(self.add("problem", "second replacement"), "PROB-0003")

    def test_the_real_prob_0017_shape(self):
        # Two different problems were created under this ID: the second must not
        # reuse it even though the ledger's newest entry for it was a deletion.
        self.write_json("problems.json", [])
        self.write_log([
            {"time": "2026-10-21T12:45:14Z", "action": "new_problem", "id": "PROB-0017", "title": "websocket bypass"},
            {"time": "2026-10-21T12:57:10Z", "action": "done_and_deleted", "id": "PROB-0017", "from": "problems"},
            {"time": "2026-10-23T13:43:59Z", "action": "new_problem", "id": "PROB-0017", "title": "write buffer"},
            {"time": "2026-10-23T18:59:37Z", "action": "done_and_deleted", "id": "PROB-0017", "from": "problems"},
        ])
        self.assertEqual(self.add("problem", "next problem"), "PROB-0018")

    def test_open_items_and_the_ledger_both_count(self):
        self.write_json("problems.json", [
            {"id": "PROB-0005", "title": "open one", "description": "", "created_at": "", "status": "open", "type": "problem"},
        ])
        self.write_log([
            {"time": "2026-10-20T00:00:00Z", "action": "new_problem", "id": "PROB-0009", "title": "closed high"},
            {"time": "2026-10-20T00:01:00Z", "action": "done_and_deleted", "id": "PROB-0009", "from": "problems"},
        ])
        self.assertEqual(self.add("problem", "another problem"), "PROB-0010")

    def test_prefixes_do_not_borrow_each_other_numbers(self):
        self.write_json("requirements.json", [])
        self.write_log([
            {"time": "2026-10-20T00:00:00Z", "action": "new_problem", "id": "PROB-0009", "title": "a problem"},
        ])
        self.assertEqual(self.add("requirement", "a requirement"), "REQ-0001")

    def test_without_a_ledger_the_first_id_is_still_0001(self):
        self.write_json("problems.json", [])
        self.assertEqual(self.add("problem", "only problem"), "PROB-0001")

    def test_a_malformed_ledger_line_does_not_break_allocation(self):
        self.write_json("problems.json", [])
        path = self.root / ".project-governance" / "event_log.jsonl"
        path.write_text(
            '{"action": "new_problem", "id": "PROB-0004", "title": "valid"}\n'
            "not json at all\n"
            '{"action": "new_problem", "id": "PROB-0005", "title": "also valid"}\n',
            encoding="utf-8",
        )
        self.assertEqual(self.add("problem", "after garbage"), "PROB-0006")


if __name__ == "__main__":
    unittest.main()
