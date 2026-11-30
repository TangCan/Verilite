#!/usr/bin/env python3

import csv
import tempfile
import unittest
from pathlib import Path

from measure_windows_startup import (
    MeasurementError,
    summarize_samples,
    validate_limit,
    validate_sample,
    validate_sample_count,
    write_checksums,
    write_csv,
)


def make_sample(number=1, elapsed_ms=100.0):
    return {
        "sample": number,
        "elapsed_ms": elapsed_ms,
        "within_budget": elapsed_ms <= 2000.0,
        "pid": 100 + number,
        "window_handle": 200 + number,
        "window_handle_hex": hex(200 + number),
        "window_title": "Verilite",
        "left": 0,
        "top": 0,
        "right": 1280,
        "bottom": 800,
        "width": 1280,
        "height": 800,
        "foreground": True,
        "closed_cleanly": True,
        "forced_terminated": False,
        "launch_started_at_utc": "2026-11-30T00:00:00+00:00",
        "visible_at_utc": "2026-11-30T00:00:00.100000+00:00",
    }


class SummarizeSamplesTests(unittest.TestCase):
    def test_summarizes_all_samples_without_dropping_slowest(self):
        samples = [make_sample(number, value) for number, value in enumerate((500.0, 100.0, 2000.0, 2000.1, 750.0), 1)]
        samples[2]["within_budget"] = True
        samples[3]["within_budget"] = False
        summary = summarize_samples(samples, 2000.0)
        self.assertEqual(summary["sample_count"], 5)
        self.assertEqual(summary["min_ms"], 100.0)
        self.assertEqual(summary["max_ms"], 2000.1)
        self.assertAlmostEqual(summary["mean_ms"], 1070.02)
        self.assertFalse(summary["within_budget"])
        self.assertFalse(summary["all_within_budget"])

    def test_requires_at_least_five_samples(self):
        with self.assertRaises(MeasurementError):
            summarize_samples([make_sample()], 2000.0)

    def test_rejects_invalid_limit(self):
        for value in (0.0, -1.0, float("nan"), float("inf")):
            with self.subTest(value=value):
                with self.assertRaises(MeasurementError):
                    validate_limit(value)

    def test_rejects_invalid_sample_count(self):
        with self.assertRaises(MeasurementError):
            validate_sample_count(4)


class SampleValidationTests(unittest.TestCase):
    def test_accepts_valid_sample(self):
        validate_sample(make_sample(), 2000.0)

    def test_rejects_negative_elapsed(self):
        sample = make_sample(elapsed_ms=-1.0)
        sample["within_budget"] = True
        with self.assertRaises(MeasurementError):
            validate_sample(sample, 2000.0)

    def test_rejects_non_finite_elapsed(self):
        for value in (float("nan"), float("inf")):
            with self.subTest(value=value):
                sample = make_sample(elapsed_ms=value)
                with self.assertRaises(MeasurementError):
                    validate_sample(sample, 2000.0)

    def test_rejects_threshold_contradiction(self):
        sample = make_sample(elapsed_ms=2000.1)
        sample["within_budget"] = True
        with self.assertRaises(MeasurementError):
            validate_sample(sample, 2000.0)

    def test_rejects_zero_area_window(self):
        sample = make_sample()
        sample["width"] = 0
        with self.assertRaises(MeasurementError):
            validate_sample(sample, 2000.0)

    def test_rejects_wrong_window_title(self):
        sample = make_sample()
        sample["window_title"] = "Other"
        with self.assertRaises(MeasurementError):
            validate_sample(sample, 2000.0)


class CsvTests(unittest.TestCase):
    def test_writes_every_sample(self):
        samples = [make_sample(number, 100.0 * number) for number in range(1, 6)]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "samples.csv"
            write_csv(path, samples)
            with path.open(encoding="utf-8", newline="") as stream:
                rows = list(csv.DictReader(stream))
        self.assertEqual(len(rows), 5)
        self.assertEqual([row["sample"] for row in rows], ["1", "2", "3", "4", "5"])
        self.assertEqual(rows[-1]["elapsed_ms"], "500.0")


class ChecksumTests(unittest.TestCase):
    def test_writes_sha256_for_each_file(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            first = root / "first.json"
            second = root / "second.csv"
            first.write_text("{}\n", encoding="utf-8")
            second.write_text("a,b\n1,2\n", encoding="utf-8")
            sums = root / "SHA256SUMS.txt"
            write_checksums(sums, (first, second))
            lines = sums.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(lines), 2)
        self.assertTrue(lines[0].endswith("  first.json"))
        self.assertTrue(lines[1].endswith("  second.csv"))
        self.assertEqual(len(lines[0].split()[0]), 64)
        self.assertEqual(len(lines[1].split()[0]), 64)


if __name__ == "__main__":
    unittest.main()
