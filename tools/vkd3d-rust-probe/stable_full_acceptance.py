"""Accept an untouched Linux x64 stable shader archive against a native build of its C inputs."""
import argparse
from contextlib import ExitStack, contextmanager
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys

from block_name_state import PROBE_FLAGS, require_syntax, translation_receipt
from check_shader_inputs import require
from full_compiler import UNITS, digest, source_manifest, stable_env, verify_cursor_tool
from member_name_lowering import loads, sha
from probe import check_paired_baseline, compilation_entries, run
from shader_matrix import compare, run_case
from stable_scan_acceptance import SCAN_SYMBOLS, compare_scan

HERE = Path(__file__).resolve().parent
DRIVER = HERE / 'fixtures/stable-full/driver.c'
LOWERING_FLAG = '--lower-stable-variadics'
REVIEWED_PATCH = HERE / 'patches/c2rust-stable-variadics-product.patch'
TOOLCHAIN = '1.95.0'
TARGET = 'x86_64-unknown-linux-gnu'
REQUIRED_SYMBOLS = {
    'vkd3d_shader_compile', 'vkd3d_shader_preprocess', 'vkd3d_shader_set_log_callback',
    'vkd3d_shader_free_shader_code', 'vkd3d_shader_free_messages',
}
SYSTEM_NEEDED = {'libc.so.6', 'libm.so.6', 'libgcc_s.so.1', 'libpthread.so.0', 'libdl.so.2', 'librt.so.1'}


def source_inputs(source, original):
    inputs = {str(path.relative_to(source)): digest(path)
              for directory in ('libs/vkd3d-common', 'libs/vkd3d-shader')
              for path in (source / directory).glob('*.c')}
    require(sorted(inputs) == list(UNITS), 'expected all 24 configured C translation units')
    headers = {str(path): digest(path)
               for directory in (source / 'include', source / 'libs',
                                 original.parent / 'hdr/include', original.parent / 'spv/include')
               for path in directory.rglob('*.h')}
    return inputs, headers


def bind_cmp_receipt(receipt, original, source, tool, clang):
    path_key = 'stable_variadics_cmp_receipt'
    hash_key = path_key + '_sha256'
    keys = {path_key, hash_key}
    if keys.isdisjoint(receipt):
        return {}
    require(keys <= receipt.keys() and all(isinstance(receipt[key], str) for key in keys),
            'missing CMP receipt path or hash')
    path = Path(receipt[path_key])
    expected = receipt[hash_key]
    require(path.is_absolute() and path.resolve() == path and digest(path) == expected,
            'CMP receipt path or bytes differ from translation receipt')
    from cmp_input import verify_cmp_binding
    fixed = verify_cmp_binding(path, original=original, source=source, transpiler=tool, clang=clang)
    require(digest(path) == expected, 'CMP receipt changed during verification')
    return {**{key: receipt[key] for key in keys}, 'fixed_cmp_reference': {
        'contract_id': fixed['contract_id'],
        'native_library': fixed['native_library'],
        'native_identity': fixed['native_identity'],
        'replay_status': 'not_run',
    }}


def translations(product, tool, cc):
    scanned = loads((product / 'result.json').read_bytes())
    verify_cursor_tool(tool, stable_variadics_product=True)
    tool_hash = digest(tool)
    original = Path(scanned['source'])
    source = Path(scanned['paired_source_root'])
    baseline = source.parent
    require(original.is_absolute() and original.resolve() == original and source.resolve() == source
            and source == baseline / 'source' and baseline.parent == product.parent and baseline != product
            and original != source and source.is_dir(), 'live sibling paired source is required')
    cmp_binding = bind_cmp_receipt(scanned, original, source, tool, cc)
    flags = (*PROBE_FLAGS, LOWERING_FLAG)
    if cmp_binding:
        flags += ('--stable-variadics-cmp-receipt', cmp_binding['stable_variadics_cmp_receipt'])
    receipt = translation_receipt(product, tool, flags, 'stable compiler candidate')
    require(receipt == scanned and receipt['transpiler_sha256'] == {'before': tool_hash, 'after': tool_hash},
            'candidate receipt changed or transpiler bytes differ')
    inputs, headers = source_inputs(source, original)
    require(inputs == receipt['input_sha256'] == source_inputs(original, original)[0]
            and headers == receipt['header_sha256'], 'candidate source or header hashes differ')
    entries = compilation_entries(source, original, cc)
    database = check_paired_baseline(baseline, original, entries, inputs, headers, tool, transpiler_sha256=tool_hash)
    require((product / 'compile_commands.json').read_bytes() == database,
            'candidate compiler commands differ from the ordinary paired translation')
    ordinary = translation_receipt(baseline, tool, PROBE_FLAGS, 'ordinary paired baseline')
    require_syntax(ordinary, baseline, entries)
    require_syntax(receipt, product, entries)
    raw = product / 'rust-raw'
    manifest = source_manifest(raw)
    expected = {f'src/{Path(unit).parent.name.replace("-", "_")}/{Path(unit).stem.replace(".", "_")}.rs'
                for unit in UNITS}
    require(manifest == receipt['raw_sha256'] and expected <= manifest.keys()
            and sorted(name for name in manifest if name.endswith('.rs')) == sorted(receipt['rust_files']),
            'raw compiler bytes or complete emitted Rust module inventory differ')
    require(not any(path.is_symlink() for path in raw.rglob('*')), 'candidate raw tree must contain real files')
    return source, original, raw, manifest, cmp_binding


