#!/usr/bin/env python3
"""Verify that archived compliance evidence still matches its declared inputs."""

import csv
import hashlib
import io
import json
import re
import subprocess
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
EVIDENCE = Path("evidence/compliance")
EVIDENCE_POSIX = EVIDENCE.as_posix()
MANIFEST = "manifest.json"
SUMS = "SHA256SUMS.txt"
INPUTS = {"Cargo.toml", "Cargo.lock", "deny.toml"}
INPUT_NORMALIZATION = "CRLF normalized to LF before SHA-256"
GIT_TIMEOUT_SECONDS = 20
SHA_LINE = re.compile(r"([0-9a-f]{64}) ([ *])(.+)")
COMMIT = re.compile(r"[0-9a-f]{40}")


class ComplianceError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ComplianceError(message)


def read_bytes(path):
    try:
        return path.read_bytes()
    except OSError as exc:
        raise ComplianceError(f"cannot read {path}: {exc}") from exc


def digest(data, normalize=False):
    if normalize:
        data = data.replace(b"\r\n", b"\n")
    return hashlib.sha256(data).hexdigest()


def git_blob(root, commit, name):
    try:
        result = subprocess.run(
            ["git", "show", f"{commit}:{name}"],
            cwd=root,
            capture_output=True,
            timeout=GIT_TIMEOUT_SECONDS,
        )
    except FileNotFoundError as exc:
        raise ComplianceError(f"git is unavailable: {exc}") from exc
    except subprocess.TimeoutExpired as exc:
        raise ComplianceError(f"git timed out after {GIT_TIMEOUT_SECONDS}s") from exc
    except OSError as exc:
        raise ComplianceError(f"git failed to start: {exc}") from exc
    require(result.returncode == 0, f"cannot read {name} from source commit {commit}: {result.stderr.decode('utf-8', 'replace').strip()}")
    return result.stdout


def hash_map(manifest, key):
    value = manifest.get(key)
    require(isinstance(value, dict), f"manifest {key} must be an object")
    for name, expected in value.items():
        require(isinstance(name, str) and name, f"manifest {key} contains an invalid path")
        require(isinstance(expected, str) and re.fullmatch(r"[0-9a-f]{64}", expected), f"manifest {key} has an invalid SHA-256 for {name}")
    return value


def evidence_path(name):
    path = PurePosixPath(name)
    require(not path.is_absolute() and ".." not in path.parts and "\\" not in name, f"unsafe evidence path: {name}")
    require(len(path.parts) == 3 and path.parts[:2] == PurePosixPath(EVIDENCE_POSIX).parts, f"evidence path escapes {EVIDENCE_POSIX}: {name}")
    return path


def checksum_entries(root):
    raw = read_bytes(root / EVIDENCE / SUMS)
    require(b"\r" not in raw, f"{EVIDENCE_POSIX}/{SUMS} must use LF line endings")
    try:
        text = raw.decode("ascii")
    except UnicodeDecodeError as exc:
        raise ComplianceError(f"{EVIDENCE_POSIX}/{SUMS} is not ASCII at byte {exc.start}") from exc
    entries = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line:
            continue
        match = SHA_LINE.fullmatch(line)
        require(match is not None, f"{EVIDENCE_POSIX}/{SUMS}:{number} has an invalid sha256sum record")
        expected, _mode, name = match.groups()
        evidence_path(name)
        require(name not in entries, f"{EVIDENCE_POSIX}/{SUMS}:{number} repeats {name}")
        entries[name] = expected
    require(entries, f"{EVIDENCE_POSIX}/{SUMS} is empty")
    return entries


def check_inventory(root, name, manifest):
    raw = read_bytes(root / EVIDENCE / name)
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ComplianceError(f"{EVIDENCE_POSIX}/{name} is not valid UTF-8 at byte {exc.start}") from exc
    rows = list(csv.reader(io.StringIO(text), delimiter="\t"))
    require(rows and rows[0] and rows[0][0] == "crate", f"{EVIDENCE_POSIX}/{name} must start with a crate column")
    header, data = rows[0], rows[1:]
    width = len(header)
    require(width > 1, f"{EVIDENCE_POSIX}/{name} has no license expression columns")
    require(width - 1 == manifest["license_expression_column_count"], f"{EVIDENCE_POSIX}/{name} license column count differs from manifest")
    require(len(data) == manifest["third_party_package_count"], f"{EVIDENCE_POSIX}/{name} package count differs from manifest")
    names = set()
    for number, row in enumerate(data, 2):
        require(len(row) == width, f"{EVIDENCE_POSIX}/{name}:{number} has {len(row)} columns, expected {width}")
        require(row[0] and row[0] not in names, f"{EVIDENCE_POSIX}/{name}:{number} has an empty or duplicate crate")
        require(all(cell in ("", "X") for cell in row[1:]), f"{EVIDENCE_POSIX}/{name}:{number} has an invalid license marker")
        require("X" in row[1:], f"{EVIDENCE_POSIX}/{name}:{number} has no license expression")
        names.add(row[0])


