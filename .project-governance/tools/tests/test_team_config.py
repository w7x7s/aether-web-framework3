"""This repository's own routine presets, declared once in the team's dispatcher.json.

The dispatcher ships with no presets, so its own suite never names one; these three belong to this
project and are what `gates.sh` and the census actually run. Pinning them here keeps the product
suite installable in any project while the repository's ladder stays checked.
"""
import json
import pathlib
import unittest

TEAM = pathlib.Path(__file__).resolve().parents[2] / "agent-team"


class RepositoryRoutineTest(unittest.TestCase):
    def test_the_ladder_routines_are_declared_with_steps(self):
        config = json.loads((TEAM / "dispatcher.json").read_text(encoding="utf-8"))
        declared = config.get("routines", {})
        for name in ("gates", "census", "tests"):
            self.assertIn(name, declared)
            self.assertTrue(declared[name].get("steps"), name)
