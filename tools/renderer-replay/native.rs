//! Windows の D3DX9 を直接呼び、位置・面・属性・行列変換を記録する。

use fx_oracles::{Host, Mode};
use std::ffi::{c_void, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::Path;
use std::ptr::{null, null_mut};
use windows::core::{IUnknown, IUnknown_Vtbl, Interface, HRESULT};
use windows::Win32::Graphics::Direct3D9::*;

type Object = *mut c_void;
type GetBuffer<T> = unsafe extern "system" fn(Object, *mut Option<T>) -> HRESULT;
type Lock = unsafe extern "system" fn(Object, u32, *mut Object) -> HRESULT;
type Unlock = unsafe extern "system" fn(Object) -> HRESULT;

#[repr(C)]
struct MeshVTable {
    base: IUnknown_Vtbl,
    draw_subset: usize,
    faces: unsafe extern "system" fn(Object) -> u32,
    vertices: unsafe extern "system" fn(Object) -> u32,
    fvf: unsafe extern "system" fn(Object) -> u32,
    declaration: unsafe extern "system" fn(Object, *mut D3DVERTEXELEMENT9) -> HRESULT,
    stride: unsafe extern "system" fn(Object) -> u32,
    options: unsafe extern "system" fn(Object) -> u32,
    get_device: usize,
    clone_fvf:
        unsafe extern "system" fn(Object, u32, u32, Object, *mut Option<IUnknown>) -> HRESULT,
    clone_mesh: usize,
    vertex_buffer: GetBuffer<IDirect3DVertexBuffer9>,
    index_buffer: GetBuffer<IDirect3DIndexBuffer9>,
    lock_vertices: Lock,
    unlock_vertices: Unlock,
    lock_indices: Lock,
    unlock_indices: Unlock,
    attribute_table: unsafe extern "system" fn(Object, *mut [u32; 5], *mut u32) -> HRESULT,
    adjacency_and_semantics: [usize; 4],
    lock_attributes: Lock,
    unlock_attributes: Unlock,
}

#[link(name = "d3dx9_43", kind = "raw-dylib")]
unsafe extern "system" {
    fn D3DXLoadMeshFromXW(
        path: *const u16,
        options: u32,
        device: Object,
        adjacency: Object,
        materials: *mut Option<IUnknown>,
        effects: Object,
        count: *mut u32,
        mesh: *mut Option<IUnknown>,
    ) -> HRESULT;
    fn D3DXComputeNormals(mesh: Object, adjacency: *const u32) -> HRESULT;
    fn D3DXVec3TransformCoord(out: *mut [f32; 3], p: &[f32; 3], m: &[f32; 16]) -> *mut [f32; 3];
    fn D3DXVec3Transform(out: *mut [f32; 4], p: &[f32; 3], m: &[f32; 16]) -> *mut [f32; 4];
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, path: *mut u16, size: u32) -> u32;
    fn GetProcAddress(module: usize, name: *const i8) -> usize;
}

