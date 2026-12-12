#!/usr/bin/env python3
"""5 種類の旧 DBVT 記録で Rust の木、検索結果、解放順と数値計算を検証する。"""
import argparse
import gzip
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
NUMERIC = ROOT / 'rust/crates/mds-bullet/tests/dbvt_data'
RUSTC = ['rustup', 'run', '1.95.0', 'rustc', '--edition=2021', '-D', 'warnings', '-C', 'opt-level=2']
HOSTS = ('windows-x64', 'linux-x64', 'linux-arm64', 'macos-arm64', 'windows-x64-ffi')


def validate_profile(data, expected, *, ffi_default=False):
    profile = dict(line.split('=', 1) for line in data.decode().splitlines())
    selected = '1' if expected == 'sse' else '0'
    for key in ('DBVT_SELECT_IMPL', 'DBVT_MERGE_IMPL', 'DBVT_INT0_IMPL'):
        if profile[key] != selected:
            raise AssertionError((key, profile, expected))
    if profile['BT_HAS_ALIGNED_ALLOCATOR'] != '0':
        raise AssertionError(profile)
    if profile['BT_USE_DOUBLE_PRECISION'] != '0':
        raise AssertionError(profile)
    if expected == 'sse':
        if profile['WIN32'] != '1' or profile['BT_USE_SSE'] != '1':
            raise AssertionError(profile)
        if profile['DBVT_USE_TEMPLATE'] != '1':
            raise AssertionError(profile)
    if ffi_default:
        if profile['WIN32'] != '0' or profile['BT_USE_SSE'] != '1':
            raise AssertionError(profile)
    return profile


def validate_select(data, expected):
    rows = data.decode().splitlines()
    if len(rows) != 4:
        raise AssertionError('incomplete directed Select capture')
    topology = rows[2].split('|')[1]
    shape = re.sub(r',\d+', '', topology)
    if shape != ('B(1;B(2;3))' if expected == 'sse' else 'B(B(1;3);2)'):
        raise AssertionError((expected, shape))


def validate_corpus(data):
    lines = data.splitlines()
    prefix = hashlib.sha256(b'\n'.join(lines[:2326]) + b'\n').hexdigest()
    if prefix != '860efaddcfae02b859f18d6d5d0dbf6480effe8836b058f02b360a24e331cf93' or len(lines) <= 2326:
        raise ValueError('frozen operation prefix changed or extension missing')
    return len(lines)


def validate_test_result(data):
    summaries = re.findall(rb'test result: (.+)', data)
    if len(summaries) != 1 or not re.fullmatch(
            rb'ok\. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in .+',
            summaries[0]):
        raise AssertionError('expected all 19 DBVT tests with none ignored or filtered')


def parse_snapshot(line, op, *, rust=False):
    fields = line.split('|')
    if len(fields) != 4 or not re.fullmatch(r'\d+,-?\d+,\d+,[01]', fields[0]):
        raise AssertionError('malformed DBVT snapshot')
    if (rust and fields[2]) or (not rust and not re.fullmatch(r'(?:\d+,)*', fields[2])):
        raise AssertionError('malformed DBVT rank column')
    topology = fields[1]
    tokens = re.findall(r'_|(?:B|\d+)(?:,\d+){6}|[();]', topology)
    if ''.join(tokens) != topology:
        raise AssertionError('malformed DBVT topology')
    position = 0
    leaves = []

    def node(*, root=False):
        nonlocal position
        if position == len(tokens):
            raise AssertionError('truncated DBVT topology')
        token = tokens[position]
        position += 1
        if token in ('(', ')', ';') or (token == '_' and not root):
            raise AssertionError('malformed DBVT topology node')
        if token.startswith('B'):
            for delimiter in ('(', ';', ')'):
                if position == len(tokens) or tokens[position] != delimiter:
                    raise AssertionError('malformed DBVT topology branch')
                position += 1
                if delimiter != ')':
                    node()
        elif token != '_':
            leaves.append(token)

    node(root=True)
    if position != len(tokens):
        raise AssertionError('extra DBVT topology tokens')
    events = fields[3]
    if op == 'h':
        pattern = r'0|1(?:,\d+){6}'
    elif op == 'p':
        pattern = r'[01](?:,\d+){6}'
    elif op in ('v', 'q'):
        pattern = r'(?:\d+,)*'
    elif op in ('s', 'x', 'f', 'g'):
        pattern = r'(?:\d+:\d+,)*'
    elif op in ('i', 'u', 'r', 'e', 'l', 'n', 't', 'b', 'c'):
        pattern = r''
    else:
        raise AssertionError('unknown DBVT operation')
    if not re.fullmatch(pattern, events):
        raise AssertionError('malformed DBVT events')
    return fields, sorted(leaves)


