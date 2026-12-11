#!/usr/bin/env python3
"""Verify that archived CI evidence matches its manifest and successful job set."""

import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = Path("evidence/ci")
EVIDENCE_POSIX = EVIDENCE.as_posix()
MANIFEST = "manifest.json"
SUMS = "SHA256SUMS.txt"
FILES = ("run.json", "logs.zip", "summary.json")
EXPECTED_JOBS = ("doc-check", "fuzz", "golden", "licenses", "test")
WORKFLOW = Path(".github/workflows/ci.yml")
WORKFLOW_POSIX = WORKFLOW.as_posix()
WORKFLOW_DIR = Path(".github/workflows")
WORKFLOW_DIR_POSIX = WORKFLOW_DIR.as_posix()
MIN_RUN_COUNT = 8
SHA_LINE = re.compile(r"([0-9a-f]{64}) ([ *])(.+)")
RUN_ID = re.compile(r"[0-9]+")
COMMIT = re.compile(r"[0-9a-f]{40}")
LOG_SUMMARY = re.compile(r"[0-9]+_(doc-check|fuzz|golden|licenses|test)\.txt")
TOP_KEY = re.compile(r"([A-Za-z0-9_.-]+):(?:[ \t].*)?")
JOBS_KEY = re.compile(r"jobs:[ \t]*(?:#.*)?")
JOB_KEY = re.compile(r"  ([A-Za-z0-9_.-]+):[ \t]*(?:#.*)?")
JOB_LEVEL_KEY = re.compile(r"    ([A-Za-z0-9_.-]+):(?:[ \t].*)?")
EXPECTED_COMMANDS = {
    "doc-check": (
        "python tools/check_doc.py",
        "python tools/check_ci_evidence.py",
        "python tools/check_reference_evidence.py",
        "python tools/check_release_evidence.py",
    ),
    "fuzz": (
        "cargo build --release -p verilite-tests --bin fuzz",
        "target/release/fuzz --seconds 60",
    ),
    "golden": (
        'python -m unittest discover -s tools -p "test_*.py"',
        "python tools/check_golden.py",
        "python tools/check_waveform.py",
        "cargo test -p verilite-tests --test t4_05_golden",
    ),
    "licenses": (
        "EmbarkStudios/cargo-deny-action",
        "licenses bans sources advisories",
        "python tools/check_compliance.py",
    ),
    "test": (
        "cargo fmt --all --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo build --workspace",
        "cargo test --workspace",
    ),
}


class CIEvidenceError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise CIEvidenceError(message)


def read_bytes(path):
    try:
        return path.read_bytes()
    except OSError as exc:
        raise CIEvidenceError(f"cannot read {path}: {exc}") from exc


