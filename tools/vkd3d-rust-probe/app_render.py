"""Run the packaged mds-app through ordinary PMM and MME golden frame dumps."""
import hashlib
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import sys
import tarfile

from check_shader_inputs import require
from probe import run

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / 'tests/fixtures/rust'
LIBRARY = 'libvkd3d-shader.so.1'
PMM_FRAMES = ('0', '150', '300', '599')
MME_FRAMES = ('0', '3', '4')


class UnsupportedGpu(RuntimeError):
    pass


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def prepare_package(source, expected_hash, output, rust_library):
    require(digest(source) == expected_hash, 'mds-app package SHA-256 differs from the reviewed archive')
    with tarfile.open(source, 'r:gz') as base:
        members = base.getmembers()
        paths = [PurePosixPath(member.name) for member in members]
        roots = {path.parts[0] for path in paths if path.parts}
        require(len(roots) == 1 and all(path.parts and not path.is_absolute() and '..' not in path.parts
                                      and (m.isdir() or m.isfile()) for m, path in zip(members, paths))
                and len(set(paths)) == len(members), 'invalid mds-app package entries')
        root = roots.pop()
        native = PurePosixPath(root, LIBRARY)
        shader_paths = [path for path in paths if path.name.startswith('libvkd3d-shader.so')]
        files = {path for m, path in zip(members, paths) if m.isfile()}
        require(root.endswith('-linux-amd64') and shader_paths == [native]
                and {native, PurePosixPath(root, 'mds-app'), PurePosixPath(root, 'README.txt')} <= files
                and any(path.parts[:2] == (root, 'licenses') for path in files),
                'expected Linux x64 mds-app package layout with one shader library and license data')
        if rust_library is None:
            return source, root
        with base.extractfile(members[paths.index(native)]) as native_file:
            require(hashlib.file_digest(native_file, 'sha256').hexdigest() != digest(rust_library),
                    'Rust library equals the native package library')
        archive = output / source.name
        with tarfile.open(archive, 'x:gz') as candidate:
            for member, path in zip(members, paths):
                if path == native:
                    candidate.add(rust_library, arcname=member.name)
                elif member.isfile():
                    with base.extractfile(member) as stream:
                        candidate.addfile(member, stream)
                else:
                    candidate.addfile(member)
        return archive, root


