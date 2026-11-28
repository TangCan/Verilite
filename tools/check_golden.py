#!/usr/bin/env python3
"""Compile every Icarus testbench and compare its output with the committed golden."""

import difflib
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WAVEFORM = ROOT / "verilite-tests" / "fixtures" / "waveform"
VERILOG = ROOT / "verilite-tests" / "fixtures" / "verilog"
TIMEOUT_SECONDS = 120

CASES = [
    ("counter4", "counter4.v", "counter4.golden.txt", []),
    (
        "T4_05_behavior",
        "T4_05_behavior.v",
        "T4_05_behavior.golden.txt",
        [],
    ),
    (
        "V1_half_adder",
        "V1_half_adder_tb.v",
        "V1_half_adder.golden.txt",
        [VERILOG / "V1_half_adder.v"],
    ),
    (
        "V2_ripple_adder",
        "V2_ripple_adder_tb.v",
        "V2_ripple_adder.golden.txt",
        [VERILOG / "V2_ripple_adder.v"],
    ),
    (
        "V3_counter4",
        "V3_counter4_tb.v",
        "V3_counter4.golden.txt",
        [VERILOG / "V3_counter4.v"],
    ),
    (
        "V4_shift8",
        "V4_shift8_tb.v",
        "V4_shift8.golden.txt",
        [VERILOG / "V4_shift8.v"],
    ),
    (
        "V5_two_level",
        "V5_two_level_tb.v",
        "V5_two_level.golden.txt",
        [VERILOG / "V5_two_level.v"],
    ),
]


def normalized(text):
    lines = []
    for raw in text.splitlines():
        line = raw.split("#", 1)[0].strip()
        if line:
            lines.append(" ".join(line.split()))
    return lines


def input_paths():
    paths = []
    for _, testbench, golden, sources in CASES:
        paths.extend((WAVEFORM / testbench, WAVEFORM / golden, *sources))
    return paths


def run(command):
    try:
        return subprocess.run(
            command, capture_output=True, text=True, errors="replace", timeout=TIMEOUT_SECONDS
        )
    except subprocess.TimeoutExpired:
        return None
    except OSError as error:
        return subprocess.CompletedProcess(command, 127, "", str(error))


def lossy_output():
    for stream in (sys.stdout, sys.stderr):
        reconfigure = getattr(stream, "reconfigure", None)
        if reconfigure is not None:
            try:
                reconfigure(errors="replace")
            except (OSError, ValueError):
                pass


def main():
    lossy_output()
    missing_files = [str(path) for path in input_paths() if not path.is_file()]
    if missing_files:
        print("FAIL: missing golden fixture files:", file=sys.stderr)
        for path in missing_files:
            print(path, file=sys.stderr)
        return 1

    iverilog = shutil.which("iverilog")
    vvp = shutil.which("vvp")
    missing = [name for name, path in (("iverilog", iverilog), ("vvp", vvp)) if not path]
    if missing:
        print("FAIL: missing " + ", ".join(missing), file=sys.stderr)
        return 2

    failures = 0
    try:
        temporary = tempfile.TemporaryDirectory(prefix="verilite-golden-")
    except OSError as error:
        print(f"FAIL: cannot create golden temporary directory: {error}", file=sys.stderr)
        return 1
    with temporary as tmp:
        for name, testbench, golden, sources in CASES:
            executable = Path(tmp) / f"{name}.vvp"
            command = [iverilog, "-g2012", "-o", str(executable)]
            command.extend(str(path) for path in sources)
            command.append(str(WAVEFORM / testbench))
            compiled = run(command)
            if compiled is None:
                failures += 1
                print(f"FAIL: {name}: iverilog timed out after {TIMEOUT_SECONDS}s", file=sys.stderr)
                continue
            if compiled.returncode:
                failures += 1
                print(f"FAIL: {name}: iverilog exited {compiled.returncode}", file=sys.stderr)
                print(compiled.stdout + compiled.stderr, file=sys.stderr)
                continue

            executed = run([vvp, str(executable)])
            if executed is None:
                failures += 1
                print(f"FAIL: {name}: vvp timed out after {TIMEOUT_SECONDS}s", file=sys.stderr)
                continue
            if executed.returncode:
                failures += 1
                print(f"FAIL: {name}: vvp exited {executed.returncode}", file=sys.stderr)
                print(executed.stdout + executed.stderr, file=sys.stderr)
                continue

            actual = normalized(executed.stdout)
            try:
                expected = normalized((WAVEFORM / golden).read_text(encoding="utf-8-sig"))
            except (OSError, UnicodeError) as error:
                failures += 1
                print(f"FAIL: {name}: cannot read golden table {golden}: {error}", file=sys.stderr)
                continue
            if not expected:
                failures += 1
                print(f"FAIL: {name}: empty golden table", file=sys.stderr)
            elif actual != expected:
                failures += 1
                print(f"FAIL: {name}: Icarus output differs from {golden}", file=sys.stderr)
                print(
                    "\n".join(
                        difflib.unified_diff(
                            expected,
                            actual,
                            fromfile=golden,
                            tofile="vvp",
                            lineterm="",
                        )
                    ),
                    file=sys.stderr,
                )
            else:
                print(f"PASS: {name} ({len(actual)} samples)")

    if failures:
        print(f"FAIL: {failures} golden case(s)", file=sys.stderr)
        return 1
    print(f"PASS: all {len(CASES)} Icarus golden cases")
    return 0


if __name__ == "__main__":
    sys.exit(main())
