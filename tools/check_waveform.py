#!/usr/bin/env python3
"""Compare Icarus VCD and Verilite VCD/CSV at the committed golden sample ticks."""

import argparse
import csv
import difflib
import io
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WAVEFORM = ROOT / "verilite-tests" / "fixtures" / "waveform"
TESTBENCH = WAVEFORM / "T4_05_behavior.v"
GOLDEN = WAVEFORM / "T4_05_behavior.golden.txt"
VERILITE_VCD = WAVEFORM / "T4_05_behavior.verilite.vcd"
VERILITE_CSV = WAVEFORM / "T4_05_behavior.verilite.csv"
OUTPUTS = ("q", "result")
WIDTH = 4
TIMEOUT_SECONDS = 120
VAR = re.compile(r"^\$var\s+(\S+)\s+(\d+)\s+(\S+)\s+(\S+)(?:\s+\[[^\]]+\])?\s+\$end$")
TIMESCALE = re.compile(r"^\$timescale\s+(\S+)\s+\$end$")
COMMENT_END = re.compile(r"(?:^|\s)\$end$")
REAL_VALUE = re.compile(
    r"[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?"
)


def parse_tick(text, source):
    if not text.isascii() or not text.isdecimal():
        raise ValueError(f"invalid {source} tick {text!r}")
    return int(text)


def golden_samples():
    samples = []
    previous_tick = None
    for raw in read_utf8(GOLDEN, "golden table").splitlines():
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        fields = line.split()
        tick = parse_tick(fields[0], "golden")
        if previous_tick is not None and tick < previous_tick:
            raise ValueError(f"golden tick {tick} precedes tick {previous_tick}")
        previous_tick = tick
        values = {}
        for field in fields[1:]:
            name, separator, value = field.partition("=")
            if not separator:
                raise ValueError(f"golden tick {tick} field {field!r} is missing '='")
            if name in values:
                raise ValueError(f"golden tick {tick} repeats signal {name}")
            values[name] = value
        if set(values) != set(OUTPUTS):
            raise ValueError(f"golden tick {tick} signal set is incomplete")
        samples.append((tick, values))
    if not samples or any(len(value) != WIDTH for _, row in samples for value in row.values()):
        raise ValueError("golden table is empty or has an invalid width")
    return samples


def missing_inputs(require_icarus_source):
    paths = [GOLDEN, VERILITE_VCD, VERILITE_CSV]
    if require_icarus_source:
        paths.append(TESTBENCH)
    return [str(path) for path in paths if not path.is_file()]


def report_missing_inputs(paths):
    print("FAIL: missing waveform checker input files:", file=sys.stderr)
    for path in paths:
        print(path, file=sys.stderr)


def validate_value(value):
    value = value.lower()
    if not value or any(ch not in "01xz" for ch in value):
        raise ValueError(f"invalid VCD value {value!r}")
    return value


def normalize_value(value, width):
    value = validate_value(value)
    if len(value) > width:
        raise ValueError(f"VCD value {value!r} exceeds width {width}")
    return value.rjust(width, value[0] if value[0] in "xz" else "0")


def record_change(changes, name, tick, value, source):
    history = changes[name]
    if history and tick < history[-1][0]:
        raise ValueError(
            f"{source} signal {name} tick {tick} precedes tick {history[-1][0]}"
        )
    history.append((tick, value))


def read_utf8(path, label):
    try:
        return path.read_text(encoding="utf-8")
    except UnicodeDecodeError as error:
        raise ValueError(
            f"{label} {path} is not valid UTF-8 at byte {error.start} ({error.reason})"
        ) from None
    except OSError as error:
        raise ValueError(f"{label} {path} cannot be read: {error.strerror or error}") from None


