"""Check emitted BlockName scope against the MemberName-only all24 translation."""
import argparse
import json
from pathlib import Path
import re

from full_compiler import UNITS, digest
from member_name_lowering import extract_function

IR = Path('src/vkd3d_shader/ir.rs')
MAIN = IR.with_name('vkd3d_shader_main.rs')
SYMBOL = 'cf_flattener_create_block_name'
DEFINITION = 'unsafe extern "C" fn ' + SYMBOL + '('
CALLER = 'unsafe extern "C" fn cf_flattener_iterate_instruction_array('
RESIZE = 'unsafe extern "C" fn vkd3d_string_buffer_resize('
ENUM = 'C2RustBlockName'
ARG = r'c2rust_block_name_arg\w*'
UINT = '::core::ffi::c_uint'
SITES = (
    ('branch%u_merge', 'BranchMerge', 'merge_block_id', '(*flattener).branch_id'),
    ('branch%u_true', 'BranchTrue', 'true_block_id', '(*flattener).branch_id'),
    ('branch%u_false', 'BranchFalse', '(*cf_info).u.if_.else_block_id', '(*cf_info).u.if_.id'),
    ('loop%u_header', 'LoopHeader', 'loop_header_block_id', '(*flattener).loop_id'),
    ('loop%u_body', 'LoopBody', 'loop_body_block_id', '(*flattener).loop_id'),
    ('loop%u_continue', 'LoopContinue', 'continue_block_id', '(*flattener).loop_id'),
    ('loop%u_merge', 'LoopMerge', 'merge_block_id', '(*flattener).loop_id'),
    ('switch%u_merge', 'SwitchMerge', 'merge_block_id', '(*flattener).switch_id'),
    ('switch%u_case%u', 'SwitchCase', 'label_id', '(*cf_info).u.switch_.id'),
    ('switch%u_default', 'SwitchDefault', '(*cf_info).u.switch_.default_block_id', '(*cf_info).u.switch_.id'),
)


def compact(text):
    return re.sub(r'\s+', '', text)


def normalize_calls(caller, *, product):
    calls = list(re.finditer(rf'(?m)^([ \t]+){SYMBOL}\(([^;]*?)\);', caller))
    if len(calls) != len(SITES):
        raise ValueError('expected ten BlockName calls in the original caller')
    bindings = {m.end(): m for m in re.finditer(
        rf'(?m)^([ \t]+)let ({ARG}):\s*([^=;]+)=\s*([^;]+);\n', caller)}
    for call, (format_, variant, block, value) in reversed(list(zip(calls, SITES))):
        start = call.start()
        args = compact(call[2]).rstrip(',').split(',')
        case = variant == 'SwitchCase'
        values = ['flattener', block, value] + (['value'] if case else [])
        if product:
            names = []
            types = ['*mutcf_flattener'] + [UINT] * (len(values) - 1)
            for expected_type, expected_value in reversed(list(zip(types, values))):
                binding = bindings.get(start)
                if (binding is None or binding[1] != call[1] or compact(binding[3]) != expected_type
                        or compact(binding[4]) != expected_value):
                    raise ValueError(f'BlockName {variant} typed argument binding differs')
                names.insert(0, binding[2])
                start = binding.start()
            expected = names[:2] + [f'{ENUM}::{variant}'] + names[2:] + ([] if case else ['0u32'])
            if len(set(names)) != len(names) or args != expected:
                raise ValueError(f'BlockName {variant} variant or argument order differs')
        else:
            literal = rf'b"{format_}\0".as_ptr()as*const::core::ffi::c_char'
            if args != values[:2] + [literal] + values[2:]:
                raise ValueError(f'baseline BlockName {variant} call differs')
        caller = caller[:start] + '\x00block-name-' + variant + '\x00' + caller[call.end():]
    return caller


