import unittest

from stable_scan_acceptance import CASES, EMPTY_SCAN, matches_expected


class ScanReceiptTests(unittest.TestCase):
    def test_requires_every_live_result_and_ownership_field(self):
        payload = CASES[1][-1]
        record = b'scan\nstatus 0\nmessages \nmessages_freed 0' + payload
        self.assertTrue(matches_expected(record * 8, None, payload))
        self.assertFalse(matches_expected(record * 7, None, payload))
        for actual in (
            record * 7 + record.replace(b'output COLOR', b'output WRONG'),
            record.replace(b'descriptor 0 3 3\n', b'') * 8,
            record.replace(b'descriptor_allocations_freed 1', b'descriptor_allocations_freed 0') * 8,
        ):
            self.assertFalse(matches_expected(actual, None, payload))

    def test_rejection_requires_diagnostic_and_message_cleanup(self):
        record = (b'scan\nstatus -4\nmessages scan.hlsl: E5005: invalid entry\n\nmessages_freed 1'
                  + EMPTY_SCAN)
        self.assertTrue(matches_expected(record * 8, b'E5005:', None))
        self.assertFalse(matches_expected(record * 8, b'E5014:', None))
        self.assertFalse(matches_expected(record.replace(b'messages_freed 1', b'messages_freed 0') * 8,
                                          b'E5005:', None))


if __name__ == '__main__':
    unittest.main()
