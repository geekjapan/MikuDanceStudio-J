unsafe extern "C" {
    unsafe fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
}
pub type size_t = usize;
pub type uint8_t = u8;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_debug_class(pub ::core::ffi::c_uint);
impl vkd3d_debug_class {
    pub const VKD3D_DEBUG_CLASS_MESSAGE: Self = Self(0);
    pub const VKD3D_DEBUG_CLASS_ERR: Self = Self(1);
    pub const VKD3D_DEBUG_CLASS_FIXME: Self = Self(2);
    pub const VKD3D_DEBUG_CLASS_WARN: Self = Self(3);
    pub const VKD3D_DEBUG_CLASS_TRACE: Self = Self(4);
    pub const VKD3D_DEBUG_CLASS_INIT: Self = Self(7);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_debug_channel {
    pub flags: uint8_t,
    pub name: [::core::ffi::c_char; 15],
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"VKD3D_DEBUG\0")
};
static mut vkd3d_debug_channel__vkd3d: vkd3d_debug_channel = unsafe {
    vkd3d_debug_channel {
        flags: 0xff as uint8_t,
        name: ::core::mem::transmute::<
            [u8; 15],
            [::core::ffi::c_char; 15],
        >(*b"vkd3d\0\0\0\0\0\0\0\0\0\0"),
    }
};
static mut vkd3d_debug_channel_default: *mut vkd3d_debug_channel = &raw const vkd3d_debug_channel__vkd3d
    as *mut vkd3d_debug_channel;
#[inline]
unsafe extern "C" fn vkd3d_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    ptr = realloc(ptr, size);
    if ptr.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_realloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory, size %zu.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (size) as u64,
                },
            ]
                .as_ptr(),
        );
    }
    return ptr;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_array_reserve(
    mut elements: *mut *mut ::core::ffi::c_void,
    mut capacity: *mut size_t,
    mut element_count: size_t,
    mut element_size: size_t,
) -> bool {
    let mut new_capacity: size_t = 0;
    let mut max_capacity: size_t = 0;
    let mut new_elements: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if element_count <= *capacity {
        return r#true != 0;
    }
    max_capacity = (!(0 as ::core::ffi::c_int as size_t)).wrapping_div(element_size);
    if max_capacity < element_count {
        return r#false != 0;
    }
    new_capacity = if *capacity >= 4 as size_t { *capacity } else { 4 as size_t };
    while new_capacity < element_count
        && new_capacity <= max_capacity.wrapping_div(2 as size_t)
    {
        new_capacity = new_capacity.wrapping_mul(2 as size_t);
    }
    if new_capacity < element_count {
        new_capacity = element_count;
    }
    new_elements = vkd3d_realloc(*elements, new_capacity.wrapping_mul(element_size));
    if new_elements.is_null() {
        return r#false != 0;
    }
    *elements = new_elements;
    *capacity = new_capacity;
    return r#true != 0;
}
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
