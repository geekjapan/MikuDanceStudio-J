"""capture.py の子プロセス。固定 SHA から別展開した旧検査の採取と検証だけを使う。"""
import ast
import gzip
import inspect
import json
import lzma
from pathlib import Path
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from capture import POLICY, RUSTC, SUITES, digest, require, run, save

name, destination = sys.argv[1:3]
require(name in SUITES, '不明な検査')
root = Path.cwd()
scratch = root.parent
suite = root / 'tools' / f'bullet-rust-{name}-check'
data = Path(destination) / 'data' / name
evidence_dir = Path(destination) / 'evidence'
log = evidence_dir / name
work = scratch / name
shadow = work / 'shadow'
broad = name == 'dbvt-broadphase'
mmd = name == 'mmd-collision'
archive = 'dbvt' if broad else 'world'
library = scratch / archive / 'libBullet.a'
members = json.loads((evidence_dir / f'{archive}.json').read_bytes())
flags = members['flags']

sys.path.insert(0, str(suite))
import cases
import check
import trace
if not broad:
    import evidence
    import hooks


def profile(source, options, tag):
    text = run(['clang++', *options, '-E', source]).decode()
    policy = check.classify(text) if broad else evidence.policy(text)
    require(policy['policy'] == POLICY, f'旧版の演算規則が異なる {policy}')
    save(log / f'{tag}-policy.json', policy)


def instrument():
    check.copy_sources(shadow)
    original = {path: (root / path).read_bytes() for path in hooks.OBSERVATION_PATHS}
    edits = hooks.instrument(shadow, suite)
    hooks.inverse(shadow, edits, original)
    save(log / 'edits.json', edits)
    options = check.native_flags(root) if mmd else evidence.native_flags('Linux', str(root))
    require(list(map(str, options)) == flags, '旧版のコンパイル条件')
    source = work / 'macro.cpp'
    source.write_bytes(evidence.macro_source())
    run(['clang++', *flags, source, '-o', work / 'macro'])
    macros = run([work / 'macro'])
    (log / 'macros.txt').write_bytes(macros)
    lines = macros.decode().splitlines()
    require([line.split('=', 1)[0] for line in lines] == evidence.MACROS, '旧版の ABI マクロ名が異なる')
    undefined = '<undefined>'
    expected = {
        'BT_USE_SSE': '', 'BT_USE_DOUBLE_PRECISION': undefined, 'BT_NO_PROFILE': '1',
        'WIN32': undefined, '_MSC_VER': undefined, '_M_X64': undefined,
        '__x86_64__': '1', '__aarch64__': undefined, 'MDS_BT_SYSTEM_MATH': undefined,
        'sinf': 'mds_crt_sinf', 'cosf': 'mds_crt_cosf', 'atan2f': 'mds_crt_atan2f',
        'pointer_bits': '64', 'scalar_bytes': '4',
    }
    require(dict(line.split('=', 1) for line in lines) == expected, '旧版の ABI と数学関数の条件')


def binary(tag):
    overrides = []
    options = list(flags)
    source = suite / 'oracle.cpp'
    if tag == 'observed':
        source = shadow / source.relative_to(root)
        if mmd:
            options = check.native_flags(shadow)
        options += ['-include', suite / 'observer.h', '-DDW_OBSERVED=1']
        for item in hooks.NATIVE_OBSERVATIONS:
            path = shadow / (item if mmd else item[1])
            obj = work / f'{tag}-{path.stem}.o'
            run(['clang++', *options, '-c', path, '-o', obj])
            overrides.append(obj)
    profile(source, options, tag)
    obj = work / f'{tag}.o'
    run(['clang++', *options, '-c', source, '-o', obj])
    mapping = work / f'{tag}.map'
    exe = work / tag
    deps = [] if broad else [scratch / 'libmds_crtmath.a', '-ldl', '-lpthread', '-lm']
    run(['clang++', obj, *overrides, library, *deps, f'-Wl,-Map,{mapping}', '-o', exe])
    link_map = mapping.read_bytes()
    loaded = link_map.decode().splitlines()
    require(all(f'LOAD {p}' in loaded for p in (obj, *overrides)), '観測用のオブジェクトが選択されていない')
    save(log / f'{tag}-build.json', {
        'executable': digest(exe.read_bytes()), 'link_map': digest(link_map),
        'archive': digest(library.read_bytes()), 'consumer': digest(source.read_bytes()),
        'objects': {p.name: digest(p.read_bytes()) for p in (obj, *overrides)},
    })
    if broad:
        require(all(f'{library}({s}.o)' in link_map.decode() for s in ('btDbvt', 'btDbvtBroadphase')),
                'DBVT 実体の選択')
        return
    selected = evidence.selected_members(link_map, 'Linux', str(library))
    require(selected and set(selected) <= {item[2] for item in members['objects']},
            '選択されたメンバーが旧アーカイブに存在しない')
    save(log / f'{tag}-selected.json', sorted(selected))
    if tag == 'observed':
        original = set(json.loads((log / 'native-selected.json').read_bytes()))
        replaced = {p.name.removeprefix('observed-') for p in overrides}
        require(selected <= original and original - selected == replaced,
                '元のメンバーから観測対象だけが置き換わっていない')


