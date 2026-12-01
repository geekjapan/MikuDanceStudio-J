"""Negative controls for the complete stable shader archive gate."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from shader_matrix import run_case
from stable_full_acceptance import REQUIRED_SYMBOLS, SCAN_SYMBOLS, validate_archive_symbols, validate_dynamic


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
