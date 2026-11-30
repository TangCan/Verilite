#!/usr/bin/env python3
"""Regression tests for the document checker's input preflight, git layer and exit code."""

import io
import shutil
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_doc as checker

HAS_GIT = shutil.which("git") is not None
SHALLOW = HAS_GIT and checker.git("rev-parse", "--is-shallow-repository")[1].strip() == "true"


class DocCheckerInputTests(unittest.TestCase):
    def setUp(self):
        self.real_docs = checker.DOCS
        self.temporary = tempfile.TemporaryDirectory(prefix="verilite-doc-input-")
        self.docs = Path(self.temporary.name)
        for name in checker.DOC_NAMES:
            (self.docs / name).write_bytes(b"# placeholder\n")
        self.addCleanup(self.temporary.cleanup)
        patcher = patch.object(checker, "DOCS", self.docs)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_committed_documents_pass_the_preflight(self):
        with patch.object(checker, "DOCS", self.real_docs):
            self.assertEqual(checker.input_errors(), [])
            self.assertEqual(checker.require_inputs(), 0)

    def test_missing_documents_are_named_before_any_assertion(self):
        (self.docs / checker.N2).unlink()
        (self.docs / checker.NC).unlink()
        errors = checker.input_errors()
        self.assertEqual(len(errors), 2)
        self.assertIn("002_design.md", errors[0])
        self.assertTrue(all(error.startswith("missing document ") for error in errors))
        with redirect_stderr(io.StringIO()) as stderr:
            with self.assertRaises(SystemExit) as exit_context:
                checker.require_inputs()
        self.assertEqual(exit_context.exception.code, 1)
        report = stderr.getvalue()
        self.assertEqual(report.count("FAIL: missing document"), 2)
        self.assertNotIn("Traceback", report)

    def test_unreadable_document_is_named_before_any_assertion(self):
        original = checker.Path.read_bytes

        def unreadable(self):
            if self.name == checker.NC:
                raise PermissionError(13, "Permission denied", str(self))
            return original(self)

        with patch.object(checker.Path, "read_bytes", unreadable):
            errors = checker.input_errors()
            with redirect_stderr(io.StringIO()) as stderr:
                with self.assertRaises(SystemExit) as exit_context:
                    checker.require_inputs()

        self.assertEqual(len(errors), 1)
        self.assertIn("CHANGELOG.md cannot be read: Permission denied", errors[0])
        self.assertEqual(exit_context.exception.code, 1)
        report = stderr.getvalue()
        self.assertIn("FAIL: document", report)
        self.assertNotIn("Traceback", report)

    def test_non_utf8_document_is_named_with_its_byte_offset(self):
        (self.docs / checker.N3).write_bytes(b"%TSD-Header-###%\xff\xfe\x00garbage")
        errors = checker.input_errors()
        self.assertEqual(len(errors), 1)
        self.assertIn("003_tasks.md is not valid UTF-8 at byte 16", errors[0])
        with redirect_stderr(io.StringIO()) as stderr:
            with self.assertRaises(SystemExit):
                checker.require_inputs()
        self.assertIn("FAIL: document", stderr.getvalue())


