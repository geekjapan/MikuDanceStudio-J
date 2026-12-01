"""Require both native shader oracles for the exact Rust archive selected for packaging."""
from pathlib import Path

from cmp_input import (CONTRACT_ID, NATIVE_IDENTITY, NORMALIZED_MANIFESTS, NORMALIZED_UNITS,
                       ORIGINAL_MANIFESTS, TARGET, canonical_input, file_identity, manifest_sha256 as digest_manifest,
                       read_json, regular_tree, require)
from run_stable_cmp import validate_matrix

RUST_ARCHIVE = f'runtime/rust-target/{TARGET}/release/librust.a'
MANIFEST = 'output-manifest.json'
REPORT = 'report.json'
CMP_RECEIPT = 'correct-input/receipt.json'
FIXED_NATIVE = 'immutable-native.so'


def verify_package_shader_archive(archive, *, expected_archive_sha256, cmp_root, report_sha256, manifest_sha256):
    """Read a terminal, digest-pinned CMP result without rerunning its toolchain."""
    archive = canonical_input(archive, 'package Rust archive')
    root = canonical_input(cmp_root, 'completed CMP evidence')
    require(file_identity(root / MANIFEST)['sha256'] == manifest_sha256
            and file_identity(root / REPORT)['sha256'] == report_sha256,
            'CMP output manifest or terminal report differs from its approved digest')
    files = regular_tree(root)
    del files[MANIFEST]
    require(read_json(root / MANIFEST) == files, 'CMP output file inventory differs from its closed manifest')
    require(not any((root / marker).exists() for marker in
                    ('OWNED_WRITERS_UNPROVEN', 'CUSTODY_FAILED', 'CANCELLED', 'output-manifest.pending',
                     'correct-input/INCOMPLETE', 'correct-input/receipt.cancelled.json')),
            'CMP output custody is incomplete or revoked')
    report = read_json(root / REPORT)
    require(report['status'] == 'success', 'a successful terminal CMP wrapper is required')
    binding = report['binding']
    require(read_json(root / CMP_RECEIPT) == binding and binding['state'] == 'ready'
            and binding['contract_id'] == CONTRACT_ID and binding['target'] == TARGET
            and binding['order'] == 'zero-first' and binding['native_identity'] == NATIVE_IDENTITY
            and binding['original_manifests'] == ORIGINAL_MANIFESTS
            and binding['normalized_manifests'] == NORMALIZED_MANIFESTS
            and binding['normalized_units_sha256'] == NORMALIZED_UNITS,
            'CMP wrapper does not bind the frozen source and native library')

    def tree_digest(prefix):
        return digest_manifest({name.removeprefix(prefix): identity
                                for name, identity in files.items() if name.startswith(prefix)})

    for key, prefix in (('source', 'correct-input/source/'), ('hdr', 'correct-input/hdr/include/'),
                        ('spv', 'correct-input/spv/include/'), ('source', 'baseline/source/')):
        require(tree_digest(prefix) == NORMALIZED_MANIFESTS[key], 'retained normalized input differs: ' + prefix)

    runtime_path = 'runtime/result.json'
    runtime = read_json(root / runtime_path)
    require(report['normalized_runtime'] == files[runtime_path]
            and report['rust_archive'] == files[RUST_ARCHIVE],
            'terminal CMP wrapper does not bind the normalized archive and runtime receipt')
    archive_hash = file_identity(archive)['sha256']
    require(archive_hash == expected_archive_sha256 == files[RUST_ARCHIVE]['sha256']
            == runtime['rust_archive_sha256'], 'packaged Rust archive differs from the normalized runtime archive')
    require(runtime['status'] == 'normalized_runtime_success'
            and runtime['scope']['source_profile'] == 'cmp_normalized'
            and runtime['scope']['target'] == TARGET
            and runtime['native_fingerprint']['reference'] == 'fresh_c_archive'
            and runtime['native_fingerprint']['source'] == binding['database_source']
            and runtime['native_fingerprint']['original'] == binding['translation_source']
            and runtime['native_fingerprint']['compile_commands_sha256'] == runtime['compile_commands_sha256']
            and runtime['fixed_cmp_reference']['native_identity'] == NATIVE_IDENTITY
            and runtime['fixed_cmp_reference']['contract_id'] == CONTRACT_ID
            and runtime['matrix']['status'] == 'success'
            and len(runtime['matrix']['cases']) == 48 and len(runtime['matrix']['negative_controls']) == 2
            and runtime['scan_reflection']['status'] == 'success'
            and [row['status'] for row in runtime['preprocessing']] == ['success'] + ['expected_rejection'] * 3
            and runtime['stable_variadics_cmp_receipt_sha256'] == files[CMP_RECEIPT]['sha256']
            and runtime['translation_receipt_sha256'] == files['product/result.json']['sha256']
            and runtime['compile_commands_sha256'] == files['product/compile_commands.json']['sha256']
            == files['baseline/compile_commands.json']['sha256']
            and runtime['native_archive_sha256'] == files['runtime/libvkd3d-native-oracle.a']['sha256']
            and runtime['native_driver_sha256'] == files['runtime/native-driver']['sha256']
            and runtime['rust_driver_sha256'] == files['runtime/rust-driver']['sha256'],
            'fresh normalized native parity is missing or belongs to a different archive or source')
    run_root = Path(binding['translation_source']).parent.parent
    driver = str(run_root / 'shader-driver')
    link = report['stages']['immutable-driver-link']
    command = link['command']
    require(command[:4] == ['rustc', '+1.95.0', '--edition', '2024']
            and Path(command[4]).name == 'shader_driver.rs'
            and type(link['exit_code']) is int and link['exit_code'] == 0 and link['timed_out'] is False
            and link['custody_status'] == 'clean'
            and command[5:] == ['-o', driver, '-L', 'native=' + str((run_root / RUST_ARCHIVE).parent),
                                '-l', 'static=rust', '-l', 'm', '-l', 'pthread', '-l', 'dl'],
            'frozen GCC driver link does not bind the normalized Rust archive')
    historical = read_json(root / 'matrix/result.json')
    require(all(case[mode]['command'][0] == driver
                for case in historical['cases'] + historical['negative_controls'] for mode in ('native', 'rust')),
            'frozen GCC matrix did not execute the retained linked driver')
    require(report['immutable_native'] == files[FIXED_NATIVE] == NATIVE_IDENTITY,
            'retained immutable GCC library differs from the frozen native digest')
    require(report['immutable_driver'] == files['shader-driver']
            and report['matrix'] == validate_matrix(root / 'matrix', run_root / FIXED_NATIVE),
            'frozen GCC parity is missing or differs from the retained matrix')
    require(file_identity(archive)['sha256'] == archive_hash
            and file_identity(root / MANIFEST)['sha256'] == manifest_sha256
            and file_identity(root / REPORT)['sha256'] == report_sha256
            and not (root / 'CANCELLED').exists(),
            'CMP evidence changed during package admission')
    return {'rust_archive_sha256': archive_hash, 'report_sha256': report_sha256,
            'output_manifest_sha256': manifest_sha256, 'normalized_runtime_sha256': files[runtime_path]['sha256'],
            'fixed_native_sha256': NATIVE_IDENTITY['sha256'], 'contract_id': CONTRACT_ID}
