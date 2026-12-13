use ::libc;
unsafe extern "C" {
    unsafe fn fstat(__fd: ::core::ffi::c_int, __buf: *mut stat) -> ::core::ffi::c_int;
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn stpcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    unsafe fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    unsafe fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    unsafe fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    unsafe fn feof(__stream: *mut FILE) -> ::core::ffi::c_int;
    unsafe fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn debugstr_a(str: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
    unsafe fn vkd3d_string_buffer_cleanup(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_init(buffer: *mut vkd3d_string_buffer);
    #[link_name = "c2rust_internal_varargs_vkd3d_string_buffer_printf"]
    unsafe fn vkd3d_string_buffer_printf(
        buffer: *mut vkd3d_string_buffer,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_parse_integer(s: *const ::core::ffi::c_char) -> uint32_t;
    unsafe fn vkd3d_shader_verror(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn vkd3d_shader_vwarning(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn preproc_push_include(
        ctx: *mut preproc_ctx,
        filename: *mut ::core::ffi::c_char,
        code: *const vkd3d_shader_code,
    ) -> bool;
    unsafe fn preproc_yylex(
        yylval_param: *mut PREPROC_YYSTYPE,
        yylloc_param: *mut vkd3d_shader_location,
        scanner: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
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
pub type __dev_t = ::core::ffi::c_ulong;
pub type __uid_t = ::core::ffi::c_uint;
pub type __gid_t = ::core::ffi::c_uint;
pub type __ino_t = ::core::ffi::c_ulong;
pub type __mode_t = ::core::ffi::c_uint;
pub type __nlink_t = ::core::ffi::c_uint;
pub type __time_t = ::core::ffi::c_long;
pub type __blksize_t = ::core::ffi::c_int;
pub type __blkcnt_t = ::core::ffi::c_long;
pub type __syscall_slong_t = ::core::ffi::c_long;
pub type uint8_t = u8;
pub type uint32_t = u32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_structure_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_structure_type {
    pub const VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO: Self = Self(0);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_INTERFACE_INFO: Self = Self(1);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DESCRIPTOR_INFO: Self = Self(2);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SPIRV_DOMAIN_SHADER_TARGET_INFO: Self = Self(
        3,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SPIRV_TARGET_INFO: Self = Self(4);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_TRANSFORM_FEEDBACK_INFO: Self = Self(5);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO: Self = Self(6);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_PREPROCESS_INFO: Self = Self(7);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_DESCRIPTOR_OFFSET_INFO: Self = Self(8);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_SIGNATURE_INFO: Self = Self(9);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_VARYING_MAP_INFO: Self = Self(10);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_COMBINED_RESOURCE_SAMPLER_INFO: Self = Self(
        11,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_PARAMETER_INFO: Self = Self(12);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_HULL_SHADER_TESSELLATION_INFO: Self = Self(
        13,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_THREAD_GROUP_SIZE_INFO: Self = Self(14);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_D3DBC_SOURCE_INFO: Self = Self(15);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DENORMAL_MODE_INFO: Self = Self(16);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_code {
    pub code: *const ::core::ffi::c_void,
    pub size: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_log_level(pub ::core::ffi::c_uint);
impl vkd3d_shader_log_level {
    pub const VKD3D_SHADER_LOG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_LOG_ERROR: Self = Self(1);
    pub const VKD3D_SHADER_LOG_WARNING: Self = Self(2);
    pub const VKD3D_SHADER_LOG_INFO: Self = Self(3);
    pub const VKD3D_SHADER_LOG_LEVEL_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_macro {
    pub name: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
}
pub type PFN_vkd3d_shader_open_include = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        bool,
        *const ::core::ffi::c_char,
        *mut ::core::ffi::c_void,
        *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int,
>;
pub type PFN_vkd3d_shader_close_include = Option<
    unsafe extern "C" fn(*const vkd3d_shader_code, *mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_preprocess_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub macros: *const vkd3d_shader_macro,
    pub macro_count: ::core::ffi::c_uint,
    pub pfn_open_include: PFN_vkd3d_shader_open_include,
    pub pfn_close_include: PFN_vkd3d_shader_close_include,
    pub include_context: *mut ::core::ffi::c_void,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_error(pub ::core::ffi::c_uint);
impl vkd3d_shader_error {
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_SIZE: Self = Self(1);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_MAGIC: Self = Self(2);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHECKSUM: Self = Self(3);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_VERSION: Self = Self(4);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_OFFSET: Self = Self(5);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_SIZE: Self = Self(6);
    pub const VKD3D_SHADER_ERROR_DXBC_OUT_OF_MEMORY: Self = Self(7);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_SIGNATURE: Self = Self(8);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_STRING_REFERENCE: Self = Self(9);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_COMPONENT_TYPE: Self = Self(10);
    pub const VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF: Self = Self(1000);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_RANGE: Self = Self(1001);
    pub const VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY: Self = Self(1002);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_INDEX_COUNT: Self = Self(1003);
    pub const VKD3D_SHADER_ERROR_TPF_TOO_MANY_REGISTERS: Self = Self(1004);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_IO_REGISTER: Self = Self(1005);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL: Self = Self(1006);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_CASE_VALUE: Self = Self(1007);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DIMENSION: Self = Self(1008);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_SWIZZLE: Self = Self(1009);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DCL: Self = Self(1010);
    pub const VKD3D_SHADER_ERROR_TPF_INTERNAL: Self = Self(1011);
    pub const VKD3D_SHADER_ERROR_TPF_NOT_IMPLEMENTED: Self = Self(1012);
    pub const VKD3D_SHADER_WARNING_TPF_MASK_NOT_CONTIGUOUS: Self = Self(1300);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_INDEX_RANGE_MASK: Self = Self(1301);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_MASK: Self = Self(1302);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_SWIZZLE: Self = Self(1303);
    pub const VKD3D_SHADER_ERROR_SPV_DESCRIPTOR_BINDING_NOT_FOUND: Self = Self(2000);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_REGISTER_TYPE: Self = Self(2001);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_DESCRIPTOR_BINDING: Self = Self(2002);
    pub const VKD3D_SHADER_ERROR_SPV_DESCRIPTOR_IDX_UNSUPPORTED: Self = Self(2003);
    pub const VKD3D_SHADER_ERROR_SPV_UNSUPPORTED_FEATURE: Self = Self(2004);
    pub const VKD3D_SHADER_ERROR_SPV_OUT_OF_MEMORY: Self = Self(2005);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_TYPE: Self = Self(2006);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_HANDLER: Self = Self(2007);
    pub const VKD3D_SHADER_ERROR_SPV_NOT_IMPLEMENTED: Self = Self(2008);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_SHADER: Self = Self(2009);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_SWIZZLE: Self = Self(2300);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_UAV_FLAGS: Self = Self(2301);
    pub const VKD3D_SHADER_WARNING_SPV_IGNORING_FLAG: Self = Self(2302);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_SIZE: Self = Self(2303);
    pub const VKD3D_SHADER_ERROR_RS_OUT_OF_MEMORY: Self = Self(3000);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_VERSION: Self = Self(3001);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_ROOT_PARAMETER_TYPE: Self = Self(3002);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_DESCRIPTOR_RANGE_TYPE: Self = Self(3003);
    pub const VKD3D_SHADER_ERROR_RS_MIXED_DESCRIPTOR_RANGE_TYPES: Self = Self(3004);
    pub const VKD3D_SHADER_ERROR_PP_INVALID_SYNTAX: Self = Self(4000);
    pub const VKD3D_SHADER_ERROR_PP_ERROR_DIRECTIVE: Self = Self(4001);
    pub const VKD3D_SHADER_ERROR_PP_INCLUDE_FAILED: Self = Self(4002);
    pub const VKD3D_SHADER_WARNING_PP_ALREADY_DEFINED: Self = Self(4300);
    pub const VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE: Self = Self(4301);
    pub const VKD3D_SHADER_WARNING_PP_ARGUMENT_COUNT_MISMATCH: Self = Self(4302);
    pub const VKD3D_SHADER_WARNING_PP_UNKNOWN_DIRECTIVE: Self = Self(4303);
    pub const VKD3D_SHADER_WARNING_PP_UNTERMINATED_MACRO: Self = Self(4304);
    pub const VKD3D_SHADER_WARNING_PP_UNTERMINATED_IF: Self = Self(4305);
    pub const VKD3D_SHADER_WARNING_PP_DIV_BY_ZERO: Self = Self(4306);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX: Self = Self(5000);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_MODIFIER: Self = Self(5001);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_TYPE: Self = Self(5002);
    pub const VKD3D_SHADER_ERROR_HLSL_MODIFIES_CONST: Self = Self(5003);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_SEMANTIC: Self = Self(5004);
    pub const VKD3D_SHADER_ERROR_HLSL_NOT_DEFINED: Self = Self(5005);
    pub const VKD3D_SHADER_ERROR_HLSL_REDEFINED: Self = Self(5006);
    pub const VKD3D_SHADER_ERROR_HLSL_WRONG_PARAMETER_COUNT: Self = Self(5007);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SIZE: Self = Self(5008);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_INITIALIZER: Self = Self(5009);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_LVALUE: Self = Self(5010);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_WRITEMASK: Self = Self(5011);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_INDEX: Self = Self(5012);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SEMANTIC: Self = Self(5013);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_RETURN: Self = Self(5014);
    pub const VKD3D_SHADER_ERROR_HLSL_OVERLAPPING_RESERVATIONS: Self = Self(5015);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_RESERVATION: Self = Self(5016);
    pub const VKD3D_SHADER_ERROR_HLSL_NOT_IMPLEMENTED: Self = Self(5017);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_TEXEL_OFFSET: Self = Self(5018);
    pub const VKD3D_SHADER_ERROR_HLSL_OFFSET_OUT_OF_BOUNDS: Self = Self(5019);
    pub const VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE: Self = Self(5020);
    pub const VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO: Self = Self(5021);
    pub const VKD3D_SHADER_ERROR_HLSL_NON_STATIC_OBJECT_REF: Self = Self(5022);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_THREAD_COUNT: Self = Self(5023);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_ATTRIBUTE: Self = Self(5024);
    pub const VKD3D_SHADER_ERROR_HLSL_RECURSIVE_CALL: Self = Self(5025);
    pub const VKD3D_SHADER_ERROR_HLSL_INCONSISTENT_SAMPLER: Self = Self(5026);
    pub const VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT: Self = Self(5027);
    pub const VKD3D_SHADER_ERROR_HLSL_DUPLICATE_SWITCH_CASE: Self = Self(5028);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_TECHNIQUE: Self = Self(5029);
    pub const VKD3D_SHADER_ERROR_HLSL_UNKNOWN_MODIFIER: Self = Self(5030);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY: Self = Self(5031);
    pub const VKD3D_SHADER_ERROR_HLSL_FAILED_FORCED_UNROLL: Self = Self(5032);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_PROFILE: Self = Self(5033);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_COMPILE: Self = Self(5034);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_DOMAIN: Self = Self(5035);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_CONTROL_POINT_COUNT: Self = Self(5036);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_OUTPUT_PRIMITIVE: Self = Self(5037);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_PARTITIONING: Self = Self(5038);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_SAMPLER_STATE: Self = Self(5039);
    pub const VKD3D_SHADER_ERROR_HLSL_AMBIGUOUS_CALL: Self = Self(5040);
    pub const VKD3D_SHADER_ERROR_HLSL_DUPLICATE_PATCH: Self = Self(5041);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_MAX_VERTEX_COUNT: Self = Self(5042);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_PRIMITIVE_TYPE: Self = Self(5043);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_STREAM_OUTPUT: Self = Self(5044);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_INPUT_PATCH: Self = Self(5045);
    pub const VKD3D_SHADER_ERROR_HLSL_CANNOT_FLATTEN: Self = Self(5046);
    pub const VKD3D_SHADER_ERROR_HLSL_FUNCTION_MISSING_SEMANTIC: Self = Self(5047);
    pub const VKD3D_SHADER_WARNING_HLSL_IMPLICIT_TRUNCATION: Self = Self(5300);
    pub const VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO: Self = Self(5301);
    pub const VKD3D_SHADER_WARNING_HLSL_UNKNOWN_ATTRIBUTE: Self = Self(5302);
    pub const VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT: Self = Self(5303);
    pub const VKD3D_SHADER_WARNING_HLSL_NON_FINITE_RESULT: Self = Self(5304);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_ATTRIBUTE: Self = Self(5305);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_DEFAULT_VALUE: Self = Self(5306);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_MODIFIER: Self = Self(5307);
    pub const VKD3D_SHADER_WARNING_HLSL_OVERRIDDEN_SEMANTIC: Self = Self(5308);
    pub const VKD3D_SHADER_WARNING_HLSL_REDEFINED: Self = Self(5309);
    pub const VKD3D_SHADER_ERROR_GLSL_INTERNAL: Self = Self(6000);
    pub const VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND: Self = Self(6001);
    pub const VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED: Self = Self(6002);
    pub const VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF: Self = Self(7000);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_VERSION_TOKEN: Self = Self(7001);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_OPCODE: Self = Self(7002);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_RESOURCE_TYPE: Self = Self(7003);
    pub const VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY: Self = Self(7004);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_INDEX: Self = Self(7005);
    pub const VKD3D_SHADER_ERROR_D3DBC_UNDECLARED_SEMANTIC: Self = Self(7006);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_TYPE: Self = Self(7007);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_COUNT: Self = Self(7008);
    pub const VKD3D_SHADER_ERROR_D3DBC_NOT_IMPLEMENTED: Self = Self(7009);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_PROFILE: Self = Self(7010);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_WRITEMASK: Self = Self(7011);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_INDIRECT_ADDRESS: Self = Self(7012);
    pub const VKD3D_SHADER_WARNING_D3DBC_IGNORED_INSTRUCTION_FLAGS: Self = Self(7300);
    pub const VKD3D_SHADER_ERROR_DXIL_OUT_OF_MEMORY: Self = Self(8000);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_SIZE: Self = Self(8001);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CHUNK_OFFSET: Self = Self(8002);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CHUNK_SIZE: Self = Self(8003);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_BITCODE: Self = Self(8004);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_OPERAND_COUNT: Self = Self(8005);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE_TABLE: Self = Self(8006);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_VALUE_SYMTAB: Self = Self(8007);
    pub const VKD3D_SHADER_ERROR_DXIL_UNSUPPORTED: Self = Self(8008);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_FUNCTION_DCL: Self = Self(8009);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE_ID: Self = Self(8010);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_MODULE: Self = Self(8011);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_OPERAND: Self = Self(8012);
    pub const VKD3D_SHADER_ERROR_DXIL_UNHANDLED_INTRINSIC: Self = Self(8013);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_METADATA: Self = Self(8014);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ENTRY_POINT: Self = Self(8015);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_SIGNATURE: Self = Self(8016);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_PROPERTIES: Self = Self(8017);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_RESOURCES: Self = Self(8018);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_RESOURCE_HANDLE: Self = Self(8019);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CONSTANT: Self = Self(8020);
    pub const VKD3D_SHADER_ERROR_DXIL_NOT_IMPLEMENTED: Self = Self(8021);
    pub const VKD3D_SHADER_ERROR_DXIL_DUPLICATED_BLOCK: Self = Self(8022);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_STRING: Self = Self(8023);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ATTRIBUTE_KIND: Self = Self(8024);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ATTRIBUTE: Self = Self(8025);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE: Self = Self(8026);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_MAGIC_NUMBER: Self = Self(8300);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_SHADER_TYPE: Self = Self(8301);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_BLOCK_LENGTH: Self = Self(8302);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_MODULE_LENGTH: Self = Self(8303);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_OPERANDS: Self = Self(8304);
    pub const VKD3D_SHADER_WARNING_DXIL_TYPE_MISMATCH: Self = Self(8305);
    pub const VKD3D_SHADER_WARNING_DXIL_ENTRY_POINT_MISMATCH: Self = Self(8306);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_MASK: Self = Self(8307);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_OPERATION: Self = Self(8308);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_ATTACHMENT: Self = Self(8309);
    pub const VKD3D_SHADER_WARNING_DXIL_UNDEFINED_OPERAND: Self = Self(8310);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_RECORD: Self = Self(8311);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_TYPE: Self = Self(8312);
    pub const VKD3D_SHADER_ERROR_VSIR_NOT_IMPLEMENTED: Self = Self(9000);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_OPCODE: Self = Self(9001);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_REGISTER_TYPE: Self = Self(9002);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_WRITE_MASK: Self = Self(9003);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_MODIFIERS: Self = Self(9004);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SHIFT: Self = Self(9005);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SWIZZLE: Self = Self(9006);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_PRECISION: Self = Self(9007);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DATA_TYPE: Self = Self(9008);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DIMENSION: Self = Self(9009);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_INDEX_COUNT: Self = Self(9010);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DEST_COUNT: Self = Self(9011);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SOURCE_COUNT: Self = Self(9012);
    pub const VKD3D_SHADER_ERROR_VSIR_DUPLICATE_DCL_TEMPS: Self = Self(9013);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DCL_TEMPS: Self = Self(9014);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_INDEX: Self = Self(9015);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_CONTROL_FLOW: Self = Self(9016);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SSA_USAGE: Self = Self(9017);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_TESSELLATION: Self = Self(9018);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_GS: Self = Self(9019);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_PARAMETER: Self = Self(9020);
    pub const VKD3D_SHADER_ERROR_VSIR_MISSING_SEMANTIC: Self = Self(9021);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SIGNATURE: Self = Self(9022);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_RANGE: Self = Self(9023);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DESCRIPTOR_TYPE: Self = Self(9024);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_RESOURCE_TYPE: Self = Self(9025);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DESCRIPTOR_COUNT: Self = Self(9026);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_FLAGS: Self = Self(9027);
    pub const VKD3D_SHADER_ERROR_VSIR_MULTIPLE_SRC_OPERAND_OWNERS: Self = Self(9028);
    pub const VKD3D_SHADER_WARNING_VSIR_DYNAMIC_DESCRIPTOR_ARRAY: Self = Self(9300);
    pub const VKD3D_SHADER_ERROR_MSL_INTERNAL: Self = Self(10000);
    pub const VKD3D_SHADER_ERROR_MSL_BINDING_NOT_FOUND: Self = Self(10001);
    pub const VKD3D_SHADER_ERROR_MSL_UNSUPPORTED: Self = Self(10002);
    pub const VKD3D_SHADER_ERROR_FX_NOT_IMPLEMENTED: Self = Self(11000);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_VERSION: Self = Self(11001);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_DATA: Self = Self(11002);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_SIZE: Self = Self(11003);
    pub const VKD3D_SHADER_ERROR_FX_OUT_OF_MEMORY: Self = Self(11004);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_message_context {
    pub log_level: vkd3d_shader_log_level,
    pub messages: vkd3d_string_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: size_t,
    pub content_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_location {
    pub source_name: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_uint,
    pub column: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_entry {
    pub parent: *mut rb_entry,
    pub left: *mut rb_entry,
    pub right: *mut rb_entry,
    pub flags: ::core::ffi::c_uint,
}
pub type rb_compare_func = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const rb_entry,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_tree {
    pub compare: rb_compare_func,
    pub root: *mut rb_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_if_state {
    pub current_true: bool,
    pub seen_true: bool,
    pub seen_else: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_buffer {
    pub lexer_buffer: *mut ::core::ffi::c_void,
    pub location: vkd3d_shader_location,
    pub eof: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_file {
    pub buffer: preproc_buffer,
    pub code: vkd3d_shader_code,
    pub filename: *mut ::core::ffi::c_char,
    pub if_stack: *mut preproc_if_state,
    pub if_count: size_t,
    pub if_stack_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_text {
    pub text: vkd3d_string_buffer,
    pub location: vkd3d_shader_location,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_expansion {
    pub buffer: preproc_buffer,
    pub text: *const preproc_text,
    pub arg_values: *mut preproc_text,
    pub r#macro: *const preproc_macro,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_macro {
    pub entry: rb_entry,
    pub name: *mut ::core::ffi::c_char,
    pub arg_names: *mut *mut ::core::ffi::c_char,
    pub arg_count: size_t,
    pub body: preproc_text,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_ctx {
    pub preprocess_info: *const vkd3d_shader_preprocess_info,
    pub scanner: *mut ::core::ffi::c_void,
    pub message_context: *mut vkd3d_shader_message_context,
    pub buffer: vkd3d_string_buffer,
    pub file_stack: *mut preproc_file,
    pub file_count: size_t,
    pub file_stack_size: size_t,
    pub expansion_stack: *mut preproc_expansion,
    pub expansion_count: size_t,
    pub expansion_stack_size: size_t,
    pub macros: rb_tree,
    pub text_func: preproc_func_state,
    pub directive_func: preproc_func_state,
    pub current_directive: ::core::ffi::c_int,
    pub lookahead_token: ::core::ffi::c_int,
    pub last_was_newline: bool,
    pub last_was_defined: bool,
    pub error: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_func_state {
    pub r#macro: *const preproc_macro,
    pub arg_count: size_t,
    pub state: C2Rust_Unnamed,
    pub paren_depth: ::core::ffi::c_uint,
    pub arg_values: *mut preproc_text,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed {
    pub const STATE_NONE: Self = Self(0);
    pub const STATE_IDENTIFIER: Self = Self(1);
    pub const STATE_ARGS: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_arg_names {
    pub args: *mut *mut ::core::ffi::c_char,
    pub count: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct preproc_yytokentype(pub ::core::ffi::c_int);
impl preproc_yytokentype {
    pub const PREPROC_YYEMPTY: Self = Self(-2);
    pub const PREPROC_YYEOF: Self = Self(0);
    pub const PREPROC_YYerror: Self = Self(256);
    pub const PREPROC_YYUNDEF: Self = Self(257);
    pub const T_HASHSTRING: Self = Self(258);
    pub const T_IDENTIFIER: Self = Self(259);
    pub const T_IDENTIFIER_PAREN: Self = Self(260);
    pub const T_INTEGER: Self = Self(261);
    pub const T_STRING: Self = Self(262);
    pub const T_TEXT: Self = Self(263);
    pub const T_NEWLINE: Self = Self(264);
    pub const T_DEFINE: Self = Self(265);
    pub const T_ERROR: Self = Self(266);
    pub const T_ELIF: Self = Self(267);
    pub const T_ELSE: Self = Self(268);
    pub const T_ENDIF: Self = Self(269);
    pub const T_IF: Self = Self(270);
    pub const T_IFDEF: Self = Self(271);
    pub const T_IFNDEF: Self = Self(272);
    pub const T_INCLUDE: Self = Self(273);
    pub const T_LINE: Self = Self(274);
    pub const T_PRAGMA: Self = Self(275);
    pub const T_UNDEF: Self = Self(276);
    pub const T_CONCAT: Self = Self(277);
    pub const T_LE: Self = Self(278);
    pub const T_GE: Self = Self(279);
    pub const T_EQ: Self = Self(280);
    pub const T_NE: Self = Self(281);
    pub const T_AND: Self = Self(282);
    pub const T_OR: Self = Self(283);
    pub const T_DEFINED: Self = Self(284);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union PREPROC_YYSTYPE {
    pub string: *mut ::core::ffi::c_char,
    pub const_string: *const ::core::ffi::c_char,
    pub integer: uint32_t,
    pub string_buffer: vkd3d_string_buffer,
    pub arg_names: parse_arg_names,
}
pub type yy_state_t = yytype_uint8;
pub type yytype_uint8 = ::core::ffi::c_uchar;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct yysymbol_kind_t(pub ::core::ffi::c_int);
impl yysymbol_kind_t {
    pub const YYSYMBOL_YYEMPTY: Self = Self(-2);
    pub const YYSYMBOL_YYEOF: Self = Self(0);
    pub const YYSYMBOL_YYerror: Self = Self(1);
    pub const YYSYMBOL_YYUNDEF: Self = Self(2);
    pub const YYSYMBOL_T_HASHSTRING: Self = Self(3);
    pub const YYSYMBOL_T_IDENTIFIER: Self = Self(4);
    pub const YYSYMBOL_T_IDENTIFIER_PAREN: Self = Self(5);
    pub const YYSYMBOL_T_INTEGER: Self = Self(6);
    pub const YYSYMBOL_T_STRING: Self = Self(7);
    pub const YYSYMBOL_T_TEXT: Self = Self(8);
    pub const YYSYMBOL_T_NEWLINE: Self = Self(9);
    pub const YYSYMBOL_T_DEFINE: Self = Self(10);
    pub const YYSYMBOL_T_ERROR: Self = Self(11);
    pub const YYSYMBOL_T_ELIF: Self = Self(12);
    pub const YYSYMBOL_T_ELSE: Self = Self(13);
    pub const YYSYMBOL_T_ENDIF: Self = Self(14);
    pub const YYSYMBOL_T_IF: Self = Self(15);
    pub const YYSYMBOL_T_IFDEF: Self = Self(16);
    pub const YYSYMBOL_T_IFNDEF: Self = Self(17);
    pub const YYSYMBOL_T_INCLUDE: Self = Self(18);
    pub const YYSYMBOL_T_LINE: Self = Self(19);
    pub const YYSYMBOL_T_PRAGMA: Self = Self(20);
    pub const YYSYMBOL_T_UNDEF: Self = Self(21);
    pub const YYSYMBOL_T_CONCAT: Self = Self(22);
    pub const YYSYMBOL_T_LE: Self = Self(23);
    pub const YYSYMBOL_T_GE: Self = Self(24);
    pub const YYSYMBOL_T_EQ: Self = Self(25);
    pub const YYSYMBOL_T_NE: Self = Self(26);
    pub const YYSYMBOL_T_AND: Self = Self(27);
    pub const YYSYMBOL_T_OR: Self = Self(28);
    pub const YYSYMBOL_T_DEFINED: Self = Self(29);
    pub const YYSYMBOL_30_: Self = Self(30);
    pub const YYSYMBOL_31_: Self = Self(31);
    pub const YYSYMBOL_32_: Self = Self(32);
    pub const YYSYMBOL_33_: Self = Self(33);
    pub const YYSYMBOL_34_: Self = Self(34);
    pub const YYSYMBOL_35_: Self = Self(35);
    pub const YYSYMBOL_36_: Self = Self(36);
    pub const YYSYMBOL_37_: Self = Self(37);
    pub const YYSYMBOL_38_: Self = Self(38);
    pub const YYSYMBOL_39_: Self = Self(39);
    pub const YYSYMBOL_40_: Self = Self(40);
    pub const YYSYMBOL_41_: Self = Self(41);
    pub const YYSYMBOL_42_: Self = Self(42);
    pub const YYSYMBOL_43_: Self = Self(43);
    pub const YYSYMBOL_44_: Self = Self(44);
    pub const YYSYMBOL_45_: Self = Self(45);
    pub const YYSYMBOL_46_: Self = Self(46);
    pub const YYSYMBOL_47_: Self = Self(47);
    pub const YYSYMBOL_48_: Self = Self(48);
    pub const YYSYMBOL_YYACCEPT: Self = Self(49);
    pub const YYSYMBOL_shader_text: Self = Self(50);
    pub const YYSYMBOL_identifier_list: Self = Self(51);
    pub const YYSYMBOL_body_text: Self = Self(52);
    pub const YYSYMBOL_body_token: Self = Self(53);
    pub const YYSYMBOL_body_token_const: Self = Self(54);
    pub const YYSYMBOL_directive: Self = Self(55);
    pub const YYSYMBOL_primary_expr: Self = Self(56);
    pub const YYSYMBOL_unary_expr: Self = Self(57);
    pub const YYSYMBOL_mul_expr: Self = Self(58);
    pub const YYSYMBOL_add_expr: Self = Self(59);
    pub const YYSYMBOL_ineq_expr: Self = Self(60);
    pub const YYSYMBOL_eq_expr: Self = Self(61);
    pub const YYSYMBOL_bitand_expr: Self = Self(62);
    pub const YYSYMBOL_bitxor_expr: Self = Self(63);
    pub const YYSYMBOL_bitor_expr: Self = Self(64);
    pub const YYSYMBOL_logicand_expr: Self = Self(65);
    pub const YYSYMBOL_logicor_expr: Self = Self(66);
    pub const YYSYMBOL_expr: Self = Self(67);
}
pub type yytype_int8 = ::core::ffi::c_schar;
pub type yy_state_fast_t = ::core::ffi::c_int;
pub type yytype_int16 = ::core::ffi::c_short;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct yypcontext_t {
    pub yyssp: *mut yy_state_t,
    pub yytoken: yysymbol_kind_t,
    pub yylloc: *mut vkd3d_shader_location,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed_0(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed_0 {
    pub const YYARGS_MAX: Self = Self(5);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct stat {
    pub st_dev: __dev_t,
    pub st_ino: __ino_t,
    pub st_mode: __mode_t,
    pub st_nlink: __nlink_t,
    pub st_uid: __uid_t,
    pub st_gid: __gid_t,
    pub st_rdev: __dev_t,
    pub __pad1: __dev_t,
    pub st_size: __off_t,
    pub st_blksize: __blksize_t,
    pub __pad2: ::core::ffi::c_int,
    pub st_blocks: __blkcnt_t,
    pub st_atim: timespec,
    pub st_mtim: timespec,
    pub st_ctim: timespec,
    pub __glibc_reserved: [::core::ffi::c_int; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union yyalloc {
    pub yyss_alloc: yy_state_t,
    pub yyvs_alloc: PREPROC_YYSTYPE,
    pub yyls_alloc: vkd3d_shader_location,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed_1(pub ::core::ffi::c_int);
impl C2Rust_Unnamed_1 {
    pub const YYENOMEM: Self = Self(-2);
}
#[inline]
unsafe extern "C" fn vkd3d_shader_code_from_file(
    mut shader: *mut vkd3d_shader_code,
    mut f: *mut FILE,
) -> vkd3d_result {
    let mut size: size_t = 4096 as size_t;
    let mut st: stat = stat {
        st_dev: 0,
        st_ino: 0,
        st_mode: 0,
        st_nlink: 0,
        st_uid: 0,
        st_gid: 0,
        st_rdev: 0,
        __pad1: 0,
        st_size: 0,
        st_blksize: 0,
        __pad2: 0,
        st_blocks: 0,
        st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
        st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
        __glibc_reserved: [0; 2],
    };
    let mut pos: size_t = 0 as size_t;
    let mut data: *mut uint8_t = ::core::ptr::null_mut::<uint8_t>();
    let mut ret: size_t = 0;
    memset(
        shader as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_code>(),
    );
    if fstat(fileno(f), &raw mut st) == -1 as ::core::ffi::c_int {
        return vkd3d_result::VKD3D_ERROR;
    }
    if st.st_mode & __S_IFMT as __mode_t == 0o100000 as __mode_t {
        size = st.st_size as size_t;
    }
    data = malloc(size) as *mut uint8_t;
    if data.is_null() {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
    }
    loop {
        if pos >= size {
            if size > (SIZE_MAX as size_t).wrapping_div(2 as size_t)
                || {
                    data = realloc(
                        data as *mut ::core::ffi::c_void,
                        size.wrapping_mul(2 as size_t),
                    ) as *mut uint8_t;
                    data.is_null()
                }
            {
                free(data as *mut ::core::ffi::c_void);
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
            }
            size = size.wrapping_mul(2 as size_t);
        }
        ret = fread(
            data.offset(pos as isize) as *mut ::core::ffi::c_void,
            1 as size_t,
            size.wrapping_sub(pos),
            f,
        ) as size_t;
        if ret == 0 {
            break;
        }
        pos = pos.wrapping_add(ret);
    }
    if feof(f) == 0 {
        free(data as *mut ::core::ffi::c_void);
        return vkd3d_result::VKD3D_ERROR;
    }
    (*shader).code = data as *const ::core::ffi::c_void;
    (*shader).size = pos;
    return vkd3d_result::VKD3D_OK;
}
unsafe extern "C" fn preproc_error_(
    mut ctx: *mut preproc_ctx,
    mut loc: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror((*ctx).message_context, loc, error, function, format, args);
    (*ctx).error = r#true != 0;
}
#[unsafe(export_name = "c2rust_internal_varargs_preproc_warning_")]
pub unsafe extern "C" fn preproc_warning_(
    mut ctx: *mut preproc_ctx,
    mut loc: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vwarning((*ctx).message_context, loc, error, function, format, args);
}
unsafe extern "C" fn preproc_yyerror(
    mut loc: *const vkd3d_shader_location,
    mut scanner: *mut ::core::ffi::c_void,
    mut ctx: *mut preproc_ctx,
    mut string: *const ::core::ffi::c_char,
) {
    preproc_error_(
        ctx,
        loc,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_INVALID_SYNTAX,
        b"preproc_yyerror\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (string) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_find_macro(
    mut ctx: *mut preproc_ctx,
    mut name: *const ::core::ffi::c_char,
) -> *mut preproc_macro {
    let mut entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    entry = rb_get(&raw mut (*ctx).macros, name as *const ::core::ffi::c_void);
    if !entry.is_null() {
        return (entry as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut preproc_macro;
    }
    return ::core::ptr::null_mut::<preproc_macro>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_add_macro(
    mut ctx: *mut preproc_ctx,
    mut loc: *const vkd3d_shader_location,
    mut name: *mut ::core::ffi::c_char,
    mut arg_names: *mut *mut ::core::ffi::c_char,
    mut arg_count: size_t,
    mut body_loc: *const vkd3d_shader_location,
    mut body: *mut vkd3d_string_buffer,
) -> bool {
    let mut r#macro: *mut preproc_macro = ::core::ptr::null_mut::<preproc_macro>();
    let mut ret: ::core::ffi::c_int = 0;
    r#macro = preproc_find_macro(ctx, name);
    if !r#macro.is_null() {
        preproc_warning_(
            ctx,
            loc,
            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_ALREADY_DEFINED,
            b"preproc_add_macro\0".as_ptr() as *const ::core::ffi::c_char,
            b"Redefinition of %s.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        rb_remove(&raw mut (*ctx).macros, &raw mut (*crate::required(r#macro)).entry);
        preproc_free_macro(r#macro);
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"preproc_add_macro\0".as_ptr() as *const ::core::ffi::c_char,
        b"Defining new macro %s with %zu arguments.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_a(name)) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (arg_count) as u64,
            },
        ]
            .as_ptr(),
    );
    r#macro = vkd3d_malloc(::core::mem::size_of::<preproc_macro>())
        as *mut preproc_macro;
    if r#macro.is_null() {
        return r#false != 0;
    }
    (*crate::required(r#macro)).name = name;
    (*crate::required(r#macro)).arg_names = arg_names;
    (*crate::required(r#macro)).arg_count = arg_count;
    (*crate::required(r#macro)).body.text = *body;
    (*crate::required(r#macro)).body.location = *body_loc;
    ret = rb_put(
        &raw mut (*ctx).macros,
        name as *const ::core::ffi::c_void,
        &raw mut (*crate::required(r#macro)).entry,
    );
    if ret != 0 {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"preproc_add_macro\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!ret\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return r#true != 0;
}
pub const YY_NULLPTR: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __S_IFMT: ::core::ffi::c_int = 0o170000 as ::core::ffi::c_int;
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
#[inline]
unsafe extern "C" fn vkd3d_free(mut ptr: *mut ::core::ffi::c_void) {
    free(ptr);
}
pub const RB_FLAG_RED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn rb_is_red(mut entry: *mut rb_entry) -> ::core::ffi::c_int {
    return (!entry.is_null() && (*entry).flags & RB_FLAG_RED as ::core::ffi::c_uint != 0)
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn rb_rotate_left(mut tree: *mut rb_tree, mut e: *mut rb_entry) {
    let mut right: *mut rb_entry = (*e).right;
    if (*e).parent.is_null() {
        (*tree).root = right;
    } else if (*(*e).parent).left == e {
        (*(*e).parent).left = right;
    } else {
        (*(*e).parent).right = right;
    }
    (*e).right = (*right).left;
    if !(*e).right.is_null() {
        (*(*e).right).parent = e;
    }
    (*right).left = e;
    (*right).parent = (*e).parent;
    (*e).parent = right;
}
#[inline]
unsafe extern "C" fn rb_rotate_right(mut tree: *mut rb_tree, mut e: *mut rb_entry) {
    let mut left: *mut rb_entry = (*e).left;
    if (*e).parent.is_null() {
        (*tree).root = left;
    } else if (*(*e).parent).left == e {
        (*(*e).parent).left = left;
    } else {
        (*(*e).parent).right = left;
    }
    (*e).left = (*left).right;
    if !(*e).left.is_null() {
        (*(*e).left).parent = e;
    }
    (*left).right = e;
    (*left).parent = (*e).parent;
    (*e).parent = left;
}
#[inline]
unsafe extern "C" fn rb_flip_color(mut entry: *mut rb_entry) {
    (*entry).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
    (*(*entry).left).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
    (*(*entry).right).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn rb_get(
    mut tree: *const rb_tree,
    mut key: *const ::core::ffi::c_void,
) -> *mut rb_entry {
    let mut entry: *mut rb_entry = (*tree).root;
    while !entry.is_null() {
        let mut c: ::core::ffi::c_int = (*tree)
            .compare
            .expect("non-null function pointer")(key, entry);
        if c == 0 {
            return entry;
        }
        entry = if c < 0 as ::core::ffi::c_int { (*entry).left } else { (*entry).right };
    }
    return ::core::ptr::null_mut::<rb_entry>();
}
#[inline]
unsafe extern "C" fn rb_put(
    mut tree: *mut rb_tree,
    mut key: *const ::core::ffi::c_void,
    mut entry: *mut rb_entry,
) -> ::core::ffi::c_int {
    let mut iter: *mut *mut rb_entry = &raw mut (*tree).root;
    let mut parent: *mut rb_entry = (*tree).root;
    while !(*iter).is_null() {
        let mut c: ::core::ffi::c_int = 0;
        parent = *iter;
        c = (*tree).compare.expect("non-null function pointer")(key, parent);
        if c == 0 {
            return -1 as ::core::ffi::c_int
        } else if c < 0 as ::core::ffi::c_int {
            iter = &raw mut (*parent).left;
        } else {
            iter = &raw mut (*parent).right;
        }
    }
    (*entry).flags = RB_FLAG_RED as ::core::ffi::c_uint;
    (*entry).parent = parent;
    (*entry).left = ::core::ptr::null_mut::<rb_entry>();
    (*entry).right = ::core::ptr::null_mut::<rb_entry>();
    *iter = entry;
    while rb_is_red((*entry).parent) != 0 {
        if (*entry).parent == (*(*(*entry).parent).parent).left {
            if rb_is_red((*(*(*entry).parent).parent).right) != 0 {
                rb_flip_color((*(*entry).parent).parent);
                entry = (*(*entry).parent).parent;
            } else {
                if entry == (*(*entry).parent).right {
                    entry = (*entry).parent;
                    rb_rotate_left(tree, entry);
                }
                (*(*entry).parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                (*(*(*entry).parent).parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                rb_rotate_right(tree, (*(*entry).parent).parent);
            }
        } else if rb_is_red((*(*(*entry).parent).parent).left) != 0 {
            rb_flip_color((*(*entry).parent).parent);
            entry = (*(*entry).parent).parent;
        } else {
            if entry == (*(*entry).parent).left {
                entry = (*entry).parent;
                rb_rotate_right(tree, entry);
            }
            (*(*entry).parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
            (*(*(*entry).parent).parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
            rb_rotate_left(tree, (*(*entry).parent).parent);
        }
    }
    (*(*tree).root).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn rb_remove(mut tree: *mut rb_tree, mut entry: *mut rb_entry) {
    let mut iter: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    let mut child: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    let mut parent: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    let mut w: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    let mut need_fixup: ::core::ffi::c_int = 0;
    if !(*entry).right.is_null() && !(*entry).left.is_null() {
        iter = (*entry).right;
        while !(*iter).left.is_null() {
            iter = (*iter).left;
        }
    } else {
        iter = entry;
    }
    child = if !(*iter).left.is_null() { (*iter).left } else { (*iter).right };
    if (*iter).parent.is_null() {
        (*tree).root = child;
    } else if iter == (*(*iter).parent).left {
        (*(*iter).parent).left = child;
    } else {
        (*(*iter).parent).right = child;
    }
    if !child.is_null() {
        (*crate::required(child)).parent = (*iter).parent;
    }
    parent = (*iter).parent;
    need_fixup = (rb_is_red(iter) == 0) as ::core::ffi::c_int;
    if entry != iter {
        *iter = *entry;
        if (*iter).parent.is_null() {
            (*tree).root = iter;
        } else if entry == (*(*iter).parent).left {
            (*(*iter).parent).left = iter;
        } else {
            (*(*iter).parent).right = iter;
        }
        if !(*iter).right.is_null() {
            (*(*iter).right).parent = iter;
        }
        if !(*iter).left.is_null() {
            (*(*iter).left).parent = iter;
        }
        if parent == entry {
            parent = iter;
        }
    }
    if need_fixup != 0 {
        while !parent.is_null() && rb_is_red(child) == 0 {
            if child == (*parent).left {
                w = (*parent).right;
                if rb_is_red(w) != 0 {
                    (*w).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    (*parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                    rb_rotate_left(tree, parent);
                    w = (*parent).right;
                }
                if rb_is_red((*w).left) != 0 || rb_is_red((*w).right) != 0 {
                    if rb_is_red((*w).right) == 0 {
                        (*(*w).left).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                        (*w).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                        rb_rotate_right(tree, w);
                        w = (*parent).right;
                    }
                    (*w).flags = (*w).flags & !RB_FLAG_RED as ::core::ffi::c_uint
                        | (*parent).flags & RB_FLAG_RED as ::core::ffi::c_uint;
                    (*parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    if !(*w).right.is_null() {
                        (*(*w).right).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    }
                    rb_rotate_left(tree, parent);
                    child = ::core::ptr::null_mut::<rb_entry>();
                    break;
                }
            } else {
                w = (*parent).left;
                if rb_is_red(w) != 0 {
                    (*w).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    (*parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                    rb_rotate_right(tree, parent);
                    w = (*parent).left;
                }
                if rb_is_red((*w).left) != 0 || rb_is_red((*w).right) != 0 {
                    if rb_is_red((*w).left) == 0 {
                        (*(*w).right).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                        (*w).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                        rb_rotate_left(tree, w);
                        w = (*parent).left;
                    }
                    (*w).flags = (*w).flags & !RB_FLAG_RED as ::core::ffi::c_uint
                        | (*parent).flags & RB_FLAG_RED as ::core::ffi::c_uint;
                    (*parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    if !(*w).left.is_null() {
                        (*(*w).left).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                    }
                    rb_rotate_right(tree, parent);
                    child = ::core::ptr::null_mut::<rb_entry>();
                    break;
                }
            }
            (*w).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
            child = parent;
            parent = (*crate::required(child)).parent;
        }
        if !child.is_null() {
            (*crate::required(child)).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
        }
    }
    if !(*tree).root.is_null() {
        (*(*tree).root).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
    }
}
#[inline]
unsafe extern "C" fn preproc_get_top_file(
    mut ctx: *mut preproc_ctx,
) -> *mut preproc_file {
    if (*ctx).file_count == 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"preproc_get_top_file\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"ctx->file_count\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (*ctx)
        .file_stack
        .offset((*ctx).file_count.wrapping_sub(1 as size_t) as isize);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_free_macro(mut r#macro: *mut preproc_macro) {
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_free((*crate::required(r#macro)).name as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*crate::required(r#macro)).arg_count {
        vkd3d_free(*(*crate::required(r#macro)).arg_names.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    vkd3d_free((*crate::required(r#macro)).arg_names as *mut ::core::ffi::c_void);
    vkd3d_string_buffer_cleanup(&raw mut (*crate::required(r#macro)).body.text);
    vkd3d_free(r#macro as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn preproc_was_writing(mut ctx: *mut preproc_ctx) -> bool {
    let mut file: *const preproc_file = preproc_get_top_file(ctx);
    if (*file).if_count < 2 as size_t {
        return r#true != 0;
    }
    return (*(*file)
        .if_stack
        .offset((*file).if_count.wrapping_sub(2 as size_t) as isize))
        .current_true;
}
unsafe extern "C" fn preproc_push_if(
    mut ctx: *mut preproc_ctx,
    mut condition: bool,
) -> bool {
    let mut file: *mut preproc_file = preproc_get_top_file(ctx);
    let mut state: *mut preproc_if_state = ::core::ptr::null_mut::<preproc_if_state>();
    if !vkd3d_array_reserve(
        &raw mut (*file).if_stack as *mut *mut ::core::ffi::c_void,
        &raw mut (*file).if_stack_size,
        (*file).if_count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<preproc_if_state>(),
    ) {
        return r#false != 0;
    }
    let c2rust_fresh2 = (*file).if_count;
    (*file).if_count = (*file).if_count.wrapping_add(1);
    state = (*file).if_stack.offset(c2rust_fresh2 as isize);
    (*state).current_true = condition as ::core::ffi::c_int != 0
        && preproc_was_writing(ctx) as ::core::ffi::c_int != 0;
    (*state).seen_true = condition;
    (*state).seen_else = r#false != 0;
    return r#true != 0;
}
unsafe extern "C" fn default_open_include(
    mut filename: *const ::core::ffi::c_char,
    mut local: bool,
    mut parent_data: *const ::core::ffi::c_char,
    mut context: *mut ::core::ffi::c_void,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut res: vkd3d_result = vkd3d_result::VKD3D_OK;
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    f = fopen(filename, b"rb\0".as_ptr() as *const ::core::ffi::c_char) as *mut FILE;
    if f.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"default_open_include\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unable to open %s for reading.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debugstr_a(filename)) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR.0;
    }
    res = vkd3d_shader_code_from_file(out, f);
    fclose(f);
    return res.0;
}
unsafe extern "C" fn default_close_include(
    mut code: *const vkd3d_shader_code,
    mut context: *mut ::core::ffi::c_void,
) {
    vkd3d_free((*code).code as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_close_include(
    mut ctx: *mut preproc_ctx,
    mut code: *const vkd3d_shader_code,
) {
    let mut close_include: PFN_vkd3d_shader_close_include = (*(*ctx).preprocess_info)
        .pfn_close_include;
    if { close_include }.is_none() {
        close_include = Some(
            default_close_include
                as unsafe extern "C" fn(
                    *const vkd3d_shader_code,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ) as PFN_vkd3d_shader_close_include;
    }
    close_include
        .expect(
            "non-null function pointer",
        )(code, (*(*ctx).preprocess_info).include_context);
}
unsafe extern "C" fn get_parent_data(
    mut ctx: *mut preproc_ctx,
) -> *const ::core::ffi::c_void {
    if (*ctx).file_count == 1 as size_t {
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    return (*preproc_get_top_file(ctx)).code.code;
}
unsafe extern "C" fn free_parse_arg_names(mut args: *mut parse_arg_names) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*args).count {
        vkd3d_free(*(*args).args.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    vkd3d_free((*args).args as *mut ::core::ffi::c_void);
}
pub const YYSIZE_MAXIMUM: ::core::ffi::c_long = (if (9223372036854775807
    as ::core::ffi::c_long as ::core::ffi::c_ulong)
    < -1 as ::core::ffi::c_int as ::core::ffi::c_ulong
{
    9223372036854775807 as ::core::ffi::c_long as ::core::ffi::c_ulong
} else {
    -1 as ::core::ffi::c_int as ::core::ffi::c_ulong
}) as ::core::ffi::c_long;
pub const YYSTACK_ALLOC_MAXIMUM: ::core::ffi::c_long = YYSIZE_MAXIMUM;
pub const YYSTACK_GAP_MAXIMUM: ::core::ffi::c_long = ::core::mem::size_of::<yyalloc>()
    as ::core::ffi::c_long - 1 as ::core::ffi::c_long;
pub const YYFINAL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YYLAST: ::core::ffi::c_int = 167 as ::core::ffi::c_int;
pub const YYNTOKENS: ::core::ffi::c_int = 49 as ::core::ffi::c_int;
pub const YYMAXUTOK: ::core::ffi::c_int = 284 as ::core::ffi::c_int;
static mut yytranslate: [yytype_int8; 285] = [
    0 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    39 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    44 as yytype_int8,
    2 as yytype_int8,
    31 as yytype_int8,
    32 as yytype_int8,
    40 as yytype_int8,
    37 as yytype_int8,
    30 as yytype_int8,
    38 as yytype_int8,
    2 as yytype_int8,
    41 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    48 as yytype_int8,
    2 as yytype_int8,
    42 as yytype_int8,
    2 as yytype_int8,
    43 as yytype_int8,
    47 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    33 as yytype_int8,
    2 as yytype_int8,
    34 as yytype_int8,
    46 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    35 as yytype_int8,
    45 as yytype_int8,
    36 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    1 as yytype_int8,
    2 as yytype_int8,
    3 as yytype_int8,
    4 as yytype_int8,
    5 as yytype_int8,
    6 as yytype_int8,
    7 as yytype_int8,
    8 as yytype_int8,
    9 as yytype_int8,
    10 as yytype_int8,
    11 as yytype_int8,
    12 as yytype_int8,
    13 as yytype_int8,
    14 as yytype_int8,
    15 as yytype_int8,
    16 as yytype_int8,
    17 as yytype_int8,
    18 as yytype_int8,
    19 as yytype_int8,
    20 as yytype_int8,
    21 as yytype_int8,
    22 as yytype_int8,
    23 as yytype_int8,
    24 as yytype_int8,
    25 as yytype_int8,
    26 as yytype_int8,
    27 as yytype_int8,
    28 as yytype_int8,
    29 as yytype_int8,
];
static mut yytname: [*const ::core::ffi::c_char; 69] = [
    b"\"end of file\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"error\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"invalid token\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_HASHSTRING\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_IDENTIFIER\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_IDENTIFIER_PAREN\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_INTEGER\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_STRING\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_TEXT\0".as_ptr() as *const ::core::ffi::c_char,
    b"T_NEWLINE\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#define\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#error\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#elif\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#else\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#endif\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#if\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#ifdef\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#ifndef\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#include\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#line\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#pragma\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"#undef\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"##\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"<=\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\">=\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"==\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"!=\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"&&\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"||\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"\"defined\"\0".as_ptr() as *const ::core::ffi::c_char,
    b"','\0".as_ptr() as *const ::core::ffi::c_char,
    b"'('\0".as_ptr() as *const ::core::ffi::c_char,
    b"')'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'['\0".as_ptr() as *const ::core::ffi::c_char,
    b"']'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'{'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'}'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'+'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'-'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'!'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'*'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'/'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'<'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'>'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'&'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'|'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'^'\0".as_ptr() as *const ::core::ffi::c_char,
    b"'?'\0".as_ptr() as *const ::core::ffi::c_char,
    b"':'\0".as_ptr() as *const ::core::ffi::c_char,
    b"$accept\0".as_ptr() as *const ::core::ffi::c_char,
    b"shader_text\0".as_ptr() as *const ::core::ffi::c_char,
    b"identifier_list\0".as_ptr() as *const ::core::ffi::c_char,
    b"body_text\0".as_ptr() as *const ::core::ffi::c_char,
    b"body_token\0".as_ptr() as *const ::core::ffi::c_char,
    b"body_token_const\0".as_ptr() as *const ::core::ffi::c_char,
    b"directive\0".as_ptr() as *const ::core::ffi::c_char,
    b"primary_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"unary_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"mul_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"add_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"ineq_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"eq_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"bitand_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"bitxor_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"bitor_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"logicand_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"logicor_expr\0".as_ptr() as *const ::core::ffi::c_char,
    b"expr\0".as_ptr() as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
];
pub const YYPACT_NINF: ::core::ffi::c_int = -72 as ::core::ffi::c_int;
static mut yypact: [yytype_int16; 143] = [
    -72 as yytype_int16,
    98 as yytype_int16,
    -72 as yytype_int16,
    55 as yytype_int16,
    8 as yytype_int16,
    91 as yytype_int16,
    -1 as yytype_int16,
    44 as yytype_int16,
    91 as yytype_int16,
    53 as yytype_int16,
    59 as yytype_int16,
    95 as yytype_int16,
    60 as yytype_int16,
    100 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    90 as yytype_int16,
    117 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    92 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    21 as yytype_int16,
    27 as yytype_int16,
    82 as yytype_int16,
    108 as yytype_int16,
    96 as yytype_int16,
    93 as yytype_int16,
    97 as yytype_int16,
    114 as yytype_int16,
    115 as yytype_int16,
    0 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    1 as yytype_int16,
    135 as yytype_int16,
    136 as yytype_int16,
    137 as yytype_int16,
    9 as yytype_int16,
    138 as yytype_int16,
    -2 as yytype_int16,
    144 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    145 as yytype_int16,
    71 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    91 as yytype_int16,
    -72 as yytype_int16,
    91 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    141 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    26 as yytype_int16,
    119 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    21 as yytype_int16,
    21 as yytype_int16,
    27 as yytype_int16,
    27 as yytype_int16,
    27 as yytype_int16,
    27 as yytype_int16,
    82 as yytype_int16,
    82 as yytype_int16,
    108 as yytype_int16,
    96 as yytype_int16,
    93 as yytype_int16,
    97 as yytype_int16,
    114 as yytype_int16,
    79 as yytype_int16,
    -72 as yytype_int16,
    148 as yytype_int16,
    -72 as yytype_int16,
    -72 as yytype_int16,
    91 as yytype_int16,
    -72 as yytype_int16,
    46 as yytype_int16,
    115 as yytype_int16,
    -72 as yytype_int16,
];
static mut yydefact: [yytype_int8; 143] = [
    2 as yytype_int8,
    0 as yytype_int8,
    1 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    3 as yytype_int8,
    6 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    50 as yytype_int8,
    56 as yytype_int8,
    55 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    60 as yytype_int8,
    64 as yytype_int8,
    67 as yytype_int8,
    70 as yytype_int8,
    75 as yytype_int8,
    78 as yytype_int8,
    80 as yytype_int8,
    82 as yytype_int8,
    84 as yytype_int8,
    86 as yytype_int8,
    88 as yytype_int8,
    0 as yytype_int8,
    48 as yytype_int8,
    49 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    51 as yytype_int8,
    57 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    61 as yytype_int8,
    62 as yytype_int8,
    63 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    47 as yytype_int8,
    0 as yytype_int8,
    44 as yytype_int8,
    45 as yytype_int8,
    46 as yytype_int8,
    52 as yytype_int8,
    0 as yytype_int8,
    53 as yytype_int8,
    43 as yytype_int8,
    9 as yytype_int8,
    10 as yytype_int8,
    11 as yytype_int8,
    12 as yytype_int8,
    13 as yytype_int8,
    41 as yytype_int8,
    33 as yytype_int8,
    34 as yytype_int8,
    35 as yytype_int8,
    36 as yytype_int8,
    37 as yytype_int8,
    38 as yytype_int8,
    39 as yytype_int8,
    40 as yytype_int8,
    20 as yytype_int8,
    14 as yytype_int8,
    15 as yytype_int8,
    16 as yytype_int8,
    17 as yytype_int8,
    18 as yytype_int8,
    19 as yytype_int8,
    21 as yytype_int8,
    22 as yytype_int8,
    23 as yytype_int8,
    24 as yytype_int8,
    25 as yytype_int8,
    26 as yytype_int8,
    27 as yytype_int8,
    28 as yytype_int8,
    29 as yytype_int8,
    30 as yytype_int8,
    31 as yytype_int8,
    32 as yytype_int8,
    7 as yytype_int8,
    8 as yytype_int8,
    4 as yytype_int8,
    0 as yytype_int8,
    0 as yytype_int8,
    59 as yytype_int8,
    65 as yytype_int8,
    66 as yytype_int8,
    68 as yytype_int8,
    69 as yytype_int8,
    73 as yytype_int8,
    74 as yytype_int8,
    71 as yytype_int8,
    72 as yytype_int8,
    76 as yytype_int8,
    77 as yytype_int8,
    79 as yytype_int8,
    81 as yytype_int8,
    83 as yytype_int8,
    85 as yytype_int8,
    87 as yytype_int8,
    0 as yytype_int8,
    54 as yytype_int8,
    0 as yytype_int8,
    6 as yytype_int8,
    58 as yytype_int8,
    0 as yytype_int8,
    5 as yytype_int8,
    0 as yytype_int8,
    89 as yytype_int8,
    42 as yytype_int8,
];
static mut yypgoto: [yytype_int8; 19] = [
    -72 as yytype_int8,
    -72 as yytype_int8,
    -72 as yytype_int8,
    17 as yytype_int8,
    -72 as yytype_int8,
    -72 as yytype_int8,
    -72 as yytype_int8,
    -72 as yytype_int8,
    76 as yytype_int8,
    78 as yytype_int8,
    -48 as yytype_int8,
    74 as yytype_int8,
    89 as yytype_int8,
    94 as yytype_int8,
    88 as yytype_int8,
    99 as yytype_int8,
    87 as yytype_int8,
    -71 as yytype_int8,
    -3 as yytype_int8,
];
static mut yydefgoto: [yytype_int8; 19] = [
    0 as yytype_int8,
    1 as yytype_int8,
    115 as yytype_int8,
    46 as yytype_int8,
    112 as yytype_int8,
    113 as yytype_int8,
    14 as yytype_int8,
    26 as yytype_int8,
    27 as yytype_int8,
    28 as yytype_int8,
    29 as yytype_int8,
    30 as yytype_int8,
    31 as yytype_int8,
    32 as yytype_int8,
    33 as yytype_int8,
    34 as yytype_int8,
    35 as yytype_int8,
    36 as yytype_int8,
    37 as yytype_int8,
];
static mut yytable: [yytype_uint8; 168] = [
    133 as yytype_uint8,
    79 as yytype_uint8,
    80 as yytype_uint8,
    81 as yytype_uint8,
    82 as yytype_uint8,
    40 as yytype_uint8,
    83 as yytype_uint8,
    84 as yytype_uint8,
    38 as yytype_uint8,
    70 as yytype_uint8,
    72 as yytype_uint8,
    122 as yytype_uint8,
    123 as yytype_uint8,
    124 as yytype_uint8,
    125 as yytype_uint8,
    17 as yytype_uint8,
    76 as yytype_uint8,
    18 as yytype_uint8,
    77 as yytype_uint8,
    51 as yytype_uint8,
    85 as yytype_uint8,
    86 as yytype_uint8,
    87 as yytype_uint8,
    88 as yytype_uint8,
    89 as yytype_uint8,
    90 as yytype_uint8,
    91 as yytype_uint8,
    92 as yytype_uint8,
    93 as yytype_uint8,
    94 as yytype_uint8,
    95 as yytype_uint8,
    96 as yytype_uint8,
    97 as yytype_uint8,
    98 as yytype_uint8,
    99 as yytype_uint8,
    100 as yytype_uint8,
    101 as yytype_uint8,
    102 as yytype_uint8,
    103 as yytype_uint8,
    104 as yytype_uint8,
    105 as yytype_uint8,
    106 as yytype_uint8,
    107 as yytype_uint8,
    108 as yytype_uint8,
    109 as yytype_uint8,
    110 as yytype_uint8,
    111 as yytype_uint8,
    71 as yytype_uint8,
    71 as yytype_uint8,
    79 as yytype_uint8,
    80 as yytype_uint8,
    81 as yytype_uint8,
    82 as yytype_uint8,
    39 as yytype_uint8,
    83 as yytype_uint8,
    142 as yytype_uint8,
    135 as yytype_uint8,
    41 as yytype_uint8,
    136 as yytype_uint8,
    15 as yytype_uint8,
    16 as yytype_uint8,
    55 as yytype_uint8,
    56 as yytype_uint8,
    42 as yytype_uint8,
    57 as yytype_uint8,
    58 as yytype_uint8,
    44 as yytype_uint8,
    141 as yytype_uint8,
    85 as yytype_uint8,
    86 as yytype_uint8,
    87 as yytype_uint8,
    88 as yytype_uint8,
    89 as yytype_uint8,
    90 as yytype_uint8,
    91 as yytype_uint8,
    92 as yytype_uint8,
    93 as yytype_uint8,
    94 as yytype_uint8,
    95 as yytype_uint8,
    96 as yytype_uint8,
    97 as yytype_uint8,
    98 as yytype_uint8,
    99 as yytype_uint8,
    100 as yytype_uint8,
    101 as yytype_uint8,
    102 as yytype_uint8,
    103 as yytype_uint8,
    104 as yytype_uint8,
    105 as yytype_uint8,
    106 as yytype_uint8,
    107 as yytype_uint8,
    108 as yytype_uint8,
    109 as yytype_uint8,
    110 as yytype_uint8,
    111 as yytype_uint8,
    19 as yytype_uint8,
    49 as yytype_uint8,
    20 as yytype_uint8,
    2 as yytype_uint8,
    52 as yytype_uint8,
    53 as yytype_uint8,
    54 as yytype_uint8,
    43 as yytype_uint8,
    117 as yytype_uint8,
    45 as yytype_uint8,
    59 as yytype_uint8,
    60 as yytype_uint8,
    69 as yytype_uint8,
    3 as yytype_uint8,
    4 as yytype_uint8,
    5 as yytype_uint8,
    6 as yytype_uint8,
    7 as yytype_uint8,
    8 as yytype_uint8,
    9 as yytype_uint8,
    10 as yytype_uint8,
    11 as yytype_uint8,
    12 as yytype_uint8,
    71 as yytype_uint8,
    13 as yytype_uint8,
    21 as yytype_uint8,
    47 as yytype_uint8,
    22 as yytype_uint8,
    50 as yytype_uint8,
    61 as yytype_uint8,
    62 as yytype_uint8,
    48 as yytype_uint8,
    138 as yytype_uint8,
    23 as yytype_uint8,
    24 as yytype_uint8,
    25 as yytype_uint8,
    118 as yytype_uint8,
    119 as yytype_uint8,
    63 as yytype_uint8,
    64 as yytype_uint8,
    120 as yytype_uint8,
    121 as yytype_uint8,
    126 as yytype_uint8,
    127 as yytype_uint8,
    66 as yytype_uint8,
    65 as yytype_uint8,
    68 as yytype_uint8,
    67 as yytype_uint8,
    69 as yytype_uint8,
    73 as yytype_uint8,
    74 as yytype_uint8,
    75 as yytype_uint8,
    78 as yytype_uint8,
    114 as yytype_uint8,
    116 as yytype_uint8,
    134 as yytype_uint8,
    137 as yytype_uint8,
    139 as yytype_uint8,
    140 as yytype_uint8,
    128 as yytype_uint8,
    130 as yytype_uint8,
    132 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    129 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    0 as yytype_uint8,
    131 as yytype_uint8,
];
static mut yycheck: [yytype_int16; 168] = [
    71 as yytype_int16,
    3 as yytype_int16,
    4 as yytype_int16,
    5 as yytype_int16,
    6 as yytype_int16,
    8 as yytype_int16,
    8 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    59 as yytype_int16,
    60 as yytype_int16,
    61 as yytype_int16,
    62 as yytype_int16,
    7 as yytype_int16,
    7 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    22 as yytype_int16,
    22 as yytype_int16,
    23 as yytype_int16,
    24 as yytype_int16,
    25 as yytype_int16,
    26 as yytype_int16,
    27 as yytype_int16,
    28 as yytype_int16,
    29 as yytype_int16,
    30 as yytype_int16,
    31 as yytype_int16,
    32 as yytype_int16,
    33 as yytype_int16,
    34 as yytype_int16,
    35 as yytype_int16,
    36 as yytype_int16,
    37 as yytype_int16,
    38 as yytype_int16,
    39 as yytype_int16,
    40 as yytype_int16,
    41 as yytype_int16,
    42 as yytype_int16,
    43 as yytype_int16,
    44 as yytype_int16,
    45 as yytype_int16,
    46 as yytype_int16,
    47 as yytype_int16,
    48 as yytype_int16,
    47 as yytype_int16,
    47 as yytype_int16,
    3 as yytype_int16,
    4 as yytype_int16,
    5 as yytype_int16,
    6 as yytype_int16,
    9 as yytype_int16,
    8 as yytype_int16,
    9 as yytype_int16,
    30 as yytype_int16,
    4 as yytype_int16,
    32 as yytype_int16,
    4 as yytype_int16,
    5 as yytype_int16,
    40 as yytype_int16,
    41 as yytype_int16,
    4 as yytype_int16,
    37 as yytype_int16,
    38 as yytype_int16,
    6 as yytype_int16,
    138 as yytype_int16,
    22 as yytype_int16,
    23 as yytype_int16,
    24 as yytype_int16,
    25 as yytype_int16,
    26 as yytype_int16,
    27 as yytype_int16,
    28 as yytype_int16,
    29 as yytype_int16,
    30 as yytype_int16,
    31 as yytype_int16,
    32 as yytype_int16,
    33 as yytype_int16,
    34 as yytype_int16,
    35 as yytype_int16,
    36 as yytype_int16,
    37 as yytype_int16,
    38 as yytype_int16,
    39 as yytype_int16,
    40 as yytype_int16,
    41 as yytype_int16,
    42 as yytype_int16,
    43 as yytype_int16,
    44 as yytype_int16,
    45 as yytype_int16,
    46 as yytype_int16,
    47 as yytype_int16,
    48 as yytype_int16,
    4 as yytype_int16,
    4 as yytype_int16,
    6 as yytype_int16,
    0 as yytype_int16,
    23 as yytype_int16,
    24 as yytype_int16,
    25 as yytype_int16,
    7 as yytype_int16,
    32 as yytype_int16,
    4 as yytype_int16,
    23 as yytype_int16,
    24 as yytype_int16,
    28 as yytype_int16,
    10 as yytype_int16,
    11 as yytype_int16,
    12 as yytype_int16,
    13 as yytype_int16,
    14 as yytype_int16,
    15 as yytype_int16,
    16 as yytype_int16,
    17 as yytype_int16,
    18 as yytype_int16,
    19 as yytype_int16,
    47 as yytype_int16,
    21 as yytype_int16,
    29 as yytype_int16,
    31 as yytype_int16,
    31 as yytype_int16,
    31 as yytype_int16,
    42 as yytype_int16,
    43 as yytype_int16,
    9 as yytype_int16,
    48 as yytype_int16,
    37 as yytype_int16,
    38 as yytype_int16,
    39 as yytype_int16,
    55 as yytype_int16,
    56 as yytype_int16,
    25 as yytype_int16,
    26 as yytype_int16,
    57 as yytype_int16,
    58 as yytype_int16,
    63 as yytype_int16,
    64 as yytype_int16,
    46 as yytype_int16,
    44 as yytype_int16,
    27 as yytype_int16,
    45 as yytype_int16,
    28 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    9 as yytype_int16,
    4 as yytype_int16,
    4 as yytype_int16,
    9 as yytype_int16,
    32 as yytype_int16,
    4 as yytype_int16,
    136 as yytype_int16,
    65 as yytype_int16,
    67 as yytype_int16,
    69 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    66 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    -1 as yytype_int16,
    68 as yytype_int16,
];
static mut yystos: [yytype_int8; 143] = [
    0 as yytype_int8,
    50 as yytype_int8,
    0 as yytype_int8,
    10 as yytype_int8,
    11 as yytype_int8,
    12 as yytype_int8,
    13 as yytype_int8,
    14 as yytype_int8,
    15 as yytype_int8,
    16 as yytype_int8,
    17 as yytype_int8,
    18 as yytype_int8,
    19 as yytype_int8,
    21 as yytype_int8,
    55 as yytype_int8,
    4 as yytype_int8,
    5 as yytype_int8,
    7 as yytype_int8,
    9 as yytype_int8,
    4 as yytype_int8,
    6 as yytype_int8,
    29 as yytype_int8,
    31 as yytype_int8,
    37 as yytype_int8,
    38 as yytype_int8,
    39 as yytype_int8,
    56 as yytype_int8,
    57 as yytype_int8,
    58 as yytype_int8,
    59 as yytype_int8,
    60 as yytype_int8,
    61 as yytype_int8,
    62 as yytype_int8,
    63 as yytype_int8,
    64 as yytype_int8,
    65 as yytype_int8,
    66 as yytype_int8,
    67 as yytype_int8,
    9 as yytype_int8,
    9 as yytype_int8,
    67 as yytype_int8,
    4 as yytype_int8,
    4 as yytype_int8,
    7 as yytype_int8,
    6 as yytype_int8,
    4 as yytype_int8,
    52 as yytype_int8,
    31 as yytype_int8,
    9 as yytype_int8,
    4 as yytype_int8,
    31 as yytype_int8,
    67 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    40 as yytype_int8,
    41 as yytype_int8,
    37 as yytype_int8,
    38 as yytype_int8,
    23 as yytype_int8,
    24 as yytype_int8,
    42 as yytype_int8,
    43 as yytype_int8,
    25 as yytype_int8,
    26 as yytype_int8,
    44 as yytype_int8,
    46 as yytype_int8,
    45 as yytype_int8,
    27 as yytype_int8,
    28 as yytype_int8,
    9 as yytype_int8,
    47 as yytype_int8,
    9 as yytype_int8,
    9 as yytype_int8,
    9 as yytype_int8,
    9 as yytype_int8,
    7 as yytype_int8,
    9 as yytype_int8,
    9 as yytype_int8,
    3 as yytype_int8,
    4 as yytype_int8,
    5 as yytype_int8,
    6 as yytype_int8,
    8 as yytype_int8,
    9 as yytype_int8,
    22 as yytype_int8,
    23 as yytype_int8,
    24 as yytype_int8,
    25 as yytype_int8,
    26 as yytype_int8,
    27 as yytype_int8,
    28 as yytype_int8,
    29 as yytype_int8,
    30 as yytype_int8,
    31 as yytype_int8,
    32 as yytype_int8,
    33 as yytype_int8,
    34 as yytype_int8,
    35 as yytype_int8,
    36 as yytype_int8,
    37 as yytype_int8,
    38 as yytype_int8,
    39 as yytype_int8,
    40 as yytype_int8,
    41 as yytype_int8,
    42 as yytype_int8,
    43 as yytype_int8,
    44 as yytype_int8,
    45 as yytype_int8,
    46 as yytype_int8,
    47 as yytype_int8,
    48 as yytype_int8,
    53 as yytype_int8,
    54 as yytype_int8,
    4 as yytype_int8,
    51 as yytype_int8,
    4 as yytype_int8,
    32 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    58 as yytype_int8,
    58 as yytype_int8,
    59 as yytype_int8,
    59 as yytype_int8,
    59 as yytype_int8,
    59 as yytype_int8,
    60 as yytype_int8,
    60 as yytype_int8,
    61 as yytype_int8,
    62 as yytype_int8,
    63 as yytype_int8,
    64 as yytype_int8,
    65 as yytype_int8,
    66 as yytype_int8,
    9 as yytype_int8,
    30 as yytype_int8,
    32 as yytype_int8,
    32 as yytype_int8,
    48 as yytype_int8,
    4 as yytype_int8,
    52 as yytype_int8,
    66 as yytype_int8,
    9 as yytype_int8,
];
static mut yyr1: [yytype_int8; 90] = [
    0 as yytype_int8,
    49 as yytype_int8,
    50 as yytype_int8,
    50 as yytype_int8,
    51 as yytype_int8,
    51 as yytype_int8,
    52 as yytype_int8,
    52 as yytype_int8,
    52 as yytype_int8,
    53 as yytype_int8,
    53 as yytype_int8,
    53 as yytype_int8,
    53 as yytype_int8,
    53 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    54 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    55 as yytype_int8,
    56 as yytype_int8,
    56 as yytype_int8,
    56 as yytype_int8,
    56 as yytype_int8,
    56 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    57 as yytype_int8,
    58 as yytype_int8,
    58 as yytype_int8,
    58 as yytype_int8,
    59 as yytype_int8,
    59 as yytype_int8,
    59 as yytype_int8,
    60 as yytype_int8,
    60 as yytype_int8,
    60 as yytype_int8,
    60 as yytype_int8,
    60 as yytype_int8,
    61 as yytype_int8,
    61 as yytype_int8,
    61 as yytype_int8,
    62 as yytype_int8,
    62 as yytype_int8,
    63 as yytype_int8,
    63 as yytype_int8,
    64 as yytype_int8,
    64 as yytype_int8,
    65 as yytype_int8,
    65 as yytype_int8,
    66 as yytype_int8,
    66 as yytype_int8,
    67 as yytype_int8,
    67 as yytype_int8,
];
static mut yyr2: [yytype_int8; 90] = [
    0 as yytype_int8,
    2 as yytype_int8,
    0 as yytype_int8,
    2 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    0 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    4 as yytype_int8,
    7 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    4 as yytype_int8,
    1 as yytype_int8,
    1 as yytype_int8,
    2 as yytype_int8,
    4 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    2 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    3 as yytype_int8,
    1 as yytype_int8,
    5 as yytype_int8,
];
pub const YYINITDEPTH: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const YYMAXDEPTH: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
unsafe extern "C" fn yypcontext_expected_tokens(
    mut yyctx: *const yypcontext_t,
    mut yyarg: *mut yysymbol_kind_t,
    mut yyargn: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut yycount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yyn: ::core::ffi::c_int = yypact[*(*yyctx).yyssp as ::core::ffi::c_int
        as usize] as ::core::ffi::c_int;
    if !(yyn == YYPACT_NINF) {
        let mut yyxbegin: ::core::ffi::c_int = if yyn < 0 as ::core::ffi::c_int {
            -yyn
        } else {
            0 as ::core::ffi::c_int
        };
        let mut yychecklim: ::core::ffi::c_int = YYLAST - yyn + 1 as ::core::ffi::c_int;
        let mut yyxend: ::core::ffi::c_int = if yychecklim < YYNTOKENS {
            yychecklim
        } else {
            YYNTOKENS
        };
        let mut yyx: ::core::ffi::c_int = 0;
        yyx = yyxbegin;
        while yyx < yyxend {
            if yycheck[(yyx + yyn) as usize] as ::core::ffi::c_int == yyx
                && yyx != yysymbol_kind_t::YYSYMBOL_YYerror.0 && true
            {
                if yyarg.is_null() {
                    yycount += 1;
                } else if yycount == yyargn {
                    return 0 as ::core::ffi::c_int
                } else {
                    let c2rust_fresh1 = yycount;
                    yycount += 1;
                    *yyarg.offset(c2rust_fresh1 as isize) = yysymbol_kind_t(yyx);
                }
            }
            yyx += 1;
        }
    }
    if !yyarg.is_null() && yycount == 0 as ::core::ffi::c_int
        && (0 as ::core::ffi::c_int) < yyargn
    {
        *yyarg.offset(0isize) = yysymbol_kind_t::YYSYMBOL_YYEMPTY;
    }
    return yycount;
}
unsafe extern "C" fn yytnamerr(
    mut yyres: *mut ::core::ffi::c_char,
    mut yystr: *const ::core::ffi::c_char,
) -> ::core::ffi::c_long {
    's_71: {
        if *crate::required(yystr) as ::core::ffi::c_int == '"' as ::core::ffi::c_int {
            let mut yyn: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
            let mut yyp: *const ::core::ffi::c_char = yystr;
            loop {
                yyp = yyp.offset(1);
                match *yyp as ::core::ffi::c_int {
                    39 | 44 => {
                        break 's_71;
                    }
                    92 => {
                        yyp = yyp.offset(1);
                        if *yyp as ::core::ffi::c_int != '\\' as ::core::ffi::c_int {
                            break 's_71;
                        }
                    }
                    34 => {
                        if !yyres.is_null() {
                            *yyres.offset(yyn as isize) = '\0' as ::core::ffi::c_char;
                        }
                        return yyn;
                    }
                    _ => {}
                }
                if !yyres.is_null() {
                    *yyres.offset(yyn as isize) = *yyp;
                }
                yyn += 1;
            }
        }
    }
    if !yyres.is_null() {
        return stpcpy(yyres, yystr).offset_from(yyres) as ::core::ffi::c_long
    } else {
        return strlen(yystr) as ::core::ffi::c_long
    };
}
unsafe extern "C" fn yy_syntax_error_arguments(
    mut yyctx: *const yypcontext_t,
    mut yyarg: *mut yysymbol_kind_t,
    mut yyargn: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut yycount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*yyctx).yytoken.0 != yysymbol_kind_t::YYSYMBOL_YYEMPTY.0 {
        let mut yyn: ::core::ffi::c_int = 0;
        if !yyarg.is_null() {
            *yyarg.offset(yycount as isize) = (*yyctx).yytoken;
        }
        yycount += 1;
        yyn = yypcontext_expected_tokens(
            yyctx,
            if !yyarg.is_null() {
                yyarg.offset(1 as ::core::ffi::c_int as isize)
            } else {
                yyarg
            },
            yyargn - 1 as ::core::ffi::c_int,
        );
        if yyn == C2Rust_Unnamed_1::YYENOMEM.0 {
            return C2Rust_Unnamed_1::YYENOMEM.0
        } else {
            yycount += yyn;
        }
    }
    return yycount;
}
unsafe extern "C" fn yysyntax_error(
    mut yymsg_alloc: *mut ::core::ffi::c_long,
    mut yymsg: *mut *mut ::core::ffi::c_char,
    mut yyctx: *const yypcontext_t,
) -> ::core::ffi::c_int {
    let mut yyformat: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut yyarg: [yysymbol_kind_t; 5] = [yysymbol_kind_t::YYSYMBOL_YYEOF; 5];
    let mut yysize: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut yycount: ::core::ffi::c_int = yy_syntax_error_arguments(
        yyctx,
        &raw mut yyarg as *mut yysymbol_kind_t,
        C2Rust_Unnamed_0::YYARGS_MAX.0 as ::core::ffi::c_int,
    );
    if yycount == C2Rust_Unnamed_1::YYENOMEM.0 {
        return C2Rust_Unnamed_1::YYENOMEM.0;
    }
    match yycount {
        1 => {
            yyformat = b"syntax error, unexpected %s\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        2 => {
            yyformat = b"syntax error, unexpected %s, expecting %s\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        3 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        4 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s or %s\0"
                .as_ptr() as *const ::core::ffi::c_char;
        }
        5 => {
            yyformat = b"syntax error, unexpected %s, expecting %s or %s or %s or %s\0"
                .as_ptr() as *const ::core::ffi::c_char;
        }
        0 | _ => {
            yyformat = b"syntax error\0".as_ptr() as *const ::core::ffi::c_char;
        }
    }
    yysize = strlen(yyformat) as ::core::ffi::c_long
        - (2 as ::core::ffi::c_int * yycount) as ::core::ffi::c_long
        + 1 as ::core::ffi::c_long;
    let mut yyi: ::core::ffi::c_int = 0;
    yyi = 0 as ::core::ffi::c_int;
    while yyi < yycount {
        let mut yysize1: ::core::ffi::c_long = yysize
            + yytnamerr(
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                yytname[yyarg[yyi as usize].0 as usize],
            );
        if yysize <= yysize1 && yysize1 <= YYSTACK_ALLOC_MAXIMUM {
            yysize = yysize1;
        } else {
            return C2Rust_Unnamed_1::YYENOMEM.0
        }
        yyi += 1;
    }
    if *yymsg_alloc < yysize {
        *yymsg_alloc = 2 as ::core::ffi::c_long * yysize;
        if !(yysize <= *yymsg_alloc && *yymsg_alloc <= YYSTACK_ALLOC_MAXIMUM) {
            *yymsg_alloc = YYSTACK_ALLOC_MAXIMUM;
        }
        return -1 as ::core::ffi::c_int;
    }
    let mut yyp: *mut ::core::ffi::c_char = *yymsg;
    let mut yyi_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        *yyp = *yyformat;
        if *yyp as ::core::ffi::c_int == '\0' as ::core::ffi::c_int {
            break;
        }
        if *yyp as ::core::ffi::c_int == '%' as ::core::ffi::c_int
            && *yyformat.offset(1isize) as ::core::ffi::c_int
                == 's' as ::core::ffi::c_int && yyi_0 < yycount
        {
            let c2rust_fresh0 = yyi_0;
            yyi_0 += 1;
            yyp = yyp
                .offset(
                    yytnamerr(yyp, yytname[yyarg[c2rust_fresh0 as usize].0 as usize])
                        as isize,
                );
            yyformat = yyformat.offset(2 as ::core::ffi::c_int as isize);
        } else {
            yyp = yyp.offset(1);
            yyformat = yyformat.offset(1);
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn yydestruct(
    mut yymsg: *const ::core::ffi::c_char,
    mut yykind: yysymbol_kind_t,
    mut yyvaluep: *mut PREPROC_YYSTYPE,
    mut yylocationp: *mut vkd3d_shader_location,
    mut scanner: *mut ::core::ffi::c_void,
    mut ctx: *mut preproc_ctx,
) {
    if yymsg.is_null() {
        yymsg = b"Deleting\0".as_ptr() as *const ::core::ffi::c_char;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyparse(
    mut scanner: *mut ::core::ffi::c_void,
    mut ctx: *mut preproc_ctx,
) -> ::core::ffi::c_int {
    let mut yychar: ::core::ffi::c_int = 0;
    static mut yyval_default: PREPROC_YYSTYPE = PREPROC_YYSTYPE {
        string: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut yylval: PREPROC_YYSTYPE = yyval_default;
    static mut yyloc_default: vkd3d_shader_location = vkd3d_shader_location {
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    };
    let mut yylloc: vkd3d_shader_location = yyloc_default;
    let mut preproc_yynerrs: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystate: yy_state_fast_t = 0 as yy_state_fast_t;
    let mut yyerrstatus: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut yystacksize: ::core::ffi::c_long = YYINITDEPTH as ::core::ffi::c_long;
    let mut yyssa: [yy_state_t; 200] = [0; 200];
    let mut yyss: *mut yy_state_t = &raw mut yyssa as *mut yy_state_t;
    let mut yyssp: *mut yy_state_t = yyss;
    let mut yyvsa: [PREPROC_YYSTYPE; 200] = [PREPROC_YYSTYPE {
        string: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    }; 200];
    let mut yyvs: *mut PREPROC_YYSTYPE = &raw mut yyvsa as *mut PREPROC_YYSTYPE;
    let mut yyvsp: *mut PREPROC_YYSTYPE = yyvs;
    let mut yylsa: [vkd3d_shader_location; 200] = [vkd3d_shader_location {
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    }; 200];
    let mut yyls: *mut vkd3d_shader_location = &raw mut yylsa
        as *mut vkd3d_shader_location;
    let mut yylsp: *mut vkd3d_shader_location = yyls;
    let mut yyn: ::core::ffi::c_int = 0;
    let mut yyresult: ::core::ffi::c_int = 0;
    let mut yytoken: yysymbol_kind_t = yysymbol_kind_t::YYSYMBOL_YYEMPTY;
    let mut yyval: PREPROC_YYSTYPE = PREPROC_YYSTYPE {
        string: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    };
    let mut yyloc: vkd3d_shader_location = vkd3d_shader_location {
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    };
    let mut yyerror_range: [vkd3d_shader_location; 3] = [vkd3d_shader_location {
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    }; 3];
    let mut yymsgbuf: [::core::ffi::c_char; 128] = [0; 128];
    let mut yymsg: *mut ::core::ffi::c_char = &raw mut yymsgbuf
        as *mut ::core::ffi::c_char;
    let mut yymsg_alloc: ::core::ffi::c_long = ::core::mem::size_of::<
        [::core::ffi::c_char; 128],
    >() as ::core::ffi::c_long;
    let mut yylen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    yychar = preproc_yytokentype::PREPROC_YYEMPTY.0;
    *yylsp.offset(0isize) = yylloc;
    '_yyreturnlab: {
        '_yyabortlab: {
            '_yyexhaustedlab: loop {
                (false
                    && (0 as ::core::ffi::c_int <= yystate
                        && yystate < 143 as ::core::ffi::c_int)) as ::core::ffi::c_int;
                *yyssp = yystate as yy_state_t;
                if yyss
                    .offset(yystacksize as isize)
                    .offset(-(1 as ::core::ffi::c_int as isize)) <= yyssp
                {
                    let mut yysize: ::core::ffi::c_long = yyssp.offset_from(yyss)
                        as ::core::ffi::c_long + 1 as ::core::ffi::c_long;
                    if YYMAXDEPTH as ::core::ffi::c_long <= yystacksize {
                        break;
                    }
                    yystacksize *= 2 as ::core::ffi::c_long;
                    if (YYMAXDEPTH as ::core::ffi::c_long) < yystacksize {
                        yystacksize = YYMAXDEPTH as ::core::ffi::c_long;
                    }
                    let mut yyss1: *mut yy_state_t = yyss;
                    let mut yyptr: *mut yyalloc = malloc(
                        (yystacksize
                            * (::core::mem::size_of::<yy_state_t>()
                                as ::core::ffi::c_long
                                + ::core::mem::size_of::<PREPROC_YYSTYPE>()
                                    as ::core::ffi::c_long
                                + ::core::mem::size_of::<vkd3d_shader_location>()
                                    as ::core::ffi::c_long)
                            + 2 as ::core::ffi::c_long
                                * (::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long
                                    - 1 as ::core::ffi::c_long)) as size_t,
                    ) as *mut yyalloc;
                    if yyptr.is_null() {
                        break;
                    }
                    let mut yynewbytes: ::core::ffi::c_long = 0;
                    ::libc::memcpy(
                        &raw mut (*yyptr).yyss_alloc as *mut ::core::ffi::c_void,
                        yyss as *const ::core::ffi::c_void,
                        (yysize as usize)
                            .wrapping_mul(::core::mem::size_of::<yy_state_t>())
                            as ::libc::size_t,
                    );
                    yyss = &raw mut (*yyptr).yyss_alloc;
                    yynewbytes = yystacksize
                        * ::core::mem::size_of::<yy_state_t>() as ::core::ffi::c_long
                        + YYSTACK_GAP_MAXIMUM;
                    yyptr = yyptr
                        .offset(
                            (yynewbytes
                                / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long)
                                as isize,
                        );
                    let mut yynewbytes_0: ::core::ffi::c_long = 0;
                    ::libc::memcpy(
                        &raw mut (*yyptr).yyvs_alloc as *mut ::core::ffi::c_void,
                        yyvs as *const ::core::ffi::c_void,
                        (yysize as usize)
                            .wrapping_mul(::core::mem::size_of::<PREPROC_YYSTYPE>())
                            as ::libc::size_t,
                    );
                    yyvs = &raw mut (*yyptr).yyvs_alloc;
                    yynewbytes_0 = yystacksize
                        * ::core::mem::size_of::<PREPROC_YYSTYPE>()
                            as ::core::ffi::c_long + YYSTACK_GAP_MAXIMUM;
                    yyptr = yyptr
                        .offset(
                            (yynewbytes_0
                                / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long)
                                as isize,
                        );
                    let mut yynewbytes_1: ::core::ffi::c_long = 0;
                    ::libc::memcpy(
                        &raw mut (*yyptr).yyls_alloc as *mut ::core::ffi::c_void,
                        yyls as *const ::core::ffi::c_void,
                        (yysize as usize)
                            .wrapping_mul(
                                ::core::mem::size_of::<vkd3d_shader_location>(),
                            ) as ::libc::size_t,
                    );
                    yyls = &raw mut (*yyptr).yyls_alloc;
                    yynewbytes_1 = yystacksize
                        * ::core::mem::size_of::<vkd3d_shader_location>()
                            as ::core::ffi::c_long + YYSTACK_GAP_MAXIMUM;
                    yyptr = yyptr
                        .offset(
                            (yynewbytes_1
                                / ::core::mem::size_of::<yyalloc>() as ::core::ffi::c_long)
                                as isize,
                        );
                    if yyss1 != &raw mut yyssa as *mut yy_state_t {
                        free(yyss1 as *mut ::core::ffi::c_void);
                    }
                    yyssp = yyss
                        .offset(yysize as isize)
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    yyvsp = yyvs
                        .offset(yysize as isize)
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    yylsp = yyls
                        .offset(yysize as isize)
                        .offset(-(1 as ::core::ffi::c_int as isize));
                    if yyss
                        .offset(yystacksize as isize)
                        .offset(-(1 as ::core::ffi::c_int as isize)) <= yyssp
                    {
                        break '_yyabortlab;
                    }
                }
                if yystate == YYFINAL {
                    yyresult = 0 as ::core::ffi::c_int;
                    break '_yyreturnlab;
                } else {
                    yyn = yypact[yystate as usize] as ::core::ffi::c_int;
                    '_yynewstate: {
                        '_yyerrlab1: {
                            '_yyreduce: {
                                if yyn != YYPACT_NINF {
                                    if yychar == preproc_yytokentype::PREPROC_YYEMPTY.0 {
                                        yychar = preproc_yylex(
                                            &raw mut yylval,
                                            &raw mut yylloc,
                                            scanner,
                                        );
                                    }
                                    if yychar <= preproc_yytokentype::PREPROC_YYEOF.0 {
                                        yychar = preproc_yytokentype::PREPROC_YYEOF.0;
                                        yytoken = yysymbol_kind_t::YYSYMBOL_YYEOF;
                                    } else if yychar == preproc_yytokentype::PREPROC_YYerror.0 {
                                        yychar = preproc_yytokentype::PREPROC_YYUNDEF.0;
                                        yytoken = yysymbol_kind_t::YYSYMBOL_YYerror;
                                        yyerror_range[1usize] = yylloc;
                                        break '_yyerrlab1;
                                    } else {
                                        yytoken = yysymbol_kind_t(
                                            if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK
                                            {
                                                yysymbol_kind_t(
                                                        yytranslate[yychar as usize] as ::core::ffi::c_int,
                                                    )
                                                    .0
                                            } else {
                                                yysymbol_kind_t::YYSYMBOL_YYUNDEF.0
                                            },
                                        );
                                    }
                                    yyn += yytoken.0;
                                    if !(yyn < 0 as ::core::ffi::c_int || YYLAST < yyn
                                        || yycheck[yyn as usize] as ::core::ffi::c_int != yytoken.0)
                                    {
                                        yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                                        if yyn <= 0 as ::core::ffi::c_int {
                                            yyn = -yyn;
                                            break '_yyreduce;
                                        } else {
                                            if yyerrstatus != 0 {
                                                yyerrstatus -= 1;
                                            }
                                            yystate = yyn as yy_state_fast_t;
                                            yyvsp = yyvsp.offset(1);
                                            *yyvsp = yylval;
                                            yylsp = yylsp.offset(1);
                                            *yylsp = yylloc;
                                            yychar = preproc_yytokentype::PREPROC_YYEMPTY.0;
                                            break '_yynewstate;
                                        }
                                    }
                                }
                                yyn = yydefact[yystate as usize] as ::core::ffi::c_int;
                                if yyn == 0 as ::core::ffi::c_int {
                                    yytoken = yysymbol_kind_t(
                                        if yychar == preproc_yytokentype::PREPROC_YYEMPTY.0 {
                                            yysymbol_kind_t::YYSYMBOL_YYEMPTY.0
                                        } else if 0 as ::core::ffi::c_int <= yychar
                                            && yychar <= YYMAXUTOK
                                        {
                                            yysymbol_kind_t(
                                                    yytranslate[yychar as usize] as ::core::ffi::c_int,
                                                )
                                                .0
                                        } else {
                                            yysymbol_kind_t::YYSYMBOL_YYUNDEF.0
                                        },
                                    );
                                    if yyerrstatus == 0 {
                                        preproc_yynerrs += 1;
                                        let mut yyctx: yypcontext_t = yypcontext_t {
                                            yyssp: yyssp,
                                            yytoken: yytoken,
                                            yylloc: &raw mut yylloc,
                                        };
                                        let mut yymsgp: *const ::core::ffi::c_char = b"syntax error\0"
                                            .as_ptr() as *const ::core::ffi::c_char;
                                        let mut yysyntax_error_status: ::core::ffi::c_int = 0;
                                        yysyntax_error_status = yysyntax_error(
                                            &raw mut yymsg_alloc,
                                            &raw mut yymsg,
                                            &raw mut yyctx,
                                        );
                                        if yysyntax_error_status == 0 as ::core::ffi::c_int {
                                            yymsgp = yymsg;
                                        } else if yysyntax_error_status == -1 as ::core::ffi::c_int
                                        {
                                            if yymsg != &raw mut yymsgbuf as *mut ::core::ffi::c_char {
                                                free(yymsg as *mut ::core::ffi::c_void);
                                            }
                                            yymsg = malloc(yymsg_alloc as size_t)
                                                as *mut ::core::ffi::c_char;
                                            if !yymsg.is_null() {
                                                yysyntax_error_status = yysyntax_error(
                                                    &raw mut yymsg_alloc,
                                                    &raw mut yymsg,
                                                    &raw mut yyctx,
                                                );
                                                yymsgp = yymsg;
                                            } else {
                                                yymsg = &raw mut yymsgbuf as *mut ::core::ffi::c_char;
                                                yymsg_alloc = ::core::mem::size_of::<
                                                    [::core::ffi::c_char; 128],
                                                >() as ::core::ffi::c_long;
                                                yysyntax_error_status = C2Rust_Unnamed_1::YYENOMEM.0;
                                            }
                                        }
                                        preproc_yyerror(&raw mut yylloc, scanner, ctx, yymsgp);
                                        if yysyntax_error_status == C2Rust_Unnamed_1::YYENOMEM.0 {
                                            break '_yyexhaustedlab;
                                        }
                                    }
                                    yyerror_range[1usize] = yylloc;
                                    if yyerrstatus == 3 as ::core::ffi::c_int {
                                        if yychar <= preproc_yytokentype::PREPROC_YYEOF.0 {
                                            if yychar == preproc_yytokentype::PREPROC_YYEOF.0 {
                                                break '_yyabortlab;
                                            }
                                        } else {
                                            yydestruct(
                                                b"Error: discarding\0".as_ptr()
                                                    as *const ::core::ffi::c_char,
                                                yytoken,
                                                &raw mut yylval,
                                                &raw mut yylloc,
                                                scanner,
                                                ctx,
                                            );
                                            yychar = preproc_yytokentype::PREPROC_YYEMPTY.0;
                                        }
                                    }
                                    break '_yyerrlab1;
                                }
                            }
                            yylen = yyr2[yyn as usize] as ::core::ffi::c_int;
                            yyval = *yyvsp
                                .offset((1 as ::core::ffi::c_int - yylen) as isize);
                            yyloc = *yylsp
                                .offset(-(yylen as isize))
                                .offset((yylen != 0) as ::core::ffi::c_int as isize);
                            yyerror_range[1usize] = yyloc;
                            match yyn {
                                3 => {
                                    vkd3d_string_buffer_printf(
                                        &raw mut (*ctx).buffer,
                                        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                    );
                                }
                                4 => {
                                    yyval.arg_names.args = vkd3d_malloc(
                                        ::core::mem::size_of::<*mut ::core::ffi::c_char>(),
                                    ) as *mut *mut ::core::ffi::c_char;
                                    if yyval.arg_names.args.is_null() {
                                        break '_yyabortlab;
                                    }
                                    *yyval.arg_names.args.offset(0isize) = (*yyvsp
                                        .offset(0isize))
                                        .string;
                                    yyval.arg_names.count = 1 as size_t;
                                }
                                5 => {
                                    let mut new_array: *mut *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                        *mut ::core::ffi::c_char,
                                    >();
                                    new_array = vkd3d_realloc(
                                        (*yyvsp.offset(-2isize)).arg_names.args
                                            as *mut ::core::ffi::c_void,
                                        (*yyvsp.offset(-2isize))
                                            .arg_names
                                            .count
                                            .wrapping_add(1 as size_t)
                                            .wrapping_mul(
                                                ::core::mem::size_of::<*mut ::core::ffi::c_char>(),
                                            ),
                                    ) as *mut *mut ::core::ffi::c_char;
                                    if new_array.is_null() {
                                        free_parse_arg_names(
                                            &raw mut (*yyvsp.offset(-2isize)).arg_names,
                                        );
                                        break '_yyabortlab;
                                    } else {
                                        yyval.arg_names.args = new_array;
                                        yyval.arg_names.count = (*yyvsp.offset(-2isize))
                                            .arg_names
                                            .count
                                            .wrapping_add(1 as size_t);
                                        *yyval
                                            .arg_names
                                            .args
                                            .offset(
                                                (*yyvsp.offset(-2isize)).arg_names.count as isize,
                                            ) = (*yyvsp.offset(0isize)).string;
                                    }
                                }
                                6 => {
                                    vkd3d_string_buffer_init(&raw mut yyval.string_buffer);
                                }
                                7 => {
                                    if vkd3d_string_buffer_printf(
                                        &raw mut yyval.string_buffer,
                                        b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                                        [
                                            crate::c2rust_stable_varargs::Slot {
                                                pointer: ((*yyvsp.offset(0isize)).string)
                                                    as *const ::core::ffi::c_void,
                                            },
                                        ]
                                            .as_ptr(),
                                    ) < 0 as ::core::ffi::c_int
                                    {
                                        vkd3d_free(
                                            (*yyvsp.offset(0isize)).string as *mut ::core::ffi::c_void,
                                        );
                                        break '_yyabortlab;
                                    } else {
                                        vkd3d_free(
                                            (*yyvsp.offset(0isize)).string as *mut ::core::ffi::c_void,
                                        );
                                    }
                                }
                                8 => {
                                    if vkd3d_string_buffer_printf(
                                        &raw mut yyval.string_buffer,
                                        b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                                        [
                                            crate::c2rust_stable_varargs::Slot {
                                                pointer: ((*yyvsp.offset(0isize)).const_string)
                                                    as *const ::core::ffi::c_void,
                                            },
                                        ]
                                            .as_ptr(),
                                    ) < 0 as ::core::ffi::c_int
                                    {
                                        break '_yyabortlab;
                                    }
                                }
                                14 => {
                                    yyval.const_string = b"(\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                15 => {
                                    yyval.const_string = b")\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                16 => {
                                    yyval.const_string = b"[\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                17 => {
                                    yyval.const_string = b"]\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                18 => {
                                    yyval.const_string = b"{\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                19 => {
                                    yyval.const_string = b"}\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                20 => {
                                    yyval.const_string = b",\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                21 => {
                                    yyval.const_string = b"+\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                22 => {
                                    yyval.const_string = b"-\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                23 => {
                                    yyval.const_string = b"!\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                24 => {
                                    yyval.const_string = b"*\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                25 => {
                                    yyval.const_string = b"/\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                26 => {
                                    yyval.const_string = b"<\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                27 => {
                                    yyval.const_string = b">\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                28 => {
                                    yyval.const_string = b"&\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                29 => {
                                    yyval.const_string = b"|\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                30 => {
                                    yyval.const_string = b"^\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                31 => {
                                    yyval.const_string = b"?\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                32 => {
                                    yyval.const_string = b":\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                33 => {
                                    yyval.const_string = b"##\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                34 => {
                                    yyval.const_string = b"<=\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                35 => {
                                    yyval.const_string = b">=\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                36 => {
                                    yyval.const_string = b"==\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                37 => {
                                    yyval.const_string = b"!=\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                38 => {
                                    yyval.const_string = b"&&\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                39 => {
                                    yyval.const_string = b"||\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                40 => {
                                    yyval.const_string = b"defined\0".as_ptr()
                                        as *const ::core::ffi::c_char;
                                }
                                41 => {
                                    if !preproc_add_macro(
                                        ctx,
                                        &raw mut yyloc,
                                        (*yyvsp.offset(-2isize)).string,
                                        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                                        0 as size_t,
                                        yylsp.offset(-1isize),
                                        &raw mut (*yyvsp.offset(-1isize)).string_buffer,
                                    ) {
                                        vkd3d_free(
                                            (*yyvsp.offset(-2isize)).string as *mut ::core::ffi::c_void,
                                        );
                                        vkd3d_string_buffer_cleanup(
                                            &raw mut (*yyvsp.offset(-1isize)).string_buffer,
                                        );
                                        break '_yyabortlab;
                                    }
                                }
                                42 => {
                                    if !preproc_add_macro(
                                        ctx,
                                        yylsp.offset(-1isize),
                                        (*yyvsp.offset(-5isize)).string,
                                        (*yyvsp.offset(-3isize)).arg_names.args,
                                        (*yyvsp.offset(-3isize)).arg_names.count,
                                        yylsp.offset(-1isize),
                                        &raw mut (*yyvsp.offset(-1isize)).string_buffer,
                                    ) {
                                        vkd3d_free(
                                            (*yyvsp.offset(-5isize)).string as *mut ::core::ffi::c_void,
                                        );
                                        free_parse_arg_names(
                                            &raw mut (*yyvsp.offset(-3isize)).arg_names,
                                        );
                                        vkd3d_string_buffer_cleanup(
                                            &raw mut (*yyvsp.offset(-1isize)).string_buffer,
                                        );
                                        break '_yyabortlab;
                                    }
                                }
                                43 => {
                                    let mut r#macro: *mut preproc_macro = ::core::ptr::null_mut::<
                                        preproc_macro,
                                    >();
                                    r#macro = preproc_find_macro(
                                        ctx,
                                        (*yyvsp.offset(-1isize)).string,
                                    );
                                    if !r#macro.is_null() {
                                        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
                                        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                                        vkd3d_debug_channel_printf(
                                            vkd3d_dbg_channel,
                                            VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                            vkd3d_dbg_class,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Removing macro definition %s.\n\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    pointer: (debugstr_a((*yyvsp.offset(-1isize)).string))
                                                        as *const ::core::ffi::c_void,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                        rb_remove(
                                            &raw mut (*ctx).macros,
                                            &raw mut (*crate::required(r#macro)).entry,
                                        );
                                        preproc_free_macro(r#macro);
                                    }
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                44 => {
                                    if !preproc_push_if(
                                        ctx,
                                        (*yyvsp.offset(-1isize)).integer != 0,
                                    ) {
                                        break '_yyabortlab;
                                    }
                                }
                                45 => {
                                    preproc_push_if(
                                        ctx,
                                        !preproc_find_macro(ctx, (*yyvsp.offset(-1isize)).string)
                                            .is_null(),
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                46 => {
                                    preproc_push_if(
                                        ctx,
                                        preproc_find_macro(ctx, (*yyvsp.offset(-1isize)).string)
                                            .is_null(),
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                47 => {
                                    let mut file: *const preproc_file = preproc_get_top_file(
                                        ctx,
                                    );
                                    if (*file).if_count != 0 {
                                        let mut state: *mut preproc_if_state = (*file)
                                            .if_stack
                                            .offset(
                                                (*file).if_count.wrapping_sub(1 as size_t) as isize,
                                            );
                                        if (*state).seen_else {
                                            preproc_warning_(
                                                ctx,
                                                &raw mut yyloc,
                                                vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE,
                                                b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                                b"Ignoring #elif after #else.\0".as_ptr()
                                                    as *const ::core::ffi::c_char,
                                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                            );
                                        } else {
                                            (*state).current_true = (*yyvsp.offset(-1isize)).integer
                                                != 0 && !(*state).seen_true
                                                && preproc_was_writing(ctx) as ::core::ffi::c_int != 0;
                                            (*state).seen_true = (*yyvsp.offset(-1isize)).integer != 0
                                                || (*state).seen_true as ::core::ffi::c_int != 0;
                                        }
                                    } else {
                                        preproc_warning_(
                                            ctx,
                                            &raw mut yyloc,
                                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Ignoring #elif without prior #if.\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                        );
                                    }
                                }
                                48 => {
                                    let mut file_0: *const preproc_file = preproc_get_top_file(
                                        ctx,
                                    );
                                    if (*file_0).if_count != 0 {
                                        let mut state_0: *mut preproc_if_state = (*file_0)
                                            .if_stack
                                            .offset(
                                                (*file_0).if_count.wrapping_sub(1 as size_t) as isize,
                                            );
                                        if (*state_0).seen_else {
                                            preproc_warning_(
                                                ctx,
                                                &raw mut yyloc,
                                                vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE,
                                                b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                                b"Ignoring #else after #else.\0".as_ptr()
                                                    as *const ::core::ffi::c_char,
                                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                            );
                                        } else {
                                            (*state_0).current_true = !(*state_0).seen_true
                                                && preproc_was_writing(ctx) as ::core::ffi::c_int != 0;
                                            (*state_0).seen_else = r#true != 0;
                                        }
                                    } else {
                                        preproc_warning_(
                                            ctx,
                                            &raw mut yyloc,
                                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Ignoring #else without prior #if.\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                        );
                                    }
                                }
                                49 => {
                                    let mut file_1: *mut preproc_file = preproc_get_top_file(
                                        ctx,
                                    );
                                    if (*file_1).if_count != 0 {
                                        (*file_1).if_count = (*file_1).if_count.wrapping_sub(1);
                                    } else {
                                        preproc_warning_(
                                            ctx,
                                            &raw mut yyloc,
                                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Ignoring #endif without prior #if.\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                        );
                                    }
                                }
                                50 => {
                                    preproc_error_(
                                        ctx,
                                        &raw mut yyloc,
                                        vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_ERROR_DIRECTIVE,
                                        b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                        b"Error directive.\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                    );
                                }
                                51 => {
                                    preproc_error_(
                                        ctx,
                                        &raw mut yyloc,
                                        vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_ERROR_DIRECTIVE,
                                        b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                        b"Error directive: %s\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        [
                                            crate::c2rust_stable_varargs::Slot {
                                                pointer: ((*yyvsp.offset(-1isize)).string)
                                                    as *const ::core::ffi::c_void,
                                            },
                                        ]
                                            .as_ptr(),
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                52 => {
                                    let mut open_include: PFN_vkd3d_shader_open_include = (*(*ctx)
                                        .preprocess_info)
                                        .pfn_open_include;
                                    let mut code: vkd3d_shader_code = vkd3d_shader_code {
                                        code: ::core::ptr::null::<::core::ffi::c_void>(),
                                        size: 0,
                                    };
                                    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                        ::core::ffi::c_char,
                                    >();
                                    let mut result: ::core::ffi::c_int = 0;
                                    filename = vkd3d_malloc(
                                        strlen((*yyvsp.offset(-1isize)).string)
                                            .wrapping_sub(1 as size_t),
                                    ) as *mut ::core::ffi::c_char;
                                    if filename.is_null() {
                                        break '_yyabortlab;
                                    }
                                    if { open_include }.is_none() {
                                        open_include = Some(
                                            default_open_include
                                                as unsafe extern "C" fn(
                                                    *const ::core::ffi::c_char,
                                                    bool,
                                                    *const ::core::ffi::c_char,
                                                    *mut ::core::ffi::c_void,
                                                    *mut vkd3d_shader_code,
                                                ) -> ::core::ffi::c_int,
                                        ) as PFN_vkd3d_shader_open_include;
                                    }
                                    memcpy(
                                        filename as *mut ::core::ffi::c_void,
                                        (*yyvsp.offset(-1isize))
                                            .string
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *const ::core::ffi::c_void,
                                        strlen((*yyvsp.offset(-1isize)).string)
                                            .wrapping_sub(2 as size_t),
                                    );
                                    *filename
                                        .offset(
                                            strlen((*yyvsp.offset(-1isize)).string)
                                                .wrapping_sub(2 as size_t) as isize,
                                        ) = 0 as ::core::ffi::c_char;
                                    result = open_include
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        filename,
                                        *(*yyvsp.offset(-1isize)).string.offset(0isize)
                                            as ::core::ffi::c_int == '"' as ::core::ffi::c_int,
                                        get_parent_data(ctx) as *const ::core::ffi::c_char,
                                        (*(*ctx).preprocess_info).include_context,
                                        &raw mut code,
                                    );
                                    if result == 0 {
                                        if !preproc_push_include(ctx, filename, &raw mut code) {
                                            preproc_close_include(ctx, &raw mut code);
                                            vkd3d_free(filename as *mut ::core::ffi::c_void);
                                        }
                                    } else {
                                        preproc_error_(
                                            ctx,
                                            &raw mut yyloc,
                                            vkd3d_shader_error::VKD3D_SHADER_ERROR_PP_INCLUDE_FAILED,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Failed to open %s.\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    pointer: ((*yyvsp.offset(-1isize)).string)
                                                        as *const ::core::ffi::c_void,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                        vkd3d_free(filename as *mut ::core::ffi::c_void);
                                    }
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                53 => {
                                    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                                    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                                    vkd3d_debug_channel_printf(
                                        vkd3d_dbg_channel_0,
                                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                        vkd3d_dbg_class_0,
                                        b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                        b"#line directive.\n\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                54 => {
                                    let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                                    let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                                    vkd3d_debug_channel_printf(
                                        vkd3d_dbg_channel_1,
                                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                        vkd3d_dbg_class_1,
                                        b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                        b"#line directive.\n\0".as_ptr()
                                            as *const ::core::ffi::c_char,
                                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-2isize)).string as *mut ::core::ffi::c_void,
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                55 => {
                                    yyval.integer = vkd3d_parse_integer(
                                        (*yyvsp.offset(0isize)).string,
                                    );
                                    vkd3d_free(
                                        (*yyvsp.offset(0isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                56 => {
                                    yyval.integer = 0 as uint32_t;
                                    vkd3d_free(
                                        (*yyvsp.offset(0isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                57 => {
                                    yyval.integer = !preproc_find_macro(
                                            ctx,
                                            (*yyvsp.offset(0isize)).string,
                                        )
                                        .is_null() as ::core::ffi::c_int as uint32_t;
                                    vkd3d_free(
                                        (*yyvsp.offset(0isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                58 => {
                                    yyval.integer = !preproc_find_macro(
                                            ctx,
                                            (*yyvsp.offset(-1isize)).string,
                                        )
                                        .is_null() as ::core::ffi::c_int as uint32_t;
                                    vkd3d_free(
                                        (*yyvsp.offset(-1isize)).string as *mut ::core::ffi::c_void,
                                    );
                                }
                                59 => {
                                    yyval.integer = (*yyvsp.offset(-1isize)).integer;
                                }
                                61 => {
                                    yyval.integer = (*yyvsp.offset(0isize)).integer;
                                }
                                62 => {
                                    yyval.integer = (*yyvsp.offset(0isize))
                                        .integer
                                        .wrapping_neg();
                                }
                                63 => {
                                    yyval.integer = ((*yyvsp.offset(0isize)).integer == 0)
                                        as ::core::ffi::c_int as uint32_t;
                                }
                                65 => {
                                    yyval.integer = (*yyvsp.offset(-2isize))
                                        .integer
                                        .wrapping_mul((*yyvsp.offset(0isize)).integer);
                                }
                                66 => {
                                    if (*yyvsp.offset(0isize)).integer == 0 {
                                        preproc_warning_(
                                            ctx,
                                            yylsp.offset(0isize),
                                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_DIV_BY_ZERO,
                                            b"preproc_yyparse\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Division by zero.\0".as_ptr()
                                                as *const ::core::ffi::c_char,
                                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                        );
                                        (*yyvsp.offset(0isize)).integer = 1 as uint32_t;
                                    }
                                    yyval.integer = (*yyvsp.offset(-2isize))
                                        .integer
                                        .wrapping_div((*yyvsp.offset(0isize)).integer);
                                }
                                68 => {
                                    yyval.integer = (*yyvsp.offset(-2isize))
                                        .integer
                                        .wrapping_add((*yyvsp.offset(0isize)).integer);
                                }
                                69 => {
                                    yyval.integer = (*yyvsp.offset(-2isize))
                                        .integer
                                        .wrapping_sub((*yyvsp.offset(0isize)).integer);
                                }
                                71 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        < (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                72 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        > (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                73 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        <= (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                74 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        >= (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                76 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        == (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                77 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer
                                        != (*yyvsp.offset(0isize)).integer) as ::core::ffi::c_int
                                        as uint32_t;
                                }
                                79 => {
                                    yyval.integer = (*yyvsp.offset(-2isize)).integer
                                        & (*yyvsp.offset(0isize)).integer;
                                }
                                81 => {
                                    yyval.integer = (*yyvsp.offset(-2isize)).integer
                                        ^ (*yyvsp.offset(0isize)).integer;
                                }
                                83 => {
                                    yyval.integer = (*yyvsp.offset(-2isize)).integer
                                        | (*yyvsp.offset(0isize)).integer;
                                }
                                85 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer != 0
                                        && (*yyvsp.offset(0isize)).integer != 0)
                                        as ::core::ffi::c_int as uint32_t;
                                }
                                87 => {
                                    yyval.integer = ((*yyvsp.offset(-2isize)).integer != 0
                                        || (*yyvsp.offset(0isize)).integer != 0)
                                        as ::core::ffi::c_int as uint32_t;
                                }
                                89 => {
                                    yyval.integer = if (*yyvsp.offset(-4isize)).integer != 0 {
                                        (*yyvsp.offset(-2isize)).integer
                                    } else {
                                        (*yyvsp.offset(0isize)).integer
                                    };
                                }
                                _ => {}
                            }
                            yyvsp = yyvsp.offset(-(yylen as isize));
                            yyssp = yyssp.offset(-(yylen as isize));
                            yylsp = yylsp.offset(-(yylen as isize));
                            yylen = 0 as ::core::ffi::c_int;
                            yyvsp = yyvsp.offset(1);
                            *yyvsp = yyval;
                            yylsp = yylsp.offset(1);
                            *yylsp = yyloc;
                            let yylhs: ::core::ffi::c_int = yyr1[yyn as usize]
                                as ::core::ffi::c_int - YYNTOKENS;
                            let yyi: ::core::ffi::c_int = yypgoto[yylhs as usize]
                                as ::core::ffi::c_int + *yyssp as ::core::ffi::c_int;
                            yystate = (if 0 as ::core::ffi::c_int <= yyi && yyi <= YYLAST
                                && yycheck[yyi as usize] as ::core::ffi::c_int
                                    == *yyssp as ::core::ffi::c_int
                            {
                                yytable[yyi as usize] as ::core::ffi::c_int
                            } else {
                                yydefgoto[yylhs as usize] as ::core::ffi::c_int
                            }) as yy_state_fast_t;
                            break '_yynewstate;
                        }
                        yyerrstatus = 3 as ::core::ffi::c_int;
                        loop {
                            yyn = yypact[yystate as usize] as ::core::ffi::c_int;
                            if !(yyn == YYPACT_NINF) {
                                yyn += yysymbol_kind_t::YYSYMBOL_YYerror.0;
                                if 0 as ::core::ffi::c_int <= yyn && yyn <= YYLAST
                                    && yycheck[yyn as usize] as ::core::ffi::c_int
                                        == yysymbol_kind_t::YYSYMBOL_YYerror.0
                                {
                                    yyn = yytable[yyn as usize] as ::core::ffi::c_int;
                                    if (0 as ::core::ffi::c_int) < yyn {
                                        break;
                                    }
                                }
                            }
                            if yyssp == yyss {
                                break '_yyabortlab;
                            }
                            yyerror_range[1usize] = *yylsp;
                            yydestruct(
                                b"Error: popping\0".as_ptr() as *const ::core::ffi::c_char,
                                yysymbol_kind_t(
                                    yystos[yystate as usize] as ::core::ffi::c_int,
                                ),
                                yyvsp,
                                yylsp,
                                scanner,
                                ctx,
                            );
                            yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
                            yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
                            yylsp = yylsp.offset(-(1 as ::core::ffi::c_int as isize));
                            yystate = *yyssp as yy_state_fast_t;
                        }
                        yyvsp = yyvsp.offset(1);
                        *yyvsp = yylval;
                        yyerror_range[2usize] = yylloc;
                        yylsp = yylsp.offset(1);
                        *yylsp = yyerror_range[(2 as ::core::ffi::c_int != 0)
                            as ::core::ffi::c_int as usize];
                        yystate = yyn as yy_state_fast_t;
                    }
                    yyssp = yyssp.offset(1);
                }
            }
            preproc_yyerror(
                &raw mut yylloc,
                scanner,
                ctx,
                b"memory exhausted\0".as_ptr() as *const ::core::ffi::c_char,
            );
            yyresult = 2 as ::core::ffi::c_int;
            break '_yyreturnlab;
        }
        yyresult = 1 as ::core::ffi::c_int;
    }
    if yychar != preproc_yytokentype::PREPROC_YYEMPTY.0 {
        yytoken = yysymbol_kind_t(
            if 0 as ::core::ffi::c_int <= yychar && yychar <= YYMAXUTOK {
                yysymbol_kind_t(yytranslate[yychar as usize] as ::core::ffi::c_int).0
            } else {
                yysymbol_kind_t::YYSYMBOL_YYUNDEF.0
            },
        );
        yydestruct(
            b"Cleanup: discarding lookahead\0".as_ptr() as *const ::core::ffi::c_char,
            yytoken,
            &raw mut yylval,
            &raw mut yylloc,
            scanner,
            ctx,
        );
    }
    yyvsp = yyvsp.offset(-(yylen as isize));
    yyssp = yyssp.offset(-(yylen as isize));
    yylsp = yylsp.offset(-(yylen as isize));
    while yyssp != yyss {
        yydestruct(
            b"Cleanup: popping\0".as_ptr() as *const ::core::ffi::c_char,
            yysymbol_kind_t(
                yystos[*yyssp as ::core::ffi::c_int as usize] as ::core::ffi::c_int,
            ),
            yyvsp,
            yylsp,
            scanner,
            ctx,
        );
        yyvsp = yyvsp.offset(-(1 as ::core::ffi::c_int as isize));
        yyssp = yyssp.offset(-(1 as ::core::ffi::c_int as isize));
        yylsp = yylsp.offset(-(1 as ::core::ffi::c_int as isize));
    }
    if yyss != &raw mut yyssa as *mut yy_state_t {
        free(yyss as *mut ::core::ffi::c_void);
    }
    if yymsg != &raw mut yymsgbuf as *mut ::core::ffi::c_char {
        free(yymsg as *mut ::core::ffi::c_void);
    }
    return yyresult;
}
