#!/usr/bin/env python3
"""Verify the archived release checksum lists and their declared package names.

The published packages are deliberately not distributed inside the repository,
so their digests cannot be recomputed here; this gate covers the list itself:
record format, safe top-level package names, the sign-off page that declares
them, and the absence of any other file under evidence/release.
"""

import re
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent.parent
RELEASE = Path("evidence/release")
RELEASE_POSIX = RELEASE.as_posix()
SIGNOFF = Path("docs/closeout/08-archive-and-signoff.md")
SUMS = "SHA256SUMS.txt"
SHA_LINE = re.compile(r"([0-9a-f]{64}) ([ *])(.+)")


class ReleaseEvidenceError(Exception):
    pass


def require(condition, message):
    if not condition:
        raise ReleaseEvidenceError(message)


def read_bytes(path):
    try:
        return path.read_bytes()
    except OSError as exc:
        raise ReleaseEvidenceError(f"cannot read {path}: {exc}") from exc


def read_text(path):
    try:
        return path.read_bytes().decode("utf-8")
    except (OSError, UnicodeDecodeError) as exc:
        raise ReleaseEvidenceError(f"cannot read {path}: {exc}") from exc


def checksum_entries(list_path, root):
    relative = list_path.relative_to(root).as_posix()
    raw = read_bytes(list_path)
    require(b"\r" not in raw, f"{relative} must use LF line endings")
    try:
        text = raw.decode("ascii")
    except UnicodeDecodeError as exc:
        raise ReleaseEvidenceError(f"{relative} is not ASCII at byte {exc.start}") from exc
    entries = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line:
            continue
        match = SHA_LINE.fullmatch(line)
        require(match is not None, f"{relative}:{number} has an invalid sha256sum record")
        expected, _mode, name = match.groups()
        path = PurePosixPath(name)
        require(
            not path.is_absolute() and ".." not in path.parts and "\\" not in name and path.parts,
            f"{relative}:{number} has an unsafe package path: {name}",
        )
        require(name not in entries, f"{relative}:{number} repeats {name}")
        entries[name] = expected
    require(entries, f"{relative} is empty")
    return entries


def validate(root=ROOT):
    base = root / RELEASE
    require(base.is_dir(), f"{RELEASE_POSIX} is missing")
    lists = sorted(path for path in base.rglob(SUMS) if path.is_file())
    require(lists, f"{RELEASE_POSIX} holds no {SUMS}")
    signoff = root / SIGNOFF
    require(signoff.is_file(), f"{SIGNOFF.as_posix()} is missing")
    signoff_text = read_text(signoff)
    declared = 0
    for list_path in lists:
        relative = list_path.relative_to(root).as_posix()
        for name in checksum_entries(list_path, root):
            path = PurePosixPath(name)
            require(
                len(path.parts) == 1 and path.suffix == ".zip",
                f"{relative} lists {name} which is not a top-level package archive",
            )
            require(
                name in signoff_text,
                f"{relative} lists {name} which {SIGNOFF.as_posix()} does not declare",
            )
            declared += 1
    try:
        present = {
            path.relative_to(root).as_posix()
            for path in base.rglob("*")
            if path.is_file()
        }
    except OSError as exc:
        raise ReleaseEvidenceError(f"cannot enumerate {RELEASE_POSIX}: {exc}") from exc
    extra = sorted(present - {path.relative_to(root).as_posix() for path in lists})
    require(
        not extra,
        f"{RELEASE_POSIX} holds files other than {SUMS}: {', '.join(extra)}",
    )
    return len(lists), declared


def main():
    try:
        lists, declared = validate(ROOT)
    except ReleaseEvidenceError as exc:
        print(f"FAIL: {exc}")
        return 1
    print(f"PASS: {lists} release checksum lists, {declared} declared packages")
    return 0


if __name__ == "__main__":
    sys.exit(main())
