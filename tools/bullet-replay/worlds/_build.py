"""現在の Rust 実装の一時コピーに、公開 API の外からは見えない観測点を追加する。"""
import hashlib
import os
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
CRATES = HERE.parents[2] / 'rust' / 'crates'
RUSTC = ('rustup', 'run', '1.95.0', 'rustc', '--edition=2021')

# 旧検査は --cfg test で試験一式を読み込んでいた。この再生で必要な定義だけを有効化する。
TEST_API = {
    'axis_sweep.rs': ('    pub fn edges(&self)',),
    'dbvt.rs': ('    address_ranks: Option<Vec<usize>>,', '            address_ranks: None,',
                '    pub(crate) fn test_counters(', '    pub(crate) fn bind_native_address_ranks(',
                '        if let Some(ranks) = &self.address_ranks {'),
    'dbvt_broadphase.rs': ('#[derive(Clone, Debug, PartialEq)]\npub struct Observation {',
                           'impl DbvtBroadphase {\n    pub fn observation(',
                           'type NativeNodeAddressRank = ',
                           'impl DbvtBroadphase {\n    pub(crate) fn bind_native_address_ranks('),
}

# 挿入位置とコード。前後の本体は置き換えずに各注記を一度だけ挿入する。
HOOKS = {
    'dispatcher.rs': (
        ('let key = AlgorithmKey(u32::try_from(slot).expect("algorithm slot exceeds u32"));',
         '\n            crate::observer::algorithm_alloc(key.0);', 'after'),
        ('        self.manifolds.push(DispatcherManifold {',
         '        crate::observer::manifold_alloc(key.0, bodies);\n', 'before'),
        ('            self.manifolds[index].manifold.clear_contacts();',
         '            crate::observer::manifold_free(key.0);\n', 'before'),
        ('        self.algorithms[key.0 as usize] = None;',
         '\n        crate::observer::algorithm_free(key.0);', 'after'),
    ),
    'discrete_collision_world.rs': (
        ('        if let Some(key) = self.proxy_by_body.pop() {',
         '\n            crate::observer::unregister(self.broadphase.owner(key));', 'after'),
    ),
    'mmd_collision_world.rs': (
        ('        if let Some(key) = self.proxy_by_body.pop() {',
         '\n            crate::observer::unregister(self.sweep.handle(key).unwrap().owner);', 'after'),
        ('    fn update_aabb_at(&mut self, objects: &mut WorldObjects, i: usize) {',
         '\n        crate::observer::update(i, true);', 'after'),
        ('\n    }\n\n    fn detect(&mut self, objects: &WorldObjects) {',
         '\n        crate::observer::update(i, false);', 'before'),
        ('    fn detect(&mut self, objects: &WorldObjects) {',
         '\n        for key in crate::observer::drain() { '
         'self.dispatcher.release(super::pair_cache::AlgorithmKey(key)); }', 'after'),
    ),
}


def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f'観測位置が一意に決まらない {old!r}')
    return text.replace(old, new)


def instrument(path):
    source = path.read_text(encoding='utf-8')
    for definition in TEST_API.get(path.name, ()):
        source = replace_once(source, '#[cfg(test)]\n' + definition, definition.lstrip(' '))
    for anchor, addition, where in HOOKS.get(path.name, ()):
        source = replace_once(source, anchor, anchor + addition if where == 'after' else addition + anchor)
    fixture = HERE / 'fixtures' / path.name
    if fixture.exists():
        source += '\n' + fixture.read_text(encoding='utf-8')
    return source.encode()


def source_files():
    directories = (CRATES / 'mds-bullet/src/core', CRATES / 'mds-crtmath/src',
                   HERE / 'runner', HERE / 'fixtures')
    paths = [HERE / 'check.py', HERE / '_build.py']
    for directory in directories:
        paths.extend(directory.rglob('*.rs'))
    return {p.relative_to(HERE.parents[2]).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(paths)}


def prepare(folder):
    core = folder / 'core'
    core.mkdir()
    for source in (CRATES / 'mds-bullet/src/core').glob('*.rs'):
        (core / source.name).write_bytes(instrument(source))
    for path in (HERE / 'runner').glob('*.rs'):
        (folder / path.name).write_bytes(path.read_bytes())
    run_rustc(['--crate-type', 'rlib', '--crate-name', 'mds_crtmath', '-O',
               CRATES / 'mds-crtmath/src/lib.rs', '--out-dir', folder], folder)
    return {p.relative_to(folder).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(folder.rglob('*.rs'))}


def run_rustc(args, folder):
    result = subprocess.run([*RUSTC, *args], cwd=folder, capture_output=True, timeout=360)
    if result.returncode:
        raise ValueError(result.stderr.decode(errors='replace'))


def compile_runner(folder, *, optimize=True):
    exe = folder / ('runner.exe' if os.name == 'nt' else 'runner')
    flags = ['-O'] if optimize else []
    run_rustc([*flags, '--extern', 'mds_crtmath=libmds_crtmath.rlib', 'main.rs', '-o', exe], folder)
    return exe
