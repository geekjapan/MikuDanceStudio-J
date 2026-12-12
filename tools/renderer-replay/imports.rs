#[repr(C)]
struct MemoryRegion {
    base: usize,
    allocation_base: usize,
    allocation_protect: u32,
    partition: u16,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn VirtualQuery(
        address: *const std::ffi::c_void,
        info: *mut MemoryRegion,
        size: usize,
    ) -> usize;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut usize) -> i32;
    fn GetModuleFileNameW(module: usize, path: *mut u16, size: u32) -> u32;
    fn GetCurrentProcessId() -> u32;
}
fn loaded_bytes(base: usize, rva: usize, length: usize, limit: usize) -> Vec<u8> {
    assert!(length > 0 && rva.checked_add(length).is_some_and(|end| end <= limit));
    let first = base.checked_add(rva).unwrap();
    let last = first.checked_add(length).unwrap();
    let mut at = first;
    while at < last {
        let mut info = std::mem::MaybeUninit::<MemoryRegion>::uninit();
        let size = unsafe {
            VirtualQuery(
                at as *const _,
                info.as_mut_ptr(),
                std::mem::size_of::<MemoryRegion>(),
            )
        };
        assert_eq!(size, std::mem::size_of::<MemoryRegion>());
        let info = unsafe { info.assume_init() };
        assert!(info.allocation_base == base && info.state == 0x1000 && info.protect & 0x101 == 0);
        assert!([2, 4, 8, 0x20, 0x40, 0x80].contains(&(info.protect & 0xff)));
        let end = info.base.checked_add(info.size).unwrap();
        assert!(info.base <= at && at < end);
        at = end.min(last);
    }
    unsafe { std::slice::from_raw_parts(first as *const u8, length) }.to_vec()
}
fn u16_at(raw: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(raw[at..at + 2].try_into().unwrap())
}
fn u32_at(raw: &[u8], at: usize) -> usize {
    u32::from_le_bytes(raw[at..at + 4].try_into().unwrap()) as usize
}
fn u64_at(raw: &[u8], at: usize) -> usize {
    usize::from_le_bytes(raw[at..at + 8].try_into().unwrap())
}
fn loaded_header(base: usize) -> (Vec<u8>, usize, usize) {
    let prefix = loaded_bytes(base, 0, 4096, 4096);
    assert_eq!(&prefix[..2], b"MZ");
    let pe = u32_at(&prefix, 60);
    assert!(pe + 264 <= prefix.len());
    assert_eq!(&prefix[pe..pe + 6], b"PE\0\0d\x86");
    assert_eq!(u16_at(&prefix, pe + 24), 0x20b);
    let image_size = u32_at(&prefix, pe + 24 + 56);
    let header_size = u32_at(&prefix, pe + 24 + 60);
    assert!(image_size <= 512 * 1024 * 1024 && header_size <= 128 * 1024);
    (
        loaded_bytes(base, 0, header_size, image_size),
        pe,
        image_size,
    )
}
pub(super) fn record(phase: &str, base: usize) {
    assert_eq!(std::mem::size_of::<super::Operation>(), 176);
    let (header, pe, image_size) = loaded_header(base);
    let optional = pe + 24;
    let import_rva = u32_at(&header, optional + 120);
    let import_size = u32_at(&header, optional + 124);
    assert!(import_size > 0 && import_size <= 128 * 1024);
    let descriptors = loaded_bytes(base, import_rva, import_size, image_size);
    let mut slots = Vec::new();
    for descriptor in descriptors.chunks_exact(20) {
        if descriptor.iter().all(|b| *b == 0) {
            break;
        }
        let names = u32_at(descriptor, 0);
        let iat = u32_at(descriptor, 16);
        assert!(names != 0 && iat != 0);
        let mut terminated = false;
        for n in 0..8192 {
            let entry = loaded_bytes(base, names + n * 8, 8, image_size);
            let name_rva = u64_at(&entry, 0);
            if name_rva == 0 {
                terminated = true;
                break;
            }
            if name_rva >> 63 != 0 {
                continue;
            }
            let name = loaded_bytes(base, name_rva + 2, 7, image_size);
            if name != b"memcpy\0" && name != b"memset\0" {
                continue;
            }
            let slot_rva = iat + n * 8;
            let slot_bytes = loaded_bytes(base, slot_rva, 8, image_size);
            let target = u64_at(&slot_bytes, 0);
            let mut owner = 0usize;
            assert_ne!(
                unsafe { GetModuleHandleExW(6, target as *const u16, &mut owner) },
                0
            );
            let (owner_header, owner_pe, owner_size) = loaded_header(owner);
            assert!(owner <= target && target - owner < owner_size);
            let mut path = [0u16; 32768];
            let length =
                unsafe { GetModuleFileNameW(owner, path.as_mut_ptr(), path.len() as u32) } as usize;
            assert!(length > 0 && length < path.len());
            use std::os::windows::ffi::OsStringExt;
            let owner_path = std::ffi::OsString::from_wide(&path[..length]);
            let section_at = owner_pe + 24 + u16_at(&owner_header, owner_pe + 20) as usize;
            let count = u16_at(&owner_header, owner_pe + 6) as usize;
            assert!((1..=96).contains(&count));
            let executable = (0..count).any(|i| {
                let at = section_at + i * 40;
                let rva = u32_at(&owner_header, at + 12);
                let size = u32_at(&owner_header, at + 8);
                let flags = u32_at(&owner_header, at + 36);
                flags & 0x20000000 != 0 && (rva..rva + size).contains(&(target - owner))
            });
            assert!(executable);
            let path = owner_path.to_str().unwrap();
            let function = std::str::from_utf8(&name[..6]).unwrap();
            slots.push(format!(r#"{{"function":{function:?},"slot":{slot_rva},"target":{target},"owner":{owner},"size":{owner_size},"path":{path:?}}}"#));
        }
        assert!(terminated);
    }
    assert!(slots.len() <= 8);
    println!("FP {{\"stage\":\"runtime-imports\",\"phase\":{phase:?},\"process_id\":{},\"image_base\":{base},\"image_size\":{image_size},\"slots\":[{}]}}", unsafe { GetCurrentProcessId() }, slots.join(","));
}
