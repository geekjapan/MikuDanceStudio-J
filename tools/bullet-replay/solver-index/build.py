"""製品と同じ Rust コアを一時領域にコピーして観測用の呼び出しを加える。"""
from pathlib import Path
import shutil
import subprocess
import os

HERE = Path(__file__).resolve().parent
CRATES = HERE.parents[2] / 'rust/crates'
RUSTC = ['rustup', 'run', '1.95.0', 'rustc', '--edition=2021', '-C', 'opt-level=2', '-D', 'warnings']


def edit(path, old, new, *, count=1):
    text = path.read_text(encoding='utf-8')
    if text.count(old) != count:
        raise ValueError(f'観測箇所が {count} 件ではありません ({path.name}, {old})')
    path.write_bytes(text.replace(old, new).encode())


def instrument(core):
    solver = core / 'solver.rs'
    group = 'let mut solver = GroupSolver::setup_constraints('
    lookup = 'if let Some(id) = self.companion_id(original) {'
    iteration = 'solver.iterate_constraints(bodies, joints, |_, _| {})?;'
    edit(solver, group, 'crate::observe::group(objects, manifolds, selection);\n    ' + group)
    edit(solver, lookup, '''crate::observe::lookup(self, original, self.objects[original].companion_id);
        ''' + lookup)
    edit(solver, iteration, 'crate::observe::setup(&solver);\n    ' + iteration)
    target = 'let target = pool.slot_mut(id);'
    edit(core / 'contact_solver.rs', target, '''crate::observe::access(
                    pool, if side == 0 { "setup_a" } else { "setup_b" }, id,
                );
                ''' + target)
    # 反復で選択した行の両引数と、書き戻しで使用した各要素をその場で記録する。
    edit(solver, '&mut self.bodies.workspace.slots,', '&mut self.bodies,', count=3)
    edit(solver, 'bodies: &mut [SolverBody],', "pool: &mut SolverBodies<'_>,")
    read = 'let [a, b] = row.bodies.map(|i| bodies[i]);'
    edit(solver, read, '''crate::observe::resolve(pool, row.bodies, lower_only);
    let bodies = &mut pool.workspace.slots[..];
    ''' + read)
    edit(solver, 'for solver_body in self.bodies.live_entries() {',
         '''for (index, solver_body) in self.bodies.live_entries().iter().enumerate() {
            crate::observe::access(&self.bodies, "finish", index);''')


def reverse_access_order(core, *, restore=False):
    for filename, iterator in (('contact_solver.rs', 'ids.iter().enumerate()'),
                               ('solver.rs', 'self.bodies.live_entries().iter().enumerate()')):
        old = ' in ' + iterator + ' {'
        new = ' in ' + iterator + '.rev() {'
        edit(core / filename, new if restore else old, old if restore else new)


def reset_companions(core):
    marker = 'self.workspace.live_len = 0;'
    edit(core / 'solver.rs', marker, '''for slot in self.workspace.live_entries() {
            if let Some(i) = slot.original {
                self.objects[i].companion_id = -1;
            }
        }
        ''' + marker)


def compile_rust(work, *args):
    subprocess.run([*RUSTC, *args], cwd=work, check=True, timeout=600)


def variants(work):
    core = work / 'core'
    shutil.copytree(CRATES / 'mds-bullet/src/core', core)
    for name in ['replay.rs', 'observe.rs']:
        shutil.copyfile(HERE / name, work / name)
    compile_rust(work, '--crate-type=rlib', '--crate-name=mds_crtmath',
                 CRATES / 'mds-crtmath/src/lib.rs')
    suffix = '.exe' if os.name == 'nt' else ''
    for variant in ('original', 'observed', 'reverse', 'reset'):
        if variant == 'observed':
            instrument(core)
        if variant == 'reverse':
            reverse_access_order(core)
        if variant == 'reset':
            reverse_access_order(core, restore=True)
            reset_companions(core)
        exe = work / (variant + suffix)
        flags = ['--cfg', 'observe'] if variant != 'original' else []
        compile_rust(work, '--extern', 'mds_crtmath=libmds_crtmath.rlib', *flags, 'replay.rs', '-o', exe)
        yield variant, exe
