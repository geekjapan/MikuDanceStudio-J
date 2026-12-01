"""Compare the mds-shader HLSL scan contract against independent native and Rust archives."""
from pathlib import Path

from check_shader_inputs import require
from full_compiler import digest, source_manifest

FIXTURES = Path(__file__).resolve().parent / 'fixtures/stable-scan'
SCAN_SYMBOLS = {
    'vkd3d_shader_scan',
    'vkd3d_shader_free_scan_signature_info',
    'vkd3d_shader_free_scan_descriptor_info',
}
CASES = (
    ('vertex', 'vertex.hlsl', 'vs_3_0', 'scan_vertex', None, b'''
input 2
input POSITION 0 0 0 15
input TEXCOORD 2 1 0 15
output 2
output POSITION 0 0 1 15
output TEXCOORD 1 1 0 3
descriptors 0
signature_allocations_freed 6
descriptor_allocations_freed 1
'''),
    ('pixel', 'pixel.hlsl', 'ps_3_0', 'scan_pixel', None, b'''
input 4
input TEXCOORD 1 0 0 3
input COLOR 0 1 0 15
input VPOS 0 0 1 3
input VFACE 0 1 9 1
output 1
output COLOR 0 0 64 15
descriptors 2
descriptor 3 3 0
descriptor 0 3 3
signature_allocations_freed 7
descriptor_allocations_freed 1
'''),
    ('invalid', 'invalid.hlsl', 'ps_3_0', 'main', b'E5014:', None),
    ('missing_entry', 'pixel.hlsl', 'ps_3_0', 'missing', b'E5005:', None),
)
EMPTY_SCAN = b'''
input 0
output 0
descriptors 0
signature_allocations_freed 0
descriptor_allocations_freed 0
'''


def matches_expected(data, diagnostic, payload):
    first, *repeats = data.split(b'scan\n')
    if first or len(repeats) != 8 or any(record != repeats[0] for record in repeats):
        return False
    record = repeats[0]
    if diagnostic is None:
        return record == b'status 0\nmessages \nmessages_freed 0' + payload
    return (record.startswith(b'status -4\nmessages scan.hlsl:')
            and diagnostic in record
            and record.endswith(b'\nmessages_freed 1' + EMPTY_SCAN))


def compare_scan(native, rust, source, cc, artifacts, commands, compile_driver, runtime):
    directory = artifacts / 'scan'
    directory.mkdir()
    archives = {'native': native}
    if rust is not None:
        require(digest(native) != digest(rust), 'scan comparison requires independent archives')
        archives['rust'] = rust
    binaries = {
        mode: compile_driver(archive, native, source, cc, directory, commands, mode,
                             driver=FIXTURES / 'driver.c', link_flags=('-Wl,--wrap=free',))
        for mode, archive in archives.items()
    }
    if rust is not None:
        require(digest(binaries['native']) != digest(binaries['rust']),
                'scan comparison requires independent drivers')

    rows = []
    for name, filename, profile, entry, diagnostic, payload in CASES:
        fixture = FIXTURES / filename
        row = {'name': name, 'fixture': filename, 'profile': profile, 'entry': entry,
               'input_sha256': digest(fixture), 'native': 'not_run', 'rust': 'not_run'}
        outputs = {}
        for mode, binary in binaries.items():
            output = directory / f'{name}.{mode}.out'
            log = output.with_suffix('.log')
            step = runtime([str(binary), str(fixture), profile, entry, str(output)], log, timeout=60)
            commands.append(step)
            if step['exit_code'] != 0 or step['timed_out'] or not output.is_file():
                row[mode] = 'execution_failed'
                continue
            outputs[mode] = output.read_bytes()
            row[mode] = ('success' if matches_expected(outputs[mode], diagnostic, payload)
                         else 'unexpected_output')
        row['equal'] = outputs.get('native') == outputs['rust'] if 'rust' in outputs else None
        rows.append(row)

    success = all(row['native'] == 'success' and
                  (rust is None or (row['rust'] == 'success' and row['equal'])) for row in rows)
    status = ('native_only_success' if rust is None else 'success') if success else 'failed'
    return {'status': status, 'cases': rows, 'fixture_sha256': source_manifest(FIXTURES),
            'driver_sha256': {mode: digest(binary) for mode, binary in binaries.items()},
            'output_sha256': {path.name: digest(path) for path in sorted(directory.glob('*.out'))}}
