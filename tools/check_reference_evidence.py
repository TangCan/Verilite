#!/usr/bin/env python3
"""Verify that archived reference-machine evidence matches its SHA-256 lists."""

import hashlib
import re
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = Path("evidence/reference")
REFERENCE_POSIX = REFERENCE.as_posix()
SUMS = "SHA256SUMS.txt"
SHA_LINE = re.compile(r"([0-9a-f]{64}) ([ *])(.+)")


class ReferenceEvidenceError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ReferenceEvidenceError(message)


def read_bytes(path):
    try:
        return path.read_bytes()
    except OSError as exc:
        raise ReferenceEvidenceError(f"cannot read {path}: {exc}") from exc


def digest(data):
    return hashlib.sha256(data).hexdigest()


def checksum_entries(list_path, root):
    relative = list_path.relative_to(root).as_posix()
    raw = read_bytes(list_path)
    require(b"\r" not in raw, f"{relative} must use LF line endings")
    try:
        text = raw.decode("ascii")
    except UnicodeDecodeError as exc:
        raise ReferenceEvidenceError(f"{relative} is not ASCII at byte {exc.start}") from exc
    entries = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line:
            continue
        match = SHA_LINE.fullmatch(line)
        require(match is not None, f"{relative}:{number} has an invalid sha256sum record")
        expected, _mode, name = match.groups()
        path = PurePosixPath(name)
        require(
            not path.is_absolute()
            and ".." not in path.parts
            and "\\" not in name
            and path.parts,
            f"{relative}:{number} has an unsafe evidence path: {name}",
        )
        require(name not in entries, f"{relative}:{number} repeats {name}")
        entries[name] = expected
    require(entries, f"{relative} is empty")
    return entries


def validate(root=ROOT):
    base = root / REFERENCE
    require(base.is_dir(), f"{REFERENCE_POSIX} is missing")
    lists = sorted(path for path in base.rglob(SUMS) if path.is_file())
    require(lists, f"{REFERENCE_POSIX} holds no {SUMS}")
    covered = {}
    for list_path in lists:
        relative = list_path.relative_to(root).as_posix()
        for name, expected in checksum_entries(list_path, root).items():
            target = list_path.parent / name
            require(target.is_file(), f"{relative} lists {name} which is missing")
            target_relative = target.relative_to(root).as_posix()
            require(
                target_relative not in covered,
                f"{target_relative} is covered by both {covered.get(target_relative)} and {relative}",
            )
            actual = digest(read_bytes(target))
            require(actual == expected, f"SHA-256 mismatch for {target_relative}")
            covered[target_relative] = relative
    try:
        present = {
            path.relative_to(root).as_posix()
            for path in base.rglob("*")
            if path.is_file()
        }
    except OSError as exc:
        raise ReferenceEvidenceError(f"cannot enumerate {REFERENCE_POSIX}: {exc}") from exc
    listed = {path.relative_to(root).as_posix() for path in lists}
    uncovered = sorted(present - set(covered) - listed)
    require(
        not uncovered,
        f"{REFERENCE_POSIX} holds files outside every {SUMS}: {', '.join(uncovered)}",
    )
    return len(lists), len(covered)


def main():
    try:
        lists, files = validate(ROOT)
    except ReferenceEvidenceError as exc:
        print(f"FAIL: {exc}")
        return 1
    print(f"PASS: {lists} reference archives, {files} files, every SHA-256 sum matches")
    return 0


if __name__ == "__main__":
    sys.exit(main())