def query_set(events):
    result = []
    for event in events.split(','):
        if event:
            if ':' in event:
                a, b = map(int, event.split(':'))
                event = f'{min(a, b)}:{max(a, b)}'
            result.append(event)
    return sorted(result)


def compare_streams(out):
    inputs = (out / 'inputs.tsv').read_text().splitlines()
    if len(inputs) != 2355 or any(not line for line in inputs):
        raise AssertionError('operation corpus changed')
    for order in range(4):
        native = (out / f'native-{order}.tsv').read_text().splitlines()
        rust = (out / f'rust-{order}.tsv').read_text().splitlines()
        if len(native) != len(inputs) or len(rust) != len(inputs):
            raise AssertionError((order, 'incomplete or extra replay rows'))
        for i in range(len(inputs)):
            identity = rust[i].split('\t')
            if len(identity) != 3 or identity[:2] != [str(i), inputs[i]]:
                raise AssertionError((order, i, 'Rust operation identity differs'))
            actual, actual_leaves = parse_snapshot(identity[2], inputs[i][0], rust=True)
            expected, expected_leaves = parse_snapshot(native[i], inputs[i][0])
            if order < 3:
                equal = [actual[j] for j in (0, 1, 3)] == [expected[j] for j in (0, 1, 3)]
            else:
                equal = actual_leaves == expected_leaves
                equal = equal and (query_set(actual[3]) == query_set(expected[3])
                                   if inputs[i][0] in 'vsqxfg' else actual[3] == expected[3])
            if not equal:
                raise AssertionError((order, i, 'native/Rust replay differs'))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def records(key, info):
    yield 'inputs', 'inputs.tsv'
    yield 'lifecycle', 'native-lifecycle.tsv'
    yield 'select-' + info['policy'], info['variant'] + '-select-stdout.log'
    for order in range(4):
        name = f'controlled-{order}' if order < 3 else key
        source = f'native-{order}.tsv' if info['variant'] == 'original' else f'ffi-default-native-{order}-stdout.log'
        yield name, source


def read_data(name, record):
    data = gzip.decompress((HERE / 'data' / (name + '.gz')).read_bytes())
    actual = dict(sha256=digest(data), rows=len(data.splitlines()), bytes=len(data))
    if actual != record:
        raise ValueError(f'記録のハッシュ、行数またはサイズが違います ({name})')
    return data


def check_archive(folder, key, info, files, commit):
    archive = folder / (str(info['artifact']) + '.zip')
    if digest(archive.read_bytes()) != info['sha256']:
        raise ValueError(f'ZIP の SHA-256 が一致しません ({key})')
    with ZipFile(archive) as z:
        if json.loads(z.read('provenance.json'))['commit'] != commit:
            raise ValueError(f'旧記録のコミットが異なります ({key})')
        if z.read(info['variant'] + '-profile.txt').decode().splitlines() != info['profile']:
            raise ValueError(f'旧版の計算設定が一致しません ({key})')
        for name, member in records(key, info):
            if digest(z.read(member).replace(b'\r\n', b'\n')) != files[name]['sha256']:
                raise ValueError(f'元の ZIP と異なります ({key}/{name})')


def check_consumers(folder, files):
    data = json.loads((HERE / 'data/consumer.json').read_bytes())
    aabb = (HERE / 'data/consumer-aabb.tsv').read_bytes().replace(b'\r\n', b'\n')
    if digest(aabb) != data['aabb_sha256'] or len(data['captures']) != 4:
        raise ValueError('旧利用側の数値記録または環境数が異なります')
    if not folder:
        return data
    for target, entry in data['captures'].items():
        path = folder / f"{entry['artifact']}.zip"
        if digest(path.read_bytes()) != entry['sha256']:
            raise ValueError(f'旧利用側の ZIP が異なります ({target})')
        with ZipFile(path) as z:
            report = json.loads(z.read('report.json'))
            if (report['target'] != target or report['compatibility'] != entry['compatibility']
                    or report['observation'] != 'complete' or not report['source_unchanged']):
                raise ValueError(f'旧利用側の計測条件が異なります ({target})')
            for unit in ('btDbvt', 'btDbvtBroadphase', 'mds_bt', 'mds_mmd'):
                profile = report['profiles'][unit]
                if any(profile[k] != 'generic' for k in ('Select', 'Intersect', 'Merge')):
                    raise ValueError(f'旧利用側の計算設定が異なります ({target}/{unit})')
            if z.read('native-aabb.stdout').splitlines() != aabb.splitlines():
                raise ValueError(f'旧利用側の境界箱が異なります ({target})')
            for name, member in [('inputs', 'inputs.tsv'), ('select-generic-reference', 'native-select.stdout'),
                                 *((f'controlled-{i}', f'native-{i}.tsv') for i in range(3))]:
                expected = read_data(name, files[name]).splitlines()
                if z.read(member).splitlines() != expected[:2326]:
                    raise ValueError(f'旧利用側の記録が異なります ({target}/{name})')
    return data


