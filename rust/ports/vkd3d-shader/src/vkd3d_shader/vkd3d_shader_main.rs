use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    unsafe fn strtof_l(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __loc: locale_t,
    ) -> ::core::ffi::c_float;
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    unsafe fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    unsafe fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    unsafe fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    unsafe fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    unsafe fn vsnprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        __arg: crate::c2rust_stable_varargs::Arg,
    ) -> ::core::ffi::c_int;
    unsafe fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    unsafe fn vkd3d_debug_channel_get_flags(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
    ) -> uint8_t;
    unsafe fn vkd3d_debug_channel_print_text(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        text: *const ::core::ffi::c_char,
        size: size_t,
    );
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_dbg_set_log_callback(callback: PFN_vkd3d_log);
    unsafe fn debugstr_a(str: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_parse_debug_options(
        string: *const ::core::ffi::c_char,
        options: *const vkd3d_debug_option,
        option_count: ::core::ffi::c_uint,
    ) -> uint64_t;
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
    unsafe fn vsir_compile_info_init(
        vsir: *mut vsir_compile_info,
        vkd3d: *const vkd3d_shader_compile_info,
    );
    unsafe fn vsir_program_cleanup(program: *mut vsir_program);
    unsafe fn vsir_program_transform_early(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_validate(
        program: *mut vsir_program,
        config_flags: uint64_t,
        source_name: *const ::core::ffi::c_char,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_trace(program: *mut vsir_program);
    unsafe fn d3d_asm_compile(
        program: *mut vsir_program,
        compile_info: *const vsir_compile_info,
        out: *mut vkd3d_shader_code,
        flags: vsir_asm_flags,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn d3dbc_parse(
        compile_info: *const vkd3d_shader_compile_info,
        config_flags: uint64_t,
        message_context: *mut vkd3d_shader_message_context,
        program: *mut vsir_program,
    ) -> ::core::ffi::c_int;
    unsafe fn dxil_parse(
        compile_info: *const vkd3d_shader_compile_info,
        config_flags: uint64_t,
        message_context: *mut vkd3d_shader_message_context,
        program: *mut vsir_program,
    ) -> ::core::ffi::c_int;
    unsafe fn tpf_parse(
        compile_info: *const vkd3d_shader_compile_info,
        config_flags: uint64_t,
        message_context: *mut vkd3d_shader_message_context,
        program: *mut vsir_program,
    ) -> ::core::ffi::c_int;
    unsafe fn fx_parse(
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn tx_parse(
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn shader_parse_input_signature(
        dxbc: *const vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
        signature: *mut vsir_signature,
    ) -> ::core::ffi::c_int;
    unsafe fn d3dbc_compile(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        ctab: *const vkd3d_shader_code,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn glsl_compile(
        program: *mut vsir_program,
        config_flags: uint64_t,
        combined_sampler_info: *const vkd3d_shader_scan_combined_resource_sampler_info,
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn spirv_compile(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn msl_compile(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn tpf_compile(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        rdef: *const vkd3d_shader_code,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_compute_md5(
        dxbc: *const ::core::ffi::c_void,
        size: size_t,
        checksum: *mut uint32_t,
        variant: vkd3d_md5_variant,
    );
    unsafe fn preproc_lexer_parse(
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn hlsl_compile_effect(
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
        out: *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int;
    unsafe fn hlsl_parse(
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
        program: *mut vsir_program,
        reflection_data: *mut vkd3d_shader_code,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const ::core::ffi::c_ushort,
    pub __ctype_tolower: *const ::core::ffi::c_int,
    pub __ctype_toupper: *const ::core::ffi::c_int,
    pub __names: [*const ::core::ffi::c_char; 13],
}
#[repr(C)]
pub struct __locale_data {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type __locale_t = *mut __locale_struct;
pub type locale_t = __locale_t;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_api_version(pub ::core::ffi::c_uint);
impl vkd3d_shader_api_version {
    pub const VKD3D_SHADER_API_VERSION_1_0: Self = Self(0);
    pub const VKD3D_SHADER_API_VERSION_1_1: Self = Self(1);
    pub const VKD3D_SHADER_API_VERSION_1_2: Self = Self(2);
    pub const VKD3D_SHADER_API_VERSION_1_3: Self = Self(3);
    pub const VKD3D_SHADER_API_VERSION_1_4: Self = Self(4);
    pub const VKD3D_SHADER_API_VERSION_1_5: Self = Self(5);
    pub const VKD3D_SHADER_API_VERSION_1_6: Self = Self(6);
    pub const VKD3D_SHADER_API_VERSION_1_7: Self = Self(7);
    pub const VKD3D_SHADER_API_VERSION_1_8: Self = Self(8);
    pub const VKD3D_SHADER_API_VERSION_1_9: Self = Self(9);
    pub const VKD3D_SHADER_API_VERSION_1_10: Self = Self(10);
    pub const VKD3D_SHADER_API_VERSION_1_11: Self = Self(11);
    pub const VKD3D_SHADER_API_VERSION_1_12: Self = Self(12);
    pub const VKD3D_SHADER_API_VERSION_1_13: Self = Self(13);
    pub const VKD3D_SHADER_API_VERSION_1_14: Self = Self(14);
    pub const VKD3D_SHADER_API_VERSION_1_15: Self = Self(15);
    pub const VKD3D_SHADER_API_VERSION_1_16: Self = Self(16);
    pub const VKD3D_SHADER_API_VERSION_1_17: Self = Self(17);
    pub const VKD3D_SHADER_API_VERSION_1_18: Self = Self(18);
    pub const VKD3D_SHADER_API_VERSION_1_19: Self = Self(19);
    pub const VKD3D_SHADER_API_VERSION_2_0: Self = Self(20);
    pub const VKD3D_SHADER_API_VERSION_2_1: Self = Self(21);
    pub const VKD3D_SHADER_API_VERSION_FORCE_32BIT: Self = Self(2147483647);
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_formatting_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_formatting_flags {
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE: Self = Self(0);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_COLOUR: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_INDENT: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_OFFSETS: Self = Self(4);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_HEADER: Self = Self(8);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_RAW_IDS: Self = Self(16);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_IO_SIGNATURES: Self = Self(32);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_FLAGS_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_pack_matrix_order(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_pack_matrix_order {
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ROW_MAJOR: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_COLUMN_MAJOR: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ORDER_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_name(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_name {
    pub const VKD3D_SHADER_COMPILE_OPTION_STRIP_DEBUG: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_BUFFER_UAV: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING: Self = Self(3);
    pub const VKD3D_SHADER_COMPILE_OPTION_API_VERSION: Self = Self(4);
    pub const VKD3D_SHADER_COMPILE_OPTION_TYPED_UAV: Self = Self(5);
    pub const VKD3D_SHADER_COMPILE_OPTION_WRITE_TESS_GEOM_POINT_SIZE: Self = Self(6);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ORDER: Self = Self(7);
    pub const VKD3D_SHADER_COMPILE_OPTION_BACKWARD_COMPATIBILITY: Self = Self(8);
    pub const VKD3D_SHADER_COMPILE_OPTION_FRAGMENT_COORDINATE_ORIGIN: Self = Self(9);
    pub const VKD3D_SHADER_COMPILE_OPTION_FEATURE: Self = Self(10);
    pub const VKD3D_SHADER_COMPILE_OPTION_CHILD_EFFECT: Self = Self(11);
    pub const VKD3D_SHADER_COMPILE_OPTION_WARN_IMPLICIT_TRUNCATION: Self = Self(12);
    pub const VKD3D_SHADER_COMPILE_OPTION_INCLUDE_EMPTY_BUFFERS_IN_EFFECTS: Self = Self(
        13,
    );
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F16: Self = Self(14);
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F32: Self = Self(15);
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F64: Self = Self(16);
    pub const VKD3D_SHADER_COMPILE_OPTION_NAME_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_compile_option {
    pub name: vkd3d_shader_compile_option_name,
    pub value: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_visibility(pub ::core::ffi::c_uint);
impl vkd3d_shader_visibility {
    pub const VKD3D_SHADER_VISIBILITY_ALL: Self = Self(0);
    pub const VKD3D_SHADER_VISIBILITY_VERTEX: Self = Self(1);
    pub const VKD3D_SHADER_VISIBILITY_HULL: Self = Self(2);
    pub const VKD3D_SHADER_VISIBILITY_DOMAIN: Self = Self(3);
    pub const VKD3D_SHADER_VISIBILITY_GEOMETRY: Self = Self(4);
    pub const VKD3D_SHADER_VISIBILITY_PIXEL: Self = Self(5);
    pub const VKD3D_SHADER_VISIBILITY_COMPUTE: Self = Self(1000000000);
    pub const VKD3D_SHADER_VISIBILITY_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_code {
    pub code: *const ::core::ffi::c_void,
    pub size: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_descriptor_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_descriptor_type {
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_SRV: Self = Self(0);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_UAV: Self = Self(1);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_CBV: Self = Self(2);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER: Self = Self(3);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_type {
    pub const VKD3D_SHADER_PARAMETER_TYPE_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_TYPE_IMMEDIATE_CONSTANT: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_TYPE_SPECIALIZATION_CONSTANT: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_TYPE_BUFFER: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_data_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_data_type {
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_UINT32: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FLOAT32: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FLOAT32_VEC4: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_name(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_name {
    pub const VKD3D_SHADER_PARAMETER_NAME_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_NAME_RASTERIZER_SAMPLE_COUNT: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_NAME_ALPHA_TEST_FUNC: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_NAME_ALPHA_TEST_REF: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_NAME_FLAT_INTERPOLATION: Self = Self(4);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_MASK: Self = Self(5);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_0: Self = Self(6);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_1: Self = Self(7);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_2: Self = Self(8);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_3: Self = Self(9);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_4: Self = Self(10);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_5: Self = Self(11);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_6: Self = Self(12);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_7: Self = Self(13);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE: Self = Self(14);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE_MIN: Self = Self(15);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE_MAX: Self = Self(16);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SPRITE: Self = Self(17);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_FRAGMENT_MODE: Self = Self(18);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_COLOUR: Self = Self(19);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_END: Self = Self(20);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_SCALE: Self = Self(21);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_SOURCE: Self = Self(22);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_0: Self = Self(23);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_1: Self = Self(24);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_2: Self = Self(25);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_3: Self = Self(26);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_4: Self = Self(27);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_5: Self = Self(28);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_0: Self = Self(29);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_1: Self = Self(30);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_2: Self = Self(31);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_3: Self = Self(32);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_4: Self = Self(33);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_5: Self = Self(34);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_0: Self = Self(35);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_1: Self = Self(36);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_2: Self = Self(37);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_3: Self = Self(38);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_4: Self = Self(39);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_5: Self = Self(40);
    pub const VKD3D_SHADER_PARAMETER_NAME_PROJECTED_TEXTURE_MASK: Self = Self(41);
    pub const VKD3D_SHADER_PARAMETER_NAME_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_immediate_constant1 {
    pub u: C2Rust_Unnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_0 {
    pub u32: uint32_t,
    pub f32: ::core::ffi::c_float,
    pub f32_vec4: [::core::ffi::c_float; 4],
    pub _pointer_pad: *mut ::core::ffi::c_void,
    pub _pad: [uint32_t; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_specialization_constant {
    pub id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_buffer {
    pub set: ::core::ffi::c_uint,
    pub binding: ::core::ffi::c_uint,
    pub offset: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter1 {
    pub name: vkd3d_shader_parameter_name,
    pub r#type: vkd3d_shader_parameter_type,
    pub data_type: vkd3d_shader_parameter_data_type,
    pub u: C2Rust_Unnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_1 {
    pub immediate_constant: vkd3d_shader_parameter_immediate_constant1,
    pub specialization_constant: vkd3d_shader_parameter_specialization_constant,
    pub buffer: vkd3d_shader_parameter_buffer,
    pub _pointer_pad: *mut ::core::ffi::c_void,
    pub _pad: [uint32_t; 4],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_source_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_source_type {
    pub const VKD3D_SHADER_SOURCE_NONE: Self = Self(0);
    pub const VKD3D_SHADER_SOURCE_DXBC_TPF: Self = Self(1);
    pub const VKD3D_SHADER_SOURCE_HLSL: Self = Self(2);
    pub const VKD3D_SHADER_SOURCE_D3D_BYTECODE: Self = Self(3);
    pub const VKD3D_SHADER_SOURCE_DXBC_DXIL: Self = Self(4);
    pub const VKD3D_SHADER_SOURCE_FX: Self = Self(5);
    pub const VKD3D_SHADER_SOURCE_TX: Self = Self(6);
    pub const VKD3D_SHADER_SOURCE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_target_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_target_type {
    pub const VKD3D_SHADER_TARGET_NONE: Self = Self(0);
    pub const VKD3D_SHADER_TARGET_SPIRV_BINARY: Self = Self(1);
    pub const VKD3D_SHADER_TARGET_SPIRV_TEXT: Self = Self(2);
    pub const VKD3D_SHADER_TARGET_D3D_ASM: Self = Self(3);
    pub const VKD3D_SHADER_TARGET_D3D_BYTECODE: Self = Self(4);
    pub const VKD3D_SHADER_TARGET_DXBC_TPF: Self = Self(5);
    pub const VKD3D_SHADER_TARGET_GLSL: Self = Self(6);
    pub const VKD3D_SHADER_TARGET_FX: Self = Self(7);
    pub const VKD3D_SHADER_TARGET_MSL: Self = Self(8);
    pub const VKD3D_SHADER_TARGET_TYPE_FORCE_32BIT: Self = Self(2147483647);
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
pub struct vkd3d_shader_compile_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub source: vkd3d_shader_code,
    pub source_type: vkd3d_shader_source_type,
    pub target_type: vkd3d_shader_target_type,
    pub options: *const vkd3d_shader_compile_option,
    pub option_count: ::core::ffi::c_uint,
    pub log_level: vkd3d_shader_log_level,
    pub source_name: *const ::core::ffi::c_char,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_tessellator_output_primitive(pub ::core::ffi::c_uint);
impl vkd3d_shader_tessellator_output_primitive {
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_POINT: Self = Self(1);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_LINE: Self = Self(2);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CW: Self = Self(3);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CCW: Self = Self(4);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_PRIMITIVE_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_tessellator_partitioning(pub ::core::ffi::c_uint);
impl vkd3d_shader_tessellator_partitioning {
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_INTEGER: Self = Self(1);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_POW2: Self = Self(2);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_ODD: Self = Self(3);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_EVEN: Self = Self(4);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_hlsl_source_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub entry_point: *const ::core::ffi::c_char,
    pub secondary_code: vkd3d_shader_code,
    pub profile: *const ::core::ffi::c_char,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_filter(pub ::core::ffi::c_uint);
impl vkd3d_shader_filter {
    pub const VKD3D_SHADER_FILTER_MIN_MAG_MIP_POINT: Self = Self(0);
    pub const VKD3D_SHADER_FILTER_MIN_MAG_POINT_MIP_LINEAR: Self = Self(1);
    pub const VKD3D_SHADER_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT: Self = Self(4);
    pub const VKD3D_SHADER_FILTER_MIN_POINT_MAG_MIP_LINEAR: Self = Self(5);
    pub const VKD3D_SHADER_FILTER_MIN_LINEAR_MAG_MIP_POINT: Self = Self(16);
    pub const VKD3D_SHADER_FILTER_MIN_LINEAR_MAG_POINT_MIP_LINEAR: Self = Self(17);
    pub const VKD3D_SHADER_FILTER_MIN_MAG_LINEAR_MIP_POINT: Self = Self(20);
    pub const VKD3D_SHADER_FILTER_MIN_MAG_MIP_LINEAR: Self = Self(21);
    pub const VKD3D_SHADER_FILTER_ANISOTROPIC: Self = Self(85);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_MAG_MIP_POINT: Self = Self(128);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_MAG_POINT_MIP_LINEAR: Self = Self(129);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_POINT_MAG_LINEAR_MIP_POINT: Self = Self(
        132,
    );
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_POINT_MAG_MIP_LINEAR: Self = Self(133);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_LINEAR_MAG_MIP_POINT: Self = Self(144);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_LINEAR_MAG_POINT_MIP_LINEAR: Self = Self(
        145,
    );
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT: Self = Self(148);
    pub const VKD3D_SHADER_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR: Self = Self(149);
    pub const VKD3D_SHADER_FILTER_COMPARISON_ANISOTROPIC: Self = Self(213);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_MAG_MIP_POINT: Self = Self(256);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_MAG_POINT_MIP_LINEAR: Self = Self(257);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT: Self = Self(
        260,
    );
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_POINT_MAG_MIP_LINEAR: Self = Self(261);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_LINEAR_MAG_MIP_POINT: Self = Self(272);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR: Self = Self(
        273,
    );
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_MAG_LINEAR_MIP_POINT: Self = Self(276);
    pub const VKD3D_SHADER_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR: Self = Self(277);
    pub const VKD3D_SHADER_FILTER_MINIMUM_ANISOTROPIC: Self = Self(341);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_MAG_MIP_POINT: Self = Self(384);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_MAG_POINT_MIP_LINEAR: Self = Self(385);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT: Self = Self(
        388,
    );
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_POINT_MAG_MIP_LINEAR: Self = Self(389);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_LINEAR_MAG_MIP_POINT: Self = Self(400);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR: Self = Self(
        401,
    );
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_MAG_LINEAR_MIP_POINT: Self = Self(404);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_MIN_MAG_MIP_LINEAR: Self = Self(405);
    pub const VKD3D_SHADER_FILTER_MAXIMUM_ANISOTROPIC: Self = Self(469);
    pub const VKD3D_SHADER_FILTER_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_texture_address_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_texture_address_mode {
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_WRAP: Self = Self(1);
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_MIRROR: Self = Self(2);
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_CLAMP: Self = Self(3);
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_BORDER: Self = Self(4);
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_MIRROR_ONCE: Self = Self(5);
    pub const VKD3D_SHADER_TEXTURE_ADDRESS_MODE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_comparison_func(pub ::core::ffi::c_uint);
impl vkd3d_shader_comparison_func {
    pub const VKD3D_SHADER_COMPARISON_FUNC_NEVER: Self = Self(1);
    pub const VKD3D_SHADER_COMPARISON_FUNC_LESS: Self = Self(2);
    pub const VKD3D_SHADER_COMPARISON_FUNC_EQUAL: Self = Self(3);
    pub const VKD3D_SHADER_COMPARISON_FUNC_LESS_EQUAL: Self = Self(4);
    pub const VKD3D_SHADER_COMPARISON_FUNC_GREATER: Self = Self(5);
    pub const VKD3D_SHADER_COMPARISON_FUNC_NOT_EQUAL: Self = Self(6);
    pub const VKD3D_SHADER_COMPARISON_FUNC_GREATER_EQUAL: Self = Self(7);
    pub const VKD3D_SHADER_COMPARISON_FUNC_ALWAYS: Self = Self(8);
    pub const VKD3D_SHADER_COMPARISON_FUNC_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_static_border_colour(pub ::core::ffi::c_uint);
impl vkd3d_shader_static_border_colour {
    pub const VKD3D_SHADER_STATIC_BORDER_COLOUR_TRANSPARENT_BLACK: Self = Self(0);
    pub const VKD3D_SHADER_STATIC_BORDER_COLOUR_OPAQUE_BLACK: Self = Self(1);
    pub const VKD3D_SHADER_STATIC_BORDER_COLOUR_OPAQUE_WHITE: Self = Self(2);
    pub const VKD3D_SHADER_STATIC_BORDER_COLOUR_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_static_sampler_desc {
    pub filter: vkd3d_shader_filter,
    pub address_u: vkd3d_shader_texture_address_mode,
    pub address_v: vkd3d_shader_texture_address_mode,
    pub address_w: vkd3d_shader_texture_address_mode,
    pub mip_lod_bias: ::core::ffi::c_float,
    pub max_anisotropy: ::core::ffi::c_uint,
    pub comparison_func: vkd3d_shader_comparison_func,
    pub border_colour: vkd3d_shader_static_border_colour,
    pub min_lod: ::core::ffi::c_float,
    pub max_lod: ::core::ffi::c_float,
    pub shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
    pub shader_visibility: vkd3d_shader_visibility,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_range {
    pub range_type: vkd3d_shader_descriptor_type,
    pub descriptor_count: ::core::ffi::c_uint,
    pub base_shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
    pub descriptor_table_offset: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_descriptor_table {
    pub descriptor_range_count: ::core::ffi::c_uint,
    pub descriptor_ranges: *const vkd3d_shader_descriptor_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_constants {
    pub shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
    pub value_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_descriptor {
    pub shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_root_parameter_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_root_parameter_type {
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE: Self = Self(0);
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS: Self = Self(1);
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV: Self = Self(2);
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV: Self = Self(3);
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV: Self = Self(4);
    pub const VKD3D_SHADER_ROOT_PARAMETER_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_parameter {
    pub parameter_type: vkd3d_shader_root_parameter_type,
    pub u: C2Rust_Unnamed_2,
    pub shader_visibility: vkd3d_shader_visibility,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_2 {
    pub descriptor_table: vkd3d_shader_root_descriptor_table,
    pub constants: vkd3d_shader_root_constants,
    pub descriptor: vkd3d_shader_root_descriptor,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_root_signature_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_root_signature_flags {
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT: Self = Self(
        1,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_DENY_VERTEX_SHADER_ROOT_ACCESS: Self = Self(
        2,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_DENY_HULL_SHADER_ROOT_ACCESS: Self = Self(
        4,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_DENY_DOMAIN_SHADER_ROOT_ACCESS: Self = Self(
        8,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_DENY_GEOMETRY_SHADER_ROOT_ACCESS: Self = Self(
        16,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_DENY_PIXEL_SHADER_ROOT_ACCESS: Self = Self(
        32,
    );
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAG_ALLOW_STREAM_OUTPUT: Self = Self(64);
    pub const VKD3D_SHADER_ROOT_SIGNATURE_FLAGS_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_signature_desc {
    pub parameter_count: ::core::ffi::c_uint,
    pub parameters: *const vkd3d_shader_root_parameter,
    pub static_sampler_count: ::core::ffi::c_uint,
    pub static_samplers: *const vkd3d_shader_static_sampler_desc,
    pub flags: vkd3d_shader_root_signature_flags,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_root_descriptor_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_root_descriptor_flags {
    pub const VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE: Self = Self(2);
    pub const VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE: Self = Self(
        4,
    );
    pub const VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_STATIC: Self = Self(8);
    pub const VKD3D_SHADER_ROOT_DESCRIPTOR_FLAGS_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_descriptor_range_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_descriptor_range_flags {
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE: Self = Self(1);
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE: Self = Self(2);
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE: Self = Self(
        4,
    );
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_STATIC: Self = Self(8);
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_STATIC_KEEPING_BUFFER_BOUNDS_CHECKS: Self = Self(
        65536,
    );
    pub const VKD3D_SHADER_DESCRIPTOR_RANGE_FLAGS_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_range1 {
    pub range_type: vkd3d_shader_descriptor_type,
    pub descriptor_count: ::core::ffi::c_uint,
    pub base_shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
    pub flags: vkd3d_shader_descriptor_range_flags,
    pub descriptor_table_offset: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_descriptor_table1 {
    pub descriptor_range_count: ::core::ffi::c_uint,
    pub descriptor_ranges: *const vkd3d_shader_descriptor_range1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_descriptor1 {
    pub shader_register: ::core::ffi::c_uint,
    pub register_space: ::core::ffi::c_uint,
    pub flags: vkd3d_shader_root_descriptor_flags,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_parameter1 {
    pub parameter_type: vkd3d_shader_root_parameter_type,
    pub u: C2Rust_Unnamed_3,
    pub shader_visibility: vkd3d_shader_visibility,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_3 {
    pub descriptor_table: vkd3d_shader_root_descriptor_table1,
    pub constants: vkd3d_shader_root_constants,
    pub descriptor: vkd3d_shader_root_descriptor1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_root_signature_desc1 {
    pub parameter_count: ::core::ffi::c_uint,
    pub parameters: *const vkd3d_shader_root_parameter1,
    pub static_sampler_count: ::core::ffi::c_uint,
    pub static_samplers: *const vkd3d_shader_static_sampler_desc,
    pub flags: vkd3d_shader_root_signature_flags,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_root_signature_version(pub ::core::ffi::c_uint);
impl vkd3d_shader_root_signature_version {
    pub const VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0: Self = Self(1);
    pub const VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1: Self = Self(2);
    pub const VKD3D_SHADER_ROOT_SIGNATURE_VERSION_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_versioned_root_signature_desc {
    pub version: vkd3d_shader_root_signature_version,
    pub u: C2Rust_Unnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_4 {
    pub v_1_0: vkd3d_shader_root_signature_desc,
    pub v_1_1: vkd3d_shader_root_signature_desc1,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_resource_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_resource_type {
    pub const VKD3D_SHADER_RESOURCE_NONE: Self = Self(0);
    pub const VKD3D_SHADER_RESOURCE_BUFFER: Self = Self(1);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_1D: Self = Self(2);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2D: Self = Self(3);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DMS: Self = Self(4);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_3D: Self = Self(5);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_CUBE: Self = Self(6);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_1DARRAY: Self = Self(7);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DARRAY: Self = Self(8);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY: Self = Self(9);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY: Self = Self(10);
    pub const VKD3D_SHADER_RESOURCE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_resource_data_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_resource_data_type {
    pub const VKD3D_SHADER_RESOURCE_DATA_NONE: Self = Self(0);
    pub const VKD3D_SHADER_RESOURCE_DATA_UNORM: Self = Self(1);
    pub const VKD3D_SHADER_RESOURCE_DATA_SNORM: Self = Self(2);
    pub const VKD3D_SHADER_RESOURCE_DATA_INT: Self = Self(3);
    pub const VKD3D_SHADER_RESOURCE_DATA_UINT: Self = Self(4);
    pub const VKD3D_SHADER_RESOURCE_DATA_FLOAT: Self = Self(5);
    pub const VKD3D_SHADER_RESOURCE_DATA_MIXED: Self = Self(6);
    pub const VKD3D_SHADER_RESOURCE_DATA_DOUBLE: Self = Self(7);
    pub const VKD3D_SHADER_RESOURCE_DATA_CONTINUED: Self = Self(8);
    pub const VKD3D_SHADER_RESOURCE_DATA_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_descriptor_info_flag(pub ::core::ffi::c_uint);
impl vkd3d_shader_descriptor_info_flag {
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_COUNTER: Self = Self(1);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_READ: Self = Self(2);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE: Self = Self(4);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_ATOMICS: Self = Self(8);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_RAW_BUFFER: Self = Self(16);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_info {
    pub r#type: vkd3d_shader_descriptor_type,
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub resource_type: vkd3d_shader_resource_type,
    pub resource_data_type: vkd3d_shader_resource_data_type,
    pub flags: ::core::ffi::c_uint,
    pub count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_descriptor_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub descriptors: *mut vkd3d_shader_descriptor_info,
    pub descriptor_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_combined_resource_sampler_info {
    pub resource_space: ::core::ffi::c_uint,
    pub resource_index: ::core::ffi::c_uint,
    pub sampler_space: ::core::ffi::c_uint,
    pub sampler_index: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_combined_resource_sampler_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub combined_samplers: *mut vkd3d_shader_combined_resource_sampler_info,
    pub combined_sampler_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_hull_shader_tessellation_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub partitioning: vkd3d_shader_tessellator_partitioning,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_thread_group_size_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub x: ::core::ffi::c_uint,
    pub y: ::core::ffi::c_uint,
    pub z: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_denormal_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_denormal_mode {
    pub const VKD3D_SHADER_DENORMAL_MODE_ANY: Self = Self(0);
    pub const VKD3D_SHADER_DENORMAL_MODE_PRESERVE: Self = Self(1);
    pub const VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO: Self = Self(2);
    pub const VKD3D_SHADER_DENORMAL_MODE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_denormal_mode_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub f16_denormal_mode: vkd3d_shader_denormal_mode,
    pub f32_denormal_mode: vkd3d_shader_denormal_mode,
    pub f64_denormal_mode: vkd3d_shader_denormal_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_d3dbc_source_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub texture_dimensions: [vkd3d_shader_resource_type; 6],
    pub shadow_samplers: uint32_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_component_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_component_type {
    pub const VKD3D_SHADER_COMPONENT_VOID: Self = Self(0);
    pub const VKD3D_SHADER_COMPONENT_UINT: Self = Self(1);
    pub const VKD3D_SHADER_COMPONENT_INT: Self = Self(2);
    pub const VKD3D_SHADER_COMPONENT_FLOAT: Self = Self(3);
    pub const VKD3D_SHADER_COMPONENT_BOOL: Self = Self(4);
    pub const VKD3D_SHADER_COMPONENT_DOUBLE: Self = Self(5);
    pub const VKD3D_SHADER_COMPONENT_UINT64: Self = Self(6);
    pub const VKD3D_SHADER_COMPONENT_INT64: Self = Self(7);
    pub const VKD3D_SHADER_COMPONENT_FLOAT16: Self = Self(8);
    pub const VKD3D_SHADER_COMPONENT_UINT16: Self = Self(9);
    pub const VKD3D_SHADER_COMPONENT_INT16: Self = Self(10);
    pub const VKD3D_SHADER_COMPONENT_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_sysval_semantic(pub ::core::ffi::c_uint);
impl vkd3d_shader_sysval_semantic {
    pub const VKD3D_SHADER_SV_NONE: Self = Self(0);
    pub const VKD3D_SHADER_SV_POSITION: Self = Self(1);
    pub const VKD3D_SHADER_SV_CLIP_DISTANCE: Self = Self(2);
    pub const VKD3D_SHADER_SV_CULL_DISTANCE: Self = Self(3);
    pub const VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX: Self = Self(4);
    pub const VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX: Self = Self(5);
    pub const VKD3D_SHADER_SV_VERTEX_ID: Self = Self(6);
    pub const VKD3D_SHADER_SV_PRIMITIVE_ID: Self = Self(7);
    pub const VKD3D_SHADER_SV_INSTANCE_ID: Self = Self(8);
    pub const VKD3D_SHADER_SV_IS_FRONT_FACE: Self = Self(9);
    pub const VKD3D_SHADER_SV_SAMPLE_INDEX: Self = Self(10);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_QUADEDGE: Self = Self(11);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_QUADINT: Self = Self(12);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_TRIEDGE: Self = Self(13);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_TRIINT: Self = Self(14);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_LINEDET: Self = Self(15);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_LINEDEN: Self = Self(16);
    pub const VKD3D_SHADER_SV_TARGET: Self = Self(64);
    pub const VKD3D_SHADER_SV_DEPTH: Self = Self(65);
    pub const VKD3D_SHADER_SV_COVERAGE: Self = Self(66);
    pub const VKD3D_SHADER_SV_DEPTH_GREATER_EQUAL: Self = Self(67);
    pub const VKD3D_SHADER_SV_DEPTH_LESS_EQUAL: Self = Self(68);
    pub const VKD3D_SHADER_SV_STENCIL_REF: Self = Self(69);
    pub const VKD3D_SHADER_SYSVAL_SEMANTIC_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_minimum_precision(pub ::core::ffi::c_uint);
impl vkd3d_shader_minimum_precision {
    pub const VKD3D_SHADER_MINIMUM_PRECISION_NONE: Self = Self(0);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FLOAT_16: Self = Self(1);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FIXED_8_2: Self = Self(2);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_INT_16: Self = Self(4);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_UINT_16: Self = Self(5);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_signature_element {
    pub semantic_name: *const ::core::ffi::c_char,
    pub semantic_index: ::core::ffi::c_uint,
    pub stream_index: ::core::ffi::c_uint,
    pub sysval_semantic: vkd3d_shader_sysval_semantic,
    pub component_type: vkd3d_shader_component_type,
    pub register_index: ::core::ffi::c_uint,
    pub mask: ::core::ffi::c_uint,
    pub used_mask: ::core::ffi::c_uint,
    pub min_precision: vkd3d_shader_minimum_precision,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_signature {
    pub elements: *mut vkd3d_shader_signature_element,
    pub element_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_signature_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub input: vkd3d_shader_signature,
    pub output: vkd3d_shader_signature,
    pub patch_constant: vkd3d_shader_signature,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_varying_map {
    pub output_signature_index: ::core::ffi::c_uint,
    pub input_register_index: ::core::ffi::c_uint,
    pub input_mask: ::core::ffi::c_uint,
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
pub struct shader_dump_data {
    pub checksum: [uint8_t; 16],
    pub path: *const ::core::ffi::c_char,
    pub profile: *const ::core::ffi::c_char,
    pub source_suffix: *const ::core::ffi::c_char,
    pub target_suffix: *const ::core::ffi::c_char,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct shader_dump_type(pub ::core::ffi::c_uint);
impl shader_dump_type {
    pub const SHADER_DUMP_TYPE_LOG: Self = Self(0);
    pub const SHADER_DUMP_TYPE_PREPROC: Self = Self(1);
    pub const SHADER_DUMP_TYPE_SOURCE: Self = Self(2);
    pub const SHADER_DUMP_TYPE_TARGET: Self = Self(3);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_program {
    pub shader_version: vkd3d_shader_version,
    pub instructions: vkd3d_shader_instruction_array,
    pub input_signature: vsir_signature,
    pub output_signature: vsir_signature,
    pub patch_constant_signature: vsir_signature,
    pub descriptors: vsir_descriptor_info,
    pub tgsms: *mut vsir_tgsm,
    pub tgsm_capacity: size_t,
    pub tgsm_count: size_t,
    pub parameter_count: ::core::ffi::c_uint,
    pub parameters: *const vkd3d_shader_parameter1,
    pub free_parameters: bool,
    pub input_control_point_count: ::core::ffi::c_uint,
    pub output_control_point_count: ::core::ffi::c_uint,
    pub thread_group_size: vsir_thread_group_size,
    pub block_count: ::core::ffi::c_uint,
    pub temp_count: ::core::ffi::c_uint,
    pub ssa_count: ::core::ffi::c_uint,
    pub global_flags: vsir_global_flags,
    pub use_vocp: bool,
    pub has_point_size: bool,
    pub has_point_coord: bool,
    pub has_fog: bool,
    pub diffuse_written_mask: uint8_t,
    pub cf_type: vsir_control_flow_type,
    pub tess_domain: vkd3d_tessellator_domain,
    pub tess_partitioning: vkd3d_shader_tessellator_partitioning,
    pub tess_output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub input_primitive: vkd3d_primitive_type,
    pub output_topology: vkd3d_primitive_type,
    pub vertices_out_count: ::core::ffi::c_uint,
    pub normalisation_level: vsir_normalisation_level,
    pub normalisation_flags: vsir_normalisation_flags,
    pub io_dcls: [uint32_t; 2],
    pub features: vsir_features,
    pub source_files: vkd3d_shader_source_list,
    pub block_names: *mut *const ::core::ffi::c_char,
    pub block_name_count: size_t,
    pub icbs: *mut *mut vkd3d_shader_immediate_constant_buffer,
    pub icb_capacity: size_t,
    pub icb_count: size_t,
    pub src_operands: vkd3d_shader_param_allocator,
    pub dst_operands: vkd3d_shader_param_allocator,
    pub f16_denormal_mode: vkd3d_shader_denormal_mode,
    pub f32_denormal_mode: vkd3d_shader_denormal_mode,
    pub f64_denormal_mode: vkd3d_shader_denormal_mode,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_param_allocator {
    pub head: *mut vkd3d_shader_param_node,
    pub current: *mut vkd3d_shader_param_node,
    pub count: size_t,
    pub stride: size_t,
    pub index: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_param_node {
    pub next: *mut vkd3d_shader_param_node,
    pub param: [uint8_t; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_immediate_constant_buffer {
    pub register_idx: ::core::ffi::c_uint,
    pub data_type: vsir_data_type,
    pub element_count: ::core::ffi::c_uint,
    pub component_count: ::core::ffi::c_uint,
    pub is_null: bool,
    pub data: [uint32_t; 0],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_data_type(pub ::core::ffi::c_uint);
impl vsir_data_type {
    pub const VSIR_DATA_BOOL: Self = Self(0);
    pub const VSIR_DATA_F16: Self = Self(1);
    pub const VSIR_DATA_F32: Self = Self(2);
    pub const VSIR_DATA_F64: Self = Self(3);
    pub const VSIR_DATA_I8: Self = Self(4);
    pub const VSIR_DATA_I16: Self = Self(5);
    pub const VSIR_DATA_I32: Self = Self(6);
    pub const VSIR_DATA_I64: Self = Self(7);
    pub const VSIR_DATA_U8: Self = Self(8);
    pub const VSIR_DATA_U16: Self = Self(9);
    pub const VSIR_DATA_U32: Self = Self(10);
    pub const VSIR_DATA_U64: Self = Self(11);
    pub const VSIR_DATA_SNORM: Self = Self(12);
    pub const VSIR_DATA_UNORM: Self = Self(13);
    pub const VSIR_DATA_OPAQUE: Self = Self(14);
    pub const VSIR_DATA_MIXED: Self = Self(15);
    pub const VSIR_DATA_CONTINUED: Self = Self(16);
    pub const VSIR_DATA_UNUSED: Self = Self(17);
    pub const VSIR_DATA_TYPE_COUNT: Self = Self(18);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_source_list {
    pub sources: *mut *const ::core::ffi::c_char,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_features {
    pub rovs: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_normalisation_flags {
    pub has_descriptor_info: bool,
    pub has_no_modifiers: bool,
    pub normalised_clip_cull_arrays: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_normalisation_level(pub ::core::ffi::c_uint);
impl vsir_normalisation_level {
    pub const VSIR_NORMALISED_SM1: Self = Self(0);
    pub const VSIR_NORMALISED_SM4: Self = Self(1);
    pub const VSIR_NORMALISED_HULL_CONTROL_POINT_IO: Self = Self(2);
    pub const VSIR_NORMALISED_SM6: Self = Self(3);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_primitive_type(pub ::core::ffi::c_uint);
impl vkd3d_primitive_type {
    pub const VKD3D_PT_UNDEFINED: Self = Self(0);
    pub const VKD3D_PT_POINTLIST: Self = Self(1);
    pub const VKD3D_PT_LINELIST: Self = Self(2);
    pub const VKD3D_PT_LINESTRIP: Self = Self(3);
    pub const VKD3D_PT_TRIANGLELIST: Self = Self(4);
    pub const VKD3D_PT_TRIANGLESTRIP: Self = Self(5);
    pub const VKD3D_PT_TRIANGLEFAN: Self = Self(6);
    pub const VKD3D_PT_LINELIST_ADJ: Self = Self(10);
    pub const VKD3D_PT_LINESTRIP_ADJ: Self = Self(11);
    pub const VKD3D_PT_TRIANGLELIST_ADJ: Self = Self(12);
    pub const VKD3D_PT_TRIANGLESTRIP_ADJ: Self = Self(13);
    pub const VKD3D_PT_PATCH: Self = Self(14);
    pub const VKD3D_PT_COUNT: Self = Self(15);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_tessellator_domain(pub ::core::ffi::c_uint);
impl vkd3d_tessellator_domain {
    pub const VKD3D_TESSELLATOR_DOMAIN_INVALID: Self = Self(0);
    pub const VKD3D_TESSELLATOR_DOMAIN_LINE: Self = Self(1);
    pub const VKD3D_TESSELLATOR_DOMAIN_TRIANGLE: Self = Self(2);
    pub const VKD3D_TESSELLATOR_DOMAIN_QUAD: Self = Self(3);
    pub const VKD3D_TESSELLATOR_DOMAIN_COUNT: Self = Self(4);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_control_flow_type(pub ::core::ffi::c_uint);
impl vsir_control_flow_type {
    pub const VSIR_CF_STRUCTURED: Self = Self(0);
    pub const VSIR_CF_BLOCKS: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_global_flags(pub ::core::ffi::c_ulong);
impl vsir_global_flags {
    pub const VKD3DSGF_REFACTORING_ALLOWED: Self = Self(1);
    pub const VKD3DSGF_ENABLE_DOUBLE_PRECISION_FLOAT_OPS: Self = Self(2);
    pub const VKD3DSGF_FORCE_EARLY_DEPTH_STENCIL: Self = Self(4);
    pub const VKD3DSGF_ENABLE_RAW_AND_STRUCTURED_BUFFERS: Self = Self(8);
    pub const VKD3DSGF_SKIP_OPTIMIZATION: Self = Self(16);
    pub const VKD3DSGF_ENABLE_MINIMUM_PRECISION: Self = Self(32);
    pub const VKD3DSGF_ENABLE_11_1_DOUBLE_EXTENSIONS: Self = Self(64);
    pub const VKD3DSGF_ENABLE_11_1_SHADER_EXTENSIONS: Self = Self(128);
    pub const VKD3DSGF_BIND_FOR_DURATION: Self = Self(256);
    pub const VKD3DSGF_ENABLE_VP_AND_RT_ARRAY_INDEX: Self = Self(512);
    pub const VKD3DSGF_ENABLE_INNER_COVERAGE: Self = Self(1024);
    pub const VKD3DSGF_ENABLE_STENCIL_REF: Self = Self(2048);
    pub const VKD3DSGF_ENABLE_TILED_RESOURCE_INTRINSICS: Self = Self(4096);
    pub const VKD3DSGF_ENABLE_RELAXED_TYPED_UAV_FORMATS: Self = Self(8192);
    pub const VKD3DSGF_ENABLE_LVL_9_COMPARISON_FILTERING: Self = Self(16384);
    pub const VKD3DSGF_ENABLE_UP_TO_64_UAVS: Self = Self(32768);
    pub const VKD3DSGF_ENABLE_UAVS_AT_EVERY_STAGE: Self = Self(65536);
    pub const VKD3DSGF_ENABLE_CS4_RAW_STRUCTURED_BUFFERS: Self = Self(131072);
    pub const VKD3DSGF_ENABLE_RASTERIZER_ORDERED_VIEWS: Self = Self(262144);
    pub const VKD3DSGF_ENABLE_WAVE_INTRINSICS: Self = Self(524288);
    pub const VKD3DSGF_ENABLE_INT64: Self = Self(1048576);
    pub const VKD3DSGF_ENABLE_VIEWID: Self = Self(2097152);
    pub const VKD3DSGF_ENABLE_BARYCENTRICS: Self = Self(4194304);
    pub const VKD3DSGF_ENABLE_NATIVE_LOW_PRECISION: Self = Self(8388608);
    pub const VKD3DSGF_ENABLE_SHADINGRATE: Self = Self(16777216);
    pub const VKD3DSGF_ENABLE_RAYTRACING_TIER_1_1: Self = Self(33554432);
    pub const VKD3DSGF_ENABLE_SAMPLER_FEEDBACK: Self = Self(67108864);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_TYPED_RESOURCE: Self = Self(134217728);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_GROUP_SHARED: Self = Self(268435456);
    pub const VKD3DSGF_ENABLE_DERIVATIVES_IN_MESH_AND_AMPLIFICATION_SHADERS: Self = Self(
        536870912,
    );
    pub const VKD3DSGF_ENABLE_RESOURCE_DESCRIPTOR_HEAP_INDEXING: Self = Self(1073741824);
    pub const VKD3DSGF_ENABLE_SAMPLER_DESCRIPTOR_HEAP_INDEXING: Self = Self(2147483648);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_DESCRIPTOR_HEAP_RESOURCE: Self = Self(
        4294967296,
    );
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_thread_group_size {
    pub x: ::core::ffi::c_uint,
    pub y: ::core::ffi::c_uint,
    pub z: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_tgsm {
    pub id: ::core::ffi::c_uint,
    pub alignment: size_t,
    pub byte_count: size_t,
    pub structure_stride: size_t,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_descriptor_info {
    pub descriptors: *mut vsir_descriptor,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_descriptor {
    pub r#type: vkd3d_shader_descriptor_type,
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub register_id: ::core::ffi::c_uint,
    pub resource_type: vkd3d_shader_resource_type,
    pub resource_data_type: vsir_data_type,
    pub flags: ::core::ffi::c_uint,
    pub sample_count: ::core::ffi::c_uint,
    pub buffer_size: ::core::ffi::c_uint,
    pub structure_stride: ::core::ffi::c_uint,
    pub count: ::core::ffi::c_uint,
    pub uav_flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_signature {
    pub elements: *mut vsir_signature_element,
    pub elements_capacity: size_t,
    pub element_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_signature_element {
    pub sort_index: ::core::ffi::c_uint,
    pub semantic_name: *const ::core::ffi::c_char,
    pub semantic_index: ::core::ffi::c_uint,
    pub stream_index: ::core::ffi::c_uint,
    pub sysval_semantic: vkd3d_shader_sysval_semantic,
    pub component_type: vkd3d_shader_component_type,
    pub register_index: ::core::ffi::c_uint,
    pub register_count: ::core::ffi::c_uint,
    pub mask: ::core::ffi::c_uint,
    pub used_mask: ::core::ffi::c_uint,
    pub min_precision: vkd3d_shader_minimum_precision,
    pub interpolation_mode: vkd3d_shader_interpolation_mode,
    pub target_location: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_interpolation_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_interpolation_mode {
    pub const VKD3DSIM_NONE: Self = Self(0);
    pub const VKD3DSIM_CONSTANT: Self = Self(1);
    pub const VKD3DSIM_LINEAR: Self = Self(2);
    pub const VKD3DSIM_LINEAR_CENTROID: Self = Self(3);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE: Self = Self(4);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE_CENTROID: Self = Self(5);
    pub const VKD3DSIM_LINEAR_SAMPLE: Self = Self(6);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE_SAMPLE: Self = Self(7);
    pub const VKD3DSIM_COUNT: Self = Self(8);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_instruction_array {
    pub elements: *mut vkd3d_shader_instruction,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_instruction {
    pub location: vkd3d_shader_location,
    pub opcode: vkd3d_shader_opcode,
    pub flags: uint32_t,
    pub dst_count: size_t,
    pub src_count: size_t,
    pub dst: *mut vsir_dst_operand,
    pub src: *mut vsir_src_operand,
    pub texel_offset: vkd3d_shader_texel_offset,
    pub resource_type: vkd3d_shader_resource_type,
    pub resource_stride: ::core::ffi::c_uint,
    pub resource_data_type: [vsir_data_type; 4],
    pub coissue: bool,
    pub structured: bool,
    pub raw: bool,
    pub predicate: *const vsir_src_operand,
    pub declaration: C2Rust_Unnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_5 {
    pub global_flags: vsir_global_flags,
    pub semantic: vkd3d_shader_semantic,
    pub register_semantic: vkd3d_shader_register_semantic,
    pub primitive_type: vkd3d_shader_primitive_type,
    pub dst: vsir_dst_operand,
    pub cb: vkd3d_shader_constant_buffer,
    pub sampler: vkd3d_shader_sampler,
    pub count: ::core::ffi::c_uint,
    pub index: ::core::ffi::c_uint,
    pub icb: *const vkd3d_shader_immediate_constant_buffer,
    pub raw_resource: vkd3d_shader_raw_resource,
    pub structured_resource: vkd3d_shader_structured_resource,
    pub tgsm_raw: vkd3d_shader_tgsm_raw,
    pub tgsm_structured: vkd3d_shader_tgsm_structured,
    pub thread_group_size: vsir_thread_group_size,
    pub tessellator_domain: vkd3d_tessellator_domain,
    pub tessellator_output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub tessellator_partitioning: vkd3d_shader_tessellator_partitioning,
    pub max_tessellation_factor: ::core::ffi::c_float,
    pub index_range: vkd3d_shader_index_range,
    pub indexable_temp: vkd3d_shader_indexable_temp,
    pub fp: vkd3d_shader_function_table_pointer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_function_table_pointer {
    pub index: ::core::ffi::c_uint,
    pub array_size: ::core::ffi::c_uint,
    pub body_count: ::core::ffi::c_uint,
    pub table_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_indexable_temp {
    pub register_idx: ::core::ffi::c_uint,
    pub register_size: ::core::ffi::c_uint,
    pub alignment: ::core::ffi::c_uint,
    pub data_type: vsir_data_type,
    pub component_count: ::core::ffi::c_uint,
    pub has_function_scope: bool,
    pub initialiser: *const vkd3d_shader_immediate_constant_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_index_range {
    pub dst: vsir_dst_operand,
    pub register_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_dst_operand {
    pub reg: vsir_operand,
    pub write_mask: uint32_t,
    pub modifiers: uint32_t,
    pub shift: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_operand {
    pub r#type: vsir_register_type,
    pub precision: vkd3d_shader_register_precision,
    pub non_uniform: bool,
    pub data_type: vsir_data_type,
    pub idx: [vsir_register_index; 3],
    pub idx_count: ::core::ffi::c_uint,
    pub dimension: vsir_dimension,
    pub alignment: ::core::ffi::c_uint,
    pub u: vsir_immediate_constant,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union vsir_immediate_constant {
    pub immconst_u32: [uint32_t; 4],
    pub immconst_f32: [::core::ffi::c_float; 4],
    pub immconst_u64: [uint64_t; 2],
    pub immconst_f64: [::core::ffi::c_double; 2],
    pub fp_body_idx: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_dimension(pub ::core::ffi::c_uint);
impl vsir_dimension {
    pub const VSIR_DIMENSION_NONE: Self = Self(0);
    pub const VSIR_DIMENSION_SCALAR: Self = Self(1);
    pub const VSIR_DIMENSION_VEC4: Self = Self(2);
    pub const VSIR_DIMENSION_COUNT: Self = Self(3);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_register_index {
    pub rel_addr: *mut vsir_src_operand,
    pub offset: ::core::ffi::c_uint,
    pub is_in_bounds: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_src_operand {
    pub reg: vsir_operand,
    pub swizzle: uint32_t,
    pub modifiers: vkd3d_shader_src_modifier,
    pub owner_index: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_src_modifier(pub ::core::ffi::c_uint);
impl vkd3d_shader_src_modifier {
    pub const VKD3DSPSM_NONE: Self = Self(0);
    pub const VKD3DSPSM_NEG: Self = Self(1);
    pub const VKD3DSPSM_BIAS: Self = Self(2);
    pub const VKD3DSPSM_BIASNEG: Self = Self(3);
    pub const VKD3DSPSM_SIGN: Self = Self(4);
    pub const VKD3DSPSM_SIGNNEG: Self = Self(5);
    pub const VKD3DSPSM_COMP: Self = Self(6);
    pub const VKD3DSPSM_X2: Self = Self(7);
    pub const VKD3DSPSM_X2NEG: Self = Self(8);
    pub const VKD3DSPSM_DZ: Self = Self(9);
    pub const VKD3DSPSM_DW: Self = Self(10);
    pub const VKD3DSPSM_ABS: Self = Self(11);
    pub const VKD3DSPSM_ABSNEG: Self = Self(12);
    pub const VKD3DSPSM_NOT: Self = Self(13);
    pub const VKD3DSPSM_COUNT: Self = Self(14);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_register_precision(pub ::core::ffi::c_uint);
impl vkd3d_shader_register_precision {
    pub const VKD3D_SHADER_REGISTER_PRECISION_DEFAULT: Self = Self(0);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_16: Self = Self(1);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_10: Self = Self(2);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_INT_16: Self = Self(3);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_UINT_16: Self = Self(4);
    pub const VKD3D_SHADER_REGISTER_PRECISION_COUNT: Self = Self(5);
    pub const VKD3D_SHADER_REGISTER_PRECISION_INVALID: Self = Self(4294967295);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_register_type(pub ::core::ffi::c_uint);
impl vsir_register_type {
    pub const VSIR_REGISTER_TEMP: Self = Self(0);
    pub const VSIR_REGISTER_INPUT: Self = Self(1);
    pub const VSIR_REGISTER_CONST: Self = Self(2);
    pub const VSIR_REGISTER_ADDR: Self = Self(3);
    pub const VSIR_REGISTER_TEXTURE: Self = Self(4);
    pub const VSIR_REGISTER_RASTOUT: Self = Self(5);
    pub const VSIR_REGISTER_ATTROUT: Self = Self(6);
    pub const VSIR_REGISTER_TEXCRDOUT: Self = Self(7);
    pub const VSIR_REGISTER_OUTPUT: Self = Self(8);
    pub const VSIR_REGISTER_CONSTINT: Self = Self(9);
    pub const VSIR_REGISTER_COLOROUT: Self = Self(10);
    pub const VSIR_REGISTER_DEPTHOUT: Self = Self(11);
    pub const VSIR_REGISTER_COMBINED_SAMPLER: Self = Self(12);
    pub const VSIR_REGISTER_CONSTBOOL: Self = Self(13);
    pub const VSIR_REGISTER_LOOP: Self = Self(14);
    pub const VSIR_REGISTER_TEMPFLOAT16: Self = Self(15);
    pub const VSIR_REGISTER_MISCTYPE: Self = Self(16);
    pub const VSIR_REGISTER_LABEL: Self = Self(17);
    pub const VSIR_REGISTER_PREDICATE: Self = Self(18);
    pub const VSIR_REGISTER_IMMCONST: Self = Self(19);
    pub const VSIR_REGISTER_IMMCONST64: Self = Self(20);
    pub const VSIR_REGISTER_CONSTBUFFER: Self = Self(21);
    pub const VSIR_REGISTER_IMMCONSTBUFFER: Self = Self(22);
    pub const VSIR_REGISTER_PRIMID: Self = Self(23);
    pub const VSIR_REGISTER_NULL: Self = Self(24);
    pub const VSIR_REGISTER_SAMPLER: Self = Self(25);
    pub const VSIR_REGISTER_RESOURCE: Self = Self(26);
    pub const VSIR_REGISTER_UAV: Self = Self(27);
    pub const VSIR_REGISTER_OUTPOINTID: Self = Self(28);
    pub const VSIR_REGISTER_FORKINSTID: Self = Self(29);
    pub const VSIR_REGISTER_JOININSTID: Self = Self(30);
    pub const VSIR_REGISTER_INCONTROLPOINT: Self = Self(31);
    pub const VSIR_REGISTER_OUTCONTROLPOINT: Self = Self(32);
    pub const VSIR_REGISTER_PATCHCONST: Self = Self(33);
    pub const VSIR_REGISTER_TESSCOORD: Self = Self(34);
    pub const VSIR_REGISTER_GROUPSHAREDMEM: Self = Self(35);
    pub const VSIR_REGISTER_THREADID: Self = Self(36);
    pub const VSIR_REGISTER_THREADGROUPID: Self = Self(37);
    pub const VSIR_REGISTER_LOCALTHREADID: Self = Self(38);
    pub const VSIR_REGISTER_LOCALTHREADINDEX: Self = Self(39);
    pub const VSIR_REGISTER_IDXTEMP: Self = Self(40);
    pub const VSIR_REGISTER_STREAM: Self = Self(41);
    pub const VSIR_REGISTER_FUNCTIONBODY: Self = Self(42);
    pub const VSIR_REGISTER_FUNCTIONPOINTER: Self = Self(43);
    pub const VSIR_REGISTER_COVERAGE: Self = Self(44);
    pub const VSIR_REGISTER_SAMPLEMASK: Self = Self(45);
    pub const VSIR_REGISTER_GSINSTID: Self = Self(46);
    pub const VSIR_REGISTER_DEPTHOUTGE: Self = Self(47);
    pub const VSIR_REGISTER_DEPTHOUTLE: Self = Self(48);
    pub const VSIR_REGISTER_RASTERIZER: Self = Self(49);
    pub const VSIR_REGISTER_OUTSTENCILREF: Self = Self(50);
    pub const VSIR_REGISTER_UNDEF: Self = Self(51);
    pub const VSIR_REGISTER_SSA: Self = Self(52);
    pub const VSIR_REGISTER_WAVELANECOUNT: Self = Self(53);
    pub const VSIR_REGISTER_WAVELANEINDEX: Self = Self(54);
    pub const VSIR_REGISTER_PARAMETER: Self = Self(55);
    pub const VSIR_REGISTER_POINT_COORD: Self = Self(56);
    pub const VSIR_REGISTER_OUT_POINT_SIZE: Self = Self(57);
    pub const VSIR_REGISTER_TYPE_COUNT: Self = Self(58);
    pub const VSIR_REGISTER_INVALID: Self = Self(4294967295);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_tgsm_structured {
    pub reg: vsir_dst_operand,
    pub alignment: ::core::ffi::c_uint,
    pub byte_stride: ::core::ffi::c_uint,
    pub structure_count: ::core::ffi::c_uint,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_tgsm_raw {
    pub reg: vsir_dst_operand,
    pub alignment: ::core::ffi::c_uint,
    pub byte_count: ::core::ffi::c_uint,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_structured_resource {
    pub resource: vkd3d_shader_resource,
    pub byte_stride: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_resource {
    pub reg: vsir_dst_operand,
    pub range: vsir_register_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_register_range {
    pub space: ::core::ffi::c_uint,
    pub first: ::core::ffi::c_uint,
    pub last: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_raw_resource {
    pub resource: vkd3d_shader_resource,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_sampler {
    pub src: vsir_src_operand,
    pub range: vsir_register_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_constant_buffer {
    pub src: vsir_src_operand,
    pub size: ::core::ffi::c_uint,
    pub range: vsir_register_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_primitive_type {
    pub r#type: vkd3d_primitive_type,
    pub patch_vertex_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_register_semantic {
    pub reg: vsir_dst_operand,
    pub sysval_semantic: vkd3d_shader_input_sysval_semantic,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_input_sysval_semantic(pub ::core::ffi::c_uint);
impl vkd3d_shader_input_sysval_semantic {
    pub const VKD3D_SIV_NONE: Self = Self(0);
    pub const VKD3D_SIV_POSITION: Self = Self(1);
    pub const VKD3D_SIV_CLIP_DISTANCE: Self = Self(2);
    pub const VKD3D_SIV_CULL_DISTANCE: Self = Self(3);
    pub const VKD3D_SIV_RENDER_TARGET_ARRAY_INDEX: Self = Self(4);
    pub const VKD3D_SIV_VIEWPORT_ARRAY_INDEX: Self = Self(5);
    pub const VKD3D_SIV_VERTEX_ID: Self = Self(6);
    pub const VKD3D_SIV_PRIMITIVE_ID: Self = Self(7);
    pub const VKD3D_SIV_INSTANCE_ID: Self = Self(8);
    pub const VKD3D_SIV_IS_FRONT_FACE: Self = Self(9);
    pub const VKD3D_SIV_SAMPLE_INDEX: Self = Self(10);
    pub const VKD3D_SIV_QUAD_U0_TESS_FACTOR: Self = Self(11);
    pub const VKD3D_SIV_QUAD_V0_TESS_FACTOR: Self = Self(12);
    pub const VKD3D_SIV_QUAD_U1_TESS_FACTOR: Self = Self(13);
    pub const VKD3D_SIV_QUAD_V1_TESS_FACTOR: Self = Self(14);
    pub const VKD3D_SIV_QUAD_U_INNER_TESS_FACTOR: Self = Self(15);
    pub const VKD3D_SIV_QUAD_V_INNER_TESS_FACTOR: Self = Self(16);
    pub const VKD3D_SIV_TRIANGLE_U_TESS_FACTOR: Self = Self(17);
    pub const VKD3D_SIV_TRIANGLE_V_TESS_FACTOR: Self = Self(18);
    pub const VKD3D_SIV_TRIANGLE_W_TESS_FACTOR: Self = Self(19);
    pub const VKD3D_SIV_TRIANGLE_INNER_TESS_FACTOR: Self = Self(20);
    pub const VKD3D_SIV_LINE_DETAIL_TESS_FACTOR: Self = Self(21);
    pub const VKD3D_SIV_LINE_DENSITY_TESS_FACTOR: Self = Self(22);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_semantic {
    pub usage: vkd3d_decl_usage,
    pub usage_idx: ::core::ffi::c_uint,
    pub resource_type: vkd3d_shader_resource_type,
    pub sample_count: ::core::ffi::c_uint,
    pub resource_data_type: [vsir_data_type; 4],
    pub resource: vkd3d_shader_resource,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_decl_usage(pub ::core::ffi::c_uint);
impl vkd3d_decl_usage {
    pub const VKD3D_DECL_USAGE_POSITION: Self = Self(0);
    pub const VKD3D_DECL_USAGE_BLEND_WEIGHT: Self = Self(1);
    pub const VKD3D_DECL_USAGE_BLEND_INDICES: Self = Self(2);
    pub const VKD3D_DECL_USAGE_NORMAL: Self = Self(3);
    pub const VKD3D_DECL_USAGE_PSIZE: Self = Self(4);
    pub const VKD3D_DECL_USAGE_TEXCOORD: Self = Self(5);
    pub const VKD3D_DECL_USAGE_TANGENT: Self = Self(6);
    pub const VKD3D_DECL_USAGE_BINORMAL: Self = Self(7);
    pub const VKD3D_DECL_USAGE_TESS_FACTOR: Self = Self(8);
    pub const VKD3D_DECL_USAGE_POSITIONT: Self = Self(9);
    pub const VKD3D_DECL_USAGE_COLOR: Self = Self(10);
    pub const VKD3D_DECL_USAGE_FOG: Self = Self(11);
    pub const VKD3D_DECL_USAGE_DEPTH: Self = Self(12);
    pub const VKD3D_DECL_USAGE_SAMPLE: Self = Self(13);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_texel_offset {
    pub u: ::core::ffi::c_schar,
    pub v: ::core::ffi::c_schar,
    pub w: ::core::ffi::c_schar,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_opcode(pub ::core::ffi::c_uint);
impl vkd3d_shader_opcode {
    pub const VSIR_OP_ABS: Self = Self(0);
    pub const VSIR_OP_ACOS: Self = Self(1);
    pub const VSIR_OP_ADD: Self = Self(2);
    pub const VSIR_OP_AND: Self = Self(3);
    pub const VSIR_OP_ASIN: Self = Self(4);
    pub const VSIR_OP_ATAN: Self = Self(5);
    pub const VSIR_OP_ATOMIC_AND: Self = Self(6);
    pub const VSIR_OP_ATOMIC_CMP_STORE: Self = Self(7);
    pub const VSIR_OP_ATOMIC_IADD: Self = Self(8);
    pub const VSIR_OP_ATOMIC_IMAX: Self = Self(9);
    pub const VSIR_OP_ATOMIC_IMIN: Self = Self(10);
    pub const VSIR_OP_ATOMIC_OR: Self = Self(11);
    pub const VSIR_OP_ATOMIC_UMAX: Self = Self(12);
    pub const VSIR_OP_ATOMIC_UMIN: Self = Self(13);
    pub const VSIR_OP_ATOMIC_XOR: Self = Self(14);
    pub const VSIR_OP_BEM: Self = Self(15);
    pub const VSIR_OP_BFI: Self = Self(16);
    pub const VSIR_OP_BFREV: Self = Self(17);
    pub const VSIR_OP_BRANCH: Self = Self(18);
    pub const VSIR_OP_BREAK: Self = Self(19);
    pub const VSIR_OP_BREAKC: Self = Self(20);
    pub const VSIR_OP_BREAKP: Self = Self(21);
    pub const VSIR_OP_BUFINFO: Self = Self(22);
    pub const VSIR_OP_CALL: Self = Self(23);
    pub const VSIR_OP_CALLNZ: Self = Self(24);
    pub const VSIR_OP_CASE: Self = Self(25);
    pub const VSIR_OP_CHECK_ACCESS_FULLY_MAPPED: Self = Self(26);
    pub const VSIR_OP_CMP: Self = Self(27);
    pub const VSIR_OP_CND: Self = Self(28);
    pub const VSIR_OP_CONTINUE: Self = Self(29);
    pub const VSIR_OP_CONTINUEP: Self = Self(30);
    pub const VSIR_OP_COS: Self = Self(31);
    pub const VSIR_OP_COUNTBITS: Self = Self(32);
    pub const VSIR_OP_CRS: Self = Self(33);
    pub const VSIR_OP_CUT: Self = Self(34);
    pub const VSIR_OP_CUT_STREAM: Self = Self(35);
    pub const VSIR_OP_DADD: Self = Self(36);
    pub const VSIR_OP_DCL: Self = Self(37);
    pub const VSIR_OP_DCL_CONSTANT_BUFFER: Self = Self(38);
    pub const VSIR_OP_DCL_FUNCTION_BODY: Self = Self(39);
    pub const VSIR_OP_DCL_FUNCTION_TABLE: Self = Self(40);
    pub const VSIR_OP_DCL_GLOBAL_FLAGS: Self = Self(41);
    pub const VSIR_OP_DCL_GS_INSTANCES: Self = Self(42);
    pub const VSIR_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT: Self = Self(43);
    pub const VSIR_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT: Self = Self(44);
    pub const VSIR_OP_DCL_HS_MAX_TESSFACTOR: Self = Self(45);
    pub const VSIR_OP_DCL_IMMEDIATE_CONSTANT_BUFFER: Self = Self(46);
    pub const VSIR_OP_DCL_INDEX_RANGE: Self = Self(47);
    pub const VSIR_OP_DCL_INDEXABLE_TEMP: Self = Self(48);
    pub const VSIR_OP_DCL_INPUT: Self = Self(49);
    pub const VSIR_OP_DCL_INPUT_CONTROL_POINT_COUNT: Self = Self(50);
    pub const VSIR_OP_DCL_INPUT_PRIMITIVE: Self = Self(51);
    pub const VSIR_OP_DCL_INPUT_PS: Self = Self(52);
    pub const VSIR_OP_DCL_INPUT_PS_SGV: Self = Self(53);
    pub const VSIR_OP_DCL_INPUT_PS_SIV: Self = Self(54);
    pub const VSIR_OP_DCL_INPUT_SGV: Self = Self(55);
    pub const VSIR_OP_DCL_INPUT_SIV: Self = Self(56);
    pub const VSIR_OP_DCL_INTERFACE: Self = Self(57);
    pub const VSIR_OP_DCL_OUTPUT: Self = Self(58);
    pub const VSIR_OP_DCL_OUTPUT_CONTROL_POINT_COUNT: Self = Self(59);
    pub const VSIR_OP_DCL_OUTPUT_SGV: Self = Self(60);
    pub const VSIR_OP_DCL_OUTPUT_SIV: Self = Self(61);
    pub const VSIR_OP_DCL_OUTPUT_TOPOLOGY: Self = Self(62);
    pub const VSIR_OP_DCL_RESOURCE_RAW: Self = Self(63);
    pub const VSIR_OP_DCL_RESOURCE_STRUCTURED: Self = Self(64);
    pub const VSIR_OP_DCL_SAMPLER: Self = Self(65);
    pub const VSIR_OP_DCL_STREAM: Self = Self(66);
    pub const VSIR_OP_DCL_TEMPS: Self = Self(67);
    pub const VSIR_OP_DCL_TESSELLATOR_DOMAIN: Self = Self(68);
    pub const VSIR_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE: Self = Self(69);
    pub const VSIR_OP_DCL_TESSELLATOR_PARTITIONING: Self = Self(70);
    pub const VSIR_OP_DCL_TGSM_RAW: Self = Self(71);
    pub const VSIR_OP_DCL_TGSM_STRUCTURED: Self = Self(72);
    pub const VSIR_OP_DCL_THREAD_GROUP: Self = Self(73);
    pub const VSIR_OP_DCL_UAV_RAW: Self = Self(74);
    pub const VSIR_OP_DCL_UAV_STRUCTURED: Self = Self(75);
    pub const VSIR_OP_DCL_UAV_TYPED: Self = Self(76);
    pub const VSIR_OP_DCL_VERTICES_OUT: Self = Self(77);
    pub const VSIR_OP_DDIV: Self = Self(78);
    pub const VSIR_OP_DEF: Self = Self(79);
    pub const VSIR_OP_DEFAULT: Self = Self(80);
    pub const VSIR_OP_DEFB: Self = Self(81);
    pub const VSIR_OP_DEFI: Self = Self(82);
    pub const VSIR_OP_DEQO: Self = Self(83);
    pub const VSIR_OP_DFMA: Self = Self(84);
    pub const VSIR_OP_DGEO: Self = Self(85);
    pub const VSIR_OP_DISCARD: Self = Self(86);
    pub const VSIR_OP_DIV: Self = Self(87);
    pub const VSIR_OP_DLT: Self = Self(88);
    pub const VSIR_OP_DMAX: Self = Self(89);
    pub const VSIR_OP_DMIN: Self = Self(90);
    pub const VSIR_OP_DMOV: Self = Self(91);
    pub const VSIR_OP_DMOVC: Self = Self(92);
    pub const VSIR_OP_DMUL: Self = Self(93);
    pub const VSIR_OP_DNE: Self = Self(94);
    pub const VSIR_OP_DP2: Self = Self(95);
    pub const VSIR_OP_DP2ADD: Self = Self(96);
    pub const VSIR_OP_DP3: Self = Self(97);
    pub const VSIR_OP_DP4: Self = Self(98);
    pub const VSIR_OP_DRCP: Self = Self(99);
    pub const VSIR_OP_DST: Self = Self(100);
    pub const VSIR_OP_DSX: Self = Self(101);
    pub const VSIR_OP_DSX_COARSE: Self = Self(102);
    pub const VSIR_OP_DSX_FINE: Self = Self(103);
    pub const VSIR_OP_DSY: Self = Self(104);
    pub const VSIR_OP_DSY_COARSE: Self = Self(105);
    pub const VSIR_OP_DSY_FINE: Self = Self(106);
    pub const VSIR_OP_DTOF: Self = Self(107);
    pub const VSIR_OP_DTOI: Self = Self(108);
    pub const VSIR_OP_DTOU: Self = Self(109);
    pub const VSIR_OP_ELSE: Self = Self(110);
    pub const VSIR_OP_EMIT: Self = Self(111);
    pub const VSIR_OP_EMIT_STREAM: Self = Self(112);
    pub const VSIR_OP_ENDIF: Self = Self(113);
    pub const VSIR_OP_ENDLOOP: Self = Self(114);
    pub const VSIR_OP_ENDREP: Self = Self(115);
    pub const VSIR_OP_ENDSWITCH: Self = Self(116);
    pub const VSIR_OP_EQO: Self = Self(117);
    pub const VSIR_OP_EQU: Self = Self(118);
    pub const VSIR_OP_EVAL_CENTROID: Self = Self(119);
    pub const VSIR_OP_EVAL_SAMPLE_INDEX: Self = Self(120);
    pub const VSIR_OP_EXP: Self = Self(121);
    pub const VSIR_OP_EXPP: Self = Self(122);
    pub const VSIR_OP_F16TOF32: Self = Self(123);
    pub const VSIR_OP_F32TOF16: Self = Self(124);
    pub const VSIR_OP_FCALL: Self = Self(125);
    pub const VSIR_OP_FIRSTBIT_HI: Self = Self(126);
    pub const VSIR_OP_FIRSTBIT_LO: Self = Self(127);
    pub const VSIR_OP_FIRSTBIT_SHI: Self = Self(128);
    pub const VSIR_OP_FRC: Self = Self(129);
    pub const VSIR_OP_FREM: Self = Self(130);
    pub const VSIR_OP_FTOD: Self = Self(131);
    pub const VSIR_OP_FTOI: Self = Self(132);
    pub const VSIR_OP_FTOU: Self = Self(133);
    pub const VSIR_OP_GATHER4: Self = Self(134);
    pub const VSIR_OP_GATHER4_C: Self = Self(135);
    pub const VSIR_OP_GATHER4_C_S: Self = Self(136);
    pub const VSIR_OP_GATHER4_PO: Self = Self(137);
    pub const VSIR_OP_GATHER4_PO_C: Self = Self(138);
    pub const VSIR_OP_GATHER4_PO_C_S: Self = Self(139);
    pub const VSIR_OP_GATHER4_PO_S: Self = Self(140);
    pub const VSIR_OP_GATHER4_S: Self = Self(141);
    pub const VSIR_OP_GEO: Self = Self(142);
    pub const VSIR_OP_GEU: Self = Self(143);
    pub const VSIR_OP_HCOS: Self = Self(144);
    pub const VSIR_OP_HS_CONTROL_POINT_PHASE: Self = Self(145);
    pub const VSIR_OP_HS_DECLS: Self = Self(146);
    pub const VSIR_OP_HS_FORK_PHASE: Self = Self(147);
    pub const VSIR_OP_HS_JOIN_PHASE: Self = Self(148);
    pub const VSIR_OP_HSIN: Self = Self(149);
    pub const VSIR_OP_HTAN: Self = Self(150);
    pub const VSIR_OP_IADD: Self = Self(151);
    pub const VSIR_OP_IBFE: Self = Self(152);
    pub const VSIR_OP_IDIV: Self = Self(153);
    pub const VSIR_OP_IEQ: Self = Self(154);
    pub const VSIR_OP_IF: Self = Self(155);
    pub const VSIR_OP_IFC: Self = Self(156);
    pub const VSIR_OP_IGE: Self = Self(157);
    pub const VSIR_OP_ILOG2: Self = Self(158);
    pub const VSIR_OP_ILT: Self = Self(159);
    pub const VSIR_OP_IMAD: Self = Self(160);
    pub const VSIR_OP_IMAX: Self = Self(161);
    pub const VSIR_OP_IMIN: Self = Self(162);
    pub const VSIR_OP_IMM_ATOMIC_ALLOC: Self = Self(163);
    pub const VSIR_OP_IMM_ATOMIC_AND: Self = Self(164);
    pub const VSIR_OP_IMM_ATOMIC_CMP_EXCH: Self = Self(165);
    pub const VSIR_OP_IMM_ATOMIC_CONSUME: Self = Self(166);
    pub const VSIR_OP_IMM_ATOMIC_EXCH: Self = Self(167);
    pub const VSIR_OP_IMM_ATOMIC_IADD: Self = Self(168);
    pub const VSIR_OP_IMM_ATOMIC_IMAX: Self = Self(169);
    pub const VSIR_OP_IMM_ATOMIC_IMIN: Self = Self(170);
    pub const VSIR_OP_IMM_ATOMIC_OR: Self = Self(171);
    pub const VSIR_OP_IMM_ATOMIC_UMAX: Self = Self(172);
    pub const VSIR_OP_IMM_ATOMIC_UMIN: Self = Self(173);
    pub const VSIR_OP_IMM_ATOMIC_XOR: Self = Self(174);
    pub const VSIR_OP_IMUL: Self = Self(175);
    pub const VSIR_OP_IMUL_LOW: Self = Self(176);
    pub const VSIR_OP_INE: Self = Self(177);
    pub const VSIR_OP_INEG: Self = Self(178);
    pub const VSIR_OP_IREM: Self = Self(179);
    pub const VSIR_OP_ISFINITE: Self = Self(180);
    pub const VSIR_OP_ISHL: Self = Self(181);
    pub const VSIR_OP_ISHR: Self = Self(182);
    pub const VSIR_OP_ISINF: Self = Self(183);
    pub const VSIR_OP_ISNAN: Self = Self(184);
    pub const VSIR_OP_ITOD: Self = Self(185);
    pub const VSIR_OP_ITOF: Self = Self(186);
    pub const VSIR_OP_ITOI: Self = Self(187);
    pub const VSIR_OP_LABEL: Self = Self(188);
    pub const VSIR_OP_LD: Self = Self(189);
    pub const VSIR_OP_LD2DMS: Self = Self(190);
    pub const VSIR_OP_LD2DMS_S: Self = Self(191);
    pub const VSIR_OP_LD_RAW: Self = Self(192);
    pub const VSIR_OP_LD_RAW_S: Self = Self(193);
    pub const VSIR_OP_LD_S: Self = Self(194);
    pub const VSIR_OP_LD_STRUCTURED: Self = Self(195);
    pub const VSIR_OP_LD_STRUCTURED_S: Self = Self(196);
    pub const VSIR_OP_LD_UAV_TYPED: Self = Self(197);
    pub const VSIR_OP_LD_UAV_TYPED_S: Self = Self(198);
    pub const VSIR_OP_LIT: Self = Self(199);
    pub const VSIR_OP_LOD: Self = Self(200);
    pub const VSIR_OP_LOG: Self = Self(201);
    pub const VSIR_OP_LOGP: Self = Self(202);
    pub const VSIR_OP_LOOP: Self = Self(203);
    pub const VSIR_OP_LRP: Self = Self(204);
    pub const VSIR_OP_LTO: Self = Self(205);
    pub const VSIR_OP_LTU: Self = Self(206);
    pub const VSIR_OP_M3x2: Self = Self(207);
    pub const VSIR_OP_M3x3: Self = Self(208);
    pub const VSIR_OP_M3x4: Self = Self(209);
    pub const VSIR_OP_M4x3: Self = Self(210);
    pub const VSIR_OP_M4x4: Self = Self(211);
    pub const VSIR_OP_MAD: Self = Self(212);
    pub const VSIR_OP_MAX: Self = Self(213);
    pub const VSIR_OP_MIN: Self = Self(214);
    pub const VSIR_OP_MOV: Self = Self(215);
    pub const VSIR_OP_MOVA: Self = Self(216);
    pub const VSIR_OP_MOVC: Self = Self(217);
    pub const VSIR_OP_MSAD: Self = Self(218);
    pub const VSIR_OP_MUL: Self = Self(219);
    pub const VSIR_OP_NEG: Self = Self(220);
    pub const VSIR_OP_NEO: Self = Self(221);
    pub const VSIR_OP_NEU: Self = Self(222);
    pub const VSIR_OP_NOP: Self = Self(223);
    pub const VSIR_OP_NOT: Self = Self(224);
    pub const VSIR_OP_NRM: Self = Self(225);
    pub const VSIR_OP_OR: Self = Self(226);
    pub const VSIR_OP_ORD: Self = Self(227);
    pub const VSIR_OP_PHASE: Self = Self(228);
    pub const VSIR_OP_PHI: Self = Self(229);
    pub const VSIR_OP_POW: Self = Self(230);
    pub const VSIR_OP_QUAD_READ_ACROSS_D: Self = Self(231);
    pub const VSIR_OP_QUAD_READ_ACROSS_X: Self = Self(232);
    pub const VSIR_OP_QUAD_READ_ACROSS_Y: Self = Self(233);
    pub const VSIR_OP_QUAD_READ_LANE_AT: Self = Self(234);
    pub const VSIR_OP_RCP: Self = Self(235);
    pub const VSIR_OP_REP: Self = Self(236);
    pub const VSIR_OP_RESINFO: Self = Self(237);
    pub const VSIR_OP_RET: Self = Self(238);
    pub const VSIR_OP_RETP: Self = Self(239);
    pub const VSIR_OP_ROUND_NE: Self = Self(240);
    pub const VSIR_OP_ROUND_NI: Self = Self(241);
    pub const VSIR_OP_ROUND_PI: Self = Self(242);
    pub const VSIR_OP_ROUND_Z: Self = Self(243);
    pub const VSIR_OP_RSQ: Self = Self(244);
    pub const VSIR_OP_SAMPLE: Self = Self(245);
    pub const VSIR_OP_SAMPLE_B: Self = Self(246);
    pub const VSIR_OP_SAMPLE_B_CL_S: Self = Self(247);
    pub const VSIR_OP_SAMPLE_C: Self = Self(248);
    pub const VSIR_OP_SAMPLE_C_CL_S: Self = Self(249);
    pub const VSIR_OP_SAMPLE_C_LZ: Self = Self(250);
    pub const VSIR_OP_SAMPLE_C_LZ_S: Self = Self(251);
    pub const VSIR_OP_SAMPLE_CL_S: Self = Self(252);
    pub const VSIR_OP_SAMPLE_GRAD: Self = Self(253);
    pub const VSIR_OP_SAMPLE_GRAD_CL_S: Self = Self(254);
    pub const VSIR_OP_SAMPLE_INFO: Self = Self(255);
    pub const VSIR_OP_SAMPLE_LOD: Self = Self(256);
    pub const VSIR_OP_SAMPLE_LOD_S: Self = Self(257);
    pub const VSIR_OP_SAMPLE_POS: Self = Self(258);
    pub const VSIR_OP_SATURATE: Self = Self(259);
    pub const VSIR_OP_SETP: Self = Self(260);
    pub const VSIR_OP_SGE: Self = Self(261);
    pub const VSIR_OP_SGN: Self = Self(262);
    pub const VSIR_OP_SIN: Self = Self(263);
    pub const VSIR_OP_SINCOS: Self = Self(264);
    pub const VSIR_OP_SLT: Self = Self(265);
    pub const VSIR_OP_SQRT: Self = Self(266);
    pub const VSIR_OP_STORE_RAW: Self = Self(267);
    pub const VSIR_OP_STORE_STRUCTURED: Self = Self(268);
    pub const VSIR_OP_STORE_UAV_TYPED: Self = Self(269);
    pub const VSIR_OP_SUB: Self = Self(270);
    pub const VSIR_OP_SWAPC: Self = Self(271);
    pub const VSIR_OP_SWITCH: Self = Self(272);
    pub const VSIR_OP_SWITCH_MONOLITHIC: Self = Self(273);
    pub const VSIR_OP_SYNC: Self = Self(274);
    pub const VSIR_OP_TAN: Self = Self(275);
    pub const VSIR_OP_TEX: Self = Self(276);
    pub const VSIR_OP_TEXBEM: Self = Self(277);
    pub const VSIR_OP_TEXBEML: Self = Self(278);
    pub const VSIR_OP_TEXCOORD: Self = Self(279);
    pub const VSIR_OP_TEXCRD: Self = Self(280);
    pub const VSIR_OP_TEXDEPTH: Self = Self(281);
    pub const VSIR_OP_TEXDP3: Self = Self(282);
    pub const VSIR_OP_TEXDP3TEX: Self = Self(283);
    pub const VSIR_OP_TEXKILL: Self = Self(284);
    pub const VSIR_OP_TEXLD: Self = Self(285);
    pub const VSIR_OP_TEXLDD: Self = Self(286);
    pub const VSIR_OP_TEXLDL: Self = Self(287);
    pub const VSIR_OP_TEXM3x2DEPTH: Self = Self(288);
    pub const VSIR_OP_TEXM3x2PAD: Self = Self(289);
    pub const VSIR_OP_TEXM3x2TEX: Self = Self(290);
    pub const VSIR_OP_TEXM3x3: Self = Self(291);
    pub const VSIR_OP_TEXM3x3DIFF: Self = Self(292);
    pub const VSIR_OP_TEXM3x3PAD: Self = Self(293);
    pub const VSIR_OP_TEXM3x3SPEC: Self = Self(294);
    pub const VSIR_OP_TEXM3x3TEX: Self = Self(295);
    pub const VSIR_OP_TEXM3x3VSPEC: Self = Self(296);
    pub const VSIR_OP_TEXREG2AR: Self = Self(297);
    pub const VSIR_OP_TEXREG2GB: Self = Self(298);
    pub const VSIR_OP_TEXREG2RGB: Self = Self(299);
    pub const VSIR_OP_UBFE: Self = Self(300);
    pub const VSIR_OP_UDIV: Self = Self(301);
    pub const VSIR_OP_UDIV_SIMPLE: Self = Self(302);
    pub const VSIR_OP_UGE: Self = Self(303);
    pub const VSIR_OP_ULOG2: Self = Self(304);
    pub const VSIR_OP_ULT: Self = Self(305);
    pub const VSIR_OP_UMAX: Self = Self(306);
    pub const VSIR_OP_UMIN: Self = Self(307);
    pub const VSIR_OP_UMUL: Self = Self(308);
    pub const VSIR_OP_UNO: Self = Self(309);
    pub const VSIR_OP_UREM: Self = Self(310);
    pub const VSIR_OP_USHR: Self = Self(311);
    pub const VSIR_OP_UTOD: Self = Self(312);
    pub const VSIR_OP_UTOF: Self = Self(313);
    pub const VSIR_OP_UTOU: Self = Self(314);
    pub const VSIR_OP_WAVE_ACTIVE_ALL_EQUAL: Self = Self(315);
    pub const VSIR_OP_WAVE_ACTIVE_BALLOT: Self = Self(316);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_AND: Self = Self(317);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_OR: Self = Self(318);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_XOR: Self = Self(319);
    pub const VSIR_OP_WAVE_ALL_BIT_COUNT: Self = Self(320);
    pub const VSIR_OP_WAVE_ALL_TRUE: Self = Self(321);
    pub const VSIR_OP_WAVE_ANY_TRUE: Self = Self(322);
    pub const VSIR_OP_WAVE_IS_FIRST_LANE: Self = Self(323);
    pub const VSIR_OP_WAVE_OP_ADD: Self = Self(324);
    pub const VSIR_OP_WAVE_OP_IMAX: Self = Self(325);
    pub const VSIR_OP_WAVE_OP_IMIN: Self = Self(326);
    pub const VSIR_OP_WAVE_OP_MAX: Self = Self(327);
    pub const VSIR_OP_WAVE_OP_MIN: Self = Self(328);
    pub const VSIR_OP_WAVE_OP_MUL: Self = Self(329);
    pub const VSIR_OP_WAVE_OP_UMAX: Self = Self(330);
    pub const VSIR_OP_WAVE_OP_UMIN: Self = Self(331);
    pub const VSIR_OP_WAVE_PREFIX_BIT_COUNT: Self = Self(332);
    pub const VSIR_OP_WAVE_READ_LANE_AT: Self = Self(333);
    pub const VSIR_OP_WAVE_READ_LANE_FIRST: Self = Self(334);
    pub const VSIR_OP_XOR: Self = Self(335);
    pub const VSIR_OP_INVALID: Self = Self(336);
    pub const VSIR_OP_COUNT: Self = Self(337);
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
pub struct vkd3d_shader_version {
    pub r#type: vkd3d_shader_type,
    pub major: uint8_t,
    pub minor: uint8_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_type {
    pub const VKD3D_SHADER_TYPE_PIXEL: Self = Self(0);
    pub const VKD3D_SHADER_TYPE_VERTEX: Self = Self(1);
    pub const VKD3D_SHADER_TYPE_GEOMETRY: Self = Self(2);
    pub const VKD3D_SHADER_TYPE_HULL: Self = Self(3);
    pub const VKD3D_SHADER_TYPE_DOMAIN: Self = Self(4);
    pub const VKD3D_SHADER_TYPE_GRAPHICS_COUNT: Self = Self(5);
    pub const VKD3D_SHADER_TYPE_COMPUTE: Self = Self(5);
    pub const VKD3D_SHADER_TYPE_EFFECT: Self = Self(6);
    pub const VKD3D_SHADER_TYPE_TEXTURE: Self = Self(7);
    pub const VKD3D_SHADER_TYPE_LIBRARY: Self = Self(8);
    pub const VKD3D_SHADER_TYPE_COUNT: Self = Self(9);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_context {
    pub compile_info: vsir_compile_info,
    pub version: *const vkd3d_shader_version,
    pub d3dbc_source_info: *const vkd3d_shader_d3dbc_source_info,
    pub scan_descriptor_info: *mut vsir_descriptor_info,
    pub message_context: *mut vkd3d_shader_message_context,
    pub location: vkd3d_shader_location,
    pub cf_info: *mut vkd3d_shader_cf_info,
    pub cf_info_size: size_t,
    pub cf_info_count: size_t,
    pub combined_sampler_info: *mut vkd3d_shader_scan_combined_resource_sampler_info,
    pub combined_samplers_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_cf_info {
    pub r#type: C2Rust_Unnamed_6,
    pub inside_block: bool,
    pub has_default: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed_6(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed_6 {
    pub const VKD3D_SHADER_BLOCK_IF: Self = Self(0);
    pub const VKD3D_SHADER_BLOCK_LOOP: Self = Self(1);
    pub const VKD3D_SHADER_BLOCK_REP: Self = Self(2);
    pub const VKD3D_SHADER_BLOCK_SWITCH: Self = Self(3);
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct vsir_compile_info {
    pub formatting: vkd3d_shader_compile_option_formatting_flags,
    pub api_version: vkd3d_shader_api_version,
    pub matrix_majority: vkd3d_shader_compile_option_pack_matrix_order,
    pub denormal_mode_f16: vkd3d_shader_denormal_mode,
    pub denormal_mode_f32: vkd3d_shader_denormal_mode,
    pub denormal_mode_f64: vkd3d_shader_denormal_mode,
    #[bitfield(name = "strip_debug", ty = "uint32_t", bits = "0..=0")]
    #[bitfield(name = "ssbo_uavs", ty = "uint32_t", bits = "1..=1")]
    #[bitfield(name = "uav_read_without_format", ty = "uint32_t", bits = "2..=2")]
    #[bitfield(name = "write_tess_geom_point_size", ty = "uint32_t", bits = "3..=3")]
    #[bitfield(name = "map_semantic_names", ty = "uint32_t", bits = "4..=4")]
    #[bitfield(name = "double_as_float_alias", ty = "uint32_t", bits = "5..=5")]
    #[bitfield(name = "const_global_uniforms", ty = "uint32_t", bits = "6..=6")]
    #[bitfield(name = "allow_half_globals", ty = "uint32_t", bits = "7..=7")]
    #[bitfield(name = "fragment_origin_lower_left", ty = "uint32_t", bits = "8..=8")]
    #[bitfield(name = "feature_int64", ty = "uint32_t", bits = "9..=9")]
    #[bitfield(name = "feature_float64", ty = "uint32_t", bits = "10..=10")]
    #[bitfield(name = "feature_wave_ops", ty = "uint32_t", bits = "11..=11")]
    #[bitfield(name = "feature_zero_init_tgsm", ty = "uint32_t", bits = "12..=12")]
    #[bitfield(name = "child_effect", ty = "uint32_t", bits = "13..=13")]
    #[bitfield(name = "warn_implicit_truncation", ty = "uint32_t", bits = "14..=14")]
    #[bitfield(name = "include_empty_buffers", ty = "uint32_t", bits = "15..=15")]
    #[bitfield(name = "denormal_mode_override_f16", ty = "uint32_t", bits = "16..=16")]
    #[bitfield(name = "denormal_mode_override_f32", ty = "uint32_t", bits = "17..=17")]
    #[bitfield(name = "denormal_mode_override_f64", ty = "uint32_t", bits = "18..=18")]
    pub strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [u8; 3],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 1],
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
pub struct vsir_program_iterator {
    pub array: *mut vkd3d_shader_instruction_array,
    pub idx: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_struct {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_asm_flags(pub ::core::ffi::c_uint);
impl vsir_asm_flags {
    pub const VSIR_ASM_FLAG_NONE: Self = Self(0);
    pub const VSIR_ASM_FLAG_DUMP_TYPES: Self = Self(1);
    pub const VSIR_ASM_FLAG_DUMP_ALL_INDICES: Self = Self(2);
    pub const VSIR_ASM_FLAG_DUMP_SIGNATURES: Self = Self(4);
    pub const VSIR_ASM_FLAG_DUMP_DESCRIPTORS: Self = Self(8);
    pub const VSIR_ASM_FLAG_DUMP_DENORM_MODES: Self = Self(16);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_md5_variant(pub ::core::ffi::c_uint);
impl vkd3d_md5_variant {
    pub const VKD3D_MD5_STANDARD: Self = Self(0);
    pub const VKD3D_MD5_DXBC: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_config_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_config_flags {
    pub const VKD3D_SHADER_CONFIG_FLAG_FORCE_VALIDATION: Self = Self(1);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parser {
    pub message_context: *mut vkd3d_shader_message_context,
    pub location: vkd3d_shader_location,
    pub status: vkd3d_result,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer_cache {
    pub buffers: *mut *mut vkd3d_string_buffer,
    pub count: size_t,
    pub max_count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_7 {
    pub u32: uint32_t,
    pub f32: ::core::ffi::c_float,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_bytecode_buffer {
    pub data: *mut uint8_t,
    pub size: size_t,
    pub capacity: size_t,
    pub status: ::core::ffi::c_int,
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
#[inline]
unsafe extern "C" fn align(mut addr: uint64_t, mut alignment: size_t) -> uint64_t {
    return addr.wrapping_add((alignment as uint64_t).wrapping_sub(1 as uint64_t))
        & !(alignment as uint64_t).wrapping_sub(1 as uint64_t);
}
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
unsafe extern "C" fn vkd3d_bound_range(
    mut start: size_t,
    mut count: size_t,
    mut limit: size_t,
) -> bool {
    let mut sum: size_t = 0;
    let (c2rust_result, c2rust_overflowed) = start.overflowing_add(count);
    *&raw mut sum = c2rust_result;
    return !c2rust_overflowed && sum <= limit;
}
#[inline]
unsafe extern "C" fn vkd3d_f32_from_f16(mut value: uint16_t) -> uint32_t {
    let mut s: uint32_t = (value as uint32_t & 0x8000 as uint32_t)
        << 16 as ::core::ffi::c_int;
    let mut e: uint32_t = (value as ::core::ffi::c_int >> 10 as ::core::ffi::c_int)
        as uint32_t & 0x1f as uint32_t;
    let mut m: uint32_t = value as uint32_t & 0x3ff as uint32_t;
    if e == 0 {
        if m == 0 {
            return s
        } else {
            while m & 0x400 as uint32_t == 0 {
                m <<= 1 as ::core::ffi::c_int;
                e = e.wrapping_sub(1);
            }
            e = e.wrapping_add(1);
            m = (m as ::core::ffi::c_uint & !(0x400 as ::core::ffi::c_uint)) as uint32_t;
        }
    } else if e == 31 as uint32_t {
        return s | 0x7f800000 as uint32_t | m << 13 as ::core::ffi::c_int
    }
    e = (e as ::core::ffi::c_uint)
        .wrapping_add(
            (127 as ::core::ffi::c_uint).wrapping_sub(15 as ::core::ffi::c_uint),
        ) as uint32_t;
    m <<= 13 as ::core::ffi::c_int;
    return s | e << 23 as ::core::ffi::c_int | m;
}
#[inline]
unsafe extern "C" fn ascii_isupper(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ('A' as ::core::ffi::c_int <= c && c <= 'Z' as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ascii_tolower(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if ascii_isupper(c) != 0 {
        c - 'A' as ::core::ffi::c_int + 'a' as ::core::ffi::c_int
    } else {
        c
    };
}
#[inline]
unsafe extern "C" fn ascii_strcasecmp(
    mut a: *const ::core::ffi::c_char,
    mut b: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut c_a: ::core::ffi::c_int = 0;
    let mut c_b: ::core::ffi::c_int = 0;
    loop {
        let c2rust_fresh0 = a;
        a = a.offset(1);
        c_a = ascii_tolower(*c2rust_fresh0 as ::core::ffi::c_int);
        let c2rust_fresh1 = b;
        b = b.offset(1);
        c_b = ascii_tolower(*c2rust_fresh1 as ::core::ffi::c_int);
        if !(c_a == c_b && c_a != '\0' as ::core::ffi::c_int) {
            break;
        }
    }
    return c_a - c_b;
}
#[inline]
unsafe extern "C" fn vkd3d_parse_version(
    mut version: *const ::core::ffi::c_char,
    mut major: *mut ::core::ffi::c_int,
    mut minor: *mut ::core::ffi::c_int,
) {
    *major = atoi(version);
    while *(*__ctype_b_loc()).offset(*version as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & C2Rust_Unnamed::_ISdigit.0 as ::core::ffi::c_int as ::core::ffi::c_ushort
            as ::core::ffi::c_int != 0
    {
        version = version.offset(1);
    }
    if *version as ::core::ffi::c_int == '.' as ::core::ffi::c_int {
        version = version.offset(1);
    }
    *minor = atoi(version);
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
unsafe extern "C" fn vkd3d_calloc(
    mut count: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if !(size == 0 || count <= (!(0 as ::core::ffi::c_int as size_t)).wrapping_div(size))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_calloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!size || count <= ~(size_t)0 / size\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    ptr = calloc(count, size);
    if ptr.is_null() {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vkd3d_calloc\0".as_ptr() as *const ::core::ffi::c_char,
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
pub const VKD3D_SHADER_DUMMY_SAMPLER_INDEX: ::core::ffi::c_uint = !(0
    as ::core::ffi::c_uint);
#[inline]
unsafe extern "C" fn vsir_opcode_is_imm_atomic(mut op: vkd3d_shader_opcode) -> bool {
    return vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_ALLOC.0 <= op.0
        && op.0 <= vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_XOR.0;
}
pub const VKD3DSI_SAMPLER_COMPARISON_MODE: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vsir_signature_element_cleanup(mut e: *mut vsir_signature_element) {
    vkd3d_free((*e).semantic_name as *mut ::core::ffi::c_void);
}
#[inline]
unsafe extern "C" fn vkd3d_shader_ver_ge(
    mut v: *const vkd3d_shader_version,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> bool {
    return (*v).major as ::core::ffi::c_uint > major
        || (*v).major as ::core::ffi::c_uint == major
            && (*v).minor as ::core::ffi::c_uint >= minor;
}
#[inline]
unsafe extern "C" fn vsir_program_iterator(
    mut array: *mut vkd3d_shader_instruction_array,
) -> vsir_program_iterator {
    return vsir_program_iterator {
        array: array,
        idx: 0,
    };
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_current(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    if (*iterator).idx >= (*(*iterator).array).count {
        return ::core::ptr::null_mut::<vkd3d_shader_instruction>();
    }
    return (*(*iterator).array).elements.offset((*iterator).idx as isize);
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_head(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    (*iterator).idx = 0 as size_t;
    return vsir_program_iterator_current(iterator);
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_next(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    if (*iterator).idx < (*(*iterator).array).count
        || (*iterator).idx == SIZE_MAX as size_t
    {
        (*iterator).idx = (*iterator).idx.wrapping_add(1);
    }
    return vsir_program_iterator_current(iterator);
}
#[inline]
unsafe extern "C" fn vkd3d_find_struct_(
    mut chain: *const vkd3d_struct,
    mut r#type: vkd3d_shader_structure_type,
) -> *mut ::core::ffi::c_void {
    while !chain.is_null() {
        if (*chain).r#type.0 == r#type.0 {
            return chain as *mut ::core::ffi::c_void;
        }
        chain = (*chain).next as *const vkd3d_struct;
    }
    return NULL;
}
pub const PACKAGE_VERSION: [::core::ffi::c_char; 4] = unsafe {
    ::core::mem::transmute::<[u8; 4], [::core::ffi::c_char; 4]>(*b"2.1\0")
};
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_parse_float(
    mut s: *const ::core::ffi::c_char,
    mut l: locale_t,
) -> ::core::ffi::c_float {
    return strtof_l(s, ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(), l);
}
#[inline]
unsafe extern "C" fn char_to_int(mut c: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if '0' as ::core::ffi::c_int <= c as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= '9' as ::core::ffi::c_int
    {
        return c as ::core::ffi::c_int - '0' as ::core::ffi::c_int;
    }
    if 'A' as ::core::ffi::c_int <= c as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= 'F' as ::core::ffi::c_int
    {
        return c as ::core::ffi::c_int - 'A' as ::core::ffi::c_int
            + 10 as ::core::ffi::c_int;
    }
    if 'a' as ::core::ffi::c_int <= c as ::core::ffi::c_int
        && c as ::core::ffi::c_int <= 'f' as ::core::ffi::c_int
    {
        return c as ::core::ffi::c_int - 'a' as ::core::ffi::c_int
            + 10 as ::core::ffi::c_int;
    }
    return -1 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_parse_integer(
    mut s: *const ::core::ffi::c_char,
) -> uint32_t {
    let mut base: uint32_t = 10 as uint32_t;
    let mut ret: uint32_t = 0 as uint32_t;
    let mut digit: ::core::ffi::c_int = 0;
    if *s as ::core::ffi::c_int == '0' as ::core::ffi::c_int {
        base = 8 as uint32_t;
        s = s.offset(1);
        if *s as ::core::ffi::c_int == 'x' as ::core::ffi::c_int
            || *s as ::core::ffi::c_int == 'X' as ::core::ffi::c_int
        {
            base = 16 as uint32_t;
            s = s.offset(1);
        }
    }
    loop {
        let c2rust_fresh6 = s;
        s = s.offset(1);
        digit = char_to_int(*c2rust_fresh6);
        if digit < 0 as ::core::ffi::c_int {
            break;
        }
        ret = ret.wrapping_mul(base).wrapping_add(digit as uint32_t);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_source_list_append(
    mut l: *mut vkd3d_shader_source_list,
    mut source: *const ::core::ffi::c_char,
) -> bool {
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    s = vkd3d_strdup(source);
    if s.is_null() {
        return r#false != 0;
    }
    if !vkd3d_array_reserve(
        &raw mut (*l).sources as *mut *mut ::core::ffi::c_void,
        &raw mut (*l).capacity,
        (*l).count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<*const ::core::ffi::c_char>(),
    ) {
        vkd3d_free(s as *mut ::core::ffi::c_void);
        return r#false != 0;
    }
    let c2rust_fresh4 = (*l).count;
    (*l).count = (*l).count.wrapping_add(1);
    *(*l).sources.offset(c2rust_fresh4 as isize) = s;
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_source_list_cleanup(
    mut l: *mut vkd3d_shader_source_list,
) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < (*l).count {
        vkd3d_free(*(*l).sources.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    vkd3d_free((*l).sources as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_source_list_init(
    mut l: *mut vkd3d_shader_source_list,
) {
    memset(
        l as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_source_list>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_init(mut buffer: *mut vkd3d_string_buffer) {
    (*buffer).buffer_size = 16 as size_t;
    (*buffer).content_size = 0 as size_t;
    (*buffer).buffer = vkd3d_malloc((*buffer).buffer_size) as *mut ::core::ffi::c_char;
    if (*buffer).buffer.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_string_buffer_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"buffer->buffer\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    memset(
        (*buffer).buffer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (*buffer).buffer_size,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_cleanup(
    mut buffer: *mut vkd3d_string_buffer,
) {
    vkd3d_free((*buffer).buffer as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_clear(
    mut buffer: *mut vkd3d_string_buffer,
) {
    vkd3d_string_buffer_truncate(buffer, 0 as size_t);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_truncate(
    mut buffer: *mut vkd3d_string_buffer,
    mut size: size_t,
) {
    if size < (*buffer).content_size {
        *(*buffer).buffer.offset(size as isize) = '\0' as ::core::ffi::c_char;
        (*buffer).content_size = size;
    }
}
unsafe extern "C" fn vkd3d_string_buffer_resize(
    mut buffer: *mut vkd3d_string_buffer,
    mut rc: ::core::ffi::c_int,
) -> bool {
    let mut new_buffer_size: size_t = if rc >= 0 as ::core::ffi::c_int {
        (*buffer).content_size.wrapping_add(rc as size_t).wrapping_add(1 as size_t)
    } else {
        (*buffer).buffer_size.wrapping_mul(2 as size_t)
    };
    if !vkd3d_array_reserve(
        &raw mut (*buffer).buffer as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).buffer_size,
        new_buffer_size,
        1 as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_string_buffer_resize\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to grow buffer.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        *(*buffer).buffer.offset((*buffer).content_size as isize) = '\0'
            as ::core::ffi::c_char;
        return r#false != 0;
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_vprintf(
    mut buffer: *mut vkd3d_string_buffer,
    mut format: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) -> ::core::ffi::c_int {
    let mut rem: size_t = 0;
    let mut a: crate::c2rust_stable_varargs::Cursor;
    let mut rc: ::core::ffi::c_int = 0;
    loop {
        rem = (*buffer).buffer_size.wrapping_sub((*buffer).content_size);
        a = crate::c2rust_stable_varargs::copy_arg(args);
        rc = vsnprintf(
            (*buffer).buffer.offset((*buffer).content_size as isize),
            rem,
            format,
            a.as_arg(),
        );
        if rc >= 0 as ::core::ffi::c_int && (rc as ::core::ffi::c_uint as size_t) < rem {
            (*buffer).content_size = (*buffer).content_size.wrapping_add(rc as size_t);
            return 0 as ::core::ffi::c_int;
        }
        if !vkd3d_string_buffer_resize(buffer, rc) {
            return -1 as ::core::ffi::c_int;
        }
    };
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_string_buffer_printf")]
pub unsafe extern "C" fn vkd3d_string_buffer_printf(
    mut buffer: *mut vkd3d_string_buffer,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) -> ::core::ffi::c_int {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    let mut ret: ::core::ffi::c_int = 0;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    ret = vkd3d_string_buffer_vprintf(buffer, format, args);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_print_f16(
    mut buffer: *mut vkd3d_string_buffer,
    mut f: uint16_t,
) -> ::core::ffi::c_int {
    let mut idx: size_t = (*buffer).content_size.wrapping_add(1 as size_t);
    let mut v: C2Rust_Unnamed_7 = C2Rust_Unnamed_7 { u32: 0 };
    let mut ret: ::core::ffi::c_int = 0;
    v.u32 = vkd3d_f32_from_f16(f);
    ret = vkd3d_string_buffer_printf(
        buffer,
        b"%.4e\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                double: v.f32 as ::core::ffi::c_double,
            },
        ]
            .as_ptr(),
    );
    if ret == 0 && v.f32.is_finite() as i32 != 0 {
        if v.f32.is_sign_negative() as ::core::ffi::c_int != 0 {
            idx = idx.wrapping_add(1);
        }
        *(*buffer).buffer.offset(idx as isize) = '.' as ::core::ffi::c_char;
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_print_f32(
    mut buffer: *mut vkd3d_string_buffer,
    mut f: ::core::ffi::c_float,
) -> ::core::ffi::c_int {
    let mut idx: size_t = (*buffer).content_size.wrapping_add(1 as size_t);
    let mut ret: ::core::ffi::c_int = 0;
    ret = vkd3d_string_buffer_printf(
        buffer,
        b"%.8e\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                double: f as ::core::ffi::c_double,
            },
        ]
            .as_ptr(),
    );
    if ret == 0 && f.is_finite() as i32 != 0 {
        if f.is_sign_negative() as ::core::ffi::c_int != 0 {
            idx = idx.wrapping_add(1);
        }
        *(*buffer).buffer.offset(idx as isize) = '.' as ::core::ffi::c_char;
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_print_f64(
    mut buffer: *mut vkd3d_string_buffer,
    mut d: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut idx: size_t = (*buffer).content_size.wrapping_add(1 as size_t);
    let mut ret: ::core::ffi::c_int = 0;
    ret = vkd3d_string_buffer_printf(
        buffer,
        b"%.16e\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                double: d,
            },
        ]
            .as_ptr(),
    );
    if ret == 0 && d.is_finite() as i32 != 0 {
        if d.is_sign_negative() as ::core::ffi::c_int != 0 {
            idx = idx.wrapping_add(1);
        }
        *(*buffer).buffer.offset(idx as isize) = '.' as ::core::ffi::c_char;
    }
    return ret;
}
unsafe extern "C" fn get_escape_char(mut c: ::core::ffi::c_char) -> ::core::ffi::c_char {
    match c as ::core::ffi::c_int {
        34 | 92 => return c,
        9 => return 't' as ::core::ffi::c_char,
        10 => return 'n' as ::core::ffi::c_char,
        11 => return 'v' as ::core::ffi::c_char,
        12 => return 'f' as ::core::ffi::c_char,
        13 => return 'r' as ::core::ffi::c_char,
        _ => return 0 as ::core::ffi::c_char,
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_print_string_escaped(
    mut buffer: *mut vkd3d_string_buffer,
    mut s: *const ::core::ffi::c_char,
    mut len: size_t,
) -> ::core::ffi::c_int {
    let mut content_size: size_t = 0;
    let mut start: size_t = 0;
    let mut i: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    content_size = (*buffer).content_size;
    i = 0 as size_t;
    start = 0 as size_t;
    '_fail: {
        while i < len {
            c = get_escape_char(*s.offset(i as isize));
            if c != 0 {
                ret = vkd3d_string_buffer_printf(
                    buffer,
                    b"%.*s\\%c\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (i.wrapping_sub(start) as ::core::ffi::c_int) as u32
                                as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (s.offset(start as isize))
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (c as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                if ret < 0 as ::core::ffi::c_int {
                    break '_fail;
                }
                start = i.wrapping_add(1 as size_t);
            } else if *(*__ctype_b_loc())
                .offset(*s.offset(i as isize) as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & C2Rust_Unnamed::_ISprint.0 as ::core::ffi::c_int
                    as ::core::ffi::c_ushort as ::core::ffi::c_int == 0
            {
                ret = vkd3d_string_buffer_printf(
                    buffer,
                    b"%.*s\\%03o\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (i.wrapping_sub(start) as ::core::ffi::c_int) as u32
                                as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (s.offset(start as isize))
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (*s.offset(i as isize) as uint8_t
                                as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                if ret < 0 as ::core::ffi::c_int {
                    break '_fail;
                }
                start = i.wrapping_add(1 as size_t);
            }
            i = i.wrapping_add(1);
        }
        ret = vkd3d_string_buffer_printf(
            buffer,
            b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (len.wrapping_sub(start) as ::core::ffi::c_int) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (s.offset(start as isize)) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if ret >= 0 as ::core::ffi::c_int {
            return ret;
        }
    }
    (*buffer).content_size = content_size;
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_trace_(
    mut buffer: *const vkd3d_string_buffer,
    mut function: *const ::core::ffi::c_char,
) {
    vkd3d_debug_channel_print_text(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE,
        function,
        (*buffer).buffer,
        (*buffer).content_size,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_cache_init(
    mut cache: *mut vkd3d_string_buffer_cache,
) {
    memset(
        cache as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_string_buffer_cache>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_cache_cleanup(
    mut cache: *mut vkd3d_string_buffer_cache,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*cache).count {
        vkd3d_string_buffer_cleanup(*(*cache).buffers.offset(i as isize));
        vkd3d_free(*(*cache).buffers.offset(i as isize) as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    vkd3d_free((*cache).buffers as *mut ::core::ffi::c_void);
    vkd3d_string_buffer_cache_init(cache);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_get(
    mut cache: *mut vkd3d_string_buffer_cache,
) -> *mut vkd3d_string_buffer {
    let mut buffer: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    if (*cache).count == 0 {
        if !vkd3d_array_reserve(
            &raw mut (*cache).buffers as *mut *mut ::core::ffi::c_void,
            &raw mut (*cache).capacity,
            (*cache).max_count.wrapping_add(1 as size_t),
            ::core::mem::size_of::<*mut vkd3d_string_buffer>(),
        ) {
            return ::core::ptr::null_mut::<vkd3d_string_buffer>();
        }
        (*cache).max_count = (*cache).max_count.wrapping_add(1);
        buffer = vkd3d_malloc(::core::mem::size_of::<vkd3d_string_buffer>())
            as *mut vkd3d_string_buffer;
        if buffer.is_null() {
            return ::core::ptr::null_mut::<vkd3d_string_buffer>();
        }
        vkd3d_string_buffer_init(buffer);
    } else {
        (*cache).count = (*cache).count.wrapping_sub(1);
        buffer = *(*cache).buffers.offset((*cache).count as isize);
    }
    vkd3d_string_buffer_clear(buffer);
    return buffer;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_string_buffer_release(
    mut cache: *mut vkd3d_string_buffer_cache,
    mut buffer: *mut vkd3d_string_buffer,
) {
    if buffer.is_null() {
        return;
    }
    if !((*cache).count.wrapping_add(1 as size_t) <= (*cache).max_count) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_string_buffer_release\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"cache->count + 1 <= cache->max_count\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    let c2rust_fresh5 = (*cache).count;
    (*cache).count = (*cache).count.wrapping_add(1);
    *(*cache).buffers.offset(c2rust_fresh5 as isize) = buffer;
}
unsafe extern "C" fn vkd3d_shader_string_from_string_buffer(
    mut buffer: *mut vkd3d_string_buffer,
) -> *mut ::core::ffi::c_char {
    let mut s: *mut ::core::ffi::c_char = (*buffer).buffer;
    (*buffer).buffer = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*buffer).buffer_size = 0 as size_t;
    (*buffer).content_size = 0 as size_t;
    return s;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_code_from_string_buffer(
    mut code: *mut vkd3d_shader_code,
    mut buffer: *mut vkd3d_string_buffer,
) {
    (*code).size = (*buffer).content_size;
    (*code).code = vkd3d_shader_string_from_string_buffer(buffer)
        as *const ::core::ffi::c_void;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_message_context_init(
    mut context: *mut vkd3d_shader_message_context,
    mut log_level: vkd3d_shader_log_level,
) {
    (*context).log_level = log_level;
    vkd3d_string_buffer_init(&raw mut (*context).messages);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_message_context_cleanup(
    mut context: *mut vkd3d_shader_message_context,
) {
    vkd3d_string_buffer_cleanup(&raw mut (*context).messages);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_message_context_trace_messages_(
    mut context: *const vkd3d_shader_message_context,
    mut function: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_trace_(&raw const (*context).messages, function);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_string_from_message_context(
    mut out: *mut *mut ::core::ffi::c_char,
    mut context: *mut vkd3d_shader_message_context,
) {
    if out.is_null() {
        return;
    }
    if (*context).messages.content_size != 0 {
        *out = vkd3d_shader_string_from_string_buffer(&raw mut (*context).messages);
    } else {
        *out = ::core::ptr::null_mut::<::core::ffi::c_char>();
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_vnote(
    mut context: *mut vkd3d_shader_message_context,
    mut location: *const vkd3d_shader_location,
    mut level: vkd3d_shader_log_level,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) {
    let mut messages: *mut vkd3d_string_buffer = &raw mut (*context).messages;
    let mut pos: size_t = (*messages).content_size;
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN.0 as ::core::ffi::c_int == 0
        && (*context).log_level.0 < level.0
    {
        return;
    }
    if !location.is_null() {
        let mut source_name: *const ::core::ffi::c_char = if !(*location)
            .source_name
            .is_null()
        {
            (*location).source_name
        } else {
            b"<anonymous>\0".as_ptr() as *const ::core::ffi::c_char
        };
        if (*location).line != 0 {
            vkd3d_string_buffer_printf(
                messages,
                b"%s:%u:%u: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).line) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).column) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                messages,
                b"%s: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    vkd3d_string_buffer_vprintf(messages, format, args);
    vkd3d_string_buffer_printf(
        messages,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_debug_channel_printf(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN,
        function,
        b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*messages).content_size.wrapping_sub(pos)
                    as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*messages).buffer.offset(pos as isize))
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*context).log_level.0 < level.0 {
        (*messages).content_size = pos;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_vwarning(
    mut context: *mut vkd3d_shader_message_context,
    mut location: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) {
    let mut messages: *mut vkd3d_string_buffer = &raw mut (*context).messages;
    let mut pos: size_t = (*messages).content_size;
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN.0 as ::core::ffi::c_int == 0
        && (*context).log_level.0 < vkd3d_shader_log_level::VKD3D_SHADER_LOG_WARNING.0
    {
        return;
    }
    if !location.is_null() {
        let mut source_name: *const ::core::ffi::c_char = if !(*location)
            .source_name
            .is_null()
        {
            (*location).source_name
        } else {
            b"<anonymous>\0".as_ptr() as *const ::core::ffi::c_char
        };
        if (*location).line != 0 {
            vkd3d_string_buffer_printf(
                messages,
                b"%s:%u:%u: W%04u: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).line) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).column) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (error.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                messages,
                b"%s: W%04u: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (error.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            messages,
            b"W%04u: \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (error.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_vprintf(messages, format, args);
    vkd3d_string_buffer_printf(
        messages,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_debug_channel_printf(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN,
        function,
        b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*messages).content_size.wrapping_sub(pos)
                    as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*messages).buffer.offset(pos as isize))
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*context).log_level.0 < vkd3d_shader_log_level::VKD3D_SHADER_LOG_WARNING.0 {
        (*messages).content_size = pos;
    }
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_shader_warning_")]
pub unsafe extern "C" fn vkd3d_shader_warning_(
    mut context: *mut vkd3d_shader_message_context,
    mut location: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vwarning(context, location, error, function, format, args);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_verror(
    mut context: *mut vkd3d_shader_message_context,
    mut location: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) {
    let mut messages: *mut vkd3d_string_buffer = &raw mut (*context).messages;
    let mut pos: size_t = (*messages).content_size;
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN.0 as ::core::ffi::c_int == 0
        && (*context).log_level.0 < vkd3d_shader_log_level::VKD3D_SHADER_LOG_ERROR.0
    {
        return;
    }
    if !location.is_null() {
        let mut source_name: *const ::core::ffi::c_char = if !(*location)
            .source_name
            .is_null()
        {
            (*location).source_name
        } else {
            b"<anonymous>\0".as_ptr() as *const ::core::ffi::c_char
        };
        if (*location).line != 0 {
            vkd3d_string_buffer_printf(
                messages,
                b"%s:%u:%u: E%04u: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).line) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*location).column) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (error.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                messages,
                b"%s: E%04u: \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (source_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (error.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            messages,
            b"E%04u: \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (error.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_vprintf(messages, format, args);
    vkd3d_string_buffer_printf(
        messages,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_debug_channel_printf(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN,
        function,
        b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*messages).content_size.wrapping_sub(pos)
                    as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*messages).buffer.offset(pos as isize))
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*context).log_level.0 < vkd3d_shader_log_level::VKD3D_SHADER_LOG_ERROR.0 {
        (*messages).content_size = pos;
    }
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_shader_error_")]
pub unsafe extern "C" fn vkd3d_shader_error_(
    mut context: *mut vkd3d_shader_message_context,
    mut location: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(context, location, error, function, format, args);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_bytecode_buffer_cleanup(
    mut buffer: *mut vkd3d_bytecode_buffer,
) {
    vkd3d_free((*buffer).data as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bytecode_align(
    mut buffer: *mut vkd3d_bytecode_buffer,
) -> size_t {
    let mut aligned_size: size_t = align((*buffer).size as uint64_t, 4 as size_t)
        as size_t;
    if !vkd3d_array_reserve(
        &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).capacity,
        aligned_size,
        1 as size_t,
    ) {
        (*buffer).status = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        return aligned_size;
    }
    if aligned_size > (*buffer).size {
        memset(
            (*buffer).data.offset((*buffer).size as isize) as *mut ::core::ffi::c_void,
            0xab as ::core::ffi::c_int,
            aligned_size.wrapping_sub((*buffer).size),
        );
    }
    (*buffer).size = aligned_size;
    return aligned_size;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bytecode_put_bytes_unaligned(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut bytes: *const ::core::ffi::c_void,
    mut size: size_t,
) -> size_t {
    let mut offset: size_t = (*buffer).size;
    if (*buffer).status != 0 {
        return offset;
    }
    if !vkd3d_array_reserve(
        &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).capacity,
        offset.wrapping_add(size),
        1 as size_t,
    ) {
        (*buffer).status = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        return offset;
    }
    if size != 0 {
        memcpy(
            (*buffer).data.offset(offset as isize) as *mut ::core::ffi::c_void,
            bytes,
            size,
        );
    }
    (*buffer).size = offset.wrapping_add(size);
    return offset;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bytecode_put_bytes(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut bytes: *const ::core::ffi::c_void,
    mut size: size_t,
) -> size_t {
    bytecode_align(buffer);
    return bytecode_put_bytes_unaligned(buffer, bytes, size);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bytecode_reserve_bytes(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut size: size_t,
) -> size_t {
    let mut offset: size_t = bytecode_align(buffer);
    if (*buffer).status != 0 {
        return offset;
    }
    if !vkd3d_array_reserve(
        &raw mut (*buffer).data as *mut *mut ::core::ffi::c_void,
        &raw mut (*buffer).capacity,
        offset.wrapping_add(size),
        1 as size_t,
    ) {
        (*buffer).status = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        return offset;
    }
    memset(
        (*buffer).data.offset(offset as isize) as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        size,
    );
    (*buffer).size = offset.wrapping_add(size);
    return offset;
}
unsafe extern "C" fn bytecode_set_bytes(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut offset: size_t,
    mut value: *const ::core::ffi::c_void,
    mut size: size_t,
) {
    if (*buffer).status != 0 {
        return;
    }
    if !vkd3d_bound_range(offset, size, (*buffer).size) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"bytecode_set_bytes\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"vkd3d_bound_range(offset, size, buffer->size)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    memcpy(
        (*buffer).data.offset(offset as isize) as *mut ::core::ffi::c_void,
        value,
        size,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_u32(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut offset: size_t,
    mut value: uint32_t,
) {
    bytecode_set_bytes(
        buffer,
        offset,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_string(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut offset: size_t,
    mut string: *const ::core::ffi::c_char,
    mut length: size_t,
) {
    bytecode_set_bytes(buffer, offset, string as *const ::core::ffi::c_void, length);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_code_from_bytecode_buffer(
    mut code: *mut vkd3d_shader_code,
    mut buffer: *mut vkd3d_bytecode_buffer,
) {
    (*code).size = (*buffer).size;
    (*code).code = (*buffer).data as *const ::core::ffi::c_void;
    (*buffer).data = ::core::ptr::null_mut::<uint8_t>();
    (*buffer).size = 0 as size_t;
    (*buffer).capacity = 0 as size_t;
}
unsafe extern "C" fn vkd3d_shader_dump_shader(
    mut dump_data: *const shader_dump_data,
    mut data: *const ::core::ffi::c_void,
    mut size: size_t,
    mut r#type: shader_dump_type,
) {
    static mut hexadecimal_digits: [::core::ffi::c_char; 17] = unsafe {
        ::core::mem::transmute::<
            [u8; 17],
            [::core::ffi::c_char; 17],
        >(*b"0123456789abcdef\0")
    };
    let mut checksum: *const uint8_t = &raw const (*dump_data).checksum
        as *const uint8_t;
    let mut str_checksum: [::core::ffi::c_char; 33] = [0; 33];
    let mut pos: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut filename: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut i: ::core::ffi::c_uint = 0;
    let mut f: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if (*dump_data).path.is_null() {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[uint8_t; 16]>()
            .wrapping_div(::core::mem::size_of::<uint8_t>())
    {
        str_checksum[(2 as ::core::ffi::c_uint).wrapping_mul(i) as usize] = hexadecimal_digits[(*checksum
            .offset(i as isize) as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
            as usize];
        str_checksum[(2 as ::core::ffi::c_uint)
            .wrapping_mul(i)
            .wrapping_add(1 as ::core::ffi::c_uint) as usize] = hexadecimal_digits[(*checksum
            .offset(i as isize) as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
            as usize];
        i = i.wrapping_add(1);
    }
    str_checksum[32usize] = '\0' as ::core::ffi::c_char;
    pos = snprintf(
        &raw mut filename as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>()),
        b"%s/vkd3d-shader-%s\0".as_ptr() as *const ::core::ffi::c_char,
        (*dump_data).path,
        &raw mut str_checksum as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_uint;
    if !(*dump_data).profile.is_null() {
        pos = pos
            .wrapping_add(
                snprintf(
                    (&raw mut filename as *mut ::core::ffi::c_char).offset(pos as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>())
                        .wrapping_sub(pos as size_t),
                    b"-%s\0".as_ptr() as *const ::core::ffi::c_char,
                    (*dump_data).profile,
                ) as ::core::ffi::c_uint,
            );
    }
    if r#type.0 == shader_dump_type::SHADER_DUMP_TYPE_LOG.0 {
        pos = pos
            .wrapping_add(
                snprintf(
                    (&raw mut filename as *mut ::core::ffi::c_char).offset(pos as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>())
                        .wrapping_sub(pos as size_t),
                    b".log\0".as_ptr() as *const ::core::ffi::c_char,
                ) as ::core::ffi::c_uint,
            );
    } else if r#type.0 == shader_dump_type::SHADER_DUMP_TYPE_PREPROC.0 {
        pos = pos
            .wrapping_add(
                snprintf(
                    (&raw mut filename as *mut ::core::ffi::c_char).offset(pos as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>())
                        .wrapping_sub(pos as size_t),
                    b"-preproc.%s\0".as_ptr() as *const ::core::ffi::c_char,
                    (*dump_data).source_suffix,
                ) as ::core::ffi::c_uint,
            );
    } else if r#type.0 == shader_dump_type::SHADER_DUMP_TYPE_SOURCE.0 {
        pos = pos
            .wrapping_add(
                snprintf(
                    (&raw mut filename as *mut ::core::ffi::c_char).offset(pos as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>())
                        .wrapping_sub(pos as size_t),
                    b"-source.%s\0".as_ptr() as *const ::core::ffi::c_char,
                    (*dump_data).source_suffix,
                ) as ::core::ffi::c_uint,
            );
    } else {
        pos = pos
            .wrapping_add(
                snprintf(
                    (&raw mut filename as *mut ::core::ffi::c_char).offset(pos as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 1024]>()
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>())
                        .wrapping_sub(pos as size_t),
                    b"-target.%s\0".as_ptr() as *const ::core::ffi::c_char,
                    (*dump_data).target_suffix,
                ) as ::core::ffi::c_uint,
            );
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_dump_shader\0".as_ptr() as *const ::core::ffi::c_char,
        b"Dumping shader to \"%s\".\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (&raw mut filename as *mut ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    f = fopen(
        &raw mut filename as *mut ::core::ffi::c_char,
        b"wb\0".as_ptr() as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !f.is_null() {
        if fwrite(data, 1 as size_t, size, f) as size_t != size {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"vkd3d_shader_dump_shader\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to write shader to %s.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (&raw mut filename as *mut ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if fclose(f) != 0 {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"vkd3d_shader_dump_shader\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to close stream %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (&raw mut filename as *mut ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_2,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_2,
            b"vkd3d_shader_dump_shader\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to open %s for dumping shader.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (&raw mut filename as *mut ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn vkd3d_shader_dump_messages(
    mut dump_data: *const shader_dump_data,
    mut message_context: *const vkd3d_shader_message_context,
) {
    let mut messages: *const vkd3d_string_buffer = &raw const (*message_context)
        .messages;
    if (*messages).content_size == 0 {
        return;
    }
    vkd3d_shader_dump_shader(
        dump_data,
        (*messages).buffer as *const ::core::ffi::c_void,
        (*messages).content_size,
        shader_dump_type::SHADER_DUMP_TYPE_LOG,
    );
}
unsafe extern "C" fn shader_get_source_type_suffix(
    mut r#type: vkd3d_shader_source_type,
) -> *const ::core::ffi::c_char {
    match r#type {
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF => {
            return b"dxbc\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL => {
            return b"hlsl\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE => {
            return b"d3dbc\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_DXIL => {
            return b"dxil\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_get_source_type_suffix\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Unhandled source type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return b"bin\0".as_ptr() as *const ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn shader_get_target_type_suffix(
    mut r#type: vkd3d_shader_target_type,
) -> *const ::core::ffi::c_char {
    match r#type {
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY => {
            return b"spv\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_TEXT => {
            return b"spv.s\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM => {
            return b"d3d.s\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE => {
            return b"d3dbc\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF => {
            return b"dxbc\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_GLSL => {
            return b"glsl\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_FX => {
            return b"fx\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_MSL => {
            return b"msl\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_get_target_type_suffix\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Unhandled target type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return b"bin\0".as_ptr() as *const ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn fill_shader_dump_data(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut data: *mut shader_dump_data,
) {
    static mut enabled: bool = r#true != 0;
    (*data).path = ::core::ptr::null::<::core::ffi::c_char>();
    if !enabled {
        return;
    }
    (*data).path = getenv(
        b"VKD3D_SHADER_DUMP_PATH\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if (*data).path.is_null() {
        enabled = r#false != 0;
        return;
    }
    (*data).profile = ::core::ptr::null::<::core::ffi::c_char>();
    if (*compile_info).source_type.0
        == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL.0
    {
        let mut hlsl_source_info: *const vkd3d_shader_hlsl_source_info = ::core::ptr::null::<
            vkd3d_shader_hlsl_source_info,
        >();
        hlsl_source_info = vkd3d_find_struct_(
            (*compile_info).next as *const vkd3d_struct,
            vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO,
        ) as *const vkd3d_shader_hlsl_source_info;
        if !hlsl_source_info.is_null() {
            (*data).profile = (*crate::required(hlsl_source_info)).profile;
        }
    }
    vkd3d_compute_md5(
        (*compile_info).source.code,
        (*compile_info).source.size,
        &raw mut (*data).checksum as *mut uint8_t as *mut uint32_t,
        vkd3d_md5_variant::VKD3D_MD5_STANDARD,
    );
    (*data).source_suffix = shader_get_source_type_suffix((*compile_info).source_type);
    (*data).target_suffix = shader_get_target_type_suffix((*compile_info).target_type);
}
unsafe extern "C" fn init_scan_signature_info(
    mut info: *const vkd3d_shader_compile_info,
) {
    let mut signature_info: *mut vkd3d_shader_scan_signature_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_signature_info,
    >();
    signature_info = vkd3d_find_struct_(
        (*info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_SIGNATURE_INFO,
    ) as *mut vkd3d_shader_scan_signature_info;
    if !signature_info.is_null() {
        memset(
            &raw mut (*crate::required(signature_info)).input as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<vkd3d_shader_signature>(),
        );
        memset(
            &raw mut (*crate::required(signature_info)).output as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<vkd3d_shader_signature>(),
        );
        memset(
            &raw mut (*crate::required(signature_info)).patch_constant as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<vkd3d_shader_signature>(),
        );
    }
}
static mut vkd3d_shader_config_options: [vkd3d_debug_option; 1] = [
    vkd3d_debug_option {
        name: b"force_validation\0".as_ptr() as *const ::core::ffi::c_char,
        flag: vkd3d_shader_config_flags::VKD3D_SHADER_CONFIG_FLAG_FORCE_VALIDATION.0
            as ::core::ffi::c_int as uint64_t,
    },
];
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_init_config_flags() -> uint64_t {
    let mut config_flags: uint64_t = 0;
    let mut config: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    config = getenv(b"VKD3D_SHADER_CONFIG\0".as_ptr() as *const ::core::ffi::c_char);
    config_flags = vkd3d_parse_debug_options(
        config,
        &raw const vkd3d_shader_config_options as *const vkd3d_debug_option,
        ::core::mem::size_of::<[vkd3d_debug_option; 1]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_debug_option>())
            as ::core::ffi::c_uint,
    );
    if config_flags != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_init_config_flags\0".as_ptr() as *const ::core::ffi::c_char,
            b"VKD3D_SHADER_CONFIG='%s'.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (config) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return config_flags;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_parser_init(
    mut parser: *mut vkd3d_shader_parser,
    mut message_context: *mut vkd3d_shader_message_context,
    mut source_name: *const ::core::ffi::c_char,
) {
    (*parser).message_context = message_context;
    (*parser).location.source_name = source_name;
    (*parser).location.line = 1 as ::core::ffi::c_uint;
    (*parser).location.column = 0 as ::core::ffi::c_uint;
    (*parser).status = vkd3d_result::VKD3D_OK;
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_shader_parser_error_")]
pub unsafe extern "C" fn vkd3d_shader_parser_error_(
    mut parser: *mut vkd3d_shader_parser,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(
        (*parser).message_context,
        &raw mut (*parser).location,
        error,
        function,
        format,
        args,
    );
    if (*parser).status.0 >= 0 as ::core::ffi::c_int {
        match error {
            vkd3d_shader_error::VKD3D_SHADER_ERROR_SPV_NOT_IMPLEMENTED
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NOT_IMPLEMENTED
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_NOT_IMPLEMENTED
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_DXIL_NOT_IMPLEMENTED
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_VSIR_NOT_IMPLEMENTED
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_NOT_IMPLEMENTED => {
                (*parser).status = vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED;
            }
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_SPV_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_DXIL_OUT_OF_MEMORY
            | vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_OUT_OF_MEMORY => {
                (*parser).status = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
            }
            _ => {
                (*parser).status = vkd3d_result::VKD3D_ERROR_INVALID_SHADER;
            }
        }
    }
}
#[unsafe(export_name = "c2rust_internal_varargs_vkd3d_shader_parser_warning_")]
pub unsafe extern "C" fn vkd3d_shader_parser_warning_(
    mut parser: *mut vkd3d_shader_parser,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vwarning(
        (*parser).message_context,
        &raw mut (*parser).location,
        error,
        function,
        format,
        args,
    );
}
unsafe extern "C" fn vkd3d_shader_validate_compile_info(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut validate_target_type: bool,
) -> ::core::ffi::c_int {
    let mut source_types: *const vkd3d_shader_source_type = ::core::ptr::null::<
        vkd3d_shader_source_type,
    >();
    let mut target_types: *const vkd3d_shader_target_type = ::core::ptr::null::<
        vkd3d_shader_target_type,
    >();
    let mut count: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    if (*compile_info).r#type.0
        != vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO.0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_validate_compile_info\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Invalid structure type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*compile_info).r#type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    source_types = vkd3d_shader_get_supported_source_types(&raw mut count);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        if (*source_types.offset(i as isize)).0 == (*compile_info).source_type.0 {
            break;
        }
        i = i.wrapping_add(1);
    }
    if i == count {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vkd3d_shader_validate_compile_info\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Invalid shader source type %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*compile_info).source_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    if validate_target_type {
        target_types = vkd3d_shader_get_supported_target_types(
            (*compile_info).source_type,
            &raw mut count,
        );
        i = 0 as ::core::ffi::c_uint;
        while i < count {
            if (*target_types.offset(i as isize)).0 == (*compile_info).target_type.0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == count {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"vkd3d_shader_validate_compile_info\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid shader target type %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*compile_info).target_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn vsir_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut config_flags: uint64_t,
    mut dump_data: *const shader_dump_data,
    mut message_context: *mut vkd3d_shader_message_context,
    mut program: *mut vsir_program,
    mut reflection_data: *mut vkd3d_shader_code,
) -> vkd3d_result {
    let mut preprocessed_info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        r#type: vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        target_type: vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE,
        options: ::core::ptr::null::<vkd3d_shader_compile_option>(),
        option_count: 0,
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut vsir_compile_info: vsir_compile_info = vsir_compile_info {
        formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
        api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
        matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
        denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
        c2rust_padding: [0; 1],
    };
    let mut preprocessed: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut ret: vkd3d_result = vkd3d_result::VKD3D_OK;
    vsir_compile_info_init(&raw mut vsir_compile_info, compile_info);
    match (*compile_info).source_type {
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL => {
            ret = vkd3d_result(
                preproc_lexer_parse(compile_info, &raw mut preprocessed, message_context),
            );
            if ret.0 >= 0 as ::core::ffi::c_int {
                vkd3d_shader_dump_shader(
                    dump_data,
                    preprocessed.code,
                    preprocessed.size,
                    shader_dump_type::SHADER_DUMP_TYPE_PREPROC,
                );
                preprocessed_info = *compile_info;
                preprocessed_info.source = preprocessed;
                ret = vkd3d_result(
                    hlsl_parse(
                        &raw mut preprocessed_info,
                        message_context,
                        program,
                        reflection_data,
                    ),
                );
                vkd3d_shader_free_shader_code(&raw mut preprocessed);
            }
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE => {
            ret = vkd3d_result(
                d3dbc_parse(compile_info, config_flags, message_context, program),
            );
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF => {
            ret = vkd3d_result(
                tpf_parse(compile_info, config_flags, message_context, program),
            );
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_DXIL => {
            ret = vkd3d_result(
                dxil_parse(compile_info, config_flags, message_context, program),
            );
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unsupported source type %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*compile_info).source_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            ret = vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT;
        }
    }
    if ret.0 < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vsir_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to parse shader.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return ret;
    }
    if vsir_compile_info.denormal_mode_override_f16() != 0 {
        (*program).f16_denormal_mode = vsir_compile_info.denormal_mode_f16;
    }
    if vsir_compile_info.denormal_mode_override_f32() != 0 {
        (*program).f32_denormal_mode = vsir_compile_info.denormal_mode_f32;
    }
    if vsir_compile_info.denormal_mode_override_f64() != 0 {
        (*program).f64_denormal_mode = vsir_compile_info.denormal_mode_f64;
    }
    ret = vsir_program_validate(
        program,
        config_flags,
        (*compile_info).source_name,
        message_context,
    );
    if ret.0 < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"vsir_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to validate shader after parsing, ret %d.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (ret.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        if vkd3d_debug_channel_get_flags(
            vkd3d_debug_channel_default,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
        ) as ::core::ffi::c_uint
            & (1 as ::core::ffi::c_uint)
                << vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE.0 as ::core::ffi::c_int
            != 0
        {
            vsir_program_trace(program);
        }
    } else if !((*compile_info).target_type.0
        != vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE.0
        && {
            ret = vsir_program_transform_early(
                program,
                config_flags,
                compile_info,
                message_context,
            );
            ret.0 < 0 as ::core::ffi::c_int
        })
    {
        return ret
    }
    vkd3d_shader_free_shader_code(reflection_data);
    vsir_program_cleanup(program);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_messages(
    mut messages: *mut ::core::ffi::c_char,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_messages\0".as_ptr() as *const ::core::ffi::c_char,
        b"messages %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_free(messages as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn vkd3d_shader_signature_from_vsir(
    mut signature: *mut vkd3d_shader_signature,
    mut src: *const vsir_signature,
) -> bool {
    let mut d: *mut vkd3d_shader_signature_element = ::core::ptr::null_mut::<
        vkd3d_shader_signature_element,
    >();
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut count: size_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    i = 0 as size_t;
    count = 0 as size_t;
    while i < (*src).element_count as size_t {
        e = (*src).elements.offset(i as isize);
        count = count.wrapping_add((*e).register_count as size_t);
        i = i.wrapping_add(1);
    }
    (*signature).element_count = count as ::core::ffi::c_uint;
    if (*src).elements.is_null() {
        if count != 0 {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vkd3d_shader_signature_from_vsir\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"!count\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        (*signature).elements = ::core::ptr::null_mut::<
            vkd3d_shader_signature_element,
        >();
        return r#true != 0;
    }
    (*signature).elements = vkd3d_calloc(
        (*signature).element_count as size_t,
        ::core::mem::size_of::<vkd3d_shader_signature_element>(),
    ) as *mut vkd3d_shader_signature_element;
    if (*signature).elements.is_null() {
        return r#false != 0;
    }
    i = 0 as size_t;
    d = (*signature).elements;
    while i < (*src).element_count as size_t {
        j = 0 as size_t;
        e = (*src).elements.offset(i as isize);
        while j < (*e).register_count as size_t {
            (*d).semantic_name = vkd3d_strdup((*e).semantic_name);
            if (*d).semantic_name.is_null() {
                vkd3d_shader_free_shader_signature(signature);
                return r#false != 0;
            }
            (*d).semantic_index = ((*e).semantic_index as size_t).wrapping_add(j)
                as ::core::ffi::c_uint;
            (*d).stream_index = (*e).stream_index;
            (*d).sysval_semantic = (*e).sysval_semantic;
            (*d).component_type = (*e).component_type;
            (*d).register_index = ((*e).register_index as size_t).wrapping_add(j)
                as ::core::ffi::c_uint;
            (*d).mask = (*e).mask;
            (*d).used_mask = (*e).used_mask;
            (*d).min_precision = (*e).min_precision;
            d = d.offset(1);
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn vkd3d_shader_scan_error_(
    mut context: *mut vkd3d_shader_scan_context,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(
        (*context).message_context,
        &raw mut (*context).location,
        error,
        function,
        format,
        args,
    );
}
unsafe extern "C" fn vkd3d_shader_scan_warning_(
    mut context: *mut vkd3d_shader_scan_context,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vwarning(
        (*context).message_context,
        &raw mut (*context).location,
        error,
        function,
        format,
        args,
    );
}
unsafe extern "C" fn vkd3d_shader_scan_context_init(
    mut context: *mut vkd3d_shader_scan_context,
    mut version: *const vkd3d_shader_version,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut scan_descriptor_info: *mut vsir_descriptor_info,
    mut combined_sampler_info: *mut vkd3d_shader_scan_combined_resource_sampler_info,
    mut message_context: *mut vkd3d_shader_message_context,
) {
    memset(
        context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_scan_context>(),
    );
    vsir_compile_info_init(&raw mut (*context).compile_info, compile_info);
    (*context).version = version;
    (*context).scan_descriptor_info = scan_descriptor_info;
    (*context).message_context = message_context;
    (*context).location.source_name = (*compile_info).source_name;
    (*context).location.line = 2 as ::core::ffi::c_uint;
    (*context).combined_sampler_info = combined_sampler_info;
    (*context).d3dbc_source_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_D3DBC_SOURCE_INFO,
    ) as *const vkd3d_shader_d3dbc_source_info;
}
unsafe extern "C" fn vkd3d_shader_scan_context_cleanup(
    mut context: *mut vkd3d_shader_scan_context,
) {
    vkd3d_free((*context).cf_info as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn vkd3d_shader_scan_get_current_cf_info(
    mut context: *mut vkd3d_shader_scan_context,
) -> *mut vkd3d_shader_cf_info {
    if (*context).cf_info_count == 0 {
        return ::core::ptr::null_mut::<vkd3d_shader_cf_info>();
    }
    return (*context)
        .cf_info
        .offset((*context).cf_info_count.wrapping_sub(1 as size_t) as isize);
}
unsafe extern "C" fn vkd3d_shader_scan_push_cf_info(
    mut context: *mut vkd3d_shader_scan_context,
) -> *mut vkd3d_shader_cf_info {
    let mut cf_info: *mut vkd3d_shader_cf_info = ::core::ptr::null_mut::<
        vkd3d_shader_cf_info,
    >();
    if !vkd3d_array_reserve(
        &raw mut (*context).cf_info as *mut *mut ::core::ffi::c_void,
        &raw mut (*context).cf_info_size,
        (*context).cf_info_count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<vkd3d_shader_cf_info>(),
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_scan_push_cf_info\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to allocate UAV range.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return ::core::ptr::null_mut::<vkd3d_shader_cf_info>();
    }
    let c2rust_fresh3 = (*context).cf_info_count;
    (*context).cf_info_count = (*context).cf_info_count.wrapping_add(1);
    cf_info = (*context).cf_info.offset(c2rust_fresh3 as isize)
        as *mut vkd3d_shader_cf_info;
    memset(
        cf_info as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_cf_info>(),
    );
    return cf_info;
}
unsafe extern "C" fn vkd3d_shader_scan_pop_cf_info(
    mut context: *mut vkd3d_shader_scan_context,
) {
    if (*context).cf_info_count == 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_scan_pop_cf_info\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"context->cf_info_count\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    (*context).cf_info_count = (*context).cf_info_count.wrapping_sub(1);
}
unsafe extern "C" fn vkd3d_shader_scan_find_innermost_breakable_cf_info(
    mut context: *mut vkd3d_shader_scan_context,
) -> *mut vkd3d_shader_cf_info {
    let mut count: size_t = (*context).cf_info_count;
    let mut cf_info: *mut vkd3d_shader_cf_info = ::core::ptr::null_mut::<
        vkd3d_shader_cf_info,
    >();
    while count != 0 {
        count = count.wrapping_sub(1);
        cf_info = (*context).cf_info.offset(count as isize) as *mut vkd3d_shader_cf_info;
        if (*cf_info).r#type.0 == C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_LOOP.0
            || (*cf_info).r#type.0 == C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_REP.0
            || (*cf_info).r#type.0 == C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_SWITCH.0
        {
            return cf_info;
        }
    }
    return ::core::ptr::null_mut::<vkd3d_shader_cf_info>();
}
unsafe extern "C" fn vkd3d_shader_scan_find_innermost_loop_cf_info(
    mut context: *mut vkd3d_shader_scan_context,
) -> *mut vkd3d_shader_cf_info {
    let mut count: size_t = (*context).cf_info_count;
    let mut cf_info: *mut vkd3d_shader_cf_info = ::core::ptr::null_mut::<
        vkd3d_shader_cf_info,
    >();
    while count != 0 {
        count = count.wrapping_sub(1);
        cf_info = (*context).cf_info.offset(count as isize) as *mut vkd3d_shader_cf_info;
        if (*cf_info).r#type.0 == C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_LOOP.0 {
            return cf_info;
        }
    }
    return ::core::ptr::null_mut::<vkd3d_shader_cf_info>();
}
unsafe extern "C" fn vkd3d_shader_scan_add_uav_flag(
    mut context: *const vkd3d_shader_scan_context,
    mut reg: *const vsir_operand,
    mut flag: uint32_t,
) {
    let mut range_id: ::core::ffi::c_uint = (*reg).idx[0usize].offset;
    let mut i: ::core::ffi::c_uint = 0;
    if (*context).scan_descriptor_info.is_null() {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*(*context).scan_descriptor_info).count {
        if (*(*(*context).scan_descriptor_info).descriptors.offset(i as isize)).r#type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0
            && (*(*(*context).scan_descriptor_info).descriptors.offset(i as isize))
                .register_id == range_id
        {
            (*(*(*context).scan_descriptor_info).descriptors.offset(i as isize)).flags
                |= flag as ::core::ffi::c_uint;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn vkd3d_shader_instruction_is_uav_read(
    mut instruction: *const vkd3d_shader_instruction,
) -> bool {
    let mut opcode: vkd3d_shader_opcode = (*instruction).opcode;
    return vkd3d_shader_opcode::VSIR_OP_ATOMIC_AND.0 <= opcode.0
        && opcode.0 <= vkd3d_shader_opcode::VSIR_OP_ATOMIC_XOR.0
        || vsir_opcode_is_imm_atomic(opcode) as ::core::ffi::c_int != 0
        || opcode.0 == vkd3d_shader_opcode::VSIR_OP_LD_UAV_TYPED.0
        || opcode.0 == vkd3d_shader_opcode::VSIR_OP_LD_RAW.0
            && (*(*instruction).src.offset(1isize)).reg.r#type.0
                == vsir_register_type::VSIR_REGISTER_UAV.0
        || opcode.0 == vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED.0
            && (*(*instruction).src.offset(2isize)).reg.r#type.0
                == vsir_register_type::VSIR_REGISTER_UAV.0;
}
unsafe extern "C" fn vkd3d_shader_scan_record_uav_read(
    mut context: *mut vkd3d_shader_scan_context,
    mut reg: *const vsir_operand,
) {
    vkd3d_shader_scan_add_uav_flag(
        context,
        reg,
        vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_READ.0
            as ::core::ffi::c_int as uint32_t,
    );
}
unsafe extern "C" fn vkd3d_shader_instruction_is_uav_counter(
    mut instruction: *const vkd3d_shader_instruction,
) -> bool {
    let mut opcode: vkd3d_shader_opcode = (*instruction).opcode;
    return opcode.0 == vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_ALLOC.0
        || opcode.0 == vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CONSUME.0;
}
unsafe extern "C" fn vkd3d_shader_scan_record_uav_counter(
    mut context: *mut vkd3d_shader_scan_context,
    mut reg: *const vsir_operand,
) {
    vkd3d_shader_scan_add_uav_flag(
        context,
        reg,
        vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_COUNTER
            .0 as ::core::ffi::c_int as uint32_t,
    );
}
unsafe extern "C" fn vkd3d_shader_instruction_is_uav_atomic_op(
    mut instruction: *const vkd3d_shader_instruction,
) -> bool {
    let mut opcode: vkd3d_shader_opcode = (*instruction).opcode;
    return vkd3d_shader_opcode::VSIR_OP_ATOMIC_AND.0 <= opcode.0
        && opcode.0 <= vkd3d_shader_opcode::VSIR_OP_ATOMIC_XOR.0
        || vsir_opcode_is_imm_atomic(opcode) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn vkd3d_shader_scan_record_uav_atomic_op(
    mut context: *mut vkd3d_shader_scan_context,
    mut reg: *const vsir_operand,
) {
    vkd3d_shader_scan_add_uav_flag(
        context,
        reg,
        vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_ATOMICS
            .0 as ::core::ffi::c_int as uint32_t,
    );
}
unsafe extern "C" fn vkd3d_shader_scan_add_descriptor(
    mut context: *mut vkd3d_shader_scan_context,
    mut r#type: vkd3d_shader_descriptor_type,
    mut reg: *const vsir_operand,
    mut range: *const vsir_register_range,
    mut resource_type: vkd3d_shader_resource_type,
    mut resource_data_type: vsir_data_type,
) -> *mut vsir_descriptor {
    let mut info: *mut vsir_descriptor_info = (*context).scan_descriptor_info;
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    if info.is_null() {
        return ::core::ptr::null_mut::<vsir_descriptor>();
    }
    if !vkd3d_array_reserve(
        &raw mut (*info).descriptors as *mut *mut ::core::ffi::c_void,
        &raw mut (*info).capacity,
        (*info).count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<vsir_descriptor>(),
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_scan_add_descriptor\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to allocate descriptor info.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return ::core::ptr::null_mut::<vsir_descriptor>();
    }
    d = (*info).descriptors.offset((*info).count as isize);
    memset(
        d as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vsir_descriptor>(),
    );
    (*d).r#type = r#type;
    (*d).register_id = (*reg).idx[0usize].offset;
    (*d).register_space = (*range).space;
    (*d).register_index = (*range).first;
    (*d).resource_type = resource_type;
    (*d).resource_data_type = resource_data_type;
    (*d).count = if (*range).last == !(0 as ::core::ffi::c_uint) {
        !(0 as ::core::ffi::c_uint)
    } else {
        (*range).last.wrapping_sub((*range).first).wrapping_add(1 as ::core::ffi::c_uint)
    };
    (*info).count = (*info).count.wrapping_add(1);
    return d;
}
unsafe extern "C" fn vkd3d_shader_scan_constant_buffer_declaration(
    mut context: *mut vkd3d_shader_scan_context,
    mut instruction: *const vkd3d_shader_instruction,
) {
    let mut cb: *const vkd3d_shader_constant_buffer = &raw const (*instruction)
        .declaration
        .cb;
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    d = vkd3d_shader_scan_add_descriptor(
        context,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV,
        &raw const (*cb).src.reg,
        &raw const (*cb).range,
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
        vsir_data_type::VSIR_DATA_U32,
    );
    if d.is_null() {
        return;
    }
    (*crate::required(d)).buffer_size = (*cb).size;
}
unsafe extern "C" fn vkd3d_shader_scan_sampler_declaration(
    mut context: *mut vkd3d_shader_scan_context,
    mut instruction: *const vkd3d_shader_instruction,
) {
    let mut sampler: *const vkd3d_shader_sampler = &raw const (*instruction)
        .declaration
        .sampler;
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    d = vkd3d_shader_scan_add_descriptor(
        context,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER,
        &raw const (*sampler).src.reg,
        &raw const (*sampler).range,
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE,
        vsir_data_type::VSIR_DATA_UNUSED,
    );
    if d.is_null() {
        return;
    }
    if (*instruction).flags & VKD3DSI_SAMPLER_COMPARISON_MODE as uint32_t != 0 {
        (*crate::required(d)).flags
            |= vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE
                .0;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_find_descriptor(
    mut info: *const vsir_descriptor_info,
    mut r#type: vkd3d_shader_descriptor_type,
    mut register_id: ::core::ffi::c_uint,
) -> *const vsir_descriptor {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*info).count {
        let mut d: *const vsir_descriptor = (*info).descriptors.offset(i as isize);
        if (*d).r#type.0 == r#type.0 && (*d).register_id == register_id {
            return d;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<vsir_descriptor>();
}
unsafe extern "C" fn vkd3d_shader_scan_combined_sampler_usage(
    mut context: *mut vkd3d_shader_scan_context,
    mut resource: *const vsir_operand,
    mut sampler: *const vsir_operand,
) {
    let mut info: *mut vkd3d_shader_scan_combined_resource_sampler_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_combined_resource_sampler_info,
    >();
    let mut s: *mut vkd3d_shader_combined_resource_sampler_info = ::core::ptr::null_mut::<
        vkd3d_shader_combined_resource_sampler_info,
    >();
    let mut resource_space: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut sampler_space: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    info = (*context).combined_sampler_info;
    if info.is_null() {
        return;
    }
    if (*resource).r#type.0 == vsir_register_type::VSIR_REGISTER_RESOURCE.0 {
        resource_idx = (*resource).idx[1usize].offset;
    } else {
        resource_idx = (*resource).idx[0usize].offset;
    }
    if sampler.is_null() {
        sampler_idx = VKD3D_SHADER_DUMMY_SAMPLER_INDEX;
    } else if (*crate::required(sampler)).r#type.0 == vsir_register_type::VSIR_REGISTER_SAMPLER.0 {
        sampler_idx = (*crate::required(sampler)).idx[1usize].offset;
    } else {
        sampler_idx = (*crate::required(sampler)).idx[0usize].offset;
    }
    if vkd3d_shader_ver_ge(
        (*context).version,
        5 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
    ) {
        let mut dynamic_resource: bool = false;
        let mut dynamic_sampler: bool = false;
        let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
        dynamic_resource = !(*resource).idx[1usize].rel_addr.is_null();
        if dynamic_resource {
            vkd3d_shader_scan_warning_(
                context,
                vkd3d_shader_error::VKD3D_SHADER_WARNING_VSIR_DYNAMIC_DESCRIPTOR_ARRAY,
                b"vkd3d_shader_scan_combined_sampler_usage\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Resource descriptor array %u is being dynamically indexed, not recording a combined resource-sampler pair.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*resource).idx[0usize].offset) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        dynamic_sampler = !sampler.is_null()
            && !(*crate::required(sampler)).idx[1usize].rel_addr.is_null();
        if dynamic_sampler {
            vkd3d_shader_scan_warning_(
                context,
                vkd3d_shader_error::VKD3D_SHADER_WARNING_VSIR_DYNAMIC_DESCRIPTOR_ARRAY,
                b"vkd3d_shader_scan_combined_sampler_usage\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Sampler descriptor array %u is being dynamically indexed, not recording a combined resource-sampler pair.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(sampler)).idx[0usize].offset) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if dynamic_resource as ::core::ffi::c_int != 0
            || dynamic_sampler as ::core::ffi::c_int != 0
        {
            return;
        }
        d = vkd3d_shader_find_descriptor(
            (*context).scan_descriptor_info,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
            (*resource).idx[0usize].offset,
        );
        if !d.is_null() {
            resource_space = (*crate::required(d)).register_space;
        }
        if !sampler.is_null()
            && {
                d = vkd3d_shader_find_descriptor(
                    (*context).scan_descriptor_info,
                    vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER,
                    (*crate::required(sampler)).idx[0usize].offset,
                );
                !d.is_null()
            }
        {
            sampler_space = (*crate::required(d)).register_space;
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*info).combined_sampler_count {
        s = (*info).combined_samplers.offset(i as isize);
        if (*s).resource_space == resource_space && (*s).resource_index == resource_idx
            && (*s).sampler_space == sampler_space && (*s).sampler_index == sampler_idx
        {
            return;
        }
        i = i.wrapping_add(1);
    }
    if !vkd3d_array_reserve(
        &raw mut (*info).combined_samplers as *mut *mut ::core::ffi::c_void,
        &raw mut (*context).combined_samplers_size,
        (*info).combined_sampler_count.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
        ::core::mem::size_of::<vkd3d_shader_combined_resource_sampler_info>(),
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_scan_combined_sampler_usage\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed to allocate combined sampler info.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    let c2rust_fresh2 = (*info).combined_sampler_count;
    (*info).combined_sampler_count = (*info).combined_sampler_count.wrapping_add(1);
    s = (*info).combined_samplers.offset(c2rust_fresh2 as isize);
    (*s).resource_space = resource_space;
    (*s).resource_index = resource_idx;
    (*s).sampler_space = sampler_space;
    (*s).sampler_index = sampler_idx;
}
unsafe extern "C" fn vkd3d_shader_scan_resource_declaration(
    mut context: *mut vkd3d_shader_scan_context,
    mut resource: *const vkd3d_shader_resource,
    mut resource_type: vkd3d_shader_resource_type,
    mut resource_data_type: vsir_data_type,
    mut sample_count: ::core::ffi::c_uint,
    mut structure_stride: ::core::ffi::c_uint,
    mut raw: bool,
    mut flags: uint32_t,
) {
    let mut r#type: vkd3d_shader_descriptor_type = vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV;
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    if (*resource).reg.reg.r#type.0 == vsir_register_type::VSIR_REGISTER_UAV.0 {
        r#type = vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV;
    } else {
        r#type = vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV;
    }
    d = vkd3d_shader_scan_add_descriptor(
        context,
        r#type,
        &raw const (*resource).reg.reg,
        &raw const (*resource).range,
        resource_type,
        resource_data_type,
    );
    if d.is_null() {
        return;
    }
    (*crate::required(d)).sample_count = sample_count;
    (*crate::required(d)).structure_stride = structure_stride;
    if raw {
        (*crate::required(d)).flags
            |= vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_RAW_BUFFER
                .0;
    }
    if r#type.0 == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0 {
        (*crate::required(d)).uav_flags = flags;
    }
}
unsafe extern "C" fn vkd3d_shader_scan_typed_resource_declaration(
    mut context: *mut vkd3d_shader_scan_context,
    mut instruction: *const vkd3d_shader_instruction,
) {
    let mut semantic: *const vkd3d_shader_semantic = &raw const (*instruction)
        .declaration
        .semantic;
    if (*semantic).resource_data_type[0usize].0
        != (*semantic).resource_data_type[1usize].0
        || (*semantic).resource_data_type[0usize].0
            != (*semantic).resource_data_type[2usize].0
        || (*semantic).resource_data_type[0usize].0
            != (*semantic).resource_data_type[3usize].0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_shader_scan_typed_resource_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Resource data types are different (%#x, %#x, %#x, %#x).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*semantic).resource_data_type[0usize].0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*semantic).resource_data_type[1usize].0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*semantic).resource_data_type[2usize].0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*semantic).resource_data_type[3usize].0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_shader_scan_resource_declaration(
        context,
        &raw const (*semantic).resource,
        (*semantic).resource_type,
        (*semantic).resource_data_type[0usize],
        (*semantic).sample_count,
        0 as ::core::ffi::c_uint,
        r#false != 0,
        (*instruction).flags,
    );
}
unsafe extern "C" fn vkd3d_shader_scan_instruction(
    mut context: *mut vkd3d_shader_scan_context,
    mut instruction: *const vkd3d_shader_instruction,
) -> ::core::ffi::c_int {
    let mut sampler_reg: *const vsir_operand = ::core::ptr::null::<vsir_operand>();
    let mut cf_info: *mut vkd3d_shader_cf_info = ::core::ptr::null_mut::<
        vkd3d_shader_cf_info,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    (*context).location = (*crate::required(instruction)).location;
    's_458: {
        match (*crate::required(instruction)).opcode {
            vkd3d_shader_opcode::VSIR_OP_DCL_CONSTANT_BUFFER => {
                vkd3d_shader_scan_constant_buffer_declaration(context, instruction);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_DCL_SAMPLER => {
                vkd3d_shader_scan_sampler_declaration(context, instruction);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_DCL => {
                if (*crate::required(instruction)).declaration.semantic.resource_type.0
                    == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE.0
                    || (*crate::required(instruction)).declaration.semantic.resource.reg.reg.r#type.0
                        == vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER.0
                {
                    break 's_458;
                }
            }
            vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED => {}
            vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_RAW
            | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW => {
                vkd3d_shader_scan_resource_declaration(
                    context,
                    &raw const (*crate::required(instruction)).declaration.raw_resource.resource,
                    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
                    vsir_data_type::VSIR_DATA_U32,
                    0 as ::core::ffi::c_uint,
                    0 as ::core::ffi::c_uint,
                    r#true != 0,
                    (*crate::required(instruction)).flags,
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_STRUCTURED
            | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_STRUCTURED => {
                vkd3d_shader_scan_resource_declaration(
                    context,
                    &raw const (*crate::required(instruction)).declaration.structured_resource.resource,
                    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
                    vsir_data_type::VSIR_DATA_U32,
                    0 as ::core::ffi::c_uint,
                    (*crate::required(instruction)).declaration.structured_resource.byte_stride,
                    r#false != 0,
                    (*crate::required(instruction)).flags,
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_IF | vkd3d_shader_opcode::VSIR_OP_IFC => {
                cf_info = vkd3d_shader_scan_push_cf_info(context);
                (*crate::required(cf_info)).r#type = C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_IF;
                (*crate::required(cf_info)).inside_block = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_ELSE => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0 != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_IF.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98else\xE2\x80\x99 instruction without corresponding \xE2\x80\x98if\xE2\x80\x99 block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                (*crate::required(cf_info)).inside_block = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_ENDIF => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0 != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_IF.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98endif\xE2\x80\x99 instruction without corresponding \xE2\x80\x98if\xE2\x80\x99 block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                vkd3d_shader_scan_pop_cf_info(context);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_LOOP => {
                cf_info = vkd3d_shader_scan_push_cf_info(context);
                (*crate::required(cf_info)).r#type = C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_LOOP;
                (*crate::required(cf_info)).inside_block = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_ENDLOOP => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0 != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_LOOP.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98endloop\xE2\x80\x99 instruction without corresponding \xE2\x80\x98loop\xE2\x80\x99 block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                vkd3d_shader_scan_pop_cf_info(context);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_REP => {
                cf_info = vkd3d_shader_scan_push_cf_info(context);
                (*crate::required(cf_info)).r#type = C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_REP;
                (*crate::required(cf_info)).inside_block = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_ENDREP => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0 != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_REP.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98endrep\xE2\x80\x99 instruction without corresponding \xE2\x80\x98rep\xE2\x80\x99 block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                vkd3d_shader_scan_pop_cf_info(context);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_SWITCH => {
                cf_info = vkd3d_shader_scan_push_cf_info(context);
                (*crate::required(cf_info)).r#type = C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_SWITCH;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_ENDSWITCH => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0
                        != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_SWITCH.0
                    || (*crate::required(cf_info)).inside_block as ::core::ffi::c_int != 0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98endswitch\xE2\x80\x99 instruction without corresponding \xE2\x80\x98switch\xE2\x80\x99 block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                vkd3d_shader_scan_pop_cf_info(context);
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_CASE => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0
                        != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_SWITCH.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98case\xE2\x80\x99 instruction outside switch block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                (*crate::required(cf_info)).inside_block = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_DEFAULT => {
                cf_info = vkd3d_shader_scan_get_current_cf_info(context);
                if cf_info.is_null()
                    || (*crate::required(cf_info)).r#type.0
                        != C2Rust_Unnamed_6::VKD3D_SHADER_BLOCK_SWITCH.0
                {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98default\xE2\x80\x99 instruction outside switch block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                if (*crate::required(cf_info)).has_default {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered duplicate \xE2\x80\x98default\xE2\x80\x99 instruction inside the current switch block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                (*crate::required(cf_info)).inside_block = r#true != 0;
                (*crate::required(cf_info)).has_default = r#true != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_BREAK => {
                cf_info = vkd3d_shader_scan_find_innermost_breakable_cf_info(context);
                if cf_info.is_null() {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98break\xE2\x80\x99 instruction outside breakable block.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                (*crate::required(cf_info)).inside_block = r#false != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_BREAKP => {
                cf_info = vkd3d_shader_scan_find_innermost_loop_cf_info(context);
                if cf_info.is_null() {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98breakp\xE2\x80\x99 instruction outside loop.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_CONTINUE => {
                cf_info = vkd3d_shader_scan_find_innermost_loop_cf_info(context);
                if cf_info.is_null() {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98continue\xE2\x80\x99 instruction outside loop.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                (*crate::required(cf_info)).inside_block = r#false != 0;
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_CONTINUEP => {
                cf_info = vkd3d_shader_scan_find_innermost_loop_cf_info(context);
                if cf_info.is_null() {
                    vkd3d_shader_scan_error_(
                        context,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF,
                        b"vkd3d_shader_scan_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Encountered \xE2\x80\x98continue\xE2\x80\x99 instruction outside loop.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_RET => {
                if (*context).cf_info_count != 0 {
                    (*(*context)
                        .cf_info
                        .offset(
                            (*context).cf_info_count.wrapping_sub(1 as size_t) as isize,
                        ))
                        .inside_block = r#false != 0;
                }
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_TEXDP3TEX
            | vkd3d_shader_opcode::VSIR_OP_TEXM3x2TEX
            | vkd3d_shader_opcode::VSIR_OP_TEXM3x3SPEC
            | vkd3d_shader_opcode::VSIR_OP_TEXM3x3TEX
            | vkd3d_shader_opcode::VSIR_OP_TEXM3x3VSPEC
            | vkd3d_shader_opcode::VSIR_OP_TEXREG2AR
            | vkd3d_shader_opcode::VSIR_OP_TEXREG2GB
            | vkd3d_shader_opcode::VSIR_OP_TEXREG2RGB => {
                sampler_reg = &raw mut (*(*crate::required(instruction)).dst.offset(0isize)).reg;
                vkd3d_shader_scan_combined_sampler_usage(
                    context,
                    sampler_reg,
                    sampler_reg,
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_GATHER4
            | vkd3d_shader_opcode::VSIR_OP_GATHER4_C
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_B
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD => {
                vkd3d_shader_scan_combined_sampler_usage(
                    context,
                    &raw mut (*(*crate::required(instruction)).src.offset(1isize)).reg,
                    &raw mut (*(*crate::required(instruction)).src.offset(2isize)).reg,
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_GATHER4_PO
            | vkd3d_shader_opcode::VSIR_OP_GATHER4_PO_C => {
                vkd3d_shader_scan_combined_sampler_usage(
                    context,
                    &raw mut (*(*crate::required(instruction)).src.offset(2isize)).reg,
                    &raw mut (*(*crate::required(instruction)).src.offset(3isize)).reg,
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_LD | vkd3d_shader_opcode::VSIR_OP_LD2DMS => {
                vkd3d_shader_scan_combined_sampler_usage(
                    context,
                    &raw mut (*(*crate::required(instruction)).src.offset(1isize)).reg,
                    ::core::ptr::null::<vsir_operand>(),
                );
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_BUFINFO
            | vkd3d_shader_opcode::VSIR_OP_SAMPLE_INFO => {
                if (*(*crate::required(instruction)).src.offset(0isize)).reg.r#type.0
                    == vsir_register_type::VSIR_REGISTER_RESOURCE.0
                {
                    vkd3d_shader_scan_combined_sampler_usage(
                        context,
                        &raw mut (*(*crate::required(instruction)).src.offset(0isize)).reg,
                        ::core::ptr::null::<vsir_operand>(),
                    );
                }
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_LD_RAW
            | vkd3d_shader_opcode::VSIR_OP_RESINFO => {
                if (*(*crate::required(instruction)).src.offset(1isize)).reg.r#type.0
                    == vsir_register_type::VSIR_REGISTER_RESOURCE.0
                {
                    vkd3d_shader_scan_combined_sampler_usage(
                        context,
                        &raw mut (*(*crate::required(instruction)).src.offset(1isize)).reg,
                        ::core::ptr::null::<vsir_operand>(),
                    );
                }
                break 's_458;
            }
            vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED => {
                if (*(*crate::required(instruction)).src.offset(2isize)).reg.r#type.0
                    == vsir_register_type::VSIR_REGISTER_RESOURCE.0
                {
                    vkd3d_shader_scan_combined_sampler_usage(
                        context,
                        &raw mut (*(*crate::required(instruction)).src.offset(2isize)).reg,
                        ::core::ptr::null::<vsir_operand>(),
                    );
                }
                break 's_458;
            }
            _ => {
                break 's_458;
            }
        }
        vkd3d_shader_scan_typed_resource_declaration(context, instruction);
    }
    if vkd3d_shader_instruction_is_uav_read(instruction) {
        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*crate::required(instruction)).dst_count {
            if (*(*crate::required(instruction)).dst.offset(i as isize)).reg.r#type.0
                == vsir_register_type::VSIR_REGISTER_UAV.0
            {
                vkd3d_shader_scan_record_uav_read(
                    context,
                    &raw mut (*(*crate::required(instruction)).dst.offset(i as isize)).reg,
                );
            }
            i = i.wrapping_add(1);
        }
        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*crate::required(instruction)).src_count {
            if (*(*crate::required(instruction)).src.offset(i as isize)).reg.r#type.0
                == vsir_register_type::VSIR_REGISTER_UAV.0
            {
                vkd3d_shader_scan_record_uav_read(
                    context,
                    &raw mut (*(*crate::required(instruction)).src.offset(i as isize)).reg,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    if vkd3d_shader_instruction_is_uav_counter(instruction) {
        vkd3d_shader_scan_record_uav_counter(
            context,
            &raw mut (*(*crate::required(instruction)).src.offset(0isize)).reg,
        );
    }
    if vkd3d_shader_instruction_is_uav_atomic_op(instruction) {
        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*crate::required(instruction)).dst_count {
            if (*(*crate::required(instruction)).dst.offset(i as isize)).reg.r#type.0
                == vsir_register_type::VSIR_REGISTER_UAV.0
            {
                vkd3d_shader_scan_record_uav_atomic_op(
                    context,
                    &raw mut (*(*crate::required(instruction)).dst.offset(i as isize)).reg,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn vkd3d_resource_data_type_from_data_type(
    mut data_type: vsir_data_type,
) -> vkd3d_shader_resource_data_type {
    match data_type {
        vsir_data_type::VSIR_DATA_F32 => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_FLOAT;
        }
        vsir_data_type::VSIR_DATA_F64 => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_DOUBLE;
        }
        vsir_data_type::VSIR_DATA_I32 => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_INT;
        }
        vsir_data_type::VSIR_DATA_U32 => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_UINT;
        }
        vsir_data_type::VSIR_DATA_SNORM => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_SNORM;
        }
        vsir_data_type::VSIR_DATA_UNORM => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_UNORM;
        }
        vsir_data_type::VSIR_DATA_MIXED => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_MIXED;
        }
        vsir_data_type::VSIR_DATA_CONTINUED => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_CONTINUED;
        }
        vsir_data_type::VSIR_DATA_UNUSED => {
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_NONE;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vkd3d_resource_data_type_from_data_type\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid resource data type %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (data_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_FLOAT;
        }
    };
}
unsafe extern "C" fn convert_descriptor_info(
    mut context: *mut vkd3d_shader_scan_context,
    mut info: *mut vkd3d_shader_scan_descriptor_info,
    mut vsir: *const vsir_descriptor_info,
) -> vkd3d_result {
    let mut i: ::core::ffi::c_uint = 0;
    (*crate::required(info)).descriptors = vkd3d_calloc(
        (*vsir).count,
        ::core::mem::size_of::<vkd3d_shader_descriptor_info>(),
    ) as *mut vkd3d_shader_descriptor_info;
    if (*crate::required(info)).descriptors.is_null() {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*vsir).count {
        let mut dst: *mut vkd3d_shader_descriptor_info = (*crate::required(info))
            .descriptors
            .offset(i as isize);
        let mut src: *const vsir_descriptor = (*vsir).descriptors.offset(i as isize);
        (*dst).r#type = (*src).r#type;
        (*dst).register_space = (*src).register_space;
        (*dst).register_index = (*src).register_index;
        (*dst).resource_type = (*src).resource_type;
        (*dst).resource_data_type = vkd3d_resource_data_type_from_data_type(
            (*src).resource_data_type,
        );
        (*dst).flags = (*src).flags;
        (*dst).count = (*src).count;
        if (*context).compile_info.api_version.0
            <= vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_15.0
            && (*dst).r#type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER.0
        {
            (*dst).resource_data_type = vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_UINT;
        }
        if (*context).compile_info.api_version.0
            < vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_3.0
            && (*dst).resource_data_type.0
                >= vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_MIXED.0
        {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"convert_descriptor_info\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid resource data type %#x for API version %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*src).resource_data_type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*context).compile_info.api_version.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            (*dst).resource_data_type = vkd3d_shader_resource_data_type::VKD3D_SHADER_RESOURCE_DATA_FLOAT;
        }
        i = i.wrapping_add(1);
    }
    (*crate::required(info)).descriptor_count = (*vsir).count as ::core::ffi::c_uint;
    return vkd3d_result::VKD3D_OK;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vsir_descriptor_info_cleanup(
    mut info: *mut vsir_descriptor_info,
) {
    vkd3d_free((*info).descriptors as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn vsir_program_scan(
    mut program: *mut vsir_program,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
    mut add_descriptor_info: bool,
) -> ::core::ffi::c_int {
    let mut it: vsir_program_iterator = vsir_program_iterator(
        &raw mut (*program).instructions,
    );
    let mut combined_sampler_info: *mut vkd3d_shader_scan_combined_resource_sampler_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_combined_resource_sampler_info,
    >();
    let mut tessellation_info: *mut vkd3d_shader_scan_hull_shader_tessellation_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_hull_shader_tessellation_info,
    >();
    let mut thread_group_size_info: *mut vkd3d_shader_scan_thread_group_size_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_thread_group_size_info,
    >();
    let mut denormal_mode_info: *mut vkd3d_shader_scan_denormal_mode_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_denormal_mode_info,
    >();
    let mut descriptor_info: *mut vkd3d_shader_scan_descriptor_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_descriptor_info,
    >();
    let mut signature_info: *mut vkd3d_shader_scan_signature_info = ::core::ptr::null_mut::<
        vkd3d_shader_scan_signature_info,
    >();
    let mut context: vkd3d_shader_scan_context = vkd3d_shader_scan_context {
        compile_info: vsir_compile_info {
            formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
            api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
            matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
            denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
            c2rust_padding: [0; 1],
        },
        version: ::core::ptr::null::<vkd3d_shader_version>(),
        d3dbc_source_info: ::core::ptr::null::<vkd3d_shader_d3dbc_source_info>(),
        scan_descriptor_info: ::core::ptr::null_mut::<vsir_descriptor_info>(),
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        cf_info: ::core::ptr::null_mut::<vkd3d_shader_cf_info>(),
        cf_info_size: 0,
        cf_info_count: 0,
        combined_sampler_info: ::core::ptr::null_mut::<
            vkd3d_shader_scan_combined_resource_sampler_info,
        >(),
        combined_samplers_size: 0,
    };
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    let mut ret: ::core::ffi::c_int = vkd3d_result::VKD3D_OK.0;
    descriptor_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DESCRIPTOR_INFO,
    ) as *mut vkd3d_shader_scan_descriptor_info;
    if !descriptor_info.is_null() {
        add_descriptor_info = r#true != 0;
    }
    signature_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_SIGNATURE_INFO,
    ) as *mut vkd3d_shader_scan_signature_info;
    combined_sampler_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_COMBINED_RESOURCE_SAMPLER_INFO,
    ) as *mut vkd3d_shader_scan_combined_resource_sampler_info;
    if !combined_sampler_info.is_null() {
        (*crate::required(combined_sampler_info)).combined_samplers = ::core::ptr::null_mut::<
            vkd3d_shader_combined_resource_sampler_info,
        >();
        (*crate::required(combined_sampler_info)).combined_sampler_count = 0 as ::core::ffi::c_uint;
        add_descriptor_info = r#true != 0;
    }
    if (*program).normalisation_flags.has_descriptor_info {
        add_descriptor_info = r#false != 0;
    }
    tessellation_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_HULL_SHADER_TESSELLATION_INFO,
    ) as *mut vkd3d_shader_scan_hull_shader_tessellation_info;
    thread_group_size_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_THREAD_GROUP_SIZE_INFO,
    ) as *mut vkd3d_shader_scan_thread_group_size_info;
    denormal_mode_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DENORMAL_MODE_INFO,
    ) as *mut vkd3d_shader_scan_denormal_mode_info;
    vkd3d_shader_scan_context_init(
        &raw mut context,
        &raw mut (*program).shader_version,
        compile_info,
        if add_descriptor_info as ::core::ffi::c_int != 0 {
            &raw mut (*program).descriptors
        } else {
            ::core::ptr::null_mut::<vsir_descriptor_info>()
        },
        combined_sampler_info,
        message_context,
    );
    if add_descriptor_info {
        (*program).normalisation_flags.has_descriptor_info = r#true != 0;
    }
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE.0 as ::core::ffi::c_int != 0
    {
        vsir_program_trace(program);
    }
    ins = vsir_program_iterator_head(&raw mut it);
    while let Some(current_instruction) = crate::RequiredPointer::checked(ins) {
        ret = vkd3d_shader_scan_instruction(&raw mut context, current_instruction);
        if ret < 0 as ::core::ffi::c_int {
            break;
        }
        ins = vsir_program_iterator_next(&raw mut it);
    }
    if ret == 0 && !signature_info.is_null() {
        if !vkd3d_shader_signature_from_vsir(
            &raw mut (*crate::required(signature_info)).input,
            &raw mut (*program).input_signature,
        )
            || !vkd3d_shader_signature_from_vsir(
                &raw mut (*crate::required(signature_info)).output,
                &raw mut (*program).output_signature,
            )
            || !vkd3d_shader_signature_from_vsir(
                &raw mut (*crate::required(signature_info)).patch_constant,
                &raw mut (*program).patch_constant_signature,
            )
        {
            ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        }
    }
    if ret == 0 && !descriptor_info.is_null() {
        ret = convert_descriptor_info(
                &raw mut context,
                descriptor_info,
                &raw mut (*program).descriptors,
            )
            .0;
    }
    if ret == 0 && !tessellation_info.is_null() {
        (*crate::required(tessellation_info)).output_primitive = (*program).tess_output_primitive;
        (*crate::required(tessellation_info)).partitioning = (*program).tess_partitioning;
    }
    if ret == 0 && !thread_group_size_info.is_null() {
        (*crate::required(thread_group_size_info)).x = (*program).thread_group_size.x;
        (*crate::required(thread_group_size_info)).y = (*program).thread_group_size.y;
        (*crate::required(thread_group_size_info)).z = (*program).thread_group_size.z;
    }
    if ret == 0 && !denormal_mode_info.is_null() {
        (*crate::required(denormal_mode_info)).f16_denormal_mode = (*program).f16_denormal_mode;
        (*crate::required(denormal_mode_info)).f32_denormal_mode = (*program).f32_denormal_mode;
        (*crate::required(denormal_mode_info)).f64_denormal_mode = (*program).f64_denormal_mode;
    }
    if ret < 0 as ::core::ffi::c_int {
        if !combined_sampler_info.is_null() {
            vkd3d_shader_free_scan_combined_resource_sampler_info(combined_sampler_info);
        }
        if !descriptor_info.is_null() {
            vkd3d_shader_free_scan_descriptor_info(descriptor_info);
        }
        if !signature_info.is_null() {
            vkd3d_shader_free_scan_signature_info(signature_info);
        }
    }
    vkd3d_shader_scan_context_cleanup(&raw mut context);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_scan(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut message_context: vkd3d_shader_message_context = vkd3d_shader_message_context {
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        messages: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
    };
    let mut reflection_data: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut dump_data: shader_dump_data = shader_dump_data {
        checksum: [0; 16],
        path: ::core::ptr::null::<::core::ffi::c_char>(),
        profile: ::core::ptr::null::<::core::ffi::c_char>(),
        source_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
        target_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut program: vsir_program = vsir_program {
        shader_version: vkd3d_shader_version {
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major: 0,
            minor: 0,
        },
        instructions: vkd3d_shader_instruction_array {
            elements: ::core::ptr::null_mut::<vkd3d_shader_instruction>(),
            capacity: 0,
            count: 0,
        },
        input_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        output_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        patch_constant_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        descriptors: vsir_descriptor_info {
            descriptors: ::core::ptr::null_mut::<vsir_descriptor>(),
            capacity: 0,
            count: 0,
        },
        tgsms: ::core::ptr::null_mut::<vsir_tgsm>(),
        tgsm_capacity: 0,
        tgsm_count: 0,
        parameter_count: 0,
        parameters: ::core::ptr::null::<vkd3d_shader_parameter1>(),
        free_parameters: false,
        input_control_point_count: 0,
        output_control_point_count: 0,
        thread_group_size: vsir_thread_group_size {
            x: 0,
            y: 0,
            z: 0,
        },
        block_count: 0,
        temp_count: 0,
        ssa_count: 0,
        global_flags: vsir_global_flags(0),
        use_vocp: false,
        has_point_size: false,
        has_point_coord: false,
        has_fog: false,
        diffuse_written_mask: 0,
        cf_type: vsir_control_flow_type::VSIR_CF_STRUCTURED,
        tess_domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
        tess_partitioning: vkd3d_shader_tessellator_partitioning(0),
        tess_output_primitive: vkd3d_shader_tessellator_output_primitive(0),
        input_primitive: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        output_topology: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        vertices_out_count: 0,
        normalisation_level: vsir_normalisation_level::VSIR_NORMALISED_SM1,
        normalisation_flags: vsir_normalisation_flags {
            has_descriptor_info: false,
            has_no_modifiers: false,
            normalised_clip_cull_arrays: false,
        },
        io_dcls: [0; 2],
        features: vsir_features { rovs: false },
        source_files: vkd3d_shader_source_list {
            sources: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            capacity: 0,
            count: 0,
        },
        block_names: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        block_name_count: 0,
        icbs: ::core::ptr::null_mut::<*mut vkd3d_shader_immediate_constant_buffer>(),
        icb_capacity: 0,
        icb_count: 0,
        src_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        dst_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        f16_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f32_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f64_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
    };
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_scan\0".as_ptr() as *const ::core::ffi::c_char,
        b"compile_info %p, messages %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (compile_info) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !messages.is_null() {
        *messages = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ret = vkd3d_shader_validate_compile_info(compile_info, r#false != 0);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    init_scan_signature_info(compile_info);
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        (*compile_info).log_level,
    );
    fill_shader_dump_data(compile_info, &raw mut dump_data);
    vkd3d_shader_dump_shader(
        &raw mut dump_data,
        (*compile_info).source.code,
        (*compile_info).source.size,
        shader_dump_type::SHADER_DUMP_TYPE_SOURCE,
    );
    ret = vsir_parse(
            compile_info,
            vkd3d_shader_init_config_flags(),
            &raw mut dump_data,
            &raw mut message_context,
            &raw mut program,
            &raw mut reflection_data,
        )
        .0;
    if ret == 0 {
        ret = vsir_program_scan(
            &raw mut program,
            compile_info,
            &raw mut message_context,
            r#false != 0,
        );
        vkd3d_shader_free_shader_code(&raw mut reflection_data);
        vsir_program_cleanup(&raw mut program);
    }
    vkd3d_shader_dump_messages(&raw mut dump_data, &raw mut message_context);
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_scan\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    return ret;
}
unsafe extern "C" fn vsir_program_disassemble(
    mut program: *mut vsir_program,
    mut reflection_data: *const vkd3d_shader_code,
    mut config_flags: uint64_t,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut info2: vkd3d_shader_compile_info = *compile_info;
    let mut vsir_compile_info: vsir_compile_info = vsir_compile_info {
        formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
        api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
        matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
        denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
        c2rust_padding: [0; 1],
    };
    let mut byte_code: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut program2: vsir_program = vsir_program {
        shader_version: vkd3d_shader_version {
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major: 0,
            minor: 0,
        },
        instructions: vkd3d_shader_instruction_array {
            elements: ::core::ptr::null_mut::<vkd3d_shader_instruction>(),
            capacity: 0,
            count: 0,
        },
        input_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        output_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        patch_constant_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        descriptors: vsir_descriptor_info {
            descriptors: ::core::ptr::null_mut::<vsir_descriptor>(),
            capacity: 0,
            count: 0,
        },
        tgsms: ::core::ptr::null_mut::<vsir_tgsm>(),
        tgsm_capacity: 0,
        tgsm_count: 0,
        parameter_count: 0,
        parameters: ::core::ptr::null::<vkd3d_shader_parameter1>(),
        free_parameters: false,
        input_control_point_count: 0,
        output_control_point_count: 0,
        thread_group_size: vsir_thread_group_size {
            x: 0,
            y: 0,
            z: 0,
        },
        block_count: 0,
        temp_count: 0,
        ssa_count: 0,
        global_flags: vsir_global_flags(0),
        use_vocp: false,
        has_point_size: false,
        has_point_coord: false,
        has_fog: false,
        diffuse_written_mask: 0,
        cf_type: vsir_control_flow_type::VSIR_CF_STRUCTURED,
        tess_domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
        tess_partitioning: vkd3d_shader_tessellator_partitioning(0),
        tess_output_primitive: vkd3d_shader_tessellator_output_primitive(0),
        input_primitive: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        output_topology: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        vertices_out_count: 0,
        normalisation_level: vsir_normalisation_level::VSIR_NORMALISED_SM1,
        normalisation_flags: vsir_normalisation_flags {
            has_descriptor_info: false,
            has_no_modifiers: false,
            normalised_clip_cull_arrays: false,
        },
        io_dcls: [0; 2],
        features: vsir_features { rovs: false },
        source_files: vkd3d_shader_source_list {
            sources: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            capacity: 0,
            count: 0,
        },
        block_names: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        block_name_count: 0,
        icbs: ::core::ptr::null_mut::<*mut vkd3d_shader_immediate_constant_buffer>(),
        icb_capacity: 0,
        icb_count: 0,
        src_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        dst_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        f16_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f32_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f64_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
    };
    let mut ret: ::core::ffi::c_int = 0;
    vsir_compile_info_init(&raw mut vsir_compile_info, compile_info);
    ret = vsir_program_scan(program, &raw mut info2, message_context, r#true != 0);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    if (*program).shader_version.major as ::core::ffi::c_int >= 6 as ::core::ffi::c_int
        || (*compile_info).source_type.0
            == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF.0
        || (*compile_info).source_type.0
            == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE.0
    {
        return d3d_asm_compile(
                program,
                &raw mut vsir_compile_info,
                out,
                vsir_asm_flags::VSIR_ASM_FLAG_NONE,
                message_context,
            )
            .0;
    }
    if (*program).shader_version.major as ::core::ffi::c_int >= 4 as ::core::ffi::c_int {
        info2.target_type = vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF;
        ret = tpf_compile(
            program,
            config_flags,
            &raw mut info2,
            reflection_data,
            &raw mut byte_code,
            message_context,
        );
        if ret < 0 as ::core::ffi::c_int {
            return ret;
        }
        info2.source_type = vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF;
        info2.target_type = vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM;
        info2.source = byte_code;
        ret = tpf_parse(
            &raw mut info2,
            config_flags,
            message_context,
            &raw mut program2,
        );
    } else {
        info2.target_type = vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE;
        ret = d3dbc_compile(
            program,
            config_flags,
            &raw mut info2,
            reflection_data,
            &raw mut byte_code,
            message_context,
        );
        if ret < 0 as ::core::ffi::c_int {
            return ret;
        }
        info2.source_type = vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE;
        info2.target_type = vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM;
        info2.source = byte_code;
        ret = d3dbc_parse(
            &raw mut info2,
            config_flags,
            message_context,
            &raw mut program2,
        );
    }
    if ret < 0 as ::core::ffi::c_int {
        vkd3d_shader_free_shader_code(&raw mut byte_code);
        return ret;
    }
    ret = d3d_asm_compile(
            &raw mut program2,
            &raw mut vsir_compile_info,
            out,
            vsir_asm_flags::VSIR_ASM_FLAG_NONE,
            message_context,
        )
        .0;
    vsir_program_cleanup(&raw mut program2);
    vkd3d_shader_free_shader_code(&raw mut byte_code);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vsir_program_compile(
    mut program: *mut vsir_program,
    mut reflection_data: *const vkd3d_shader_code,
    mut config_flags: uint64_t,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut combined_sampler_info: vkd3d_shader_scan_combined_resource_sampler_info = vkd3d_shader_scan_combined_resource_sampler_info {
        r#type: vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        combined_samplers: ::core::ptr::null_mut::<
            vkd3d_shader_combined_resource_sampler_info,
        >(),
        combined_sampler_count: 0,
    };
    let mut scan_info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        r#type: vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        target_type: vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE,
        options: ::core::ptr::null::<vkd3d_shader_compile_option>(),
        option_count: 0,
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    scan_info = *compile_info;
    match (*compile_info).target_type {
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE => {
            ret = vsir_program_scan(
                program,
                &raw mut scan_info,
                message_context,
                r#true != 0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
            ret = d3dbc_compile(
                program,
                config_flags,
                compile_info,
                reflection_data,
                out,
                message_context,
            );
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF => {
            ret = vsir_program_scan(
                program,
                &raw mut scan_info,
                message_context,
                r#true != 0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
            ret = tpf_compile(
                program,
                config_flags,
                compile_info,
                reflection_data,
                out,
                message_context,
            );
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_GLSL => {
            combined_sampler_info.r#type = vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_SCAN_COMBINED_RESOURCE_SAMPLER_INFO;
            combined_sampler_info.next = scan_info.next;
            scan_info.next = &raw mut combined_sampler_info
                as *const ::core::ffi::c_void;
            ret = vsir_program_scan(
                program,
                &raw mut scan_info,
                message_context,
                r#true != 0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
            ret = glsl_compile(
                program,
                config_flags,
                &raw mut combined_sampler_info,
                compile_info,
                out,
                message_context,
            );
            vkd3d_shader_free_scan_combined_resource_sampler_info(
                &raw mut combined_sampler_info,
            );
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY
        | vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_TEXT => {
            ret = vsir_program_scan(
                program,
                &raw mut scan_info,
                message_context,
                r#true != 0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
            ret = spirv_compile(
                program,
                config_flags,
                compile_info,
                out,
                message_context,
            );
        }
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_MSL => {
            ret = vsir_program_scan(
                program,
                &raw mut scan_info,
                message_context,
                r#true != 0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
            ret = msl_compile(program, config_flags, compile_info, out, message_context);
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_program_compile\0".as_ptr() as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/vkd3d_shader_main.c\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (1947 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    }
    return ret;
}
unsafe extern "C" fn fx_compile(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut dump_data: *const shader_dump_data,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut preprocessed_info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        r#type: vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        target_type: vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE,
        options: ::core::ptr::null::<vkd3d_shader_compile_option>(),
        option_count: 0,
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut preprocessed: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    ret = preproc_lexer_parse(compile_info, &raw mut preprocessed, message_context);
    if ret != 0 {
        return ret;
    }
    vkd3d_shader_dump_shader(
        dump_data,
        preprocessed.code,
        preprocessed.size,
        shader_dump_type::SHADER_DUMP_TYPE_PREPROC,
    );
    preprocessed_info = *compile_info;
    preprocessed_info.source = preprocessed;
    ret = hlsl_compile_effect(&raw mut preprocessed_info, message_context, out);
    vkd3d_shader_free_shader_code(&raw mut preprocessed);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_compile(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut message_context: vkd3d_shader_message_context = vkd3d_shader_message_context {
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        messages: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
    };
    let mut dump_data: shader_dump_data = shader_dump_data {
        checksum: [0; 16],
        path: ::core::ptr::null::<::core::ffi::c_char>(),
        profile: ::core::ptr::null::<::core::ffi::c_char>(),
        source_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
        target_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_compile\0".as_ptr() as *const ::core::ffi::c_char,
        b"compile_info %p, out %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (compile_info) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (out) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !messages.is_null() {
        *messages = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ret = vkd3d_shader_validate_compile_info(compile_info, r#true != 0);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    init_scan_signature_info(compile_info);
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        (*compile_info).log_level,
    );
    fill_shader_dump_data(compile_info, &raw mut dump_data);
    vkd3d_shader_dump_shader(
        &raw mut dump_data,
        (*compile_info).source.code,
        (*compile_info).source.size,
        shader_dump_type::SHADER_DUMP_TYPE_SOURCE,
    );
    if (*compile_info).source_type.0
        == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL.0
        && (*compile_info).target_type.0
            == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_FX.0
    {
        ret = fx_compile(
            compile_info,
            &raw mut dump_data,
            out,
            &raw mut message_context,
        );
    } else if (*compile_info).source_type.0
        == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_FX.0
    {
        ret = fx_parse(compile_info, out, &raw mut message_context);
    } else if (*compile_info).source_type.0
        == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_TX.0
    {
        ret = tx_parse(compile_info, out, &raw mut message_context);
    } else {
        let mut config_flags: uint64_t = vkd3d_shader_init_config_flags();
        let mut reflection_data: vkd3d_shader_code = vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        };
        let mut program: vsir_program = vsir_program {
            shader_version: vkd3d_shader_version {
                r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
                major: 0,
                minor: 0,
            },
            instructions: vkd3d_shader_instruction_array {
                elements: ::core::ptr::null_mut::<vkd3d_shader_instruction>(),
                capacity: 0,
                count: 0,
            },
            input_signature: vsir_signature {
                elements: ::core::ptr::null_mut::<vsir_signature_element>(),
                elements_capacity: 0,
                element_count: 0,
            },
            output_signature: vsir_signature {
                elements: ::core::ptr::null_mut::<vsir_signature_element>(),
                elements_capacity: 0,
                element_count: 0,
            },
            patch_constant_signature: vsir_signature {
                elements: ::core::ptr::null_mut::<vsir_signature_element>(),
                elements_capacity: 0,
                element_count: 0,
            },
            descriptors: vsir_descriptor_info {
                descriptors: ::core::ptr::null_mut::<vsir_descriptor>(),
                capacity: 0,
                count: 0,
            },
            tgsms: ::core::ptr::null_mut::<vsir_tgsm>(),
            tgsm_capacity: 0,
            tgsm_count: 0,
            parameter_count: 0,
            parameters: ::core::ptr::null::<vkd3d_shader_parameter1>(),
            free_parameters: false,
            input_control_point_count: 0,
            output_control_point_count: 0,
            thread_group_size: vsir_thread_group_size {
                x: 0,
                y: 0,
                z: 0,
            },
            block_count: 0,
            temp_count: 0,
            ssa_count: 0,
            global_flags: vsir_global_flags(0),
            use_vocp: false,
            has_point_size: false,
            has_point_coord: false,
            has_fog: false,
            diffuse_written_mask: 0,
            cf_type: vsir_control_flow_type::VSIR_CF_STRUCTURED,
            tess_domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
            tess_partitioning: vkd3d_shader_tessellator_partitioning(0),
            tess_output_primitive: vkd3d_shader_tessellator_output_primitive(0),
            input_primitive: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
            output_topology: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
            vertices_out_count: 0,
            normalisation_level: vsir_normalisation_level::VSIR_NORMALISED_SM1,
            normalisation_flags: vsir_normalisation_flags {
                has_descriptor_info: false,
                has_no_modifiers: false,
                normalised_clip_cull_arrays: false,
            },
            io_dcls: [0; 2],
            features: vsir_features { rovs: false },
            source_files: vkd3d_shader_source_list {
                sources: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
                capacity: 0,
                count: 0,
            },
            block_names: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            block_name_count: 0,
            icbs: ::core::ptr::null_mut::<*mut vkd3d_shader_immediate_constant_buffer>(),
            icb_capacity: 0,
            icb_count: 0,
            src_operands: vkd3d_shader_param_allocator {
                head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
                current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
                count: 0,
                stride: 0,
                index: 0,
            },
            dst_operands: vkd3d_shader_param_allocator {
                head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
                current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
                count: 0,
                stride: 0,
                index: 0,
            },
            f16_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            f32_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            f64_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        };
        ret = vsir_parse(
                compile_info,
                config_flags,
                &raw mut dump_data,
                &raw mut message_context,
                &raw mut program,
                &raw mut reflection_data,
            )
            .0;
        if ret == 0 {
            if (*compile_info).target_type.0
                == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM.0
            {
                ret = vsir_program_disassemble(
                    &raw mut program,
                    &raw mut reflection_data,
                    config_flags,
                    compile_info,
                    out,
                    &raw mut message_context,
                );
            } else {
                ret = vsir_program_compile(
                    &raw mut program,
                    &raw mut reflection_data,
                    config_flags,
                    compile_info,
                    out,
                    &raw mut message_context,
                );
            }
            vkd3d_shader_free_shader_code(&raw mut reflection_data);
            vsir_program_cleanup(&raw mut program);
        }
    }
    if ret >= 0 as ::core::ffi::c_int {
        vkd3d_shader_dump_shader(
            &raw mut dump_data,
            (*out).code,
            (*out).size,
            shader_dump_type::SHADER_DUMP_TYPE_TARGET,
        );
    }
    vkd3d_shader_dump_messages(&raw mut dump_data, &raw mut message_context);
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_compile\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_scan_combined_resource_sampler_info(
    mut info: *mut vkd3d_shader_scan_combined_resource_sampler_info,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_scan_combined_resource_sampler_info\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"info %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (info) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_free((*crate::required(info)).combined_samplers as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_scan_descriptor_info(
    mut scan_descriptor_info: *mut vkd3d_shader_scan_descriptor_info,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_scan_descriptor_info\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"scan_descriptor_info %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (scan_descriptor_info) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_free((*crate::required(scan_descriptor_info)).descriptors as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_scan_signature_info(
    mut info: *mut vkd3d_shader_scan_signature_info,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_scan_signature_info\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"info %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (info) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_shader_free_shader_signature(&raw mut (*crate::required(info)).input);
    vkd3d_shader_free_shader_signature(&raw mut (*crate::required(info)).output);
    vkd3d_shader_free_shader_signature(&raw mut (*crate::required(info)).patch_constant);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_shader_code(
    mut shader_code: *mut vkd3d_shader_code,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_shader_code\0".as_ptr() as *const ::core::ffi::c_char,
        b"shader_code %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (shader_code) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_free((*shader_code).code as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn vkd3d_shader_free_root_signature_v_1_0(
    mut root_signature: *mut vkd3d_shader_root_signature_desc,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*root_signature).parameter_count {
        let mut parameter: *const vkd3d_shader_root_parameter = (*root_signature)
            .parameters
            .offset(i as isize);
        if (*parameter).parameter_type.0
            == vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
                .0
        {
            vkd3d_free(
                (*parameter).u.descriptor_table.descriptor_ranges
                    as *mut ::core::ffi::c_void,
            );
        }
        i = i.wrapping_add(1);
    }
    vkd3d_free((*root_signature).parameters as *mut ::core::ffi::c_void);
    vkd3d_free((*root_signature).static_samplers as *mut ::core::ffi::c_void);
    memset(
        root_signature as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_root_signature_desc>(),
    );
}
unsafe extern "C" fn vkd3d_shader_free_root_signature_v_1_1(
    mut root_signature: *mut vkd3d_shader_root_signature_desc1,
) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*root_signature).parameter_count {
        let mut parameter: *const vkd3d_shader_root_parameter1 = (*root_signature)
            .parameters
            .offset(i as isize);
        if (*parameter).parameter_type.0
            == vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
                .0
        {
            vkd3d_free(
                (*parameter).u.descriptor_table.descriptor_ranges
                    as *mut ::core::ffi::c_void,
            );
        }
        i = i.wrapping_add(1);
    }
    vkd3d_free((*root_signature).parameters as *mut ::core::ffi::c_void);
    vkd3d_free((*root_signature).static_samplers as *mut ::core::ffi::c_void);
    memset(
        root_signature as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_root_signature_desc1>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_root_signature(
    mut desc: *mut vkd3d_shader_versioned_root_signature_desc,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"desc %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (desc) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        vkd3d_shader_free_root_signature_v_1_0(&raw mut (*desc).u.v_1_0);
    } else if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1.0
    {
        vkd3d_shader_free_root_signature_v_1_1(&raw mut (*desc).u.v_1_1);
    } else if (*desc).version.0 != 0 {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vkd3d_shader_free_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown version %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*desc).version.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*desc).version = vkd3d_shader_root_signature_version(
        0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vsir_signature_cleanup(mut signature: *mut vsir_signature) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        vsir_signature_element_cleanup((*signature).elements.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free((*signature).elements as *mut ::core::ffi::c_void);
    (*signature).elements = ::core::ptr::null_mut::<vsir_signature_element>();
    (*signature).elements_capacity = 0 as size_t;
    (*signature).element_count = 0 as ::core::ffi::c_uint;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_parse_input_signature(
    mut dxbc: *const vkd3d_shader_code,
    mut signature: *mut vkd3d_shader_signature,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut message_context: vkd3d_shader_message_context = vkd3d_shader_message_context {
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        messages: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
    };
    let mut shader_signature: vsir_signature = vsir_signature {
        elements: ::core::ptr::null_mut::<vsir_signature_element>(),
        elements_capacity: 0,
        element_count: 0,
    };
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_parse_input_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"dxbc {%p, %zu}, signature %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*dxbc).code) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*dxbc).size) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !messages.is_null() {
        *messages = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        vkd3d_shader_log_level::VKD3D_SHADER_LOG_INFO,
    );
    ret = shader_parse_input_signature(
        dxbc,
        &raw mut message_context,
        &raw mut shader_signature,
    );
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_parse_input_signature\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    if !vkd3d_shader_signature_from_vsir(signature, &raw mut shader_signature) {
        ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    vsir_signature_cleanup(&raw mut shader_signature);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_find_signature_element(
    mut signature: *const vkd3d_shader_signature,
    mut semantic_name: *const ::core::ffi::c_char,
    mut semantic_index: ::core::ffi::c_uint,
    mut stream_index: ::core::ffi::c_uint,
) -> *mut vkd3d_shader_signature_element {
    let mut e: *mut vkd3d_shader_signature_element = ::core::ptr::null_mut::<
        vkd3d_shader_signature_element,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_find_signature_element\0".as_ptr() as *const ::core::ffi::c_char,
        b"signature %p, semantic_name %s, semantic_index %u, stream_index %u.\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_a(semantic_name)) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (semantic_index) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (stream_index) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    e = (*signature).elements;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        if ascii_strcasecmp((*e.offset(i as isize)).semantic_name, semantic_name) == 0
            && (*e.offset(i as isize)).semantic_index == semantic_index
            && (*e.offset(i as isize)).stream_index == stream_index
        {
            return e.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<vkd3d_shader_signature_element>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_shader_signature(
    mut signature: *mut vkd3d_shader_signature,
) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_shader_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"signature %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (signature) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        vkd3d_free(
            (*(*signature).elements.offset(i as isize)).semantic_name
                as *mut ::core::ffi::c_void,
        );
        i = i.wrapping_add(1);
    }
    vkd3d_free((*signature).elements as *mut ::core::ffi::c_void);
    (*signature).elements = ::core::ptr::null_mut::<vkd3d_shader_signature_element>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_get_version(
    mut major: *mut ::core::ffi::c_uint,
    mut minor: *mut ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_get_version\0".as_ptr() as *const ::core::ffi::c_char,
        b"major %p, minor %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (major) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (minor) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !major.is_null() || !minor.is_null() {
        vkd3d_parse_version(PACKAGE_VERSION.as_ptr(), &raw mut x, &raw mut y);
        if !major.is_null() {
            *major = x as ::core::ffi::c_uint;
        }
        if !minor.is_null() {
            *minor = y as ::core::ffi::c_uint;
        }
    }
    return b"vkd3d-shader 2.1\0".as_ptr() as *const ::core::ffi::c_char;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_get_supported_source_types(
    mut count: *mut ::core::ffi::c_uint,
) -> *const vkd3d_shader_source_type {
    static mut types: [vkd3d_shader_source_type; 6] = [
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_DXIL,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_FX,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_TX,
    ];
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_get_supported_source_types\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"count %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (count) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    *count = ::core::mem::size_of::<[vkd3d_shader_source_type; 6]>()
        .wrapping_div(::core::mem::size_of::<vkd3d_shader_source_type>())
        as ::core::ffi::c_uint;
    return &raw const types as *const vkd3d_shader_source_type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_get_supported_target_types(
    mut source_type: vkd3d_shader_source_type,
    mut count: *mut ::core::ffi::c_uint,
) -> *const vkd3d_shader_target_type {
    static mut dxbc_tpf_types: [vkd3d_shader_target_type; 2] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
    ];
    static mut hlsl_types: [vkd3d_shader_target_type; 5] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_FX,
    ];
    static mut d3dbc_types: [vkd3d_shader_target_type; 2] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
    ];
    static mut dxbc_dxil_types: [vkd3d_shader_target_type; 2] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_SPIRV_BINARY,
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
    ];
    static mut fx_types: [vkd3d_shader_target_type; 1] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
    ];
    static mut tx_types: [vkd3d_shader_target_type; 1] = [
        vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM,
    ];
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_get_supported_target_types\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"source_type %#x, count %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (source_type.0) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (count) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    match source_type {
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 2]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const dxbc_tpf_types as *const vkd3d_shader_target_type;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_HLSL => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 5]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const hlsl_types as *const vkd3d_shader_target_type;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 2]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const d3dbc_types as *const vkd3d_shader_target_type;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_DXIL => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 2]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const dxbc_dxil_types as *const vkd3d_shader_target_type;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_FX => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 1]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const fx_types as *const vkd3d_shader_target_type;
        }
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_TX => {
            *count = ::core::mem::size_of::<[vkd3d_shader_target_type; 1]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_target_type>())
                as ::core::ffi::c_uint;
            return &raw const tx_types as *const vkd3d_shader_target_type;
        }
        _ => {
            *count = 0 as ::core::ffi::c_uint;
            return ::core::ptr::null::<vkd3d_shader_target_type>();
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_preprocess(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut message_context: vkd3d_shader_message_context = vkd3d_shader_message_context {
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        messages: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
    };
    let mut dump_data: shader_dump_data = shader_dump_data {
        checksum: [0; 16],
        path: ::core::ptr::null::<::core::ffi::c_char>(),
        profile: ::core::ptr::null::<::core::ffi::c_char>(),
        source_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
        target_suffix: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_preprocess\0".as_ptr() as *const ::core::ffi::c_char,
        b"compile_info %p, out %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (compile_info) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (out) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !messages.is_null() {
        *messages = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ret = vkd3d_shader_validate_compile_info(compile_info, r#false != 0);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        (*compile_info).log_level,
    );
    fill_shader_dump_data(compile_info, &raw mut dump_data);
    vkd3d_shader_dump_shader(
        &raw mut dump_data,
        (*compile_info).source.code,
        (*compile_info).source.size,
        shader_dump_type::SHADER_DUMP_TYPE_SOURCE,
    );
    ret = preproc_lexer_parse(compile_info, out, &raw mut message_context);
    if ret >= 0 as ::core::ffi::c_int {
        vkd3d_shader_dump_shader(
            &raw mut dump_data,
            (*out).code,
            (*out).size,
            shader_dump_type::SHADER_DUMP_TYPE_PREPROC,
        );
    }
    vkd3d_shader_dump_messages(&raw mut dump_data, &raw mut message_context);
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_preprocess\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_set_log_callback(mut callback: PFN_vkd3d_log) {
    vkd3d_dbg_set_log_callback(callback);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_build_varying_map(
    mut output_signature: *const vkd3d_shader_signature,
    mut input_signature: *const vkd3d_shader_signature,
    mut ret_count: *mut ::core::ffi::c_uint,
    mut varyings: *mut vkd3d_shader_varying_map,
) {
    let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_build_varying_map\0".as_ptr() as *const ::core::ffi::c_char,
        b"output_signature %p, input_signature %p, ret_count %p, varyings %p.\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (output_signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (input_signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (ret_count) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (varyings) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*input_signature).element_count {
        let mut input_element: *const vkd3d_shader_signature_element = ::core::ptr::null::<
            vkd3d_shader_signature_element,
        >();
        let mut output_element: *const vkd3d_shader_signature_element = ::core::ptr::null::<
            vkd3d_shader_signature_element,
        >();
        input_element = (*input_signature).elements.offset(i as isize);
        if (*input_element).sysval_semantic.0
            == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE.0
        {
            (*varyings.offset(count as isize)).input_register_index = (*input_element)
                .register_index;
            (*varyings.offset(count as isize)).input_mask = (*input_element).mask;
            output_element = vkd3d_shader_find_signature_element(
                output_signature,
                (*input_element).semantic_name,
                (*input_element).semantic_index,
                0 as ::core::ffi::c_uint,
            );
            if !output_element.is_null() {
                (*varyings.offset(count as isize)).output_signature_index = output_element
                    .offset_from((*output_signature).elements) as ::core::ffi::c_uint;
            } else {
                (*varyings.offset(count as isize)).output_signature_index = (*output_signature)
                    .element_count;
            }
            count = count.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    *ret_count = count;
}
