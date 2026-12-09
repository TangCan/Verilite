#!/usr/bin/env python3
"""Regression tests for the archived release checksum lists."""

import io
import shutil
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

import check_release_evidence as checker


DIGEST_A = "d980175e4caa92c06c9a4081974de34d53f7991178cec7f8c3194b92814a6e4a"
DIGEST_B = "4fea3fcb91b0f16de4906912c6d862951c9b927e8edd01898bb8d269540827f0"


class ReleaseEvidenceFixture(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp(prefix="verilite-release-"))
        self.addCleanup(shutil.rmtree, self.root, True)
        self.release = self.root / checker.RELEASE / "v0.1.0"
        self.release.mkdir(parents=True)
        self.signoff = self.root / checker.SIGNOFF
        self.signoff.parent.mkdir(parents=True)
        self.signoff.write_text(
            "| 程序包名称 | `Verilite-0.1.0-windows-x86_64.zip` |\n"
            "| 源码包名称 | `Verilite-0.1.0-src.zip` |\n",
            encoding="utf-8",
        )
        self.write_list([f"{DIGEST_A}  Verilite-0.1.0-windows-x86_64.zip\n",
                         f"{DIGEST_B}  Verilite-0.1.0-src.zip\n"])

    def write_list(self, lines):
        (self.release / checker.SUMS).write_bytes("".join(lines).encode("ascii"))

    def assert_failure(self, fragment):
        with self.assertRaises(checker.ReleaseEvidenceError) as caught:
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


class ReleaseListTests(ReleaseEvidenceFixture):
    def test_matching_list_passes(self):
        self.assertEqual(checker.validate(self.root), (1, 2))

    def test_invalid_record_fails(self):
        self.write_list([f"{DIGEST_A} Verilite-0.1.0-windows-x86_64.zip\n"])
        self.assert_failure("has an invalid sha256sum record")

    def test_unsafe_path_fails(self):
        self.write_list([f"{DIGEST_A}  ../escape.zip\n"])
        self.assert_failure("unsafe package path: ../escape.zip")

    def test_nested_package_path_fails(self):
        self.write_list([f"{DIGEST_A}  packages/Verilite-0.1.0-src.zip\n"])
        self.assert_failure("is not a top-level package archive")

    def test_non_archive_name_fails(self):
        self.write_list([f"{DIGEST_A}  Verilite-0.1.0-notes.txt\n"])
        self.assert_failure("is not a top-level package archive")

    def test_undeclared_package_fails(self):
        self.write_list([f"{DIGEST_A}  Verilite-0.1.0-windows-arm64.zip\n"])
        self.assert_failure("which docs/closeout/08-archive-and-signoff.md does not declare")

    def test_extra_file_in_the_release_directory_fails(self):
        (self.release / "Verilite-0.1.0-src.zip").write_bytes(b"package")
        self.assert_failure("holds files other than SHA256SUMS.txt: "
                            "evidence/release/v0.1.0/Verilite-0.1.0-src.zip")

    def test_crlf_list_fails(self):
        self.write_list([f"{DIGEST_A}  Verilite-0.1.0-windows-x86_64.zip\r\n"])
        self.assert_failure("must use LF line endings")

    def test_duplicate_entry_fails(self):
        line = f"{DIGEST_A}  Verilite-0.1.0-windows-x86_64.zip\n"
        self.write_list([line, line])
        self.assert_failure("repeats Verilite-0.1.0-windows-x86_64.zip")

    def test_empty_list_fails(self):
        self.write_list([])
        self.assert_failure("evidence/release/v0.1.0/SHA256SUMS.txt is empty")

    def test_missing_signoff_page_fails(self):
        self.signoff.unlink()
        self.assert_failure("docs/closeout/08-archive-and-signoff.md is missing")


class EntryPointTests(ReleaseEvidenceFixture):
    def test_entry_point_reports_failure_then_success(self):
        self.write_list([f"{DIGEST_A}  ../escape.zip\n"])
        code, output = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL: evidence/release/v0.1.0/SHA256SUMS.txt:1", output)
        self.write_list([f"{DIGEST_A}  Verilite-0.1.0-windows-x86_64.zip\n",
                         f"{DIGEST_B}  Verilite-0.1.0-src.zip\n"])
        code, output = self.run_main()
        self.assertEqual(code, 0)
        self.assertIn("PASS: 1 release checksum lists, 2 declared packages", output)


class RealRepositoryTests(unittest.TestCase):
    def test_repository_release_lists_match_their_signoff(self):
        lists, declared = checker.validate(checker.ROOT)
        self.assertGreater(lists, 0)
        self.assertGreaterEqual(declared, 2)


if __name__ == "__main__":
    unittest.main()
