"""Replay the two saved runs and corrupt individual fields to check rejection."""
from pathlib import Path
from statistics import median
import unittest

from typing_report import parse


DATA = Path(__file__).resolve().parents[1] / "docs/measurements/typing-2026-12-14"


class TypingReportTests(unittest.TestCase):
    def setUp(self):
        self.lines = (DATA / "f19.txt").read_text().splitlines()

    def test_runs_exclude_warmup(self):
        for route, expected in (("f19", 8.305), ("ime", 5.470)):
            rows = parse((DATA / f"{route}.txt").read_text().splitlines(), route)
            self.assertEqual(len(rows), 8)
            self.assertEqual(sum(target == "1" for target, _, _ in rows), 4)
            self.assertEqual(round(median(t[3] for _, ok, t in rows if ok), 3), expected)

    def test_partial_or_reversed_input(self):
        for lines, route in ((self.lines[:-1], "f19"), (self.lines * 2, "f19"), (self.lines, "ime")):
            with self.assertRaises(ValueError):
                parse(lines, route)

    def test_invalid_timing_or_outcome(self):
        for old, new in (("7.596291", "nan"), ("7.596291", "7.0"),
                         ("target=0", "target=1"), ("firstOK=1", "firstOK=0")):
            lines = self.lines.copy()
            lines[3] = lines[3].replace(old, new)
            with self.assertRaises(ValueError):
                parse(lines, "f19")

    def test_unobserved_switch_retains_letter_latency(self):
        self.lines[3] = self.lines[3].replace("361.701709", "-1").replace("369.298000", "-1")
        times = parse(self.lines, "f19")[0][2]
        self.assertEqual((times[0], times[3], times[4]), (-1, 7.596291, -1))


if __name__ == "__main__":
    unittest.main()
