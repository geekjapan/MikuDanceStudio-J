unsafe extern "C" {
    unsafe fn strtoul(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulong;
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    unsafe fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    unsafe fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    unsafe fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    unsafe fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut stderr: *mut FILE;
    unsafe fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    unsafe fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: crate::c2rust_stable_varargs::Arg,
    ) -> ::core::ffi::c_int;
    unsafe fn vsnprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        __arg: crate::c2rust_stable_varargs::Arg,
    ) -> ::core::ffi::c_int;
    unsafe fn pthread_self() -> pthread_t;
    unsafe fn pthread_setname_np(
        __target_thread: pthread_t,
        __name: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn __errno_location() -> *mut ::core::ffi::c_int;
    unsafe fn gettid() -> __pid_t;
}
pub type __builtin_va_list = __va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list {
    pub __stack: *mut ::core::ffi::c_void,
    pub __gr_top: *mut ::core::ffi::c_void,
    pub __vr_top: *mut ::core::ffi::c_void,
    pub __gr_offs: ::core::ffi::c_int,
    pub __vr_offs: ::core::ffi::c_int,
}
pub type size_t = usize;
pub type wchar_t = ::libc::wchar_t;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
#[repr(C)]
pub struct _IO_wide_data {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type __off64_t = ::core::ffi::c_long;
pub type _IO_lock_t = ();
pub type __off_t = ::core::ffi::c_long;
#[repr(C)]
pub struct _IO_marker {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type FILE = _IO_FILE;
pub type __pid_t = ::core::ffi::c_int;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type WCHAR = wchar_t;
pub type pthread_t = ::core::ffi::c_ulong;
pub type PFN_vkd3d_log = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        crate::c2rust_stable_varargs::Arg,
    ) -> (),
>;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed {
    pub const _ISupper: Self = Self(256);
    pub const _ISlower: Self = Self(512);
    pub const _ISalpha: Self = Self(1024);
    pub const _ISdigit: Self = Self(2048);
    pub const _ISxdigit: Self = Self(4096);
    pub const _ISspace: Self = Self(8192);
    pub const _ISprint: Self = Self(16384);
    pub const _ISgraph: Self = Self(32768);
    pub const _ISblank: Self = Self(1);
    pub const _IScntrl: Self = Self(2);
    pub const _ISpunct: Self = Self(4);
    pub const _ISalnum: Self = Self(8);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_debug_option {
    pub name: *const ::core::ffi::c_char,
    pub flag: uint64_t,
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"VKD3D_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
unsafe extern "C" fn vkd3d_atomic_add_fetch_u32(
    mut x: *mut uint32_t,
    mut val: uint32_t,
) -> uint32_t {
    let c2rust_lhs = x;
    let c2rust_rhs = val;
    return ::core::sync::atomic::AtomicU32::from_ptr(c2rust_lhs)
        .fetch_add(c2rust_rhs, ::core::sync::atomic::Ordering::SeqCst)
        .wrapping_add(c2rust_rhs);
}
#[inline]
unsafe extern "C" fn vkd3d_atomic_increment_u32(mut x: *mut uint32_t) -> uint32_t {
    return vkd3d_atomic_add_fetch_u32(x, 1 as uint32_t);
}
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
#[inline]
unsafe extern "C" fn vkd3d_free(mut ptr: *mut ::core::ffi::c_void) {
    free(ptr);
}
#[inline]
unsafe extern "C" fn vkd3d_strdup(
    mut string: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: size_t = strlen(string).wrapping_add(1 as size_t);
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ptr = vkd3d_malloc(len) as *mut ::core::ffi::c_char;
    if !ptr.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            string as *const ::core::ffi::c_void,
            len,
        );
    }
    return ptr;
}
pub const VKD3D_DEBUG_BUFFER_SIZE: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
static mut VKD3D_DEBUG_DEFAULT_FLAGS: uint8_t = ((1 as ::core::ffi::c_uint)
    << vkd3d_debug_class::VKD3D_DEBUG_CLASS_MESSAGE.0 as ::core::ffi::c_int
    | (1 as ::core::ffi::c_uint)
        << vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR.0 as ::core::ffi::c_int
    | (1 as ::core::ffi::c_uint)
        << vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME.0 as ::core::ffi::c_int)
    as uint8_t;
static mut debug_class_names: [*const ::core::ffi::c_char; 5] = [
    b"message\0".as_ptr() as *const ::core::ffi::c_char,
    b"err\0".as_ptr() as *const ::core::ffi::c_char,
    b"fixme\0".as_ptr() as *const ::core::ffi::c_char,
    b"warn\0".as_ptr() as *const ::core::ffi::c_char,
    b"trace\0".as_ptr() as *const ::core::ffi::c_char,
];
unsafe extern "C" fn vkd3d_debug_channel_parse_flags(
    mut channel: *mut vkd3d_debug_channel,
    mut str: *const ::core::ffi::c_char,
) -> uint8_t {
    let mut flags: uint8_t = 0;
    let mut default_flags: uint8_t = VKD3D_DEBUG_DEFAULT_FLAGS;
    let mut channel_specifics: bool = r#false != 0;
    let mut opt: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut next: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut options: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut len: size_t = 0;
    options = vkd3d_strdup(str);
    if options.is_null() {
        return default_flags;
    }
    opt = options;
    while !opt.is_null() {
        let mut set: uint8_t = 0 as uint8_t;
        let mut clear: uint8_t = 0 as uint8_t;
        next = strchr(opt, ',' as ::core::ffi::c_int);
        if !next.is_null() {
            let c2rust_fresh0 = next;
            next = next.offset(1);
            *c2rust_fresh0 = 0 as ::core::ffi::c_char;
        }
        p = opt
            .offset(
                strcspn(opt, b"+-\0".as_ptr() as *const ::core::ffi::c_char) as isize,
            );
        if *p == 0 {
            p = opt;
        }
        's_23: {
            if p > opt {
                i = 0 as ::core::ffi::c_uint;
                while (i as usize)
                    < ::core::mem::size_of::<[*const ::core::ffi::c_char; 5]>()
                        .wrapping_div(
                            ::core::mem::size_of::<*const ::core::ffi::c_char>(),
                        )
                {
                    name = debug_class_names[i as usize];
                    if !name.is_null() {
                        len = strlen(name);
                        if len == p.offset_from(opt) as size_t {
                            if memcmp(
                                opt as *const ::core::ffi::c_void,
                                name as *const ::core::ffi::c_void,
                                len,
                            ) == 0
                            {
                                if *p as ::core::ffi::c_int == '+' as ::core::ffi::c_int {
                                    set = (set as ::core::ffi::c_uint
                                        | (1 as ::core::ffi::c_uint) << i) as uint8_t;
                                } else {
                                    clear = (clear as ::core::ffi::c_uint
                                        | (1 as ::core::ffi::c_uint) << i) as uint8_t;
                                }
                                break;
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
                if i as usize
                    == ::core::mem::size_of::<[*const ::core::ffi::c_char; 5]>()
                        .wrapping_div(
                            ::core::mem::size_of::<*const ::core::ffi::c_char>(),
                        )
                {
                    break 's_23;
                }
            } else if *p as ::core::ffi::c_int == '-' as ::core::ffi::c_int {
                clear = !(0 as ::core::ffi::c_int) as uint8_t;
            } else {
                set = !(0 as ::core::ffi::c_int) as uint8_t;
            }
            if *p as ::core::ffi::c_int == '+' as ::core::ffi::c_int
                || *p as ::core::ffi::c_int == '-' as ::core::ffi::c_int
            {
                p = p.offset(1);
            }
            if *p != 0 {
                if strcmp(p, b"all\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
                    default_flags = (default_flags as ::core::ffi::c_int
                        & !(clear as ::core::ffi::c_int) | set as ::core::ffi::c_int)
                        as uint8_t;
                } else if strcmp(p, &raw mut (*channel).name as *mut ::core::ffi::c_char)
                    == 0
                {
                    if !channel_specifics {
                        flags = default_flags;
                    }
                    flags = (flags as ::core::ffi::c_int & !(clear as ::core::ffi::c_int)
                        | set as ::core::ffi::c_int) as uint8_t;
                    channel_specifics = r#true != 0;
                }
            }
        }
        opt = next;
    }
    vkd3d_free(options as *mut ::core::ffi::c_void);
    if !channel_specifics {
        flags = default_flags;
    }
    return flags;
}
unsafe extern "C" fn vkd3d_debug_channel_init_flags(
    mut channel: *mut vkd3d_debug_channel,
    mut vkd3d_dbg_env_name: *const ::core::ffi::c_char,
) {
    let mut vkd3d_debug: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    vkd3d_debug = getenv(vkd3d_dbg_env_name);
    if vkd3d_debug.is_null() {
        (*channel).flags = VKD3D_DEBUG_DEFAULT_FLAGS;
        return;
    }
    if strcmp(vkd3d_debug, b"trace\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        vkd3d_debug = b"+all\0".as_ptr() as *const ::core::ffi::c_char;
    } else if strcmp(vkd3d_debug, b"warn\0".as_ptr() as *const ::core::ffi::c_char) == 0
    {
        vkd3d_debug = b"warn+all\0".as_ptr() as *const ::core::ffi::c_char;
    } else if strcmp(vkd3d_debug, b"fixme\0".as_ptr() as *const ::core::ffi::c_char) == 0
    {
        vkd3d_debug = b"\0".as_ptr() as *const ::core::ffi::c_char;
    } else if strcmp(vkd3d_debug, b"err\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        vkd3d_debug = b"fixme-all\0".as_ptr() as *const ::core::ffi::c_char;
    } else if strcmp(vkd3d_debug, b"none\0".as_ptr() as *const ::core::ffi::c_char) == 0
    {
        vkd3d_debug = b"-all\0".as_ptr() as *const ::core::ffi::c_char;
    }
    (*channel).flags = vkd3d_debug_channel_parse_flags(channel, vkd3d_debug);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_debug_channel_get_flags(
    mut channel: *mut vkd3d_debug_channel,
    mut vkd3d_dbg_env_name: *const ::core::ffi::c_char,
) -> uint8_t {
    if (*channel).flags as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_INIT.0 as ::core::ffi::c_int != 0
    {
        vkd3d_debug_channel_init_flags(channel, vkd3d_dbg_env_name);
    }
    return (*channel).flags;
}
static mut log_callback: PFN_vkd3d_log = None;
unsafe extern "C" fn vkd3d_dbg_voutput(
    mut fmt: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) {
    if { log_callback }.is_some() {
        log_callback.expect("non-null function pointer")(fmt, args);
    } else {
        vfprintf(stderr, fmt, args);
    };
}
unsafe extern "C" fn vkd3d_dbg_output(
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_dbg_voutput(fmt, args);
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf")]
pub unsafe extern "C" fn vkd3d_debug_channel_printf(
    mut channel: *mut vkd3d_debug_channel,
    mut vkd3d_dbg_env_name: *const ::core::ffi::c_char,
    mut cls: vkd3d_debug_class,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut cls_name: *const ::core::ffi::c_char = debug_class_names[cls.0 as usize];
    let mut args: crate::c2rust_stable_varargs::Cursor;
    if vkd3d_debug_channel_get_flags(channel, vkd3d_dbg_env_name) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint) << cls.0 == 0
    {
        return;
    }
    vkd3d_dbg_output(
        b"vkd3d:%u:%s:%s:%s \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (gettid()) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (cls_name) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (&raw mut (*channel).name as *mut ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (function) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_dbg_voutput(fmt, args);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_debug_channel_print_text(
    mut channel: *mut vkd3d_debug_channel,
    mut vkd3d_dbg_env_name: *const ::core::ffi::c_char,
    mut cls: vkd3d_debug_class,
    mut function: *const ::core::ffi::c_char,
    mut text: *const ::core::ffi::c_char,
    mut size: size_t,
) {
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = text.offset(size as isize);
    if vkd3d_debug_channel_get_flags(channel, vkd3d_dbg_env_name) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint) << cls.0 == 0
    {
        return;
    }
    p = text;
    while p < end {
        q = memchr(
            p as *const ::core::ffi::c_void,
            '\n' as ::core::ffi::c_int,
            end.offset_from(p) as size_t,
        ) as *const ::core::ffi::c_char;
        if q.is_null() {
            q = end;
        } else {
            q = q.offset(1);
        }
        vkd3d_debug_channel_printf(
            channel,
            vkd3d_dbg_env_name,
            cls,
            function,
            b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (q.offset_from(p) as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (p) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        p = q;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_dbg_set_log_callback(mut callback: PFN_vkd3d_log) {
    log_callback = callback;
}
unsafe extern "C" fn get_buffer() -> *mut ::core::ffi::c_char {
    static mut buffers: [[::core::ffi::c_char; 512]; 64] = [[0; 512]; 64];
    static mut buffer_index: ::core::ffi::c_uint = 0;
    let mut current_index: ::core::ffi::c_uint = 0;
    current_index = (vkd3d_atomic_increment_u32(&raw mut buffer_index as *mut uint32_t)
        as usize)
        .wrapping_rem(
            ::core::mem::size_of::<[[::core::ffi::c_char; 512]; 64]>()
                .wrapping_div(::core::mem::size_of::<[::core::ffi::c_char; 512]>()),
        ) as ::core::ffi::c_uint;
    return &raw mut *(&raw mut buffers as *mut [::core::ffi::c_char; 512])
        .offset(current_index as isize) as *mut ::core::ffi::c_char;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_dbg_vsprintf(
    mut fmt: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) -> *const ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    buffer = get_buffer();
    vsnprintf(buffer, VKD3D_DEBUG_BUFFER_SIZE as size_t, fmt, args);
    *buffer.offset((VKD3D_DEBUG_BUFFER_SIZE - 1 as ::core::ffi::c_int) as isize) = '\0'
        as ::core::ffi::c_char;
    return buffer;
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_dbg_sprintf")]
pub unsafe extern "C" fn vkd3d_dbg_sprintf(
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) -> *const ::core::ffi::c_char {
    let mut buffer: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    buffer = vkd3d_dbg_vsprintf(fmt, args);
    return buffer;
}
unsafe extern "C" fn get_escape_char(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    match c {
        34 | 92 => return c,
        9 => return 't' as ::core::ffi::c_int,
        10 => return 'n' as ::core::ffi::c_int,
        13 => return 'r' as ::core::ffi::c_int,
        _ => return 0 as ::core::ffi::c_int,
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debugstr_an(
    mut str: *const ::core::ffi::c_char,
    mut n: size_t,
) -> *const ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut escape_char: ::core::ffi::c_int = 0;
    if str.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if n == SIZE_MAX as size_t {
        n = strlen(str);
    }
    buffer = get_buffer();
    ptr = buffer;
    let c2rust_fresh1 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh1 = '"' as ::core::ffi::c_char;
    loop {
        let c2rust_fresh2 = n;
        n = n.wrapping_sub(1);
        if !(c2rust_fresh2 != 0
            && ptr
                <= buffer
                    .offset(VKD3D_DEBUG_BUFFER_SIZE as isize)
                    .offset(-(8 as ::core::ffi::c_int as isize)))
        {
            break;
        }
        let c2rust_fresh3 = str;
        str = str.offset(1);
        let c = *c2rust_fresh3 as u8;
        escape_char = get_escape_char(c as ::core::ffi::c_int);
        if escape_char != 0 {
            let c2rust_fresh4 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh4 = '\\' as ::core::ffi::c_char;
            let c2rust_fresh5 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh5 = escape_char as ::core::ffi::c_char;
        } else if *(*__ctype_b_loc()).offset(c as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & C2Rust_Unnamed::_ISprint.0 as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            let c2rust_fresh6 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh6 = c as ::core::ffi::c_char;
        } else {
            let c2rust_fresh7 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh7 = '\\' as ::core::ffi::c_char;
            sprintf(
                ptr,
                b"%02x\0".as_ptr() as *const ::core::ffi::c_char,
                u32::from(c),
            );
            ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
        }
    }
    let c2rust_fresh8 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh8 = '"' as ::core::ffi::c_char;
    n = n.wrapping_add(1);
    if n != 0 {
        let c2rust_fresh9 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh9 = '.' as ::core::ffi::c_char;
        let c2rust_fresh10 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh10 = '.' as ::core::ffi::c_char;
        let c2rust_fresh11 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh11 = '.' as ::core::ffi::c_char;
    }
    *ptr = '\0' as ::core::ffi::c_char;
    return buffer;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debugstr_a(
    mut str: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return debugstr_an(str, SIZE_MAX as size_t);
}
unsafe extern "C" fn debugstr_w16(
    mut wstr: *const uint16_t,
) -> *const ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut c: uint16_t = 0;
    if wstr.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    buffer = get_buffer();
    ptr = buffer;
    let c2rust_fresh22 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh22 = '"' as ::core::ffi::c_char;
    loop {
        let c2rust_fresh23 = wstr;
        wstr = wstr.offset(1);
        c = *c2rust_fresh23;
        if !(c as ::core::ffi::c_int != 0
            && ptr
                <= buffer
                    .offset(VKD3D_DEBUG_BUFFER_SIZE as isize)
                    .offset(-(10 as ::core::ffi::c_int as isize)))
        {
            break;
        }
        let mut escape_char: ::core::ffi::c_int = get_escape_char(
            c as ::core::ffi::c_int,
        );
        if escape_char != 0 {
            let c2rust_fresh24 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh24 = '\\' as ::core::ffi::c_char;
            let c2rust_fresh25 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh25 = escape_char as ::core::ffi::c_char;
        } else if *(*__ctype_b_loc()).offset(c as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & C2Rust_Unnamed::_ISprint.0 as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            let c2rust_fresh26 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh26 = c as ::core::ffi::c_char;
        } else {
            let c2rust_fresh27 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh27 = '\\' as ::core::ffi::c_char;
            sprintf(
                ptr,
                b"%04x\0".as_ptr() as *const ::core::ffi::c_char,
                c as ::core::ffi::c_int,
            );
            ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
        }
    }
    let c2rust_fresh28 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh28 = '"' as ::core::ffi::c_char;
    if c != 0 {
        let c2rust_fresh29 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh29 = '.' as ::core::ffi::c_char;
        let c2rust_fresh30 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh30 = '.' as ::core::ffi::c_char;
        let c2rust_fresh31 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh31 = '.' as ::core::ffi::c_char;
    }
    *ptr = '\0' as ::core::ffi::c_char;
    return buffer;
}
unsafe extern "C" fn debugstr_w32(
    mut wstr: *const uint32_t,
) -> *const ::core::ffi::c_char {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut c: uint32_t = 0;
    if wstr.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    buffer = get_buffer();
    ptr = buffer;
    let c2rust_fresh12 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh12 = '"' as ::core::ffi::c_char;
    loop {
        let c2rust_fresh13 = wstr;
        wstr = wstr.offset(1);
        c = *c2rust_fresh13;
        if !(c != 0
            && ptr
                <= buffer
                    .offset(VKD3D_DEBUG_BUFFER_SIZE as isize)
                    .offset(-(10 as ::core::ffi::c_int as isize)))
        {
            break;
        }
        let mut escape_char: ::core::ffi::c_int = get_escape_char(
            c as ::core::ffi::c_int,
        );
        if escape_char != 0 {
            let c2rust_fresh14 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh14 = '\\' as ::core::ffi::c_char;
            let c2rust_fresh15 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh15 = escape_char as ::core::ffi::c_char;
        } else if *(*__ctype_b_loc()).offset(c as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & C2Rust_Unnamed::_ISprint.0 as ::core::ffi::c_int as ::core::ffi::c_ushort
                as ::core::ffi::c_int != 0
        {
            let c2rust_fresh16 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh16 = c as ::core::ffi::c_char;
        } else {
            let c2rust_fresh17 = ptr;
            ptr = ptr.offset(1);
            *c2rust_fresh17 = '\\' as ::core::ffi::c_char;
            sprintf(ptr, b"%04x\0".as_ptr() as *const ::core::ffi::c_char, c);
            ptr = ptr.offset(4 as ::core::ffi::c_int as isize);
        }
    }
    let c2rust_fresh18 = ptr;
    ptr = ptr.offset(1);
    *c2rust_fresh18 = '"' as ::core::ffi::c_char;
    if c != 0 {
        let c2rust_fresh19 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh19 = '.' as ::core::ffi::c_char;
        let c2rust_fresh20 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh20 = '.' as ::core::ffi::c_char;
        let c2rust_fresh21 = ptr;
        ptr = ptr.offset(1);
        *c2rust_fresh21 = '.' as ::core::ffi::c_char;
    }
    *ptr = '\0' as ::core::ffi::c_char;
    return buffer;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debugstr_w(
    mut wstr: *const WCHAR,
    mut wchar_size: size_t,
) -> *const ::core::ffi::c_char {
    if wchar_size == 2 as size_t {
        return debugstr_w16(wstr as *const uint16_t);
    }
    return debugstr_w32(wstr as *const uint32_t);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_env_var_as_uint(
    mut name: *const ::core::ffi::c_char,
    mut default_value: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut value: *const ::core::ffi::c_char = getenv(name);
    let mut r: ::core::ffi::c_ulong = 0;
    let mut end_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if !value.is_null() {
        *__errno_location() = 0 as ::core::ffi::c_int;
        r = strtoul(value, &raw mut end_ptr, 0 as ::core::ffi::c_int);
        if *__errno_location() == 0 && end_ptr != value as *mut ::core::ffi::c_char {
            return (if r
                <= (2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                    .wrapping_mul(2 as ::core::ffi::c_uint)
                    .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_ulong
            {
                r
            } else {
                (2147483647 as ::core::ffi::c_int as ::core::ffi::c_uint)
                    .wrapping_mul(2 as ::core::ffi::c_uint)
                    .wrapping_add(1 as ::core::ffi::c_uint) as ::core::ffi::c_ulong
            }) as ::core::ffi::c_uint;
        }
    }
    return default_value;
}
unsafe extern "C" fn is_option_separator(mut c: ::core::ffi::c_char) -> bool {
    return c as ::core::ffi::c_int == ',' as ::core::ffi::c_int
        || c as ::core::ffi::c_int == ';' as ::core::ffi::c_int
        || c as ::core::ffi::c_int == '\0' as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_debug_list_has_member(
    mut string: *const ::core::ffi::c_char,
    mut member: *const ::core::ffi::c_char,
) -> bool {
    let mut prev_char: ::core::ffi::c_char = 0;
    let mut next_char: ::core::ffi::c_char = 0;
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    p = string;
    while !p.is_null() {
        p = strstr(p, member);
        if !p.is_null() {
            prev_char = (if p > string {
                *p.offset(-1isize) as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as ::core::ffi::c_char;
            p = p.offset(strlen(member) as isize);
            next_char = *p;
            if is_option_separator(prev_char) as ::core::ffi::c_int != 0
                && is_option_separator(next_char) as ::core::ffi::c_int != 0
            {
                return r#true != 0;
            }
        }
    }
    return r#false != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_parse_debug_options(
    mut string: *const ::core::ffi::c_char,
    mut options: *const vkd3d_debug_option,
    mut option_count: ::core::ffi::c_uint,
) -> uint64_t {
    let mut flags: uint64_t = 0 as uint64_t;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < option_count {
        let mut opt: *const vkd3d_debug_option = options.offset(i as isize);
        if vkd3d_debug_list_has_member(string, (*opt).name) {
            flags |= (*opt).flag;
        }
        i = i.wrapping_add(1);
    }
    return flags;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_set_thread_name(mut name: *const ::core::ffi::c_char) {
    pthread_setname_np(pthread_self(), name);
}
