#!/usr/bin/env python3
"""Regression tests for the reference-acceptance collector's native preflight."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
COLLECTOR = ROOT / "tools/run_reference_acceptance.ps1"
POWERSHELL = shutil.which("powershell") or shutil.which("pwsh")

RUNNER = r"""param(
    [string]$Collector,
    [string]$Command,
    [int]$ExitCode,
    [switch]$AllowEmpty
)
$ErrorActionPreference = "Stop"
$tokens = $null
$errors = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile(
    $Collector, [ref]$tokens, [ref]$errors
)
if ($errors.Count -gt 0) {
    throw "Collector has PowerShell parse errors: $($errors -join '; ')"
}
$function = $ast.Find({
    param($node)
    $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and
        $node.Name -eq "Invoke-CapturedNative"
}, $true)
if ($null -eq $function) {
    throw "Collector is missing Invoke-CapturedNative"
}
Invoke-Expression $function.Extent.Text
try {
    $value = Invoke-CapturedNative -FilePath $Command -Arguments @("probe", "arg") -AllowEmpty:$AllowEmpty
    [Console]::Out.Write("VALUE=$value")
    exit 0
}
catch {
    [Console]::Out.Write("ERROR=$($_.Exception.Message)")
    exit 1
}
"""


class ReferenceAcceptancePreflightTests(unittest.TestCase):
    def run_helper(self, command_body, allow_empty=False):
        self.assertIsNotNone(POWERSHELL, "PowerShell is required for the collector regression")
        with tempfile.TemporaryDirectory(prefix="verilite-reference-preflight-") as tmp:
            root = Path(tmp)
            command = root / "native.cmd"
            command.write_bytes(command_body.encode("ascii"))
            runner = root / "runner.ps1"
            runner.write_text(RUNNER, encoding="utf-8")
            arguments = [
                POWERSHELL,
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(runner),
                "-Collector",
                str(COLLECTOR),
                "-Command",
                str(command),
            ]
            if allow_empty:
                arguments.append("-AllowEmpty")
            return subprocess.run(
                arguments,
                cwd=ROOT,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=20,
                check=False,
            )

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_collector_uses_checked_native_preflight_commands(self):
        source = COLLECTOR.read_text(encoding="utf-8")
        expected = (
            '$commit = Invoke-CapturedNative "git" @("rev-parse", "HEAD")',
            '$dirtyText = Invoke-CapturedNative "git" @("status", "--porcelain") -AllowEmpty',
            'rustc = Invoke-CapturedNative "rustc" @("--version")',
            'cargo = Invoke-CapturedNative "cargo" @("--version")',
            'Write-Host "FAIL: reference acceptance collection:',
        )
        for statement in expected:
            with self.subTest(statement=statement):
                self.assertIn(statement, source)
        self.assertNotIn("(git rev-parse HEAD).Trim()", source)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_failed_native_command_is_rejected_even_with_blank_stdout(self):
        result = self.run_helper("@echo off\necho.\necho fatal: probe failed 1>&2\nexit /b 128\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("ERROR=", result.stdout)
        self.assertIn("native.cmd probe arg", result.stdout)
        self.assertIn("exited with code 128", result.stdout)
        self.assertIn("fatal: probe failed", result.stdout)
        self.assertNotIn("VALUE=", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_failed_native_command_without_output_still_names_exit_code(self):
        result = self.run_helper("@echo off\nexit /b 9\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("native.cmd probe arg exited with code 9", result.stdout)
        self.assertNotIn("returned no output", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_successful_native_output_is_trimmed(self):
        result = self.run_helper("@echo off\necho alpha\necho beta\nexit /b 0\n")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=alpha\nbeta", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_empty_output_requires_explicit_permission(self):
        result = self.run_helper("@echo off\nexit /b 0\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("native.cmd probe arg returned no output", result.stdout)

        result = self.run_helper("@echo off\nexit /b 0\n", allow_empty=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=", result.stdout)
        self.assertNotIn("ERROR=", result.stdout)


if __name__ == "__main__":
    unittest.main()
