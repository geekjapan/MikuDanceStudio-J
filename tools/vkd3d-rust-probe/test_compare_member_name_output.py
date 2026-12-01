import tempfile
import unittest
from pathlib import Path

from compare_member_name_output import SPIRV, SYMBOL, compare


class MemberNameOutputTests(unittest.TestCase):
    def test_only_definition_and_bound_call_may_differ(self):
        original = f'''unsafe extern "C" fn {SYMBOL}(value: u32, mut args: ...) {{
    vsnprintf(args);
}}
fn caller() {{
    {SYMBOL}(builder, struct_id, j as uint32_t, b"cb%u\\0".as_ptr() as *const ::core::ffi::c_char, reg_idx); // call
    unrelated();
}}
'''
        bindings = ''.join(f'    let c2rust_member_name_arg{i}: u32 = {value};\n'
                           for i, value in enumerate('abcd'))
        arguments = ', '.join(f'c2rust_member_name_arg{i}' for i in range(4))
        emitted = f'''unsafe extern "C" fn {SYMBOL}(a: u32, b: u32, c: u32, d: u32) {{
    build_words(a, b, c, d);
}}
fn caller() {{
{bindings}    {SYMBOL}({arguments}); // call
    unrelated();
}}
'''
        with tempfile.TemporaryDirectory() as folder:
            baseline, product = (Path(folder) / name for name in ('baseline', 'product'))
            for root, source in ((baseline, original), (product, emitted)):
                path = root / SPIRV
                path.parent.mkdir(parents=True)
                path.write_text(source)
            compare(baseline, product)
            (product / SPIRV).write_text(emitted.replace('fn caller()', 'fn different_caller()'))
            with self.assertRaisesRegex(ValueError, 'outside MemberName differs'):
                compare(baseline, product)
            (product / SPIRV).write_text(emitted.replace('    unrelated();\n', ''))
            with self.assertRaisesRegex(ValueError, 'outside MemberName differs'):
                compare(baseline, product)
            swapped = emitted.replace(f'{SYMBOL}({arguments})',
                                      f'{SYMBOL}({", ".join(reversed(arguments.split(", ")))})')
            (product / SPIRV).write_text(swapped)
            with self.assertRaisesRegex(ValueError, 'bindings and call order differ'):
                compare(baseline, product)