def parse_vcd(text):
    declarations = {}
    changes = {}
    ids = {}
    real_ids = set()
    string_ids = set()
    timescale = None
    timescale_pending = False
    timescale_end_pending = False
    comment_pending = False
    var_pending = False
    var_tokens = []
    enddefinitions_pending = False
    dump = False
    tick = 0
    previous_tick = None

    def declared(identifier):
        if identifier not in ids:
            raise ValueError(f"VCD value change references undeclared identifier {identifier!r}")
        return ids[identifier]

    for raw in text.splitlines():
        line = raw.strip()
        completed_var = False
        if enddefinitions_pending:
            if not line:
                continue
            if line != "$end":
                raise ValueError("VCD $enddefinitions is missing $end")
            enddefinitions_pending = False
            dump = True
            continue
        if timescale_end_pending:
            if not line:
                continue
            if line != "$end":
                raise ValueError("VCD timescale is missing $end")
            timescale_end_pending = False
            continue
        if comment_pending:
            if COMMENT_END.search(line):
                comment_pending = False
            continue
        if line == "$comment" or re.match(r"^\$comment(?:\s|$)", line):
            comment_pending = not COMMENT_END.search(line)
            continue
        if var_pending:
            if not line:
                continue
            fields = line.split()
            if "$end" in fields:
                if fields[-1] != "$end" or fields.count("$end") != 1:
                    raise ValueError(
                        f"invalid VCD variable declaration {' '.join(var_tokens + fields)!r}"
                    )
                var_tokens.extend(fields[:-1])
                line = "$var " + " ".join(var_tokens) + " $end"
                var_tokens = []
                var_pending = False
                completed_var = True
            else:
                var_tokens.extend(fields)
                continue
        if timescale_pending:
            if not line:
                continue
            if line == "$end":
                raise ValueError("VCD timescale is missing a value")
            fields = line.split()
            if len(fields) == 2 and fields[1] == "$end":
                timescale = fields[0]
            else:
                timescale = line
                timescale_end_pending = True
            timescale_pending = False
            continue
        if line == "$timescale":
            if dump:
                raise ValueError("VCD timescale declaration appears after $enddefinitions")
            if timescale is not None:
                raise ValueError("duplicate VCD timescale declaration")
            timescale_pending = True
            continue
        match = TIMESCALE.match(line)
        if match:
            if dump:
                raise ValueError("VCD timescale declaration appears after $enddefinitions")
            if timescale is not None:
                raise ValueError("duplicate VCD timescale declaration")
            timescale = match.group(1)
            continue
        match = VAR.match(line)
        if match:
            if dump:
                raise ValueError("VCD variable declaration appears after $enddefinitions")
            kind = match.group(1)
            width = int(match.group(2))
            identifier = match.group(3)
            if identifier in ids:
                raise ValueError(f"duplicate VCD identifier {identifier!r}")
            if kind == "real":
                real_ids.add(identifier)
            if kind == "string":
                string_ids.add(identifier)
            name = match.group(4).rsplit(".", 1)[-1]
            if name not in OUTPUTS:
                ids[identifier] = None
                continue
            if kind in ("string", "real"):
                raise ValueError(f"VCD output signal {name} has unsupported type {kind!r}")
            if name in declarations:
                raise ValueError(f"duplicate VCD signal {name}")
            declarations[name] = width
            changes[name] = []
            ids[identifier] = name
            continue
        if completed_var:
            raise ValueError(f"invalid VCD variable declaration {line!r}")
        if re.match(r"^\$var(?:\s|$)", line):
            if dump:
                raise ValueError("VCD variable declaration appears after $enddefinitions")
            fields = line.split()
            if "$end" in fields:
                raise ValueError(f"invalid VCD variable declaration {line!r}")
            var_pending = True
            var_tokens = fields[1:]
            continue
        if line == "$enddefinitions":
            if dump:
                raise ValueError("duplicate VCD $enddefinitions marker")
            enddefinitions_pending = True
            continue
        if line.split() == ["$enddefinitions", "$end"]:
            if dump:
                raise ValueError("duplicate VCD $enddefinitions marker")
            dump = True
            continue
        if not dump:
            if re.match(r"^(?:b[01xzXZ]*(?:\s+\S+)*|s\S*\s+\S+|r\S+\s+\S+|[01xzXZ]\S*)$", line):
                raise ValueError("VCD value change appears before $enddefinitions")
            continue
        if (
            not line
            or line in ("$dumpvars", "$dumpall", "$dumpoff", "$dumpon", "$end")
            or re.fullmatch(r"\$(?:dumpvars|dumpall|dumpoff|dumpon)\s+\$end", line)
        ):
            continue
        if line.startswith("#"):
            tick = parse_tick(line[1:], "VCD")
            if previous_tick is not None and tick < previous_tick:
                raise ValueError(f"VCD tick {tick} precedes tick {previous_tick}")
            previous_tick = tick
        elif line.startswith("b"):
            payload = line[1:]
            fields = payload.split()
            if len(fields) != 2 or not payload or payload[0].isspace():
                raise ValueError(f"invalid VCD vector value change {line!r}")
            value, identifier = fields
            name = declared(identifier)
            if identifier in real_ids:
                raise ValueError(
                    f"VCD real signal {identifier!r} has non-real value change {line!r}"
                )
            if identifier in string_ids:
                raise ValueError(
                    f"VCD string signal {identifier!r} has non-string value change {line!r}"
                )
            if name is None:
                validate_value(value)
            else:
                record_change(
                    changes, name, tick, normalize_value(value, declarations[name]), "VCD"
                )
        elif line.startswith("s"):
            fields = line[1:].rsplit(None, 1)
            if len(fields) != 2 or not fields[0]:
                raise ValueError(f"invalid VCD string value change {line!r}")
            declared(fields[1])
            if fields[1] not in string_ids:
                raise ValueError(
                    f"VCD string value change references non-string identifier {fields[1]!r}"
                )
            continue
        elif line.startswith("r"):
            fields = line[1:].rsplit(None, 1)
            if len(fields) != 2 or not fields[0]:
                raise ValueError(f"invalid VCD real value change {line!r}")
            if not REAL_VALUE.fullmatch(fields[0]):
                raise ValueError(f"invalid VCD real value {fields[0]!r}")
            declared(fields[1])
            if fields[1] in string_ids:
                raise ValueError(
                    f"VCD string signal {fields[1]!r} has non-string value change {line!r}"
                )
            if fields[1] not in real_ids:
                raise ValueError(
                    f"VCD real value change references non-real identifier {fields[1]!r}"
                )
            continue
        else:
            name = declared(line[1:])
            if line[1:] in real_ids:
                raise ValueError(
                    f"VCD real signal {line[1:]!r} has non-real value change {line!r}"
                )
            if line[1:] in string_ids:
                raise ValueError(
                    f"VCD string signal {line[1:]!r} has non-string value change {line!r}"
                )
            if name is None:
                validate_value(line[0])
            else:
                record_change(
                    changes, name, tick, normalize_value(line[0], declarations[name]), "VCD"
                )
    if var_pending:
        raise ValueError("VCD variable declaration is missing $end")
    if comment_pending:
        raise ValueError("VCD comment is missing $end")
    if enddefinitions_pending:
        raise ValueError("VCD $enddefinitions is missing $end")
    if timescale_end_pending:
        raise ValueError("VCD timescale is missing $end")
    if timescale != "1ns":
        raise ValueError(f"expected 1ns timescale, got {timescale!r}")
    for name in OUTPUTS:
        if declarations.get(name) != WIDTH or not changes.get(name):
            raise ValueError(f"VCD signal {name} is missing, empty, or not {WIDTH} bits")
    return declarations, changes


