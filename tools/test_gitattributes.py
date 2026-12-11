import pathlib
import shutil
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent

LF_PATHS = [
    "docs/blog/2026-01-01-summary.md",
    "tools/check_example.py",
    ".github/workflows/example.yml",
    ".qoder/repowiki/zh/content/example.md",
]

EVIDENCE_PATHS = [
    "evidence/ci/example",
    "evidence/compliance/example",
    "evidence/reference/example",
    "evidence/release/example",
]

DEFAULT_PATHS = ["docs/001_requirement.md", "docs/closeout/01-closeout-application.md"]


def attributes(path):
    result = subprocess.run(
        ["git", "check-attr", "text", "eol", "--", path],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    parsed = {}
    for line in result.stdout.splitlines():
        _, rest = line.split(": ", 1)
        attr, value = rest.split(": ", 1)
        parsed[attr] = value
    return parsed


class GitAttributesTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if shutil.which("git") is None:
            raise unittest.SkipTest("git is not available")

    def test_lf_paths_are_normalized_and_checked_out_as_lf(self):
        for path in LF_PATHS:
            with self.subTest(path=path):
                self.assertEqual(attributes(path), {"text": "set", "eol": "lf"})

    def test_evidence_paths_stay_unconverted(self):
        for path in EVIDENCE_PATHS:
            with self.subTest(path=path):
                self.assertEqual(attributes(path)["text"], "unset")

    def test_main_documents_keep_the_default_conversion(self):
        for path in DEFAULT_PATHS:
            with self.subTest(path=path):
                self.assertEqual(attributes(path)["text"], "unspecified")
