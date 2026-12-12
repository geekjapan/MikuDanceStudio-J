#!/usr/bin/env python3
"""旧版のコミットから基準を再採取する。通常の照合には使わない。"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

BASE = '83aa3e151c43129ee880976419a4492cdac4a73f'
SUITES = ('dbvt-broadphase', 'discrete-world', 'dynamics-world', 'mmd-collision')
HERE = Path(__file__).resolve().parent
RUSTC = ('rustup', 'run', '1.95.0', 'rustc', '--edition=2021')
POLICY = 'generic-reference'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def save(path, value):
    path.write_bytes((json.dumps(value, ensure_ascii=False, sort_keys=True, indent=2) + '\n').encode())


def run(command, *, cwd=None, data=None, log=None):
    result = subprocess.run(command, cwd=cwd, input=data, capture_output=True, timeout=360)
    if log:
        log.write_bytes(result.stderr)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr[-4096:])
        result.check_returncode()
    return result.stdout


def extract(scratch):
    # 過去の helper が自分自身のパスから探索するソースを含め、同じ木からだけ取り出す。
    files = ['.gitattributes', '.github/workflows', 'recipes/bullet275/bullet-src/src',
             'rust/Cargo.lock', 'rust/.gitattributes', 'rust/crates/mds-bullet',
             'rust/crates/mds-bullet-core', 'rust/crates/mds-bullet-sys',
             'rust/crates/mds-crtmath', 'tools/bullet-rust-dbvt-check',
             *(f'tools/bullet-rust-{name}-check' for name in SUITES)]
    archive = scratch / 'snapshot.tar'
    run(['git', '--no-replace-objects', 'archive', '-o', archive, BASE, '--', *files], cwd=HERE.parents[2])
    root = scratch / 'snapshot'
    with tarfile.open(archive) as source:
        source.extractall(root, filter='data')
    archive.unlink()
    return root


def build(root, folder, deterministic):
    folder.mkdir()
    src = root / 'recipes/bullet275/bullet-src/src'
    shim = root / 'rust/crates/mds-bullet-sys/shim'
    flags = ['-std=c++17', '-O2', '-ffp-contract=off', '-fno-fast-math', '-fdeclspec',
             '-DBT_NO_PROFILE=1', '-H']
    if deterministic:
        flags += ['-I', shim / 'sse_emu', '-I', src, '-I', shim, '-include', shim / 'det_math.h']
    else:
        flags += ['-I', src]
    sources = sorted(p for group in ('BulletCollision', 'BulletDynamics', 'LinearMath')
                     for p in (src / group).rglob('*.cpp'))
    require(len(sources) == len({p.stem for p in sources}) == 114, 'Bullet 114 ソースが必要')

    def compile_object(source):
        obj = folder / (source.stem + '.o')
        run(['clang++', *flags, '-c', source, '-o', obj], cwd=root / 'rust')
        return obj

    with ThreadPoolExecutor(max_workers=2) as pool:
        objects = list(pool.map(compile_object, sources))
    library = folder / 'libBullet.a'
    run(['ar', 'rcs', library, *objects])
    members = run(['ar', 't', library]).decode().splitlines()
    require(members == [p.name for p in objects], 'アーカイブの順序と個数')
    extracted = folder / 'extracted'
    extracted.mkdir()
    run(['ar', 'x', library], cwd=extracted)
    checks = []
    for source, obj in zip(sources, objects, strict=True):
        require(obj.read_bytes() == (extracted / obj.name).read_bytes(), f'メンバーの差異 {obj}')
        checks.append([str(source.relative_to(root)), digest(source.read_bytes()),
                       obj.name, digest(obj.read_bytes())])
    return {'flags': list(map(str, flags)), 'archive': digest(library.read_bytes()), 'objects': checks}


def capture(scratch, out, mutations):
    root = extract(scratch)
    data = out / 'data'
    data.mkdir()
    evidence = out / 'evidence'
    evidence.mkdir()
    print(BASE, run(['clang++', '--version']).decode().splitlines()[0], flush=True)
    run([*RUSTC, '-O', '--crate-name', 'mds_crtmath', '--crate-type', 'rlib,staticlib',
         'crates/mds-crtmath/src/lib.rs', '--out-dir', scratch], cwd=root / 'rust')
    for name in ('dbvt', 'world'):
        members = build(root, scratch / name, name == 'world')
        save(evidence / f'{name}.json', members)
        print(name, members['archive'], flush=True)
    suites = {}
    controls = {}
    options = ['--mutations'] if mutations else []
    for name in SUITES:
        # 旧版の各ディレクトリには同名の Python モジュールがあるので別プロセスにする。
        subprocess.run([sys.executable, '-I', '-B', HERE / '_native.py', name, out, *options],
                       check=True, cwd=root)
        suites[name] = json.loads((evidence / name / 'suite.json').read_bytes())
        if mutations:
            controls[name] = json.loads((evidence / name / 'mutations.json').read_bytes())
    if mutations:
        save(out / 'mutations.json', controls)
        print('mutations.json', digest((out / 'mutations.json').read_bytes()))
    manifest = {'source': BASE, 'policy': POLICY, 'suites': suites}
    target = data / 'manifest.json'
    save(target, manifest)
    print('manifest.json', digest(target.read_bytes()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out-dir', type=Path, required=True)
    parser.add_argument('--mutations', action='store_true', help='旧 Rust 異常対照 60 件も採取する')
    args = parser.parse_args()
    require((platform.system(), platform.machine()) == ('Linux', 'x86_64'),
            'この採取手順の対象は Linux x86_64')
    out = args.out_dir.resolve()
    out.mkdir(parents=True)
    with TemporaryDirectory(dir=out) as directory:
        capture(Path(directory), out, args.mutations)


if __name__ == '__main__':
    main()
