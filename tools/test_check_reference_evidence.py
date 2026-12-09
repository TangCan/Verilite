#!/usr/bin/env python3
"""Regression tests for archived reference-machine evidence validation."""

import hashlib
import io
import shutil
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import check_reference_evidence as checker


def sha(data):
    return hashlib.sha256(data).hexdigest()


class ReferenceEvidenceFixture(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="verilite-reference-"))
        self.addCleanup(shutil.rmtree, self.root, True)
        self.acceptance = self.root / checker.REFERENCE / "cc273b7" / "acceptance"
        self.startup = self.root / checker.REFERENCE / "cc273b7" / "b4-windows"
        for directory in (self.acceptance, self.startup):
            directory.mkdir(parents=True)
        self.write(self.acceptance / "summary.json", b'{"b1_proxy_mean_ms": 1.4}\n')
        self.write(self.acceptance / "b1-proxy.log", b"b1 log\n")
        self.write(self.startup / "b4-windows-startup.json", b"{}\n")
        self.write_list(self.acceptance, ["summary.json", "b1-proxy.log"])
        self.write_list(self.startup, ["b4-windows-startup.json"])

    def write(self, path, data):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def write_list(self, directory, names, raw=None):
        lines = raw if raw is not None else [
            f"{sha((directory / name).read_bytes())}  {name}\n" for name in names
        ]
        (directory / checker.SUMS).write_bytes("".join(lines).encode("ascii"))

    def assert_failure(self, fragment):
        with self.assertRaises(checker.ReferenceEvidenceError) as caught:
            checker.validate(self.root)
        self.assertIn(fragment, str(caught.exception))

    def run_main(self):
        buffer = io.StringIO()
        original = checker.ROOT
        checker.ROOT = self.root
        try:
            with redirect_stdout(buffer):
                code = checker.main()
        finally:
            checker.ROOT = original
        return code, buffer.getvalue()


class ArchiveIntegrityTests(ReferenceEvidenceFixture):
    def test_matching_archives_pass(self):
        self.assertEqual(checker.validate(self.root), (2, 3))

    def test_corrupted_archived_file_fails(self):
        self.write(self.acceptance / "summary.json", b'{"b1_proxy_mean_ms": 9.4}\n')
        self.assert_failure("SHA-256 mismatch for evidence/reference/cc273b7/acceptance/summary.json")

    def test_missing_listed_file_fails(self):
        (self.acceptance / "b1-proxy.log").unlink()
        self.assert_failure("lists b1-proxy.log which is missing")

    def test_extra_file_outside_the_lists_fails(self):
        self.write(self.acceptance / "b1-rerun-1.json", b"{}\n")
        self.assert_failure("holds files outside every SHA256SUMS.txt: "
                            "evidence/reference/cc273b7/acceptance/b1-rerun-1.json")

    def test_directory_without_a_list_fails(self):
        self.write(self.root / checker.REFERENCE / "466c399" / "b4-windows" / "startup.json", b"{}\n")
        self.assert_failure("evidence/reference/466c399/b4-windows/startup.json")

    def test_overlapping_lists_fail(self):
        self.write_list(self.acceptance.parent, ["acceptance/summary.json"])
        self.assert_failure("is covered by both")

    def test_unsafe_path_fails(self):
        self.write_list(self.acceptance, [], raw=[f"{'0' * 64}  ../escape.json\n"])
        self.assert_failure("unsafe evidence path: ../escape.json")

    def test_duplicate_entry_fails(self):
        entry = f"{sha((self.acceptance / 'summary.json').read_bytes())}  summary.json\n"
        self.write_list(self.acceptance, [], raw=[entry, entry])
        self.assert_failure("repeats summary.json")

    def test_crlf_list_fails(self):
        entry = f"{sha((self.startup / 'b4-windows-startup.json').read_bytes())}  b4-windows-startup.json"
        self.write_list(self.startup, [], raw=[entry + "\r\n"])
        self.assert_failure("must use LF line endings")

    def test_empty_list_fails(self):
        self.write_list(self.startup, [], raw=[])
        self.assert_failure("evidence/reference/cc273b7/b4-windows/SHA256SUMS.txt is empty")


class EntryPointTests(ReferenceEvidenceFixture):
    def test_entry_point_reports_failure_then_success(self):
        original = (self.acceptance / "summary.json").read_bytes()
        self.write(self.acceptance / "summary.json", b'{"b1_proxy_mean_ms": 9.4}\n')
        code, output = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL: SHA-256 mismatch", output)
        self.write(self.acceptance / "summary.json", original)
        code, output = self.run_main()
        self.assertEqual(code, 0)
        self.assertIn("PASS: 2 reference archives, 3 files", output)


class RealRepositoryTests(unittest.TestCase):
    def test_repository_archives_match_their_lists(self):
        lists, files = checker.validate(checker.ROOT)
        self.assertEqual(lists, len(list((checker.ROOT / checker.REFERENCE).rglob(checker.SUMS))))
        self.assertGreater(files, 0)


if __name__ == "__main__":
    unittest.main()
