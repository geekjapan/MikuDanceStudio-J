"""Floor-off row 288 of artifact 13521074048/native-original-run-ordinary.stdout.

These parser regressions do not establish numerical parity.
"""
import hashlib
import unittest

from friction_trace import _base_types, parse

BODY = 'B 29 0 -1 2 1 -32768 -1 0 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f000000 3f6147ae 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 1 1 1 6 6 6'.split()


class CollisionFlagTests(unittest.TestCase):
    def test_signed_flags_and_unsigned_indices(self):
        for flag in ('-2147483648', '-1', '0', '2147483647'):
            row = BODY.copy()
            row[3] = flag
            _base_types(row)
            self.assertEqual(row[3], flag)
        for flag in ('-0', '+1', '00', '-2147483649', '2147483648'):
            row = BODY.copy()
            row[3] = flag
            with self.subTest(flag=flag), self.assertRaises(ValueError):
                _base_types(row)
        for index in (2, 5, 8, *range(60, 66)):
            row = BODY.copy()
            row[index] = '-1'
            with self.subTest(index=index), self.assertRaises(ValueError):
                _base_types(row)
        for row in (BODY[:-1], BODY + ['0']):
            with self.assertRaisesRegex(ValueError, 'B width'):
                _base_types(row)

    def test_floor_off_stream_preserves_negative_flags(self):
        inputs = 'H signed-flags fixture-injection\nF 0\nX\n'
        digest = hashlib.sha256(inputs.encode()).hexdigest()
        lines = [f'FH 3 native-original ordinary {digest} 3']
        for checkpoint, op, flag in ((0, 'H', '1'), (1, 'F', '-1')):
            row = BODY.copy()
            row[1], row[3] = str(checkpoint), flag
            lines += [f'O {checkpoint} {op} 1 0 0', ' '.join(row),
                      ' '.join(['W', str(checkpoint), '0', '-1', '-1'] + ['00000000'] * 36)]
        lines += ['O 2 X 0 0 0', 'Z 3', 'FZ 0 3 0']
        raw = ('\n'.join(lines) + '\n').encode()
        capture = parse(raw, inputs, variant='native-original', role='ordinary', corpus_sha=digest)
        self.assertEqual([row[3] for row in capture.base if row[0] == 'B'], ['1', '-1'])


if __name__ == '__main__':
    unittest.main()