def read_json(path):
    try:
        return json.loads(read_bytes(path).decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise CIEvidenceError(f"{path} is not valid UTF-8 JSON: {exc}") from exc


def digest(data):
    return hashlib.sha256(data).hexdigest()


def workflow_structure(root, relative=WORKFLOW):
    label = relative.as_posix()
    try:
        text = read_bytes(root / relative).decode("utf-8")
    except UnicodeDecodeError as exc:
        raise CIEvidenceError(f"{label} is not valid UTF-8 at byte {exc.start}") from exc
    top = []
    blocks = []
    in_jobs = False
    for number, line in enumerate(text.replace("\r\n", "\n").split("\n"), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        indent = len(line) - len(line.lstrip())
        if indent == 0:
            match = TOP_KEY.fullmatch(line.rstrip())
            require(match is not None, f"{label}:{number} is not a top-level key")
            top.append(match.group(1))
            in_jobs = JOBS_KEY.fullmatch(line.rstrip()) is not None
            continue
        if not in_jobs:
            continue
        if indent == 2:
            match = JOB_KEY.fullmatch(line)
            require(match is not None, f"{label}:{number} is not a job key inside the jobs block")
            blocks.append((match.group(1), []))
        else:
            require(indent >= 4, f"{label}:{number} has an unexpected indentation inside the jobs block")
            require(blocks, f"{label}:{number} appears inside the jobs block before any job key")
            blocks[-1][1].append(line)
    return top, blocks


def workflow_jobs(root):
    return [name for name, _ in workflow_structure(root)[1]]


def check_structure(label, top, blocks):
    require("on" in top, f"{label} declares no on: trigger")
    require(blocks, f"{label} declares no job")
    for job, lines in blocks:
        keys = set()
        for line in lines:
            if len(line) - len(line.lstrip()) == 4:
                match = JOB_LEVEL_KEY.fullmatch(line)
                if match is not None:
                    keys.add(match.group(1))
        require("runs-on" in keys, f"{label} job {job} declares no runs-on")
        require("steps" in keys, f"{label} job {job} declares no steps")


def check_workflow(root, expected_jobs):
    top, blocks = workflow_structure(root)
    check_structure(WORKFLOW_POSIX, top, blocks)
    jobs = [name for name, _ in blocks]
    require(
        len(jobs) == len(set(jobs)) and set(jobs) == set(expected_jobs),
        f"{WORKFLOW_POSIX} job set differs from the expected five jobs: {sorted(jobs)}",
    )
    for name, lines in blocks:
        body = "\n".join(lines)
        for command in EXPECTED_COMMANDS[name]:
            require(command in body, f"{WORKFLOW_POSIX} job {name} does not run {command!r}")


def workflow_files(root):
    try:
        names = sorted(
            path.name
            for path in (root / WORKFLOW_DIR).iterdir()
            if path.is_file() and path.suffix in (".yml", ".yaml")
        )
    except OSError as exc:
        raise CIEvidenceError(f"cannot read {WORKFLOW_DIR_POSIX}: {exc}") from exc
    require(names, f"{WORKFLOW_DIR_POSIX} holds no workflow file")
    return [WORKFLOW_DIR / name for name in names]


def check_workflow_files(root):
    for relative in workflow_files(root):
        if relative == WORKFLOW:
            continue
        top, blocks = workflow_structure(root, relative)
        check_structure(relative.as_posix(), top, blocks)


def checksum_entries(root):
    raw = read_bytes(root / EVIDENCE / SUMS)
    require(b"\r" not in raw, f"{EVIDENCE_POSIX}/{SUMS} must use LF line endings")
    try:
        text = raw.decode("ascii")
    except UnicodeDecodeError as exc:
        raise CIEvidenceError(f"{EVIDENCE_POSIX}/{SUMS} is not ASCII at byte {exc.start}") from exc
    entries = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line:
            continue
        match = SHA_LINE.fullmatch(line)
        require(match is not None, f"{EVIDENCE_POSIX}/{SUMS}:{number} has an invalid sha256sum record")
        expected, _mode, name = match.groups()
        path = PurePosixPath(name)
        require(
            not path.is_absolute()
            and ".." not in path.parts
            and "\\" not in name
            and path.parts[:2] == PurePosixPath(EVIDENCE_POSIX).parts,
            f"unsafe evidence path: {name}",
        )
        require(name not in entries, f"{EVIDENCE_POSIX}/{SUMS}:{number} repeats {name}")
        entries[name] = expected
    require(entries, f"{EVIDENCE_POSIX}/{SUMS} is empty")
    return entries


def check_logs(path, expected_jobs):
    try:
        with zipfile.ZipFile(path) as archive:
            require(archive.testzip() is None, f"{path}: log archive has a CRC mismatch")
            names = archive.namelist()
            require(len(names) == len(set(names)), f"{path}: log archive repeats a member")
            for name in names:
                member = PurePosixPath(name)
                require(
                    not member.is_absolute() and ".." not in member.parts and "\\" not in name,
                    f"{path}: unsafe log member {name}",
                )
            for info in archive.infolist():
                content = archive.read(info)
                require(
                    not any(
                        line.lstrip().lower().startswith((b"##[error]", b"::error"))
                        for line in content.splitlines()
                    ),
                    f"{path}: failure marker in log member {info.filename}",
                )
            summaries = [PurePosixPath(name) for name in names if "/" not in name]
            jobs = []
            for summary in summaries:
                match = LOG_SUMMARY.fullmatch(summary.name)
                require(match is not None, f"{path}: unexpected top-level log {summary}")
                require(archive.read(summary.as_posix()).strip(), f"{path}: empty job log {summary}")
                jobs.append(match.group(1))
            require(
                len(jobs) == len(set(jobs)) and set(jobs) == set(expected_jobs),
                f"{path}: job log set differs from manifest",
            )
    except (zipfile.BadZipFile, zipfile.LargeZipFile, RuntimeError, NotImplementedError, OSError) as exc:
        raise CIEvidenceError(f"{path}: invalid log archive: {exc}") from exc


def check_summary(path, run, expected_jobs):
    summary = read_json(path)
    require(isinstance(summary, dict), f"{path} must contain an object")
    require(str(summary.get("databaseId")) == run["run_id"], f"{path}: run ID differs from manifest")
    require(summary.get("headSha") == run["commit"], f"{path}: commit differs from manifest")
    require(summary.get("status") == "completed", f"{path}: run is not completed")
    require(summary.get("conclusion") == "success", f"{path}: run is not successful")
    url = summary.get("url")
    require(isinstance(url, str) and url.endswith(f"/actions/runs/{run['run_id']}"), f"{path}: run URL differs from manifest")
    jobs = summary.get("jobs")
    require(isinstance(jobs, list), f"{path}: jobs must be an array")
    names = []
    for job in jobs:
        require(isinstance(job, dict), f"{path}: job must be an object")
        require(isinstance(job.get("name"), str), f"{path}: job name must be a string")
        require(job.get("status") == "completed", f"{path}: job {job.get('name')} is not completed")
        require(job.get("conclusion") == "success", f"{path}: job {job.get('name')} is not successful")
        names.append(job.get("name"))
    require(
        len(names) == len(set(names)) and set(names) == set(expected_jobs),
        f"{path}: job conclusions do not cover the expected five jobs",
    )


def validate(root=ROOT):
    manifest = read_json(root / EVIDENCE / MANIFEST)
    require(isinstance(manifest, dict), f"{EVIDENCE_POSIX}/{MANIFEST} must contain an object")
    require(manifest.get("schema_version") == 1, "manifest schema_version must be 1")
    require(manifest.get("project") == "Verilite", "manifest project must be Verilite")
    require(manifest.get("repository") == "TangCan/Verilite", "manifest repository must be TangCan/Verilite")
    expected_jobs = manifest.get("expected_jobs")
    require(isinstance(expected_jobs, list) and tuple(expected_jobs) == EXPECTED_JOBS, "manifest expected_jobs differs from the five-job CI workflow")
    check_workflow(root, expected_jobs)
    check_workflow_files(root)
    runs = manifest.get("runs")
    require(isinstance(runs, list) and runs, "manifest runs must be a non-empty array")
    require(type(manifest.get("run_count")) is int and manifest["run_count"] == len(runs), "manifest run_count differs from runs")
    require(len(runs) >= MIN_RUN_COUNT, f"manifest must retain at least {MIN_RUN_COUNT} CI runs")

    expected_names = {f"{EVIDENCE_POSIX}/{MANIFEST}"}
    seen_ids = set()
    seen_directories = set()
    for run in runs:
        require(isinstance(run, dict), "manifest run must be an object")
        run_id = run.get("run_id")
        commit = run.get("commit")
        directory = run.get("directory")
        require(isinstance(run_id, str) and RUN_ID.fullmatch(run_id), "manifest run_id must be numeric")
        require(run_id not in seen_ids, f"manifest repeats run {run_id}")
        seen_ids.add(run_id)
        require(isinstance(commit, str) and COMMIT.fullmatch(commit), f"run {run_id} has an invalid commit SHA")
        require(directory == f"{run_id}-{commit[:7]}", f"run {run_id} directory does not bind its commit")
        require(directory not in seen_directories, f"manifest repeats directory {directory}")
        seen_directories.add(directory)
        hashes = run.get("sha256")
        require(isinstance(hashes, dict) and set(hashes) == set(FILES), f"run {run_id} must hash exactly {list(FILES)}")
        run_root = root / EVIDENCE / directory
        for name in FILES:
            relative = f"{EVIDENCE_POSIX}/{directory}/{name}"
            expected_names.add(relative)
            expected = hashes[name]
            require(isinstance(expected, str) and re.fullmatch(r"[0-9a-f]{64}", expected), f"run {run_id} has an invalid SHA-256 for {name}")
            actual = digest(read_bytes(run_root / name))
            require(actual == expected, f"SHA-256 mismatch for {relative}")
        raw = read_json(run_root / "run.json")
        require(isinstance(raw, dict), f"run {run_id} run.json must contain an object")
        require(raw.get("status") == "completed", f"run {run_id} run.json is not completed")
        require(raw.get("conclusion") == "success", f"run {run_id} run.json is not successful")
        raw_id = raw.get("databaseId", raw.get("id"))
        raw_url = raw.get("url")
        require(
            str(raw_id) == run_id
            or (raw_id is None and isinstance(raw_url, str) and raw_url.endswith(f"/actions/runs/{run_id}")),
            f"run {run_id} run.json ID differs from manifest",
        )
        require(raw.get("headSha", raw.get("head_sha")) == commit, f"run {run_id} run.json commit differs from manifest")
        check_summary(run_root / "summary.json", run, expected_jobs)
        check_logs(run_root / "logs.zip", expected_jobs)

    entries = checksum_entries(root)
    require(set(entries) == expected_names, f"{EVIDENCE_POSIX}/{SUMS} coverage differs from manifest runs")
    for name, expected in entries.items():
        actual = digest(read_bytes(root / name))
        require(actual == expected, f"SHA-256 mismatch for {name}")
    try:
        actual_names = {
            path.relative_to(root).as_posix()
            for path in (root / EVIDENCE).rglob("*")
            if path.is_file()
        }
    except OSError as exc:
        raise CIEvidenceError(f"cannot enumerate {EVIDENCE_POSIX}: {exc}") from exc
    require(
        actual_names == set(entries) | {f"{EVIDENCE_POSIX}/{SUMS}"},
        f"{EVIDENCE_POSIX} contains files outside the manifest coverage",
    )


def main():
    try:
        validate(ROOT)
    except CIEvidenceError as exc:
        print(f"FAIL: {exc}")
        return 1
    print("PASS: CI manifest, run records, five successful jobs, log archives and SHA-256 sums are consistent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
