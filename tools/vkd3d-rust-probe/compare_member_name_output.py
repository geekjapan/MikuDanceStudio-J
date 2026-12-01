"""Verify the generated MemberName definition, call, and unrelated Rust output."""
import argparse
from pathlib import Path
import re

from member_name_lowering import SYMBOL, extract_function

SPIRV = Path('src/vkd3d_shader/spirv.rs')
ARG = r'c2rust_member_name_arg\w*'
BASELINE_ARGUMENTS = (r'\s*builder,\s*struct_id,\s*j as uint32_t,'
                      r'\s*b"cb%u\\0"\.as_ptr\(\) as \*const ::core::ffi::c_char,'
                      r'\s*reg_idx\s*,?\s*')


def without_target(source, *, product):
    definition = extract_function(source, 'unsafe extern "C" fn ' + SYMBOL + '(')
    if source.count(definition) != 1:
        raise ValueError('expected a unique emitted MemberName definition')
    signature = definition.split('{', 1)[0]
    if product:
        if any(token in definition for token in ('...', 'VaList', 'vsnprintf')):
            raise ValueError('emitted MemberName definition still uses variadic formatting')
        params = signature.split('(', 1)[1].rsplit(')', 1)[0].strip().rstrip(',')
        if len(params.split(',')) != 4:
            raise ValueError('emitted MemberName definition requires four typed parameters')
    if not product and '...' not in signature:
        raise ValueError('baseline MemberName definition must be variadic')

    source = source.replace(definition, '\x00member-name-definition\x00', 1)
    arguments = r'\s*' + r'\s*,\s*'.join([ARG] * 4) + r'\s*,?\s*' if product else BASELINE_ARGUMENTS
    call = rf'(?m)^([ \t]+){SYMBOL}\({arguments}\);'
    sites = list(re.finditer(call, source))
    if len(sites) != 1 or len(re.findall(rf'\b{SYMBOL}\b', source)) != 1:
        raise ValueError('expected a unique emitted MemberName call')
    site = sites[0]
    start = site.start()
    if product:
        indent = re.escape(site.group(1))
        locals_ = list(re.finditer(rf'{indent}let ({ARG}): [^\n;]+ = [^;]+;\n', source))
        if len(locals_) != 4 or any(a.end() != b.start() for a, b in zip(locals_, locals_[1:])):
            raise ValueError('expected four adjacent typed MemberName argument bindings')
        if locals_[-1].end() != start or [m.group(1) for m in locals_] != re.findall(ARG, site[0]):
            raise ValueError('MemberName argument bindings and call order differ')
        start = locals_[0].start()
    return source[:start] + '\x00member-name-call\x00' + source[site.end():]


def compare(baseline, candidate, *, member_name_product=True):
    def outputs(root):
        return {p.relative_to(root): p for p in root.rglob('*') if p.is_file()
                and (p.suffix == '.rs' or p.name in {'Cargo.toml', 'Cargo.lock', 'config.toml', 'rust-toolchain.toml'})}

    original = outputs(baseline)
    lowered = outputs(candidate)
    if original.keys() != lowered.keys() or SPIRV not in original:
        raise ValueError('generated Rust source or build-file inventory differs')
    for path in sorted(original):
        before, after = original[path].read_bytes(), lowered[path].read_bytes()
        if member_name_product and path == SPIRV:
            before = without_target(before.decode(), product=False)
            after = without_target(after.decode(), product=True)
        if before != after:
            raise ValueError('generated Rust outside MemberName differs: ' + str(path))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('product', type=Path)
    parser.add_argument('--diagnostic-common-plan', action='store_true')
    args = parser.parse_args()
    compare(args.baseline, args.product, member_name_product=not args.diagnostic_common_plan)
    if args.diagnostic_common_plan:
        print('Generated Rust and build files match with the diagnostic common plan enabled.')
    else:
        print('Generated Rust differs only at the MemberName definition and call.')
