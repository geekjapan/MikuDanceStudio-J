use super::*;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;

#[cfg(windows)]
mod imports;
mod shadow;

const OBSERVED: bool = option_env!("MDS_REPLAY_OBSERVED").is_some();
fn path(name: &str) -> PathBuf {
    let dir = std::env::var_os("MDS_REPLAY_INPUT").expect("MDS_REPLAY_INPUT");
    PathBuf::from(dir).join(name)
}
fn input(name: &str) -> Vec<u8> {
    std::fs::read(path(name)).unwrap()
}

#[cfg(windows)]
fn image_base() -> usize {
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> usize;
    }
    unsafe { GetModuleHandleW(std::ptr::null()) }
}
#[cfg(target_os = "linux")]
fn image_base() -> usize {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    let exe = std::env::current_exe().unwrap();
    let line = maps
        .lines()
        .find(|s| s.ends_with(exe.to_str().unwrap()))
        .unwrap();
    usize::from_str_radix(line.split_once('-').unwrap().0, 16).unwrap()
}
thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; }
fn emit(value: String) {
    ACTIVE.with(|a| {
        if a.get() {
            println!("FP {value}");
        }
    });
}
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}
fn mxcsr_snapshot() -> u32 {
    let mut raw = 0u32;
    unsafe {
        std::arch::asm!("stmxcsr [{out}]", out = in(reg) &mut raw, options(nostack, preserves_flags));
    }
    raw
}
fn positions(v: &[Vertex]) -> Vec<Vec<u32>> {
    v.iter().map(|v| bits(&v.position)).collect()
}
pub(super) fn parsed(nodes: &[Node]) {
    if !ACTIVE.with(|a| a.get()) {
        return;
    }
    fn walk(nodes: &[Node], parent: Vec<usize>) {
        for (i, n) in nodes.iter().enumerate() {
            let mut path = parent.clone();
            path.push(i);
            let values: Vec<String> = n
                .values
                .iter()
                .map(|v| match v {
                    Value::Int(i) => format!("[\"int\",{i}]"),
                    Value::Float(f) => format!("[\"float\",{}]", f.to_bits()),
                    Value::Str(s) => format!("[\"bytes\",{s:?}]"),
                })
                .collect();
            emit(format!("{{\"stage\":\"parsed\",\"path\":{path:?},\"kind\":{:?},\"name\":{},\"values\":[{}]}}", n.kind,
                n.name.as_ref().map_or("null".into(), |s| format!("{s:?}")), values.join(",")));
            for (j, child) in n.children.iter().enumerate() {
                let mut p = path.clone();
                p.push(j);
                match child {
                    Child::Node(child) => walk(std::slice::from_ref(child), p),
                    Child::Ref(r) => emit(format!(
                        "{{\"stage\":\"reference\",\"path\":{p:?},\"name\":{r:?}}}"
                    )),
                }
            }
        }
    }
    walk(nodes, Vec::new());
    emit("{\"stage\":\"parsed-end\"}".into());
}
pub(super) fn premerge(containers: &[Container]) {
    if !ACTIVE.with(|a| a.get()) {
        return;
    }
    for (i, c) in containers.iter().enumerate() {
        emit(format!("{{\"stage\":\"premerge\",\"ordinal\":{i},\"positions\":{:?},\"indices\":{:?},\"attributes\":{:?},\"matrix\":{:?},\"material_count\":{}}}", positions(&c.vertices), c.indices, c.face_material, bits(&c.transform.0), c.materials.len()));
    }
    emit("{\"stage\":\"premerge-end\"}".into());
}
pub(super) fn merged(m: &XMesh) {
    if !ACTIVE.with(|a| a.get()) {
        return;
    }
    emit(format!("{{\"stage\":\"merged-raw\",\"positions\":{:?},\"indices\":{:?},\"attributes\":{:?},\"material_count\":{},\"table\":{:?}}}",
        positions(&m.vertices), m.indices, m.face_material, m.materials.len(),
        m.attribute_table.iter().map(|t| [t.id,t.face_start,t.face_count,t.vertex_start,t.vertex_count]).collect::<Vec<_>>()));
}
#[test]
fn diagnostic() {
    println!("\nFP {{\"stage\":\"begin\",\"language\":\"rust\"}}");
    for id in [
        "floor-top",
        "floor-identity",
        "floor-affine",
        "cube",
        "frames",
    ] {
        let file = path(&format!("{id}.x"));
        let data = std::fs::read(&file).unwrap();
        let out = PathBuf::from(std::env::var_os("MDS_REPLAY_OUTPUT").unwrap());
        std::fs::write(
            out.join(format!("{id}.x.txt")),
            dump::describe(&file).unwrap(),
        )
        .unwrap();
        println!(
            "FP {{\"stage\":\"case\",\"id\":{id:?},\"mxcsr\":{}}}",
            mxcsr_snapshot()
        );
        ACTIVE.with(|a| a.set(true));
        let loaded = crate::load_x(&data).expect("fixed input load_x");
        ACTIVE.with(|a| a.set(false));
        let m = &loaded;
        println!("FP {{\"stage\":\"final-adjusted\",\"id\":{id:?},\"positions\":{:?},\"indices\":{:?},\"attributes\":{:?},\"material_count\":{},\"table\":{:?},\"mxcsr\":{}}}", positions(&m.vertices),m.indices,m.face_material,m.materials.len(),m.attribute_table.iter().map(|t| [t.id,t.face_start,t.face_count,t.vertex_start,t.vertex_count]).collect::<Vec<_>>(),mxcsr_snapshot());
    }
    let direct = input("transforms.bin");
    assert_eq!(direct.len(), 15 * 76);
    for (i, raw) in direct.chunks_exact(76).enumerate() {
        let (p, m) = operands(raw, 0);
        let sample_a = mxcsr_snapshot();
        let q = transform_coord(p, &m);
        let sample_b = mxcsr_snapshot();
        println!(
            r#"FP {{"stage":"direct","operation":"TransformCoord","matrix":{},"point":{},"words":{:?},"sample_a":{sample_a},"sample_b":{sample_b}}}"#,
            i / 5,
            i % 5,
            bits(&q)
        );
    }
    operation_diagnostic();
    println!("FP {{\"stage\":\"end\",\"status\":0}}");
}

