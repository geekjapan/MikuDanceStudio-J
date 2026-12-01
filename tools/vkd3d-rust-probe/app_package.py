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
import tarfile
import tomllib

from app_render import LIBRARY, UnsupportedGpu, smoke
from check_shader_inputs import require
from full_compiler import digest, stable_env
from probe import run

ROOT = Path(__file__).resolve().parents[2]
SYMBOL_VERSION = 'VKD3D_1_0'
SYMBOLS = (
    'vkd3d_shader_build_varying_map',
    'vkd3d_shader_compile',
    'vkd3d_shader_convert_root_signature',
    'vkd3d_shader_find_signature_element',
    'vkd3d_shader_free_dxbc',
    'vkd3d_shader_free_messages',
    'vkd3d_shader_free_root_signature',
    'vkd3d_shader_free_scan_combined_resource_sampler_info',
    'vkd3d_shader_free_scan_descriptor_info',
    'vkd3d_shader_free_scan_signature_info',
    'vkd3d_shader_free_shader_code',
    'vkd3d_shader_free_shader_signature',
    'vkd3d_shader_get_supported_source_types',
    'vkd3d_shader_get_supported_target_types',
    'vkd3d_shader_get_version',
    'vkd3d_shader_parse_dxbc',
    'vkd3d_shader_parse_input_signature',
    'vkd3d_shader_parse_root_signature',
    'vkd3d_shader_preprocess',
    'vkd3d_shader_scan',
    'vkd3d_shader_serialize_dxbc',
    'vkd3d_shader_serialize_root_signature',
    'vkd3d_shader_set_log_callback',
)
SYSTEM_LIBRARIES = {
    'libc.so.6', 'libm.so.6', 'libgcc_s.so.1', 'libpthread.so.0',
    'libdl.so.2', 'librt.so.1', 'ld-linux-x86-64.so.2',
}
REFLECTION = {('ps_3_0', 'PS'): 'MaterialDiffuse=c0',
              ('vs_3_0', 'VS'): 'WorldViewProjMatrix=c0+4'}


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
    from stable_package_evidence import verify_package_shader_archive

    archive = args.archive.resolve()
    admission = verify_package_shader_archive(
        archive, expected_archive_sha256=args.archive_sha256, cmp_root=args.cmp_root.resolve(),
        report_sha256=args.cmp_report_sha256, manifest_sha256=args.cmp_manifest_sha256)
    archive_hash = admission['rust_archive_sha256']
    result['shader_admission'] = admission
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
    exports.write_text(SYMBOL_VERSION + ' { global: ' + '; '.join(SYMBOLS) + '; local: *; };\n')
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
    expected = {SYMBOL_VERSION, *(f'{symbol}@@{SYMBOL_VERSION}' for symbol in SYMBOLS)}
    require({line.split()[-1] for line in symbols.splitlines()} == expected,
            'shared library must export the original 23 versioned shader ABI functions')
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
    if args.app_package is not None:
        result['frame_dump'] = {}
        smoke(args.app_package.resolve(), args.app_package_sha256, output / 'app-render',
              result['frame_dump'], rust_library=library)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', type=Path, help='librust.a from the CMP-admitted run')
    parser.add_argument('--archive-sha256', help='SHA-256 of the admitted Rust archive')
    parser.add_argument('--cmp-root', type=Path, help='closed normalized runtime and fixed-native CMP output')
    parser.add_argument('--cmp-report-sha256', help='SHA-256 of the independently reviewed terminal CMP report')
    parser.add_argument('--cmp-manifest-sha256', help='SHA-256 of the independently reviewed CMP output manifest')
    parser.add_argument('--app-package', type=Path, help='Linux x64 packaged mds-app archive')
    parser.add_argument('--app-package-sha256', help='SHA-256 of the reviewed mds-app package')
    parser.add_argument('--native-oracle', action='store_true', help='run the unchanged native app package as a control')
    parser.add_argument('--artifacts', type=Path, required=True, help='new output directory')
    args = parser.parse_args()
    if sys.platform != 'linux' or platform.machine() != 'x86_64':
        parser.error('this package proof requires Linux x64')
    if (args.app_package is None) != (args.app_package_sha256 is None):
        parser.error('--app-package and --app-package-sha256 must be provided together')
    shader_inputs = (args.archive, args.archive_sha256, args.cmp_root, args.cmp_report_sha256,
                     args.cmp_manifest_sha256)
    if args.native_oracle:
        if not args.app_package or any(shader_inputs):
            parser.error('--native-oracle requires the app package and takes no Rust archive or CMP inputs')
    elif not all(shader_inputs):
        parser.error('Rust staging requires the archive and all reviewed CMP inputs')
    output = args.artifacts.resolve()
    output.mkdir(parents=True, exist_ok=False)
    result = {'status': 'incomplete', 'target': 'x86_64-unknown-linux-gnu', 'commands': []}
    try:
        if args.native_oracle:
            result['frame_dump'] = {}
            smoke(args.app_package.resolve(), args.app_package_sha256, output / 'app-render', result['frame_dump'])
            result['status'] = 'native_oracle_success'
        else:
            package(args, output, result)
            result['status'] = 'success' if args.app_package else 'shader_cli_success'
        print(f'{result["status"]}: {output}')
        return 0
    except UnsupportedGpu as error:
        result.update(status='unsupported_gpu', failure=str(error))
        print(str(error), file=sys.stderr)
        return 77
    except (RuntimeError, ValueError, KeyError, TypeError, OSError, ImportError, tarfile.TarError) as error:
        result['failure'] = str(error)
        print(str(error), file=sys.stderr)
        return 1
    finally:
        (output / 'result.json').write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    raise SystemExit(main())