def tool_path(name):
    path = shutil.which(name)
    require(path is not None, f'missing tool: {name}')
    return Path(path).resolve()


def run_checked(command, log, commands, **kwargs):
    step = run([str(arg) for arg in command], log, **kwargs)
    commands.append(step)
    require(step['exit_code'] == 0 and not step['timed_out'], f'command failed; see {log}')
    return log.read_text()


def native_archive(source, original, cc, artifacts, commands):
    directory = artifacts / 'native-objects'
    directory.mkdir()
    archive = artifacts / 'libvkd3d-native-oracle.a'
    objects = []
    for i, entry in enumerate(compilation_entries(source, original, cc)):
        obj = directory / (Path(entry['file']).name + '.o')
        run_checked([*entry['arguments'], '-O0', '-o', obj], directory / f'{i:02}.log',
                    commands, cwd=source, timeout=90)
        objects.append(obj)
    run_checked([tool_path('ar'), 'rcs', archive, *objects], artifacts / 'native-archive.log', commands, timeout=60)
    return archive


def compile_driver(archive, native_archive_path, source, cc, artifacts, commands, name, *,
                   driver=DRIVER, link_flags=()):
    binary = artifacts / (name + '-driver')
    link_map = artifacts / (name + '.map')
    run_checked([cc, '-std=c11', '-I', source / 'include', driver, archive, '-lm', '-pthread', '-ldl',
                 f'-Wl,-Map={link_map}', *link_flags, '-o', binary], artifacts / (name + '-link.log'), commands, timeout=120)
    linked = link_map.read_text()
    require(str(archive) + '(' in linked, f'{name} link map did not consume the requested archive')
    if name == 'rust':
        require(str(native_archive_path) not in linked and not re.search(r'libvkd3d[^\s(]*\.(?:a|so)', linked),
                'Rust driver link map references a native vkd3d library')
    dynamic = run_checked([tool_path('readelf'), '-dW', binary], artifacts / (name + '-readelf.log'),
                          commands, timeout=60)
    validate_dynamic(dynamic)
    defined = run_checked([tool_path('nm'), '-g', '--defined-only', binary], artifacts / (name + '-symbols.log'),
                          commands, timeout=60)
    endpoints = (REQUIRED_SYMBOLS if driver == DRIVER else SCAN_SYMBOLS | {
        'vkd3d_shader_free_messages',
    })
    require(endpoints <= global_definitions(defined), f'{name} driver is missing public shader definitions')
    return binary


def validate_dynamic(table):
    dependencies = set(re.findall(r'\(NEEDED\)[^\n]*\[([^\]]+)\]', table))
    require('libc.so.6' in dependencies and dependencies <= SYSTEM_NEEDED
            and '(RPATH)' not in table and '(RUNPATH)' not in table,
            f'driver must depend only on Linux system libraries: {sorted(dependencies)}')


def global_definitions(symbols):
    return set(re.findall(r' (?:T|D|B|R) (\w+)$', symbols, re.M))


def audit_archive(archive, artifacts, commands):
    nm = tool_path('nm')
    contents = run_checked([tool_path('ar'), 't', archive], artifacts / 'rust-archive-members.log',
                           commands, timeout=60)
    require(contents and all(name.endswith('.o') and 'vkd3d' not in name.lower()
                             for name in contents.splitlines()),
            'Rust static archive contains an unexpected object member')
    defined = run_checked([nm, '-A', '-g', '--defined-only', archive], artifacts / 'rust-archive-symbols.log',
                          commands, timeout=60)
    undefined = run_checked([nm, '-u', archive], artifacts / 'rust-archive-undefined.log',
                            commands, timeout=60)
    validate_archive_symbols(defined, undefined)


