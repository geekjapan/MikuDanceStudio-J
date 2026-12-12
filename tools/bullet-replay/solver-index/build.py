"""製品と同じ Rust コアを一時領域にコピーして観測用の呼び出しを加える。"""
from pathlib import Path
import shutil
import subprocess
import os

HERE = Path(__file__).resolve().parent
CRATES = HERE.parents[2] / 'rust/crates'
RUSTC = ['rustup', 'run', '1.95.0', 'rustc', '--edition=2021', '-C', 'opt-level=2', '-D', 'warnings']


def edit(path, old, new):
    text = path.read_text(encoding='utf-8')
    if text.count(old) != 1:
        raise ValueError(f'観測箇所を一意に特定できません ({path.name}, {old})')
    path.write_bytes(text.replace(old, new).encode())


def instrument(core):
    solver = core / 'solver.rs'
    group = 'let mut solver = GroupSolver::setup('
    lookup = 'if let Some(id) = self.companion_id(original) {'
    iteration = 'solver.iterate(bodies, joints, |_, _| {})?;'
    edit(solver, group, 'crate::observe::group(objects, manifolds, selection);\n    ' + group)
    edit(solver, lookup, '''crate::observe::lookup(self, original, self.objects[original].companion_id);
        ''' + lookup)
    edit(solver, iteration, '''crate::observe::setup(&solver);
    solver.iterate(bodies, joints, crate::observe::iteration)?;
    crate::observe::finish(&solver.bodies);''')
    header = 'let ids = [a_id?, b_id?];'
    edit(core / 'contact_solver.rs', header, header + '''
        crate::observe::access(pool, "setup_a", ids[0]);
        crate::observe::access(pool, "setup_b", ids[1]);''')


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
    for variant in ('original', 'observed', 'reset'):
        if variant == 'observed':
            instrument(core)
        if variant == 'reset':
            reset_companions(core)
        exe = work / (variant + suffix)
        flags = ['--cfg', 'observe'] if variant != 'original' else []
        compile_rust(work, '--extern', 'mds_crtmath=libmds_crtmath.rlib', *flags, 'replay.rs', '-o', exe)
        yield variant, exe
