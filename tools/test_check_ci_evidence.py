#!/usr/bin/env python3
"""Regression tests for archived CI evidence validation."""

import hashlib
import io
import json
import tempfile
import unittest
import zipfile
from contextlib import redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_ci_evidence as checker


def sha(data):
    return hashlib.sha256(data).hexdigest()


def log_zip(extra=None, omitted=None, contents=None):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for index, job in enumerate(checker.EXPECTED_JOBS):
            if job != omitted:
                text = (
                    contents[job]
                    if contents is not None and job in contents
                    else f"{job} completed successfully\n"
                )
                archive.writestr(f"{index}_{job}.txt", text)
        if extra:
            archive.writestr(extra, "unexpected\n")
    return buffer.getvalue()


class CIEvidenceFixture:
    def __init__(self, root):
        self.root = root
        self.evidence = root / checker.EVIDENCE
        self.directory = "123-aaaaaaa"
        self.run_root = self.evidence / self.directory
        self.run_root.mkdir(parents=True)
        self.summary = {
            "databaseId": 123,
            "headSha": "a" * 40,
            "status": "completed",
            "conclusion": "success",
            "url": "https://github.com/TangCan/Verilite/actions/runs/123",
            "jobs": [
                {"name": job, "status": "completed", "conclusion": "success"}
                for job in checker.EXPECTED_JOBS
            ],
        }
        (self.run_root / "run.json").write_text(json.dumps(self.summary), encoding="utf-8")
        (self.run_root / "summary.json").write_text(json.dumps(self.summary), encoding="utf-8")
        (self.run_root / "logs.zip").write_bytes(log_zip())
        self.workflow = root / ".github" / "workflows" / "ci.yml"
        self.workflow.parent.mkdir(parents=True)
        self.write_workflow(checker.EXPECTED_JOBS)
        self.manifest = {
            "schema_version": 1,
            "project": "Verilite",
            "repository": "TangCan/Verilite",
            "expected_jobs": list(checker.EXPECTED_JOBS),
            "run_count": 1,
            "runs": [{
                "run_id": "123",
                "commit": "a" * 40,
                "directory": self.directory,
                "sha256": self.file_hashes(),
            }],
        }
        self.write_manifest()
        self.write_sums()

    def file_hashes(self):
        return {name: sha((self.run_root / name).read_bytes()) for name in checker.FILES}

    def write_workflow(self, jobs, body=None):
        lines = ["name: CI", "", "on:", "  push:", "    branches: [master]", "", "jobs:"]
        for job in jobs:
            lines.extend([f"  {job}:", "    runs-on: ubuntu-latest", "    steps:"])
            lines.extend(f"      - run: {command}" for command in checker.EXPECTED_COMMANDS.get(job, ()))
            lines.append("")
        self.workflow.write_text("\n".join(lines) if body is None else body, encoding="utf-8")

    def write_manifest(self):
        (self.evidence / checker.MANIFEST).write_text(json.dumps(self.manifest), encoding="utf-8")

    def refresh(self):
        self.manifest["runs"][0]["sha256"] = self.file_hashes()
        self.write_manifest()
        self.write_sums()

    def write_sums(self, names=None):
        if names is None:
            names = [f"{checker.EVIDENCE_POSIX}/{checker.MANIFEST}"]
            names.extend(f"{checker.EVIDENCE_POSIX}/{self.directory}/{name}" for name in checker.FILES)
        lines = [f"{sha((self.root / name).read_bytes())} *{name}" for name in names]
        (self.evidence / checker.SUMS).write_bytes(("\n".join(lines) + "\n").encode("ascii"))


class CIEvidenceCheckerTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="verilite-ci-evidence-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.fixture = CIEvidenceFixture(self.root)
        patcher = patch.object(checker, "MIN_RUN_COUNT", 1)
        patcher.start()
        self.addCleanup(patcher.stop)

    def assert_failure(self, text):
        with self.assertRaises(checker.CIEvidenceError) as context:
            checker.validate(self.root)
        self.assertIn(text, str(context.exception))

    def test_valid_fixture_passes(self):
        checker.validate(self.root)

    def test_workflow_job_set_mismatch_fails(self):
        renamed = tuple("golden-v2" if job == "golden" else job for job in checker.EXPECTED_JOBS)
        self.fixture.write_workflow(renamed)
        self.assert_failure("job set differs from the expected five jobs")

        self.fixture.write_workflow(checker.EXPECTED_JOBS + ("bench",))
        self.assert_failure("job set differs from the expected five jobs")

        self.fixture.write_workflow(checker.EXPECTED_JOBS[:-1])
        self.assert_failure("job set differs from the expected five jobs")

        self.fixture.write_workflow(checker.EXPECTED_JOBS + ("test",))
        self.assert_failure("job set differs from the expected five jobs")

    def test_unreadable_workflow_fails(self):
        self.fixture.workflow.unlink()
        self.assert_failure("cannot read")

        self.fixture.write_workflow(checker.EXPECTED_JOBS, body="name: CI\n\non:\n  push:\n")
        self.assert_failure("declares no job")

        self.fixture.write_workflow(checker.EXPECTED_JOBS, body="jobs:\n  - not-a-key\n")
        self.assert_failure("is not a job key inside the jobs block")

        self.fixture.write_workflow(checker.EXPECTED_JOBS, body="jobs:\n bench:\n    runs-on: ubuntu-latest\n")
        self.assert_failure("unexpected indentation inside the jobs block")

        self.fixture.workflow.write_bytes(b"jobs:\n  \xff:\n")
        self.assert_failure("is not valid UTF-8")

    def test_unrelated_workflows_are_ignored(self):
        for name, job in (("nightly-fuzz.yml", "fuzz"), ("nightly-performance.yml", "performance")):
            (self.fixture.workflow.parent / name).write_text(
                "name: Nightly\n\non:\n  schedule:\n    - cron: '0 3 * * *'\n\n"
                f"jobs:\n  {job}:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n",
                encoding="utf-8",
            )
        checker.validate(self.root)

    def test_workflow_missing_gate_command_fails(self):
        original = self.fixture.workflow.read_text(encoding="utf-8")
        for command in (
            "python tools/check_ci_evidence.py",
            "python tools/check_waveform.py",
            "licenses bans sources advisories",
        ):
            with self.subTest(command=command):
                self.fixture.write_workflow(
                    checker.EXPECTED_JOBS, body=original.replace(command, "echo skipped", 1)
                )
                self.assert_failure(f"does not run {command!r}")

        commented = original.replace(
            "      - run: python tools/check_doc.py",
            "      # - run: python tools/check_doc.py",
            1,
        )
        self.fixture.write_workflow(checker.EXPECTED_JOBS, body=commented)
        self.assert_failure("job doc-check does not run 'python tools/check_doc.py'")

    def test_workflow_command_in_wrong_job_fails(self):
        original = self.fixture.workflow.read_text(encoding="utf-8")
        moved = original.replace("      - run: python tools/check_doc.py\n", "", 1).replace(
            "      - run: cargo test --workspace\n",
            "      - run: cargo test --workspace\n      - run: python tools/check_doc.py\n",
            1,
        )
        self.fixture.write_workflow(checker.EXPECTED_JOBS, body=moved)
        self.assert_failure("job doc-check does not run 'python tools/check_doc.py'")

    def test_nightly_workflow_structure_fails(self):
        nightly = self.fixture.workflow.parent / "nightly-performance.yml"
        valid = (
            "name: Nightly performance\n\non:\n  schedule:\n    - cron: '0 20 * * *'\n\n"
            "jobs:\n  performance:\n    runs-on: windows-latest\n    steps:\n      - run: echo ok\n"
        )
        nightly.write_text(valid, encoding="utf-8")
        checker.validate(self.root)
        for label, body, expected in (
            ("misindented job key", valid.replace("  performance:", "   performance:"),
             "unexpected indentation inside the jobs block"),
            ("missing steps", valid.replace("    steps:\n", ""), "job performance declares no steps"),
            ("missing runs-on", valid.replace("    runs-on: windows-latest\n", ""),
             "job performance declares no runs-on"),
            ("missing jobs block", valid.replace("jobs:\n", "jobz:\n"), "declares no job"),
            ("missing on trigger", valid.replace("on:\n", "trigger:\n"), "declares no on: trigger"),
            ("misindented key after a job",
             valid + "   extra:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n",
             "unexpected indentation inside the jobs block"),
        ):
            with self.subTest(case=label):
                nightly.write_text(body, encoding="utf-8")
                self.assert_failure(expected)
        nightly.unlink()

    def test_ci_workflow_missing_steps_fails(self):
        original = self.fixture.workflow.read_text(encoding="utf-8")
        self.fixture.write_workflow(checker.EXPECTED_JOBS, body=original.replace("    steps:\n", "", 1))
        self.assert_failure("declares no steps")

    def test_failed_log_content_fails(self):
        path = self.fixture.run_root / "logs.zip"
        path.write_bytes(log_zip(contents={
            "golden": "##[error]Process completed with exit code 101.\ntest result: FAILED. 1 passed; 1 failed\n",
        }))
        self.fixture.refresh()
        self.assert_failure("failure marker in log member 2_golden.txt")

    def test_workflow_error_commands_fail(self):
        for marker in (
            "::error::compilation failed\n",
            "  ::error file=src/lib.rs,line=42::compilation failed\n",
        ):
            with self.subTest(marker=marker):
                path = self.fixture.run_root / "logs.zip"
                path.write_bytes(log_zip(contents={"test": marker}))
                self.fixture.refresh()
                self.assert_failure("failure marker in log member 4_test.txt")

    def test_empty_job_log_fails(self):
        path = self.fixture.run_root / "logs.zip"
        path.write_bytes(log_zip(contents={"test": " \n\t"}))
        self.fixture.refresh()
        self.assert_failure("empty job log 4_test.txt")

    def test_warning_log_content_passes(self):
        path = self.fixture.run_root / "logs.zip"
        path.write_bytes(log_zip(contents={
            "test": "##[warning]Non-blocking diagnostic\n::warning file=README.md::Non-blocking workflow warning\n",
        }))
        self.fixture.refresh()
        checker.validate(self.root)

    def test_tampered_log_fails(self):
        path = self.fixture.run_root / "logs.zip"
        path.write_bytes(path.read_bytes() + b"tampered")
        self.assert_failure("SHA-256 mismatch for evidence/ci/123-aaaaaaa/logs.zip")

    def test_missing_checksum_entry_fails(self):
        self.fixture.write_sums([f"{checker.EVIDENCE_POSIX}/{checker.MANIFEST}"])
        self.assert_failure("coverage differs from manifest runs")

        self.fixture.write_sums()
        (self.fixture.run_root / "unlisted.txt").write_text("unverified\n", encoding="utf-8")
        self.assert_failure("contains files outside the manifest coverage")

    def test_unsafe_checksum_path_fails(self):
        path = self.fixture.evidence / checker.SUMS
        path.write_bytes(f"{sha(b'x')} *../manifest.json\n".encode("ascii"))
        self.assert_failure("unsafe evidence path")

    def test_missing_job_fails(self):
        self.fixture.summary["jobs"].pop()
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("do not cover the expected five jobs")

    def test_failed_job_fails(self):
        self.fixture.summary["jobs"][0]["conclusion"] = "failure"
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("is not successful")

    def test_unsuccessful_run_fails(self):
        self.fixture.summary["conclusion"] = "cancelled"
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("run is not successful")

        self.fixture.summary["conclusion"] = "success"
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        raw_path = self.fixture.run_root / "run.json"
        raw = json.loads(raw_path.read_text(encoding="utf-8"))
        raw["conclusion"] = "failure"
        raw_path.write_text(json.dumps(raw), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("run.json is not successful")

    def test_summary_commit_mismatch_fails(self):
        self.fixture.summary["headSha"] = "b" * 40
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("commit differs from manifest")

    def test_raw_metadata_commit_mismatch_fails(self):
        path = self.fixture.run_root / "run.json"
        raw = json.loads(path.read_text(encoding="utf-8"))
        raw["headSha"] = "b" * 40
        path.write_text(json.dumps(raw), encoding="utf-8")
        self.fixture.refresh()
        self.assert_failure("run.json commit differs from manifest")

    def test_unsafe_zip_member_fails(self):
        (self.fixture.run_root / "logs.zip").write_bytes(log_zip(extra="../escape.txt"))
        self.fixture.refresh()
        self.assert_failure("unsafe log member")

    def test_zip_missing_job_fails(self):
        (self.fixture.run_root / "logs.zip").write_bytes(log_zip(omitted="golden"))
        self.fixture.refresh()
        self.assert_failure("job log set differs from manifest")

    def test_non_utf8_summary_exits_without_traceback(self):
        path = self.fixture.run_root / "summary.json"
        path.write_bytes(b"\xff")
        self.fixture.refresh()
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL:", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())

    def test_malformed_inputs_exit_without_traceback(self):
        manifest_path = self.fixture.evidence / checker.MANIFEST
        valid_manifest = manifest_path.read_bytes()
        manifest_path.write_bytes(b"{not-json")
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("FAIL:", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())

        manifest_path.write_bytes(valid_manifest)
        self.fixture.summary["jobs"][0]["name"] = []
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("job name must be a string", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())

        self.fixture.summary["jobs"][0]["name"] = checker.EXPECTED_JOBS[0]
        self.fixture.summary["url"] = 123
        (self.fixture.run_root / "summary.json").write_text(json.dumps(self.fixture.summary), encoding="utf-8")
        self.fixture.refresh()
        with patch.object(checker, "ROOT", self.root):
            with redirect_stdout(io.StringIO()) as stdout:
                code = checker.main()
        self.assertEqual(code, 1)
        self.assertIn("run URL differs from manifest", stdout.getvalue())
        self.assertNotIn("Traceback", stdout.getvalue())


class RealCIEvidenceTests(unittest.TestCase):
    def test_archived_evidence_passes(self):
        checker.validate(checker.ROOT)


if __name__ == "__main__":
    unittest.main()
