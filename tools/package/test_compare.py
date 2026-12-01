#!/usr/bin/env python3
"""Check the MME comparator's overlay and edge exceptions."""

import importlib.util
from pathlib import Path
import unittest


spec = importlib.util.spec_from_file_location("package_compare", Path(__file__).with_name("compare.py"))
compare = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compare)


class MmeGoldenRule(unittest.TestCase):
    def test_only_unmasked_flat_outlier_counts_against_flat_limit(self):
        pixels = compare.W * compare.H
        gold = bytearray(4 * pixels)
        gold[0] = 255  # Edge at the image boundary.
        rendered = gold.copy()
        rendered[0] = 0
        masked = 4 * (pixels - 1)
        rendered[masked] = 255
        mask = bytearray(b"\xff" * len(gold))
        mask[masked] = 0

        n, close, max_diff, _, flats = compare.score_mme(rendered, gold, mask)
        self.assertEqual((n, max_diff, flats), (pixels - 1, 255, 0))
        self.assertEqual(close, (n - 1) / n)

        rendered[4 * (pixels - 2)] = 255
        _, _, _, _, flats = compare.score_mme(rendered, gold, mask)
        self.assertEqual(flats, 1)


if __name__ == "__main__":
    unittest.main()
