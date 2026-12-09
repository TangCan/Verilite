#!/usr/bin/env python3
"""Verify that current-state claims in the documents match the repository state."""

import json
import re
import sys
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = Path("evidence/ci")
MANIFEST = "manifest.json"
SUMS = "SHA256SUMS.txt"
RELEASE = Path("evidence/release")
BLOG = Path("docs/blog")
DOC_DIRS = ("docs", "docs/closeout")
DOCUMENTS = {
    "001_requirement": Path("docs/001_requirement.md"),
    "002_design": Path("docs/002_design.md"),
    "003_tasks": Path("docs/003_tasks.md"),
}
LATEST_RUN = re.compile(r"最新[^`；。]{0,16}Run\s+`(\d+)`(?:\s*/\s*`([0-9a-f]{7})`)?")
SHA_COUNT = re.compile(r"(\d+)\s*项 SHA-256")
NO_RELEASE = re.compile(r"无发布\s*Tag|无正式程序包|无程序包")
SNAPSHOT_COUNT = re.compile(r"共\s*(\d+)\s*份")
VERSION_HEADER = re.compile(r"\*\*版本\*\*：v(\d+\.\d+(?:\.\d+)?)")
DOC_VERSION = re.compile(r"(001_requirement|002_design|003_tasks)\.md`?\s*v(\d+\.\d+(?:\.\d+)?)")
CLAUSE = re.compile(r"[；。]")
TEST_LOG = re.compile(r"[0-9]+_test\.txt")
TEST_RESULT = re.compile(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored")
RUST_SUITES = re.compile(r"(\d+)\s*个测试二进制\s*/\s*(\d+)\s*个非空套件")
RUST_TOTALS = re.compile(r"(\d+)\s*passed\s*/\s*(\d+)\s*failed\s*/\s*(\d+)\s*ignored")
VERIFIED_ON = re.compile(r"(\d{4}-\d{2}-\d{2})\s*当前轮次")
ISO_DATE = re.compile(r"\d{4}-\d{2}-\d{2}")
DOC_PATH = re.compile(r"`(\.\./[^`\n]{1,140})`")
CLOSEOUT = "docs/closeout/"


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
    archived = manifest.get("archived_date")
    require(isinstance(archived, str) and ISO_DATE.fullmatch(archived),
            "manifest archived_date must be an ISO date")
    return newest[0], newest[1], len(entries), archived


def rust_totals(root, newest_id, newest_sha):
    relative = f"{EVIDENCE.as_posix()}/{newest_id}-{newest_sha}/logs.zip"
    path = root / EVIDENCE / f"{newest_id}-{newest_sha}" / "logs.zip"
    require(path.is_file(), f"{relative} is missing")
    try:
        with zipfile.ZipFile(path) as archive:
            names = [name for name in archive.namelist() if TEST_LOG.fullmatch(name)]
            require(len(names) == 1, f"{relative} must hold exactly one test job log")
            text = archive.read(names[0]).decode("utf-8", "replace")
    except (zipfile.BadZipFile, OSError) as exc:
        raise DocEvidenceError(f"cannot read {relative}: {exc}") from exc
    rows = TEST_RESULT.findall(text)
    require(rows, f"{relative} holds no cargo test result line")
    require(all(row[0] == "ok" for row in rows), f"{relative} reports a failed test result")
    return (len(rows),
            sum(1 for row in rows if int(row[1])),
            sum(int(row[1]) for row in rows),
            sum(int(row[2]) for row in rows),
            sum(int(row[3]) for row in rows))


def release_archived(root):
    base = root / RELEASE
    if not base.is_dir():
        return False
    return any(path.is_file() for path in base.rglob(SUMS))


def snapshot_count(root):
    base = root / BLOG
    if not base.is_dir():
        return 0
    return len([path for path in base.glob("*-summary.md") if path.is_file()])


def document_versions(root):
    versions = {}
    for name, relative in DOCUMENTS.items():
        path = root / relative
        require(path.is_file(), f"{relative.as_posix()} is missing")
        match = VERSION_HEADER.search(read_text(path))
        require(match is not None, f"{relative.as_posix()} has no version header")
        versions[name] = match.group(1)
    return versions


def document_paths(root):
    paths = [root / "README.md"]
    for directory in DOC_DIRS:
        base = root / directory
        if base.is_dir():
            paths.extend(sorted(path for path in base.glob("*.md") if path.is_file()))
    return [path for path in paths if path.is_file()]


def check_rust_totals(relative, number, line, rust):
    suites = RUST_SUITES.search(line)
    if suites is not None:
        require((int(suites.group(1)), int(suites.group(2))) == rust[:2],
                f"{relative}:{number} declares {suites.group(1)} test binaries / {suites.group(2)} non-empty suites "
                f"but the newest archived run has {rust[0]} / {rust[1]}")
    totals = RUST_TOTALS.search(line)
    if totals is not None and (suites is not None or RUST_TOTALS.fullmatch(line.strip())):
        require(tuple(int(group) for group in totals.groups()) == rust[2:],
                f"{relative}:{number} declares {totals.group(1)} passed / {totals.group(2)} failed / "
                f"{totals.group(3)} ignored but the newest archived run has "
                f"{rust[2]} / {rust[3]} / {rust[4]}")


def check_verified_on(relative, number, line, archived):
    match = VERIFIED_ON.search(line)
    if match is not None:
        require(match.group(1) >= archived,
                f"{relative}:{number} declares current-round results verified on {match.group(1)} "
                f"but the CI archive is dated {archived}")


def citation_exists(directory, token):
    if "*" not in token:
        return (directory / token).exists()
    parts = PurePosixPath(token).parts
    base = directory
    index = 0
    while index < len(parts) and parts[index] == "..":
        base = base.parent
        index += 1
    pattern = "/".join(parts[index:])
    return any(base.glob(pattern)) if pattern else base.exists()


def check_citations(relative, number, line, directory):
    for token in DOC_PATH.findall(line):
        require(citation_exists(directory, token),
                f"{relative}:{number} cites {token} which does not exist")


def check_document(path, root, facts):
    relative = path.relative_to(root).as_posix()
    closeout = relative.startswith(CLOSEOUT)
    claims = 0
    for number, line in enumerate(read_text(path).replace("\r\n", "\n").split("\n"), 1):
        if closeout:
            check_rust_totals(relative, number, line, facts["rust"])
            check_verified_on(relative, number, line, facts["archived"])
            check_citations(relative, number, line, path.parent)
        for clause in CLAUSE.split(line):
            match = LATEST_RUN.search(clause)
            if match is not None:
                claims += 1
                run_id, commit = match.groups()
                require(run_id == facts["newest_id"],
                        f"{relative}:{number} declares latest run {run_id} "
                        f"but the archive newest is {facts['newest_id']}")
                if commit is not None:
                    require(commit == facts["newest_sha"],
                            f"{relative}:{number} declares commit {commit} "
                            f"but the archive newest is {facts['newest_sha']}")
                for count in SHA_COUNT.findall(clause):
                    require(int(count) == facts["entries"],
                            f"{relative}:{number} declares {count} SHA-256 entries "
                            f"but the archive list has {facts['entries']}")
            if facts["release"] and NO_RELEASE.search(clause):
                raise DocEvidenceError(
                    f"{relative}:{number} declares no release tag or package "
                    f"but {RELEASE.as_posix()} is archived")
            if "blog" in clause:
                for count in SNAPSHOT_COUNT.findall(clause):
                    require(int(count) == facts["snapshots"],
                            f"{relative}:{number} declares {count} progress snapshots "
                            f"but {BLOG.as_posix()} holds {facts['snapshots']}")
            for name, version in DOC_VERSION.findall(clause):
                require(version == facts["versions"][name],
                        f"{relative}:{number} cites {name}.md v{version} "
                        f"but the document is v{facts['versions'][name]}")
    return claims


def validate(root=ROOT):
    newest_id, newest_sha, entries, archived = archive_state(root)
    facts = {
        "newest_id": newest_id,
        "newest_sha": newest_sha,
        "entries": entries,
        "archived": archived,
        "release": release_archived(root),
        "snapshots": snapshot_count(root),
        "versions": document_versions(root),
        "rust": rust_totals(root, newest_id, newest_sha),
    }
    claims = 0
    for path in document_paths(root):
        claims += check_document(path, root, facts)
    readme = root / "README.md"
    require(readme.is_file(), "README.md is missing")
    require(check_document(readme, root, facts) > 0,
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
    print("PASS: every current-state claim in the documents matches the repository state")
    return 0


if __name__ == "__main__":
    sys.exit(main())
