#!/usr/bin/env python3
"""Regression tests for current-state CI claims against the archived evidence."""

import io
import json
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_doc_evidence as checker


class DocEvidenceFixture:
    def __init__(self, root):
        self.root = root
        self.evidence = root / checker.EVIDENCE
        self.evidence.mkdir(parents=True)
        self.manifest = {
            "schema_version": 1,
            "project": "Verilite",
            "repository": "TangCan/Verilite",
            "run_count": 2,
            "runs": [
                {"run_id": "123", "commit": "a" * 40},
                {"run_id": "456", "commit": "b" * 40},
            ],
        }
        (self.evidence / checker.MANIFEST).write_text(json.dumps(self.manifest), encoding="utf-8")
        (self.evidence / checker.SUMS).write_bytes(b"x\ny\nz\n")
        (root / "docs").mkdir()
        (root / "docs" / "design.md").write_text("历史记录：第十九轮 Run `123` / `aaaaaaa`。\n", encoding="utf-8")
        self.write_readme("最新公共 CI Run `456` / `bbbbbbb` 五作业全绿，3 项 SHA-256 已归档。")

    def write_readme(self, claim):
        (self.root / "README.md").write_text(f"- 自动门禁：{claim}\n", encoding="utf-8")


class DocEvidenceCheckerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="verilite-doc-evidence-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.fixture = DocEvidenceFixture(self.root)

    def assert_failure(self, text):
        with self.assertRaises(checker.DocEvidenceError) as context:
            checker.validate(self.root)
        self.assertIn(text, str(context.exception))

    def test_valid_fixture_passes(self):
        checker.validate(self.root)

    def test_stale_latest_run_fails(self):
        self.fixture.write_readme("最新 Run `123` / `aaaaaaa` 五作业全绿。")
        self.assert_failure("declares latest run 123 but the archive newest is 456")

    def test_stale_commit_fails(self):
        self.fixture.write_readme("最新 Run `456` / `aaaaaaa` 五作业全绿。")
        self.assert_failure("declares commit aaaaaaa but the archive newest is bbbbbbb")

    def test_stale_sha_count_fails(self):
        self.fixture.write_readme("最新 Run `456` / `bbbbbbb` 五作业全绿，58 项 SHA-256 已归档。")
        self.assert_failure("declares 58 SHA-256 entries but the archive list has 3")

    def test_readme_must_declare_the_newest_run(self):
        self.fixture.write_readme("自动门禁全部通过。")
        self.assert_failure("README.md must declare the newest archived CI run")

    def test_historical_round_entries_are_ignored(self):
        (self.root / "docs" / "closeout.md").write_text(
            "第十九轮 CI 归档（2026-12-03）：Run `123` / `aaaaaaa` 五作业全绿，58 项 SHA-256 已归档。\n",
            encoding="utf-8",
        )
        checker.validate(self.root)

    def test_malformed_manifest_exits_without_traceback(self):
        (self.fixture.evidence / checker.MANIFEST).write_bytes(b"{not-json")
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL:", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())


class RealDocEvidenceTests(unittest.TestCase):
    def test_repository_documents_match_the_archive(self):
        checker.validate(checker.ROOT)


if __name__ == "__main__":
    unittest.main()