def smoke(source, source_sha256, output, result, *, rust_library=None):
    output.mkdir()
    result['status'] = 'incomplete'
    archive, root = prepare_package(source, source_sha256, output, rust_library)
    result.update(source_package_sha256=source_sha256, tested_package_sha256=digest(archive))
    unpacked = output / 'unpacked'
    unpacked.mkdir()
    with tarfile.open(archive, 'r:gz') as package:
        package.extractall(unpacked, filter='data')
    app = unpacked / root / 'mds-app'
    library = app.with_name(LIBRARY)
    result.update(app_sha256=digest(app), shader_library_sha256=digest(library))
    if rust_library is not None:
        require(result['shader_library_sha256'] == digest(rust_library),
                'unpacked shader differs from the admitted linked Rust library')
    env = {k: v for k, v in os.environ.items()
           if k not in ('MDS_VKD3D_LIB', 'MDS_FRAME_DUMP_PICTURE_VIEWPORT', 'VKD3D_SHADER_DUMP_PATH')
           and not k.startswith('LD_')}
    env.update(LC_ALL='C', VKD3D_DEBUG='warn', VKD3D_SHADER_DEBUG='warn')
    result['commands'] = []

    def checked(command, log, *, code=0, trace=False, timeout=120):
        path = output / log
        child_env = dict(env, LD_DEBUG='files') if trace else env
        step = run([str(arg) for arg in command], path, cwd=unpacked, env=child_env, timeout=timeout)
        result['commands'].append(step)
        observed = path.read_text()
        if (not step['timed_out'] and step['exit_code'] == 1 and command[0] == app
                and re.search(r'^mds-app: (?:MME: )?no wgpu adapter$', observed, re.M)):
            raise UnsupportedGpu('mds-app reported no wgpu adapter')
        require(not step['timed_out'] and step['exit_code'] == code,
                f'exit {step["exit_code"]}, expected {code}; see {path}')
        return observed

    dynamic = checked(['readelf', '-dW', app], 'app-dynamic.log')
    require(not re.search(r'\(NEEDED\)[^\n]*vkd3d|\(R(?:UN)?PATH\)', dynamic),
            'mds-app has a direct shader library dependency or an embedded search path')

    scene = output / 'scene'
    mme = output / 'mme'
    frames = output / 'frames'
    for path in (scene, mme, frames):
        path.mkdir()
    for name in ('swing600-golden.pmm', 'chain8.pmd', 'chain8.pmx', 'chain8_ik.pmx', 'morph4.pmx'):
        shutil.copy2(FIXTURES / name, scene)
    for name in ('anime.pmm', 'anime.fx'):
        shutil.copy2(FIXTURES / 'mmegold' / name, mme)
    for name in ('chain8.pmx', 'morph4.pmx'):
        shutil.copy2(FIXTURES / name, mme)
    shutil.copy2(ROOT / 'rust/crates/mds-mmert/tests/data/blink.gif', mme)
    emm = (FIXTURES / 'mmegold/anime.emm').read_text()
    emm, n = re.subn(r'^Pmd0 = .*anime\.fx$', 'Pmd0 = anime.fx', emm, flags=re.M)
    require(n == 1, 'expected the anime.fx assignment in the MME fixture')
    (mme / 'anime.emm').write_text(emm)

    goldens = [*(FIXTURES / 'golden' / f'swing600-golden-{f}.png' for f in PMM_FRAMES),
               *(FIXTURES / 'mmegold' / f'anime-{f}.png' for f in MME_FRAMES),
               FIXTURES / 'mmegold/offscreen-0.png']
    result['goldens_sha256'] = {str(path.relative_to(FIXTURES)): digest(path) for path in goldens}
    comparer = [sys.executable, '-I', ROOT / 'tools/package/compare.py']
    checked([app, '--frame-dump', scene / 'swing600-golden.pmm', frames, *PMM_FRAMES], 'pmm.log')
    checked([*comparer, frames, FIXTURES / 'golden', 'swing600-golden', *PMM_FRAMES], 'pmm-golden.log')

    command = [app, '--frame-dump', mme / 'anime.pmm', frames, *MME_FRAMES]
    retained = output / LIBRARY
    library.rename(retained)
    try:
        missing = checked(command, 'missing-library.log', code=1)
        require('MME: vkd3d-shader: vkd3d-shader not found:' in missing
                and f'put {LIBRARY} next to {app}' in missing
                and not any(frames.glob('anime-*.png')), 'missing library did not stop the MME dump')
    finally:
        retained.rename(library)
    loaded = checked(command, 'mme-loader.log', trace=True)
    shader_loads = re.findall(r'file=(.*?)\s+\[\d+\];\s+dynamically loaded by ', loaded)
    require({entry for entry in shader_loads if 'vkd3d-shader' in entry} == {str(library)}
            and digest(library) == result['shader_library_sha256'],
            'MME runtime did not load exactly the unpacked shader library')
    checked([*comparer, '--mme', frames, FIXTURES / 'mmegold', 'anime', *MME_FRAMES], 'mme-golden.log')
    result['frames_sha256'] = {path.name: digest(path) for path in sorted(frames.glob('*.png'))}
    require(result['frames_sha256'].keys() == {*(f'swing600-golden-{f}.png' for f in PMM_FRAMES),
                                               *(f'anime-{f}.png' for f in MME_FRAMES)},
            'frame dump output differs from the requested PMM and MME frames')
    require(digest(source) == source_sha256 and digest(app) == result['app_sha256'],
            'the input package or unpacked mds-app changed while running')
    result['status'] = 'success'