def check_windows_report(report, data):
    identity = report['identity']
    if (identity['GITHUB_SHA'] != data['checkout'] or identity['GITHUB_RUN_ID'] != str(data['run_id'])
            or report['observation'] != 'complete' or report['compatibility'] != 'PASS'):
        raise ValueError('Windows の計測元または完了状態が異なります')
    expected = {'select', 'inline_aabb', 'archive_merge', 'archive_intersect'}
    comparisons = report['comparisons']
    if set(comparisons) != expected or any(v is not True for v in comparisons.values()):
        raise ValueError('Windows の比較結果が不足または不一致です')
    if len(report['archives_before']) != 4 or report['archives_before'] != report['archives_after']:
        raise ValueError('Windows の計測前後でライブラリが異なります')
    units = {'btDbvt', 'btDbvtBroadphase', 'btCompoundShape', 'btCompoundCollisionAlgorithm',
             'scene_create', 'probe'}
    profiles = report['profiles']
    if set(profiles) != units or any(profile[k] != 'sse' for profile in profiles.values()
                                     for k in ('Select', 'Intersect', 'Merge')):
        raise ValueError('Windows の SSE 設定が異なります')


def check_numeric(folder):
    data = json.loads((NUMERIC / 'provenance.json').read_bytes())
    required = {'inputs.tsv', 'inline-aabb.tsv', 'archive-merge.tsv', 'archive-intersect.tsv', 'select.tsv'}
    if set(data['members']) != required:
        raise ValueError('Windows の数値記録が不正です')
    for name, source in data['members'].items():
        if digest((NUMERIC / name).read_bytes()) != source['sha256']:
            raise ValueError(f'Windows の数値記録が異なります ({name})')
    if folder:
        archive = folder / (str(data['artifact_id']) + '.zip')
        if digest(archive.read_bytes()) != data['zip_sha256']:
            raise ValueError('Windows 数値検査の ZIP の SHA-256 が異なります')
        with ZipFile(archive) as z:
            check_windows_report(json.loads(z.read('report.json')), data)
            for name in ('native-source-association.json', 'rust-binary.json'):
                if json.loads(z.read(name)) != data[name]:
                    raise ValueError(f'Windows の計測元が異なります ({name})')
            for name, expected in data['commands_and_results'].items():
                if json.loads(z.read(name)) != expected:
                    raise ValueError(f'Windows の実行内容が異なります ({name})')
            for name, expected in data['source_sha256'].items():
                if digest(z.read(name)) != expected:
                    raise ValueError(f'Windows の計測ソースが異なります ({name})')
            for name, source in data['members'].items():
                if digest(z.read(source['member'])) != source['sha256']:
                    raise ValueError(f'Windows の数値記録が元の ZIP と異なります ({name})')
    return data['artifact_id']


def reference(folder=None):
    manifest = json.loads((HERE / 'data/source.json').read_bytes())
    captures = manifest['captures']
    files = manifest['files']
    if set(captures) != set(HOSTS):
        raise ValueError('旧 DBVT の計測環境が不足または重複しています')
    for key, info in captures.items():
        sse = key == 'windows-x64'
        ffi = key == 'windows-x64-ffi'
        if (info['policy'] != ('mmd-win64-sse' if sse else 'generic-reference')
                or info['variant'] != ('ffi-default' if ffi else 'original')):
            raise ValueError(f'旧版の計算設定が不正です ({key})')
        profile = 'sse' if sse else 'generic'
        validate_profile('\n'.join(info['profile']).encode(), profile, ffi_default=ffi)
        select = 'select-' + info['policy']
        validate_select(read_data(select, files[select]), profile)
        if folder:
            check_archive(folder, key, info, files, manifest['commit'])
    expected = {name for key, info in captures.items() for name, _ in records(key, info)}
    if set(files) != expected:
        raise ValueError('DBVT の記録に不足または余分なファイルがあります')
    inputs = read_data('inputs', files['inputs'])
    generated = subprocess.check_output([sys.executable, '-I', '-B', HERE / 'cases.py'])
    if validate_corpus(inputs) != 2355 or inputs != generated.replace(b'\r\n', b'\n'):
        raise ValueError('旧検査と入力が異なります')
    return manifest


