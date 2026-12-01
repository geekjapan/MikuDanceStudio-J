"""Run the full stable translator and finite Linux CMP oracle under one owner."""
import argparse
import json
import os
from pathlib import Path
import shutil
import sys

from cmp_custody import WrapperRun, enable_custody
from cmp_input import (TARGET, admit_original, canonical_input, disjoint_output, file_identity, manifest_sha256,
                       normalize, read_json, regular_tree, require, verify_cmp_binding)

HERE = Path(__file__).resolve().parent
TOOLCHAIN = '1.95.0'
# Exact 10 HLSL sources and 50 native output/status/diagnostic/log groups from 82dc.
CORPUS_SHA256 = '702896b4c190883d5894d04c62c4e681cf7fbd0d207b7c89200ce542dda29522'
ORACLE_SHA256 = 'cadecb4334a847c0f322cfead67cdfbecbffb88e8fe6cfee5275ff2098c9a3f0'
OPPOSITE_MISMATCHES = {'branch-ps-2_0-1', 'branch-ps-3_0-1'}


def validate_matrix(matrix, native_library, *, driver=None, diagnostic_opposite=False):
    result = read_json(matrix / 'result.json')

    def identity(path):
        record = file_identity(path)
        del record['mode']
        return record

    require(result['status'] == ('comparison_failure' if diagnostic_opposite else 'success'),
            'CMP matrix did not have the expected overall status')
    require(manifest_sha256({path.name: identity(path) for path in matrix.glob('*.hlsl')}) == CORPUS_SHA256,
            'finite CMP shader corpus differs')
    positives, negatives = result['cases'], result['negative_controls']
    require(len(positives) == 48 and len(negatives) == 2, 'finite CMP matrix count differs')
    oracle, mismatches = {}, set()
    for case in positives + negatives:
        name = case['name']
        require(name == Path(name).name and name not in oracle, 'unsafe or duplicate CMP case name')
        oracle[name] = {}
        for suffix in ('', '.diagnostics', '.status', '.log'):
            native, rust = (matrix / (name + '.' + mode + suffix) for mode in ('native', 'rust'))
            oracle[name][suffix] = identity(native)
            if suffix != '.log':
                file_identity(rust)
                if rust.read_bytes() != native.read_bytes():
                    require(suffix == '' and case in positives and diagnostic_opposite,
                            'CMP shader or diagnostic bytes differ ' + name)
                    mismatches.add(name)
        for mode, expected in (('native', str(native_library)), ('rust', '-')):
            step = case[mode]
            require(type(step['exit_code']) is int and step['exit_code'] == 0 and step['timed_out'] is False
                    and step['command'][5] == expected, 'CMP case process or library binding differs ' + name)
            if driver is not None:
                require(step['command'][0] == str(driver), 'CMP matrix used a different driver ' + name)
        if case in positives:
            require(case['status'] == ('mismatch' if name in mismatches else 'success')
                    and case['return_codes'] == ['0', '0'],
                    'CMP positive API result differs ' + name)
        else:
            require(case['status'] == 'expected_rejection' and case['return_codes'] == ['-4', '-4'],
                    'CMP rejection API result differs ' + name)
    require(manifest_sha256(oracle) == ORACLE_SHA256, 'immutable native CMP outputs differ')
    require(mismatches == (OPPOSITE_MISMATCHES if diagnostic_opposite else set()), 'CMP mismatch set differs')
    return {'positive_equal': 48 - len(mismatches), 'negative_rejections': 2,
            'mismatches': sorted(mismatches), 'native_oracle_sha256': ORACLE_SHA256}


def check_translation(root, original, *, baseline=None, receipt=None):
    result = read_json(root / 'result.json')
    require(result['source'] == str(original) and result['status'] == 'translation_only_success'
            and result['translation_units'] == 24 and result['complete_translation'] is True
            and result['translation_only'] is True and not result['invalid_output_markers']
            and len(result['syntax']) == 24
            and all(not s['timed_out'] and s['exit_code'] == 0 for s in result['syntax']),
            'all-unit CMP translation incomplete')
    if baseline is not None:
        database = root / 'compile_commands.json'
        require(result['paired_source_root'] == str(baseline / 'source')
                and database.read_bytes() == (baseline / database.name).read_bytes()
                and result.get('stable_variadics_cmp_receipt') == str(receipt)
                and result.get('stable_variadics_cmp_receipt_sha256') == file_identity(receipt)['sha256'],
                'CMP product was not translated from the exact paired database and receipt')


