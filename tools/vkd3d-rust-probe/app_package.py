"""Link an admitted Rust shader archive and test the Linux x64 application loader."""
import argparse
import csv
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys
import tomllib

from check_shader_inputs import require
from full_compiler import UNITS, digest, stable_env
from member_name_lowering import loads, sha
from probe import run

ROOT = Path(__file__).resolve().parents[2]
LIBRARY = 'libvkd3d-shader.so.1'
SYMBOLS = (
    'vkd3d_shader_get_version',
    'vkd3d_shader_compile',
    'vkd3d_shader_scan',
    'vkd3d_shader_free_scan_signature_info',
    'vkd3d_shader_free_scan_descriptor_info',
    'vkd3d_shader_free_shader_code',
    'vkd3d_shader_free_messages',
)
SYSTEM_LIBRARIES = {
    'libc.so.6', 'libm.so.6', 'libgcc_s.so.1', 'libpthread.so.0',
    'libdl.so.2', 'librt.so.1', 'ld-linux-x86-64.so.2',
}
REFLECTION = {('ps_3_0', 'PS'): 'MaterialDiffuse=c0',
              ('vs_3_0', 'VS'): 'WorldViewProjMatrix=c0+4'}


def admitted_archive(raw_receipt, expected_hash, archive):
    receipt_hash = sha(raw_receipt)
    require(receipt_hash == expected_hash, 'admission receipt SHA-256 differs from the reviewed receipt')
    receipt = loads(raw_receipt)
    require(receipt['status'] == 'success' and sorted(receipt['native_sources']['c']) == list(UNITS)
            and receipt['matrix']['status'] == receipt['scan_reflection']['status'] == 'success',
            'successful all-24-unit Rust runtime admission is required')
    archive_hash = digest(archive)
    require(archive_hash == receipt['rust_archive_sha256'] != receipt['native_archive_sha256'],
            'archive does not match the admitted Rust compiler')
    return archive_hash


def validate_dynamic(table, name):
    dependencies = set(re.findall(r'\(NEEDED\)[^\n]*\[([^\]]+)\]', table))
    require('libc.so.6' in dependencies and dependencies <= SYSTEM_LIBRARIES
            and '(RPATH)' not in table and '(RUNPATH)' not in table,
            f'{name} has unexpected runtime dependencies: {sorted(dependencies)}')
    return sorted(dependencies)


def validate_contract(contract):
    lines = contract.read_text().splitlines()
    require(lines[:3] == ['mds-shader-contracts-v2', 'compiler\tvkd3d-shader 2.1',
                          'includes\tproduction-active-only'], 'unexpected shader contract header')
    rows = list(csv.DictReader(lines[3:], delimiter='\t'))
    require(len(rows) == len(REFLECTION)
            and {(row['profile'], row['entry']) for row in rows} == REFLECTION.keys(),
            'the pixel and vertex shader must both run')
    for row in rows:
        expected = 'OK ' + REFLECTION[row['profile'], row['entry']]
        require(row['file'] == 'objects.fx' and not row['error'] and row['reflection_origin'] == 'ctab'
                and row['reflection'] == row['probe'] == expected
                and row['scan'].startswith('OK ') and ';in:' in row['scan'] and ';out:' in row['scan']
                and all(row[field] == 'OK ' for field in
                        ('spirv', 'wgsl', 'msl', 'hlsl', 'coverage', 'reparse')),
                f'compile, scan, or reflection differs for {row["profile"]} {row["entry"]}')