def normalize_ir(source, *, product):
    if len(re.findall(rf'\b{SYMBOL}\b', source)) != 1 + len(SITES):
        raise ValueError('expected a unique BlockName definition and ten references')
    definition = extract_function(source, DEFINITION)
    signature = definition.split('{', 1)[0]
    if product:
        enum = rf'(?m)^#\[repr\(u8\)\]\n^enum {ENUM} \{{([^}}]+)\}}\n(?={re.escape(DEFINITION)})'
        matches = list(re.finditer(enum, source))
        if len(matches) != 1 or compact(matches[0][1]).rstrip(',').split(',') != [site[1] for site in SITES]:
            raise ValueError('expected the private BlockName enum and its ten variants')
        source = source[:matches[0].start()] + source[matches[0].end():]
        params = compact(signature.split('(', 1)[1]).removesuffix(')').rstrip(',').split(',')
        types = ['*mutcf_flattener', UINT, ENUM, UINT, UINT]
        if (any(token in definition for token in ('...', 'VaList', 'vprintf', 'snprintf'))
                or definition.count('super::vkd3d_shader_main::vkd3d_string_buffer_resize') != 1
                or [param.partition(':')[2] for param in params] != types):
            raise ValueError('expected the fixed BlockName definition')
    elif '...' not in signature:
        raise ValueError('expected the original variadic BlockName definition')
    caller = extract_function(source, CALLER)
    return source.replace(definition, '\x00block-name-definition\x00', 1).replace(
        caller, normalize_calls(caller, product=product), 1)


def translation(root, *, block):
    result = json.loads((root / 'result.json').read_bytes())
    transpile = result.get('transpile', {})
    command = transpile.get('command', [])
    if (result.get('complete_translation') is not True or transpile.get('exit_code') != 0
            or result.get('translation_only') is not True
            or result.get('translation_units') != len(UNITS)
            or sorted(result.get('translated_sources', [])) != list(UNITS)
            or set(result.get('input_sha256', {})) != set(UNITS)
            or '--lower-member-name-cb' not in command or ('--lower-block-name' in command) != block
            or '--lower-preproc-error' in command
            or command[-1] != str(root / 'compile_commands.json')):
        raise ValueError(f'{root.name} lacks a complete all24 product translation')
    return result, raw_files(root, result)


def raw_files(root, result):
    raw = root / 'rust-raw'
    files = {p.relative_to(raw): p for p in raw.rglob('*') if p.is_file()}
    units = {Path('src', Path(unit).parent.name.replace('-', '_'),
                  Path(unit).stem.replace('.', '_') + '.rs') for unit in UNITS}
    expected = units | {unit.with_suffix('.variadic.json') for unit in units}
    expected.update(map(Path, ('Cargo.toml', 'build.rs', 'lib.rs', 'rust-toolchain.toml')))
    if (expected - files.keys()
            or {str(name): digest(path) for name, path in files.items()} != result.get('raw_sha256')):
        raise ValueError(f'{root.name} lacks the live all24 output files or matching hashes')
    return files


def compare(baseline, candidate):
    prior, original = translation(baseline, block=False)
    joint, lowered = translation(candidate, block=True)
    prior_command, joint_command = prior['transpile']['command'], joint['transpile']['command']
    paired_source = str(baseline.parent / 'result/source')
    if (prior['input_sha256'] != joint['input_sha256']
            or prior.get('paired_source_root') != paired_source or joint.get('paired_source_root') != paired_source
            or prior_command[0] != joint_command[0]
            or Path(prior_command[-1]).read_bytes() != Path(joint_command[-1]).read_bytes()):
        raise ValueError('BlockName comparison requires the same all24 source tree, database, and compiler')
    if original.keys() != lowered.keys():
        raise ValueError('BlockName output file inventory differs')
    for name in sorted(original):
        before, after = original[name].read_bytes(), lowered[name].read_bytes()
        if name == IR:
            before = normalize_ir(before.decode(), product=False)
            after = normalize_ir(after.decode(), product=True)
        elif name == MAIN:
            anchor = b'\n' + RESIZE.encode()
            if before.count(anchor) != 1:
                raise ValueError('expected one original private resize definition')
            before = before.replace(anchor, b'\npub(crate) ' + RESIZE.encode(), 1)
        if before != after:
            raise ValueError('generated output outside BlockName differs: ' + str(name))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    args = parser.parse_args()
    compare(args.baseline.resolve(), args.candidate.resolve())
    print('All 24 units match outside the BlockName definition, private enum, ten calls, and resize visibility.')
