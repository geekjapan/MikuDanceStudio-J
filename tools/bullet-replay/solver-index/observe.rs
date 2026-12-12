use crate::core::contact_solver::ContactManifold;
use crate::core::islands::IslandObject;
use crate::core::solver::{GroupSelection, GroupSolver, Phase, RowKind, SolveEvent, SolverBodies};
use crate::{GROUP, IDS};

fn id(index: usize) -> usize {
    IDS.get()[index]
}

pub fn group(
    objects: &[IslandObject],
    contacts: &[ContactManifold<'_>],
    selection: GroupSelection<'_>,
) {
    let (step, call) = GROUP.get();
    GROUP.set((step, call + 1));
    eprint!("group step={step} call={call} bodies=");
    for &i in selection.bodies {
        eprint!(
            "{}:{}:{},",
            id(i),
            objects[i].island_tag,
            objects[i].companion_id
        );
    }
    eprint!(" manifolds=");
    for &i in selection.manifolds {
        let contact = &contacts[i];
        let [a, b] = contact.bodies.map(id);
        eprint!("{a}:{b}:{},", contact.points.len());
    }
    eprintln!(" constraints={}", selection.joints.len());
}

pub fn lookup(pool: &SolverBodies<'_>, original: usize, companion: i32) {
    eprintln!(
        "lookup body={} companion={companion} size={} capacity={}",
        id(original),
        pool.live_len(),
        pool.native_capacity()
    );
}

pub fn access(pool: &SolverBodies<'_>, phase: &str, index: usize) {
    // 旧検査に合わせ、現在のグループの外にあるスロットは中身を参照せず -3 と記録する。
    let owner = pool
        .live_entries()
        .get(index)
        .map_or(-3, |b| b.original.map_or(-1, |i| id(i) as i32));
    eprintln!(
        "access {phase} index={index} size={} capacity={} owner={owner}",
        pool.live_len(),
        pool.native_capacity()
    );
}

pub fn setup(solver: &GroupSolver<'_, '_>) {
    let pool = &solver.bodies;
    eprintln!(
        "pool size={} capacity={}",
        pool.live_len(),
        pool.native_capacity()
    );
    for (index, entry) in pool.live_entries().iter().enumerate() {
        eprintln!(
            "entry index={index} body={}",
            entry.original.map_or(-1, |i| id(i) as i32)
        );
    }
    for (index, row) in solver.normals.iter().enumerate() {
        let [a, b] = row.numeric.bodies;
        eprintln!("row index={index} a={a} b={b}");
    }
}

pub fn iteration(solver: &GroupSolver<'_, '_>, event: SolveEvent) {
    if let SolveEvent::Row {
        kind,
        phase: Phase::Before,
        index,
        ..
    } = event
    {
        let (phase, mut ids) = match kind {
            RowKind::Normal => ("normal", solver.normals[index].numeric.bodies),
            RowKind::Friction => ("friction", solver.frictions[index].numeric.bodies),
            _ => panic!("この場面にはジョイントがありません"),
        };
        // 引数を評価する順だけが処理系により異なる。向きは row 行でも比較する。
        ids.sort_unstable();
        for i in ids {
            access(&solver.bodies, phase, i);
        }
    }
}

pub fn finish(pool: &SolverBodies<'_>) {
    for i in 0..pool.live_len() {
        access(pool, "finish", i);
    }
}
