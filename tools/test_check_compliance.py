#!/usr/bin/env python3
"""Regression tests for archived compliance evidence validation."""

import hashlib
import io
import json
import shutil
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_compliance as checker


def sha(data):
    return hashlib.sha256(data).hexdigest()


class ComplianceFixture:
    def __init__(self, root):
        self.root = root
        self.evidence = root / checker.EVIDENCE
        self.evidence.mkdir(parents=True)
        self.inputs = {
            "Cargo.toml": b"[workspace]\nmembers = []\n",
            "Cargo.lock": b"version = 4\n",
            "deny.toml": b"[licenses]\nallow = [\"MIT\"]\n",
        }
        self.outputs = {
            "cargo-deny-0.22.2-check.txt": b"advisories ok, bans ok, licenses ok, sources ok\n",
            "third-party-licenses.tsv": b"crate\tMIT\tApache-2.0\nfoo@1.0.0\tX\t\n",
        }
        for name, data in self.inputs.items():
            (root / name).write_bytes(data)
        for name, data in self.outputs.items():
            (self.evidence / name).write_bytes(data)
        self.manifest = {
            "schema_version": 1,
            "project": "Verilite",
            "source_commit": "a" * 40,
            "input_hash_normalization": checker.INPUT_NORMALIZATION,
            "tool": {"name": "cargo-deny", "version": "0.22.2"},
            "inputs_sha256": {name: sha(data) for name, data in self.inputs.items()},
            "outputs_sha256": {name: sha(data) for name, data in self.outputs.items()},
            "result": {
                "advisories": "ok",
                "bans": "ok",
                "licenses": "ok",
                "sources": "ok",
                "unmatched_license_allowances": 0,
                "third_party_package_count": 1,
                "license_expression_column_count": 2,
            },
        }
        self.write_manifest()
        self.write_sums()

    def write_manifest(self):
        (self.evidence / checker.MANIFEST).write_text(json.dumps(self.manifest), encoding="utf-8")

    def write_sums(self, names=None):
        if names is None:
            names = list(self.outputs) + [checker.MANIFEST]
        lines = [f"{sha((self.evidence / name).read_bytes())} *{checker.EVIDENCE_POSIX}/{name}" for name in names]
        (self.evidence / checker.SUMS).write_bytes(("\n".join(lines) + "\n").encode("ascii"))


class ComplianceCheckerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="verilite-compliance-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.fixture = ComplianceFixture(self.root)
        patcher = patch.object(checker, "git_blob", lambda root, commit, name: (root / name).read_bytes())
        patcher.start()
        self.addCleanup(patcher.stop)

    def assert_failure(self, text):
        with self.assertRaises(checker.ComplianceError) as context:
            checker.validate(self.root)
        self.assertIn(text, str(context.exception))

    def test_valid_fixture_passes(self):
        checker.validate(self.root)

    def test_stale_current_input_fails(self):
        path = self.root / "Cargo.toml"
        path.write_bytes(path.read_bytes() + b"# changed\n")
        self.assert_failure("input hash mismatch for Cargo.toml")

    def test_source_commit_mismatch_fails(self):
        def changed_commit(_root, _commit, name):
            return b"different\n" if name == "Cargo.lock" else (self.root / name).read_bytes()

        with patch.object(checker, "git_blob", changed_commit):
            self.assert_failure("source commit hash mismatch for Cargo.lock")

    def test_tampered_output_fails(self):
        (self.fixture.evidence / "third-party-licenses.tsv").write_bytes(b"tampered\n")
        self.assert_failure("output hash mismatch for evidence/compliance/third-party-licenses.tsv")

    def test_missing_checksum_entry_fails(self):
        self.fixture.write_sums(list(self.fixture.outputs))
        self.assert_failure("coverage differs from manifest outputs")

    def test_crlf_current_input_uses_declared_normalization(self):
        path = self.root / "Cargo.toml"
        path.write_bytes(path.read_bytes().replace(b"\n", b"\r\n"))
        checker.validate(self.root)

    def test_inventory_count_mismatch_fails(self):
        path = self.fixture.evidence / "third-party-licenses.tsv"
        path.write_bytes(path.read_bytes() + b"bar@2.0.0\t\tX\n")
        self.fixture.manifest["outputs_sha256"][path.name] = sha(path.read_bytes())
        self.fixture.write_manifest()
        self.fixture.write_sums()
        self.assert_failure("package count differs from manifest")

    def test_unsafe_checksum_path_fails(self):
        path = self.fixture.evidence / checker.SUMS
        path.write_bytes(f"{sha(b'x')} *../manifest.json\n".encode("ascii"))
        self.assert_failure("unsafe evidence path")

    def test_non_utf8_report_exits_without_traceback(self):
        path = self.fixture.evidence / "cargo-deny-0.22.2-check.txt"
        path.write_bytes(b"\xff")
        self.fixture.manifest["outputs_sha256"][path.name] = sha(path.read_bytes())
        self.fixture.write_manifest()
        self.fixture.write_sums()
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("is not valid UTF-8 at byte 0", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())

    def test_malformed_manifest_exits_without_traceback(self):
        (self.fixture.evidence / checker.MANIFEST).write_bytes(b"{not-json")
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL:", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())


class RealComplianceEvidenceTests(unittest.TestCase):
    @unittest.skipUnless(shutil.which("git"), "git is required to verify source provenance")
    def test_committed_evidence_passes(self):
        checker.validate(checker.ROOT)


if __name__ == "__main__":
    unittest.main()