fn identify() {
    let mut path = vec![0u16; 32768];
    let dll = unsafe { GetModuleHandleW(windows::core::w!("d3dx9_43.dll").as_ptr()) };
    assert_ne!(dll, 0);
    let len = unsafe { GetModuleFileNameW(dll, path.as_mut_ptr(), path.len() as u32) } as usize;
    assert!((1..path.len()).contains(&len));
    let path = OsString::from_wide(&path[..len]);
    let rvas = [
        c"D3DXLoadMeshFromXW",
        c"D3DXVec3TransformCoord",
        c"D3DXVec3Transform",
    ]
    .map(|name| {
        let proc = unsafe { GetProcAddress(dll, name.as_ptr()) };
        let mut owner = 0;
        assert_ne!(
            unsafe { GetModuleHandleExW(6, proc as *const u16, &mut owner) },
            0
        );
        assert_eq!(owner, dll);
        proc.checked_sub(dll).unwrap()
    });
    let base = unsafe { GetModuleHandleW(null()) };
    let site = transforms as *const () as usize;
    println!(r#"DX {{"stage":"dll","path":{path:?},"rvas":{rvas:?},"base":{base},"site":{site}}}"#);
}

struct Mesh(IUnknown);

impl Mesh {
    fn table(&self) -> &MeshVTable {
        // D3DXLoadMeshFromXW と CloneMeshFVF が返す ID3DXMesh のみを保持する。
        unsafe { &**self.0.as_raw().cast::<*const MeshVTable>() }
    }

    fn load(device: &IDirect3DDevice9, path: &Path) -> (Self, u32) {
        let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        let (mut materials, mut count, mut mesh) = (None, 0, None);
        unsafe {
            D3DXLoadMeshFromXW(
                path.as_ptr(),
                544,
                device.as_raw(),
                null_mut(),
                &mut materials,
                null_mut(),
                &mut count,
                &mut mesh,
            )
            .ok()
            .unwrap();
        }
        assert!(materials.is_some() && count > 0);
        (Self(mesh.unwrap()), count)
    }

    fn converted(self, device: &IDirect3DDevice9) -> Self {
        let table = self.table();
        let ptr = self.0.as_raw();
        unsafe {
            if (table.fvf)(ptr) == 274 {
                return self;
            }
            let mut clone = None;
            (table.clone_fvf)(ptr, (table.options)(ptr), 274, device.as_raw(), &mut clone)
                .ok()
                .unwrap();
            let clone = clone.unwrap();
            D3DXComputeNormals(clone.as_raw(), null()).ok().unwrap();
            Self(clone)
        }
    }

    unsafe fn read<T: Copy>(
        &self,
        lock: Lock,
        unlock: Unlock,
        count: u32,
        stride: u32,
        offset: u16,
    ) -> Vec<T> {
        let mut data = null_mut();
        let mesh = self.0.as_raw();
        unsafe {
            lock(mesh, D3DLOCK_READONLY as u32, &mut data).ok().unwrap();
            assert!(!data.is_null());
            // CloneMeshFVF 直後の UV は未初期化の場合がある。宣言で確認した要素だけを読む。
            let first = data.cast::<u8>().add(usize::from(offset));
            let result = (0..count)
                .map(|i| {
                    first
                        .add((i * stride) as usize)
                        .cast::<T>()
                        .read_unaligned()
                })
                .collect();
            unlock(mesh).ok().unwrap();
            result
        }
    }

    fn snapshot(&self, name: &str, stage: &str, materials: u32) {
        let t = self.table();
        let ptr = self.0.as_raw();
        let (n, f, stride, options) = unsafe {
            (
                (t.vertices)(ptr),
                (t.faces)(ptr),
                (t.stride)(ptr),
                (t.options)(ptr),
            )
        };
        assert!((1..=65535).contains(&n) && (1..=65535).contains(&f));
        assert!((12..=256).contains(&stride));
        assert_eq!(options & 1, 0);
        let mut decl = [D3DVERTEXELEMENT9::default(); 65];
        let mut vb_desc = D3DVERTEXBUFFER_DESC::default();
        let mut ib_desc = D3DINDEXBUFFER_DESC::default();
        let mut count = 0;
        unsafe {
            (t.declaration)(ptr, decl.as_mut_ptr()).ok().unwrap();
            let (mut vb, mut ib) = (None, None);
            (t.vertex_buffer)(ptr, &mut vb).ok().unwrap();
            (t.index_buffer)(ptr, &mut ib).ok().unwrap();
            vb.unwrap().GetDesc(&mut vb_desc).unwrap();
            ib.unwrap().GetDesc(&mut ib_desc).unwrap();
            (t.attribute_table)(ptr, null_mut(), &mut count)
                .ok()
                .unwrap();
        }
        assert_eq!(vb_desc.Size, n * stride);
        assert_eq!(ib_desc.Size, f * 6);
        assert_eq!(ib_desc.Format, D3DFMT_INDEX16);
        assert!(count <= f);
        let mut table = vec![[0; 5]; count as usize];
        if count > 0 {
            unsafe {
                (t.attribute_table)(ptr, table.as_mut_ptr(), &mut count)
                    .ok()
                    .unwrap();
            }
            assert_eq!(count as usize, table.len());
        }
        let end = decl
            .iter()
            .position(|v| v.Stream == 255)
            .expect("D3DDECL_END");
        let p = decl[..end]
            .iter()
            .find(|v| v.Stream == 0 && v.Usage == 0 && v.UsageIndex == 0 && v.Type == 2)
            .unwrap();
        assert!(u32::from(p.Offset) + 12 <= stride);
        // 各型は上で確認したバッファ記述・要素型と対応する。属性は各面 1 DWORD。
        let (positions, indices, attributes) = unsafe {
            (
                self.read::<[u32; 3]>(t.lock_vertices, t.unlock_vertices, n, stride, p.Offset),
                self.read::<u16>(t.lock_indices, t.unlock_indices, f * 3, 2, 0),
                self.read::<u32>(t.lock_attributes, t.unlock_attributes, f, 4, 0),
            )
        };
        println!(
            r#"DX {{"stage":{stage:?},"id":{name:?},"positions":{positions:?},"indices":{indices:?},"attributes":{attributes:?},"table":{table:?},"material_count":{materials}}}"#
        );
    }
}

fn mxcsr() -> u32 {
    let mut value = 0;
    unsafe {
        std::arch::asm!("stmxcsr [{out}]",out=in(reg) &mut value,options(nostack,preserves_flags));
    }
    value
}

#[inline(never)]
fn transforms(data: &[u8], stage: &str, count: usize) {
    assert_eq!(data.len(), count * 76);
    for (i, words) in data.chunks_exact(76).enumerate() {
        let word = |j: usize| f32::from_le_bytes(words[4 * j..4 * j + 4].try_into().unwrap());
        let p = std::array::from_fn(word);
        let m = std::array::from_fn(|j| word(j + 3));
        let mut coord = [0.; 3];
        let mut vector = [0.; 4];
        let before = mxcsr();
        unsafe {
            let qp = D3DXVec3TransformCoord(&mut coord, &p, &m);
            assert_eq!(qp, std::ptr::addr_of_mut!(coord));
            let vp = D3DXVec3Transform(&mut vector, &p, &m);
            assert_eq!(vp, std::ptr::addr_of_mut!(vector));
        }
        let after = mxcsr();
        let coord = coord.map(f32::to_bits);
        let vector = vector.map(f32::to_bits);
        println!(
            r#"DX {{"stage":{stage:?},"i":{i},"coord":{coord:?},"vector":{vector:?},"samples":[{before},{after}]}}"#
        );
    }
}

fn main() {
    let root = std::env::args_os().nth(1).expect("入力フォルダー");
    let root = Path::new(&root);
    identify();
    let host = Host::create(Mode::Reflect).expect("D3D9 device");
    println!(r#"DX {{"stage":"device","kind":{:?}}}"#, host.kind);
    for id in [
        "floor-top",
        "floor-identity",
        "floor-affine",
        "cube",
        "frames",
    ] {
        let (mesh, count) = Mesh::load(&host.device, &root.join(format!("{id}.x")));
        if option_env!("MDS_REPLAY_OBSERVED").is_some() {
            mesh.snapshot(id, "observed-raw", count);
        }
        mesh.snapshot(id, "raw", count);
        let record = mesh.converted(&host.device);
        if option_env!("MDS_REPLAY_OBSERVED").is_some() {
            record.snapshot(id, "observed-record", count);
        }
        record.snapshot(id, "record", count);
    }
    transforms(
        &std::fs::read(root.join("transforms.bin")).unwrap(),
        "direct",
        15,
    );
    transforms(
        &std::fs::read(root.join("operations.bin")).unwrap(),
        "operation",
        2,
    );
    println!(r#"DX {{"stage":"end"}}"#);
}