def build(work):
    def compile_rust(args):
        subprocess.run([*RUSTC, *args], check=True, cwd=ROOT, timeout=300)

    def library(name, source, *args):
        compile_rust(['--crate-type=rlib', '--crate-name', name, *args, source, '--out-dir', work])
        return f'{name}={work / ("lib" + name + ".rlib")}'

    crates = ROOT / 'rust/crates'
    crt = library('mds_crtmath', crates / 'mds-crtmath/src/lib.rs')
    math = library('dbvt_math', crates / 'mds-bullet/src/core/math.rs', '--extern', crt)
    deps = ['--extern', math, '-L', f'dependency={work}']
    suffix = '.exe' if os.name == 'nt' else ''
    lifecycle = work / ('lifecycle' + suffix)
    replay = work / ('replay' + suffix)
    compile_rust([*deps, HERE / 'lifecycle.rs', '-o', lifecycle])
    compile_rust([*deps, '--test', HERE / 'replay.rs', '-o', replay])
    return lifecycle, replay


def run(exe, args, env, log):
    result = subprocess.run([exe, *args], env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, timeout=300)
    log.write_bytes(result.stdout)
    if result.returncode:
        raise RuntimeError(f'Rust 検証器の実行に失敗しました ({log})')
    return result.stdout


def replay_host(key, info, files, work, out, programs):
    policy = info['policy']
    base = out / key
    base.mkdir(exist_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith('DBVT_')}
    env.update(DBVT_POLICY=policy, DBVT_FIXTURES=str(work))
    lifecycle, replay = programs
    events = run(lifecycle, [policy], env, base / 'lifecycle.tsv').splitlines()
    if len(events) != 10 or events != read_data('lifecycle', files['lifecycle']).splitlines():
        raise ValueError(f'ノードの解放順が異なります ({key})')
    select = 'select-' + policy
    (work / 'original-select-stdout.log').write_bytes(read_data(select, files[select]))
    (work / 'native-3.tsv').write_bytes(read_data(key, files[key]))
    for order in range(4):
        (work / f'rust-{order}.tsv').unlink(missing_ok=True)
    result = run(replay, ['--color=never', '--format=pretty'], env, base / 'tests.log')
    validate_test_result(result)
    actual = {s[5:-7].removesuffix(b' - should panic').decode()
              for s in result.splitlines() if s.startswith(b'test ') and s.endswith(b' ... ok')}
    if actual != set((HERE / 'required.txt').read_text(encoding='utf-8').splitlines()):
        raise ValueError(f'DBVT 試験一覧が異なります ({key})')
    compare_streams(work)
    print(key, policy, '19 tests, 4 x 2355 operations, 10 life cycles', flush=True)
    return dict(policy=policy, artifact=info['artifact'], tests=sorted(actual), operations=4 * 2355,
                lifecycle=len(events))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out-dir', type=Path, required=True)
    parser.add_argument('--archives', type=Path, help='元の ZIP を識別子.zip の名前で置いたディレクトリ')
    parser.add_argument('--consumer-archives', type=Path, help='利用側の 4 環境の ZIP の保存先')
    args = parser.parse_args()
    out = args.out_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    report = out / 'dbvt.json'
    report.unlink(missing_ok=True)
    data = reference(args.archives)
    files = data['files']
    consumer = check_consumers(args.consumer_archives, files)
    summary = dict(consumer_reference=consumer['commit'], consumer_archives_checked=bool(args.consumer_archives),
                   reference=data['commit'], archives_checked=bool(args.archives),
                   numeric_artifact=check_numeric(args.archives), platform=sys.platform,
                   arch=platform.machine(), captures={})
    with tempfile.TemporaryDirectory(dir=out) as directory:
        work = Path(directory)
        (work / 'inputs.tsv').write_bytes(read_data('inputs', files['inputs']))
        for order in range(3):
            name = f'controlled-{order}'
            (work / f'native-{order}.tsv').write_bytes(read_data(name, files[name]))
        programs = build(work)
        for key in HOSTS:
            info = data['captures'][key]
            summary['captures'][key] = replay_host(key, info, files, work, out, programs)
    report.write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')


if __name__ == '__main__':
    main()