def package(args, output, result):
    archive = args.archive.resolve()
    archive_hash = admitted_archive(args.admission.read_bytes(), args.admission_sha256, archive)
    result.update(admission_sha256=args.admission_sha256, rust_archive_sha256=archive_hash)
    target = Path(os.environ.get('CARGO_TARGET_DIR', output / 'target')).resolve()
    env = stable_env(target)
    for key in ('MDS_VKD3D_LIB', 'LD_PRELOAD', 'LD_AUDIT', 'LD_LIBRARY_PATH', 'VKD3D_SHADER_DUMP_PATH',
                'RUSTUP_TOOLCHAIN', 'RUSTC', 'CARGO_BUILD_TARGET'):
        env.pop(key, None)
    env.update(LC_ALL='C', VKD3D_DEBUG='warn', VKD3D_SHADER_DEBUG='warn')

    def checked(command, log, *, cwd=output, timeout=60, exit_code=0):
        path = output / log
        step = run([str(arg) for arg in command], path, cwd=cwd, env=env, timeout=timeout)
        result['commands'].append(step)
        require(not step['timed_out'] and step['exit_code'] == exit_code,
                f'exit {step["exit_code"]}, expected {exit_code}; see {path}')
        return path.read_text()

    stage = output / 'app'
    stage.mkdir()
    library = stage / LIBRARY
    exports = output / 'exports.map'
    exports.write_text('{ global: ' + '; '.join(SYMBOLS) + '; local: *; };\n')
    link_map = output / 'link.map'
    # The linker consumes Rust objects from the admitted archive. No C source enters this step.
    checked(['cc', '-shared', '-Wl,-z,defs', '-Wl,-soname,' + LIBRARY,
         f'-Wl,--version-script={exports}', f'-Wl,-Map={link_map}',
         *(f'-Wl,--require-defined={symbol}' for symbol in SYMBOLS),
         archive, '-lm', '-pthread', '-ldl', '-o', library],
        'link.log')
    require(digest(archive) == archive_hash and str(archive) + '(' in link_map.read_text(),
            'link did not consume the exact admitted archive')
    symbols = checked(['nm', '-D', '--defined-only', library], 'symbols.log')
    require({line.split()[-1] for line in symbols.splitlines()} == set(SYMBOLS),
            'shared library must export exactly the application shader ABI')
    library_hash = digest(library)
    result['shared_library_sha256'] = library_hash

    workspace = ROOT / 'rust'
    toolchain = tomllib.loads((workspace / 'rust-toolchain.toml').read_text())['toolchain']['channel']
    checked(['cargo', '+' + toolchain, 'build', '--locked', '-p', 'mds-shader', '--bin', 'mds-shader'],
            'cargo.log', cwd=workspace, timeout=900)
    cli = stage / 'mds-shader'
    shutil.copy2(target / 'debug/mds-shader', cli)
    result['cli_sha256'] = digest(cli)
    result['dynamic_dependencies'] = {}
    for binary in (library, cli):
        table = checked(['readelf', '-dW', binary], binary.name + '.dynamic.log')
        result['dynamic_dependencies'][binary.name] = validate_dynamic(table, binary.name)

    fixture_dir = output / 'fixture'
    fixture_dir.mkdir()
    fixture = fixture_dir / 'objects.fx'
    shutil.copy2(ROOT / 'tests/fixtures/rust/mme/effects/objects.fx', fixture)
    result['fixture_sha256'] = digest(fixture)
    contract = output / 'contracts.tsv'
    command = [cli, 'corpus', '--list', '--errors', '--manifest', contract, fixture_dir]

    linked = output / LIBRARY
    library.rename(linked)
    missing = checked(command, 'missing-library.log', exit_code=1)
    require('vkd3d-shader not found:' in missing and f'put {LIBRARY} next to {cli}' in missing
            and not contract.exists(), 'missing-library control did not fail at the default loader')
    linked.rename(library)
    captured = checked(command, 'corpus.log')
    require(f'loaded vkd3d-shader 2.1 from {library}' in captured.splitlines()
            and digest(library) == library_hash, 'CLI did not load the exact staged Rust shader library')
    validate_contract(contract)
    result['contracts_sha256'] = digest(contract)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--admission', type=Path, required=True, help='stable_full_acceptance.py result.json')
    parser.add_argument('--admission-sha256', required=True, help='SHA-256 of the independently reviewed receipt')
    parser.add_argument('--archive', type=Path, required=True, help='librust.a from the reviewed run')
    parser.add_argument('--artifacts', type=Path, required=True, help='new output directory')
    args = parser.parse_args()
    if sys.platform != 'linux' or platform.machine() != 'x86_64':
        parser.error('this package proof requires Linux x64')
    output = args.artifacts.resolve()
    output.mkdir(parents=True, exist_ok=False)
    result = {'status': 'incomplete', 'target': 'x86_64-unknown-linux-gnu', 'commands': []}
    try:
        package(args, output, result)
        result['status'] = 'success'
        print(f'Rust shader application package passed: {output / "app"}')
        return 0
    except (RuntimeError, ValueError, KeyError, TypeError, OSError) as error:
        result['failure'] = str(error)
        print(str(error), file=sys.stderr)
        return 1
    finally:
        (output / 'result.json').write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    raise SystemExit(main())
