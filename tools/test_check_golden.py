#!/usr/bin/env python3
"""Regression tests for the independent golden-output checker."""

import io
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_golden as checker


def completed(command, returncode=0, stdout="", stderr=""):
    return subprocess.CompletedProcess(command, returncode, stdout, stderr)


class FakeTemporaryDirectory:
    def __init__(self, path):
        self.path = path

    def __enter__(self):
        return str(self.path)

    def __exit__(self, exc_type, exc, traceback):
        return False


class GoldenCheckerTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="verilite-golden-test-")
        self.tmp = Path(self.temporary.name)
        self.addCleanup(self.temporary.cleanup)
        patcher = patch.object(
            checker.tempfile, "TemporaryDirectory", lambda **_: FakeTemporaryDirectory(self.tmp)
        )
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_normalized_output_ignores_comments_and_whitespace(self):
        self.assertEqual(
            checker.normalized("\n  3   q=0101   # posedge\n10 result=0011\n"),
            ["3 q=0101", "10 result=0011"],
        )

    def test_all_committed_cases_reference_existing_inputs(self):
        for path in checker.input_paths():
            self.assertTrue(path.is_file(), f"missing golden input: {path}")

    def test_missing_input_fails_before_tool_discovery(self):
        original = list(checker.CASES)
        try:
            checker.CASES = [("absent", "absent.v", "absent.golden.txt", [])]
            with redirect_stderr(io.StringIO()) as stderr:
                self.assertEqual(checker.main(), 1)
        finally:
            checker.CASES = original
        self.assertIn("missing golden fixture files", stderr.getvalue())

    def test_missing_icarus_tools_return_two(self):
        with patch.object(checker.shutil, "which", return_value=None):
            with redirect_stderr(io.StringIO()) as stderr:
                self.assertEqual(checker.main(), 2)
        self.assertIn("missing iverilog, vvp", stderr.getvalue())

    def test_all_committed_cases_pass_with_fake_icarus(self):
        def fake_run(command, **kwargs):
            if "-o" in command:
                return completed(command)
            golden = checker.WAVEFORM / f"{Path(command[1]).stem}.golden.txt"
            return completed(command, stdout=golden.read_text(encoding="utf-8"))

        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", side_effect=fake_run):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        output = stdout.getvalue()
        self.assertEqual(sum(line.startswith("PASS:") for line in output.splitlines()), len(checker.CASES) + 1)

    def make_case(self, stdout, golden="1 a=1\n"):
        case_name = "synthetic"
        (self.tmp / "synthetic.v").write_text("// fake testbench\n", encoding="utf-8")
        (self.tmp / "synthetic.golden.txt").write_text(golden, encoding="utf-8")
        return [
            (
                case_name,
                "synthetic.v",
                "synthetic.golden.txt",
                [],
            )
        ], stdout

    def run_case(self, cases, run, tools_available=True):
        original_cases = checker.CASES
        original_waveform = checker.WAVEFORM
        which = (
            patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}")
            if tools_available
            else patch.object(checker.shutil, "which", return_value=None)
        )
        try:
            checker.CASES = cases
            checker.WAVEFORM = self.tmp
            with which:
                with patch.object(checker.subprocess, "run", side_effect=run):
                    with redirect_stdout(io.StringIO()) as stdout:
                        with redirect_stderr(io.StringIO()) as stderr:
                            return checker.main(), stdout.getvalue(), stderr.getvalue()
        finally:
            checker.CASES = original_cases
            checker.WAVEFORM = original_waveform

    def test_compile_and_run_failures_are_reported(self):
        cases, _ = self.make_case("")
        code, _, compile_output = self.run_case(cases, lambda command, **kwargs: completed(command, 1))
        self.assertEqual(code, 1)
        self.assertIn("iverilog exited 1", compile_output)

        def compile_then_fail(command, **kwargs):
            return completed(command, 1 if "-o" not in command else 0)

        code, _, run_output = self.run_case(cases, compile_then_fail)
        self.assertEqual(code, 1)
        self.assertIn("vvp exited 1", run_output)

    def test_compile_and_run_timeouts_are_reported(self):
        cases, _ = self.make_case("1 a=1\n")
        seen = {}

        def compile_timeout(command, **kwargs):
            seen.update(kwargs)
            raise subprocess.TimeoutExpired(command, checker.TIMEOUT_SECONDS)

        code, stdout, stderr = self.run_case(cases, compile_timeout)
        self.assertEqual(code, 1)
        self.assertIn("iverilog timed out", stderr)
        self.assertEqual(seen["timeout"], checker.TIMEOUT_SECONDS)

        def run_timeout(command, **kwargs):
            if "-o" in command:
                return completed(command)
            raise subprocess.TimeoutExpired(command, checker.TIMEOUT_SECONDS)

        code, stdout, stderr = self.run_case(cases, run_timeout)
        self.assertEqual(code, 1)
        self.assertIn("vvp timed out", stderr)

    def test_launch_oserror_is_reported_as_a_named_failure(self):
        cases, _ = self.make_case("1 a=1\n")

        def denied(command, **kwargs):
            raise PermissionError("simulated launch denial")

        code, stdout, stderr = self.run_case(cases, denied)
        self.assertEqual(code, 1)
        self.assertIn("FAIL: synthetic: iverilog exited 127", stderr)
        self.assertIn("simulated launch denial", stderr)
        self.assertNotIn("PASS: synthetic", stdout)

    def test_temporary_directory_creation_failure_is_named(self):
        cases, _ = self.make_case("1 a=1\n")

        def unexpected_run(command, **kwargs):
            self.fail("Icarus must not run when temporary directory creation fails")

        with patch.object(
            checker.tempfile,
            "TemporaryDirectory",
            side_effect=PermissionError("simulated temp denial"),
        ):
            code, stdout, stderr = self.run_case(cases, unexpected_run)

        self.assertEqual(code, 1)
        self.assertIn("FAIL: cannot create golden temporary directory", stderr)
        self.assertIn("simulated temp denial", stderr)
        self.assertNotIn("Traceback", stderr)
        self.assertEqual(stdout, "")

    def test_subprocess_output_uses_replacement_decoding(self):
        calls = []

        def fake_run(command, **kwargs):
            calls.append(kwargs)
            return completed(command, stdout="1 a=1\n")

        with patch.object(checker.subprocess, "run", side_effect=fake_run):
            result = checker.run(["iverilog", "-o", "synthetic", "synthetic.v"])

        self.assertEqual(result.returncode, 0)
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0]["errors"], "replace")

    def test_replacement_output_is_written_lossily(self):
        cases, _ = self.make_case("1 a=1\n")
        stderr_path = self.tmp / "replacement-stderr.txt"

        def compile_failed(command, **kwargs):
            return completed(command, 1, "\ufffd", "")

        with open(stderr_path, "w", encoding="ascii", errors="strict") as stderr:
            with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
                with patch.object(checker.subprocess, "run", side_effect=compile_failed):
                    with patch.object(checker.sys, "stderr", stderr):
                        with redirect_stdout(io.StringIO()):
                            code = checker.main()

        self.assertEqual(code, 1)
        self.assertIn("?", stderr_path.read_text(encoding="ascii"))

    def test_empty_golden_is_rejected(self):
        cases, _ = self.make_case("1 a=1\n", golden="# no samples\n")

        def fake(command, **kwargs):
            return completed(command, stdout="1 a=1\n" if "-o" not in command else "")

        code, stdout, stderr = self.run_case(cases, fake)
        self.assertEqual(code, 1)
        self.assertIn("empty golden table", stderr)

    def test_utf8_bom_golden_is_accepted(self):
        cases, _ = self.make_case("1 a=1\n")
        (self.tmp / "synthetic.golden.txt").write_bytes(b"\xef\xbb\xbf1 a=1\n")

        def fake(command, **kwargs):
            return completed(command, stdout="1 a=1\n" if "-o" not in command else "")

        code, stdout, stderr = self.run_case(cases, fake)
        self.assertEqual(code, 0)
        self.assertIn("PASS: synthetic (1 samples)", stdout)
        self.assertEqual(stderr, "")

    def test_invalid_utf8_golden_is_reported_without_a_traceback(self):
        cases, _ = self.make_case("1 a=1\n")
        (self.tmp / "synthetic.golden.txt").write_bytes(b"\xff\xfe")

        def fake(command, **kwargs):
            return completed(command, stdout="1 a=1\n" if "-o" not in command else "")

        code, stdout, stderr = self.run_case(cases, fake)
        self.assertEqual(code, 1)
        self.assertIn("FAIL: synthetic: cannot read golden table synthetic.golden.txt", stderr)
        self.assertIn("invalid start byte", stderr)
        self.assertNotIn("PASS: synthetic", stdout)

    def test_golden_diff_is_reported(self):
        cases, _ = self.make_case("1 a=1\n")

        def fake(command, **kwargs):
            if "-o" in command:
                return completed(command)
            return completed(command, stdout="1 a=0\n")

        code, stdout, stderr = self.run_case(cases, fake)
        self.assertEqual(code, 1)
        self.assertIn("differs from synthetic.golden.txt", stderr)


if __name__ == "__main__":
    unittest.main()
