"""Check PreprocError emission against the paired BlockName-only all24 output."""
import argparse
from pathlib import Path
import re

from block_name_state import COMBINED_FLAGS, PROBE_FLAGS, require_syntax, translation_receipt
from compare_block_name_output import raw_files
from full_compiler import UNITS, digest, verify_cursor_tool
from member_name_lowering import loads

PRODUCT_FLAGS = (*COMBINED_FLAGS, '--lower-preproc-error')


def paired_outputs(baseline, candidate):
    ordinary = candidate.parent / 'result'
    source = str(ordinary / 'source')
    if baseline.parent != ordinary.parent or baseline in (ordinary, candidate) or candidate == ordinary:
        raise ValueError('PreprocError comparison requires distinct sibling output directories')
    observed = loads((candidate / 'result.json').read_bytes())
    tool = Path(observed['transpile']['command'][0])
    if tool != tool.resolve():
        raise ValueError('PreprocError requires a canonical transpiler path')
    verify_cursor_tool(tool, preproc_error_product=True)
    tool_hash = digest(tool)
    original = translation_receipt(ordinary, tool, PROBE_FLAGS, 'ordinary baseline')
    block = translation_receipt(baseline, tool, COMBINED_FLAGS, 'BlockName baseline')
    preproc = translation_receipt(candidate, tool, PRODUCT_FLAGS, 'PreprocError product')
    database = (ordinary / 'compile_commands.json').read_bytes()
    entries = loads(database)
    expected_files = sorted(str(Path(source) / unit) for unit in UNITS)
    if (sorted(entry['file'] for entry in entries) != expected_files
            or any(entry['directory'] != source for entry in entries)):
        raise ValueError('paired compile database differs from the exact 24 source paths')
    for root, receipt in ((baseline, block), (candidate, preproc)):
        if (receipt.get('paired_source_root') != source
                or any(receipt[key] != original[key] for key in ('source', 'input_sha256', 'header_sha256'))
                or (root / 'compile_commands.json').read_bytes() != database
                or receipt.get('transpiler_sha256') != {'before': tool_hash, 'after': tool_hash}):
            raise ValueError(f'{root.name} differs from the paired all24 source, database, or compiler')
        require_syntax(receipt, root, entries)
    require_syntax(original, ordinary, entries)
    return raw_files(baseline, block), raw_files(candidate, preproc)


PREPROC = Path('src/vkd3d_shader/preproc_tab.rs')
SUPPORT_ITEMS = {
    Path('src/vkd3d_shader/vkd3d_shader_main.rs'): (
        'vkd3d_shader_verror', 'vkd3d_string_buffer_vprintf',
        'vkd3d_string_buffer_printf', 'vkd3d_string_buffer_resize',
    ),
    Path('src/vkd3d_common/memory.rs'): ('vkd3d_array_reserve', 'vkd3d_realloc'),
    Path('src/vkd3d_common/debug.rs'): (
        'vkd3d_debug_channel_printf', 'vkd3d_dbg_output', 'vkd3d_dbg_voutput',
        'with_va_list', 'vsnprintf', 'vfprintf',
    ),
}
DEBUG = Path('src/vkd3d_common/debug.rs')
PROMOTED = 'crate::src::vkd3d_common::debug::C2RustPromoted'
SYMBOL = 'preproc_error_'
SITES = {
    'preproc_yyerror': (('INVALID_SYNTAX', '%s', 'string'),),
    'preproc_yyparse': (
        ('ERROR_DIRECTIVE', 'Error directive.', None),
        ('ERROR_DIRECTIVE', 'Error directive: %s', '(*yyvsp.offset(-1isize)).string'),
        ('INCLUDE_FAILED', 'Failed to open %s.', '(*yyvsp.offset(-1isize)).string'),
    ),
}


def one_match(pattern, source, label):
    matches = list(re.finditer(pattern, source, re.M | re.S))
    if len(matches) != 1:
        raise ValueError('expected one emitted ' + label)
    return matches[0]


def compact(source):
    return re.sub(r'("(?:[^"\\]|\\.)*")|\s+', lambda match: match[1] or '', source)


