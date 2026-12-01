import unittest
from pathlib import Path
from unittest.mock import Mock

import compare_preproc_error_output as check


CHAR = '::core::ffi::c_char'
SHARED_PARAMETERS = f'''mut ctx: *mut preproc_ctx, mut loc: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error, mut function: *const {CHAR}, mut format: *const {CHAR},'''
ORIGINAL = f'''unsafe extern "C" fn preproc_error_(
    {SHARED_PARAMETERS}
    mut c2rust_args: ...
) {{
    let mut args: ::core::ffi::VaList;
    args = c2rust_args.clone();
    vkd3d_shader_verror((*ctx).message_context, loc, error, function, format, args.clone(),);
    (*ctx).error = r#true != 0;
}}
'''
LOWERED = f'''unsafe fn preproc_error_(
    {SHARED_PARAMETERS}
    mut c2rust_args: &[{check.PROMOTED}],
) {{
    let mut args: &[{check.PROMOTED}];
    args = c2rust_args.clone();
    super::vkd3d_shader_main::c2rust_preproc_vkd3d_shader_verror(
        ((*ctx).message_context).cast(), (loc).cast(),
        super::vkd3d_shader_main::vkd3d_shader_error((error).0), function, format, args.clone(),
    );
    (*ctx).error = r#true != 0;
}}
'''


def parser_output(product):
    parser = LOWERED if product else ORIGINAL
    cases = {
        'preproc_yyerror': [('loc', 'INVALID_SYNTAX', '%s', 'string')],
        'preproc_yyparse': [
            ('&raw mut yyloc', 'ERROR_DIRECTIVE', 'Error directive.', None),
            ('&raw mut yyloc', 'ERROR_DIRECTIVE', 'Error directive: %s', '(*yyvsp.offset(-1isize)).string'),
            ('&raw mut yyloc', 'INCLUDE_FAILED', 'Failed to open %s.', '(*yyvsp.offset(-1isize)).string'),
        ],
    }
    for name, calls in cases.items():
        parser += f'unsafe extern "C" fn {name}() {{\n'
        for location, code, fmt, value in calls:
            parser += (f'    preproc_error_(ctx, {location}, vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_{code},\n'
                       rf'        b"{name}\0".as_ptr() as *const {CHAR},' + '\n'
                       rf'        b"{fmt}\0".as_ptr() as *const {CHAR},' + '\n')
            if product:
                pack = f'{check.PROMOTED}::Str({value} as *const {CHAR},),' if value else ''
                parser += f'        &[{pack}],\n'
            elif value:
                parser += f'        {value},\n'
            parser += '    );\n    unchanged();\n'
        parser += '}\n'
    return parser


class OutputScopeTests(unittest.TestCase):
    def test_parsers_match_and_reject_semantic_drift(self):
        baseline = check.normalize_parser(parser_output(False), product=False)
        candidate = parser_output(True)
        self.assertEqual(check.normalize_parser(candidate, product=True), baseline)
        for old, new, error in (
                ('Error directive: %s', 'Error directive:%s', 'call or promoted argument'),
                ('::Str(string', '::Str(other', 'call or promoted argument'),
                ('&[],', '&[0],', 'call or promoted argument'),
                ('(*ctx).error = r#true', '(*ctx).error = r#false', 'signature or direct effects')):
            with self.subTest(old=old), self.assertRaisesRegex(ValueError, error):
                check.normalize_parser(candidate.replace(old, new, 1), product=True)

    def test_compare_rejects_unrelated_parser_support_and_metadata_changes(self):
        memory = Path('src/vkd3d_common/memory.rs')
        stable_memory = 'fn unchanged() {\n}\n'
        candidate_memory = '''pub(crate) unsafe fn c2rust_preproc_vkd3d_array_reserve() {
}
''' + stable_memory + '''#[inline]
pub(crate) unsafe fn c2rust_preproc_vkd3d_realloc() {
}
'''
        original = {check.PREPROC: parser_output(False), memory: stable_memory,
                    Path('lib.rs'): 'mod shader;\n'}
        lowered = {**original, check.PREPROC: parser_output(True), memory: candidate_memory}

        def files(contents):
            return {path: Mock(**{'read_bytes.return_value': body.encode()}) for path, body in contents.items()}

        check.compare_files(files(original), files(lowered))
        for path, changed in (
                (check.PREPROC, lowered[check.PREPROC].replace('unchanged();', 'unexpected();', 1)),
                (memory, candidate_memory.replace('fn unchanged', 'fn unexpected')),
                (Path('lib.rs'), 'mod unexpected;\n')):
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, 'outside PreprocError'):
                check.compare_files(files(original), files({**lowered, path: changed}))
        with self.assertRaisesRegex(ValueError, 'unstable emitted PreprocError support'):
            altered = candidate_memory.replace('array_reserve() {', 'array_reserve() {\n    ::core::ffi::VaList;')
            check.compare_files(files(original), files({**lowered, memory: altered}))
