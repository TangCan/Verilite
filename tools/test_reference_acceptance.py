#!/usr/bin/env python3
"""Regression tests for the reference-acceptance collector's native preflight."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
COLLECTOR = ROOT / "tools/run_reference_acceptance.ps1"
POWERSHELL = shutil.which("powershell") or shutil.which("pwsh")
WINDOWS_NATIVE = os.name == "nt"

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

COMMAND_RUNNER = r"""param(
    [string]$Collector,
    [string]$OutputDir,
    [switch]$SkipBuild,
    [switch]$SkipB4Proxy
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
        $node.Name -eq "Get-ExecutedCommands"
}, $true)
if ($null -eq $function) {
    throw "Collector is missing Get-ExecutedCommands"
}
Invoke-Expression $function.Extent.Text
$commands = @(Get-ExecutedCommands -OutputDir $OutputDir -SkipBuild:$SkipBuild -SkipB4Proxy:$SkipB4Proxy)
[Console]::Out.Write(($commands -join "`n"))
"""

B4_RUNNER = r"""param(
    [string]$Collector,
    [string]$OutputDir,
    [switch]$SkipB4Proxy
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
        $node.Name -eq "Get-B4Proxy"
}, $true)
if ($null -eq $function) {
    throw "Collector is missing Get-B4Proxy"
}
Invoke-Expression $function.Extent.Text
try {
    $value = Get-B4Proxy -OutputDir $OutputDir -SkipB4Proxy:$SkipB4Proxy
    [Console]::Out.Write("VALUE=$($value.main_to_first_ui_ms)")
    exit 0
}
catch {
    [Console]::Out.Write("ERROR=$($_.Exception.Message)")
    exit 1
}
"""

REFERENCE_STATUS_RUNNER = r"""param(
    [string]$Collector,
    [string]$MatchesNfr03,
    [switch]$PoApprovedReferenceDeviation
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
        $node.Name -eq "Resolve-ReferenceMachineStatus"
}, $true)
if ($null -eq $function) {
    throw "Collector is missing Resolve-ReferenceMachineStatus"
}
Invoke-Expression $function.Extent.Text
$value = Resolve-ReferenceMachineStatus -MatchesNfr03 ([bool]::Parse($MatchesNfr03)) -PoApprovedReferenceDeviation:$PoApprovedReferenceDeviation
[Console]::Out.Write(($value | ConvertTo-Json -Compress))
"""


SUMMARY_RUNNER = r"""param(
    [string]$Collector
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
$assignment = $ast.Find({
    param($node)
    $node -is [System.Management.Automation.Language.AssignmentStatementAst] -and
        $node.Left.VariablePath.UserPath -eq "summary"
}, $true)
if ($null -eq $assignment) {
    throw "Collector is missing the `$summary assignment"
}
$commit = "0123456789abcdef"
$dirty = $false
$referenceEnvironment = [pscustomobject]@{ is_reference_machine = $true }
$b1 = [pscustomobject]@{
    overall = [pscustomobject]@{ mean_ms = 1.5; peak_ms = 2.5 }
    proxy_within_budget = $true
}
$b3 = [pscustomobject]@{ time_to_first_frame_ms = 3.5; proxy_within_budget = $true }
$b5 = [pscustomobject]@{ rss_after_run_bytes = 1048576; within_rss_budget = $true }
$b4 = [pscustomobject]@{ main_to_first_ui_ms = 4.5; proxy_within_budget = $true }
$b2MedianMs = 5.5
$b3CoreMedianMs = 6.5
Invoke-Expression $assignment.Extent.Text
[Console]::Out.Write(($summary | ConvertTo-Json -Compress -Depth 5))
"""


class ReferenceAcceptanceCollectorTests(unittest.TestCase):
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

    def run_command_list(self, skip_build=False, skip_b4_proxy=False):
        self.assertIsNotNone(POWERSHELL, "PowerShell is required for the collector regression")
        with tempfile.TemporaryDirectory(prefix="verilite-reference-commands-") as tmp:
            runner = Path(tmp) / "runner.ps1"
            runner.write_text(COMMAND_RUNNER, encoding="utf-8")
            arguments = [
                POWERSHELL,
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(runner),
                "-Collector",
                str(COLLECTOR),
                "-OutputDir",
                str(Path(tmp) / "evidence"),
            ]
            if skip_build:
                arguments.append("-SkipBuild")
            if skip_b4_proxy:
                arguments.append("-SkipB4Proxy")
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

    def run_b4_proxy(self, create_output=False, skip_b4_proxy=False, payload=None):
        self.assertIsNotNone(POWERSHELL, "PowerShell is required for the collector regression")
        with tempfile.TemporaryDirectory(prefix="verilite-reference-b4-") as tmp:
            output = Path(tmp) / "evidence"
            output.mkdir()
            if create_output:
                measurement = payload if payload is not None else {
                    "main_to_first_ui_ms": 12.5,
                    "proxy_within_budget": True,
                }
                (output / "b4-proxy.json").write_text(
                    json.dumps(measurement), encoding="utf-8"
                )
            runner = Path(tmp) / "runner.ps1"
            runner.write_text(B4_RUNNER, encoding="utf-8")
            arguments = [
                POWERSHELL,
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(runner),
                "-Collector",
                str(COLLECTOR),
                "-OutputDir",
                str(output),
            ]
            if skip_b4_proxy:
                arguments.append("-SkipB4Proxy")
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

    def run_reference_status(self, matches_nfr03, po_approved=False):
        self.assertIsNotNone(POWERSHELL, "PowerShell is required for the collector regression")
        with tempfile.TemporaryDirectory(prefix="verilite-reference-status-") as tmp:
            runner = Path(tmp) / "runner.ps1"
            runner.write_text(REFERENCE_STATUS_RUNNER, encoding="utf-8")
            arguments = [
                POWERSHELL,
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(runner),
                "-Collector",
                str(COLLECTOR),
                "-MatchesNfr03",
                "True" if matches_nfr03 else "False",
            ]
            if po_approved:
                arguments.append("-PoApprovedReferenceDeviation")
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

    def run_summary(self):
        self.assertIsNotNone(POWERSHELL, "PowerShell is required for the collector regression")
        with tempfile.TemporaryDirectory(prefix="verilite-reference-summary-") as tmp:
            runner = Path(tmp) / "runner.ps1"
            runner.write_text(SUMMARY_RUNNER, encoding="utf-8")
            return subprocess.run(
                [
                    POWERSHELL,
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    str(runner),
                    "-Collector",
                    str(COLLECTOR),
                ],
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

    @unittest.skipUnless(
        POWERSHELL and WINDOWS_NATIVE,
        "Windows PowerShell is required for native .cmd collector regressions",
    )
    def test_failed_native_command_is_rejected_even_with_blank_stdout(self):
        result = self.run_helper("@echo off\necho.\necho fatal: probe failed 1>&2\nexit /b 128\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("ERROR=", result.stdout)
        self.assertIn("native.cmd probe arg", result.stdout)
        self.assertIn("exited with code 128", result.stdout)
        self.assertIn("fatal: probe failed", result.stdout)
        self.assertNotIn("VALUE=", result.stdout)

    @unittest.skipUnless(
        POWERSHELL and WINDOWS_NATIVE,
        "Windows PowerShell is required for native .cmd collector regressions",
    )
    def test_failed_native_command_without_output_still_names_exit_code(self):
        result = self.run_helper("@echo off\nexit /b 9\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("native.cmd probe arg exited with code 9", result.stdout)
        self.assertNotIn("returned no output", result.stdout)

    @unittest.skipUnless(
        POWERSHELL and WINDOWS_NATIVE,
        "Windows PowerShell is required for native .cmd collector regressions",
    )
    def test_successful_native_output_is_trimmed(self):
        result = self.run_helper("@echo off\necho alpha\necho beta\nexit /b 0\n")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=alpha\nbeta", result.stdout)

    @unittest.skipUnless(
        POWERSHELL and WINDOWS_NATIVE,
        "Windows PowerShell is required for native .cmd collector regressions",
    )
    def test_empty_output_requires_explicit_permission(self):
        result = self.run_helper("@echo off\nexit /b 0\n")
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("native.cmd probe arg returned no output", result.stdout)

        result = self.run_helper("@echo off\nexit /b 0\n", allow_empty=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=", result.stdout)
        self.assertNotIn("ERROR=", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_requested_b4_proxy_must_produce_a_measurement_file(self):
        source = COLLECTOR.read_text(encoding="utf-8")
        self.assertIn(
            "$b4 = Get-B4Proxy -OutputDir $output -SkipB4Proxy:$SkipB4Proxy",
            source,
        )
        result = self.run_b4_proxy()
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("B4 proxy exited successfully without producing", result.stdout)
        self.assertIn("b4-proxy.json", result.stdout)
        self.assertNotIn("VALUE=", result.stdout)

        result = self.run_b4_proxy(skip_b4_proxy=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=", result.stdout)
        self.assertNotIn("ERROR=", result.stdout)

        result = self.run_b4_proxy(create_output=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("VALUE=12.5", result.stdout)
        self.assertNotIn("ERROR=", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_b4_proxy_requires_measurement_and_budget_fields(self):
        result = self.run_b4_proxy(create_output=True, payload={})
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("must contain numeric main_to_first_ui_ms", result.stdout)
        self.assertNotIn("VALUE=", result.stdout)

        result = self.run_b4_proxy(
            create_output=True, payload={"main_to_first_ui_ms": "12.5"}
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("must contain numeric main_to_first_ui_ms", result.stdout)

        result = self.run_b4_proxy(
            create_output=True, payload={"main_to_first_ui_ms": 12.5}
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("must contain boolean proxy_within_budget", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_b4_proxy_rejects_invalid_values_and_threshold_contradictions(self):
        for elapsed, within_budget, message in (
            (-1.0, True, "must be finite and nonnegative"),
            (2000.0, False, "contradicts the 2000 ms threshold"),
            (2001.0, True, "contradicts the 2000 ms threshold"),
        ):
            with self.subTest(elapsed=elapsed, within_budget=within_budget):
                result = self.run_b4_proxy(
                    create_output=True,
                    payload={
                        "main_to_first_ui_ms": elapsed,
                        "proxy_within_budget": within_budget,
                    },
                )
                self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                self.assertIn(message, result.stdout)
                self.assertIn("b4-proxy.json", result.stdout)
                self.assertNotIn("VALUE=", result.stdout)

        for elapsed, within_budget in (
            (0.0, True),
            (1999.999, True),
            (2000.0, True),
            (2000.001, False),
        ):
            with self.subTest(elapsed=elapsed, within_budget=within_budget):
                result = self.run_b4_proxy(
                    create_output=True,
                    payload={
                        "main_to_first_ui_ms": elapsed,
                        "proxy_within_budget": within_budget,
                    },
                )
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                measured = result.stdout.strip().removeprefix("VALUE=")
                self.assertEqual(float(measured), elapsed)
                self.assertNotIn("ERROR=", result.stdout)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_po_approved_reference_deviation_is_recorded_without_claiming_nfr03_match(self):
        source = COLLECTOR.read_text(encoding="utf-8")
        self.assertIn("[switch]$PoApprovedReferenceDeviation", source)
        self.assertIn(
            "Resolve-ReferenceMachineStatus -MatchesNfr03 $matchesNfr03 -PoApprovedReferenceDeviation:$PoApprovedReferenceDeviation",
            source,
        )

        result = self.run_reference_status(False, False)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        status = json.loads(result.stdout)
        self.assertFalse(status["is_reference_machine"])
        self.assertEqual(status["reference_basis"], "non-reference environment")

        result = self.run_reference_status(True, False)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        status = json.loads(result.stdout)
        self.assertTrue(status["is_reference_machine"])
        self.assertEqual(status["reference_basis"], "NFR-03 exact environment match")

        result = self.run_reference_status(False, True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        status = json.loads(result.stdout)
        self.assertFalse(status["matches_nfr_03"])
        self.assertTrue(status["po_approved_reference_deviation"])
        self.assertTrue(status["is_reference_machine"])
        self.assertIn("PO-approved deviation", status["reference_basis"])

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_summary_reports_dec09_automated_criteria_without_claiming_physical_proof(self):
        result = self.run_summary()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        summary = json.loads(result.stdout)
        self.assertFalse(summary["physical_window_measured"])
        self.assertFalse(summary["human_signoff_complete"])
        self.assertFalse(summary["human_signoff_required"])
        self.assertIn("DEC-09", summary["acceptance_basis"])
        self.assertIn("001", summary["acceptance_basis"])
        for unmeasured in ("GPU present-frame latency", "double-click gesture"):
            self.assertIn(unmeasured, summary["acceptance"])
        self.assertNotIn("remain required", json.dumps(summary))
        self.assertEqual(summary["b1_proxy_peak_ms"], 2.5)
        self.assertEqual(summary["b4_proxy_ms"], 4.5)

    @unittest.skipUnless(POWERSHELL, "PowerShell is required for the collector regression")
    def test_command_record_matches_all_skip_switch_combinations(self):
        source = COLLECTOR.read_text(encoding="utf-8")
        self.assertIn(
            "$commands = Get-ExecutedCommands -OutputDir $output -SkipBuild:$SkipBuild -SkipB4Proxy:$SkipB4Proxy",
            source,
        )
        for skip_build, skip_b4_proxy in ((False, False), (True, False), (False, True), (True, True)):
            with self.subTest(skip_build=skip_build, skip_b4_proxy=skip_b4_proxy):
                result = self.run_command_list(skip_build, skip_b4_proxy)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                commands = result.stdout.splitlines()
                self.assertEqual(
                    any(command.startswith("cargo build ") for command in commands),
                    not skip_build,
                )
                self.assertEqual(
                    any(command.startswith("VERILITE_STARTUP_OUTPUT=") for command in commands),
                    not skip_b4_proxy,
                )
                for required in (
                    "runtime_bench.exe b1 ",
                    "runtime_bench.exe b3 ",
                    "cargo bench -p verilite-tests --bench b2_b3 ",
                    "Copy-Item -LiteralPath target/criterion ",
                    "runtime_bench.exe b5 ",
                ):
                    self.assertTrue(any(required in command for command in commands), required)


if __name__ == "__main__":
    unittest.main()