def parse_csv(text):
    changes = {name: [] for name in OUTPUTS}
    rows = csv.DictReader(io.StringIO(text))
    if rows.fieldnames != ["tick", "cycle", "signal", "value"]:
        raise ValueError(f"unexpected CSV header {rows.fieldnames!r}")
    for row in rows:
        if None in row:
            raise ValueError(f"CSV row has unexpected extra fields: {row[None]}")
        if any(row.get(field) is None for field in ("tick", "cycle", "signal", "value")):
            raise ValueError(f"CSV row is incomplete: {row}")
        name = row["signal"]
        tick = parse_tick(row["tick"], "CSV")
        if row["cycle"]:
            raise ValueError("T4_05_behavior has no primary clock; CSV cycle must be empty")
        value = validate_value(row["value"])
        if name not in changes:
            continue
        record_change(changes, name, tick, normalize_value(value, WIDTH), "CSV")
    for name in OUTPUTS:
        if not changes[name]:
            raise ValueError(f"CSV signal {name} is empty")
    return changes


def sample(changes, tick):
    value = "x" * WIDTH
    found = False
    for at, candidate in changes:
        if at > tick:
            break
        value = candidate
        found = True
    if not found:
        raise ValueError(f"no value at or before tick {tick}")
    return value


def compare_with_golden(label, changes):
    errors = []
    for tick, expected in golden_samples():
        for name in OUTPUTS:
            actual = sample(changes[name], tick)
            if actual != expected[name]:
                errors.append(f"{label} {name} tick {tick}: expected {expected[name]}, got {actual}")
    return errors