class DocCheckerGitTests(unittest.TestCase):
    def test_git_reports_missing_binary_as_nonzero(self):
        def fake_run(command, *args, **kwargs):
            raise FileNotFoundError(2, "No such file or directory", "git")

        with patch.object(checker.subprocess, "run", fake_run):
            code, stdout, stderr = checker.git("log", "--format=%H")
        self.assertEqual((code, stdout), (127, ""))
        self.assertIn("git is unavailable", stderr)

    def test_git_reports_hang_as_nonzero(self):
        seen = {}

        def fake_run(command, *args, **kwargs):
            seen.update(kwargs)
            raise subprocess.TimeoutExpired(command, checker.GIT_TIMEOUT_SECONDS)

        with patch.object(checker.subprocess, "run", fake_run):
            code, stdout, stderr = checker.git("cat-file", "-e", "HEAD^{commit}")
        self.assertEqual((code, stdout), (127, ""))
        self.assertIn("git timed out", stderr)
        self.assertEqual(seen["timeout"], checker.GIT_TIMEOUT_SECONDS)

    def test_git_reports_launch_oserror_as_nonzero(self):
        def denied(command, *args, **kwargs):
            raise PermissionError(13, "Permission denied", "git")

        with patch.object(checker.subprocess, "run", denied):
            code, stdout, stderr = checker.git("log", "--format=%H")
            previous, current = checker.prev_commit()
            baseline, text = checker.old_fr4()

        self.assertEqual((code, stdout), (127, ""))
        self.assertIn("git failed to start: Permission denied", stderr)
        self.assertIsNone(previous)
        self.assertEqual(current, checker.nver(checker.ver_of(checker.D1.text)))
        self.assertEqual((baseline, text), (None, None))

    def test_history_checks_degrade_to_failures_without_git(self):
        def fake_run(command, *args, **kwargs):
            raise FileNotFoundError(2, "No such file or directory", "git")

        with patch.object(checker.subprocess, "run", fake_run):
            previous, current = checker.prev_commit()
            baseline, text = checker.old_fr4()
        self.assertIsNone(previous)
        self.assertEqual(current, checker.nver(checker.ver_of(checker.D1.text)))
        self.assertEqual((baseline, text), (None, None))

    @unittest.skipUnless(HAS_GIT, "git is required for the real invocation")
    def test_real_git_call_returns_zero(self):
        code, stdout, _ = checker.git("rev-parse", "--verify", "HEAD")
        self.assertEqual(code, 0)
        self.assertTrue(stdout.strip())

    @unittest.skipUnless(HAS_GIT and not SHALLOW, "the assertion set needs the full document history")
    def test_committed_documents_pass_the_assertion_set(self):
        with redirect_stdout(io.StringIO()) as stdout:
            self.assertEqual(checker.main(), 0)
        self.assertIn("PASS 23 / FAIL 0 / SKIP 0", stdout.getvalue())