def validate(root=ROOT):
    manifest_path = root / EVIDENCE / MANIFEST
    try:
        manifest = json.loads(read_bytes(manifest_path).decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ComplianceError(f"{EVIDENCE_POSIX}/{MANIFEST} is not valid UTF-8 JSON: {exc}") from exc
    require(isinstance(manifest, dict), f"{EVIDENCE_POSIX}/{MANIFEST} must contain an object")
    require(manifest.get("schema_version") == 1, "manifest schema_version must be 1")
    require(manifest.get("project") == "Verilite", "manifest project must be Verilite")
    require(manifest.get("input_hash_normalization") == INPUT_NORMALIZATION, f"manifest input_hash_normalization must be {INPUT_NORMALIZATION!r}")
    commit = manifest.get("source_commit")
    require(isinstance(commit, str) and COMMIT.fullmatch(commit), "manifest source_commit must be a full commit SHA")
    tool = manifest.get("tool")
    require(isinstance(tool, dict) and tool.get("name") == "cargo-deny", "manifest tool must identify cargo-deny")
    require(isinstance(tool.get("version"), str) and tool["version"], "manifest tool version is missing")

    inputs = hash_map(manifest, "inputs_sha256")
    outputs = hash_map(manifest, "outputs_sha256")
    require(set(inputs) == INPUTS, f"manifest inputs_sha256 must contain exactly {sorted(INPUTS)}")
    require(len(outputs) == 2 and {Path(name).suffix for name in outputs} == {".txt", ".tsv"}, "manifest outputs_sha256 must contain one .txt report and one .tsv inventory")
    for name in outputs:
        require(Path(name).name == name, f"manifest output path must be a filename: {name}")

    for name, expected in inputs.items():
        current = digest(read_bytes(root / name), normalize=True)
        require(current == expected, f"input hash mismatch for {name}: manifest={expected} current={current}")
        committed = digest(git_blob(root, commit, name), normalize=True)
        require(committed == expected, f"source commit hash mismatch for {name}: manifest={expected} commit={committed}")

    for name, expected in outputs.items():
        actual = digest(read_bytes(root / EVIDENCE / name))
        require(actual == expected, f"output hash mismatch for {EVIDENCE_POSIX}/{name}: manifest={expected} current={actual}")

    result = manifest.get("result")
    require(isinstance(result, dict), "manifest result must be an object")
    for key in ("advisories", "bans", "licenses", "sources"):
        require(result.get(key) == "ok", f"manifest result.{key} must be ok")
    require(result.get("unmatched_license_allowances") == 0, "manifest unmatched_license_allowances must be 0")
    require(type(result.get("third_party_package_count")) is int and result["third_party_package_count"] > 0, "manifest third_party_package_count must be a positive integer")
    require(type(result.get("license_expression_column_count")) is int and result["license_expression_column_count"] > 0, "manifest license_expression_column_count must be a positive integer")

    inventory = next(name for name in outputs if name.endswith(".tsv"))
    report = next(name for name in outputs if name.endswith(".txt"))
    check_inventory(root, inventory, result)
    try:
        report_text = read_bytes(root / EVIDENCE / report).decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ComplianceError(f"{EVIDENCE_POSIX}/{report} is not valid UTF-8 at byte {exc.start}") from exc
    require("advisories ok, bans ok, licenses ok, sources ok" in report_text, f"{EVIDENCE_POSIX}/{report} does not record four successful cargo-deny checks")

    entries = checksum_entries(root)
    expected_names = {f"{EVIDENCE_POSIX}/{name}" for name in outputs} | {f"{EVIDENCE_POSIX}/{MANIFEST}"}
    require(set(entries) == expected_names, f"{EVIDENCE_POSIX}/{SUMS} coverage differs from manifest outputs: missing={sorted(expected_names - set(entries))} extra={sorted(set(entries) - expected_names)}")
    for name, expected in entries.items():
        actual = digest(read_bytes(root / name))
        require(actual == expected, f"SHA-256 mismatch for {name}: listed={expected} current={actual}")


def main():
    try:
        validate(ROOT)
    except ComplianceError as exc:
        print(f"FAIL: {exc}")
        return 1
    print("PASS: compliance manifest, source inputs, outputs, SHA256SUMS and inventory are consistent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
