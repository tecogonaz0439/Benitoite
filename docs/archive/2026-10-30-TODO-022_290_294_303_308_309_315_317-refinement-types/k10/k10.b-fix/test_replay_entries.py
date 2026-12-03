#!/usr/bin/env python3
"""再生計画の除外と、保存した試行を集める条件の対照。"""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

import replay_entries as replay


class ReplayEntries(unittest.TestCase):
    def cli(self, *args):
        return subprocess.run([sys.executable, "-B", replay.__file__, *args],
                              capture_output=True, text=True, check=False)

    def test_apply_pending_exit(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            ledger = root / "ledger.jsonl"
            acceptance = root / "acceptance.json"
            row = dict(group="test", key="a", status="checked", exceptions=[],
                       bodies=[dict(owner=1, name="main", span=[0, 0, 1],
                                    relations=[dict(status="awaitingLeanEntry")])],
                       sha256="source", exchangeSha256=["corpus", "builtins", "stdlib"])
            replay.write(acceptance, [])
            ledger.write_text(json.dumps(row) + "\n", encoding="utf-8")
            output = root / "applied.jsonl"
            result = self.cli("apply", "--ledger", ledger, "--acceptance", acceptance,
                              "--output", output)
            self.assertEqual(result.returncode, replay.PENDING_EXIT, result.stderr)
            self.assertEqual(result.stdout.strip(), "accepted relations: 0, waiting relations: 1")
            self.assertEqual(replay.read(output), row)
            broken = self.cli("apply", "--ledger", ledger, "--acceptance", root / "missing",
                              "--output", root / "broken")
            self.assertEqual(broken.returncode, 1, broken.stderr)

    def test_prepare_excludes_only_the_registered_rust_rejection(self):
        group = "entry-acceptance"
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            ledger = root / "ledger.jsonl"
            requests = root / "requests.jsonl"
            negative = "length-paren-head"
            counterparts = ("length-paren-head-counterpart", "contravariant-paren-head-counterpart")
            inputs = (negative, *counterparts)
            ledger.write_text("".join(
                json.dumps(dict(group=group, key=key, status="checked", exceptions=[],
                                bodies=[dict(owner=1, name="main", span=[0, 0, 1],
                                             relations=[dict(status="awaitingLeanEntry")])],
                                sha256="source", exchangeSha256=["corpus", "builtins", "stdlib"]))
                + "\n" for key in inputs), encoding="utf-8")
            requests.write_text("".join(
                json.dumps(dict(group=group, key=key, form="file", requireMain=True,
                                path=str(replay.REPO / replay.ENTRY_CASES / f"{key}.bnt")))
                + "\n" for key in inputs), encoding="utf-8")
            for input_name in inputs:
                with self.subTest(input=input_name):
                    output = root / input_name
                    result = self.cli("prepare", "--ledger", ledger, "--requests", requests,
                                      "--source-repo", replay.REPO, "--output", output,
                                      "--exclude-expected-rejection", group, input_name)
                    if input_name == negative:
                        self.assertEqual(result.returncode, 0, result.stderr)
                        excluded, = replay.read(output / "excluded.json")
                        self.assertEqual(excluded["key"], negative)
                        self.assertEqual([job["key"] for job in replay.read(output / "plan.json")],
                                         list(counterparts))
                    else:
                        self.assertEqual(result.returncode, 1, result.stderr)
                        self.assertIn("duplicate or unregistered expected-rejection exclusion",
                                      result.stderr)
                        self.assertFalse(output.exists())

    def test_collect_mixed_stamps_are_an_error_not_pending(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            plan = root / "plan.json"
            replay.write(plan, [dict(id="0000", group="test", key="a")])
            output = root / "out"
            old = output / "0000" / "attempt-0000"
            latest = output / "0000" / "attempt-0001"
            stamp = dict(plan=replay.digest(plan), tools={"solver": "original"},
                         batch="batch", reader="reader")
            for attempt in (old, latest):
                attempt.mkdir(parents=True)
                replay.write(attempt / "status.json", dict(stamp=stamp, ok=False, reason="test"))
            result = self.cli("collect", plan, output)
            self.assertEqual(result.returncode, replay.PENDING_EXIT, result.stderr)
            self.assertEqual(result.stdout.strip(), "0/1 inputs, 0 accepted bodies")
            self.assertEqual(replay.read(output / "pending.json"), [dict(id="0000", reason="test")])
            replay.write(old / "status.json", dict(
                stamp=dict(stamp, tools={"solver": "different"}), ok=False, reason="test"))
            result = self.cli("collect", plan, output)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("saved run used different tools", result.stderr)
            self.assertEqual(result.stdout, "")


if __name__ == "__main__":
    unittest.main()
