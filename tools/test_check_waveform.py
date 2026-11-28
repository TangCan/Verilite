#!/usr/bin/env python3
"""Regression tests for the independent waveform checker."""

import csv
import io
import subprocess
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import check_waveform as checker


def icarus_style_vcd():
    return """$timescale 1ns $end
$scope module t405_behavior_tb $end
$var reg 32 % sample $end
$var wire 1 ! clock_in $end
$var wire 4 ~ q [3:0] $end
$var wire 4 " result [3:0] $end
$var string 1024 # dump_path $end
$upscope $end
$enddefinitions $end
$dumpvars
#0
b00000000000000000000000000000000 %
0!
bxxxx ~
bxxxx "
shello #
#1
b00000000000000000000000000000001 %
1!
b1001 ~
b0100 "
$end
"""


def minimal_csv(cycle=""):
    return (
        "tick,cycle,signal,value\n"
        f"0,{cycle},q,xxxx\n"
        f"0,{cycle},result,xxxx\n"
    )


class WaveformCheckerTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="verilite-waveform-test-")
        self.addCleanup(self.temporary.cleanup)

    def test_committed_verilite_waveforms_match_golden_and_each_other(self):
        _, vcd = checker.parse_vcd(checker.VERILITE_VCD.read_text(encoding="utf-8"))
        csv = checker.parse_csv(checker.VERILITE_CSV.read_text(encoding="utf-8"))
        self.assertEqual(checker.compare_with_golden("Verilite VCD", vcd), [])
        self.assertEqual(checker.compare_with_golden("Verilite CSV", csv), [])
        self.assertEqual(checker.compare_verilite(vcd, csv), [])

    def test_icarus_style_declarations_ignore_unrelated_testbench_signals(self):
        declarations, changes = checker.parse_vcd(icarus_style_vcd())
        self.assertEqual(declarations, {"q": 4, "result": 4})
        self.assertEqual(changes["q"], [(0, "xxxx"), (1, "1001")])
        self.assertEqual(changes["result"], [(0, "xxxx"), (1, "0100")])

    def test_multiline_icarus_header_is_accepted(self):
        vcd = icarus_style_vcd().replace(
            "$timescale 1ns $end",
            "$date\nFri Nov 27 17:04:41 2026\n$end\n"
            "$version\nIcarus Verilog\n$end\n"
            "$timescale\n1ns\n$end",
            1,
        )
        declarations, changes = checker.parse_vcd(
            vcd.replace(
                "$enddefinitions $end\n",
                "$enddefinitions $end\n$comment Show the parameter values. $end\n"
                "$dumpall\n$end\n",
                1,
            )
        )
        self.assertEqual(declarations, {"q": 4, "result": 4})
        self.assertEqual(changes["q"], [(0, "xxxx"), (1, "1001")])
        self.assertEqual(changes["result"], [(0, "xxxx"), (1, "0100")])

    def test_vcd_accepts_split_variable_declarations(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        expected = checker.parse_vcd(committed)
        variants = (
            committed.replace(
                "$var wire 4 ! q $end",
                "$var\nwire\n4\n!\nq\n$end",
                1,
            ),
            committed.replace(
                "$var wire 4 ! q $end",
                "$var wire\n4 ! q $end",
                1,
            ),
        )
        for vcd in variants:
            self.assertEqual(checker.parse_vcd(vcd), expected)

        path = Path(self.temporary.name) / "split-var.vcd"
        path.write_text(variants[0], encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

        unterminated = committed.replace(
            "$var wire 4 ! q $end", "$var\nwire\n4\n!\nq", 1
        ).split('$var wire 4 " result', 1)[0]
        with self.assertRaisesRegex(
            ValueError, "VCD variable declaration is missing \\$end"
        ):
            checker.parse_vcd(unterminated)

        path.write_text(unterminated, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: VCD variable declaration is missing $end", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_accepts_horizontal_whitespace_after_split_variable_opener(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        expected = checker.parse_vcd(committed)
        variants = (
            committed.replace(
                "$var wire 4 ! q $end",
                "$var\twire\n4 ! q $end",
                1,
            ),
            committed.replace(
                "$var wire 4 ! q $end",
                "$var\t\nwire\n4\n!\nq\n$end",
                1,
            ),
        )
        for vcd in variants:
            self.assertEqual(checker.parse_vcd(vcd), expected)

        path = Path(self.temporary.name) / "split-var-tab.vcd"
        path.write_text(variants[0], encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

    def test_vcd_accepts_blank_line_in_split_timescale(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        split = committed.replace(
            "$timescale 1ns $end", "$timescale\n\n1ns\n$end", 1
        )
        expected = checker.parse_vcd(committed)
        self.assertEqual(checker.parse_vcd(split), expected)

        path = Path(self.temporary.name) / "split-timescale.vcd"
        path.write_text(split, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

    def test_vcd_requires_end_for_split_timescale(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        same_line_end = committed.replace(
            "$timescale 1ns $end", "$timescale\n1ns $end", 1
        )
        expected = checker.parse_vcd(committed)
        self.assertEqual(checker.parse_vcd(same_line_end), expected)

        path = Path(self.temporary.name) / "split-timescale-end.vcd"
        path.write_text(same_line_end, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

        unterminated = committed.replace(
            "$timescale 1ns $end", "$timescale\n1ns\n", 1
        )
        with self.assertRaisesRegex(ValueError, "VCD timescale is missing \\$end"):
            checker.parse_vcd(unterminated)

        interrupted = committed.replace(
            "$timescale 1ns $end", "$timescale\n1ns\n$scope", 1
        )
        with self.assertRaisesRegex(ValueError, "VCD timescale is missing \\$end"):
            checker.parse_vcd(interrupted)

        path.write_text(unterminated, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: VCD timescale is missing $end", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_rejects_duplicate_timescale_declarations(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        for first in ("1ns", "1ps"):
            duplicate = committed.replace(
                "$timescale 1ns $end",
                f"$timescale {first} $end\n$timescale 1ns $end",
                1,
            )
            with self.assertRaisesRegex(ValueError, "duplicate VCD timescale declaration"):
                checker.parse_vcd(duplicate)

        split_duplicate = committed.replace(
            "$timescale 1ns $end",
            "$timescale\n1ps\n$end\n$timescale 1ns $end",
            1,
        )
        with self.assertRaisesRegex(ValueError, "duplicate VCD timescale declaration"):
            checker.parse_vcd(split_duplicate)

        path = Path(self.temporary.name) / "duplicate-timescale.vcd"
        path.write_text(split_duplicate, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: duplicate VCD timescale declaration", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_accepts_split_enddefinitions_marker(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        split = committed.replace(
            "$enddefinitions $end\n", "$enddefinitions\n\n$end\n", 1
        )
        expected = checker.parse_vcd(committed)
        self.assertEqual(checker.parse_vcd(split), expected)

        path = Path(self.temporary.name) / "split-enddefinitions.vcd"
        path.write_text(split, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())

        unterminated = split.replace("$enddefinitions\n\n$end\n", "$enddefinitions\n", 1)
        with self.assertRaisesRegex(ValueError, "VCD \\$enddefinitions is missing \\$end"):
            checker.parse_vcd(unterminated)

        path.write_text(
            split.replace("$enddefinitions\n\n$end\n", "$enddefinitions\n$dumpvars\n", 1),
            encoding="utf-8",
            newline="\n",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: VCD $enddefinitions is missing $end", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_accepts_horizontal_whitespace_in_enddefinitions_marker(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        spaced = committed.replace(
            "$enddefinitions $end", "$enddefinitions \t  $end", 1
        )
        expected = checker.parse_vcd(committed)
        self.assertEqual(checker.parse_vcd(spaced), expected)

        path = Path(self.temporary.name) / "spaced-enddefinitions.vcd"
        path.write_text(spaced, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

    def test_vcd_accepts_horizontal_whitespace_in_comment_opener(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        expected = checker.parse_vcd(committed)
        variants = (
            committed.replace(
                "$dumpvars\n",
                "$dumpvars\n$comment\tprobe payload $end\n",
                1,
            ),
            committed.replace(
                "$dumpvars\n",
                "$dumpvars\n$comment\tprobe payload\n$end\n",
                1,
            ),
        )
        for vcd in variants:
            self.assertEqual(checker.parse_vcd(vcd), expected)

        path = Path(self.temporary.name) / "tabbed-comment.vcd"
        path.write_text(variants[0], encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

    def test_multiline_vcd_comments_are_ignored(self):
        vcd = icarus_style_vcd().replace(
            "$dumpvars\n",
            "$dumpvars\n$comment\nb0000 ~\n#99\ncomment payload $end\n",
            1,
        )
        declarations, changes = checker.parse_vcd(vcd)
        self.assertEqual(declarations, {"q": 4, "result": 4})
        self.assertEqual(changes["q"], [(0, "xxxx"), (1, "1001")])
        self.assertEqual(changes["result"], [(0, "xxxx"), (1, "0100")])

        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        path = Path(self.temporary.name) / "multiline-comment.vcd"
        path.write_text(
            committed.replace(
                "$dumpvars\n",
                "$dumpvars\n$comment\nb0000 !\n#99\ncomment payload $end\n",
                1,
            ),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())

        unterminated = vcd.replace(
            "#99\ncomment payload $end\n", "#99\ncomment payload\n", 1
        ).removesuffix("$end\n")
        with self.assertRaisesRegex(ValueError, "VCD comment is missing \\$end"):
            checker.parse_vcd(unterminated)

        path.write_text(
            committed.replace(
                "$dumpvars\n", "$dumpvars\n$comment\ncomment payload\n", 1
            ).removesuffix("$end\n"),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: VCD comment is missing $end", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_dump_control_directives_are_accepted(self):
        vcd = icarus_style_vcd().replace(
            "$dumpvars\n", "$dumpvars\n$dumpoff\n$dumpon\n", 1
        )
        declarations, changes = checker.parse_vcd(vcd)
        self.assertEqual(declarations, {"q": 4, "result": 4})
        self.assertEqual(changes["q"], [(0, "xxxx"), (1, "1001")])
        self.assertEqual(changes["result"], [(0, "xxxx"), (1, "0100")])

        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        vcd_for_main = committed.replace(
            "$dumpvars\n", "$dumpvars\n$dumpoff\n$dumpon\n", 1
        )
        path = Path(self.temporary.name) / "dump-control.vcd"
        path.write_text(vcd_for_main, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())

        unknown = vcd.replace("$dumpon\n", "$dumpunknown\n", 1)
        with self.assertRaisesRegex(
            ValueError, "VCD value change references undeclared identifier 'dumpunknown'"
        ):
            checker.parse_vcd(unknown)

        path.write_text(
            committed.replace("$dumpvars\n", "$dumpvars\n$dumpunknown\n", 1),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change references undeclared identifier 'dumpunknown'",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_accepts_inline_end_markers_after_dump_directives(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        expected = checker.parse_vcd(committed)
        directives = ("$dumpvars", "$dumpall", "$dumpoff", "$dumpon")
        for directive in directives:
            for whitespace in (" ", "\t"):
                vcd = committed.replace(
                    "$dumpvars\n", f"{directive}{whitespace}$end\n$dumpvars\n", 1
                )
                self.assertEqual(checker.parse_vcd(vcd), expected)

        vcd_for_main = committed.replace(
            "$dumpvars\n",
            "".join(f"{directive} $end\n" for directive in directives) + "$dumpvars\n",
            1,
        )
        path = Path(self.temporary.name) / "dump-directives-end.vcd"
        path.write_text(vcd_for_main, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())
        self.assertEqual(stderr.getvalue(), "")

        unknown = committed.replace("$dumpvars\n", "$dumpunknown $end\n$dumpvars\n", 1)
        with self.assertRaisesRegex(
            ValueError,
            "VCD value change references undeclared identifier 'dumpunknown \\$end'",
        ):
            checker.parse_vcd(unknown)

    def test_short_vector_values_use_vcd_extension_rules(self):
        self.assertEqual(checker.normalize_value("10", 4), "0010")
        self.assertEqual(checker.normalize_value("1", 4), "0001")
        self.assertEqual(checker.normalize_value("X", 4), "xxxx")
        self.assertEqual(checker.normalize_value("z", 4), "zzzz")
        with self.assertRaisesRegex(ValueError, "invalid VCD value"):
            checker.normalize_value("10u", 4)
        with self.assertRaisesRegex(ValueError, "exceeds width"):
            checker.normalize_value("10000", 4)

    def test_vcd_rejects_malformed_vector_value_changes(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        for row in ("b0000", "b 0000 !", "b0000 ! extra"):
            with self.subTest(row=row):
                text = committed.replace("$dumpvars\n", f"$dumpvars\n{row}\n", 1)
                with self.assertRaises(ValueError) as caught:
                    checker.parse_vcd(text)
                self.assertEqual(
                    str(caught.exception), f"invalid VCD vector value change {row!r}"
                )

        declaration_stage = committed.replace(
            "$enddefinitions $end\n", "b0000\n$enddefinitions $end\n", 1
        )
        with self.assertRaisesRegex(
            ValueError, "VCD value change appears before \\$enddefinitions"
        ):
            checker.parse_vcd(declaration_stage)

        path = Path(self.temporary.name) / "malformed-vector.vcd"
        path.write_text(
            committed.replace("$dumpvars\n", "$dumpvars\nb0000\n", 1),
            encoding="utf-8",
            newline="\n",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: invalid VCD vector value change 'b0000'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_rejects_declaration_stage_vector_with_excess_fields(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        row = "b0000 ! extra more"
        text = committed.replace("$enddefinitions $end\n", f"{row}\n$enddefinitions $end\n", 1)
        with self.assertRaisesRegex(
            ValueError, "VCD value change appears before \\$enddefinitions"
        ):
            checker.parse_vcd(text)

        path = Path(self.temporary.name) / "declaration-vector.vcd"
        path.write_text(text, encoding="utf-8", newline="\n")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change appears before $enddefinitions",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_rejects_wrong_timescale_and_duplicate_outputs(self):
        with self.assertRaisesRegex(ValueError, "expected 1ns timescale"):
            checker.parse_vcd(icarus_style_vcd().replace("1ns", "1ps", 1))
        duplicate = icarus_style_vcd().replace(
            '$var wire 4 " result [3:0] $end',
            "$var wire 4 & q [3:0] $end\n$var wire 4 \" result [3:0] $end",
        )
        with self.assertRaisesRegex(ValueError, "duplicate VCD signal q"):
            checker.parse_vcd(duplicate)

    def test_vcd_rejects_non_vector_output_types(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        for kind in ("string", "real"):
            with self.subTest(kind=kind):
                vcd = committed.replace(
                    "$var wire 4 ! q $end", f"$var {kind} 4 ! q $end", 1
                )
                with self.assertRaisesRegex(
                    ValueError,
                    rf"VCD output signal q has unsupported type '{kind}'",
                ):
                    checker.parse_vcd(vcd)

                path = Path(self.temporary.name) / f"{kind}-output.vcd"
                path.write_text(vcd, encoding="utf-8")
                with patch.object(checker, "VERILITE_VCD", path):
                    with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                        with redirect_stderr(io.StringIO()) as stderr:
                            self.assertEqual(checker.main(), 1)
                self.assertIn(
                    f"FAIL: VCD output signal q has unsupported type '{kind}'",
                    stderr.getvalue(),
                )
                self.assertNotIn("Traceback", stderr.getvalue())

    def test_duplicate_vcd_identifiers_are_rejected(self):
        vcd = checker.VERILITE_VCD.read_text(encoding="utf-8").replace(
            "$var wire 4 ! q $end\n",
            "$var wire 1 ! alias $end\n$var wire 4 ! q $end\n",
            1,
        )
        with self.assertRaisesRegex(ValueError, "duplicate VCD identifier '!'"):
            checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "duplicate-identifier.vcd"
        path.write_text(vcd, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: duplicate VCD identifier '!'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_declarations_after_enddefinitions_are_rejected(self):
        vcd = checker.VERILITE_VCD.read_text(encoding="utf-8").replace(
            "$enddefinitions $end\n",
            "$enddefinitions $end\n$var wire 1 $ alias $end\n",
            1,
        )
        with self.assertRaisesRegex(
            ValueError, r"VCD variable declaration appears after \$enddefinitions"
        ):
            checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "late-declaration.vcd"
        path.write_text(vcd, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD variable declaration appears after $enddefinitions", stderr.getvalue()
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_value_changes_before_enddefinitions_are_rejected(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        for row in ("b0000 !", "1!", "shello $", "s !"):
            with self.subTest(row=row):
                vcd = committed.replace(
                    "$enddefinitions $end\n", f"{row}\n$enddefinitions $end\n", 1
                )
                with self.assertRaisesRegex(
                    ValueError, r"VCD value change appears before \$enddefinitions"
                ):
                    checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "early-value-change.vcd"
        path.write_text(
            committed.replace(
                "$enddefinitions $end\n", "shello $\n$enddefinitions $end\n", 1
            ),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change appears before $enddefinitions",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_real_value_changes_before_enddefinitions_are_rejected(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        vcd = committed.replace(
            "$enddefinitions $end\n",
            "$var real 1 % real_sample $end\n"
            "r1.5 %\n"
            "$enddefinitions $end\n",
            1,
        )
        with self.assertRaisesRegex(
            ValueError, r"VCD value change appears before \$enddefinitions"
        ):
            checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "early-real-value-change.vcd"
        path.write_text(vcd, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change appears before $enddefinitions",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_duplicate_vcd_enddefinitions_marker_is_rejected(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        for row in ("$enddefinitions $end\n$enddefinitions $end", "$enddefinitions $end\n$dumpvars\n$enddefinitions $end"):
            with self.subTest(row=row):
                vcd = committed.replace("$enddefinitions $end\n", row + "\n", 1)
                with self.assertRaisesRegex(ValueError, "duplicate VCD \\$enddefinitions marker"):
                    checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "duplicate-enddefinitions.vcd"
        path.write_text(
            committed.replace(
                "$enddefinitions $end\n", "$enddefinitions $end\n$enddefinitions $end\n", 1
            ),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: duplicate VCD $enddefinitions marker", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_timescales_after_enddefinitions_are_rejected(self):
        vcd = checker.VERILITE_VCD.read_text(encoding="utf-8").replace(
            "$enddefinitions $end\n",
            "$enddefinitions $end\n$timescale 1ns $end\n",
            1,
        )
        with self.assertRaisesRegex(
            ValueError, r"VCD timescale declaration appears after \$enddefinitions"
        ):
            checker.parse_vcd(vcd)

        path = Path(self.temporary.name) / "late-timescale.vcd"
        path.write_text(vcd, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD timescale declaration appears after $enddefinitions", stderr.getvalue()
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_csv_rejects_cycles_and_missing_outputs(self):
        with self.assertRaisesRegex(ValueError, "cycle must be empty"):
            checker.parse_csv(minimal_csv("0"))
        with self.assertRaisesRegex(ValueError, "CSV signal result is empty"):
            checker.parse_csv("tick,cycle,signal,value\n0,,q,xxxx\n")
        with self.assertRaisesRegex(ValueError, "unexpected CSV header"):
            checker.parse_csv("tick,signal,value\n0,q,xxxx\n")

    def test_change_point_drift_is_reported(self):
        _, vcd = checker.parse_vcd(checker.VERILITE_VCD.read_text(encoding="utf-8"))
        csv = checker.parse_csv(checker.VERILITE_CSV.read_text(encoding="utf-8"))
        csv["result"][0] = (0, "0000")
        diff = "\n".join(checker.compare_verilite(vcd, csv))
        self.assertIn("VCD result", diff)
        self.assertIn("CSV result", diff)

    def test_non_monotonic_signal_changes_are_rejected(self):
        vcd = """$timescale 1ns $end
$scope module tb $end
$var wire 4 ! q [3:0] $end
$var wire 4 " result [3:0] $end
$upscope $end
$enddefinitions $end
$dumpvars
#0
b0000 !
b0000 "
#2
b0001 !
#1
b0010 !
$end
"""
        with self.assertRaisesRegex(ValueError, "VCD tick 1 precedes tick 2"):
            checker.parse_vcd(vcd)

        csv = (
            "tick,cycle,signal,value\n"
            "0,,q,0000\n"
            "0,,result,0000\n"
            "2,,result,0001\n"
            "1,,result,0010\n"
        )
        with self.assertRaisesRegex(ValueError, "CSV signal result tick 1 precedes tick 2"):
            checker.parse_csv(csv)

        committed_vcd = checker.VERILITE_VCD.read_text(encoding="utf-8")
        old_tail = "#16\nb1010 !\n$end\n"
        new_tail = "#17\nb0000 \"\n#16\nb1010 !\nb1000 \"\n$end\n"
        self.assertEqual(committed_vcd.count(old_tail), 1)
        vcd_path = Path(self.temporary.name) / "non-monotonic.vcd"
        csv_path = Path(self.temporary.name) / "non-monotonic.csv"
        vcd_path.write_text(committed_vcd.replace(old_tail, new_tail), encoding="utf-8")
        csv_path.write_text(
            checker.VERILITE_CSV.read_text(encoding="utf-8")
            + "17,,result,0000\n16,,result,1000\n",
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", vcd_path), patch.object(
            checker, "VERILITE_CSV", csv_path
        ), patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
            with redirect_stderr(io.StringIO()) as stderr:
                self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD tick 16 precedes tick 17",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_global_vcd_time_regression_is_rejected(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        vcd = committed.replace(
            '$var wire 4 " result $end\n',
            '$var wire 4 " result $end\n$var wire 1 $ clock $end\n',
            1,
        ).replace(
            "#16\nb1010 !\n$end\n",
            "#16\nb1010 !\n#17\n0$\n#16\n$end\n",
            1,
        )
        with self.assertRaisesRegex(ValueError, "VCD tick 16 precedes tick 17"):
            checker.parse_vcd(vcd)

        repeated_tick = committed.replace(
            "#16\nb1010 !\n$end\n", "#16\n#16\nb1010 !\n$end\n", 1
        )
        checker.parse_vcd(repeated_tick)

        path = Path(self.temporary.name) / "global-time-regression.vcd"
        path.write_text(vcd, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: VCD tick 16 precedes tick 17", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_sample_before_the_first_change_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "no value at or before tick 0"):
            checker.sample([(1, "0000")], 0)

    def test_csv_rejects_rows_with_missing_fields(self):
        with self.assertRaisesRegex(ValueError, "CSV row is incomplete"):
            checker.parse_csv("tick,cycle,signal,value\n0,,q\n")

    def test_csv_rejects_rows_with_extra_fields(self):
        csv = (
            "tick,cycle,signal,value\n"
            "0,,q,xxxx,unexpected\n"
            "0,,result,0000\n"
        )
        with self.assertRaisesRegex(
            ValueError, r"CSV row has unexpected extra fields: \['unexpected'\]"
        ):
            checker.parse_csv(csv)

        path = Path(self.temporary.name) / "extra-columns.csv"
        path.write_text(csv, encoding="utf-8")
        with patch.object(checker, "VERILITE_CSV", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: CSV row has unexpected extra fields", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_unrelated_csv_rows_are_structurally_validated(self):
        committed = checker.VERILITE_CSV.read_text(encoding="utf-8")
        checker.parse_csv(committed + "0,,unrelated,0000\n")
        cases = (
            ("not_a_tick,,unrelated,0000\n", "invalid CSV tick 'not_a_tick'"),
            ("0,0,unrelated,0000\n", "cycle must be empty"),
            ("0,,unrelated,10u\n", "invalid VCD value '10u'"),
        )
        for row, message in cases:
            with self.subTest(row=row):
                with self.assertRaisesRegex(ValueError, message):
                    checker.parse_csv(committed + row)

        path = Path(self.temporary.name) / "invalid-unrelated-row.csv"
        path.write_text(committed + cases[0][0], encoding="utf-8")
        with patch.object(checker, "VERILITE_CSV", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: invalid CSV tick 'not_a_tick'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_unrelated_vcd_values_are_structurally_validated(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        declared = committed.replace(
            "$var wire 4 ! q $end\n",
            "$var wire 4 ! q $end\n"
            "$var wire 1 $ clock $end\n"
            "$var wire 4 & data $end\n",
            1,
        )
        checker.parse_vcd(declared.replace("#0\n", "#0\n0$\nb1010 &\n", 1))
        cases = (
            ("2$", "invalid VCD value '2'"),
            ("b10u &", "invalid VCD value '10u'"),
        )
        for row, message in cases:
            with self.subTest(row=row):
                with self.assertRaisesRegex(ValueError, message):
                    checker.parse_vcd(declared.replace("#0\n", f"#0\n{row}\n", 1))

        path = Path(self.temporary.name) / "invalid-unrelated-value.vcd"
        path.write_text(declared.replace("#0\n", "#0\n2$\n", 1), encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: invalid VCD value '2'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_string_changes_require_a_value_and_declared_identifier(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "invalid VCD string value change 'stray'"):
            checker.parse_vcd(committed.replace("#0\n", "#0\nstray\n", 1))
        with self.assertRaisesRegex(
            ValueError, "VCD value change references undeclared identifier '\\$'"
        ):
            checker.parse_vcd(committed.replace("#0\n", "#0\nshello $\n", 1))

        path = Path(self.temporary.name) / "undeclared-string-value.vcd"
        path.write_text(committed.replace("#0\n", "#0\nshello $\n", 1), encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change references undeclared identifier '$'",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_string_changes_must_match_string_declarations(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        declared = committed.replace(
            "$enddefinitions $end\n",
            "$var string 1 % text_sample $end\n"
            "$var reg 4 & vector_sample $end\n"
            "$var real 1 # real_sample $end\n"
            "$enddefinitions $end\n",
            1,
        )
        expected_changes = checker.parse_vcd(committed)[1]
        valid = declared.replace("$dumpvars\n", "$dumpvars\nshello world %\n", 1)
        self.assertEqual(checker.parse_vcd(valid)[1], expected_changes)

        for row, message in (
            ("1%", "VCD string signal '%' has non-string value change '1%'"),
            ("b1 %", "VCD string signal '%' has non-string value change 'b1 %'"),
            ("r1.5 %", "VCD string signal '%' has non-string value change 'r1.5 %'"),
            (
                "shello &",
                "VCD string value change references non-string identifier '&'",
            ),
            (
                "shello #",
                "VCD string value change references non-string identifier '#'",
            ),
        ):
            with self.subTest(row=row):
                text = declared.replace("$dumpvars\n", f"$dumpvars\n{row}\n", 1)
                with self.assertRaises(ValueError) as caught:
                    checker.parse_vcd(text)
                self.assertEqual(str(caught.exception), message)

        path = Path(self.temporary.name) / "mismatched-string-change.vcd"
        path.write_text(
            declared.replace("$dumpvars\n", "$dumpvars\nshello &\n", 1),
            encoding="utf-8",
            newline="\n",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD string value change references non-string identifier '&'",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_real_changes_ignore_values_but_validate_structure(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        declared = committed.replace(
            "$enddefinitions $end\n",
            "$var real 1 % real_sample $end\n$enddefinitions $end\n",
            1,
        )
        valid = declared.replace("$dumpvars\n", "$dumpvars\nr1.5 %\n", 1)
        expected_changes = checker.parse_vcd(committed)[1]
        declarations, changes = checker.parse_vcd(valid)
        self.assertEqual(declarations, {"q": 4, "result": 4})
        self.assertEqual(changes, expected_changes)

        with self.assertRaisesRegex(ValueError, "invalid VCD real value change 'rstray'"):
            checker.parse_vcd(declared.replace("$dumpvars\n", "$dumpvars\nrstray\n", 1))
        with self.assertRaisesRegex(
            ValueError, "VCD value change references undeclared identifier '\\$'"
        ):
            checker.parse_vcd(declared.replace("$dumpvars\n", "$dumpvars\nr1.5 $\n", 1))

        path = Path(self.temporary.name) / "real-signal.vcd"
        path.write_text(valid, encoding="utf-8")
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        self.assertIn("PASS: Verilite VCD/CSV match", stdout.getvalue())

        path.write_text(
            declared.replace("$dumpvars\n", "$dumpvars\nr1.5 $\n", 1),
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD value change references undeclared identifier '$'",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_real_value_lexical_validation(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        declared = committed.replace(
            "$enddefinitions $end\n",
            "$var real 1 % real_sample $end\n$enddefinitions $end\n",
            1,
        )
        expected_changes = checker.parse_vcd(committed)[1]
        valid = declared.replace(
            "$dumpvars\n",
            "$dumpvars\n"
            + "".join(f"r{token} %\n" for token in ("1.5", "-2", "+3.25", "1e+06", ".5", "1.")),
            1,
        )
        _, changes = checker.parse_vcd(valid)
        self.assertEqual(changes, expected_changes)

        for token in ("not_real", "1.2.3", "1_000", "1e", "١٫٥"):
            with self.subTest(token=token):
                text = declared.replace("$dumpvars\n", f"$dumpvars\nr{token} %\n", 1)
                with self.assertRaises(ValueError) as caught:
                    checker.parse_vcd(text)
                self.assertEqual(str(caught.exception), f"invalid VCD real value {token!r}")

        path = Path(self.temporary.name) / "invalid-real-value.vcd"
        path.write_text(
            declared.replace("$dumpvars\n", "$dumpvars\nrnot_real %\n", 1),
            encoding="utf-8",
            newline="\n",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: invalid VCD real value 'not_real'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_real_changes_must_match_real_declarations(self):
        committed = checker.VERILITE_VCD.read_text(encoding="utf-8")
        declared = committed.replace(
            "$enddefinitions $end\n",
            "$var real 1 % real_sample $end\n"
            "$var reg 4 & vector_sample $end\n"
            "$enddefinitions $end\n",
            1,
        )
        for row, message in (
            ("1%", "VCD real signal '%' has non-real value change '1%'"),
            ("b1 %", "VCD real signal '%' has non-real value change 'b1 %'"),
            (
                "r1.5 &",
                "VCD real value change references non-real identifier '&'",
            ),
        ):
            with self.subTest(row=row):
                text = declared.replace("$dumpvars\n", f"$dumpvars\n{row}\n", 1)
                with self.assertRaises(ValueError) as caught:
                    checker.parse_vcd(text)
                self.assertEqual(str(caught.exception), message)

        path = Path(self.temporary.name) / "mismatched-real-change.vcd"
        path.write_text(
            declared.replace("$dumpvars\n", "$dumpvars\nb1 %\n", 1),
            encoding="utf-8",
            newline="\n",
        )
        with patch.object(checker, "VERILITE_VCD", path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: VCD real signal '%' has non-real value change 'b1 %'",
            stderr.getvalue(),
        )
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_csv_parser_errors_are_reported_without_a_traceback(self):
        oversized = Path(self.temporary.name) / "oversized.verilite.csv"
        oversized.write_text(
            "tick,cycle,signal,value\n"
            "0,,q," + "x" * (csv.field_size_limit() + 1) + "\n"
            "0,,result,0000\n",
            encoding="utf-8",
        )
        with patch.object(checker, "VERILITE_CSV", oversized):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn(
            "FAIL: cannot parse Verilite CSV: field larger than field limit",
            stderr.getvalue(),
        )

    def test_non_utf8_waveform_inputs_are_named(self):
        broken = Path(self.temporary.name) / "broken-waveform.txt"
        broken.write_bytes(b"\xff\xfe\x00\x00")
        for attribute, label in (
            ("GOLDEN", "golden table"),
            ("VERILITE_VCD", "Verilite VCD"),
            ("VERILITE_CSV", "Verilite CSV"),
        ):
            with self.subTest(attribute=attribute):
                with patch.object(checker, attribute, broken):
                    with patch.object(
                        checker.sys, "argv", ["check_waveform.py", "--verilite-only"]
                    ):
                        with redirect_stderr(io.StringIO()) as stderr:
                            self.assertEqual(checker.main(), 1)
                text = stderr.getvalue()
                self.assertIn(
                    f"FAIL: {label} {broken} is not valid UTF-8 at byte 0",
                    text,
                )
                self.assertNotIn("Traceback", text)

        def fake_run(command, **kwargs):
            if "-o" in command:
                return subprocess.CompletedProcess(command, 0, "", "")
            vcd = Path(next(arg.split("=", 1)[1] for arg in command if arg.startswith("+vcd=")))
            vcd.write_bytes(b"\xff\xfe\x00\x00")
            return subprocess.CompletedProcess(command, 0, "", "")

        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", side_effect=fake_run):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.run_icarus(), 1)
        self.assertIn("FAIL: Icarus VCD", stderr.getvalue())
        self.assertIn("is not valid UTF-8 at byte 0", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_vcd_rejects_changes_for_undeclared_identifiers(self):
        header = (
            "$timescale 1ns $end\n"
            '$scope module tb $end\n'
            '$var wire 4 ! q [3:0] $end\n'
            '$var wire 4 " result [3:0] $end\n'
            "$upscope $end\n"
            "$enddefinitions $end\n"
        )
        for body in ('b0000 #\n', "0#\n"):
            with self.assertRaisesRegex(ValueError, "undeclared identifier"):
                checker.parse_vcd(header + "$dumpvars\n#0\n" + body)

    def test_committed_inputs_exist(self):
        self.assertEqual(checker.missing_inputs(require_icarus_source=True), [])

    def test_missing_icarus_testbench_fails_before_tool_discovery(self):
        missing = Path(self.temporary.name) / "missing.v"
        with patch.object(checker, "TESTBENCH", missing):
            with patch.object(checker.shutil, "which") as which:
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.run_icarus(), 1)
        which.assert_not_called()
        self.assertIn("missing.v", stderr.getvalue())

    def test_main_reports_missing_waveform_input_before_parsing(self):
        missing = Path(self.temporary.name) / "missing.golden.txt"
        with patch.object(checker, "GOLDEN", missing):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with patch.object(checker, "run_icarus") as run_icarus:
                    with redirect_stderr(io.StringIO()) as stderr:
                        self.assertEqual(checker.main(), 1)
        run_icarus.assert_not_called()
        self.assertIn("missing waveform checker input files", stderr.getvalue())

    def test_unusable_golden_table_is_reported_without_a_traceback(self):
        golden = Path(self.temporary.name) / "comment-only.golden.txt"
        golden.write_text("# no samples\n", encoding="utf-8")
        with patch.object(checker, "GOLDEN", golden):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: golden table is empty", stderr.getvalue())

    def test_duplicate_golden_signals_are_rejected(self):
        golden = checker.GOLDEN.read_text(encoding="utf-8").replace(
            "1 q=xxxx result=0100",
            "1 q=1111 q=xxxx result=0100",
            1,
        )
        path = Path(self.temporary.name) / "duplicate-signal.golden.txt"
        path.write_text(golden, encoding="utf-8")
        with patch.object(checker, "GOLDEN", path):
            with self.assertRaisesRegex(ValueError, "golden tick 1 repeats signal q"):
                checker.golden_samples()
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: golden tick 1 repeats signal q", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_non_monotonic_golden_ticks_are_rejected(self):
        committed = checker.GOLDEN.read_text(encoding="utf-8")
        lines = [
            line
            for line in committed.splitlines()
            if line.strip() and not line.lstrip().startswith("#")
        ]
        path = Path(self.temporary.name) / "reversed.golden.txt"
        path.write_text("\n".join(reversed(lines)) + "\n", encoding="utf-8")
        with patch.object(checker, "GOLDEN", path):
            with self.assertRaisesRegex(ValueError, "golden tick 15 precedes tick 16"):
                checker.golden_samples()
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: golden tick 15 precedes tick 16", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

        duplicate_path = Path(self.temporary.name) / "duplicate-tick.golden.txt"
        duplicate_path.write_text(
            "1 q=xxxx result=0100\n1 q=xxxx result=0100\n", encoding="utf-8"
        )
        with patch.object(checker, "GOLDEN", duplicate_path):
            self.assertEqual(len(checker.golden_samples()), 2)

    def test_non_decimal_ticks_are_rejected(self):
        golden = checker.GOLDEN.read_text(encoding="utf-8").replace(
            "16 q=1010", "1_6 q=1010", 1
        )
        golden_path = Path(self.temporary.name) / "underscore-tick.golden.txt"
        golden_path.write_text(golden, encoding="utf-8")
        with patch.object(checker, "GOLDEN", golden_path):
            with self.assertRaisesRegex(ValueError, "invalid golden tick '1_6'"):
                checker.golden_samples()

        vcd = checker.VERILITE_VCD.read_text(encoding="utf-8").replace(
            "#16\n", "#1_6\n", 1
        )
        with self.assertRaisesRegex(ValueError, "invalid VCD tick '1_6'"):
            checker.parse_vcd(vcd)

        csv = checker.VERILITE_CSV.read_text(encoding="utf-8").replace(
            "16,,q,1010", "1_6,,q,1010", 1
        )
        with self.assertRaisesRegex(ValueError, "invalid CSV tick '1_6'"):
            checker.parse_csv(csv)

        csv_path = Path(self.temporary.name) / "underscore-tick.csv"
        csv_path.write_text(csv, encoding="utf-8")
        with patch.object(checker, "VERILITE_CSV", csv_path):
            with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.main(), 1)
        self.assertIn("FAIL: invalid CSV tick '1_6'", stderr.getvalue())
        self.assertNotIn("Traceback", stderr.getvalue())

    def test_generated_vcd_without_declarations_is_reported_without_a_traceback(self):
        def fake_run(command, **kwargs):
            if "-o" in command:
                return subprocess.CompletedProcess(command, 0, "", "")
            vcd = Path(next(arg.split("=", 1)[1] for arg in command if arg.startswith("+vcd=")))
            vcd.write_text("$enddefinitions $end\n#0\n", encoding="utf-8")
            return subprocess.CompletedProcess(command, 0, "", "")

        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", side_effect=fake_run):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.run_icarus(), 1)
        self.assertIn("FAIL:", stderr.getvalue())

    def test_replacement_output_is_written_lossily(self):
        stderr_path = Path(self.temporary.name) / "replacement-stderr.txt"
        failed = subprocess.CompletedProcess([], 1, "\ufffd", "")
        with open(stderr_path, "w", encoding="ascii", errors="strict") as stderr:
            with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
                with patch.object(checker.subprocess, "run", return_value=failed):
                    with patch.object(checker.sys, "stderr", stderr):
                        code = checker.run_icarus()

        self.assertEqual(code, 1)
        self.assertIn("?", stderr_path.read_text(encoding="ascii"))

    def test_missing_icarus_tools_return_two(self):
        with patch.object(checker.shutil, "which", return_value=None):
            with redirect_stderr(io.StringIO()) as stderr:
                self.assertEqual(checker.run_icarus(), 2)
        self.assertIn("missing iverilog, vvp", stderr.getvalue())

    def test_icarus_compile_timeout_returns_one(self):
        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(
                checker.subprocess,
                "run",
                side_effect=subprocess.TimeoutExpired("iverilog", checker.TIMEOUT_SECONDS),
            ):
                with redirect_stderr(io.StringIO()) as stderr:
                    self.assertEqual(checker.run_icarus(), 1)
        self.assertIn("iverilog timed out", stderr.getvalue())

    def test_icarus_launch_oserrors_are_named_failures(self):
        completed = subprocess.CompletedProcess([], 0, "", "")
        denied = PermissionError("simulated launch denial")
        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", side_effect=denied):
                with redirect_stderr(io.StringIO()) as compile_stderr:
                    self.assertEqual(checker.run_icarus(), 1)
            with patch.object(checker.subprocess, "run", side_effect=[completed, denied]):
                with redirect_stderr(io.StringIO()) as run_stderr:
                    self.assertEqual(checker.run_icarus(), 1)
        self.assertIn("FAIL: iverilog exited 127", compile_stderr.getvalue())
        self.assertIn("simulated launch denial", compile_stderr.getvalue())
        self.assertIn("FAIL: vvp exited 127", run_stderr.getvalue())
        self.assertIn("simulated launch denial", run_stderr.getvalue())

    def test_subprocess_output_uses_replacement_decoding(self):
        calls = []

        def fake_run(command, **kwargs):
            calls.append(kwargs)
            return subprocess.CompletedProcess(command, 0, "", "")

        with patch.object(checker.subprocess, "run", side_effect=fake_run):
            result = checker.run(["iverilog", "-o", "T4_05_behavior", "T4_05_behavior_tb.v"])

        self.assertEqual(result.returncode, 0)
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0]["errors"], "replace")

    def test_verilite_only_main_does_not_invoke_icarus(self):
        with patch.object(checker.sys, "argv", ["check_waveform.py", "--verilite-only"]):
            with patch.object(checker, "run_icarus") as run_icarus:
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.main(), 0)
        run_icarus.assert_not_called()
        self.assertIn("PASS: Verilite VCD/CSV", stdout.getvalue())

    def test_icarus_orchestration_accepts_a_generated_vcd(self):
        def fake_run(command, **kwargs):
            if "-o" in command:
                return subprocess.CompletedProcess(command, 0, "", "")
            vcd = Path(next(arg.split("=", 1)[1] for arg in command if arg.startswith("+vcd=")))
            vcd.write_text(checker.VERILITE_VCD.read_text(encoding="utf-8"), encoding="utf-8")
            return subprocess.CompletedProcess(command, 0, "", "")

        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", side_effect=fake_run):
                with redirect_stdout(io.StringIO()) as stdout:
                    self.assertEqual(checker.run_icarus(), 0)
        self.assertIn("PASS: Icarus VCD", stdout.getvalue())

    def test_icarus_compile_run_and_missing_dump_failures_return_one(self):
        completed = subprocess.CompletedProcess([], 0, "", "")
        failed = subprocess.CompletedProcess([], 1, "", "failed")
        with patch.object(checker.shutil, "which", side_effect=lambda name: f"/tools/{name}"):
            with patch.object(checker.subprocess, "run", return_value=failed):
                with redirect_stderr(io.StringIO()):
                    self.assertEqual(checker.run_icarus(), 1)
            with patch.object(
                checker.subprocess, "run", side_effect=[completed, failed]
            ):
                with redirect_stderr(io.StringIO()):
                    self.assertEqual(checker.run_icarus(), 1)
            with patch.object(checker.subprocess, "run", return_value=completed):
                with redirect_stderr(io.StringIO()):
                    self.assertEqual(checker.run_icarus(), 1)


if __name__ == "__main__":
    unittest.main()
