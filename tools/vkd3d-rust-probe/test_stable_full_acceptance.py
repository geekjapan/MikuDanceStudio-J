"""Negative controls for the complete stable shader archive gate."""
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

from shader_matrix import run_case
from stable_full_acceptance import (REQUIRED_SYMBOLS, SCAN_SYMBOLS, acceptance_scope, bind_cmp_receipt, digest,
                                    offline_registry, validate_archive_symbols, validate_dynamic)


class LinkAcceptanceTests(unittest.TestCase):
    def test_rejects_native_dependency_and_loader_override(self):
        system = '0x1 (NEEDED) Shared library: [libc.so.6]\n'
        validate_dynamic(system)
        for addition in ('(NEEDED) Shared library: [libvkd3d-shader.so.1]\n',
                         '(RUNPATH) Library runpath: [/tmp]\n'):
            with self.subTest(addition=addition), self.assertRaisesRegex(RuntimeError, 'only on Linux'):
                validate_dynamic(system + addition)

    def test_requires_rust_object_ownership_and_closed_vkd3d_symbols(self):
        rust = ''.join(f'/librust.a:rust-123.rcgu.o:000001 T {name}\n' for name in REQUIRED_SYMBOLS | SCAN_SYMBOLS)
        validate_archive_symbols(rust, '                 U vkd3d_shader_compile')
        for definitions, imports, error in (
            (rust.replace('rust-123.rcgu.o', 'shader.c.o'), '', 'emitted Rust codegen object'),
            (rust, '                 U vkd3d_external', 'requires external vkd3d'),
            ('\n'.join(line for line in rust.splitlines() if not line.endswith(' vkd3d_shader_scan')),
             '', 'missing public shader definitions'),
        ):
            with self.subTest(error=error), self.assertRaisesRegex(RuntimeError, error):
                validate_archive_symbols(definitions, imports)


class InputAdapterTests(unittest.TestCase):
    def test_optional_cmp_receipt_binds_exact_inputs_and_bytes(self):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            receipt_path = root / 'receipt.json'
            receipt_path.write_text('bound')
            path_key = 'stable_variadics_cmp_receipt'
            hash_key = path_key + '_sha256'
            arguments = [root / name for name in ('original', 'source', 'tool', 'clang')]
            self.assertEqual(bind_cmp_receipt({}, *arguments), {})
            with self.assertRaisesRegex(RuntimeError, 'missing CMP receipt'):
                bind_cmp_receipt({path_key: str(receipt_path)}, *arguments)

            receipt = {path_key: str(receipt_path), hash_key: digest(receipt_path)}
            fixed = {'contract_id': 'bounded-cmp', 'native_library': '/fixed.so',
                     'native_identity': {'sha256': 'fixed-by-shared-verifier'}}
            verify = Mock(return_value=fixed)
            with patch.dict('sys.modules', {'cmp_input': SimpleNamespace(verify_cmp_binding=verify)}):
                self.assertEqual(bind_cmp_receipt(receipt, *arguments), {
                    **receipt, 'fixed_cmp_reference': {**fixed, 'replay_status': 'not_run'},
                })
                verify.assert_called_once_with(receipt_path, original=arguments[0], source=arguments[1],
                                               transpiler=arguments[2], clang=arguments[3])
                verify.side_effect = lambda *args, **kwargs: receipt_path.write_text('changed')
                with self.assertRaisesRegex(RuntimeError, 'changed during verification'):
                    bind_cmp_receipt(receipt, *arguments)
                with self.assertRaisesRegex(RuntimeError, 'bytes differ'):
                    bind_cmp_receipt(receipt, *arguments)

    def test_runtime_success_does_not_attest_immutable_replay_or_production_readiness(self):
        for product, binding, status, profile in (
            (None, {}, 'native_only_success', 'native_only'),
            ('/product', {}, 'canonical_parity_success', 'canonical'),
            ('/product', {'fixed_cmp_reference': {}}, 'normalized_runtime_success', 'cmp_normalized'),
        ):
            with self.subTest(profile=profile):
                self.assertEqual(acceptance_scope(product, binding), (status, {
                    'target': 'x86_64-unknown-linux-gnu',
                    'source_profile': profile,
                    'native_reference': 'fresh_c_archive',
                    'fixed_cmp_replay': 'not_run',
                    'production_ready': False,
                }))

    def test_offline_registry_link_cleanup_on_success_and_failure(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            cache = root / 'cache'
            (cache / 'index').mkdir(parents=True)
            (cache / 'cache').mkdir()
            for mode in ('success', 'failure', 'missing'):
                with self.subTest(mode=mode):
                    home = root / mode
                    home.mkdir()
                    if mode == 'success':
                        with offline_registry(home, cache):
                            self.assertTrue(all(p.is_symlink() for p in (home / 'registry').iterdir()))
                    elif mode == 'failure':
                        with self.assertRaisesRegex(RuntimeError, 'compiler failure'), offline_registry(home, cache):
                            raise RuntimeError('compiler failure')
                    else:
                        (cache / 'cache').rmdir()
                        with self.assertRaisesRegex(RuntimeError, 'cache missing'), offline_registry(home, cache):
                            self.fail('missing registry part admitted')
                    self.assertEqual(list((home / 'registry').iterdir()), [])
            self.assertTrue((cache / 'index').is_dir())


class IndependentDriverTests(unittest.TestCase):
    def test_identical_successful_shader_bytes_can_still_fail_on_callbacks(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            shader = root / 'source.hlsl'
            shader.write_text('float x;')
            seen = []

            def run(command, log, **unused):
                self.assertEqual(command[5:], ['-'])
                seen.append(command[0])
                output = Path(command[4])
                output.write_bytes(b'shader bytes')
                Path(str(output) + '.status').write_text('0')
                Path(str(output) + '.diagnostics').write_bytes(b'')
                Path(str(output) + '.callback').write_bytes(command[0].encode())
                return {'exit_code': 0}

            case = {'name': 'case', 'profile': 'vs_3_0', 'target': 4}
            run_case(root / 'rust', None, root, shader, case, run, native_binary=root / 'native')
            self.assertEqual(seen, [str(root / 'native'), str(root / 'rust')])
            self.assertEqual(case['status'], 'mismatch')
            self.assertFalse(case['callbacks_equal'])


if __name__ == '__main__':
    unittest.main()