def ranked_input(inputs, records):
    # 個数、所有者、木の先行順、AABB のビット列は保存する。順位は同じ木の
    # 生存ノードと再利用待ちノードを合わせたアドレス昇順で、各観測点ごとに作る。
    for row in records:
        for tree in row[12] if broad else row['trees']:
            nodes, free = tree
            addresses = [node[1] for node in nodes] + ([free] if free else [])
            ranks = {value: rank for rank, value in enumerate(sorted(addresses), 1)}
            require(len(addresses) == len(ranks), '同一の木にアドレス重複')
            for node in nodes:
                node[1] = ranks[node[1]]
            if free:
                tree[1] = ranks[free]
    return trace.bind_inputs(inputs, records).encode()


def capture(inputs, mode, macros):
    rows, receipts = {}, {}
    for tag in ('native',) if broad else ('native', 'observed'):
        receipt = log / f'{tag}-{mode}.jsonl'
        diagnostics = log / f'{tag}-{mode}.stderr'
        command = [work / tag] if mmd else [work / tag, mode, receipt]
        raw = run(command, data=inputs.encode(), log=diagnostics)
        (log / f'{tag}-{mode}.gz').write_bytes(gzip.compress(raw, mtime=0))
        observed = tag == 'observed'
        if broad:
            records = trace.validate(raw, inputs, True)
            trace.validate_allocator(receipt.read_bytes(), records, mode, macros)
        elif mmd:
            records = trace.frames(raw, inputs, observed=observed)
            evidence.validate_native_lifetimes(diagnostics.read_bytes(), inputs, observed=observed)
            if observed:
                trace.validate_lifetimes(records)
        else:
            records = trace.validate(raw, inputs, native=True, observed=observed)
            receipts[tag] = receipt.read_bytes()
            domain = 'generated-dbvt-node-sites' if observed else 'unmodified-control'
            trace.validate_allocator(receipts[tag], records, mode, domain=domain)
            if observed:
                trace.validate_physical(diagnostics.read_bytes(), inputs)
        rows[tag] = records

    if broad:
        # 末尾の木だけは次の入力用。旧版の比較対象 12 要素をすべて保持する。
        expected = b''.join((json.dumps(row[:12] + [None], separators=(',', ':')) + '\n').encode()
                            for row in records)
    elif mmd:
        require(trace.common(rows['native']) == trace.common(rows['observed']), 'MMD 観測の干渉')
        expected = raw
    else:
        trace.validate_noninterference(receipts['native'], rows['native'],
                                       receipts['observed'], rows['observed'], mode)
        expected = b''.join(line for line in raw.splitlines(keepends=True) if not line.startswith(b'T '))
    return expected, None if mmd else ranked_input(inputs, records)


def historical_run(target, inputs):
    # 変更を加える先は固定コミットの旧 Rust トレース実行器の専用コピー。
    exe = work / 'old-rust'
    runner = target / suite.relative_to(root) / 'runner.rs'
    args = [*RUSTC, '--cfg', 'test', '--extern', f'mds_crtmath={scratch / "libmds_crtmath.rlib"}']
    if not broad:
        args.append('-O')
    run([*args, runner, '-o', exe], cwd=root / 'rust')
    command = [exe] if mmd else [exe, POLICY]
    raw = run(command, data=inputs.encode())
    if broad:
        rows = trace.validate(raw, inputs, False)
        raw = raw.replace(b' ', b'')
    elif mmd:
        rows = trace.frames(raw, inputs)
        trace.validate_lifetimes(rows)
    else:
        rows = trace.validate(raw, inputs)
    return raw, rows