def validate_archive_symbols(defined, undefined):
    endpoints = REQUIRED_SYMBOLS | SCAN_SYMBOLS
    require(endpoints <= global_definitions(defined), 'Rust archive is missing public shader definitions')
    definitions = re.findall(r'^.+?:(\S+):[\da-f]+ T (vkd3d_\w+)$', defined, re.M)
    for symbol in {name for _, name in definitions} | endpoints:
        owners = [obj for obj, name in definitions if name == symbol]
        require(len(owners) == 1 and owners[0].startswith('rust-') and owners[0].endswith('.rcgu.o'),
                f'{symbol} must be defined in exactly one emitted Rust codegen object')
    unresolved = set(re.findall(r'\bU (vkd3d_\w+)$', undefined, re.M)) - global_definitions(defined)
    require(not unresolved, f'Rust archive requires external vkd3d definitions: {sorted(unresolved)}')


@contextmanager
def offline_registry(cargo_home, cache):
    registry = cargo_home / 'registry'
    registry.mkdir()
    with ExitStack() as cleanup:
        for part in ('index', 'cache'):
            item = cache / part
            require(item.is_dir(), f'offline Cargo registry {part} missing')
            link = registry / part
            link.symlink_to(item.resolve(), target_is_directory=True)
            cleanup.callback(link.unlink)
        yield


def build_rust(raw, manifest, args, artifacts, commands):
    # Cargo creates a lock file when the emitter provides none. All emitted bytes stay unchanged.
    working = artifacts / 'rust-crate'
    shutil.copytree(raw, working)
    require(source_manifest(working) == manifest, 'working Rust source differs from raw emission')
    require(all(Path(name).suffix in ('.rs', '.toml', '.json', '.lock') and '.cargo' not in Path(name).parts
                for name in manifest), 'emitted Rust tree has files outside Cargo source and metadata')
    target = artifacts / 'rust-target'
    cargo_home = artifacts / 'cargo-home'
    cargo_home.mkdir()
    env = stable_env(target)
    for name in tuple(env):
        if name.startswith(('CARGO_', 'RUSTUP_')) and name not in ('CARGO_TARGET_DIR', 'RUSTUP_HOME'):
            del env[name]
    for name in ('RUSTC', 'RUSTDOC', 'RUSTC_WORKSPACE_WRAPPER', 'BASH_ENV', 'ENV', 'LD_PRELOAD', 'LD_LIBRARY_PATH'):
        env.pop(name, None)
    denied = artifacts / 'deny-native-tools'
    denied.mkdir()
    reject = '#!/bin/sh\nprintf "%s\\n" "$0" >> "$SHADER_NATIVE_DENIALS"\nexit 1\n'
    for name in ('cc', 'c++', 'gcc', 'g++', 'clang', 'clang++'):
        script = denied / name
        script.write_text(reject)
        script.chmod(0o755)
    denials = artifacts / 'rust-native-denials.log'
    env.update(CARGO_HOME=str(cargo_home), PATH=str(denied) + os.pathsep + env['PATH'],
               SHADER_NATIVE_DENIALS=str(denials), CC=str(denied / 'cc'), CXX=str(denied / 'c++'))
    # Proc macros and Rust build scripts still need to link with the system linker.
    env['CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER'] = str(args.clang)
    version = run_checked(['rustc', '+' + TOOLCHAIN, '-vV'], artifacts / 'rustc.log', commands,
                          env=env, cwd=working, timeout=60)
    require('host: x86_64-unknown-linux-gnu\n' in version and f'release: {TOOLCHAIN}\n' in version,
            'the pinned stable x86_64 Linux GNU toolchain is required')
    cargo = ['cargo', '+' + TOOLCHAIN]
    with offline_registry(cargo_home, args.cargo_cache / 'registry'):
        if 'Cargo.lock' not in manifest:
            run_checked([*cargo, 'generate-lockfile', '--offline'], artifacts / 'cargo-lock.log',
                        commands, env=env, cwd=working, timeout=60)
        metadata = run_checked([*cargo, 'metadata', '--offline', '--locked', '--format-version', '1'],
                               artifacts / 'cargo-metadata.json', commands, env=env, cwd=working, timeout=60)
        packages = json.loads(metadata)['packages']
        owners = [p for p in packages if Path(p['manifest_path']) == working / 'Cargo.toml']
        require(len(owners) == 1 and owners[0]['name'] == 'rust'
                and {d['name'] for d in owners[0]['dependencies']} <= {'c2rust-bitfields', 'libc'},
                'unexpected emitted crate or dependency')
        require(all(p['links'] is None and (p in owners or p['source'] == 'registry+https://github.com/rust-lang/crates.io-index')
                    for p in packages), 'Rust build dependencies must be registry crates without native link declarations')
        run_checked([*cargo, 'build', '--offline', '--locked', '--release', '--target', 'x86_64-unknown-linux-gnu'],
                    artifacts / 'cargo-build.log', commands, env=env, cwd=working, timeout=900)
    require(not denials.exists(), 'Cargo attempted native compiler execution')
    copied = source_manifest(working)
    if 'Cargo.lock' not in manifest:
        copied.pop('Cargo.lock')
    require(copied == manifest and source_manifest(raw) == manifest, 'Cargo modified the emitted Rust source')
    archives = list((target / 'x86_64-unknown-linux-gnu/release').glob('*.a'))
    require(len(archives) == 1 and archives[0].name == 'librust.a', 'exact generated static archive is required')
    return archives[0], digest(working / 'Cargo.lock')


