#!/usr/bin/env python3
"""Regression tests for current-state CI claims against the archived evidence."""

import io
import json
import tempfile
import unittest
import zipfile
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
            "archived_date": "2026-12-04",
            "run_count": 2,
            "runs": [
                {"run_id": "123", "commit": "a" * 40},
                {"run_id": "456", "commit": "b" * 40},
            ],
        }
        (self.evidence / checker.MANIFEST).write_text(json.dumps(self.manifest), encoding="utf-8")
        (self.evidence / checker.SUMS).write_bytes(b"x\ny\nz\n")
        run = self.evidence / "456-bbbbbbb"
        run.mkdir()
        with zipfile.ZipFile(run / "logs.zip", "w") as archive:
            archive.writestr("2_test.txt", "test result: ok. 3 passed; 0 failed; 0 ignored\n"
                                          "test result: ok. 0 passed; 0 failed; 0 ignored\n")
        (root / "docs").mkdir()
        for name, version in (("001_requirement", "0.5.13"), ("002_design", "1.52"), ("003_tasks", "1.42")):
            (root / checker.DOCUMENTS[name]).write_text(f"# {name}\n\n**版本**：v{version}\n", encoding="utf-8")
        (root / "docs" / "design.md").write_text("历史记录：第十九轮 Run `123` / `aaaaaaa`。\n", encoding="utf-8")
        self.write_readme("最新公共 CI Run `456` / `bbbbbbb` 五作业全绿，3 项 SHA-256 已归档。")

    def write_readme(self, claim):
        (self.root / "README.md").write_text(f"- 自动门禁：{claim}\n", encoding="utf-8")

    def write_closeout(self, name, text):
        directory = self.root / "docs" / "closeout"
        directory.mkdir(exist_ok=True)
        (directory / name).write_text(text, encoding="utf-8")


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

    def archive_release(self):
        directory = self.root / checker.RELEASE / "v0.1.0"
        directory.mkdir(parents=True)
        (directory / checker.SUMS).write_bytes(b"x\n")

    def write_snapshots(self, count):
        blog = self.root / checker.BLOG
        blog.mkdir(parents=True)
        for index in range(count):
            (blog / f"2026-11-{16 + index:02d}-summary.md").write_text("快照\n", encoding="utf-8")

    def test_release_claim_conflicts_with_archived_release_fails(self):
        self.archive_release()
        (self.root / "docs" / "closeout.md").write_text(
            "当前阶段尚无发布 Tag，不应把本地工作树直接作为正式源码包。\n", encoding="utf-8")
        self.assert_failure("declares no release tag or package")

    def test_release_claim_allowed_without_archived_release(self):
        (self.root / "docs" / "closeout.md").write_text(
            "当前阶段尚无发布 Tag。\n", encoding="utf-8")
        checker.validate(self.root)

    def test_stale_snapshot_count_fails(self):
        self.write_snapshots(3)
        (self.root / "docs" / "closeout.md").write_text(
            "| 周报 | `../blog/2026-11-16-summary.md` 至 `../blog/2026-11-18-summary.md` | 共 2 份 |\n",
            encoding="utf-8")
        self.assert_failure("declares 2 progress snapshots but docs/blog holds 3")

    def test_matching_snapshot_count_passes(self):
        self.write_snapshots(3)
        (self.root / "docs" / "closeout.md").write_text(
            "| 周报 | `../blog/2026-11-16-summary.md` 至 `../blog/2026-11-18-summary.md` | 共 3 份 |\n",
            encoding="utf-8")
        checker.validate(self.root)

    def test_stale_document_version_fails(self):
        (self.root / "docs" / "closeout.md").write_text(
            "| 设计基线 | `docs/002_design.md` v1.25 |\n", encoding="utf-8")
        self.assert_failure("cites 002_design.md v1.25 but the document is v1.52")

    def test_matching_document_versions_pass(self):
        (self.root / "docs" / "closeout.md").write_text(
            "| 需求基线 | `docs/001_requirement.md` v0.5.13 |\n"
            "| 设计基线 | `../002_design.md` v1.52 |\n"
            "| 任务基线 | `../003_tasks.md` v1.42 |\n",
            encoding="utf-8")
        checker.validate(self.root)

    def test_missing_version_header_fails(self):
        (self.root / checker.DOCUMENTS["003_tasks"]).write_text("# 003_tasks\n", encoding="utf-8")
        self.assert_failure("docs/003_tasks.md has no version header")

    def test_stale_closeout_rust_totals_fail(self):
        self.fixture.write_closeout(
            "summary.md", "| Rust 全仓 | 2 个测试二进制 / 1 个非空套件 / 2 passed / 0 failed / 0 ignored |\n")
        self.assert_failure("declares 2 passed / 0 failed / 0 ignored but the newest archived run has 3 / 0 / 0")

    def test_matching_closeout_rust_totals_pass(self):
        self.fixture.write_closeout(
            "summary.md", "| Rust 全仓 | 2 个测试二进制 / 1 个非空套件 / 3 passed / 0 failed / 0 ignored |\n")
        self.fixture.write_closeout("report.md", "2 个测试二进制 / 1 个非空套件\n3 passed / 0 failed / 0 ignored\n")
        checker.validate(self.root)

    def test_historical_run_bullet_is_ignored(self):
        self.fixture.write_closeout(
            "plan.md",
            "- Run `123` / `aaaaaaa`（第十九轮）：Windows 54 个测试套件 **782 passed / 0 failed / 0 ignored**。\n")
        checker.validate(self.root)

    def test_missing_test_log_fails(self):
        (self.root / checker.EVIDENCE / "456-bbbbbbb" / "logs.zip").unlink()
        self.assert_failure("evidence/ci/456-bbbbbbb/logs.zip is missing")

    def test_stale_verification_date_fails(self):
        self.fixture.write_closeout("summary.md", "以下为 2026-11-30 当前轮次已验证结果：\n")
        self.assert_failure("declares current-round results verified on 2026-11-30 "
                            "but the CI archive is dated 2026-12-04")

    def test_matching_verification_date_passes(self):
        self.fixture.write_closeout("summary.md", "以下为 2026-12-04 当前轮次已验证结果：\n")
        checker.validate(self.root)

    def test_missing_archived_date_fails(self):
        manifest = dict(self.fixture.manifest)
        del manifest["archived_date"]
        (self.fixture.evidence / checker.MANIFEST).write_text(json.dumps(manifest), encoding="utf-8")
        self.assert_failure("manifest archived_date must be an ISO date")

    def test_missing_relative_citation_fails(self):
        self.fixture.write_closeout("signoff.md", "证据 `../reference/cc273b7/acceptance/`。\n")
        self.assert_failure("cites ../reference/cc273b7/acceptance/ which does not exist")

    def test_existing_relative_citation_passes(self):
        self.fixture.write_closeout("signoff.md", "依据 `../001_requirement.md` 与 `../00*.md`。\n")
        checker.validate(self.root)

    def test_unmatched_relative_glob_fails(self):
        self.fixture.write_closeout("signoff.md", "依据 `../zz*-summary.md`。\n")
        self.assert_failure("cites ../zz*-summary.md which does not exist")


class RealDocEvidenceTests(unittest.TestCase):
    def test_repository_documents_match_the_archive(self):
        checker.validate(checker.ROOT)


if __name__ == "__main__":
    unittest.main()