def normalize_parser(source, *, product):
    if len(re.findall(r'\b' + SYMBOL + r'\b', source)) != 5:
        raise ValueError('expected one PreprocError definition and four calls')
    abi = '' if product else 'extern "C" '
    definition = one_match(rf'^unsafe {abi}fn {SYMBOL}\(.*?^\}}\n', source, SYMBOL)[0]
    char = '::core::ffi::c_char'
    args = f'&[{PROMOTED}]' if product else '::core::ffi::VaList'
    format_tail = f'{args},' if product else '...'
    receiver = 'super::vkd3d_shader_main::c2rust_preproc_vkd3d_shader_verror' if product else 'vkd3d_shader_verror'
    call_args = ('((*ctx).message_context).cast(), (loc).cast(), '
                 'super::vkd3d_shader_main::vkd3d_shader_error((error).0)' if product
                 else '(*ctx).message_context, loc, error')
    expected = f'''unsafe {abi}fn {SYMBOL}(
        mut ctx: *mut preproc_ctx, mut loc: *const vkd3d_shader_location,
        mut error: vkd3d_shader_error, mut function: *const {char}, mut format: *const {char},
        mut c2rust_args: {format_tail}
    ) {{
        let mut args: {args};
        args = c2rust_args.clone();
        {receiver}({call_args}, function, format, args.clone(),);
        (*ctx).error = r#true != 0;
    }}'''
    if compact(definition) != compact(expected):
        raise ValueError('PreprocError signature or direct effects differ')
    source = source.replace(definition, '\x00preproc-error-definition\x00\n', 1)
    for name, sites in SITES.items():
        caller = one_match(rf'^(?:pub )?unsafe extern "C" fn {name}\(.*?^\}}', source, name)[0]
        calls = list(re.finditer(rf'^[ \t]+{SYMBOL}\((.*?)\);', caller, re.M | re.S))
        if len(calls) != len(sites):
            raise ValueError('unexpected PreprocError call count in ' + name)
        normalized = caller
        for call, (error, fmt, argument) in reversed(list(zip(calls, sites))):
            loc = 'loc' if name == 'preproc_yyerror' else '&raw mut yyloc'
            values = [f'ctx, {loc}, vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_{error},']
            values.extend(rf'b"{literal}\0".as_ptr() as *const {char},' for literal in (name, fmt))
            if product:
                payload = '' if argument is None else f'{PROMOTED}::Str({argument} as *const {char},),'
                values.append(f'&[{payload}],')
            elif argument is not None:
                values.append(argument + ',')
            if compact(call[1]) != compact(''.join(values)):
                raise ValueError('PreprocError call or promoted argument differs in ' + name + ' for ' + fmt)
            normalized = normalized[:call.start()] + '\x00preproc-error-call\x00' + normalized[call.end():]
        source = source.replace(caller, normalized, 1)
    return source


def remove_support_items(source, path):
    items = []
    for name in SUPPORT_ITEMS[path]:
        attribute = r'^#\[inline\]\n' if name == 'vkd3d_realloc' else ''
        items.append(rf'{attribute}^(?:pub\(crate\) )?(?:unsafe )?fn c2rust_preproc_{name}[\(<].*?^\}}\n')
    if path == DEBUG:
        items += [
            r'^#\[derive\(Clone, Copy\)\]\npub\(crate\) enum C2RustPromoted \{.*?^\}\n',
            r'^#\[repr\(C\)\]\n#\[derive\(Clone, Copy\)\]\nunion C2RustVaSlot \{.*?^\}\n',
            r'^#\[repr\(C\)\]\npub\(crate\) struct C2RustVaList \{.*?^\}\n',
            r'^const _: \(\) = \{\n(?=[^\n]+C2RustVaSlot).*?^\};\n',
            r'^pub\(crate\) type C2RustPreprocLogCallback = .*?;\n',
        ]
    for item in items:
        match = one_match(item, source, item.splitlines()[0])
        if re.search(r'::core::ffi::VaList\b|c2rust_args:\s*\.\.\.', match[0]):
            raise ValueError('unstable emitted PreprocError support in ' + str(path))
        source = source[:match.start()] + source[match.end():]
    return source


def compare_files(before, after):
    if before.keys() != after.keys():
        raise ValueError('PreprocError output file inventory differs')
    for path in sorted(before):
        original, lowered = before[path].read_bytes(), after[path].read_bytes()
        if path == PREPROC:
            original = normalize_parser(original.decode(), product=False).encode()
            lowered = normalize_parser(lowered.decode(), product=True).encode()
        elif path in SUPPORT_ITEMS:
            lowered = remove_support_items(lowered.decode(), path).encode()
        if original != lowered:
            raise ValueError('generated output outside PreprocError differs: ' + str(path))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    compare_files(*paired_outputs(args.baseline.resolve(), args.candidate.resolve()))
    print('All 24 units match outside PreprocError, its four calls, and the designated support items.')