def run(args):
    with WrapperRun(local_linux=args.local_linux) as owner:
        from full_compiler import stable_env, verify_cursor_tool
        from shader_matrix import compare
        root = Path(args.artifacts).absolute()
        require(not root.exists() and not root.is_symlink(), 'CMP evidence directory must be new')
        transpiler = canonical_input(args.transpiler, 'transpiler')
        clang = canonical_input(args.clang, 'clang')
        cache = canonical_input(args.cargo_cache, 'Cargo cache')
        disjoint_output(root, {'Cargo cache': cache, 'probe source': HERE})
        require(transpiler == transpiler.parent.parent / 'bin/c2rust-transpile', 'unexpected translator entry point')
        require(not os.environ.get('CARGO_BUILD_TARGET'), 'ambient Cargo target override is not reviewed')
        binding = admit_original(args.source, TARGET, args.native_library, root, transpiler=transpiler, clang=clang)
        verify_cursor_tool(transpiler, stable_variadics_product=True)
        tool_receipt = transpiler.parent.parent / 'source-receipt.json'
        runtime_script = HERE / 'stable_full_acceptance.py'
        driver_source = HERE / 'shader_driver.rs'
        implementation = {path: file_identity(path) for path in (
            Path(__file__).resolve(), HERE / 'cmp_custody.py', HERE / 'cmp_input.py', HERE / 'probe.py',
            HERE / 'shader_matrix.py', driver_source, runtime_script, tool_receipt)}
        enable_custody(args.local_linux)
        owner.checkpoint()
        root.mkdir()
        owner.root = root
        owner.checkpoint()

        report = {'status': 'incomplete', 'binding': binding, 'stages': {}, 'toolchain': TOOLCHAIN,
                  'custody_profile': 'local_linux' if args.local_linux else 'github_actions',
                  'implementation': {str(path): identity for path, identity in implementation.items()}}
        report_path = root / 'report.json'

        def checkpoint():
            owner.checkpoint()
            report_path.write_text(json.dumps(report, indent=2, sort_keys=True) + '\n')

        def checked_run(command, log, *, timeout=3000, env=None):
            result = owner.invoke(command, HERE, log, timeout, env=env)
            require(result['exit_code'] == 0 and result['timed_out'] is False
                    and result['custody_status'] == 'clean', 'CMP command failed or left writers: ' + str(log))
            return result

        def invoke(name, command, timeout=3000):
            report['stages'][name] = checked_run(command, root / (name + '.log'), timeout=timeout)
            checkpoint()

        checkpoint()
        invoke('rust-host', ['rustc', '+' + TOOLCHAIN, '-vV'], 30)
        require('\nhost: ' + TARGET + '\n' in (root / 'rust-host.log').read_text(),
                'actual Rust compiler host differs from CMP contract')
        receipt = normalize(binding, root)
        receipt_identity = file_identity(receipt)
        checkpoint()
        source = Path(binding['translation_source'])
        database_source = Path(binding['database_source'])
        native = root / 'immutable-native.so'
        shutil.copy2(binding['native_library'], native)
        report['immutable_native'] = file_identity(native)
        require(report['immutable_native'] == binding['native_identity'], 'retained native oracle identity differs')
        baseline, product, runtime = (root / name for name in ('baseline', 'product', 'runtime'))

        def verify_inputs():
            owner.checkpoint()
            verify_cursor_tool(transpiler, stable_variadics_product=True)
            require(file_identity(receipt) == receipt_identity
                    and verify_cmp_binding(receipt, original=source, source=database_source, transpiler=transpiler,
                                           clang=clang) == binding,
                    'CMP input binding changed during execution')
            require(all(file_identity(path) == identity for path, identity in implementation.items()),
                    'CMP program or compiler source receipt changed during execution')

        common = [sys.executable, '-B', str(HERE / 'probe.py'), '--source', str(source),
                  '--c2rust', str(transpiler), '--clang', str(clang), '--all-unit-prototype',
                  '--translation-only', '--rust-toolchain', TOOLCHAIN, '--timeout', '1800']
        invoke('baseline', [*common, '--artifacts', str(baseline)])
        check_translation(baseline, source)
        verify_inputs()
        invoke('product', [*common, '--artifacts', str(product), '--lower-stable-variadics',
                           '--stable-variadics-cmp-receipt', str(receipt), '--paired-baseline', str(baseline)])
        check_translation(product, source, baseline=baseline, receipt=receipt)
        verify_inputs()
        invoke('runtime', [sys.executable, '-B', str(runtime_script),
                           '--product', str(product), '--artifacts', str(runtime), '--tool', str(transpiler),
                           '--clang', str(clang), '--cargo-cache', str(cache)])
        verify_inputs()
        runtime_receipt = runtime / 'result.json'
        report['normalized_runtime'] = file_identity(runtime_receipt)
        runtime_result = read_json(runtime_receipt)
        archive = runtime / 'rust-target' / TARGET / 'release/librust.a'
        report['rust_archive'] = file_identity(archive)
        require(runtime_result['status'] == 'normalized_runtime_success'
                and runtime_result['scope']['target'] == TARGET
                and runtime_result['scope']['source_profile'] == 'cmp_normalized'
                and runtime_result['scope']['native_reference'] == 'fresh_c_archive'
                and runtime_result['scope']['fixed_cmp_replay'] == 'not_run'
                and runtime_result['scope']['production_ready'] is False
                and runtime_result['fixed_cmp_reference'] == {
                    'contract_id': binding['contract_id'], 'native_library': binding['native_library'],
                    'native_identity': binding['native_identity'], 'replay_status': 'not_run',
                }
                and runtime_result['stable_variadics_cmp_receipt'] == str(receipt)
                and runtime_result['stable_variadics_cmp_receipt_sha256'] == receipt_identity['sha256']
                and runtime_result['rust_archive_sha256'] == report['rust_archive']['sha256']
                and runtime_result['compile_commands_sha256'] == file_identity(product / 'compile_commands.json')['sha256']
                and runtime_result['translation_receipt_sha256'] == file_identity(product / 'result.json')['sha256'],
                'CMP runtime archive or source binding differs')

        env = stable_env(root / 'driver-target')
        for name in ('LD_PRELOAD', 'LD_LIBRARY_PATH', 'LD_AUDIT', 'VKD3D_SHADER_DUMP_PATH'):
            env.pop(name, None)
        env.update(VKD3D_DEBUG='warn', VKD3D_SHADER_DEBUG='warn', LC_ALL='C')
        binary = root / 'shader-driver'
        report['stages']['immutable-driver-link'] = checked_run(
            ['rustc', '+' + TOOLCHAIN, '--edition', '2024', str(driver_source), '-o', str(binary),
             '-L', 'native=' + str(archive.parent), '-l', 'static=rust', '-l', 'm', '-l', 'pthread', '-l', 'dl'],
            root / 'immutable-driver-link.log', env=env, timeout=300)
        report['immutable_driver'] = file_identity(binary)
        checkpoint()

        def compare_run(command, log, *, timeout):
            return checked_run(command, log, timeout=timeout, env=env)

        compare(binary, native, root, compare_run)
        report['matrix'] = validate_matrix(root / 'matrix', native, driver=binary)
        for name, path in (('immutable_driver', binary), ('immutable_native', native),
                           ('rust_archive', archive), ('normalized_runtime', runtime_receipt)):
            require(file_identity(path) == report[name], 'CMP closed evidence changed during immutable matrix: ' + name)
        verify_inputs()
        report['status'] = 'success'
        checkpoint()

        owner.phase = 'finishing'
        require(not owner.cancelled and not any((root / marker).exists() for marker in
                ('OWNED_WRITERS_UNPROVEN', 'CUSTODY_FAILED', 'CANCELLED')), 'CMP publication incomplete')
        manifest = regular_tree(root)
        pending = root / 'output-manifest.pending'
        pending.write_text(json.dumps(manifest, indent=2, sort_keys=True) + '\n')
        if not owner.cancelled:
            os.replace(pending, root / 'output-manifest.json')
            owner.publication_ready = True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('source', 'native-library', 'transpiler', 'clang', 'artifacts'):
        parser.add_argument('--' + name, required=True, type=Path)
    parser.add_argument('--cargo-cache', type=Path, default=Path.home() / '.cargo')
    parser.add_argument('--local-linux', action='store_true', help='use Linux x64 custody outside GitHub Actions')
    run(parser.parse_args())


if __name__ == '__main__':
    main()
