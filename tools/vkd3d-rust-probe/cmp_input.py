"""Exact configured input for the accepted finite Linux x64 CMP oracle."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat

TARGET = 'x86_64-unknown-linux-gnu'
CONTRACT_ID = 'linux-x64-5ab-3ef0-finite-cmp'
NATIVE_IDENTITY = {'sha256': '3ef0f20c3b64503e9ba2fa851fadbb52013365e3630d619c4516dcb56e201ab6',
                   'size': 7485832, 'mode': 0o755}
SITE = 'libs/vkd3d-shader/spirv.c'
ORIGINAL_SITE = '8b3aaa79d65011d9f4a3e190a6e4dea4dab80f696f43c7b0c89f3a9147dab41e'
NORMALIZED_SITE = '643a9f209ffab3adf2d75bc9be610236be4ab91568564952849bac431f705dea'
NORMALIZED_UNITS = '3fcca14d3114d30ef20639363f26e4420ce35ac4764d7802fe356b947aa8e7f1'
# Digests of the exact 503/45/73 file inventories from the accepted 82dc contract.
ORIGINAL_MANIFESTS = {
    'source': 'd93962727d28221156a5c47b3017a69d6daa7a4d0226ae4587007045a9e7634a',
    'hdr': 'f757e3408ae87d9c5d1514a8cddd2f1cd317b4d608d7e95a47e7ca5b7758342c',
    'spv': 'a24637260d7df7a8e19af1ce9c895ed35987594c0fddb6f8924e078ad40aeda7',
}
NORMALIZED_MANIFESTS = {
    **ORIGINAL_MANIFESTS, 'source': '1b0a992be3038dd855c1aeeac90e702ba224136bcaaf326a1a091b769772088f',
}

BEFORE = b'''        if (instruction->opcode == VSIR_OP_CMP)
            condition_id = vkd3d_spirv_build_op_tr2(builder, &builder->function_stream, SpvOpFOrdGreaterThanEqual,
                    spirv_get_type_id(compiler, VSIR_DATA_BOOL, component_count), condition_id,
                    spirv_compiler_get_constant_float_vector(compiler, 0.0f, component_count));'''
AFTER = b'''        if (instruction->opcode == VSIR_OP_CMP)
        {
            uint32_t cmp_zero_id = spirv_compiler_get_constant_float_vector(compiler, 0.0f, component_count);
            uint32_t cmp_bool_type_id = spirv_get_type_id(compiler, VSIR_DATA_BOOL, component_count);
            condition_id = vkd3d_spirv_build_op_tr2(builder, &builder->function_stream, SpvOpFOrdGreaterThanEqual,
                    cmp_bool_type_id, condition_id, cmp_zero_id);
        }'''


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read_json(path):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, 'duplicate JSON key ' + key)
            result[key] = value
        return result
    return json.loads(path.read_bytes(), object_pairs_hook=pairs)


def canonical_input(path, name):
    path = Path(path).absolute()
    require(path == path.resolve(strict=True), 'symlink or alias input ' + name)
    return path


def disjoint_output(output, domains):
    output = Path(output).absolute()
    require(output == output.resolve(), 'symlink or alias output')
    for name, path in domains.items():
        require(output != path and output not in path.parents and path not in output.parents,
                'owned output overlaps input ' + name)
    return output


def file_identity(path):
    mode = path.lstat().st_mode
    require(stat.S_ISREG(mode), 'nonregular file ' + str(path))
    data = path.read_bytes()
    return {'sha256': sha(data), 'size': len(data), 'mode': stat.S_IMODE(mode)}


def regular_tree(root):
    require(root.is_dir() and not root.is_symlink(), 'source/header root must be a real directory')
    result = {}
    for path in sorted(root.rglob('*')):
        mode = path.lstat().st_mode
        require(stat.S_ISREG(mode) or stat.S_ISDIR(mode), 'nonregular source/header path ' + str(path))
        if stat.S_ISREG(mode):
            result[path.relative_to(root).as_posix()] = file_identity(path)
    return result


def domains(source):
    return {name: canonical_input(path, name) for name, path in {
        'source': source, 'hdr': source.parent / 'hdr/include', 'spv': source.parent / 'spv/include',
    }.items()}


def manifest_sha256(manifest):
    return sha(json.dumps(manifest, sort_keys=True, separators=(',', ':')).encode())


def checked_manifests(roots, expected):
    digests = {name: manifest_sha256(regular_tree(path)) for name, path in roots.items()}
    require(digests == expected, 'CMP source/header manifests differ')
    return digests


def rewrite(source):
    require(len(source) == 440596 and sha(source) == ORIGINAL_SITE,
            'original spirv.c identity differs or patch already applied')
    require(source.count(BEFORE) == 1, 'CMP call shape must occur exactly once')
    owner = source.index(b'static void spirv_compiler_emit_movc(')
    end = source.index(b'\nstatic void ', owner + 1)
    require(owner < source.index(BEFORE) < end, 'CMP site outside exact movc owner')
    for name in (b'spirv_get_type_id', b'spirv_compiler_get_constant_float_vector'):
        require(source.count(b'static uint32_t ' + name + b'(') == 1, 'CMP helper return type differs')
    normalized = source.replace(BEFORE, AFTER, 1)
    require(sha(normalized) == NORMALIZED_SITE and normalized.replace(AFTER, BEFORE, 1) == source,
            'normalized C identity or exact delta differs')
    return normalized


def admit_original(original, target, native_library, output, *, transpiler, clang):
    require(target == TARGET, 'target has no reviewed immutable CMP contract')
    roots = domains(Path(original))
    native = canonical_input(native_library, 'native library')
    transpiler = canonical_input(transpiler, 'transpiler')
    clang = canonical_input(clang, 'clang')
    output = disjoint_output(output, {**roots, 'native': native, 'translator tool root': transpiler.parent.parent,
                                      'clang': clang})
    originals = checked_manifests(roots, ORIGINAL_MANIFESTS)
    require(file_identity(native) == NATIVE_IDENTITY, 'fixed native library differs')
    return {
        'schema': 1, 'state': 'ready', 'contract_id': CONTRACT_ID, 'target': target, 'order': 'zero-first',
        'original_source': str(roots['source']), 'translation_source': str(output / 'correct-input/source'),
        'database_source': str(output / 'baseline/source'), 'native_library': str(native),
        'native_identity': NATIVE_IDENTITY.copy(), 'original_manifests': originals,
        'normalized_manifests': NORMALIZED_MANIFESTS.copy(), 'normalized_units_sha256': NORMALIZED_UNITS,
        'transpiler': str(transpiler), 'transpiler_identity': file_identity(transpiler),
        'clang': str(clang), 'clang_identity': file_identity(clang),
    }


def normalize(binding, output):
    """Write only a new owned source tree and its atomic ready receipt."""
    root = canonical_input(output, 'owned output root')
    copy = root / 'correct-input'
    original = Path(binding['original_source'])
    native = Path(binding['native_library'])
    transpiler, clang = (Path(binding[name]) for name in ('transpiler', 'clang'))
    require(binding == admit_original(original, binding['target'], native, root, transpiler=transpiler, clang=clang),
            'CMP admission changed before normalization')
    roots = domains(original)
    members = {name: sorted(path.relative_to(domain) for path in domain.rglob('*'))
               for name, domain in roots.items()}
    new_source = Path(binding['translation_source'])
    destinations = {'source': new_source, 'hdr': copy / 'hdr/include', 'spv': copy / 'spv/include'}
    normalized = rewrite((original / SITE).read_bytes())
    copy.mkdir()
    incomplete, receipt = copy / 'INCOMPLETE', copy / 'receipt.json'
    incomplete.write_text('Not a usable translation input until receipt.json reports ready.\n')
    try:
        for name, path in roots.items():
            shutil.copytree(path, destinations[name])
        (new_source / SITE).write_bytes(normalized)
        checked_manifests(domains(new_source), NORMALIZED_MANIFESTS)
        require(binding == admit_original(original, binding['target'], native, root, transpiler=transpiler, clang=clang)
                and members == {name: sorted(path.relative_to(domain) for path in domain.rglob('*'))
                                for name, domain in roots.items()}, 'original inputs changed during CMP copy')
        pending = copy / 'receipt.pending'
        pending.write_text(json.dumps(binding, indent=2, sort_keys=True) + '\n')
        incomplete.unlink()
        os.replace(pending, receipt)
    except BaseException:
        if not receipt.exists():
            incomplete.write_text('Failed input; no ready receipt was published.\n')
        raise
    return receipt


def verify_cmp_binding(receipt_path, *, original, source, transpiler, clang):
    receipt_path = canonical_input(receipt_path, 'CMP receipt')
    root = receipt_path.parent.parent
    require(receipt_path == root / 'correct-input/receipt.json'
            and not (receipt_path.parent / 'INCOMPLETE').exists()
            and not (root / 'CANCELLED').exists(), 'CMP translation input is not ready')
    file_identity(receipt_path)
    receipt = read_json(receipt_path)
    expected = admit_original(Path(receipt['original_source']), receipt['target'],
                              Path(receipt['native_library']), root, transpiler=transpiler, clang=clang)
    require(receipt == expected, 'CMP receipt does not bind the exact inputs')
    require(canonical_input(original, 'normalized source') == Path(expected['translation_source'])
            and canonical_input(source, 'database source') == Path(expected['database_source']),
            'CMP normalized or paired source path differs')
    checked_manifests(domains(Path(original)), NORMALIZED_MANIFESTS)
    require(manifest_sha256(regular_tree(Path(source))) == NORMALIZED_MANIFESTS['source'],
            'CMP paired database source manifest differs')
    return receipt
