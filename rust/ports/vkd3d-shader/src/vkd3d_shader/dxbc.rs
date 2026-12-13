unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
    unsafe fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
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
    unsafe fn vkd3d_shader_free_root_signature(
        root_signature: *mut vkd3d_shader_versioned_root_signature_desc,
    );
    unsafe fn vsir_signature_cleanup(signature: *mut vsir_signature);
    unsafe fn bytecode_align(buffer: *mut vkd3d_bytecode_buffer) -> size_t;
    unsafe fn bytecode_put_bytes(
        buffer: *mut vkd3d_bytecode_buffer,
        bytes: *const ::core::ffi::c_void,
        size: size_t,
    ) -> size_t;
    unsafe fn set_u32(
        buffer: *mut vkd3d_bytecode_buffer,
        offset: size_t,
        value: uint32_t,
    );
    unsafe fn vkd3d_bytecode_buffer_cleanup(buffer: *mut vkd3d_bytecode_buffer);
    unsafe fn vkd3d_shader_code_from_bytecode_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_bytecode_buffer,
    );
    unsafe fn vkd3d_shader_message_context_cleanup(
        context: *mut vkd3d_shader_message_context,
    );
    unsafe fn vkd3d_shader_message_context_init(
        context: *mut vkd3d_shader_message_context,
        log_level: vkd3d_shader_log_level,
    );
    unsafe fn vkd3d_shader_message_context_trace_messages_(
        context: *const vkd3d_shader_message_context,
        function: *const ::core::ffi::c_char,
    );
    #[link_name = "c2rust_internal_varargs_vkd3d_shader_error_"]
    unsafe fn vkd3d_shader_error_(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_shader_string_from_message_context(
        out: *mut *mut ::core::ffi::c_char,
        context: *mut vkd3d_shader_message_context,
    );
    unsafe fn vkd3d_compute_md5(
        dxbc: *const ::core::ffi::c_void,
        size: size_t,
        checksum: *mut uint32_t,
        variant: vkd3d_md5_variant,
    );
}
pub type size_t = usize;
pub type uint8_t = u8;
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
pub struct vkd3d_shader_parse_dxbc_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_parse_dxbc_flags {
    pub const VKD3D_SHADER_PARSE_DXBC_IGNORE_CHECKSUM: Self = Self(1);
    pub const VKD3D_SHADER_PARSE_DXBC_FLAGS_FORCE_32BIT: Self = Self(2147483647);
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
pub struct vkd3d_shader_log_level(pub ::core::ffi::c_uint);
impl vkd3d_shader_log_level {
    pub const VKD3D_SHADER_LOG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_LOG_ERROR: Self = Self(1);
    pub const VKD3D_SHADER_LOG_WARNING: Self = Self(2);
    pub const VKD3D_SHADER_LOG_INFO: Self = Self(3);
    pub const VKD3D_SHADER_LOG_LEVEL_FORCE_32BIT: Self = Self(2147483647);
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
    pub u: C2Rust_Unnamed,
    pub shader_visibility: vkd3d_shader_visibility,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed {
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
    pub u: C2Rust_Unnamed_0,
    pub shader_visibility: vkd3d_shader_visibility,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_0 {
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
    pub u: C2Rust_Unnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_1 {
    pub v_1_0: vkd3d_shader_root_signature_desc,
    pub v_1_1: vkd3d_shader_root_signature_desc1,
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
pub struct vkd3d_shader_dxbc_section_desc {
    pub tag: uint32_t,
    pub data: vkd3d_shader_code,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_dxbc_desc {
    pub tag: uint32_t,
    pub checksum: [uint32_t; 4],
    pub version: ::core::ffi::c_uint,
    pub size: size_t,
    pub section_count: size_t,
    pub sections: *mut vkd3d_shader_dxbc_section_desc,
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
pub struct root_signature_parser_context {
    pub data: *const ::core::ffi::c_char,
    pub data_size: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_2 {
    pub i: uint32_t,
    pub f: ::core::ffi::c_float,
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
pub struct vkd3d_shader_location {
    pub source_name: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_uint,
    pub column: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_md5_variant(pub ::core::ffi::c_uint);
impl vkd3d_md5_variant {
    pub const VKD3D_MD5_STANDARD: Self = Self(0);
    pub const VKD3D_MD5_DXBC: Self = Self(1);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct root_signature_writer_context {
    pub message_context: vkd3d_shader_message_context,
    pub buffer: vkd3d_bytecode_buffer,
    pub total_size_position: size_t,
    pub chunk_position: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_bytecode_buffer {
    pub data: *mut uint8_t,
    pub size: size_t,
    pub capacity: size_t,
    pub status: ::core::ffi::c_int,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_signature {
    pub elements: *mut vsir_signature_element,
    pub elements_capacity: size_t,
    pub element_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_features {
    pub rovs: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dxbc_shader_desc {
    pub byte_code: *const uint32_t,
    pub byte_code_size: size_t,
    pub is_dxil: bool,
    pub input_signature: vsir_signature,
    pub output_signature: vsir_signature,
    pub patch_constant_signature: vsir_signature,
    pub features: vsir_features,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dxbc_writer {
    pub section_count: ::core::ffi::c_uint,
    pub sections: [vkd3d_shader_dxbc_section_desc; 7],
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const TAG_AON9: uint32_t = 963538753;
pub const TAG_DXBC: uint32_t = 'D' as ::core::ffi::c_int as uint32_t
    | ('X' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('B' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('C' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_DXIL: uint32_t = 'D' as ::core::ffi::c_int as uint32_t
    | ('X' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('I' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('L' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_ISG1: uint32_t = 'I' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('1' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_ISGN: uint32_t = 1313297225;
pub const TAG_OSG1: uint32_t = 826757967;
pub const TAG_OSG5: uint32_t = 893866831;
pub const TAG_OSGN: uint32_t = 1313297231;
pub const TAG_PCSG: uint32_t = 1196639056;
pub const TAG_PSG1: uint32_t = 'P' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('1' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_RTS0: uint32_t = 'R' as ::core::ffi::c_int as uint32_t
    | ('T' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('S' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('0' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_SFI0: uint32_t = 810108499;
pub const TAG_SHDR: uint32_t = 1380206675;
pub const TAG_SHEX: uint32_t = 1480935507;
#[inline]
unsafe extern "C" fn align(mut addr: uint64_t, mut alignment: size_t) -> uint64_t {
    return addr.wrapping_add((alignment as uint64_t).wrapping_sub(1 as uint64_t))
        & !(alignment as uint64_t).wrapping_sub(1 as uint64_t);
}
static mut vkd3d_debug_channel_default: *mut vkd3d_debug_channel = &raw const vkd3d_debug_channel__vkd3d
    as *mut vkd3d_debug_channel;
static mut vkd3d_debug_channel__vkd3d: vkd3d_debug_channel = unsafe {
    vkd3d_debug_channel {
        flags: 0xff as uint8_t,
        name: ::core::mem::transmute::<
            [u8; 15],
            [::core::ffi::c_char; 15],
        >(*b"vkd3d\0\0\0\0\0\0\0\0\0\0"),
    }
};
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
#[inline]
unsafe extern "C" fn put_u32(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut value: uint32_t,
) -> size_t {
    return bytecode_put_bytes(
        buffer,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>(),
    );
}
#[inline]
unsafe extern "C" fn put_f32(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut value: ::core::ffi::c_float,
) -> size_t {
    return bytecode_put_bytes(
        buffer,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>(),
    );
}
#[inline]
unsafe extern "C" fn bytecode_get_size(
    mut buffer: *mut vkd3d_bytecode_buffer,
) -> size_t {
    return (*buffer).size;
}
pub const VKD3D_DXBC_HEADER_SIZE: usize = 8usize
    .wrapping_mul(::core::mem::size_of::<uint32_t>());
pub const DXBC_SFI0_REQUIRES_ROVS: ::core::ffi::c_uint = 0x1000 as ::core::ffi::c_uint;
pub const DXBC_CHECKSUM_SKIP_BYTE_COUNT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
unsafe extern "C" fn compute_dxbc_checksum(
    mut dxbc: *const ::core::ffi::c_void,
    mut size: size_t,
    mut checksum: *mut uint32_t,
) {
    let mut ptr: *const uint8_t = dxbc as *const uint8_t;
    if !(size > 20 as size_t) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"compute_dxbc_checksum\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"size > DXBC_CHECKSUM_SKIP_BYTE_COUNT\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    ptr = ptr.offset(DXBC_CHECKSUM_SKIP_BYTE_COUNT as isize);
    size = size.wrapping_sub(DXBC_CHECKSUM_SKIP_BYTE_COUNT as size_t);
    vkd3d_compute_md5(
        ptr as *const ::core::ffi::c_void,
        size,
        checksum,
        vkd3d_md5_variant::VKD3D_MD5_DXBC,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dxbc_writer_init(mut dxbc: *mut dxbc_writer) {
    memset(
        dxbc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<dxbc_writer>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dxbc_writer_add_section(
    mut dxbc: *mut dxbc_writer,
    mut tag: uint32_t,
    mut data: *const ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut section: *mut vkd3d_shader_dxbc_section_desc = ::core::ptr::null_mut::<
        vkd3d_shader_dxbc_section_desc,
    >();
    if !(((*dxbc).section_count as usize)
        < ::core::mem::size_of::<[vkd3d_shader_dxbc_section_desc; 7]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_shader_dxbc_section_desc>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"dxbc_writer_add_section\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dxbc->section_count < ARRAY_SIZE(dxbc->sections)\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    let c2rust_fresh2 = (*dxbc).section_count;
    (*dxbc).section_count = (*dxbc).section_count.wrapping_add(1);
    section = (&raw mut (*dxbc).sections as *mut vkd3d_shader_dxbc_section_desc)
        .offset(c2rust_fresh2 as isize);
    (*section).tag = tag;
    (*section).data.code = data;
    (*section).data.size = size;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_serialize_dxbc(
    mut section_count: size_t,
    mut sections: *const vkd3d_shader_dxbc_section_desc,
    mut dxbc: *mut vkd3d_shader_code,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut size_position: size_t = 0;
    let mut offsets_position: size_t = 0;
    let mut checksum_position: size_t = 0;
    let mut i: size_t = 0;
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut checksum: [uint32_t; 4] = [0; 4];
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_serialize_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"section_count %zu, sections %p, dxbc %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (section_count) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sections) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (dxbc) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !messages.is_null() {
        *crate::required(messages) = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    put_u32(&raw mut buffer, TAG_DXBC);
    checksum_position = bytecode_get_size(&raw mut buffer);
    i = 0 as size_t;
    while i < 4 as size_t {
        put_u32(&raw mut buffer, 0 as uint32_t);
        i = i.wrapping_add(1);
    }
    put_u32(&raw mut buffer, 1 as uint32_t);
    size_position = put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, section_count as uint32_t);
    offsets_position = bytecode_get_size(&raw mut buffer);
    i = 0 as size_t;
    while i < section_count {
        put_u32(&raw mut buffer, 0 as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as size_t;
    while i < section_count {
        set_u32(
            &raw mut buffer,
            offsets_position
                .wrapping_add(i.wrapping_mul(::core::mem::size_of::<uint32_t>())),
            bytecode_align(&raw mut buffer) as uint32_t,
        );
        put_u32(&raw mut buffer, (*sections.offset(i as isize)).tag);
        put_u32(&raw mut buffer, (*sections.offset(i as isize)).data.size as uint32_t);
        bytecode_put_bytes(
            &raw mut buffer,
            (*sections.offset(i as isize)).data.code,
            (*sections.offset(i as isize)).data.size,
        );
        i = i.wrapping_add(1);
    }
    set_u32(
        &raw mut buffer,
        size_position,
        bytecode_get_size(&raw mut buffer) as uint32_t,
    );
    compute_dxbc_checksum(
        buffer.data as *const ::core::ffi::c_void,
        buffer.size,
        &raw mut checksum as *mut uint32_t,
    );
    i = 0 as size_t;
    while i < 4 as size_t {
        set_u32(
            &raw mut buffer,
            checksum_position
                .wrapping_add(i.wrapping_mul(::core::mem::size_of::<uint32_t>())),
            checksum[i],
        );
        i = i.wrapping_add(1);
    }
    if buffer.status == 0 {
        vkd3d_shader_code_from_bytecode_buffer(dxbc, &raw mut buffer);
    }
    vkd3d_bytecode_buffer_cleanup(&raw mut buffer);
    return buffer.status;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dxbc_writer_write(
    mut dxbc: *mut dxbc_writer,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    return vkd3d_shader_serialize_dxbc(
        (*dxbc).section_count as size_t,
        &raw mut (*dxbc).sections as *mut vkd3d_shader_dxbc_section_desc,
        out,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
}
unsafe extern "C" fn require_space(
    mut offset: size_t,
    mut count: size_t,
    mut size: size_t,
    mut data_size: size_t,
) -> bool {
    return count == 0 || data_size.wrapping_sub(offset).wrapping_div(count) >= size;
}
unsafe extern "C" fn read_u32(mut ptr: *mut *const ::core::ffi::c_char) -> uint32_t {
    let mut ret: ::core::ffi::c_uint = 0;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        *ptr as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_uint>(),
    );
    *ptr = (*ptr).offset(::core::mem::size_of::<::core::ffi::c_uint>() as isize);
    return ret as uint32_t;
}
unsafe extern "C" fn read_u64(mut ptr: *mut *const ::core::ffi::c_char) -> uint64_t {
    let mut ret: uint64_t = 0;
    memcpy(
        &raw mut ret as *mut ::core::ffi::c_void,
        *ptr as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>(),
    );
    *ptr = (*ptr).offset(::core::mem::size_of::<uint64_t>() as isize);
    return ret;
}
unsafe extern "C" fn read_float(
    mut ptr: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_float {
    let mut u: C2Rust_Unnamed_2 = C2Rust_Unnamed_2 { i: 0 };
    u.i = read_u32(ptr);
    return u.f;
}
unsafe extern "C" fn skip_dword_unknown(
    mut ptr: *mut *const ::core::ffi::c_char,
    mut count: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut d: uint32_t = 0;
    if count == 0 {
        return;
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"skip_dword_unknown\0".as_ptr() as *const ::core::ffi::c_char,
        b"Skipping %u unknown DWORDs:\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        d = read_u32(ptr);
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"skip_dword_unknown\0".as_ptr() as *const ::core::ffi::c_char,
            b"\t0x%08x\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (d) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_get_string(
    mut data: *const ::core::ffi::c_char,
    mut data_size: size_t,
    mut offset: size_t,
) -> *const ::core::ffi::c_char {
    let mut len: size_t = 0;
    let mut max_len: size_t = 0;
    if offset >= data_size {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_get_string\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid offset %#zx (data size %#zx).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (data_size) as u64,
                },
            ]
                .as_ptr(),
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    max_len = data_size.wrapping_sub(offset);
    len = strnlen(data.offset(offset as isize), max_len);
    if len == max_len {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return data.offset(offset as isize);
}
unsafe extern "C" fn parse_dxbc(
    mut dxbc: *const vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
    mut source_name: *const ::core::ffi::c_char,
    mut flags: uint32_t,
    mut desc: *mut vkd3d_shader_dxbc_desc,
) -> ::core::ffi::c_int {
    let location: vkd3d_shader_location = vkd3d_shader_location {
        source_name: source_name,
        line: 0,
        column: 0,
    };
    let mut sections: *mut vkd3d_shader_dxbc_section_desc = ::core::ptr::null_mut::<
        vkd3d_shader_dxbc_section_desc,
    >();
    let mut section: *mut vkd3d_shader_dxbc_section_desc = ::core::ptr::null_mut::<
        vkd3d_shader_dxbc_section_desc,
    >();
    let mut checksum: [uint32_t; 4] = [0; 4];
    let mut calculated_checksum: [uint32_t; 4] = [0; 4];
    let mut data: *const ::core::ffi::c_char = (*dxbc).code
        as *const ::core::ffi::c_char;
    let mut data_size: size_t = (*dxbc).size;
    let mut ptr: *const ::core::ffi::c_char = data;
    let mut chunk_count: uint32_t = 0;
    let mut total_size: uint32_t = 0;
    let mut version: uint32_t = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut tag: uint32_t = 0;
    if data_size < VKD3D_DXBC_HEADER_SIZE {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_SIZE,
            b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"DXBC size %zu is smaller than the DXBC header size.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (data_size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    tag = read_u32(&raw mut ptr);
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"tag: %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (tag) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if tag != TAG_DXBC {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_MAGIC,
            b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid DXBC magic.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    checksum[0usize] = read_u32(&raw mut ptr);
    checksum[1usize] = read_u32(&raw mut ptr);
    checksum[2usize] = read_u32(&raw mut ptr);
    checksum[3usize] = read_u32(&raw mut ptr);
    if flags
        & vkd3d_shader_parse_dxbc_flags::VKD3D_SHADER_PARSE_DXBC_IGNORE_CHECKSUM.0
            as ::core::ffi::c_int as uint32_t == 0
    {
        compute_dxbc_checksum(
            data as *const ::core::ffi::c_void,
            data_size,
            &raw mut calculated_checksum as *mut uint32_t,
        );
        if memcmp(
            &raw mut checksum as *mut uint32_t as *const ::core::ffi::c_void,
            &raw mut calculated_checksum as *mut uint32_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[uint32_t; 4]>(),
        ) != 0
        {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
                b"Checksum {0x%08x, 0x%08x, 0x%08x, 0x%08x} does not match calculated checksum {0x%08x, 0x%08x, 0x%08x, 0x%08x}.\n\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (checksum[0usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (checksum[1usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (checksum[2usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (checksum[3usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (calculated_checksum[0usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (calculated_checksum[1usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (calculated_checksum[2usize]) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (calculated_checksum[3usize]) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            vkd3d_shader_error_(
                message_context,
                &raw const location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_CHECKSUM,
                b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid DXBC checksum.\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
    }
    version = read_u32(&raw mut ptr);
    let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_1,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_1,
        b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"version: %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (version) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if version != 0x1 as uint32_t {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_VERSION,
            b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"DXBC version %#x is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (version) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    total_size = read_u32(&raw mut ptr);
    let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_2,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_2,
        b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"total size: %#x\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (total_size) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    chunk_count = read_u32(&raw mut ptr);
    let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_3,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_3,
        b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"chunk count: %#x\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (chunk_count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    sections = vkd3d_calloc(
        chunk_count as size_t,
        ::core::mem::size_of::<vkd3d_shader_dxbc_section_desc>(),
    ) as *mut vkd3d_shader_dxbc_section_desc;
    if sections.is_null() {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_OUT_OF_MEMORY,
            b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as uint32_t) < chunk_count {
        let mut chunk_tag: uint32_t = 0;
        let mut chunk_size: uint32_t = 0;
        let mut chunk_ptr: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut chunk_offset: uint32_t = 0;
        chunk_offset = read_u32(&raw mut ptr);
        let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_4,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_4,
            b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"chunk %u at offset %#x\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (chunk_offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        if chunk_offset as size_t >= data_size
            || !require_space(
                chunk_offset as size_t,
                2 as size_t,
                ::core::mem::size_of::<uint32_t>(),
                data_size,
            )
        {
            vkd3d_shader_error_(
                message_context,
                &raw const location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_OFFSET,
                b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
                b"DXBC chunk %u has invalid offset %#x (data size %#zx).\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (chunk_offset) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (data_size) as u64,
                    },
                ]
                    .as_ptr(),
            );
            vkd3d_free(sections as *mut ::core::ffi::c_void);
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
        chunk_ptr = data.offset(chunk_offset as isize);
        chunk_tag = read_u32(&raw mut chunk_ptr);
        chunk_size = read_u32(&raw mut chunk_ptr);
        if !require_space(
            chunk_ptr.offset_from(data) as size_t,
            1 as size_t,
            chunk_size as size_t,
            data_size,
        ) {
            vkd3d_shader_error_(
                message_context,
                &raw const location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_SIZE,
                b"parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
                b"DXBC chunk %u has invalid size %#x (data size %#zx, chunk offset %#x).\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (chunk_offset) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (data_size) as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (chunk_offset) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            vkd3d_free(sections as *mut ::core::ffi::c_void);
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
        section = sections.offset(i as isize);
        (*section).tag = chunk_tag;
        (*section).data.code = chunk_ptr as *const ::core::ffi::c_void;
        (*section).data.size = chunk_size as size_t;
        i = i.wrapping_add(1);
    }
    (*desc).tag = tag;
    memcpy(
        &raw mut (*desc).checksum as *mut uint32_t as *mut ::core::ffi::c_void,
        &raw mut checksum as *mut uint32_t as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[uint32_t; 4]>(),
    );
    (*desc).version = version as ::core::ffi::c_uint;
    (*desc).size = total_size as size_t;
    (*desc).section_count = chunk_count as size_t;
    (*desc).sections = sections;
    return vkd3d_result::VKD3D_OK.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_free_dxbc(mut dxbc: *mut vkd3d_shader_dxbc_desc) {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_free_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"dxbc %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (dxbc) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_free((*dxbc).sections as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn for_each_dxbc_section(
    mut dxbc: *const vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
    mut source_name: *const ::core::ffi::c_char,
    mut section_handler: Option<
        unsafe extern "C" fn(
            *const vkd3d_shader_dxbc_section_desc,
            *mut vkd3d_shader_message_context,
            *mut ::core::ffi::c_void,
        ) -> ::core::ffi::c_int,
    >,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut desc: vkd3d_shader_dxbc_desc = vkd3d_shader_dxbc_desc {
        tag: 0,
        checksum: [0; 4],
        version: 0,
        size: 0,
        section_count: 0,
        sections: ::core::ptr::null_mut::<vkd3d_shader_dxbc_section_desc>(),
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    ret = parse_dxbc(dxbc, message_context, source_name, 0 as uint32_t, &raw mut desc);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < desc.section_count {
        ret = section_handler
            .expect(
                "non-null function pointer",
            )(desc.sections.offset(i as isize), message_context, ctx);
        if ret < 0 as ::core::ffi::c_int {
            break;
        }
        i = i.wrapping_add(1);
    }
    vkd3d_shader_free_dxbc(&raw mut desc);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_parse_dxbc(
    mut dxbc: *const vkd3d_shader_code,
    mut flags: uint32_t,
    mut desc: *mut vkd3d_shader_dxbc_desc,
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
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
        b"dxbc {%p, %zu}, flags %#x, desc %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*dxbc).code) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*dxbc).size) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (flags) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (desc) as *const ::core::ffi::c_void,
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
    ret = parse_dxbc(
        dxbc,
        &raw mut message_context,
        ::core::ptr::null::<::core::ffi::c_char>(),
        flags,
        desc,
    );
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_parse_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    if ret < 0 as ::core::ffi::c_int {
        memset(
            desc as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<vkd3d_shader_dxbc_desc>(),
        );
    }
    return ret;
}
unsafe extern "C" fn map_fragment_output_sysval(
    mut name: *const ::core::ffi::c_char,
) -> vkd3d_shader_sysval_semantic {
    if ascii_strcasecmp(name, b"sv_target\0".as_ptr() as *const ::core::ffi::c_char) == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET;
    }
    if ascii_strcasecmp(name, b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char) == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH;
    }
    if ascii_strcasecmp(name, b"sv_coverage\0".as_ptr() as *const ::core::ffi::c_char)
        == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_COVERAGE;
    }
    if ascii_strcasecmp(
        name,
        b"sv_depthgreaterequal\0".as_ptr() as *const ::core::ffi::c_char,
    ) == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_GREATER_EQUAL;
    }
    if ascii_strcasecmp(
        name,
        b"sv_depthlessequal\0".as_ptr() as *const ::core::ffi::c_char,
    ) == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_LESS_EQUAL;
    }
    if ascii_strcasecmp(name, b"sv_stencilref\0".as_ptr() as *const ::core::ffi::c_char)
        == 0
    {
        return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_STENCIL_REF;
    }
    return vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
}
unsafe extern "C" fn vsir_signature_parse(
    mut s: *mut vsir_signature,
    mut section: *const vkd3d_shader_dxbc_section_desc,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut has_stream_index: bool = false;
    let mut has_min_precision: bool = false;
    let mut data: *const ::core::ffi::c_char = (*section).data.code
        as *const ::core::ffi::c_char;
    let mut e: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    let mut count: uint32_t = 0;
    let mut header_size: uint32_t = 0;
    let mut ptr: *const ::core::ffi::c_char = data;
    let mut fail: bool = r#false != 0;
    let mut i: ::core::ffi::c_uint = 0;
    if !require_space(
        0 as size_t,
        2 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*section).data.size,
    ) {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_SIGNATURE,
            b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Section size %zu is smaller than the minimum signature header size.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*section).data.size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    count = read_u32(&raw mut ptr);
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
        b"%u elements.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    header_size = read_u32(&raw mut ptr);
    i = (header_size as usize).wrapping_div(::core::mem::size_of::<uint32_t>())
        as ::core::ffi::c_uint;
    if align(header_size as uint64_t, ::core::mem::size_of::<uint32_t>())
        != header_size as uint64_t || i < 2 as ::core::ffi::c_uint
        || !require_space(
            2 as size_t,
            i.wrapping_sub(2 as ::core::ffi::c_uint) as size_t,
            ::core::mem::size_of::<uint32_t>(),
            (*section).data.size,
        )
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_SIGNATURE,
            b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Signature header size %#x is invalid.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (header_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    skip_dword_unknown(&raw mut ptr, i.wrapping_sub(2 as ::core::ffi::c_uint));
    if !require_space(
        ptr.offset_from(data) as size_t,
        count as size_t,
        (6 as size_t).wrapping_mul(::core::mem::size_of::<uint32_t>()),
        (*section).data.size,
    ) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid count %#x (data size %#zx).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*section).data.size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    e = vkd3d_calloc(count as size_t, ::core::mem::size_of::<vsir_signature_element>())
        as *mut vsir_signature_element;
    if e.is_null() {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to allocate input signature memory.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    has_min_precision = (*section).tag == TAG_OSG1 || (*section).tag == TAG_PSG1
        || (*section).tag == TAG_ISG1;
    has_stream_index = (*section).tag == TAG_OSG5
        || has_min_precision as ::core::ffi::c_int != 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as uint32_t) < count {
        let mut name_offset: size_t = 0;
        let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut mask: uint32_t = 0;
        if has_stream_index {
            (*e.offset(i as isize)).stream_index = read_u32(&raw mut ptr)
                as ::core::ffi::c_uint;
        } else {
            (*e.offset(i as isize)).stream_index = 0 as ::core::ffi::c_uint;
        }
        name_offset = read_u32(&raw mut ptr) as size_t;
        name = shader_get_string(data, (*section).data.size, name_offset);
        if name.is_null()
            || {
                (*e.offset(i as isize)).semantic_name = vkd3d_strdup(name);
                (*e.offset(i as isize)).semantic_name.is_null()
            }
        {
            vkd3d_shader_error_(
                message_context,
                ::core::ptr::null::<vkd3d_shader_location>(),
                vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_STRING_REFERENCE,
                b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Element %u has invalid semantic name reference %#zx (data size %#zx).\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (name_offset) as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*section).data.size) as u64,
                    },
                ]
                    .as_ptr(),
            );
            fail = r#true != 0;
        }
        (*e.offset(i as isize)).semantic_index = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*e.offset(i as isize)).sysval_semantic = vkd3d_shader_sysval_semantic(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*e.offset(i as isize)).component_type = vkd3d_shader_component_type(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        if (*e.offset(i as isize)).component_type.0
            > vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT.0
        {
            vkd3d_shader_error_(
                message_context,
                ::core::ptr::null::<vkd3d_shader_location>(),
                vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_COMPONENT_TYPE,
                b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Element %u has invalid component type %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*e.offset(i as isize)).component_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            fail = r#true != 0;
        }
        (*e.offset(i as isize)).register_index = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*e.offset(i as isize)).target_location = (*e.offset(i as isize)).register_index;
        (*e.offset(i as isize)).register_count = 1 as ::core::ffi::c_uint;
        mask = read_u32(&raw mut ptr);
        (*e.offset(i as isize)).mask = (mask & 0xff as uint32_t) as ::core::ffi::c_uint;
        (*e.offset(i as isize)).used_mask = (mask >> 8 as ::core::ffi::c_int
            & 0xff as uint32_t) as ::core::ffi::c_uint;
        match (*section).tag {
            TAG_OSGN | TAG_OSG1 | TAG_OSG5 => {
                if (*e.offset(i as isize)).sysval_semantic.0
                    == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE.0
                {
                    (*e.offset(i as isize)).sysval_semantic = map_fragment_output_sysval(
                        (*e.offset(i as isize)).semantic_name,
                    );
                }
            }
            _ => {}
        }
        if has_min_precision {
            (*e.offset(i as isize)).min_precision = vkd3d_shader_minimum_precision(
                read_u32(&raw mut ptr) as ::core::ffi::c_uint,
            );
        } else {
            (*e.offset(i as isize)).min_precision = vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_NONE;
        }
        (*e.offset(i as isize)).interpolation_mode = vkd3d_shader_interpolation_mode::VKD3DSIM_NONE;
        let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_2,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_2,
            b"vsir_signature_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Stream: %u, semantic: %s, semantic idx: %u, sysval_semantic %#x, type %u, register idx: %u, use_mask %#x, input_mask %#x, precision %u.\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).stream_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debugstr_a((*e.offset(i as isize)).semantic_name))
                        as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).semantic_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).sysval_semantic.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).component_type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).register_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).used_mask) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).mask) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*e.offset(i as isize)).min_precision.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    (*s).elements = e;
    (*s).elements_capacity = count as size_t;
    (*s).element_count = count as ::core::ffi::c_uint;
    if fail {
        vsir_signature_cleanup(s);
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn isgn_handler(
    mut section: *const vkd3d_shader_dxbc_section_desc,
    mut message_context: *mut vkd3d_shader_message_context,
    mut ctx: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut is: *mut vsir_signature = ctx as *mut vsir_signature;
    if (*section).tag != TAG_ISGN && (*section).tag != TAG_ISG1 {
        return vkd3d_result::VKD3D_OK.0;
    }
    if !(*is).elements.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"isgn_handler\0".as_ptr() as *const ::core::ffi::c_char,
            b"Multiple input signatures.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        vsir_signature_cleanup(is);
    }
    return vsir_signature_parse(is, section, message_context);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shader_parse_input_signature(
    mut dxbc: *const vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
    mut signature: *mut vsir_signature,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    memset(
        signature as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vsir_signature>(),
    );
    ret = for_each_dxbc_section(
        dxbc,
        message_context,
        ::core::ptr::null::<::core::ffi::c_char>(),
        Some(
            isgn_handler
                as unsafe extern "C" fn(
                    *const vkd3d_shader_dxbc_section_desc,
                    *mut vkd3d_shader_message_context,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        signature as *mut ::core::ffi::c_void,
    );
    if ret < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_input_signature\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to parse input signature.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    return ret;
}
unsafe extern "C" fn shdr_parse_features(
    mut section: *const vkd3d_shader_dxbc_section_desc,
    mut message_context: *mut vkd3d_shader_message_context,
    mut f: *mut vsir_features,
) -> ::core::ffi::c_int {
    let mut data: *const ::core::ffi::c_char = (*section).data.code
        as *const ::core::ffi::c_char;
    let mut ptr: *const ::core::ffi::c_char = data;
    let mut flags: uint64_t = 0;
    if !require_space(
        0 as size_t,
        1 as size_t,
        ::core::mem::size_of::<uint64_t>(),
        (*section).data.size,
    ) {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_SIZE,
            b"shdr_parse_features\0".as_ptr() as *const ::core::ffi::c_char,
            b"SFI0 section size %zu is too small to contain flags.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*section).data.size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    flags = read_u64(&raw mut ptr);
    if flags & DXBC_SFI0_REQUIRES_ROVS as uint64_t != 0 {
        (*f).rovs = r#true != 0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shdr_handler(
    mut section: *const vkd3d_shader_dxbc_section_desc,
    mut message_context: *mut vkd3d_shader_message_context,
    mut context: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut desc: *mut dxbc_shader_desc = context as *mut dxbc_shader_desc;
    let mut ret: ::core::ffi::c_int = 0;
    match (*section).tag {
        TAG_ISGN | TAG_ISG1 => {
            if !(*desc).is_dxil {
                if !(*desc).input_signature.elements.is_null() {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Multiple input signatures.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else {
                    ret = vsir_signature_parse(
                        &raw mut (*desc).input_signature,
                        section,
                        message_context,
                    );
                    if ret < 0 as ::core::ffi::c_int {
                        return ret;
                    }
                }
            }
        }
        TAG_OSGN | TAG_OSG5 | TAG_OSG1 => {
            if !(*desc).is_dxil {
                if !(*desc).output_signature.elements.is_null() {
                    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_0,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_0,
                        b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Multiple output signatures.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else {
                    ret = vsir_signature_parse(
                        &raw mut (*desc).output_signature,
                        section,
                        message_context,
                    );
                    if ret < 0 as ::core::ffi::c_int {
                        return ret;
                    }
                }
            }
        }
        TAG_PCSG | TAG_PSG1 => {
            if !(*desc).is_dxil {
                if !(*desc).patch_constant_signature.elements.is_null() {
                    let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_1,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_1,
                        b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Multiple patch constant signatures.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else {
                    ret = vsir_signature_parse(
                        &raw mut (*desc).patch_constant_signature,
                        section,
                        message_context,
                    );
                    if ret < 0 as ::core::ffi::c_int {
                        return ret;
                    }
                }
            }
        }
        TAG_DXIL | TAG_SHDR | TAG_SHEX => {
            if ((*section).tag == TAG_DXIL) as ::core::ffi::c_int
                != (*desc).is_dxil as ::core::ffi::c_int
            {
                let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
                let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_2,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_2,
                    b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Skipping chunk %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*section).tag) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                if !(*desc).byte_code.is_null() {
                    let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_3,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_3,
                        b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Multiple shader code chunks.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*desc).byte_code = (*section).data.code as *const uint32_t;
                (*desc).byte_code_size = (*section).data.size;
            }
        }
        TAG_SFI0 => {
            ret = shdr_parse_features(
                section,
                message_context,
                &raw mut (*desc).features,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
        }
        TAG_AON9 => {
            let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
            let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_4,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_4,
                b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                b"Skipping AON9 shader code chunk.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {
            let vkd3d_dbg_class_5: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
            let mut vkd3d_dbg_channel_5: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_5,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_5,
                b"shdr_handler\0".as_ptr() as *const ::core::ffi::c_char,
                b"Skipping chunk %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*section).tag) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    return vkd3d_result::VKD3D_OK.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_dxbc_shader_desc(mut desc: *mut dxbc_shader_desc) {
    vsir_signature_cleanup(&raw mut (*desc).input_signature);
    vsir_signature_cleanup(&raw mut (*desc).output_signature);
    vsir_signature_cleanup(&raw mut (*desc).patch_constant_signature);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shader_extract_from_dxbc(
    mut dxbc: *const vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
    mut source_name: *const ::core::ffi::c_char,
    mut desc: *mut dxbc_shader_desc,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    ret = for_each_dxbc_section(
        dxbc,
        message_context,
        source_name,
        Some(
            shdr_handler
                as unsafe extern "C" fn(
                    *const vkd3d_shader_dxbc_section_desc,
                    *mut vkd3d_shader_message_context,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        desc as *mut ::core::ffi::c_void,
    );
    if (*desc).byte_code.is_null() {
        ret = vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    if ret < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_extract_from_dxbc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to parse shader, vkd3d result %d.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (ret) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        free_dxbc_shader_desc(desc);
    }
    return ret;
}
unsafe extern "C" fn shader_parse_descriptor_ranges(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
    mut ranges: *mut vkd3d_shader_descriptor_range,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    if !require_space(
        offset as size_t,
        (5 as ::core::ffi::c_uint).wrapping_mul(count) as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_descriptor_ranges\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u, count %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        (*ranges.offset(i as isize)).range_type = vkd3d_shader_descriptor_type(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*ranges.offset(i as isize)).descriptor_count = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).base_shader_register = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).register_space = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).descriptor_table_offset = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_parse_descriptor_ranges\0".as_ptr() as *const ::core::ffi::c_char,
            b"Type %#x, descriptor count %u, base shader register %u, register space %u, offset %u.\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).range_type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).descriptor_count) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).base_shader_register) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).register_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).descriptor_table_offset)
                        as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_validate_descriptor_range1(
    mut range: *const vkd3d_shader_descriptor_range1,
) {
    let mut unknown_flags: ::core::ffi::c_uint = (*range).flags.0
        & !(vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_NONE
            .0 as ::core::ffi::c_int
            | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE
                .0 as ::core::ffi::c_int
            | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE
                .0 as ::core::ffi::c_int
            | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE
                .0 as ::core::ffi::c_int
            | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_STATIC
                .0 as ::core::ffi::c_int
            | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_STATIC_KEEPING_BUFFER_BOUNDS_CHECKS
                .0 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    if unknown_flags != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_validate_descriptor_range1\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unknown descriptor range flags %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (unknown_flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_parse_descriptor_ranges1(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
    mut ranges: *mut vkd3d_shader_descriptor_range1,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    if !require_space(
        offset as size_t,
        (6 as ::core::ffi::c_uint).wrapping_mul(count) as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_descriptor_ranges1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u, count %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        (*ranges.offset(i as isize)).range_type = vkd3d_shader_descriptor_type(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*ranges.offset(i as isize)).descriptor_count = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).base_shader_register = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).register_space = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*ranges.offset(i as isize)).flags = vkd3d_shader_descriptor_range_flags(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*ranges.offset(i as isize)).descriptor_table_offset = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_parse_descriptor_ranges1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Type %#x, descriptor count %u, base shader register %u, register space %u, flags %#x, offset %u.\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).range_type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).descriptor_count) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).base_shader_register) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).register_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).flags.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ranges.offset(i as isize)).descriptor_table_offset)
                        as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        shader_validate_descriptor_range1(ranges.offset(i as isize));
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_descriptor_table(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut table: *mut vkd3d_shader_root_descriptor_table,
) -> ::core::ffi::c_int {
    let mut ranges: *mut vkd3d_shader_descriptor_range = ::core::ptr::null_mut::<
        vkd3d_shader_descriptor_range,
    >();
    let mut count: ::core::ffi::c_uint = 0;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !require_space(
        offset as size_t,
        2 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_descriptor_table\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    count = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    offset = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_descriptor_table\0".as_ptr() as *const ::core::ffi::c_char,
        b"Descriptor range count %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    (*table).descriptor_range_count = count;
    ranges = vkd3d_calloc(
        count as size_t,
        ::core::mem::size_of::<vkd3d_shader_descriptor_range>(),
    ) as *mut vkd3d_shader_descriptor_range;
    if ranges.is_null() {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    (*table).descriptor_ranges = ranges;
    return shader_parse_descriptor_ranges(context, offset, count, ranges);
}
unsafe extern "C" fn shader_parse_descriptor_table1(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut table: *mut vkd3d_shader_root_descriptor_table1,
) -> ::core::ffi::c_int {
    let mut ranges: *mut vkd3d_shader_descriptor_range1 = ::core::ptr::null_mut::<
        vkd3d_shader_descriptor_range1,
    >();
    let mut count: ::core::ffi::c_uint = 0;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !require_space(
        offset as size_t,
        2 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_descriptor_table1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    count = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    offset = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_descriptor_table1\0".as_ptr() as *const ::core::ffi::c_char,
        b"Descriptor range count %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    (*table).descriptor_range_count = count;
    ranges = vkd3d_calloc(
        count as size_t,
        ::core::mem::size_of::<vkd3d_shader_descriptor_range1>(),
    ) as *mut vkd3d_shader_descriptor_range1;
    if ranges.is_null() {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    (*table).descriptor_ranges = ranges;
    return shader_parse_descriptor_ranges1(context, offset, count, ranges);
}
unsafe extern "C" fn shader_parse_root_constants(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut constants: *mut vkd3d_shader_root_constants,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !require_space(
        offset as size_t,
        3 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_constants\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    (*constants).shader_register = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    (*constants).register_space = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    (*constants).value_count = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_root_constants\0".as_ptr() as *const ::core::ffi::c_char,
        b"Shader register %u, register space %u, 32-bit value count %u.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*constants).shader_register) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*constants).register_space) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*constants).value_count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_root_descriptor(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut descriptor: *mut vkd3d_shader_root_descriptor,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !require_space(
        offset as size_t,
        2 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_descriptor\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    (*descriptor).shader_register = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    (*descriptor).register_space = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_root_descriptor\0".as_ptr() as *const ::core::ffi::c_char,
        b"Shader register %u, register space %u.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*descriptor).shader_register) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*descriptor).register_space) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_validate_root_descriptor1(
    mut descriptor: *const vkd3d_shader_root_descriptor1,
) {
    let mut unknown_flags: ::core::ffi::c_uint = (*descriptor).flags.0
        & !(vkd3d_shader_root_descriptor_flags::VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_NONE.0
            as ::core::ffi::c_int
            | vkd3d_shader_root_descriptor_flags::VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE
                .0 as ::core::ffi::c_int
            | vkd3d_shader_root_descriptor_flags::VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_STATIC_WHILE_SET_AT_EXECUTE
                .0 as ::core::ffi::c_int
            | vkd3d_shader_root_descriptor_flags::VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_STATIC
                .0 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    if unknown_flags != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_validate_root_descriptor1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown root descriptor flags %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (unknown_flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_parse_root_descriptor1(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut descriptor: *mut vkd3d_shader_root_descriptor1,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !require_space(
        offset as size_t,
        3 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_descriptor1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    (*descriptor).shader_register = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    (*descriptor).register_space = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    (*descriptor).flags = vkd3d_shader_root_descriptor_flags(
        read_u32(&raw mut ptr) as ::core::ffi::c_uint,
    );
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_root_descriptor1\0".as_ptr() as *const ::core::ffi::c_char,
        b"Shader register %u, register space %u, flags %#x.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*descriptor).shader_register) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*descriptor).register_space) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*descriptor).flags.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    shader_validate_root_descriptor1(descriptor);
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_root_parameters(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
    mut parameters: *mut vkd3d_shader_root_parameter,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    if !require_space(
        offset as size_t,
        (3 as ::core::ffi::c_uint).wrapping_mul(count) as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_parameters\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u, count %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        (*parameters.offset(i as isize)).parameter_type = vkd3d_shader_root_parameter_type(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*parameters.offset(i as isize)).shader_visibility = vkd3d_shader_visibility(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        offset = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_parse_root_parameters\0".as_ptr() as *const ::core::ffi::c_char,
            b"Type %#x, shader visibility %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*parameters.offset(i as isize)).parameter_type.0) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*parameters.offset(i as isize)).shader_visibility.0)
                        as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        match (*parameters.offset(i as isize)).parameter_type {
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE => {
                ret = shader_parse_descriptor_table(
                    context,
                    offset,
                    &raw mut (*parameters.offset(i as isize)).u.descriptor_table,
                );
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS => {
                ret = shader_parse_root_constants(
                    context,
                    offset,
                    &raw mut (*parameters.offset(i as isize)).u.constants,
                );
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV => {
                ret = shader_parse_root_descriptor(
                    context,
                    offset,
                    &raw mut (*parameters.offset(i as isize)).u.descriptor,
                );
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"shader_parse_root_parameters\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unrecognized type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*parameters.offset(i as isize)).parameter_type.0)
                                as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
            }
        }
        if ret < 0 as ::core::ffi::c_int {
            return ret;
        }
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_root_parameters1(
    mut context: *mut root_signature_parser_context,
    mut offset: uint32_t,
    mut count: ::core::ffi::c_uint,
    mut parameters: *mut vkd3d_shader_root_parameter1,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    if !require_space(
        offset as size_t,
        (3 as ::core::ffi::c_uint).wrapping_mul(count) as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_parameters1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u, count %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        (*parameters.offset(i as isize)).parameter_type = vkd3d_shader_root_parameter_type(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*parameters.offset(i as isize)).shader_visibility = vkd3d_shader_visibility(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        offset = read_u32(&raw mut ptr);
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_parse_root_parameters1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Type %#x, shader visibility %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*parameters.offset(i as isize)).parameter_type.0) as u32
                        as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*parameters.offset(i as isize)).shader_visibility.0)
                        as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        match (*parameters.offset(i as isize)).parameter_type {
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE => {
                ret = shader_parse_descriptor_table1(
                    context,
                    offset as ::core::ffi::c_uint,
                    &raw mut (*parameters.offset(i as isize)).u.descriptor_table,
                );
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS => {
                ret = shader_parse_root_constants(
                    context,
                    offset as ::core::ffi::c_uint,
                    &raw mut (*parameters.offset(i as isize)).u.constants,
                );
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV => {
                ret = shader_parse_root_descriptor1(
                    context,
                    offset as ::core::ffi::c_uint,
                    &raw mut (*parameters.offset(i as isize)).u.descriptor,
                );
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"shader_parse_root_parameters1\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unrecognized type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*parameters.offset(i as isize)).parameter_type.0)
                                as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
            }
        }
        if ret < 0 as ::core::ffi::c_int {
            return ret;
        }
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_static_samplers(
    mut context: *mut root_signature_parser_context,
    mut offset: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
    mut sampler_descs: *mut vkd3d_shader_static_sampler_desc,
) -> ::core::ffi::c_int {
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_uint = 0;
    if !require_space(
        offset as size_t,
        (13 as ::core::ffi::c_uint).wrapping_mul(count) as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*context).data_size as size_t,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_static_samplers\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#x (offset %u, count %u).\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*context).data_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    ptr = (*context).data.offset(offset as isize);
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        (*sampler_descs.offset(i as isize)).filter = vkd3d_shader_filter(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).address_u = vkd3d_shader_texture_address_mode(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).address_v = vkd3d_shader_texture_address_mode(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).address_w = vkd3d_shader_texture_address_mode(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).mip_lod_bias = read_float(&raw mut ptr);
        (*sampler_descs.offset(i as isize)).max_anisotropy = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*sampler_descs.offset(i as isize)).comparison_func = vkd3d_shader_comparison_func(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).border_colour = vkd3d_shader_static_border_colour(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        (*sampler_descs.offset(i as isize)).min_lod = read_float(&raw mut ptr);
        (*sampler_descs.offset(i as isize)).max_lod = read_float(&raw mut ptr);
        (*sampler_descs.offset(i as isize)).shader_register = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*sampler_descs.offset(i as isize)).register_space = read_u32(&raw mut ptr)
            as ::core::ffi::c_uint;
        (*sampler_descs.offset(i as isize)).shader_visibility = vkd3d_shader_visibility(
            read_u32(&raw mut ptr) as ::core::ffi::c_uint,
        );
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_parse_root_signature(
    mut data: *const vkd3d_shader_code,
    mut desc: *mut vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut v_1_0: *mut vkd3d_shader_root_signature_desc = &raw mut (*desc).u.v_1_0;
    let mut context: root_signature_parser_context = root_signature_parser_context {
        data: ::core::ptr::null::<::core::ffi::c_char>(),
        data_size: 0,
    };
    let mut count: ::core::ffi::c_uint = 0;
    let mut offset: ::core::ffi::c_uint = 0;
    let mut version: ::core::ffi::c_uint = 0;
    let mut ptr: *const ::core::ffi::c_char = (*data).code as *const ::core::ffi::c_char;
    let mut ret: ::core::ffi::c_int = 0;
    context.data = (*data).code as *const ::core::ffi::c_char;
    context.data_size = (*data).size as ::core::ffi::c_uint;
    if !require_space(
        0 as size_t,
        6 as size_t,
        ::core::mem::size_of::<uint32_t>(),
        (*data).size,
    ) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid data size %#zx.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*data).size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    version = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"Version %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (version) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if version
        != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
        && version
            != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0
    {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown version %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (version) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    (*desc).version = vkd3d_shader_root_signature_version(version);
    count = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    offset = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_2,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_2,
        b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"Parameter count %u, offset %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (offset) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        (*v_1_0).parameter_count = count;
        if (*v_1_0).parameter_count != 0 {
            let mut parameters: *mut vkd3d_shader_root_parameter = ::core::ptr::null_mut::<
                vkd3d_shader_root_parameter,
            >();
            parameters = vkd3d_calloc(
                (*v_1_0).parameter_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_root_parameter>(),
            ) as *mut vkd3d_shader_root_parameter;
            if parameters.is_null() {
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
            }
            (*v_1_0).parameters = parameters;
            ret = shader_parse_root_parameters(
                &raw mut context,
                offset,
                count,
                parameters,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
        }
    } else {
        let mut v_1_1: *mut vkd3d_shader_root_signature_desc1 = &raw mut (*desc).u.v_1_1;
        if !(version
            == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0)
        {
            let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_3,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_3,
                b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"version == VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        (*v_1_1).parameter_count = count;
        if (*v_1_1).parameter_count != 0 {
            let mut parameters_0: *mut vkd3d_shader_root_parameter1 = ::core::ptr::null_mut::<
                vkd3d_shader_root_parameter1,
            >();
            parameters_0 = vkd3d_calloc(
                (*v_1_1).parameter_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_root_parameter1>(),
            ) as *mut vkd3d_shader_root_parameter1;
            if parameters_0.is_null() {
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
            }
            (*v_1_1).parameters = parameters_0;
            ret = shader_parse_root_parameters1(
                &raw mut context,
                offset as uint32_t,
                count,
                parameters_0,
            );
            if ret < 0 as ::core::ffi::c_int {
                return ret;
            }
        }
    }
    count = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    offset = read_u32(&raw mut ptr) as ::core::ffi::c_uint;
    let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_4,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_4,
        b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"Static sampler count %u, offset %u.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (count) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (offset) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    (*v_1_0).static_sampler_count = count;
    if (*v_1_0).static_sampler_count != 0 {
        let mut samplers: *mut vkd3d_shader_static_sampler_desc = ::core::ptr::null_mut::<
            vkd3d_shader_static_sampler_desc,
        >();
        samplers = vkd3d_calloc(
            (*v_1_0).static_sampler_count as size_t,
            ::core::mem::size_of::<vkd3d_shader_static_sampler_desc>(),
        ) as *mut vkd3d_shader_static_sampler_desc;
        if samplers.is_null() {
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        }
        (*v_1_0).static_samplers = samplers;
        ret = shader_parse_static_samplers(&raw mut context, offset, count, samplers);
        if ret < 0 as ::core::ffi::c_int {
            return ret;
        }
    }
    (*v_1_0).flags = vkd3d_shader_root_signature_flags(
        read_u32(&raw mut ptr) as ::core::ffi::c_uint,
    );
    let vkd3d_dbg_class_5: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_5: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_5,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_5,
        b"shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"Flags %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*v_1_0).flags.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn rts0_handler(
    mut section: *const vkd3d_shader_dxbc_section_desc,
    mut message_context: *mut vkd3d_shader_message_context,
    mut context: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut desc: *mut vkd3d_shader_versioned_root_signature_desc = context
        as *mut vkd3d_shader_versioned_root_signature_desc;
    if (*section).tag != TAG_RTS0 {
        return vkd3d_result::VKD3D_OK.0;
    }
    return shader_parse_root_signature(&raw const (*section).data, desc);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_parse_root_signature(
    mut dxbc: *const vkd3d_shader_code,
    mut root_signature: *mut vkd3d_shader_versioned_root_signature_desc,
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
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"dxbc {%p, %zu}, root_signature %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*dxbc).code) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*dxbc).size) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (root_signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (messages) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    memset(
        root_signature as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_versioned_root_signature_desc>(),
    );
    if !messages.is_null() {
        *messages = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        vkd3d_shader_log_level::VKD3D_SHADER_LOG_INFO,
    );
    ret = for_each_dxbc_section(
        dxbc,
        &raw mut message_context,
        ::core::ptr::null::<::core::ffi::c_char>(),
        Some(
            rts0_handler
                as unsafe extern "C" fn(
                    *const vkd3d_shader_dxbc_section_desc,
                    *mut vkd3d_shader_message_context,
                    *mut ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        root_signature as *mut ::core::ffi::c_void,
    );
    vkd3d_shader_message_context_trace_messages_(
        &raw mut message_context,
        b"vkd3d_shader_parse_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut message_context);
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    if ret < 0 as ::core::ffi::c_int {
        vkd3d_shader_free_root_signature(root_signature);
    }
    return ret;
}
unsafe extern "C" fn versioned_root_signature_get_parameter_count(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_uint {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*desc).u.v_1_0.parameter_count
    } else {
        return (*desc).u.v_1_1.parameter_count
    };
}
unsafe extern "C" fn versioned_root_signature_get_parameter_type(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
    mut i: ::core::ffi::c_uint,
) -> vkd3d_shader_root_parameter_type {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*(*desc).u.v_1_0.parameters.offset(i as isize)).parameter_type
    } else {
        return (*(*desc).u.v_1_1.parameters.offset(i as isize)).parameter_type
    };
}
unsafe extern "C" fn versioned_root_signature_get_parameter_shader_visibility(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
    mut i: ::core::ffi::c_uint,
) -> vkd3d_shader_visibility {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*(*desc).u.v_1_0.parameters.offset(i as isize)).shader_visibility
    } else {
        return (*(*desc).u.v_1_1.parameters.offset(i as isize)).shader_visibility
    };
}
unsafe extern "C" fn versioned_root_signature_get_root_constants(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
    mut i: ::core::ffi::c_uint,
) -> *const vkd3d_shader_root_constants {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return &raw const (*(*desc).u.v_1_0.parameters.offset(i as isize)).u.constants
    } else {
        return &raw const (*(*desc).u.v_1_1.parameters.offset(i as isize)).u.constants
    };
}
unsafe extern "C" fn versioned_root_signature_get_static_sampler_count(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_uint {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*desc).u.v_1_0.static_sampler_count
    } else {
        return (*desc).u.v_1_1.static_sampler_count
    };
}
unsafe extern "C" fn versioned_root_signature_get_static_samplers(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> *const vkd3d_shader_static_sampler_desc {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*desc).u.v_1_0.static_samplers
    } else {
        return (*desc).u.v_1_1.static_samplers
    };
}
unsafe extern "C" fn versioned_root_signature_get_flags(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_uint {
    if (*desc).version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        return (*desc).u.v_1_0.flags.0
    } else {
        return (*desc).u.v_1_1.flags.0
    };
}
unsafe extern "C" fn get_chunk_offset(
    mut context: *mut root_signature_writer_context,
) -> size_t {
    return bytecode_get_size(&raw mut (*context).buffer)
        .wrapping_sub((*context).chunk_position);
}
unsafe extern "C" fn shader_write_root_signature_header(
    mut context: *mut root_signature_writer_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*context).buffer;
    let mut i: ::core::ffi::c_uint = 0;
    put_u32(buffer, TAG_DXBC);
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        put_u32(buffer, 0 as uint32_t);
        i = i.wrapping_add(1);
    }
    put_u32(buffer, 1 as uint32_t);
    (*context).total_size_position = put_u32(buffer, 0xffffffff as uint32_t);
    put_u32(buffer, 1 as uint32_t);
    put_u32(
        buffer,
        bytecode_get_size(buffer).wrapping_add(::core::mem::size_of::<uint32_t>())
            as uint32_t,
    );
    put_u32(buffer, TAG_RTS0);
    put_u32(buffer, 0xffffffff as uint32_t);
    (*context).chunk_position = bytecode_get_size(buffer);
}
unsafe extern "C" fn shader_write_descriptor_ranges(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut table: *const vkd3d_shader_root_descriptor_table,
) {
    let mut ranges: *const vkd3d_shader_descriptor_range = (*table).descriptor_ranges;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*table).descriptor_range_count {
        put_u32(buffer, (*ranges.offset(i as isize)).range_type.0 as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).descriptor_count as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).base_shader_register as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).register_space as uint32_t);
        put_u32(
            buffer,
            (*ranges.offset(i as isize)).descriptor_table_offset as uint32_t,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_write_descriptor_ranges1(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut table: *const vkd3d_shader_root_descriptor_table1,
) {
    let mut ranges: *const vkd3d_shader_descriptor_range1 = (*table).descriptor_ranges;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*table).descriptor_range_count {
        put_u32(buffer, (*ranges.offset(i as isize)).range_type.0 as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).descriptor_count as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).base_shader_register as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).register_space as uint32_t);
        put_u32(buffer, (*ranges.offset(i as isize)).flags.0 as uint32_t);
        put_u32(
            buffer,
            (*ranges.offset(i as isize)).descriptor_table_offset as uint32_t,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_write_descriptor_table(
    mut context: *mut root_signature_writer_context,
    mut table: *const vkd3d_shader_root_descriptor_table,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*context).buffer;
    put_u32(buffer, (*table).descriptor_range_count as uint32_t);
    put_u32(
        buffer,
        get_chunk_offset(context).wrapping_add(::core::mem::size_of::<uint32_t>())
            as uint32_t,
    );
    shader_write_descriptor_ranges(buffer, table);
}
unsafe extern "C" fn shader_write_descriptor_table1(
    mut context: *mut root_signature_writer_context,
    mut table: *const vkd3d_shader_root_descriptor_table1,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*context).buffer;
    put_u32(buffer, (*table).descriptor_range_count as uint32_t);
    put_u32(
        buffer,
        get_chunk_offset(context).wrapping_add(::core::mem::size_of::<uint32_t>())
            as uint32_t,
    );
    shader_write_descriptor_ranges1(buffer, table);
}
unsafe extern "C" fn shader_write_root_constants(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut constants: *const vkd3d_shader_root_constants,
) {
    put_u32(buffer, (*constants).shader_register as uint32_t);
    put_u32(buffer, (*constants).register_space as uint32_t);
    put_u32(buffer, (*constants).value_count as uint32_t);
}
unsafe extern "C" fn shader_write_root_descriptor(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut descriptor: *const vkd3d_shader_root_descriptor,
) {
    put_u32(buffer, (*descriptor).shader_register as uint32_t);
    put_u32(buffer, (*descriptor).register_space as uint32_t);
}
unsafe extern "C" fn shader_write_root_descriptor1(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut descriptor: *const vkd3d_shader_root_descriptor1,
) {
    put_u32(buffer, (*descriptor).shader_register as uint32_t);
    put_u32(buffer, (*descriptor).register_space as uint32_t);
    put_u32(buffer, (*descriptor).flags.0 as uint32_t);
}
unsafe extern "C" fn shader_write_root_parameters(
    mut context: *mut root_signature_writer_context,
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut parameter_count: ::core::ffi::c_uint = versioned_root_signature_get_parameter_count(
        desc,
    );
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*context).buffer;
    let mut parameters_position: size_t = 0;
    let mut i: ::core::ffi::c_uint = 0;
    parameters_position = bytecode_align(buffer);
    i = 0 as ::core::ffi::c_uint;
    while i < parameter_count {
        put_u32(
            buffer,
            versioned_root_signature_get_parameter_type(desc, i).0 as uint32_t,
        );
        put_u32(
            buffer,
            versioned_root_signature_get_parameter_shader_visibility(desc, i).0
                as uint32_t,
        );
        put_u32(buffer, 0xffffffff as uint32_t);
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < parameter_count {
        set_u32(
            buffer,
            parameters_position
                .wrapping_add(
                    ((3 as ::core::ffi::c_uint)
                        .wrapping_mul(i)
                        .wrapping_add(2 as ::core::ffi::c_uint) as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                ),
            get_chunk_offset(context) as uint32_t,
        );
        match versioned_root_signature_get_parameter_type(desc, i) {
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE => {
                if (*desc).version.0
                    == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0
                        .0
                {
                    shader_write_descriptor_table(
                        context,
                        &raw const (*(*desc).u.v_1_0.parameters.offset(i as isize))
                            .u
                            .descriptor_table,
                    );
                } else {
                    shader_write_descriptor_table1(
                        context,
                        &raw const (*(*desc).u.v_1_1.parameters.offset(i as isize))
                            .u
                            .descriptor_table,
                    );
                }
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS => {
                shader_write_root_constants(
                    buffer,
                    versioned_root_signature_get_root_constants(desc, i),
                );
            }
            vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV
            | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV => {
                if (*desc).version.0
                    == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0
                        .0
                {
                    shader_write_root_descriptor(
                        buffer,
                        &raw const (*(*desc).u.v_1_0.parameters.offset(i as isize))
                            .u
                            .descriptor,
                    );
                } else {
                    shader_write_root_descriptor1(
                        buffer,
                        &raw const (*(*desc).u.v_1_1.parameters.offset(i as isize))
                            .u
                            .descriptor,
                    );
                }
            }
            _ => {
                vkd3d_shader_error_(
                    &raw mut (*context).message_context,
                    ::core::ptr::null::<vkd3d_shader_location>(),
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_INVALID_ROOT_PARAMETER_TYPE,
                    b"shader_write_root_parameters\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Invalid/unrecognised root signature root parameter type %#x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (versioned_root_signature_get_parameter_type(
                                    desc,
                                    i,
                                )
                                .0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
            }
        }
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn shader_write_static_samplers(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) {
    let mut samplers: *const vkd3d_shader_static_sampler_desc = versioned_root_signature_get_static_samplers(
        desc,
    );
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < versioned_root_signature_get_static_sampler_count(desc) {
        put_u32(buffer, (*samplers.offset(i as isize)).filter.0 as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).address_u.0 as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).address_v.0 as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).address_w.0 as uint32_t);
        put_f32(buffer, (*samplers.offset(i as isize)).mip_lod_bias);
        put_u32(buffer, (*samplers.offset(i as isize)).max_anisotropy as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).comparison_func.0 as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).border_colour.0 as uint32_t);
        put_f32(buffer, (*samplers.offset(i as isize)).min_lod);
        put_f32(buffer, (*samplers.offset(i as isize)).max_lod);
        put_u32(buffer, (*samplers.offset(i as isize)).shader_register as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).register_space as uint32_t);
        put_u32(buffer, (*samplers.offset(i as isize)).shader_visibility.0 as uint32_t);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_write_root_signature(
    mut context: *mut root_signature_writer_context,
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*context).buffer;
    let mut samplers_offset_position: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    put_u32(buffer, (*desc).version.0 as uint32_t);
    put_u32(buffer, versioned_root_signature_get_parameter_count(desc) as uint32_t);
    put_u32(
        buffer,
        get_chunk_offset(context)
            .wrapping_add((4 as size_t).wrapping_mul(::core::mem::size_of::<uint32_t>()))
            as uint32_t,
    );
    put_u32(buffer, versioned_root_signature_get_static_sampler_count(desc) as uint32_t);
    samplers_offset_position = put_u32(buffer, 0xffffffff as uint32_t);
    put_u32(buffer, versioned_root_signature_get_flags(desc) as uint32_t);
    ret = shader_write_root_parameters(context, desc);
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    set_u32(buffer, samplers_offset_position, get_chunk_offset(context) as uint32_t);
    shader_write_static_samplers(buffer, desc);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn validate_descriptor_table_v_1_0(
    mut descriptor_table: *const vkd3d_shader_root_descriptor_table,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut have_srv_uav_cbv: bool = r#false != 0;
    let mut have_sampler: bool = r#false != 0;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*descriptor_table).descriptor_range_count {
        let mut r: *const vkd3d_shader_descriptor_range = (*descriptor_table)
            .descriptor_ranges
            .offset(i as isize);
        if (*r).range_type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV.0
            || (*r).range_type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0
            || (*r).range_type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV.0
        {
            have_srv_uav_cbv = r#true != 0;
        } else if (*r).range_type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER.0
        {
            have_sampler = r#true != 0;
        } else {
            vkd3d_shader_error_(
                message_context,
                ::core::ptr::null::<vkd3d_shader_location>(),
                vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_INVALID_DESCRIPTOR_RANGE_TYPE,
                b"validate_descriptor_table_v_1_0\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid root signature descriptor range type %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r).range_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
        i = i.wrapping_add(1);
    }
    if have_srv_uav_cbv as ::core::ffi::c_int != 0
        && have_sampler as ::core::ffi::c_int != 0
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_MIXED_DESCRIPTOR_RANGE_TYPES,
            b"validate_descriptor_table_v_1_0\0".as_ptr() as *const ::core::ffi::c_char,
            b"Encountered both CBV/SRV/UAV and sampler descriptor ranges in the same root descriptor table.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn validate_descriptor_table_v_1_1(
    mut descriptor_table: *const vkd3d_shader_root_descriptor_table1,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut have_srv_uav_cbv: bool = r#false != 0;
    let mut have_sampler: bool = r#false != 0;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*descriptor_table).descriptor_range_count {
        let mut r: *const vkd3d_shader_descriptor_range1 = (*descriptor_table)
            .descriptor_ranges
            .offset(i as isize);
        if (*r).range_type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV.0
            || (*r).range_type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0
            || (*r).range_type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV.0
        {
            have_srv_uav_cbv = r#true != 0;
        } else if (*r).range_type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER.0
        {
            have_sampler = r#true != 0;
        } else {
            vkd3d_shader_error_(
                message_context,
                ::core::ptr::null::<vkd3d_shader_location>(),
                vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_INVALID_DESCRIPTOR_RANGE_TYPE,
                b"validate_descriptor_table_v_1_1\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid root signature descriptor range type %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r).range_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        }
        i = i.wrapping_add(1);
    }
    if have_srv_uav_cbv as ::core::ffi::c_int != 0
        && have_sampler as ::core::ffi::c_int != 0
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_MIXED_DESCRIPTOR_RANGE_TYPES,
            b"validate_descriptor_table_v_1_1\0".as_ptr() as *const ::core::ffi::c_char,
            b"Encountered both CBV/SRV/UAV and sampler descriptor ranges in the same root descriptor table.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn validate_root_signature_desc(
    mut desc: *const vkd3d_shader_versioned_root_signature_desc,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = vkd3d_result::VKD3D_OK.0;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < versioned_root_signature_get_parameter_count(desc) {
        let mut r#type: vkd3d_shader_root_parameter_type = vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
        r#type = versioned_root_signature_get_parameter_type(desc, i);
        if r#type.0
            == vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
                .0
        {
            if (*desc).version.0
                == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0
                    .0
            {
                ret = validate_descriptor_table_v_1_0(
                    &raw const (*(*desc).u.v_1_0.parameters.offset(i as isize))
                        .u
                        .descriptor_table,
                    message_context,
                );
            } else {
                ret = validate_descriptor_table_v_1_1(
                    &raw const (*(*desc).u.v_1_1.parameters.offset(i as isize))
                        .u
                        .descriptor_table,
                    message_context,
                );
            }
        }
        if ret < 0 as ::core::ffi::c_int {
            break;
        }
        i = i.wrapping_add(1);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_serialize_root_signature(
    mut root_signature: *const vkd3d_shader_versioned_root_signature_desc,
    mut dxbc: *mut vkd3d_shader_code,
    mut messages: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut context: root_signature_writer_context = root_signature_writer_context {
        message_context: vkd3d_shader_message_context {
            log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
            messages: vkd3d_string_buffer {
                buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                buffer_size: 0,
                content_size: 0,
            },
        },
        buffer: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        total_size_position: 0,
        chunk_position: 0,
    };
    let mut total_size: size_t = 0;
    let mut chunk_size: size_t = 0;
    let mut checksum: [uint32_t; 4] = [0; 4];
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_serialize_root_signature\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"root_signature %p, dxbc %p, messages %p.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (root_signature) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (dxbc) as *const ::core::ffi::c_void,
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
    memset(
        &raw mut context as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<root_signature_writer_context>(),
    );
    vkd3d_shader_message_context_init(
        &raw mut context.message_context,
        vkd3d_shader_log_level::VKD3D_SHADER_LOG_INFO,
    );
    if (*root_signature).version.0
        != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
        && (*root_signature).version.0
            != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0
    {
        ret = vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
        vkd3d_shader_error_(
            &raw mut context.message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_INVALID_VERSION,
            b"vkd3d_shader_serialize_root_signature\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Root signature version %#x is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*root_signature).version.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        ret = validate_root_signature_desc(
            root_signature,
            &raw mut context.message_context,
        );
        if ret >= 0 as ::core::ffi::c_int {
            memset(
                dxbc as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<vkd3d_shader_code>(),
            );
            shader_write_root_signature_header(&raw mut context);
            ret = shader_write_root_signature(&raw mut context, root_signature);
            if ret < 0 as ::core::ffi::c_int {
                vkd3d_free(context.buffer.data as *mut ::core::ffi::c_void);
            } else if context.buffer.status != 0 {
                vkd3d_shader_error_(
                    &raw mut context.message_context,
                    ::core::ptr::null::<vkd3d_shader_location>(),
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_RS_OUT_OF_MEMORY,
                    b"vkd3d_shader_serialize_root_signature\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Out of memory while writing root signature.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                vkd3d_free(context.buffer.data as *mut ::core::ffi::c_void);
            } else {
                total_size = bytecode_get_size(&raw mut context.buffer);
                chunk_size = get_chunk_offset(&raw mut context);
                set_u32(
                    &raw mut context.buffer,
                    context.total_size_position,
                    total_size as uint32_t,
                );
                set_u32(
                    &raw mut context.buffer,
                    context
                        .chunk_position
                        .wrapping_sub(::core::mem::size_of::<uint32_t>()),
                    chunk_size as uint32_t,
                );
                (*dxbc).code = context.buffer.data as *const ::core::ffi::c_void;
                (*dxbc).size = total_size;
                compute_dxbc_checksum(
                    (*dxbc).code,
                    (*dxbc).size,
                    &raw mut checksum as *mut uint32_t,
                );
                i = 0 as ::core::ffi::c_uint;
                while i < 4 as ::core::ffi::c_uint {
                    set_u32(
                        &raw mut context.buffer,
                        (i.wrapping_add(1 as ::core::ffi::c_uint) as size_t)
                            .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                        checksum[i as usize],
                    );
                    i = i.wrapping_add(1);
                }
                ret = vkd3d_result::VKD3D_OK.0;
            }
        }
    }
    vkd3d_shader_message_context_trace_messages_(
        &raw mut context.message_context,
        b"vkd3d_shader_serialize_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_shader_string_from_message_context(messages, &raw mut context.message_context);
    vkd3d_shader_message_context_cleanup(&raw mut context.message_context);
    return ret;
}
unsafe extern "C" fn free_descriptor_ranges(
    mut parameters: *const vkd3d_shader_root_parameter,
    mut count: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    if parameters.is_null() {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        let mut p: *const vkd3d_shader_root_parameter = parameters.offset(i as isize);
        if (*p).parameter_type.0
            == vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
                .0
        {
            vkd3d_free(
                (*p).u.descriptor_table.descriptor_ranges as *mut ::core::ffi::c_void,
            );
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn convert_root_parameters_to_v_1_0(
    mut dst: *mut vkd3d_shader_root_parameter,
    mut src: *const vkd3d_shader_root_parameter1,
    mut count: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut ranges1: *const vkd3d_shader_descriptor_range1 = ::core::ptr::null::<
        vkd3d_shader_descriptor_range1,
    >();
    let mut ranges: *mut vkd3d_shader_descriptor_range = ::core::ptr::null_mut::<
        vkd3d_shader_descriptor_range,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_uint;
    '_fail: {
        while i < count {
            let mut p1: *const vkd3d_shader_root_parameter1 = src.offset(i as isize);
            let mut p: *mut vkd3d_shader_root_parameter = dst.offset(i as isize);
            (*p).parameter_type = (*p1).parameter_type;
            match (*p).parameter_type {
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE => {
                    ranges = ::core::ptr::null_mut::<vkd3d_shader_descriptor_range>();
                    (*p).u.descriptor_table.descriptor_range_count = (*p1)
                        .u
                        .descriptor_table
                        .descriptor_range_count;
                    if (*p).u.descriptor_table.descriptor_range_count != 0 {
                        ranges = vkd3d_calloc(
                            (*p).u.descriptor_table.descriptor_range_count as size_t,
                            ::core::mem::size_of::<vkd3d_shader_descriptor_range>(),
                        ) as *mut vkd3d_shader_descriptor_range;
                        if ranges.is_null() {
                            ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                            break '_fail;
                        }
                    }
                    (*p).u.descriptor_table.descriptor_ranges = ranges;
                    ranges1 = (*p1).u.descriptor_table.descriptor_ranges;
                    j = 0 as ::core::ffi::c_uint;
                    while j < (*p).u.descriptor_table.descriptor_range_count {
                        (*ranges.offset(j as isize)).range_type = (*ranges1
                            .offset(j as isize))
                            .range_type;
                        (*ranges.offset(j as isize)).descriptor_count = (*ranges1
                            .offset(j as isize))
                            .descriptor_count;
                        (*ranges.offset(j as isize)).base_shader_register = (*ranges1
                            .offset(j as isize))
                            .base_shader_register;
                        (*ranges.offset(j as isize)).register_space = (*ranges1
                            .offset(j as isize))
                            .register_space;
                        (*ranges.offset(j as isize)).descriptor_table_offset = (*ranges1
                            .offset(j as isize))
                            .descriptor_table_offset;
                        j = j.wrapping_add(1);
                    }
                }
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS => {
                    (*p).u.constants = (*p1).u.constants;
                }
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV
                | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV
                | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV => {
                    (*p).u.descriptor.shader_register = (*p1)
                        .u
                        .descriptor
                        .shader_register;
                    (*p).u.descriptor.register_space = (*p1).u.descriptor.register_space;
                }
                _ => {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"convert_root_parameters_to_v_1_0\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid root parameter type %#x.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*p).parameter_type.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    ret = vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
                    break '_fail;
                }
            }
            (*p).shader_visibility = (*p1).shader_visibility;
            i = i.wrapping_add(1);
        }
        return vkd3d_result::VKD3D_OK.0;
    }
    free_descriptor_ranges(dst, i);
    return ret;
}
unsafe extern "C" fn convert_root_signature_to_v1_0(
    mut dst: *mut vkd3d_shader_versioned_root_signature_desc,
    mut src: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut src_desc: *const vkd3d_shader_root_signature_desc1 = &raw const (*src)
        .u
        .v_1_1;
    let mut dst_desc: *mut vkd3d_shader_root_signature_desc = &raw mut (*dst).u.v_1_0;
    let mut samplers: *mut vkd3d_shader_static_sampler_desc = ::core::ptr::null_mut::<
        vkd3d_shader_static_sampler_desc,
    >();
    let mut parameters: *mut vkd3d_shader_root_parameter = ::core::ptr::null_mut::<
        vkd3d_shader_root_parameter,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    '_fail: {
        (*dst_desc).parameter_count = (*src_desc).parameter_count;
        if (*dst_desc).parameter_count != 0 {
            parameters = vkd3d_calloc(
                (*dst_desc).parameter_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_root_parameter>(),
            ) as *mut vkd3d_shader_root_parameter;
            if parameters.is_null() {
                ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                break '_fail;
            } else {
                ret = convert_root_parameters_to_v_1_0(
                    parameters,
                    (*src_desc).parameters,
                    (*src_desc).parameter_count,
                );
                if ret < 0 as ::core::ffi::c_int {
                    break '_fail;
                }
            }
        }
        (*dst_desc).parameters = parameters;
        (*dst_desc).static_sampler_count = (*src_desc).static_sampler_count;
        if (*dst_desc).static_sampler_count != 0 {
            samplers = vkd3d_calloc(
                (*dst_desc).static_sampler_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_static_sampler_desc>(),
            ) as *mut vkd3d_shader_static_sampler_desc;
            if samplers.is_null() {
                ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                break '_fail;
            } else {
                memcpy(
                    samplers as *mut ::core::ffi::c_void,
                    (*src_desc).static_samplers as *const ::core::ffi::c_void,
                    ((*src_desc).static_sampler_count as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<vkd3d_shader_static_sampler_desc>(),
                        ),
                );
            }
        }
        (*dst_desc).static_samplers = samplers;
        (*dst_desc).flags = (*src_desc).flags;
        return vkd3d_result::VKD3D_OK.0;
    }
    free_descriptor_ranges(parameters, (*dst_desc).parameter_count);
    vkd3d_free(parameters as *mut ::core::ffi::c_void);
    vkd3d_free(samplers as *mut ::core::ffi::c_void);
    return ret;
}
unsafe extern "C" fn free_descriptor_ranges1(
    mut parameters: *const vkd3d_shader_root_parameter1,
    mut count: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    if parameters.is_null() {
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        let mut p: *const vkd3d_shader_root_parameter1 = parameters.offset(i as isize);
        if (*p).parameter_type.0
            == vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE
                .0
        {
            vkd3d_free(
                (*p).u.descriptor_table.descriptor_ranges as *mut ::core::ffi::c_void,
            );
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn convert_root_parameters_to_v_1_1(
    mut dst: *mut vkd3d_shader_root_parameter1,
    mut src: *const vkd3d_shader_root_parameter,
    mut count: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let mut ranges: *const vkd3d_shader_descriptor_range = ::core::ptr::null::<
        vkd3d_shader_descriptor_range,
    >();
    let mut ranges1: *mut vkd3d_shader_descriptor_range1 = ::core::ptr::null_mut::<
        vkd3d_shader_descriptor_range1,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_uint;
    '_fail: {
        while i < count {
            let mut p: *const vkd3d_shader_root_parameter = src.offset(i as isize);
            let mut p1: *mut vkd3d_shader_root_parameter1 = dst.offset(i as isize);
            (*p1).parameter_type = (*p).parameter_type;
            match (*p1).parameter_type {
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE => {
                    ranges1 = ::core::ptr::null_mut::<vkd3d_shader_descriptor_range1>();
                    (*p1).u.descriptor_table.descriptor_range_count = (*p)
                        .u
                        .descriptor_table
                        .descriptor_range_count;
                    if (*p1).u.descriptor_table.descriptor_range_count != 0 {
                        ranges1 = vkd3d_calloc(
                            (*p1).u.descriptor_table.descriptor_range_count as size_t,
                            ::core::mem::size_of::<vkd3d_shader_descriptor_range1>(),
                        ) as *mut vkd3d_shader_descriptor_range1;
                        if ranges1.is_null() {
                            ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                            break '_fail;
                        }
                    }
                    (*p1).u.descriptor_table.descriptor_ranges = ranges1;
                    ranges = (*p).u.descriptor_table.descriptor_ranges;
                    j = 0 as ::core::ffi::c_uint;
                    while j < (*p1).u.descriptor_table.descriptor_range_count {
                        (*ranges1.offset(j as isize)).range_type = (*ranges
                            .offset(j as isize))
                            .range_type;
                        (*ranges1.offset(j as isize)).descriptor_count = (*ranges
                            .offset(j as isize))
                            .descriptor_count;
                        (*ranges1.offset(j as isize)).base_shader_register = (*ranges
                            .offset(j as isize))
                            .base_shader_register;
                        (*ranges1.offset(j as isize)).register_space = (*ranges
                            .offset(j as isize))
                            .register_space;
                        (*ranges1.offset(j as isize)).flags = vkd3d_shader_descriptor_range_flags(
                            (vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DESCRIPTORS_VOLATILE
                                .0 as ::core::ffi::c_int
                                | vkd3d_shader_descriptor_range_flags::VKD3D_SHADER_DESCRIPTOR_RANGE_FLAG_DATA_VOLATILE
                                    .0 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                        );
                        (*ranges1.offset(j as isize)).descriptor_table_offset = (*ranges
                            .offset(j as isize))
                            .descriptor_table_offset;
                        j = j.wrapping_add(1);
                    }
                }
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS => {
                    (*p1).u.constants = (*p).u.constants;
                }
                vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_CBV
                | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_SRV
                | vkd3d_shader_root_parameter_type::VKD3D_SHADER_ROOT_PARAMETER_TYPE_UAV => {
                    (*p1).u.descriptor.shader_register = (*p)
                        .u
                        .descriptor
                        .shader_register;
                    (*p1).u.descriptor.register_space = (*p).u.descriptor.register_space;
                    (*p1).u.descriptor.flags = vkd3d_shader_root_descriptor_flags::VKD3D_SHADER_ROOT_DESCRIPTOR_FLAG_DATA_VOLATILE;
                }
                _ => {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"convert_root_parameters_to_v_1_1\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid root parameter type %#x.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*p1).parameter_type.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    ret = vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
                    break '_fail;
                }
            }
            (*p1).shader_visibility = (*p).shader_visibility;
            i = i.wrapping_add(1);
        }
        return vkd3d_result::VKD3D_OK.0;
    }
    free_descriptor_ranges1(dst, i);
    return ret;
}
unsafe extern "C" fn convert_root_signature_to_v1_1(
    mut dst: *mut vkd3d_shader_versioned_root_signature_desc,
    mut src: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut src_desc: *const vkd3d_shader_root_signature_desc = &raw const (*src)
        .u
        .v_1_0;
    let mut dst_desc: *mut vkd3d_shader_root_signature_desc1 = &raw mut (*dst).u.v_1_1;
    let mut samplers: *mut vkd3d_shader_static_sampler_desc = ::core::ptr::null_mut::<
        vkd3d_shader_static_sampler_desc,
    >();
    let mut parameters: *mut vkd3d_shader_root_parameter1 = ::core::ptr::null_mut::<
        vkd3d_shader_root_parameter1,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    '_fail: {
        (*dst_desc).parameter_count = (*src_desc).parameter_count;
        if (*dst_desc).parameter_count != 0 {
            parameters = vkd3d_calloc(
                (*dst_desc).parameter_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_root_parameter1>(),
            ) as *mut vkd3d_shader_root_parameter1;
            if parameters.is_null() {
                ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                break '_fail;
            } else {
                ret = convert_root_parameters_to_v_1_1(
                    parameters,
                    (*src_desc).parameters,
                    (*src_desc).parameter_count,
                );
                if ret < 0 as ::core::ffi::c_int {
                    break '_fail;
                }
            }
        }
        (*dst_desc).parameters = parameters;
        (*dst_desc).static_sampler_count = (*src_desc).static_sampler_count;
        if (*dst_desc).static_sampler_count != 0 {
            samplers = vkd3d_calloc(
                (*dst_desc).static_sampler_count as size_t,
                ::core::mem::size_of::<vkd3d_shader_static_sampler_desc>(),
            ) as *mut vkd3d_shader_static_sampler_desc;
            if samplers.is_null() {
                ret = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
                break '_fail;
            } else {
                memcpy(
                    samplers as *mut ::core::ffi::c_void,
                    (*src_desc).static_samplers as *const ::core::ffi::c_void,
                    ((*src_desc).static_sampler_count as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<vkd3d_shader_static_sampler_desc>(),
                        ),
                );
            }
        }
        (*dst_desc).static_samplers = samplers;
        (*dst_desc).flags = (*src_desc).flags;
        return vkd3d_result::VKD3D_OK.0;
    }
    free_descriptor_ranges1(parameters, (*dst_desc).parameter_count);
    vkd3d_free(parameters as *mut ::core::ffi::c_void);
    vkd3d_free(samplers as *mut ::core::ffi::c_void);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_shader_convert_root_signature(
    mut dst: *mut vkd3d_shader_versioned_root_signature_desc,
    mut version: vkd3d_shader_root_signature_version,
    mut src: *const vkd3d_shader_versioned_root_signature_desc,
) -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_shader_convert_root_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"dst %p, version %#x, src %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (dst) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (version.0) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (src) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*src).version.0 == version.0 {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vkd3d_shader_convert_root_signature\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Nothing to convert.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    if version.0
        != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
        && version.0
            != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0
    {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"vkd3d_shader_convert_root_signature\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Root signature version %#x not supported.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (version.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    if (*src).version.0
        != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
        && (*src).version.0
            != vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0
    {
        let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_2,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_2,
            b"vkd3d_shader_convert_root_signature\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Root signature version %#x not supported.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*src).version.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    memset(
        dst as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_versioned_root_signature_desc>(),
    );
    (*dst).version = version;
    if version.0
        == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_0.0
    {
        ret = convert_root_signature_to_v1_0(dst, src);
    } else {
        if !(version.0
            == vkd3d_shader_root_signature_version::VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1
                .0)
        {
            let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_3,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_3,
                b"vkd3d_shader_convert_root_signature\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"version == VKD3D_SHADER_ROOT_SIGNATURE_VERSION_1_1\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        ret = convert_root_signature_to_v1_1(dst, src);
    }
    return ret;
}
