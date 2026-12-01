from pathlib import Path
from tempfile import TemporaryDirectory
import json
import unittest

import compare_block_name_output as check


def fixture(*, product, source):
    calls = []
    ptr = '*mut cf_flattener'
    for fmt, variant, block, value in check.SITES:
        case = variant == 'SwitchCase'
        values = ['flattener', block, value] + (['value'] if case else [])
        if product:
            names = [f'c2rust_block_name_arg_{i}' for i in range(len(values))]
            for name, type_, expression in zip(names, [ptr] + [check.UINT] * 3, values):
                calls.append(f'    let {name}: {type_} = {expression};')
            args = names[:2] + [f'C2RustBlockName::{variant}'] + names[2:] + ([] if case else ['0u32'])
        else:
            args = values[:2] + [rf'b"{fmt}\0".as_ptr() as *const ::core::ffi::c_char'] + values[2:]
        calls.append(f'    {check.SYMBOL}(' + ',\n        '.join(args) + ',\n    );')
        calls.append('    unchanged();')
    definition = f'{check.DEFINITION}flattener: {ptr}, mut block_id: {check.UINT}, '
    if product:
        variants = ', '.join(site[1] for site in check.SITES)
        definition = '#[repr(u8)]\nenum C2RustBlockName { ' + variants + ' }\n' + definition
        definition += f'kind: C2RustBlockName, value: {check.UINT}, second: {check.UINT},) {{\n'
        definition += '    super::vkd3d_shader_main::vkd3d_string_buffer_resize(buffer, len);\n}\n'
    else:
        definition += 'mut args: ...) {}\n'
    ir = definition + check.CALLER + ') {\n' + '\n'.join(calls) + '\n}\n'
    resize = '\n' + ('pub(crate) ' if product else '') + check.RESIZE + ') {}\n'
    return {check.IR: ir, check.MAIN: resize,
            check.IR.with_suffix('.variadic.json'): json.dumps({'unit': str(source / 'libs/vkd3d-shader/ir.c')})}


class OutputScopeTests(unittest.TestCase):
    def write_outputs(self, root, *, product, mutation=None):
        files = {Path('src', Path(unit).parent.name.replace('-', '_'),
                      Path(unit).stem.replace('.', '_') + '.rs'): '' for unit in check.UNITS}
        files.update({p.with_suffix('.variadic.json'): '{}' for p in list(files)})
        files.update({Path(name): '' for name in ('Cargo.toml', 'Cargo.lock', 'build.rs', 'lib.rs', 'rust-toolchain.toml')})
        source = root.parent / 'result/source'
        files.update(fixture(product=product, source=source))
        if mutation:
            mutation(files)
        raw = root / 'rust-raw'
        for name, text in files.items():
            path = raw / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        command = ['/tool/bin/c2rust-transpile', '--lower-member-name-cb']
        if product:
            command.append('--lower-block-name')
        database = root / 'compile_commands.json'
        database.write_text(json.dumps([{'directory': str(source)}]))
        command.append(str(database))
        (root / 'result.json').write_text(json.dumps({
            'paired_source_root': str(source),
            'complete_translation': True, 'translation_only': True, 'translation_units': 24,
            'translated_sources': list(check.UNITS), 'input_sha256': dict.fromkeys(check.UNITS, 'fixture'),
            'transpile': {'exit_code': 0, 'command': command},
            'raw_sha256': {str(name): check.digest(raw / name) for name in files},
        }))

    def test_exact_all24_scope(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            self.write_outputs(root / 'baseline', product=False)
            self.write_outputs(root / 'product', product=True)
            check.compare(root / 'baseline', root / 'product')

    def test_rejects_different_database_bytes(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            self.write_outputs(root / 'baseline', product=False)
            self.write_outputs(root / 'product', product=True)
            (root / 'product/compile_commands.json').write_text('[]')
            with self.assertRaisesRegex(ValueError, 'the same all24 source tree, database, and compiler'):
                check.compare(root / 'baseline', root / 'product')

    def test_rejects_wrong_binding_variant_sentinel_and_unrelated_call(self):
        controls = (
            ('= true_block_id;', '= merge_block_id;', 'typed argument binding'),
            ('C2RustBlockName::BranchTrue', 'C2RustBlockName::BranchFalse', 'variant or argument order'),
            ('0u32', '1u32', 'variant or argument order'),
            ('    unchanged();', '    something_else();', 'outside BlockName'),
        )
        for old, new, error in controls:
            with self.subTest(old=old), TemporaryDirectory() as directory:
                root = Path(directory)
                self.write_outputs(root / 'baseline', product=False)
                def mutate(files):
                    files[check.IR] = files[check.IR].replace(old, new, 1)
                self.write_outputs(root / 'product', product=True, mutation=mutate)
                with self.assertRaisesRegex(ValueError, error):
                    check.compare(root / 'baseline', root / 'product')

    def test_rejects_missing_unit_and_packaging_drift(self):
        for name, value, error in (
                (Path('src/vkd3d_shader/hlsl_yy.rs'), None, 'live all24 output'),
                (Path('Cargo.toml'), 'unexpected manifest', 'outside BlockName')):
            with self.subTest(name=name), TemporaryDirectory() as directory:
                root = Path(directory)
                self.write_outputs(root / 'baseline', product=False)
                def mutate(files):
                    if value is None:
                        del files[name]
                    else:
                        files[name] = value
                self.write_outputs(root / 'product', product=True, mutation=mutate)
                with self.assertRaisesRegex(ValueError, error):
                    check.compare(root / 'baseline', root / 'product')


if __name__ == '__main__':
    unittest.main()