def directed(label, baseline, changed):
    if broad:
        # 旧 DBVT の witness は列番号を関数内に持つ。再定義せず同じ表を記録する。
        function = ast.parse(inspect.getsource(check.witness)).body[0]
        columns = ast.literal_eval(function.body[0].value.value)
        return columns[label], check.witness(label, baseline, changed)
    if mmd:
        field = hooks.MUTANTS[label][3]
        return [field], [i for i, (a, b) in enumerate(zip(baseline, changed, strict=True))
                         if trace.semantic_projection(a, field) != trace.semantic_projection(b, field)]
    fields = evidence.semantic_fields(label)
    return fields, [i for i, (a, b) in enumerate(zip(baseline, changed, strict=True))
                    if any(a[key] != b[key] for key in fields)]


def historical_controls(inputs, expected):
    original = root if broad else shadow
    target = work / 'controls'
    for folder in ('rust/crates/mds-bullet/src/core', 'rust/crates/mds-bullet/tests',
                   'tools/bullet-rust-dbvt-check', suite.relative_to(root)):
        shutil.copytree(original / folder, target / folder)
    core = target / 'rust/crates/mds-bullet/src/core'
    sources = {p: p.read_bytes() for p in core.glob('*.rs')}
    plain, baseline = historical_run(target, inputs)
    require(plain == expected, '対照用 Rust 実行器が旧 C++ 出力と異なる')
    results = {}
    for label in check.CONTROLS if broad else hooks.MUTANTS:
        require(all(p.read_bytes() == content for p, content in sources.items()), '対照の変更が混在')
        edit = check.mutate(target, label) if broad else hooks.mutate(target, label)[0]
        path = target / edit['path']
        require(path in sources, 'Rust コア以外の変更')
        raw, changed = historical_run(target, inputs)
        watched, indices = directed(label, baseline, changed)
        require(raw != expected and indices, f'狙った観測に差異がない {label}')
        results[label] = {'file': path.name, 'old': edit['old'], 'new': edit['new'],
                          'watched': watched, 'first': indices[0], 'hits': len(indices),
                          'sha256': digest(raw)}
        path.write_bytes(sources[path])
        print(name, label, indices[0], len(indices), digest(raw), flush=True)
    save(log / 'mutations.json', results)


def main():
    for directory in (data, log, work):
        directory.mkdir()
    inputs, histories = cases.corpus()
    if broad:
        check.fixed_inputs()
    (data / 'commands.txt').write_bytes(inputs.encode())
    save(data / 'cases.json', histories)
    for item in ('btDbvt', 'btDbvtBroadphase'):
        path = root / f'recipes/bullet275/bullet-src/src/BulletCollision/BroadphaseCollision/{item}.cpp'
        profile(path, flags, item)
    binary('native')
    macros = None
    if broad:
        macros = trace.validate_profile(run([work / 'native', 'profile']), POLICY)
        save(log / 'macros.json', macros)
    else:
        instrument()
        binary('observed')

    expected = None
    files = {}

    def record(filename, raw):
        files[filename] = {'size': len(raw), 'sha256': digest(raw)}
        if filename.endswith('.xz'):
            (data / filename).write_bytes(lzma.compress(raw, preset=5))

    record('commands.txt', inputs.encode())
    record('cases.json', (data / 'cases.json').read_bytes())
    modes = ('mmd',) if mmd else ('ascending', 'descending', 'alternating', 'ordinary')
    for mode in modes:
        raw, bound = capture(inputs, mode, macros)
        if expected is None:
            expected = raw
            record('expected.xz', raw)
        require(raw == expected, f'{name} の配置で出力が異なる {mode}')
        if bound is not None:
            record(f'{mode}.xz', bound)
        print(name, mode, len(histories), len(inputs.splitlines()), digest(raw), flush=True)
    if sys.argv[3:] == ['--mutations']:
        historical_controls(inputs, expected)
    save(log / 'suite.json', {'cases': len(histories), 'steps': len(inputs.splitlines()), 'files': files})


if __name__ == '__main__':
    main()