def compare_preprocessor(native, rust, artifacts, run_case_step):
    directory = artifacts / 'preprocess'
    directory.mkdir()
    cases = (('expand', b'#define VALUE 7\nfloat x = VALUE;\n', None),
             ('error_directive', b'#error error-bytes%\xff\x80X\n', b'E4001'),
             ('syntax_error', b'#define\n', b'E4000'),
             ('include_order', b'#include "nested.h"\n#error later\n', b'E4002'))
    rows = []
    for name, data, diagnostic in cases:
        shader = directory / (name + '.hlsl')
        shader.write_bytes(data)
        row = {'name': name, 'target': 0, 'profile': 'vs_3_0', 'input_sha256': digest(shader)}
        run_case(rust, None, directory, shader, row, run_case_step, native_binary=native)
        expected = -4 if diagnostic else 0
        modes = ('native', 'rust') if rust else ('native',)
        outputs = [directory / f'{name}.{mode}' for mode in modes]
        def files(suffix):
            return [path.with_suffix(path.suffix + suffix).read_bytes() for path in outputs]
        if (diagnostic and row['status'] == 'compile_failure'
                and row['return_codes'] == [str(expected)] * len(modes) and not any(files(''))
                and row['callbacks_equal'] and row['diagnostics_equal']
                and all(diagnostic in value for value in files('.diagnostics'))
                and all(diagnostic in value for value in files('.callback'))):
            row['status'] = 'expected_rejection'
            if name == 'error_directive':
                payload = b'error-bytes%\xff\x80X'
                if not all(payload in value for value in files('.diagnostics') + files('.callback')):
                    row['status'] = 'unexpected_diagnostic_bytes'
            if name == 'include_order':
                trace = files('.callback')[0]
                events = (b'open 0:nested.h', b'open 1:missing%\xff.h', b'E4002', b'close\n', b'E4001')
                offsets = [trace.find(event) for event in events]
                if -1 in offsets or offsets != sorted(offsets):
                    row['status'] = 'unexpected_callback_order'
        elif not diagnostic and row['status'] == 'success' and b'float x = 7 ;' not in files('')[0]:
            row['status'] = 'unexpected_output'
        rows.append(row)
    return rows


