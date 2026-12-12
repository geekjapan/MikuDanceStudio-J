unsafe extern "C" {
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
pub type uint8_t = u8;
pub type HRESULT = ::core::ffi::c_int;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_result(pub ::core::ffi::c_int);
impl vkd3d_result {
    pub const VKD3D_OK: Self = Self(0);
    pub const VKD3D_FALSE: Self = Self(1);
    pub const VKD3D_ERROR: Self = Self(-1);
    pub const VKD3D_ERROR_OUT_OF_MEMORY: Self = Self(-2);
    pub const VKD3D_ERROR_INVALID_ARGUMENT: Self = Self(-3);
    pub const VKD3D_ERROR_INVALID_SHADER: Self = Self(-4);
    pub const VKD3D_ERROR_NOT_IMPLEMENTED: Self = Self(-5);
    pub const VKD3D_ERROR_KEY_ALREADY_EXISTS: Self = Self(-6);
    pub const VKD3D_ERROR_NOT_FOUND: Self = Self(-7);
    pub const VKD3D_ERROR_MORE_DATA: Self = Self(-8);
    pub const VKD3D_RESULT_FORCE_32BIT: Self = Self(2147483647);
}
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
pub const S_OK: HRESULT = 0 as ::core::ffi::c_int;
pub const E_NOTIMPL: HRESULT = 0x80004001 as ::core::ffi::c_uint as HRESULT;
pub const E_FAIL: HRESULT = 0x80004005 as ::core::ffi::c_uint as HRESULT;
pub const E_OUTOFMEMORY: HRESULT = 0x8007000e as ::core::ffi::c_uint as HRESULT;
pub const E_INVALIDARG: HRESULT = 0x80070057 as ::core::ffi::c_uint as HRESULT;
pub const DXGI_ERROR_NOT_FOUND: HRESULT = 0x887a0002 as ::core::ffi::c_uint as HRESULT;
pub const DXGI_ERROR_MORE_DATA: HRESULT = 0x887a0003 as ::core::ffi::c_uint as HRESULT;
pub const DXGI_ERROR_ALREADY_EXISTS: HRESULT = 0x887a0036 as ::core::ffi::c_uint
    as HRESULT;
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hresult_from_vkd3d_result(
    mut vkd3d_result_0: ::core::ffi::c_int,
) -> HRESULT {
    match vkd3d_result_0 {
        0 => return S_OK,
        -4 => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hresult_from_vkd3d_result\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid shader.\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        -1 => {}
        -2 => return E_OUTOFMEMORY,
        -3 => return E_INVALIDARG,
        -5 => return E_NOTIMPL,
        -6 => return DXGI_ERROR_ALREADY_EXISTS,
        -7 => return DXGI_ERROR_NOT_FOUND,
        -8 => return DXGI_ERROR_MORE_DATA,
        _ => {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"hresult_from_vkd3d_result\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled vkd3d result %d.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (vkd3d_result_0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return E_FAIL;
        }
    }
    return E_FAIL;
}
