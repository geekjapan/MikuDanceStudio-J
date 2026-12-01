import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import stable_package_evidence as gate


class PackageShaderEvidenceTests(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.parent = Path(directory.name).resolve()
        self.root = self.parent / 'cmp'
        self.root.mkdir()
        self.archive = self.parent / 'librust.a'
        self.archive.write_bytes(b'normalized archive')
        for path, name in ((gate.RUST_ARCHIVE, 'normalized archive'),
                           ('runtime/libvkd3d-native-oracle.a', 'native archive'),
                           ('runtime/native-driver', 'native driver'),
                           ('runtime/rust-driver', 'rust driver'),
                           ('shader-driver', 'immutable driver'),
                           (gate.FIXED_NATIVE, 'immutable native'),
                           ('product/result.json', '{}'),
                           ('product/compile_commands.json', '[]'),
                           ('baseline/compile_commands.json', '[]')):
            self.write(path, name)
        for prefix in ('correct-input/source', 'correct-input/hdr/include',
                       'correct-input/spv/include', 'baseline/source'):
            self.write(prefix + '/input', 'finite fixture')
        fixture_inputs = gate.digest_manifest(gate.regular_tree(self.root / 'baseline/source'))
        manifests = {key: fixture_inputs for key in ('source', 'hdr', 'spv')}
        patched = patch.object(gate, 'NORMALIZED_MANIFESTS', manifests)
        patched.start()
        self.addCleanup(patched.stop)
        native_identity = gate.file_identity(self.root / gate.FIXED_NATIVE)
        patched = patch.object(gate, 'NATIVE_IDENTITY', native_identity)
        patched.start()
        self.addCleanup(patched.stop)
        self.binding = {
            'state': 'ready', 'contract_id': gate.CONTRACT_ID, 'target': gate.TARGET, 'order': 'zero-first',
            'native_identity': gate.NATIVE_IDENTITY, 'native_library': '/retained/fixed-gcc.so',
            'original_manifests': gate.ORIGINAL_MANIFESTS, 'normalized_manifests': manifests,
            'normalized_units_sha256': gate.NORMALIZED_UNITS, 'database_source': '/run/baseline/source',
            'translation_source': '/run/correct-input/source',
        }
        self.write(gate.CMP_RECEIPT, self.binding)
        self.runtime = {
            'status': 'normalized_runtime_success', 'scope': {'source_profile': 'cmp_normalized', 'target': gate.TARGET},
            'rust_archive_sha256': self.sha(gate.RUST_ARCHIVE),
            'native_archive_sha256': self.sha('runtime/libvkd3d-native-oracle.a'),
            'native_driver_sha256': self.sha('runtime/native-driver'), 'rust_driver_sha256': self.sha('runtime/rust-driver'),
            'stable_variadics_cmp_receipt_sha256': self.sha(gate.CMP_RECEIPT),
            'translation_receipt_sha256': self.sha('product/result.json'),
            'compile_commands_sha256': self.sha('product/compile_commands.json'),
            'native_fingerprint': {'reference': 'fresh_c_archive', 'source': self.binding['database_source'],
                                   'original': self.binding['translation_source'],
                                   'compile_commands_sha256': self.sha('product/compile_commands.json')},
            'fixed_cmp_reference': {'native_identity': gate.NATIVE_IDENTITY, 'contract_id': gate.CONTRACT_ID},
            'matrix': {'status': 'success', 'cases': [None] * 48, 'negative_controls': [None] * 2},
            'scan_reflection': {'status': 'success'},
            'preprocessing': [{'status': status} for status in ['success'] + ['expected_rejection'] * 3],
        }
        self.matrix = {'positive_equal': 48, 'negative_rejections': 2, 'mismatches': []}
        driver = '/run/shader-driver'
        self.report = {'status': 'success', 'binding': self.binding, 'matrix': self.matrix,
                       'immutable_driver': gate.file_identity(self.root / 'shader-driver'),
                       'immutable_native': native_identity,
                       'rust_archive': gate.file_identity(self.root / gate.RUST_ARCHIVE),
                       'stages': {'immutable-driver-link': {
                           'command': ['rustc', '+1.95.0', '--edition', '2024', '/repo/shader_driver.rs',
                                       '-o', driver, '-L', 'native=' + str((Path('/run') / gate.RUST_ARCHIVE).parent),
                                       '-l', 'static=rust', '-l', 'm', '-l', 'pthread', '-l', 'dl'],
                           'exit_code': 0, 'timed_out': False, 'custody_status': 'clean'}}}
        case = {'native': {'command': [driver]}, 'rust': {'command': [driver]}}
        self.write('matrix/result.json', {'cases': [case] * 48, 'negative_controls': [case] * 2})

    def write(self, path, contents):
        destination = self.root / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_text(contents if isinstance(contents, str) else json.dumps(contents))

    def sha(self, path):
        return gate.file_identity(self.root / path)['sha256']

    def seal(self):
        self.write('runtime/result.json', self.runtime)
        self.report['normalized_runtime'] = gate.file_identity(self.root / 'runtime/result.json')
        self.write(gate.REPORT, self.report)
        files = gate.regular_tree(self.root)
        files.pop(gate.MANIFEST, None)
        self.write(gate.MANIFEST, files)
        return {'expected_archive_sha256': self.sha(gate.RUST_ARCHIVE), 'cmp_root': self.root,
                'report_sha256': self.sha(gate.REPORT), 'manifest_sha256': self.sha(gate.MANIFEST)}

    def test_closed_normalized_proof_admits_only_the_audited_archive(self):
        pins = self.seal()
        with patch.object(gate, 'validate_matrix', return_value=self.matrix) as checked:
            result = gate.verify_package_shader_archive(self.archive, **pins)
            checked.assert_called_once_with(self.root / 'matrix', Path('/run') / gate.FIXED_NATIVE)
        self.assertEqual(result['rust_archive_sha256'], pins['expected_archive_sha256'])
        self.archive.write_bytes(b'other archive')
        with self.assertRaisesRegex(ValueError, 'packaged Rust archive differs'):
            gate.verify_package_shader_archive(self.archive, **pins)

    def test_canonical_failed_or_revoked_proof_cannot_admit_package(self):
        self.runtime['status'] = 'canonical_parity_success'
        with self.assertRaisesRegex(ValueError, 'fresh normalized native parity'):
            gate.verify_package_shader_archive(self.archive, **self.seal())
        self.runtime['status'] = 'normalized_runtime_success'
        self.report['status'] = 'incomplete'
        with self.assertRaisesRegex(ValueError, 'terminal CMP wrapper'):
            gate.verify_package_shader_archive(self.archive, **self.seal())
        self.report['status'] = 'success'
        self.write('CANCELLED', 'revoked')
        with self.assertRaisesRegex(ValueError, 'custody is incomplete or revoked'):
            gate.verify_package_shader_archive(self.archive, **self.seal())

    def test_rejects_wrong_pins_manifest_drift_and_missing_historical_parity(self):
        pins = self.seal()
        with self.assertRaisesRegex(ValueError, 'approved digest'):
            gate.verify_package_shader_archive(self.archive, **{**pins, 'report_sha256': 'unapproved'})
        with patch.object(gate, 'validate_matrix', return_value={'positive_equal': 46}):
            with self.assertRaisesRegex(ValueError, 'frozen GCC parity'):
                gate.verify_package_shader_archive(self.archive, **pins)
        self.report['stages']['immutable-driver-link']['command'][-1] = 'static=other'
        with self.assertRaisesRegex(ValueError, 'driver link does not bind'):
            gate.verify_package_shader_archive(self.archive, **self.seal())
        pins = self.seal()
        self.write('runtime/native-driver', 'changed after seal')
        with self.assertRaisesRegex(ValueError, 'differs from its closed manifest'):
            gate.verify_package_shader_archive(self.archive, **pins)
