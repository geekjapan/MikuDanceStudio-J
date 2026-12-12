#!/usr/bin/env python3
"""旧 Bullet 4 検査の記録と現在の Rust 実装を全行照合する。"""
import argparse
import hashlib
import json
import lzma
from pathlib import Path
import platform
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import _build

DATA = HERE / 'data'
MANIFEST_SHA256 = '129e134dd484017c5ea4524ce7271240733f9967240a037fd3a2ac09826b6590'
MODES = ('ascending', 'descending', 'alternating', 'ordinary')
POLICIES = ('generic-reference', 'mmd-win64-sse')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def manifest():
    raw = (DATA / 'manifest.json').read_bytes()
    require(digest(raw) == MANIFEST_SHA256, '基準目録の SHA-256 不一致')
    return json.loads(raw)


def read_fixture(name, suite, filename):
    path = DATA / name / filename
    meta = suite['files'][filename]
    data = path.read_bytes()
    if path.suffix == '.xz':
        # 再圧縮による差は許すが、余分なストリームや後置データは認めない。
        reader = lzma.LZMADecompressor(format=lzma.FORMAT_XZ, memlimit=64 * 1024**2)
        data = reader.decompress(data, max_length=meta['size'] + 1)
        require(reader.eof and not reader.unused_data, f'基準圧縮データの境界が不正 {path}')
    require(len(data) == meta['size'] and digest(data) == meta['sha256'], f'基準データ不一致 {path}')
    return data


def streams(name, suite, commands):
    yield 'unbound', commands
    if name == 'mmd-collision':
        return
    binding = b'B ' if name == 'dbvt-broadphase' else b'BIND '
    for mode in MODES:
        data = read_fixture(name, suite, mode + '.xz')
        plain = b''.join(line for line in data.splitlines(keepends=True) if not line.startswith(binding))
        require(plain == commands, f'順位付き入力の命令が異なる {name} {mode}')
        yield mode, data


def run(exe, name, policy, data):
    return subprocess.run([exe, name, policy], input=data, capture_output=True, timeout=360)


def execute(exe, name, policy, data):
    result = run(exe, name, policy, data)
    require(result.returncode == 0 and not result.stderr,
            f'{name} 終了コード {result.returncode} {result.stderr[:1024].decode(errors="replace")}')
    return result.stdout


def compare(expected, actual):
    if expected == actual:
        return
    offset = next((i for i, (a, b) in enumerate(zip(expected, actual)) if a != b),
                  min(len(expected), len(actual)))
    line = expected.count(b'\n', 0, offset) + 1
    raise ValueError(f'出力 {line} 行目、先頭から {offset} バイト後に差異 '
                     f'旧版 {expected[offset:offset+48]!r} Rust {actual[offset:offset+48]!r}')


def rejection_checks(exe, name, commands):
    """実際の Rust 入力処理に不正な命令と空の木の偽の再利用ノードを渡す。"""
    first = commands.partition(b'\n')[0] + b'\n'
    cases = [('unknown', b'?\n', b'unknown ')]
    if name == 'dbvt-broadphase':
        cases.append(('cached-node', b'B 0 1 0 -\n', b'native cached-free coverage'))
    elif name != 'mmd-collision':
        cases.append(('cached-node', b'BIND 0 1 0 0\n', b'native cached-free coverage'))
    for label, suffix, reason in cases:
        result = run(exe, name, POLICIES[0], first + suffix)
        require(result.returncode != 0 and reason in result.stderr,
                f'不正入力を所定の理由で拒否しなかった {name} {label} {result.stderr[:300]!r}')
    return [label for label, _, _ in cases]


def replay(exe, name, suite, report, out):
    expected = read_fixture(name, suite, 'expected.xz')
    commands = read_fixture(name, suite, 'commands.txt')
    cases = json.loads(read_fixture(name, suite, 'cases.json'))
    require(len(cases) == suite['cases'] and len(commands.splitlines()) == suite['steps'],
            f'件数が異なる {name}')
    report.update(cases=len(cases), steps=suite['steps'], expected_sha256=digest(expected),
                  expected_bytes=len(expected), runs=[])
    # MMD は AxisSweep32 を使うため DBVT 設定の切り替え対象外。
    policies = POLICIES[:1] if name == 'mmd-collision' else POLICIES
    for mode, data in streams(name, suite, commands):
        for policy in policies:
            result = {'policy': policy, 'mode': mode, 'input_sha256': digest(data)}
            report['runs'].append(result)
            actual = execute(exe, name, policy, data)
            result.update(output_sha256=digest(actual), output_bytes=len(actual))
            if actual != expected:
                (out / 'actual.txt').write_bytes(actual)
            compare(expected, actual)
            print('一致', name, policy, mode, len(actual), flush=True)
    report['rejected'] = rejection_checks(exe, name, commands)


def check(folder, out, report):
    reference = manifest()
    report.update(source=reference['source'], reference_policy=reference['policy'],
                  manifest_sha256=MANIFEST_SHA256, platform=platform.platform(),
                  rustc=subprocess.check_output([*_build.RUSTC, '--version'], text=True).strip(),
                  suites={})
    report['source_files'] = _build.source_files()
    report['compiled_sources'] = _build.prepare(folder)
    exe = _build.compile_runner(folder)
    for name, suite in reference['suites'].items():
        report['suites'][name] = {}
        replay(exe, name, suite, report['suites'][name], out)
    require(report['source_files'] == _build.source_files(), '実行中に検査対象ソースが変化した')


def main():
    # Windows のリダイレクト先でも日本語の実行記録を欠落させない。
    sys.stdout.reconfigure(encoding='utf-8')
    sys.stderr.reconfigure(encoding='utf-8')
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out-dir', type=Path, required=True, help='検証結果を保存する新規ディレクトリ')
    args = parser.parse_args()
    out = args.out_dir.resolve()
    if out.exists():
        parser.error(f'新規ディレクトリを指定してください {out}')
    out.mkdir(parents=True)
    report = {'status': 'FAIL'}
    try:
        with TemporaryDirectory(dir=out) as directory:
            check(Path(directory), out, report)
        report['status'] = 'PASS'
    except (ValueError, OSError, lzma.LZMAError, subprocess.SubprocessError) as error:
        report['error'] = str(error)
        print('失敗', error, file=sys.stderr)
        return 1
    finally:
        (out / 'report.json').write_bytes((json.dumps(report, ensure_ascii=False, indent=2) + '\n').encode())
    print('全件一致', out / 'report.json')
    return 0


if __name__ == '__main__':
    sys.exit(main())