class DocCheckerExtraItemTests(unittest.TestCase):
    def run_main(self, extra_status):
        def passing(_report):
            return None

        def extra(_report):
            if extra_status == 'SKIP':
                return 'SKIP'
            _report.fail.append('simulated extra-item failure')
            return None

        synthetic = [(name, passing) for name in checker.COUNTED] + [('A5b', extra)]
        with patch.object(checker, "CHECKS", synthetic):
            with redirect_stdout(io.StringIO()) as stdout:
                return checker.main(), stdout.getvalue()

    def test_extra_item_failure_blocks_exit_code(self):
        code, report = self.run_main('FAIL')
        self.assertEqual(code, 1)
        self.assertIn('断言集 23 条（A 系列 16 + K 系列 7）：PASS 23 / FAIL 0 / SKIP 0', report)
        self.assertIn('额外项：A5b=FAIL', report)
        self.assertIn('额外项 FAIL 阻塞退出码：A5b', report)

    def test_extra_item_skip_stays_non_blocking(self):
        code, report = self.run_main('SKIP')
        self.assertEqual(code, 0)
        self.assertIn('额外项：A5b=SKIP', report)
        self.assertNotIn('阻塞退出码', report)

    def test_source_read_failures_are_named_and_scan_continues(self):
        with tempfile.TemporaryDirectory(prefix="verilite-doc-source-") as tmp:
            root = Path(tmp)
            src = root / "verilite-core" / "src"
            src.mkdir(parents=True)
            (src / "bad_utf8.rs").write_bytes(b"fn bad() {}\n\xff\n")
            (src / "denied.rs").write_text("fn denied() {}\n", encoding="utf-8")
            (src / "good.rs").write_text("fn good() {}\n", encoding="utf-8")

            original = checker.Path.read_text

            def read_text(self, *args, **kwargs):
                if self.name == "denied.rs":
                    raise PermissionError(13, "Permission denied", str(self))
                return original(self, *args, **kwargs)

            report = checker.C()
            with patch.object(checker, "ROOT", root):
                with patch.object(checker.Path, "read_text", read_text):
                    checker.a5b(report)

        self.assertEqual(len(report.fail), 2)
        self.assertIn("bad_utf8.rs is not valid UTF-8 at byte 12", report.fail[0])
        self.assertIn("denied.rs cannot be read: Permission denied", report.fail[1])
        self.assertIn("扫描 3 个 .rs 文件，读取失败 2，GUI 引用 0", report.info[0])

    def test_unusable_source_root_is_named_not_skipped_or_passed(self):
        with tempfile.TemporaryDirectory(prefix="verilite-doc-root-") as tmp:
            root = Path(tmp)
            crate = root / "verilite-core"
            crate.mkdir()
            src_rel = Path("verilite-core") / "src"

            def run_a5b():
                report = checker.C()
                with patch.object(checker, "ROOT", root):
                    result = checker.a5b(report)
                return result, report

            result, report = run_a5b()
            self.assertIsNone(result)
            self.assertEqual(len(report.fail), 1)
            self.assertIn("%s is missing or not a directory" % src_rel, report.fail[0])
            self.assertIn("扫描 0 个 .rs 文件", report.info[0])

            src = crate / "src"
            src.write_text("fn placeholder() {}\n", encoding="utf-8")
            result, report = run_a5b()
            self.assertIsNone(result)
            self.assertEqual(len(report.fail), 1)
            self.assertIn("%s is missing or not a directory" % src_rel, report.fail[0])
            self.assertIn("扫描 0 个 .rs 文件", report.info[0])

            src.unlink()
            src.mkdir()

            def denied(self, pattern):
                raise PermissionError(13, "Permission denied", str(self))

            report = checker.C()
            with patch.object(checker, "ROOT", root):
                with patch.object(checker.Path, "rglob", denied):
                    result = checker.a5b(report)
            self.assertIsNone(result)
            self.assertEqual(len(report.fail), 1)
            self.assertIn("%s cannot be scanned: Permission denied" % src_rel, report.fail[0])
            self.assertIn("扫描 0 个 .rs 文件", report.info[0])


class DocCheckerOutputTests(unittest.TestCase):
    def test_ascii_stdout_writes_report_lossily(self):
        def passing(_report):
            return None

        synthetic = [(name, passing) for name in checker.COUNTED] + [("A5b", passing)]
        with tempfile.TemporaryDirectory(prefix="verilite-doc-output-") as tmp:
            stdout_path = Path(tmp) / "stdout.txt"
            with patch.object(checker, "CHECKS", synthetic):
                with open(stdout_path, "w", encoding="ascii", errors="strict") as stdout:
                    with patch.object(checker.sys, "stdout", stdout):
                        with redirect_stderr(io.StringIO()):
                            code = checker.main()

            report = stdout_path.read_text(encoding="ascii")
        self.assertEqual(code, 0)
        self.assertIn("PASS 23 / FAIL 0 / SKIP 0", report)
        self.assertIn("?", report)


