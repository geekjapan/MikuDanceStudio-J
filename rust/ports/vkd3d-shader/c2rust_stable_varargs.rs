#[cfg(not(all(
    any(target_arch = "aarch64", target_arch = "x86_64"),
    target_os = "linux",
    target_env = "gnu",
    target_endian = "little",
    target_pointer_width = "64"
)))]
compile_error!("vkd3d requires little-endian 64-bit Linux GNU on x86_64 or aarch64");
#[repr(C)]
pub(crate) union Slot {
    pub(crate) integer: u64,
    pub(crate) double: f64,
    pub(crate) pointer: *const core::ffi::c_void,
}

// SysV AMD64 uses an array-decayed cursor pointer.
#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Cursor {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *const Slot,
    reg_save_area: *mut core::ffi::c_void,
}

#[cfg(target_arch = "x86_64")]
pub(crate) type Arg = *mut Cursor;

#[cfg(target_arch = "x86_64")]
impl Cursor {
    pub(crate) fn start(slots: *const Slot) -> Self {
        Self {
            gp_offset: 48,
            fp_offset: 176,
            overflow_arg_area: slots,
            reg_save_area: core::ptr::null_mut(),
        }
    }
}

// AAPCS64 passes the cursor record by value.
#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Cursor {
    stack: *const Slot,
    gr_top: *mut core::ffi::c_void,
    vr_top: *mut core::ffi::c_void,
    gr_offs: i32,
    vr_offs: i32,
}

#[cfg(target_arch = "aarch64")]
pub(crate) type Arg = Cursor;

#[cfg(target_arch = "aarch64")]
impl Cursor {
    pub(crate) fn start(slots: *const Slot) -> Self {
        Self {
            stack: slots,
            gr_top: core::ptr::null_mut(),
            vr_top: core::ptr::null_mut(),
            gr_offs: 0,
            vr_offs: 0,
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<Slot>() == 8);
    assert!(core::mem::align_of::<Slot>() == 8);
    #[cfg(target_arch = "x86_64")]
    assert!(core::mem::size_of::<Cursor>() == 24);
    #[cfg(target_arch = "aarch64")]
    {
        assert!(core::mem::size_of::<Cursor>() == 32);
        assert!(core::mem::offset_of!(Cursor, stack) == 0);
        assert!(core::mem::offset_of!(Cursor, gr_top) == 8);
        assert!(core::mem::offset_of!(Cursor, vr_top) == 16);
        assert!(core::mem::offset_of!(Cursor, gr_offs) == 24);
        assert!(core::mem::offset_of!(Cursor, vr_offs) == 28);
    }
    assert!(core::mem::align_of::<Cursor>() == 8);
};

impl Cursor {
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn as_arg(&mut self) -> Arg {
        self
    }
    #[cfg(target_arch = "aarch64")]
    pub(crate) fn as_arg(&mut self) -> Arg {
        *self
    }
}
#[cfg(target_arch = "x86_64")]
pub(crate) unsafe fn copy_arg(arg: Arg) -> Cursor {
    unsafe { *arg }
}
#[cfg(target_arch = "aarch64")]
pub(crate) unsafe fn copy_arg(arg: Arg) -> Cursor {
    arg
}