#[derive(Clone, Copy)]
struct Operation {
    owner: [u32; 4],
    input: [u32; 19],
    values: [u32; 3],
    output: [u32; 3],
    destination: [u32; 3],
    samples: [u32; 2],
    sites: [usize; 5],
}
impl Operation {
    const EMPTY: Self = Self {
        owner: [0; 4],
        input: [0; 19],
        values: [0; 3],
        output: [0; 3],
        destination: [0; 3],
        samples: [0; 2],
        sites: [0; 5],
    };
}
#[derive(Clone, Copy)]
enum Capture {
    Idle,
    Armed(Operation),
    Running(Operation),
    Finished(Operation),
}
thread_local! {
    static CAPTURE: Cell<Capture> = const { Cell::new(Capture::Idle) };
    static MERGE_CURSOR: Cell<[u32; 2]> = const { Cell::new([u32::MAX, 0]) };
    static LINEAGE: RefCell<([[usize; 10]; 16], usize)> = const { RefCell::new(([[0; 10]; 16], 0)) };
}
#[inline(always)]
fn boundary() -> (u32, usize) {
    let mut sample = 0u32;
    let site: usize;
    unsafe {
        std::arch::asm!("stmxcsr [{sample}]", "lea {site}, [rip + 2f]", "2:",
        sample = in(reg) &mut sample, site = out(reg) site, options(nostack, preserves_flags));
    }
    (sample, site)
}
#[inline(always)]
fn code_site() -> usize {
    let site: usize;
    unsafe {
        std::arch::asm!("lea {site}, [rip + 2f]", "2:", site = out(reg) site, options(nostack, preserves_flags));
    }
    site
}
fn input_words(p: [f32; 3], m: &Mat4) -> [u32; 19] {
    let mut input = [0; 19];
    for (i, value) in p.iter().chain(m.0.iter()).enumerate() {
        input[i] = value.to_bits();
    }
    input
}
fn arm(owner: [u32; 4]) {
    CAPTURE.with(|slot| {
        assert!(matches!(slot.get(), Capture::Idle));
        slot.set(Capture::Armed(Operation {
            owner,
            ..Operation::EMPTY
        }));
    });
    MERGE_CURSOR.with(|c| c.set([u32::MAX, 0]));
    LINEAGE.with(|c| c.borrow_mut().1 = 0);
}
#[inline(always)]
pub(super) fn begin_operation(p: [f32; 3], m: &Mat4) {
    CAPTURE.with(|slot| {
        if let Capture::Armed(mut op) = slot.get() {
            op.input = input_words(p, m);
            let (sample, site) = boundary();
            op.samples[0] = sample;
            op.sites[0] = site;
            slot.set(Capture::Running(op));
        }
    });
}
#[inline(always)]
pub(super) fn intermediates(w: f32, e: f32, r: f32) {
    CAPTURE.with(|slot| {
        if let Capture::Running(mut op) = slot.get() {
            op.values = [w.to_bits(), e.to_bits(), r.to_bits()];
            op.sites[1] = code_site();
            slot.set(Capture::Running(op));
        }
    });
}
#[inline(always)]
pub(super) fn finish_operation(output: [f32; 3]) {
    let (sample, site) = boundary();
    CAPTURE.with(|slot| {
        if let Capture::Running(mut op) = slot.get() {
            op.output = output.map(f32::to_bits);
            op.samples[1] = sample;
            op.sites[2] = site;
            slot.set(Capture::Finished(op));
        }
    });
}
pub(super) fn merge_container() {
    if CAPTURE.with(|s| {
        matches!(
            s.get(),
            Capture::Armed(Operation {
                owner: [2, _, _, _],
                ..
            })
        )
    }) {
        MERGE_CURSOR.with(|c| c.set([c.get()[0].wrapping_add(1), 0]));
    }
}
pub(super) fn merge_source(vertices: &Vec<Vertex>, source: &Vertex, matrix: &Mat4) {
    if CAPTURE.with(|s| !matches!(s.get(), Capture::Idle)) {
        LINEAGE.with(|slot| {
            let mut lineage = slot.borrow_mut();
            let n = lineage.1;
            assert!(n < lineage.0.len());
            lineage.0[n] = [
                vertices.as_ptr() as usize,
                vertices.len(),
                vertices.capacity(),
                source as *const Vertex as usize,
                matrix as *const Mat4 as usize,
                0,
                0,
                0,
                std::mem::size_of::<Vertex>(),
                code_site(),
            ];
        });
    }
    CAPTURE.with(|slot| {
        if let Capture::Armed(mut op) = slot.get() {
            if op.owner[0] == 2 {
                let [container, vertex] = MERGE_CURSOR.with(|c| c.get());
                op.owner = [2, container, vertex, vertices.len() as u32];
                slot.set(Capture::Armed(op));
            }
        }
    });
}
pub(super) fn merge_destination(vertices: &Vec<Vertex>) {
    if CAPTURE.with(|s| !matches!(s.get(), Capture::Idle)) {
        LINEAGE.with(|slot| {
            let mut lineage = slot.borrow_mut();
            let n = lineage.1;
            assert!(n < lineage.0.len());
            lineage.0[n][5] = vertices.as_ptr() as usize;
            lineage.0[n][6] = vertices.len();
            lineage.0[n][7] = vertices.capacity();
            lineage.1 = n + 1;
        });
    }
    CAPTURE.with(|slot| {
        if let Capture::Finished(mut op) = slot.get() {
            if op.owner[0] == 2 && op.sites[4] == 0 {
                op.destination = vertices[op.owner[3] as usize].position.map(f32::to_bits);
                op.sites[4] = code_site();
                slot.set(Capture::Finished(op));
            }
        }
    });
}
fn emit_operation(kind: &str, op: Operation, base: usize) {
    println!("FP {{\"stage\":\"operation\",\"kind\":{kind:?},\"owner\":{:?},\"input\":{:?},\"values\":{:?},\"output\":{:?},\"destination\":{:?},\"samples\":{:?},\"sites\":{:?},\"base\":{base}}}",
        op.owner, op.input, op.values, op.output, op.destination, op.samples, op.sites);
}
fn complete(output: [f32; 3], caller: [usize; 2]) -> Operation {
    let mut op = CAPTURE.with(|slot| {
        let old = slot.replace(Capture::Idle);
        match old {
            Capture::Finished(op) => op,
            _ => panic!("missing actual operation"),
        }
    });
    assert_eq!(op.output, output.map(f32::to_bits));
    op.sites[3] = caller[0];
    if op.owner[0] == 1 {
        op.sites[4] = caller[1];
    } else {
        assert_eq!(op.destination, op.output);
        assert_ne!(op.sites[4], 0);
    }
    op
}
#[inline(never)]
fn hardware(p: [f32; 3], m: &Mat4, owner: [u32; 4]) -> Operation {
    let mut op = Operation {
        owner,
        input: input_words(p, m),
        ..Operation::EMPTY
    };
    unsafe {
        std::arch::asm!(
        "stmxcsr [{samples}]", "lea {start}, [rip + 2f]", "2:",
        "movss xmm5, [{p}]", "movss xmm6, [{p} + 4]", "movss xmm7, [{p} + 8]",
        "movss xmm0, [{m} + 12]", "mulss xmm0, xmm5",
        "movss xmm4, [{m} + 28]", "mulss xmm4, xmm6", "addss xmm0, xmm4",
        "movss xmm4, [{m} + 44]", "mulss xmm4, xmm7", "addss xmm0, xmm4", "addss xmm0, [{m} + 60]",
        "movss [{values}], xmm0", "rcpss xmm1, xmm0", "movss [{values} + 4], xmm1",
        "movaps xmm2, xmm1", "addss xmm2, xmm1", "mulss xmm1, xmm1", "mulss xmm0, xmm1",
        "subss xmm2, xmm0", "movss [{values} + 8], xmm2",
        "movss xmm0, [{m}]", "mulss xmm0, xmm5", "movss xmm4, [{m} + 16]", "mulss xmm4, xmm6", "addss xmm0, xmm4",
        "movss xmm4, [{m} + 32]", "mulss xmm4, xmm7", "addss xmm0, xmm4", "addss xmm0, [{m} + 48]", "mulss xmm0, xmm2", "movss [{out}], xmm0",
        "movss xmm0, [{m} + 4]", "mulss xmm0, xmm5", "movss xmm4, [{m} + 20]", "mulss xmm4, xmm6", "addss xmm0, xmm4",
        "movss xmm4, [{m} + 36]", "mulss xmm4, xmm7", "addss xmm0, xmm4", "addss xmm0, [{m} + 52]", "mulss xmm0, xmm2", "movss [{out} + 4], xmm0",
        "movss xmm0, [{m} + 8]", "mulss xmm0, xmm5", "movss xmm4, [{m} + 24]", "mulss xmm4, xmm6", "addss xmm0, xmm4",
        "movss xmm4, [{m} + 40]", "mulss xmm4, xmm7", "addss xmm0, xmm4", "addss xmm0, [{m} + 56]", "mulss xmm0, xmm2", "movss [{out} + 8], xmm0",
        "lea {end}, [rip + 3f]", "3:", "stmxcsr [{samples} + 4]",
        p = in(reg) p.as_ptr(), m = in(reg) m.0.as_ptr(), values = in(reg) op.values.as_mut_ptr(),
        out = in(reg) op.output.as_mut_ptr(), samples = in(reg) op.samples.as_mut_ptr(),
        start = out(reg) op.sites[0], end = out(reg) op.sites[2],
        out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm4") _, out("xmm5") _, out("xmm6") _, out("xmm7") _,
        options(nostack, preserves_flags));
    }
    op
}
#[repr(C)]
struct Witness {
    operation: Operation,
    raw: [u8; 1024],
    length: usize,
    pointer: usize,
    ordinal: usize,
    sink: usize,
    sites: [usize; 3],
    handoff: [usize; 3],
    handoff_sites: [usize; 2],
    handoff_ordinal: usize,
    handoff_kind: u32,
    lineage: [[usize; 10]; 16],
    count: usize,
    returned: [usize; 6],
    caller: [usize; 2],
}
impl Witness {
    const EMPTY: Self = Self {
        operation: Operation::EMPTY,
        raw: [0; 1024],
        length: 0,
        pointer: 0,
        ordinal: 0,
        sink: 0,
        sites: [0; 3],
        handoff: [0; 3],
        handoff_sites: [0; 2],
        handoff_ordinal: 0,
        handoff_kind: 0,
        lineage: [[0; 10]; 16],
        count: 0,
        returned: [0; 6],
        caller: [0; 2],
    };
    fn layout(&self) -> [usize; 21] {
        [
            std::mem::size_of_val(self),
            std::mem::align_of::<Self>(),
            std::mem::size_of::<usize>(),
            std::mem::align_of::<usize>(),
            std::mem::size_of::<Operation>(),
            std::mem::align_of::<Operation>(),
            std::mem::offset_of!(Self, operation),
            std::mem::offset_of!(Self, raw),
            std::mem::offset_of!(Self, length),
            std::mem::offset_of!(Self, pointer),
            std::mem::offset_of!(Self, ordinal),
            std::mem::offset_of!(Self, sink),
            std::mem::offset_of!(Self, sites),
            std::mem::offset_of!(Self, handoff),
            std::mem::offset_of!(Self, handoff_sites),
            std::mem::offset_of!(Self, handoff_ordinal),
            std::mem::offset_of!(Self, handoff_kind),
            std::mem::offset_of!(Self, lineage),
            std::mem::offset_of!(Self, count),
            std::mem::offset_of!(Self, returned),
            std::mem::offset_of!(Self, caller),
        ]
    }
}
fn receive(raw: &[u8], ordinal: usize, sink: &mut Witness) {
    assert!(!raw.is_empty() && raw.len() <= sink.raw.len());
    sink.pointer = raw.as_ptr() as usize;
    sink.length = raw.len();
    sink.ordinal = ordinal;
    sink.sink = sink as *mut Witness as usize;
    sink.raw[..raw.len()].copy_from_slice(raw);
}
fn operands(raw: &[u8], ordinal: usize) -> ([f32; 3], Mat4) {
    assert!(matches!(raw.len(), 76 | 152));
    assert!(ordinal < raw.len() / 76);
    let start = ordinal * 76;
    let input: [f32; 19] = std::array::from_fn(|i| {
        f32::from_bits(u32::from_le_bytes(
            raw[start + i * 4..start + i * 4 + 4].try_into().unwrap(),
        ))
    });
    (
        [input[0], input[1], input[2]],
        Mat4(std::array::from_fn(|i| input[i + 3])),
    )
}
#[inline(never)]
fn direct_witness(raw: &[u8], ordinal: usize, sink: &mut Witness) {
    sink.sites[0] = code_site();
    receive(raw, ordinal, sink);
    let (p, m) = operands(raw, ordinal);
    sink.sites[1] = code_site();
    if OBSERVED {
        arm([1, ordinal as u32, 0, 0]);
    }
    let before = boundary();
    let output = transform_coord(p, &m);
    let after = boundary();
    sink.operation = if OBSERVED {
        complete(output, [before.1, after.1])
    } else {
        Operation {
            owner: [1, ordinal as u32, 0, 0],
            input: input_words(p, &m),
            output: output.map(f32::to_bits),
            samples: [before.0, after.0],
            sites: [before.1, 0, after.1, 0, 0],
            ..Operation::EMPTY
        }
    };
    sink.sites[2] = code_site();
}
#[inline(never)]
fn hardware_witness(raw: &[u8], ordinal: usize, sink: &mut Witness) {
    sink.sites[0] = code_site();
    receive(raw, ordinal, sink);
    let (p, m) = operands(raw, ordinal);
    sink.sites[1] = code_site();
    let before = code_site();
    let mut op = hardware(p, &m, [1, ordinal as u32, 0, 0]);
    let after = code_site();
    op.sites[3] = before;
    op.sites[4] = after;
    sink.operation = op;
    sink.sites[2] = code_site();
}
#[inline(never)]
fn merge_witness(raw: &[u8], ordinal: usize, sink: &mut Witness) {
    sink.sites[0] = code_site();
    receive(raw, ordinal, sink);
    sink.sites[1] = code_site();
    assert_eq!(ordinal, 0);
    if OBSERVED {
        arm([2, 0, 0, 0]);
    }
    let before = boundary();
    let mesh = crate::load_x(raw).expect("actual runtime importer");
    let after = boundary();
    let output = mesh.vertices[0].position;
    sink.caller = [before.1, after.1];
    sink.returned = [
        mesh.vertices.as_ptr() as usize,
        mesh.vertices.len(),
        mesh.vertices.capacity(),
        &mesh.vertices[0].position as *const [f32; 3] as usize,
        code_site(),
        std::mem::offset_of!(Vertex, position),
    ];
    if OBSERVED {
        LINEAGE.with(|slot| {
            let lineage = slot.borrow();
            sink.lineage = lineage.0;
            sink.count = lineage.1;
        });
    }
    sink.operation = if OBSERVED {
        complete(output, [before.1, after.1])
    } else {
        Operation {
            owner: [2, 0, 0, 0],
            output: output.map(f32::to_bits),
            destination: output.map(f32::to_bits),
            samples: [before.0, after.0],
            sites: [before.1, 0, after.1, 0, 0],
            ..Operation::EMPTY
        }
    };
    sink.sites[2] = code_site();
}
#[inline(never)]
fn handoff(raw: &[u8], ordinal: usize, sink: &mut Witness, kind: u32) {
    sink.handoff = [
        raw.as_ptr() as usize,
        raw.len(),
        sink as *mut Witness as usize,
    ];
    sink.handoff_ordinal = ordinal;
    sink.handoff_kind = kind;
    let before = code_site();
    match kind {
        0 => direct_witness(raw, ordinal, sink),
        1 => hardware_witness(raw, ordinal, sink),
        2 => merge_witness(raw, ordinal, sink),
        _ => panic!("unknown witness kind"),
    }
    sink.handoff_sites = [before, code_site()];
}
fn emit_witness(role: &str, ordinal: usize, sink: &Witness, base: usize) {
    println!("FP {{\"stage\":\"witness\",\"schema\":2,\"layout\":{{\"target\":\"x86_64-repr-c-v1\",\"facts\":{:?}}},\"role\":{role:?},\"owner\":{:?},\"ordinal\":{ordinal},\"handoff\":{:?},\"handoff_sites\":{:?},\"handoff_ordinal\":{},\"handoff_kind\":{},\"received\":[{},{},{}],\"received_ordinal\":{},\"bytes\":{:?},\"sites\":{:?},\"base\":{base}}}",
        sink.layout(),
        sink.operation.owner, sink.handoff, sink.handoff_sites, sink.handoff_ordinal, sink.handoff_kind,
        sink.pointer, sink.length, sink.sink, sink.ordinal, &sink.raw[..sink.length], sink.sites);
}
fn operation_diagnostic() {
    let base = image_base();
    assert_ne!(base, 0);
    #[cfg(windows)]
    if OBSERVED {
        imports::record("pre", base);
    }
    let raw = input("operations.bin");
    assert_eq!(raw.len(), 152);
    let words: Vec<u32> = raw
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    println!(
        "FP {{\"stage\":\"runtime-read\",\"words\":{words:?},\"pointer\":{}}}",
        raw.as_ptr() as usize
    );
    for ordinal in 0..2 {
        let mut sink = Witness::EMPTY;
        handoff(&raw, ordinal, &mut sink, 0);
        emit_witness("RawCorpusThroughTableReturn", ordinal, &sink, base);
        emit_operation(
            if OBSERVED {
                "RustTable"
            } else {
                "RustEndpoint"
            },
            sink.operation,
            base,
        );
        handoff(&raw, ordinal, &mut sink, 1);
        emit_witness("RawCorpusThroughHardwareReturn", ordinal, &sink, base);
        emit_operation("HardwareSeedWithFrozenRefinement", sink.operation, base);
    }
    let raw = input("floor-identity.x");
    println!(
        "FP {{\"stage\":\"merge-read\",\"bytes\":{raw:?},\"pointer\":{}}}",
        raw.as_ptr() as usize
    );
    let mut sink = Witness::EMPTY;
    handoff(&raw, 0, &mut sink, 2);
    if OBSERVED {
        println!(
            "FP {{\"stage\":\"merge-lineage\",\"caller\":{:?},\"rows\":{:?},\"returned\":{:?}}}",
            sink.caller,
            &sink.lineage[..sink.count],
            sink.returned
        );
    }
    emit_witness("RawFixtureThroughSelectedMeshReturn", 0, &sink, base);
    emit_operation(
        if OBSERVED {
            "RustTable"
        } else {
            "RustEndpoint"
        },
        sink.operation,
        base,
    );
    #[cfg(windows)]
    if OBSERVED {
        imports::record("post", base);
    }
}