class CloseoutStateTests(unittest.TestCase):
    def test_po_approved_reference_machine_deviation_is_explicit(self):
        root = checker.ROOT
        acceptance = (root / "docs/closeout/04-acceptance-plan.md").read_text(encoding="utf-8")
        risks = (root / "docs/closeout/06-defects-and-risks.md").read_text(encoding="utf-8")
        requirement = (root / "docs/001_requirement.md").read_text(encoding="utf-8")

        self.assertIn("PO 已于 2026-11-30 批准当前开发机作为正式参考机（DEC-06）", acceptance)
        self.assertIn("001 原文保持不变", acceptance)
        self.assertIn("不得声称匹配 i5-12400 / 16GB / 1920×1080", acceptance)
        self.assertIn("| DEC-06 |", risks)
        self.assertIn("参考机型 i5-12400 / 16GB / 1920×1080", requirement)

    def test_dual_license_texts_match_workspace_declaration(self):
        root = checker.ROOT
        cargo = (root / "Cargo.toml").read_text(encoding="utf-8")
        mit = (root / "LICENSE-MIT").read_text(encoding="utf-8")
        apache = (root / "LICENSE-APACHE").read_text(encoding="utf-8")
        readme = (root / "README.md").read_text(encoding="utf-8")

        self.assertIn('license = "MIT OR Apache-2.0"', cargo)
        self.assertIn("Permission is hereby granted, free of charge", mit)
        self.assertIn('THE SOFTWARE IS PROVIDED "AS IS"', mit)
        self.assertIn("Apache License", apache)
        self.assertIn("Version 2.0, January 2004", apache)
        self.assertIn("TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION", apache)
        self.assertIn("LICENSE-MIT", readme)
        self.assertIn("LICENSE-APACHE", readme)
        self.assertNotIn("仓库尚未附许可证原文", readme)

    def test_po_confirmed_contributors_rights_holder(self):
        root = checker.ROOT
        readme = (root / "README.md").read_text(encoding="utf-8")
        acceptance = (root / "docs/closeout/04-acceptance-plan.md").read_text(encoding="utf-8")
        risks = (root / "docs/closeout/06-defects-and-risks.md").read_text(encoding="utf-8")
        mit = (root / "LICENSE-MIT").read_text(encoding="utf-8")
        bg05 = next(line for line in risks.splitlines() if line.startswith("| BG-05 |"))
        ac13 = next(line for line in acceptance.splitlines() if line.startswith("| AC-13 |"))

        self.assertIn("PO 已于 2026-11-30 确认选项 A", readme)
        self.assertIn("Verilite contributors", readme)
        self.assertIn("已取得全部必要授权", readme)
        self.assertIn("Copyright (c) 2026 Verilite contributors", mit)
        self.assertIn("| DEC-07 |", risks)
        self.assertIn("已关闭", bg05)
        self.assertIn("已完成", ac13)

    def test_po_accepted_deferred_items_are_registered(self):
        root = checker.ROOT
        application = (root / "docs/closeout/01-closeout-application.md").read_text(encoding="utf-8")
        summary = (root / "docs/closeout/02-project-summary.md").read_text(encoding="utf-8")
        risks = (root / "docs/closeout/06-defects-and-risks.md").read_text(encoding="utf-8")
        signoff = (root / "docs/closeout/08-archive-and-signoff.md").read_text(encoding="utf-8")

        self.assertIn("| DEC-08 |", risks)
        for item in ("D-09", "D-12", "TX-04 OQ ③", "CO-01"):
            row = next(line for line in risks.splitlines() if line.startswith(f"| {item} |"))
            self.assertIn("已接受", row)
            self.assertIn("DEC-08", row)
            signoff_row = next(line for line in signoff.splitlines() if line.startswith(f"| {item} |"))
            self.assertIn("2026-11-30", signoff_row)
        self.assertIn("DEC-08", application)
        self.assertIn("DEC-08", summary)
        self.assertIn("已关闭或书面接受（DEC-08", signoff)

    def test_archived_compliance_is_rechecked_not_regenerated_or_copied(self):
        root = checker.ROOT
        summary = (root / "docs/closeout/02-project-summary.md").read_text(encoding="utf-8")
        signoff = (root / "docs/closeout/08-archive-and-signoff.md").read_text(encoding="utf-8")
        release_step = next(line for line in summary.splitlines() if line.startswith("3. 生成发布版本"))
        compliance_row = next(line for line in signoff.splitlines() if line.startswith("| 开源合规 |"))

        self.assertNotIn("程序包、cargo-deny 报告", release_step)
        self.assertIn("复核已归档的 cargo-deny 报告", release_step)
        self.assertIn("../../evidence/compliance/", compliance_row)
        self.assertNotIn("最终归档时复制", compliance_row)
        self.assertIn("归档时复核", compliance_row)
        self.assertTrue((root / "evidence/compliance/cargo-deny-0.22.2-check.txt").is_file())
        self.assertTrue((root / "evidence/compliance/third-party-licenses.tsv").is_file())


if __name__ == "__main__":
    unittest.main()
