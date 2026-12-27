"""Individual-file atomicity and recoverable completion under process termination."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.dont_write_bytecode = True
TOOL = Path(__file__).resolve().parents[1] / "project_governance_bootstrap.py"


def load_tool(path):
    spec = importlib.util.spec_from_file_location("persistence_bootstrap", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


pgb = load_tool(TOOL)
ITEM = {"id": "PROB-0001", "title": "حفظ المهمة", "description": "evidence\nsecond line",
        "status": "open", "type": "problem", "created_at": "2026-11-12T00:00:00Z",
        "evidence": {"path": "test.txt", "result": "verified"}}
NEW_ITEMS = [ITEM, {"id": "PROB-0002", "title": "new item"}]


def crash_worker(tool, root, operation, checkpoint, port):
    module = load_tool(Path(tool))
    root = Path(root)

    def stop_here(label):
        if checkpoint == label:
            with socket.create_connection(("127.0.0.1", int(port)), timeout=10) as connection:
                connection.sendall(label.encode())
                connection.settimeout(None)
                connection.recv(1)
            raise AssertionError("parent must terminate the paused worker")

    original_temp = tempfile.NamedTemporaryFile

    class PartialWriter:
        def __init__(self, *args, **kwargs):
            self.file = original_temp(*args, **kwargs)

        def __enter__(self):
            return self

        def __exit__(self, *args):
            return self.file.__exit__(*args)

        def __getattr__(self, key):
            return getattr(self.file, key)

        def write(self, data):
            cut = max(1, len(data) // 2)
            self.file.write(data[:cut])
            self.file.flush()
            stop_here("partial-write")
            return cut + self.file.write(data[cut:])

    original_replace = os.replace

    def replace(source, destination):
        stop_here("before-replace")
        original_replace(source, destination)
        stop_here("after-replace")
        if Path(destination).name == "problems.json":
            stop_here("after-delete")

    original_log = module.log

    def log(root, action, data):
        original_log(root, action, data)
        if action == "completion_intent":
            stop_here("after-intent")

    with mock.patch.object(module.tempfile, "NamedTemporaryFile", PartialWriter), \
         mock.patch.object(module.os, "replace", replace), \
         mock.patch.object(module, "log", log):
        if operation == "save":
            module.save_json_list(root, "problems", NEW_ITEMS)
        elif operation == "log":
            module.log(root, "probe", {"title": ITEM["title"]})
        else:
            module.done_item(root, ITEM["id"])
    raise AssertionError("checkpoint was never reached")


class PersistenceTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.gov = self.root / ".project-governance"
        self.gov.mkdir()
        self.path = self.gov / "problems.json"
        self.original = (json.dumps([ITEM], ensure_ascii=False, indent=2) + "\n").encode()
        self.path.write_bytes(self.original)
        self.ledger = self.gov / "event_log.jsonl"
        self.history = b'{"action":"new_problem","id":"PROB-0001","title":"original"}\r\n'
        self.ledger.write_bytes(self.history)

    def records(self):
        return [json.loads(line) for line in self.ledger.read_bytes().splitlines()]

    def test_save_roundtrips_unicode_and_leaves_no_temporary(self):
        pgb.save_json_list(self.root, "problems", NEW_ITEMS)
        self.assertEqual(pgb.load_json_list(self.root, "problems"), NEW_ITEMS)
        self.assertEqual(list(self.gov.glob(".*.tmp")), [])

    def test_serialization_failure_never_touches_old_list(self):
        with self.assertRaises(TypeError):
            pgb.save_json_list(self.root, "problems", [object()])
        self.assertEqual(self.path.read_bytes(), self.original)
        self.assertEqual(list(self.gov.glob(".*.tmp")), [])

    def test_write_fsync_and_replace_failures_preserve_both_destinations(self):
        for operation in ("save", "log"):
            for stage in ("create", "write", "flush", "fsync", "replace"):
                with self.subTest(operation=operation, stage=stage):
                    original_temp = tempfile.NamedTemporaryFile

                    def temp(*args, **kwargs):
                        file = original_temp(*args, **kwargs)
                        real_write = file.write

                        def write(data):
                            real_write(data[:3])
                            file.flush()
                            raise OSError("injected partial write")

                        if stage == "write":
                            file.write = write
                        else:
                            file.flush = mock.Mock(side_effect=OSError("injected flush"))
                        return file

                    if stage in ("write", "flush"):
                        patcher = mock.patch.object(pgb.tempfile, "NamedTemporaryFile", side_effect=temp)
                    elif stage == "create":
                        patcher = mock.patch.object(pgb.tempfile, "NamedTemporaryFile", side_effect=OSError("injected create"))
                    else:
                        patcher = mock.patch.object(pgb.os, stage, side_effect=OSError("injected " + stage))
                    with patcher, self.assertRaises(pgb.GovernanceError):
                        if operation == "save":
                            pgb.save_json_list(self.root, "problems", NEW_ITEMS)
                        else:
                            pgb.log(self.root, "probe", {"title": "test"})
                    self.assertEqual(self.path.read_bytes(), self.original)
                    self.assertEqual(self.ledger.read_bytes(), self.history)
                    self.assertEqual(list(self.gov.glob(".*.tmp")), [])

    def test_complete_bytes_are_flushed_and_synced_before_replace(self):
        synced = []
        original_sync = os.fsync
        original_replace = os.replace

        def sync(fd):
            temps = list(self.gov.glob(".*.tmp"))
            self.assertEqual(len(temps), 1)
            self.assertEqual(json.loads(temps[0].read_bytes()), NEW_ITEMS)
            original_sync(fd)
            synced.append(True)

        def replace(source, destination):
            self.assertEqual(synced, [True])
            self.assertEqual(Path(source).parent, self.gov)
            self.assertEqual(self.path.read_bytes(), self.original)
            original_replace(source, destination)

        with mock.patch.object(pgb.os, "fsync", side_effect=sync), \
             mock.patch.object(pgb.os, "replace", side_effect=replace):
            pgb.save_json_list(self.root, "problems", NEW_ITEMS)
        self.assertEqual(synced, [True])
        self.assertEqual(pgb.load_json_list(self.root, "problems"), NEW_ITEMS)

    def test_log_preserves_history_bytes_and_separates_an_unterminated_tail(self):
        for tail in (b"", b'{}\r\n', b'{}', b'{"incomplete":'):
            with self.subTest(tail=tail):
                self.ledger.write_bytes(tail)
                pgb.log(self.root, "probe", {"title": ITEM["title"]})
                content = self.ledger.read_bytes()
                self.assertTrue(content.startswith(tail))
                self.assertEqual(json.loads(content.splitlines()[-1])["title"], ITEM["title"])
                if tail:
                    self.assertEqual(content.splitlines()[0], tail.rstrip(b"\r\n"))

    def test_done_keeps_full_snapshot_and_actual_title(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(pgb.done_item(self.root, ITEM["id"].lower()), 0)
        self.assertEqual(pgb.load_json_list(self.root, "problems"), [])
        records = self.records()
        self.assertEqual([r["action"] for r in records],
                         ["new_problem", "completion_intent", "done_and_deleted"])
        self.assertEqual(records[1]["item"], ITEM)
        for record in records[1:]:
            self.assertEqual(record["id"], ITEM["id"])
            self.assertEqual(record["title"], ITEM["title"])
            self.assertEqual(record["from"], "problems")
        self.assertTrue(self.ledger.read_bytes().startswith(self.history))

    def test_refused_intent_leaves_item_and_history_unchanged(self):
        with mock.patch.object(pgb.os, "replace", side_effect=OSError("refused")):
            with self.assertRaises(pgb.GovernanceError):
                pgb.done_item(self.root, ITEM["id"])
        self.assertEqual(self.path.read_bytes(), self.original)
        self.assertEqual(self.ledger.read_bytes(), self.history)

    def test_refused_delete_never_records_completion(self):
        original_replace = os.replace

        def replace(source, destination):
            if Path(destination) == self.path:
                raise OSError("refused delete")
            original_replace(source, destination)

        with mock.patch.object(pgb.os, "replace", side_effect=replace):
            with self.assertRaises(pgb.GovernanceError):
                pgb.done_item(self.root, ITEM["id"])
        self.assertEqual(self.path.read_bytes(), self.original)
        self.assertEqual(self.records()[-1]["action"], "completion_intent")
        self.assertEqual(self.records()[-1]["item"], ITEM)

    def test_refused_final_event_rolls_back_but_keeps_intent_evidence(self):
        original_log = pgb.log

        def log(root, action, data):
            if action == "done_and_deleted":
                self.assertEqual(pgb.load_json_list(self.root, "problems"), [])
                raise pgb.GovernanceError("refused final event")
            original_log(root, action, data)

        with mock.patch.object(pgb, "log", side_effect=log):
            with self.assertRaises(pgb.GovernanceError):
                pgb.done_item(self.root, ITEM["id"])
        self.assertEqual(pgb.load_json_list(self.root, "problems"), [ITEM])
        self.assertEqual(self.records()[-1]["action"], "completion_intent")
        self.assertEqual(self.records()[-1]["item"], ITEM)

    def test_cli_returns_error_without_success_on_save_failure(self):
        output, error = io.StringIO(), io.StringIO()
        with mock.patch.object(sys, "argv", ["governance", "--root", str(self.root), "new", "problem", "next"]), \
             mock.patch.object(pgb.os, "replace", side_effect=OSError("refused")), \
             contextlib.redirect_stdout(output), contextlib.redirect_stderr(error):
            self.assertEqual(pgb.main(), 2)
        self.assertIn("problems.json", error.getvalue())
        self.assertIn("[ERROR]", error.getvalue())
        self.assertNotIn("Traceback", error.getvalue())
        self.assertNotIn("[ADDED]", output.getvalue())
        self.assertEqual(self.path.read_bytes(), self.original)

    def kill_at(self, operation, checkpoint):
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            listener.listen(1)
            listener.settimeout(10)
            child = subprocess.Popen(
                [sys.executable, "-B", str(Path(__file__).resolve()), "--crash-worker",
                 str(TOOL), str(self.root), operation, checkpoint, str(listener.getsockname()[1])],
                stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            try:
                connection, _ = listener.accept()
                with connection:
                    connection.settimeout(10)
                    self.assertEqual(connection.recv(128).decode(), checkpoint)
                    child.kill()
                    output, error = child.communicate(timeout=10)
                    self.assertNotEqual(child.returncode, 0)
                    self.assertEqual(output, b"")
                    self.assertEqual(error, b"")
            finally:
                if child.poll() is None:
                    child.kill()
                child.communicate(timeout=10)

    def test_killed_save_keeps_exact_old_or_complete_new_json(self):
        for checkpoint in ("partial-write", "before-replace", "after-replace"):
            with self.subTest(checkpoint=checkpoint):
                self.path.write_bytes(self.original)
                self.kill_at("save", checkpoint)
                if checkpoint == "after-replace":
                    self.assertEqual(pgb.load_json_list(self.root, "problems"), NEW_ITEMS)
                else:
                    self.assertEqual(self.path.read_bytes(), self.original)
                self.assertEqual(self.ledger.read_bytes(), self.history)

    def test_killed_log_preserves_history_and_never_exposes_partial_event(self):
        for checkpoint in ("partial-write", "before-replace", "after-replace"):
            with self.subTest(checkpoint=checkpoint):
                self.ledger.write_bytes(self.history)
                self.kill_at("log", checkpoint)
                self.assertTrue(self.ledger.read_bytes().startswith(self.history))
                if checkpoint == "after-replace":
                    self.assertEqual(len(self.records()), 2)
                    self.assertEqual(self.records()[-1]["title"], ITEM["title"])
                else:
                    self.assertEqual(self.ledger.read_bytes(), self.history)
                self.assertEqual(self.path.read_bytes(), self.original)

    def test_killed_completion_retains_full_evidence_on_both_sides_of_delete(self):
        for checkpoint in ("after-intent", "after-delete"):
            with self.subTest(checkpoint=checkpoint):
                self.path.write_bytes(self.original)
                self.ledger.write_bytes(self.history)
                self.kill_at("done", checkpoint)
                expected = [ITEM] if checkpoint == "after-intent" else []
                self.assertEqual(pgb.load_json_list(self.root, "problems"), expected)
                self.assertEqual([r["action"] for r in self.records()],
                                 ["new_problem", "completion_intent"])
                self.assertEqual(self.records()[-1]["item"], ITEM)
                self.assertTrue(self.ledger.read_bytes().startswith(self.history))


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--crash-worker":
        crash_worker(*sys.argv[2:])
    else:
        unittest.main()