def compare_verilite(vcd_changes, csv_changes):
    errors = []
    for name in OUTPUTS:
        if vcd_changes[name] != csv_changes[name]:
            diff = "\n".join(
                difflib.unified_diff(
                    [f"{tick} {value}" for tick, value in vcd_changes[name]],
                    [f"{tick} {value}" for tick, value in csv_changes[name]],
                    fromfile=f"VCD {name}",
                    tofile=f"CSV {name}",
                    lineterm="",
                )
            )
            errors.append(diff)
    return errors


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


def run_icarus():
    lossy_output()
    missing_input = missing_inputs(True)
    if missing_input:
        report_missing_inputs(missing_input)
        return 1
    iverilog = shutil.which("iverilog")
    vvp = shutil.which("vvp")
    missing = [name for name, path in (("iverilog", iverilog), ("vvp", vvp)) if not path]
    if missing:
        print("FAIL: missing " + ", ".join(missing), file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory(prefix="verilite-waveform-") as tmp:
        executable = Path(tmp) / "t405_behavior.vvp"
        vcd = Path(tmp) / "t405_behavior.icarus.vcd"
        compiled = run([iverilog, "-g2012", "-o", str(executable), str(TESTBENCH)])
        if compiled is None:
            print(f"FAIL: iverilog timed out after {TIMEOUT_SECONDS}s", file=sys.stderr)
            return 1
        if compiled.returncode:
            print(f"FAIL: iverilog exited {compiled.returncode}", file=sys.stderr)
            print(compiled.stdout + compiled.stderr, file=sys.stderr)
            return 1
        executed = run([vvp, str(executable), "+dump_vcd", f"+vcd={vcd}"])
        if executed is None:
            print(f"FAIL: vvp timed out after {TIMEOUT_SECONDS}s", file=sys.stderr)
            return 1
        if executed.returncode:
            print(f"FAIL: vvp exited {executed.returncode}", file=sys.stderr)
            print(executed.stdout + executed.stderr, file=sys.stderr)
            return 1
        if not vcd.is_file():
            print("FAIL: Icarus did not create the requested VCD", file=sys.stderr)
            return 1
        try:
            _, changes = parse_vcd(read_utf8(vcd, "Icarus VCD"))
            errors = compare_with_golden("Icarus VCD", changes)
        except (OSError, ValueError) as error:
            print(f"FAIL: {error}", file=sys.stderr)
            return 1
        if errors:
            print("\n".join(errors), file=sys.stderr)
            return 1
    print("PASS: Icarus VCD matches the golden samples")
    return 0


def main():
    lossy_output()
    parser = argparse.ArgumentParser()
    parser.add_argument("--verilite-only", action="store_true")
    args = parser.parse_args()
    missing_input = missing_inputs(not args.verilite_only)
    if missing_input:
        report_missing_inputs(missing_input)
        return 1
    try:
        _, vcd_changes = parse_vcd(read_utf8(VERILITE_VCD, "Verilite VCD"))
        csv_changes = parse_csv(read_utf8(VERILITE_CSV, "Verilite CSV"))
        errors = compare_with_golden("Verilite VCD", vcd_changes)
        errors += compare_with_golden("Verilite CSV", csv_changes)
        errors += compare_verilite(vcd_changes, csv_changes)
    except csv.Error as error:
        print(f"FAIL: cannot parse Verilite CSV: {error}", file=sys.stderr)
        return 1
    except (OSError, ValueError) as error:
        print(f"FAIL: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("PASS: Verilite VCD/CSV match the golden samples and each other")
    if args.verilite_only:
        return 0
    return run_icarus()


if __name__ == "__main__":
    sys.exit(main())
