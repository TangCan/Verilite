#!/usr/bin/env python3
"""Verify that current-state CI claims in the documents match the archived evidence."""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = Path("evidence/ci")
MANIFEST = "manifest.json"
SUMS = "SHA256SUMS.txt"
DOC_DIRS = ("docs", "docs/closeout")
LATEST_RUN = re.compile(r"最新[^`；。]{0,16}Run\s+`(\d+)`(?:\s*/\s*`([0-9a-f]{7})`)?")
SHA_COUNT = re.compile(r"(\d+)\s*项 SHA-256")
CLAUSE = re.compile(r"[；。]")


class DocEvidenceError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise DocEvidenceError(message)


def read_text(path):
    try:
        return path.read_bytes().decode("utf-8")
    except OSError as exc:
        raise DocEvidenceError(f"cannot read {path}: {exc}") from exc
    except UnicodeDecodeError as exc:
        raise DocEvidenceError(f"{path} is not valid UTF-8: {exc}") from exc


def archive_state(root):
    manifest = json.loads(read_text(root / EVIDENCE / MANIFEST))
    require(isinstance(manifest, dict), f"{EVIDENCE.as_posix()}/{MANIFEST} must contain an object")
    runs = manifest.get("runs")
    require(isinstance(runs, list) and runs, "manifest runs must be a non-empty array")
    newest = None
    for run in runs:
        require(isinstance(run, dict), "manifest run must be an object")
        run_id = run.get("run_id")
        commit = run.get("commit")
        require(isinstance(run_id, str) and run_id.isdigit(), "manifest run_id must be numeric")
        require(isinstance(commit, str) and re.fullmatch(r"[0-9a-f]{40}", commit),
                f"run {run_id} has an invalid commit SHA")
        if newest is None or int(run_id) > int(newest[0]):
            newest = (run_id, commit[:7])
    entries = [line for line in read_text(root / EVIDENCE / SUMS).splitlines() if line]
    require(entries, f"{EVIDENCE.as_posix()}/{SUMS} is empty")
    return newest[0], newest[1], len(entries)


def document_paths(root):
    paths = [root / "README.md"]
    for directory in DOC_DIRS:
        base = root / directory
        if base.is_dir():
            paths.extend(sorted(path for path in base.glob("*.md") if path.is_file()))
    return [path for path in paths if path.is_file()]


def check_document(path, root, newest_id, newest_sha, entries):
    relative = path.relative_to(root).as_posix()
    claims = 0
    for number, line in enumerate(read_text(path).replace("\r\n", "\n").split("\n"), 1):
        for clause in CLAUSE.split(line):
            match = LATEST_RUN.search(clause)
            if match is None:
                continue
            claims += 1
            run_id, commit = match.groups()
            require(run_id == newest_id,
                    f"{relative}:{number} declares latest run {run_id} but the archive newest is {newest_id}")
            if commit is not None:
                require(commit == newest_sha,
                        f"{relative}:{number} declares commit {commit} but the archive newest is {newest_sha}")
            for count in SHA_COUNT.findall(clause):
                require(int(count) == entries,
                        f"{relative}:{number} declares {count} SHA-256 entries but the archive list has {entries}")
    return claims


def validate(root=ROOT):
    newest_id, newest_sha, entries = archive_state(root)
    claims = 0
    for path in document_paths(root):
        claims += check_document(path, root, newest_id, newest_sha, entries)
    readme = root / "README.md"
    require(readme.is_file(), "README.md is missing")
    require(check_document(readme, root, newest_id, newest_sha, entries) > 0,
            "README.md must declare the newest archived CI run")
    require(claims > 0, "no document declares the newest archived CI run")


def main():
    try:
        validate(ROOT)
    except DocEvidenceError as exc:
        print(f"FAIL: {exc}")
        return 1
    except (json.JSONDecodeError, KeyError, TypeError, ValueError) as exc:
        print(f"FAIL: cannot read the CI archive: {exc}")
        return 1
    print("PASS: every latest-run claim in the documents matches the archived CI evidence")
    return 0


if __name__ == "__main__":
    sys.exit(main())
