unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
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
pub type wchar_t = ::libc::wchar_t;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type WCHAR = wchar_t;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
unsafe extern "C" fn vkd3d_malloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    ptr = malloc(size);
    if ptr.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_malloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    return ptr;
}
unsafe extern "C" fn vkd3d_utf8_len(mut c: uint32_t) -> size_t {
    if c < 0x80 as uint32_t {
        return 1 as size_t;
    }
    if c < 0x800 as uint32_t {
        return 2 as size_t;
    }
    if c < 0x10000 as uint32_t {
        return 3 as size_t;
    }
    return 4 as size_t;
}
unsafe extern "C" fn vkd3d_utf8_append(
    mut dst: *mut *mut ::core::ffi::c_char,
    mut c: uint32_t,
) {
    let mut d: *mut ::core::ffi::c_char = *dst;
    if c < 0x80 as uint32_t {
        *d.offset(0isize) = c as ::core::ffi::c_char;
        *dst = (*dst).offset(1 as ::core::ffi::c_int as isize);
        return;
    }
    if c < 0x800 as uint32_t {
        *d.offset(1isize) = (0x80 as uint32_t | c & 0x3f as uint32_t)
            as ::core::ffi::c_char;
        c >>= 6 as ::core::ffi::c_int;
        *d.offset(0isize) = (0xc0 as uint32_t | c) as ::core::ffi::c_char;
        *dst = (*dst).offset(2 as ::core::ffi::c_int as isize);
        return;
    }
    if c < 0x10000 as uint32_t {
        *d.offset(2isize) = (0x80 as uint32_t | c & 0x3f as uint32_t)
            as ::core::ffi::c_char;
        c >>= 6 as ::core::ffi::c_int;
        *d.offset(1isize) = (0x80 as uint32_t | c & 0x3f as uint32_t)
            as ::core::ffi::c_char;
        c >>= 6 as ::core::ffi::c_int;
        *d.offset(0isize) = (0xe0 as uint32_t | c) as ::core::ffi::c_char;
        *dst = (*dst).offset(3 as ::core::ffi::c_int as isize);
        return;
    }
    *d.offset(3isize) = (0x80 as uint32_t | c & 0x3f as uint32_t) as ::core::ffi::c_char;
    c >>= 6 as ::core::ffi::c_int;
    *d.offset(2isize) = (0x80 as uint32_t | c & 0x3f as uint32_t) as ::core::ffi::c_char;
    c >>= 6 as ::core::ffi::c_int;
    *d.offset(1isize) = (0x80 as uint32_t | c & 0x3f as uint32_t) as ::core::ffi::c_char;
    c >>= 6 as ::core::ffi::c_int;
    *d.offset(0isize) = (0xf0 as uint32_t | c) as ::core::ffi::c_char;
    *dst = (*dst).offset(4 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn vkd3d_utf16_read(mut src: *mut *const uint16_t) -> uint32_t {
    let mut s: *const uint16_t = *src;
    if (*s.offset(0isize) as ::core::ffi::c_int) < 0xd800 as ::core::ffi::c_int
        || *s.offset(0isize) as ::core::ffi::c_int > 0xdfff as ::core::ffi::c_int
    {
        *src = (*src).offset(1 as ::core::ffi::c_int as isize);
        return *s.offset(0isize) as uint32_t;
    }
    if *s.offset(0isize) as ::core::ffi::c_int > 0xdbff as ::core::ffi::c_int
        || (*s.offset(1isize) as ::core::ffi::c_int) < 0xdc00 as ::core::ffi::c_int
        || *s.offset(1isize) as ::core::ffi::c_int > 0xdfff as ::core::ffi::c_int
    {
        *src = (*src).offset(1 as ::core::ffi::c_int as isize);
        return 0 as uint32_t;
    }
    *src = (*src).offset(2 as ::core::ffi::c_int as isize);
    return (0x10000 as ::core::ffi::c_int
        + ((*s.offset(0isize) as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int)
            << 10 as ::core::ffi::c_int)
        + (*s.offset(1isize) as ::core::ffi::c_int & 0x3ff as ::core::ffi::c_int))
        as uint32_t;
}
unsafe extern "C" fn vkd3d_strdup_w16_utf8(
    mut wstr: *const uint16_t,
) -> *mut ::core::ffi::c_char {
    let mut src: *const uint16_t = wstr;
    let mut dst_size: size_t = 0 as size_t;
    let mut dst: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut utf8: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut c: uint32_t = 0;
    while *src != 0 {
        c = vkd3d_utf16_read(&raw mut src);
        if c == 0 {
            continue;
        }
        dst_size = dst_size.wrapping_add(vkd3d_utf8_len(c));
    }
    dst_size = dst_size.wrapping_add(1);
    dst = vkd3d_malloc(dst_size) as *mut ::core::ffi::c_char;
    if dst.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    utf8 = dst;
    src = wstr;
    while *src != 0 {
        c = vkd3d_utf16_read(&raw mut src);
        if c == 0 {
            continue;
        }
        vkd3d_utf8_append(&raw mut utf8, c);
    }
    *utf8 = 0 as ::core::ffi::c_char;
    return dst;
}
unsafe extern "C" fn vkd3d_strdup_w32_utf8(
    mut wstr: *const uint32_t,
) -> *mut ::core::ffi::c_char {
    let mut src: *const uint32_t = wstr;
    let mut dst_size: size_t = 0 as size_t;
    let mut dst: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut utf8: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    while *src != 0 {
        let c2rust_fresh0 = src;
        src = src.offset(1);
        dst_size = dst_size.wrapping_add(vkd3d_utf8_len(*c2rust_fresh0));
    }
    dst_size = dst_size.wrapping_add(1);
    dst = vkd3d_malloc(dst_size) as *mut ::core::ffi::c_char;
    if dst.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    utf8 = dst;
    src = wstr;
    while *src != 0 {
        let c2rust_fresh1 = src;
        src = src.offset(1);
        vkd3d_utf8_append(&raw mut utf8, *c2rust_fresh1);
    }
    *utf8 = 0 as ::core::ffi::c_char;
    return dst;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_strdup_w_utf8(
    mut wstr: *const WCHAR,
    mut wchar_size: size_t,
) -> *mut ::core::ffi::c_char {
    if wchar_size == 2 as size_t {
        return vkd3d_strdup_w16_utf8(wstr as *const uint16_t);
    }
    return vkd3d_strdup_w32_utf8(wstr as *const uint32_t);
}