def acceptance_scope(product, cmp_binding):
    if cmp_binding:
        status, profile = 'normalized_runtime_success', 'cmp_normalized'
    elif product:
        status, profile = 'canonical_parity_success', 'canonical'
    else:
        status, profile = 'native_only_success', 'native_only'
    return status, {
        'target': TARGET,
        'source_profile': profile,
        'native_reference': 'fresh_c_archive',
        'fixed_cmp_replay': 'not_run',
        'production_ready': False,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument('--product', type=Path, help='live all-unit translation-only product directory')
    modes.add_argument('--native-only', type=Path, metavar='CONFIGURED_SOURCE')
    parser.add_argument('--tool', type=Path, help='verified c2rust-transpile executable')
    parser.add_argument('--clang', default='clang')
    parser.add_argument('--cargo-cache', type=Path, default=Path.home() / '.cargo')
    parser.add_argument('--artifacts', required=True, type=Path)
    args = parser.parse_args()
    if args.product and not args.tool:
        parser.error('--product requires --tool')
    require(sys.platform == 'linux' and platform.machine() == 'x86_64', 'this gate requires Linux x64')
    args.clang = tool_path(args.clang)
    output = args.artifacts.resolve()
    output.mkdir(parents=True, exist_ok=False)
    commands = []
    result = {'status': 'incomplete', 'commands': commands, 'scan_reflection': 'not_run',
              'application_integration': 'not_run', 'four_host_abi': 'separate_gate'}
    try:
        cmp_binding = {}
        if args.product:
            product = args.product.resolve()
            tool = args.tool.resolve()
            source, original, raw, manifest, cmp_binding = translations(product, tool, args.clang)
            result.update(cmp_binding)
            result['translation_receipt_sha256'] = digest(product / 'result.json')
            result['compile_commands_sha256'] = digest(product / 'compile_commands.json')
            result['transpiler_sha256'] = digest(tool)
            result['tool_source_receipt_sha256'] = digest(tool.parent.parent / 'source-receipt.json')
            result['reviewed_patch_sha256'] = digest(REVIEWED_PATCH)
            result['raw_sha256'] = manifest
        else:
            source = original = args.native_only.resolve()
        success_status, result['scope'] = acceptance_scope(args.product, cmp_binding)
        c_inputs, headers = source_inputs(source, original)
        result['native_sources'] = {'c': c_inputs, 'headers': headers}
        result['driver_source_sha256'] = digest(DRIVER)
        result['c_compiler_sha256'] = digest(args.clang)
        native = native_archive(source, original, args.clang, output, commands)
        native_driver = compile_driver(native, native, source, args.clang, output, commands, 'native')
        result['native_archive_sha256'] = digest(native)
        result['native_driver_sha256'] = digest(native_driver)
        database_bytes = (json.dumps(compilation_entries(source, original, args.clang), indent=2) + '\n').encode()
        result['native_fingerprint'] = {
            'reference': result['scope']['native_reference'],
            'target': TARGET,
            'source_profile': result['scope']['source_profile'],
            'source': str(source),
            'original': str(original),
            'source_manifest_sha256': sha(json.dumps(result['native_sources'], sort_keys=True).encode()),
            'compile_commands_sha256': sha(database_bytes),
            'c_compiler': str(args.clang),
            'c_compiler_sha256': result['c_compiler_sha256'],
            'archive_sha256': result['native_archive_sha256'],
            'driver_sha256': result['native_driver_sha256'],
        }
        rust = rust_driver = None
        if args.product:
            rust, lock = build_rust(raw, manifest, args, output, commands)
            audit_archive(rust, output, commands)
            rust_driver = compile_driver(rust, native, source, args.clang, output, commands, 'rust')
            require(digest(rust) != digest(native) and digest(rust_driver) != digest(native_driver),
                    'Rust and native comparison binaries must be independent')
            result['rust_archive_sha256'] = digest(rust)
            result['rust_driver_sha256'] = digest(rust_driver)
            result['cargo_lock_sha256'] = lock

        def runtime(command, log, **kwargs):
            env = {k: v for k, v in os.environ.items()
                   if k not in ('VKD3D_SHADER_DUMP_PATH', 'LD_PRELOAD', 'LD_LIBRARY_PATH', 'LD_AUDIT')}
            env.update(VKD3D_DEBUG='warn', VKD3D_SHADER_DEBUG='warn', LC_ALL='C')
            return run(command, log, env=env, **kwargs)

        matrix = compare(rust_driver, None, output, runtime, native_binary=native_driver)
        result['matrix'] = matrix
        pp = compare_preprocessor(native_driver, rust_driver, output, runtime)
        result['preprocessing'] = pp
        scan = compare_scan(native, rust, source, args.clang, output, commands, compile_driver, runtime)
        result['scan_reflection'] = scan
        result['corpus_sha256'] = {kind: source_manifest(output / kind) for kind in ('matrix', 'preprocess', 'scan')}
        require(source_inputs(source, original) == (c_inputs, headers),
                'native compiler inputs changed while running the comparison')
        if 'stable_variadics_cmp_receipt' in result:
            require(digest(Path(result['stable_variadics_cmp_receipt'])) == result['stable_variadics_cmp_receipt_sha256'],
                    'CMP receipt changed while running the comparison')
        require(matrix['status'] == ('success' if args.product else 'native_only_success')
                and len(matrix['cases']) == 48 and len(matrix['negative_controls']) == 2
                and [row['status'] for row in pp] == ['success'] + ['expected_rejection'] * 3,
                'public shader corpus differs; see case logs')
        expected_status = 'success' if args.product else 'native_only_success'
        require(scan['status'] == expected_status, 'public shader scan corpus differs; see scan logs')
        result['status'] = success_status
        return 0
    except (RuntimeError, ValueError, OSError, KeyError) as error:
        result['failure'] = str(error)
        print(str(error), file=sys.stderr)
        return 1
    finally:
        (output / 'result.json').write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    raise SystemExit(main())
